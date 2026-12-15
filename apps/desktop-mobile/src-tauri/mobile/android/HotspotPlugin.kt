package app.pont.local

import android.annotation.SuppressLint
import android.content.Context
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.annotation.RequiresApi

/**
 * Squelette — pas encore enregistré dans l'activité Tauri.
 *
 * Android peut créer un point d'accès local sans Internet avec
 * WifiManager.startLocalOnlyHotspot (API 26+). Quand ce plugin sera branché,
 * il devra renvoyer le SSID et le mot de passe pour que l'interface affiche
 * le QR `WIFI:T:WPA;S:…;P:…;;`.
 *
 * Tant que `implemented` vaut false dans `pont_core::hotspot`, l'écran
 * « Pas de Wi-Fi commun » explique le parcours au lieu d'inventer un QR.
 *
 * TODO phase 0 : enregistrer le plugin dans MainActivity et remonter
 * Reservation.wifiConfiguration vers la commande Rust `direct_plan`.
 */
@RequiresApi(Build.VERSION_CODES.O)
class HotspotPlugin(private val context: Context) {
    private var reservation: WifiManager.LocalOnlyHotspotReservation? = null

    @SuppressLint("MissingPermission")
    fun start(onReady: (ssid: String, password: String) -> Unit, onError: (String) -> Unit) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            onError("LocalOnlyHotspot exige Android 8 ou plus.")
            return
        }
        val wifi = context.applicationContext.getSystemService(WifiManager::class.java)
        if (wifi == null) {
            onError("WifiManager indisponible.")
            return
        }
        wifi.startLocalOnlyHotspot(
            object : WifiManager.LocalOnlyHotspotCallback() {
                override fun onStarted(reservation: WifiManager.LocalOnlyHotspotReservation) {
                    this@HotspotPlugin.reservation = reservation
                    val configuration = reservation.wifiConfiguration
                    val ssid = configuration?.SSID?.trim('"') ?: ""
                    val password = configuration?.preSharedKey?.trim('"') ?: ""
                    if (ssid.isEmpty()) {
                        onError("Le point d'accès n'a pas fourni de nom de réseau.")
                        return
                    }
                    onReady(ssid, password)
                }

                override fun onFailed(reason: Int) {
                    onError("Point d'accès refusé ($reason).")
                }
            },
            Handler(Looper.getMainLooper()),
        )
    }

    fun stop() {
        reservation?.close()
        reservation = null
    }
}
