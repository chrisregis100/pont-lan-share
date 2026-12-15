package app.pont.local

import android.app.Activity
import android.app.DownloadManager
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.provider.OpenableColumns
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import java.io.File
import java.io.FileOutputStream

/**
 * Pont côté Android : verrou multicast, sélecteur de fichiers (URI `content://`
 * copiée vers un vrai chemin) et publication des fichiers reçus dans
 * Téléchargements via MediaStore.
 *
 * Le cœur Rust appelle ces méthodes en JNI. Elles renvoient `ok`, un chemin,
 * ou `error:…` pour éviter de faire traverser une exception au runtime.
 */
object PontBridge {
    private const val CAMERA_REQUEST = 41
    private var multicast: WifiManager.MulticastLock? = null

    @JvmStatic
    fun acquireMulticast(context: Context): String {
        return try {
            val wifi = context.applicationContext.getSystemService(WifiManager::class.java)
                ?: return "error:WifiManager indisponible"
            val held = multicast ?: wifi.createMulticastLock("pont").apply {
                setReferenceCounted(false)
            }
            multicast = held
            if (!held.isHeld) held.acquire()
            "ok"
        } catch (error: Exception) {
            "error:" + (error.message ?: "verrou multicast")
        }
    }

    @JvmStatic
    fun releaseMulticast(): String {
        return try {
            val held = multicast
            if (held != null && held.isHeld) held.release()
            "ok"
        } catch (error: Exception) {
            "error:" + (error.message ?: "relâchement du verrou")
        }
    }

    @JvmStatic
    fun ensureCamera(activity: Activity): String {
        return try {
            val granted = ContextCompat.checkSelfPermission(
                activity,
                android.Manifest.permission.CAMERA,
            ) == PackageManager.PERMISSION_GRANTED
            if (!granted) {
                ActivityCompat.requestPermissions(
                    activity,
                    arrayOf(android.Manifest.permission.CAMERA),
                    CAMERA_REQUEST,
                )
            }
            "ok"
        } catch (error: Exception) {
            "error:" + (error.message ?: "caméra")
        }
    }

    @JvmStatic
    fun openDownloads(activity: Activity): String {
        return try {
            val intent = Intent(DownloadManager.ACTION_VIEW_DOWNLOADS).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            activity.startActivity(intent)
            "ok"
        } catch (error: Exception) {
            "error:" + (error.message ?: "Téléchargements")
        }
    }

    /**
     * Copie une URI renvoyée par le sélecteur (`content://…`) vers `destDir`
     * et renvoie le chemin du fichier. Un chemin déjà local est renvoyé tel quel.
     */
    @JvmStatic
    fun materialize(context: Context, uriString: String, destDir: String): String {
        return try {
            val uri = Uri.parse(uriString)
            val scheme = uri.scheme
            if (scheme == null || scheme == "file") {
                val path = uri.path
                if (path.isNullOrBlank()) "error:chemin vide" else path
            } else {
                val dir = File(destDir)
                if (!dir.isDirectory && !dir.mkdirs()) {
                    return "error:dossier d'envoi inaccessible"
                }
                val dest = uniqueFile(dir, displayName(context, uri))
                context.contentResolver.openInputStream(uri)?.use { input ->
                    FileOutputStream(dest).use { output -> input.copyTo(output) }
                } ?: return "error:lecture du fichier impossible"
                dest.absolutePath
            }
        } catch (error: Exception) {
            "error:" + (error.message ?: "copie du fichier")
        }
    }

    /**
     * Rend un fichier reçu visible dans Téléchargements/Pont.
     * API 29+ : MediaStore, sans permission de stockage large.
     * Avant : écriture directe, couverte par WRITE_EXTERNAL_STORAGE (max SDK 28).
     */
    @JvmStatic
    fun publishDownload(context: Context, sourcePath: String, mime: String): String {
        return try {
            val source = File(sourcePath)
            if (!source.isFile) return "error:fichier reçu introuvable"
            val type = mime.ifBlank { "application/octet-stream" }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                publishMediaStore(context, source, type)
            } else {
                publishLegacy(source)
            }
        } catch (error: Exception) {
            "error:" + (error.message ?: "Téléchargements")
        }
    }

    private fun publishMediaStore(context: Context, source: File, mime: String): String {
        val values = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, source.name)
            put(MediaStore.Downloads.MIME_TYPE, mime)
            put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/Pont")
            put(MediaStore.Downloads.IS_PENDING, 1)
        }
        val resolver = context.contentResolver
        val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
            ?: return "error:MediaStore a refusé le fichier"
        resolver.openOutputStream(uri)?.use { output ->
            source.inputStream().use { input -> input.copyTo(output) }
        } ?: return "error:écriture MediaStore impossible"
        values.clear()
        values.put(MediaStore.Downloads.IS_PENDING, 0)
        resolver.update(uri, values, null, null)
        return uri.toString()
    }

    private fun publishLegacy(source: File): String {
        val dir = File(
            Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS),
            "Pont",
        )
        if (!dir.isDirectory && !dir.mkdirs()) return "error:Téléchargements inaccessible"
        val dest = uniqueFile(dir, source.name)
        source.copyTo(dest, overwrite = false)
        return dest.absolutePath
    }

    private fun displayName(context: Context, uri: Uri): String {
        context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (index >= 0) {
                        val name = cursor.getString(index)
                        if (!name.isNullOrBlank()) return name
                    }
                }
            }
        return uri.lastPathSegment ?: "fichier"
    }

    private fun uniqueFile(dir: File, name: String): File {
        val safe = name.replace(Regex("""[\\/\u0000]"""), "_").trim().ifBlank { "fichier" }
        var candidate = File(dir, safe)
        if (!candidate.exists()) return candidate
        val dot = safe.lastIndexOf('.')
        val stem = if (dot > 0) safe.substring(0, dot) else safe
        val ext = if (dot > 0) safe.substring(dot) else ""
        var index = 2
        while (candidate.exists()) {
            candidate = File(dir, "$stem-$index$ext")
            index += 1
        }
        return candidate
    }
}
