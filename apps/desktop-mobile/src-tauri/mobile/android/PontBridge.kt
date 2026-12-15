package app.pont.local

import android.app.Activity
import android.app.DownloadManager
import android.content.ContentResolver
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Environment
import android.os.Looper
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
    private const val STORAGE_REQUEST = 42
    private val storageLock = Object()
    private var storageWaiting = false
    /** Avance à chaque résultat, pour qu'un refus ne bloque pas la demande suivante. */
    private var storageGeneration = 0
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
    fun onPermissionResult(requestCode: Int) {
        if (requestCode != STORAGE_REQUEST) return
        synchronized(storageLock) {
            storageWaiting = false
            storageGeneration += 1
            storageLock.notifyAll()
        }
    }

    /**
     * `request` affiche la boîte une fois. Les appels suivants ne font que
     * relire l'état, pour que l'interface attende l'accord avant `getUserMedia`
     * sans rouvrir la boîte si l'utilisateur refuse.
     */
    @JvmStatic
    fun ensureCamera(activity: Activity, request: Boolean): String {
        return try {
            if (hasPermission(activity, android.Manifest.permission.CAMERA)) return "ok"
            if (request) {
                val ask = Runnable {
                    ActivityCompat.requestPermissions(
                        activity,
                        arrayOf(android.Manifest.permission.CAMERA),
                        CAMERA_REQUEST,
                    )
                }
                if (Looper.myLooper() == Looper.getMainLooper()) ask.run() else activity.runOnUiThread(ask)
            }
            "error:caméra en attente"
        } catch (error: Exception) {
            "error:" + (error.message ?: "caméra")
        }
    }

    /** Demande le stockage public sur API 24–28, sans bloquer le fil de l'interface. */
    @JvmStatic
    fun requestLegacyStorage(activity: Activity) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) return
        val permission = android.Manifest.permission.WRITE_EXTERNAL_STORAGE
        if (hasPermission(activity, permission)) return
        synchronized(storageLock) {
            if (storageWaiting) return
            storageWaiting = true
        }
        ActivityCompat.requestPermissions(activity, arrayOf(permission), STORAGE_REQUEST)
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
                val activity = context as? Activity
                    ?: return "error:activité indisponible"
                if (!awaitPermission(activity, android.Manifest.permission.WRITE_EXTERNAL_STORAGE, STORAGE_REQUEST)) {
                    return "error:autorisation de stockage refusée"
                }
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
        return try {
            val output = resolver.openOutputStream(uri)
                ?: return abandon(resolver, uri, "error:écriture MediaStore impossible")
            output.use { stream ->
                source.inputStream().use { input -> input.copyTo(stream) }
            }
            val done = ContentValues().apply { put(MediaStore.Downloads.IS_PENDING, 0) }
            if (resolver.update(uri, done, null, null) != 1) {
                return abandon(resolver, uri, "error:finalisation MediaStore impossible")
            }
            uri.toString()
        } catch (error: Exception) {
            abandon(resolver, uri, null)
            "error:" + (error.message ?: "MediaStore")
        }
    }

    private fun abandon(resolver: ContentResolver, uri: Uri, message: String?): String {
        resolver.delete(uri, null, null)
        return message ?: "error:MediaStore"
    }

    private fun hasPermission(context: Context, permission: String): Boolean {
        return ContextCompat.checkSelfPermission(context, permission) == PackageManager.PERMISSION_GRANTED
    }

    /**
     * Attend l'accord ou le refus de la demande en cours, pas un délai.
     * Un refus n'empêche pas de redemander au fichier suivant.
     * La boîte est souvent déjà ouverte au lancement : on attend ce résultat
     * au lieu d'abandonner au bout de 30 s.
     * Seul le résultat stockage réveille l'attente (pas la caméra).
     * Sur le fil de l'interface, on ne bloque pas : la boîte ne pourrait plus s'afficher.
     */
    private fun awaitPermission(activity: Activity, permission: String, requestCode: Int): Boolean {
        if (hasPermission(activity, permission)) return true
        if (Looper.myLooper() == Looper.getMainLooper()) {
            requestLegacyStorage(activity)
            return false
        }
        synchronized(storageLock) {
            val seen = storageGeneration
            if (!hasPermission(activity, permission) && !storageWaiting) {
                storageWaiting = true
                activity.runOnUiThread {
                    if (hasPermission(activity, permission)) {
                        onPermissionResult(requestCode)
                    } else {
                        ActivityCompat.requestPermissions(activity, arrayOf(permission), requestCode)
                    }
                }
            }
            while (!hasPermission(activity, permission) && storageGeneration == seen) {
                if (activity.isDestroyed) break
                try {
                    storageLock.wait(60_000)
                } catch (_: InterruptedException) {
                    Thread.currentThread().interrupt()
                    break
                }
            }
        }
        return hasPermission(activity, permission)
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
