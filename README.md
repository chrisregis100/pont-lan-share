# Pont

[![Licence MIT](https://img.shields.io/badge/licence-MIT-0B0B0C)](LICENSE)
[![Site](https://img.shields.io/badge/site-pont--lan--share.vercel.app-F3EEE7?labelColor=0B0B0C)](https://pont-lan-share.vercel.app)
[![Étoiles GitHub](https://img.shields.io/github/stars/chrisregis100/pont-lan-share?style=flat&label=%C3%A9toiles&color=FF7433&labelColor=0B0B0C)](https://github.com/chrisregis100/pont-lan-share)

Pont envoie des fichiers, des photos et du texte entre vos appareils, directement sur le réseau local, sans Internet et sans serveur extérieur. Le nom est provisoire. L'application est faite pour Régis KIKI.

[Contribuer](CONTRIBUTING.md) · [Code de conduite](CODE_OF_CONDUCT.md) · [Sécurité](SECURITY.md) · [Licence MIT](LICENSE) · [Code signing policy](CODE_SIGNING_POLICY.md) · [Privacy](PRIVACY.md) · [Dépôt](https://github.com/chrisregis100/pont-lan-share) · [Issues](https://github.com/chrisregis100/pont-lan-share/issues/new/choose)

## Code signing policy

Free code signing provided by SignPath.io, certificate by SignPath Foundation.

Signed Windows releases are built from this public repository on official GitHub-hosted runners, from a version tag, and only after the approver has manually approved that release. Who may commit, review, and approve, how the build runs, and the firewall rules added by the NSIS installer are described in [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md). What the program sends over the network is described in [PRIVACY.md](PRIVACY.md).

Le fil de discussion reprend la forme publique du protocole [LocalSend v2](https://github.com/localsend/protocol). Le code de Pont est original et sous licence MIT. L'application LocalSend est sous GPL-3.0 : aucun de ses fichiers n'est copié ici.

## Ce que fait le MVP

- Découverte des appareils proches (UDP multicast `224.0.0.167:53317`), plus un balayage HTTP du sous-réseau `/24`, plus l'ajout manuel par IP ou par QR.
- Envoi de plusieurs fichiers ou d'un texte. Le receveur accepte ou refuse, et voit le code de confiance de l'expéditeur (les 4 premiers caractères hexadécimaux de l'empreinte du certificat, par exemple `A3F1`).
- Progression, débit, annulation, écran de fin, historique SQLite.
- Partage via le navigateur : page HTTP légère, QR et adresse, envoi et réception sans installer l'application. Un jeton court est dans l'URL.
- Parcours « Pas de Wi-Fi commun » : instructions selon la plateforme. Le point d'accès Android n'est pas encore branché (squelette Kotlin).
- Réglages : nom, dossier de réception, confirmation, visibilité, thème clair / sombre / système.

Pas dans cette version : dossiers entiers, presse-papiers, code PIN, favoris, reprise d'un envoi interrompu.

## Architecture

```
apps/desktop-mobile     application Tauri v2 (Windows, macOS, Linux, Android, iOS)
  src/                  interface React + TypeScript
  src-tauri/            commandes Tauri, qui délèguent à pont-core
apps/landing            page publique statique (Vite), téléchargement des installeurs
crates/pont-core        réseau, TLS, découverte, historique (sans Tauri)
packages/protocol       types TypeScript partagés avec l'interface
packages/web-share      page servie aux navigateurs du réseau local
docs/protocol.md        routes et exemples
```

`pont-core` est découpé en modules : `discovery`, `server`, `client`, `security`, `storage`, plus `browser` et `hotspot`. Les fichiers sont lus et écrits par blocs de 64 Kio. Rien n'est chargé en entier en mémoire.

Chaque appareil génère un certificat auto-signé au premier lancement. Les annonces multicast épinglent cette empreinte. Un ajout manuel fait confiance à la première poignée de main, puis épingle. Le détail est dans `docs/protocol.md`.

## Lancer le bureau

Prérequis : Node 22, pnpm 10, Rust stable, et les bibliothèques WebKitGTK 4.1 / GTK 3 sur Linux (voir la [doc Tauri](https://tauri.app/start/prerequisites/)).

```sh
pnpm install
pnpm tauri dev
```

`npm run tauri dev` fonctionne aussi : le script racine appelle pnpm.

La fenêtre fait 1280×800. En dessous de 960 px de large, la même application passe sur la disposition téléphone (barre du bas, feuilles).

### Deux appareils sur une machine

Le multicast ignore sa propre empreinte. Une seconde instance a donc besoin de son propre certificat, de son propre port et, pour l'interface, d'un autre port Vite.

Nœud sans fenêtre (pratique pour les essais) :

```sh
cargo build -p pont-core --bin pont-node
./target/debug/pont-node serve \
  --alias "Pixel de Régis" \
  --port 53327 \
  --data /tmp/pont-pixel \
  --download /tmp/pont-pixel/recus \
  --auto-accept
```

Seconde fenêtre :

```sh
./scripts/second-instance.sh
```

Variables lues au démarrage de l'application :

| Variable | Rôle |
| --- | --- |
| `PONT_ALIAS` | Nom affiché, y compris si un nom est déjà enregistré |
| `PONT_DATA_DIR` | Certificat et base SQLite |
| `PONT_DOWNLOAD_DIR` | Dossier de réception |
| `PONT_HTTPS_PORT` | Port du serveur HTTPS (53317 par défaut, puis les ports suivants s'il est pris) |
| `PONT_NO_MULTICAST=1` | Coupe les annonces UDP |

Pare-feu : l'installateur Windows NSIS (`Pont_<version>_x64-setup.exe`) demande les droits administrateur et ajoute trois règles entrantes, retirées à la désinstallation : le programme Pont (tous les ports, dont la page navigateur), TCP 53317 et UDP 53317. Le profil est `any`, pour qu'un Wi-Fi classé Public ne bloque pas l'échange. Le `.msi` ne pose pas ces règles. Sans l'installateur NSIS, lancer `scripts/windows-firewall.ps1` dans PowerShell administrateur (`-Exe` pour la règle du programme).

## Android

Le projet Gradle est dans `apps/desktop-mobile/src-tauri/gen/android` (`pnpm tauri android init`). Ne pas relancer l'init sans reporter les changements du manifeste, de `MainActivity` et de `app/build.gradle.kts` : la commande régénère ces fichiers.

- `gen/android/app/src/main/AndroidManifest.xml` — `INTERNET`, `ACCESS_NETWORK_STATE`, `ACCESS_WIFI_STATE`, `CHANGE_WIFI_MULTICAST_STATE`, caméra, stockage jusqu'aux API où Android l'exige encore. `usesCleartextTraffic` et `network_security_config.xml` laissent passer le HTTP du LAN. Le HTTPS de pair à pair ne passe pas par le magasin Android : `pont-core` épingle l'empreinte du certificat auto-signé avec rustls.
- `src-tauri/mobile/android/PontBridge.kt` — compilé avec l'application (source Gradle). Il prend le `WifiManager.MulticastLock` au démarrage, copie les URI `content://` du sélecteur vers un vrai fichier, et publie chaque fichier reçu dans `Téléchargements/Pont` via MediaStore (API 29+) ou le dossier public sur les versions plus anciennes.
- `src-tauri/mobile/android/HotspotPlugin.kt` — `WifiManager.startLocalOnlyHotspot`. Pas enregistré. L'écran le dit clairement et n'affiche pas de faux QR.

L'interface passe sous 960 px sur la disposition téléphone (barre du bas, feuilles). L'activité réserve les barres système pour que cette barre ne passe pas sous la navigation du téléphone.

```sh
pnpm tauri android build --apk --target aarch64 --target armv7 --target x86_64
```

## iOS

iOS n'est pas compilé. Un binaire installable exige un compte Apple Developer payant (certificat, profil de provisionnement, signature). `src-tauri/mobile/ios/Info.plist.snippet.xml` garde les clés pour un futur `pnpm tauri ios init` sur un Mac avec Xcode : `NSLocalNetworkUsageDescription`, `NSBonjourServices`, caméra, HTTP local. L'entitlement multicast iOS n'est délivré qu'avec ce compte.

## Tester

```sh
pnpm test
```

Cela lance les tests de format de l'interface et `cargo test --workspace`. Le test d'intégration `two_nodes_accept_stream_and_match_sha256` démarre deux nœuds sur localhost, ajoute le pair à la main, accepte l'envoi, écrit le fichier en flux et compare le SHA-256. D'autres tests couvrent le refus, un condensat faux (422), le texte, la page navigateur et le multicast.

## Compiler

```sh
pnpm build
```

Produit les installeurs de la plateforme courante via Tauri. Android : `pnpm tauri android build --apk`. iOS n'est pas compilé (compte Apple Developer payant).

## Installeurs (GitHub Actions)

Le workflow `.github/workflows/release.yml` compile des installeurs non signés avec `tauri-apps/tauri-action`.

Deux déclencheurs :

- **Actions → Installeurs → Run workflow.** L'entrée `platforms` vaut `windows` par défaut (NSIS et MSI x64 seulement, pour limiter les minutes). `linux`, `macos`, `android` ou `all` ajoutent les autres. `all` comprend Android.
- **Un tag `v*`** (par exemple `v0.1.0`) compile Windows, Linux, macOS et Android, dépose les fichiers en artefacts, et les joint à une **release GitHub en brouillon**.

Le numéro dans le nom de fichier est la version de `apps/desktop-mobile/src-tauri/tauri.conf.json` (aujourd'hui `0.1.0`), pas le texte du tag. Aligner les deux avant de taguer.

| Artefact | Fichier |
| --- | --- |
| Windows NSIS (pare-feu inclus) | `Pont_0.1.0_x64-setup.exe` |
| Windows MSI (sans règle de pare-feu) | `Pont_0.1.0_x64_en-US.msi` |
| Linux AppImage | `Pont_0.1.0_amd64.AppImage` |
| Linux deb | `Pont_0.1.0_amd64.deb` |
| macOS universel (Apple Silicon et Intel) | `Pont_0.1.0_universal.dmg` |
| Android (arm64-v8a, armeabi-v7a, x86_64) | `Pont_0.1.0_universal.apk` |

Sur Windows, SmartScreen affiche un avertissement : **Informations complémentaires**, puis **Exécuter quand même**. L'installateur NSIS demande l'administrateur pour le pare-feu. Le détail (rôles, build, règles retirées à la désinstallation) est dans [Code signing policy](CODE_SIGNING_POLICY.md).

### macOS

L'image est universelle (`aarch64` + `x86_64`) et signée ad hoc (identité `-`), sans compte Apple Developer et sans notarisation. Gatekeeper bloque le premier lancement. Contournement : clic droit sur Pont dans le dossier Applications, puis **Ouvrir**. Ou, dans le Terminal :

```sh
xattr -dr com.apple.quarantine /Applications/Pont.app
```

Le premier lancement peut aussi demander d'accepter les connexions entrantes (serveur HTTPS) et l'accès au réseau local (découverte UDP `224.0.0.167:53317`). `Info.plist` contient `NSLocalNetworkUsageDescription`, `NSBonjourServices` (`_pont._tcp`, `_http._tcp`) et `NSAllowsLocalNetworking`. L'application n'est pas sandboxée : l'entitlement `com.apple.developer.networking.multicast` n'est pas appliqué. Il est noté dans `src-tauri/macos/multicast.entitlements` pour le jour où un profil de provisionnement existera. L'ajouter à une signature ad hoc empêche le lancement.

### Linux

L'AppImage a besoin des droits d'exécution : `chmod +x Pont_0.1.0_amd64.AppImage`. Le `.deb` dépend de WebKitGTK 4.1, déjà exigé à la compilation (`libwebkit2gtk-4.1-dev`, GTK 3, libsoup 3).

### Android

L'APK est universel. S'il n'est pas installé depuis le Play Store, Android demande d'autoriser les **sources inconnues** (ou « installer des applications inconnues » pour le navigateur ou le gestionnaire de fichiers). La signature utilise les secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` et `ANDROID_KEY_PASSWORD`. S'ils manquent, le workflow génère un keystore jetable : l'APK s'installe, ce n'est pas une signature de publication.

## Page publique

`apps/landing` est un site Vite statique, en français. Le bouton de téléchargement suit le système du visiteur (Windows, macOS, Linux ou Android ; Windows par défaut). Les liens pointent vers `/downloads/<fichier>`, lus depuis `apps/landing/downloads.json` (noms, notes d'installation et version). Une ligne reste **Bientôt** seulement si le fichier n'est pas servi.

La page décrit aussi ce que Pont n'est pas, la sécurité (HTTPS auto-signé, code à 4 caractères, page navigateur en HTTP local), l'open source (licence MIT, étoile GitHub, contribution) et une FAQ. Le compteur d'étoiles vient de l'API GitHub et disparaît si elle ne répond pas.

Les binaires ne sont pas dans git. Avant le déploiement, les copier dans `apps/landing/public/downloads/`. S'ils manquent, la page le dit au lieu d'ouvrir un lien cassé.

```sh
pnpm install
pnpm --dir apps/landing build
```

La sortie est `apps/landing/dist`. Le build y écrit aussi `code-signing-policy/index.html` et `privacy/index.html`. `public/vercel.json` est copié dans `dist` et réécrit `/code-signing-policy` et `/privacy` vers ces fichiers, ce qui couvre `vercel deploy . --prod` lancé dans `dist`. Le `vercel.json` à la racine de `apps/landing` porte les mêmes réécritures quand Vercel build le projet lui-même.

Vercel : **Root Directory** `apps/landing`, framework Vite, commande `pnpm build`, dossier `dist`. Le dépôt est un workspace pnpm : laisser Vercel installer depuis le lockfile de la racine. Copier les installeurs dans `public/downloads/` avant le build, pour qu'ils suivent dans `dist/downloads/`.

## Essai avec un téléphone

Sans installer Pont sur le téléphone.

1. Installer Pont sur le PC (NSIS). Accepter SmartScreen et l'administrateur.
2. Mettre le PC et le téléphone sur le **même Wi-Fi**. Pas le réseau invité, pas un réseau qui isole les appareils.
3. Dans Pont : **Partager via navigateur**. Un grand QR et l'adresse s'affichent. L'adresse doit être celle du réseau local (souvent `192.168…`). Si Pont a dû prendre une carte WSL, Hyper-V ou VPN, le panneau le dit.
4. Scanner le QR avec l'appareil photo du téléphone.
5. **Recevoir** : télécharger un fichier proposé par le PC. **Envoyer** : Photos et vidéos, depuis la pellicule (plusieurs fichiers, une vidéo volumineuse part en flux, avec la progression). Accepter sur le PC si la confirmation est demandée.

Si la page ne s'ouvre pas, ou si le téléphone affiche que l'ordinateur est injoignable : même Wi-Fi, pas d'isolation des clients, pare-feu (l'installateur NSIS, ou `scripts/windows-firewall.ps1` en administrateur).

## Ce qui est volontairement un squelette

- Point d'accès Android : interface + plugin Kotlin non enregistré. `direct_connection_plan()` renvoie `implemented: false`.
- iOS et macOS : instructions manuelles (Partage de connexion). Le système n'autorise pas une application à créer le point d'accès.
- Windows : même écran, avec un TODO pour un prototype de point d'accès mobile.
- Dossiers : le bouton existe et explique que l'envoi de dossiers arrive ensuite.
- mDNS, code PIN, favoris, reprise : plus tard.
