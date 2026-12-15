//! « Pas de Wi-Fi commun ».
//!
//! Le MVP décrit le parcours et prépare le QR Wi-Fi (`WIFI:T:WPA;S:…;P:…;;`).
//! La création réelle du point d'accès Android (LocalOnlyHotspot) vit dans
//! `mobile/android/HotspotPlugin.kt` : le plugin n'est pas encore enregistré
//! dans l'activité Tauri, donc `implemented` reste faux.

use crate::models::{HotspotPlan, HotspotStep};
use crate::util::platform_name;

pub fn direct_connection_plan() -> HotspotPlan {
    match platform_name() {
        "android" => android_plan(),
        "ios" => ios_plan(),
        "macos" => macos_plan(),
        "windows" => windows_plan(),
        _ => linux_plan(),
    }
}

fn step(title: &str, body: &str) -> HotspotStep {
    HotspotStep {
        title: title.into(),
        body: body.into(),
    }
}

fn android_plan() -> HotspotPlan {
    HotspotPlan {
        mode: "android-skeleton".into(),
        implemented: false,
        variant: "stub".into(),
        ssid: None,
        password: None,
        wifi_qr: None,
        title: "Connexion directe".into(),
        subtitle: "Sans box ni Wi-Fi commun".into(),
        intro: "Android peut créer un point d'accès local sans Internet. Le plugin LocalOnlyHotspot est préparé, pas encore branché à l'application.".into(),
        steps: vec![
            step(
                "Créer le réseau",
                "Le plugin Kotlin appelle WifiManager.startLocalOnlyHotspot et récupère le nom du réseau et le mot de passe.",
            ),
            step(
                "L'autre appareil rejoint",
                "Il scanne le QR Wi-Fi (WIFI:T:WPA;S:…;P:…;;) ou saisit le mot de passe, puis rouvre Pont.",
            ),
            step(
                "Transférer comme d'habitude",
                "Une fois sur le même réseau, la découverte multicast et l'envoi de fichiers reprennent.",
            ),
        ],
        footnote: "Squelette : apps/desktop-mobile/src-tauri/mobile/android/HotspotPlugin.kt".into(),
        primary_label: "Fermer".into(),
        skeleton_note: Some(
            "Le point d'accès n'est pas démarré dans ce build. Branchez le plugin pour afficher le QR Wi-Fi réel.".into(),
        ),
    }
}

fn ios_plan() -> HotspotPlan {
    HotspotPlan {
        mode: "ios-manual".into(),
        implemented: false,
        variant: "manual".into(),
        ssid: None,
        password: None,
        wifi_qr: None,
        title: "Connexion directe".into(),
        subtitle: "Sans box ni Wi-Fi commun".into(),
        intro: "Sur iPhone, le partage de connexion s'active à la main. iOS ne permet pas à une application de créer un point d'accès.".into(),
        steps: vec![
            step(
                "Activez le partage de connexion",
                "Réglages › Partage de connexion › Autoriser d'autres utilisateurs.",
            ),
            step(
                "Connectez l'autre appareil",
                "Sur l'autre appareil, rejoignez le Wi-Fi de cet iPhone avec le mot de passe affiché par iOS.",
            ),
            step(
                "Revenez dans Pont",
                "Les appareils se détectent, ou scannez le QR code habituel.",
            ),
        ],
        footnote: "Si l'autre appareil est sous Android, il peut créer le réseau lui-même : laissez-le afficher son QR Wi-Fi.".into(),
        primary_label: "J'ai activé le partage de connexion".into(),
        skeleton_note: None,
    }
}

fn macos_plan() -> HotspotPlan {
    HotspotPlan {
        mode: "macos-manual".into(),
        implemented: false,
        variant: "manual".into(),
        ssid: None,
        password: None,
        wifi_qr: None,
        title: "Connexion directe".into(),
        subtitle: "Sans box ni Wi-Fi commun".into(),
        intro: "macOS ne permet pas à Pont de créer un réseau Wi-Fi. Activez le partage Internet à la main, ou laissez un téléphone Android créer le point d'accès.".into(),
        steps: vec![
            step(
                "Partage Internet",
                "Réglages Système › Partage › Partage Internet, depuis Ethernet vers Wi-Fi.",
            ),
            step(
                "Connectez l'autre appareil",
                "Rejoignez le réseau affiché par macOS, puis rouvrez Pont.",
            ),
            step(
                "Ou inversez les rôles",
                "Si l'autre appareil est un Android, ouvrez Pont dessus : il pourra créer le réseau (plugin à brancher).",
            ),
        ],
        footnote: "Le transfert lui-même ne change pas une fois les deux appareils sur le même réseau.".into(),
        primary_label: "J'ai activé le partage".into(),
        skeleton_note: None,
    }
}

fn windows_plan() -> HotspotPlan {
    HotspotPlan {
        mode: "windows-stub".into(),
        implemented: false,
        variant: "stub".into(),
        ssid: None,
        password: None,
        wifi_qr: None,
        title: "Connexion directe".into(),
        subtitle: "Sans box ni Wi-Fi commun".into(),
        intro: "Le point d'accès Windows n'est pas piloté par Pont dans ce MVP (TODO phase 0). Activez-le dans les paramètres, ou utilisez le téléphone.".into(),
        steps: vec![
            step(
                "Point d'accès mobile",
                "Paramètres › Réseau et Internet › Point d'accès mobile sans fil. TODO : API Windows.Networking.NetworkOperators.",
            ),
            step(
                "Connectez l'autre appareil",
                "Rejoignez le réseau « Pont » avec le mot de passe affiché par Windows.",
            ),
            step(
                "Revenez dans Pont",
                "Les appareils proches apparaissent, ou ajoutez l'adresse IP à la main.",
            ),
        ],
        footnote: "TODO phase 0 : démarrer le point d'accès mobile Windows et produire le QR WIFI:T:WPA.".into(),
        primary_label: "Fermer".into(),
        skeleton_note: Some(
            "Stub Windows : l'appel système du point d'accès n'est pas implémenté.".into(),
        ),
    }
}

fn linux_plan() -> HotspotPlan {
    HotspotPlan {
        mode: "linux-manual".into(),
        implemented: false,
        variant: "manual".into(),
        ssid: None,
        password: None,
        wifi_qr: None,
        title: "Connexion directe".into(),
        subtitle: "Sans box ni Wi-Fi commun".into(),
        intro: "Cet ordinateur ne crée pas de point d'accès depuis Pont. Utilisez le partage de connexion du téléphone, puis revenez ici.".into(),
        steps: vec![
            step(
                "Depuis un iPhone",
                "Réglages › Partage de connexion, puis connectez cet ordinateur au réseau de l'iPhone.",
            ),
            step(
                "Depuis un Android",
                "Ouvrez Pont sur le téléphone. Le plugin LocalOnlyHotspot (squelette) pourra créer le réseau et afficher un QR Wi-Fi.",
            ),
            step(
                "Revenez dans Pont",
                "Les appareils se détectent sur le réseau du téléphone, ou ajoutez l'adresse IP.",
            ),
        ],
        footnote: "Dès que les deux appareils sont sur le même réseau, l'envoi est le même que sur un Wi-Fi classique.".into(),
        primary_label: "J'ai rejoint le réseau".into(),
        skeleton_note: None,
    }
}

/// Forme du QR que le plugin Android devra produire.
pub fn wifi_qr(ssid: &str, password: &str) -> String {
    format!("WIFI:T:WPA;S:{ssid};P:{password};;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_matches_the_current_os_and_is_honest() {
        let plan = direct_connection_plan();
        assert!(!plan.implemented);
        assert!(!plan.title.is_empty());
        assert!(!plan.steps.is_empty());
        let mode = platform_name();
        if mode == "linux" {
            assert_eq!(plan.mode, "linux-manual");
        }
    }

    #[test]
    fn wifi_qr_uses_the_standard_payload() {
        assert_eq!(
            wifi_qr("Pont-7C2E", "k7mp-42xq"),
            "WIFI:T:WPA;S:Pont-7C2E;P:k7mp-42xq;;"
        );
    }
}
