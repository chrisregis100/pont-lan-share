# Pont

Pont envoie des fichiers, des photos et du texte entre vos appareils, directement sur le réseau local, sans Internet et sans serveur extérieur. Le nom est provisoire. L'application est faite pour Régis KIKI.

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

## Android et iOS

Les cibles mobiles ne sont pas générées dans ce dépôt. `tauri android init` et `tauri ios init` créent `src-tauri/gen/`, qui dépend d'un SDK Android ou de Xcode. Cette machine est sous Linux : Xcode n'y est pas, et l'init iOS n'a pas été lancé. L'init Android n'a pas non plus été retenu dans l'arbre, pour ne pas figer un projet Gradle incomplet.

Ce qui est prêt à fusionner après l'init :

- `src-tauri/mobile/android/AndroidManifest.snippet.xml` — multicast, Wi-Fi, stockage jusqu'aux versions d'API où Android l'exige encore, notifications.
- `src-tauri/mobile/android/MulticastLock.kt` — verrou multicast. Pas encore appelé par l'activité.
- `src-tauri/mobile/android/HotspotPlugin.kt` — `WifiManager.startLocalOnlyHotspot`. Pas enregistré. L'écran le dit clairement et n'affiche pas de faux QR.
- `src-tauri/mobile/ios/Info.plist.snippet.xml` — `NSLocalNetworkUsageDescription`, `NSBonjourServices`, caméra, réseau local en HTTP clair pour la page navigateur.

Sur Android, le stockage public `Downloads` est limité par le stockage ciblé. Le MVP enregistre dans le dossier choisi par l'application (`download_dir`). Copier vers le dossier public Téléchargements reste à brancher avec le plugin de système de fichiers.

Ordre prévu sur une machine équipée :

```sh
pnpm tauri android init
pnpm tauri ios init   # macOS + Xcode seulement
```

Puis coller les permissions et enregistrer les deux classes Kotlin.

## Tester

```sh
pnpm test
```

Cela lance les tests de format de l'interface et `cargo test --workspace`. Le test d'intégration `two_nodes_accept_stream_and_match_sha256` démarre deux nœuds sur localhost, ajoute le pair à la main, accepte l'envoi, écrit le fichier en flux et compare le SHA-256. D'autres tests couvrent le refus, un condensat faux (422), le texte, la page navigateur et le multicast.

## Compiler

```sh
pnpm build
```

Produit les installeurs de la plateforme courante via Tauri. Android et iOS se compilent avec `pnpm tauri android build` et `pnpm tauri ios build` une fois les cibles initialisées.

## Installeurs (GitHub Actions)

Le workflow `.github/workflows/release.yml` compile des installeurs non signés avec `tauri-apps/tauri-action`.

Deux déclencheurs :

- **Actions → Installeurs → Run workflow.** L'entrée `platforms` vaut `windows` par défaut (NSIS et MSI x64 seulement, pour limiter les minutes). `linux`, `macos` ou `all` ajoutent les autres.
- **Un tag `v*`** (par exemple `v0.1.0`) compile Windows, Linux et macOS, dépose les fichiers en artefacts, et les joint à une **release GitHub en brouillon**.

Le numéro dans le nom de fichier est la version de `apps/desktop-mobile/src-tauri/tauri.conf.json` (aujourd'hui `0.1.0`), pas le texte du tag. Aligner les deux avant de taguer.

| Artefact | Fichier |
| --- | --- |
| Windows NSIS (pare-feu inclus) | `Pont_0.1.0_x64-setup.exe` |
| Windows MSI (sans règle de pare-feu) | `Pont_0.1.0_x64.msi` |
| Linux AppImage | `Pont_0.1.0_amd64.AppImage` |
| Linux deb | `Pont_0.1.0_amd64.deb` |
| macOS Apple Silicon | `Pont_0.1.0_aarch64.dmg` |
| macOS Intel | `Pont_0.1.0_x64.dmg` |

Sur Windows, SmartScreen affiche un avertissement : **Informations complémentaires**, puis **Exécuter quand même**. L'installateur NSIS demande l'administrateur pour le pare-feu.

## Page publique

`apps/landing` est un site Vite statique, en français. Le bouton de téléchargement suit le système du visiteur (Windows par défaut). macOS et Linux affichent **Bientôt** tant que le fichier n'est pas servi. Les liens pointent vers `/downloads/<fichier>`, lus depuis `apps/landing/downloads.json` (noms et version, sans changer le code).

Les binaires ne sont pas dans git. Avant le déploiement, les copier dans `apps/landing/public/downloads/`. S'ils manquent, la page le dit au lieu d'ouvrir un lien cassé.

```sh
pnpm install
pnpm --dir apps/landing build
```

La sortie est `apps/landing/dist`.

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
