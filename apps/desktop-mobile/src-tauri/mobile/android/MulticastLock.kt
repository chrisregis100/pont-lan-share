package app.pont.local

import android.content.Context
import android.net.wifi.WifiManager

/**
 * Squelette — pas encore branché.
 *
 * Sans ce verrou, Android endort le multicast et les annonces UDP
 * (224.0.0.167:53317) n'arrivent plus. À acquérir quand le nœud démarre,
 * à relâcher à l'arrêt. La permission CHANGE_WIFI_MULTICAST_STATE est
 * listée dans AndroidManifest.snippet.xml.
 */
class MulticastLock(context: Context) {
    private val lock: WifiManager.MulticastLock? =
        context.applicationContext
            .getSystemService(WifiManager::class.java)
            ?.createMulticastLock("pont")
            ?.apply { setReferenceCounted(false) }

    fun acquire() {
        if (lock?.isHeld == false) lock.acquire()
    }

    fun release() {
        if (lock?.isHeld == true) lock.release()
    }
}
