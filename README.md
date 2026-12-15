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

Pare-feu : au premier envoi, le système demande d'autoriser Pont sur le réseau local. Sur Windows, `scripts/windows-firewall.ps1` ouvre le TCP du port HTTPS et l'UDP 53317.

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

## Ce qui est volontairement un squelette

- Point d'accès Android : interface + plugin Kotlin non enregistré. `direct_connection_plan()` renvoie `implemented: false`.
- iOS et macOS : instructions manuelles (Partage de connexion). Le système n'autorise pas une application à créer le point d'accès.
- Windows : même écran, avec un TODO pour un prototype de point d'accès mobile.
- Dossiers : le bouton existe et explique que l'envoi de dossiers arrive ensuite.
- mDNS, code PIN, favoris, reprise : plus tard.
