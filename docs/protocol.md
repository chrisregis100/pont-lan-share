# Protocole Pont

Pont parle le protocole public LocalSend v2.2 sur le réseau local. La spécification de référence est <https://github.com/localsend/protocol>. Ce document décrit ce que cette implémentation envoie vraiment.

Licence : le code de Pont est original (MIT). L'application LocalSend est GPL-3.0 et n'est pas réutilisée. Seuls les noms de champs du protocole public sont repris, pour qu'une compatibilité ultérieure reste possible.

Rien ne sort du réseau local. Il n'y a pas de compte ni de serveur de rendez-vous.

## Découverte

Adresse multicast : `224.0.0.167:53317` (UDP).

Chaque appareil visible envoie cette annonce environ toutes les 2 secondes :

```json
{
  "alias": "PC de Régis",
  "version": "2.0",
  "deviceModel": "Linux",
  "deviceType": "desktop",
  "fingerprint": "a3f1c0…64 caractères hex…",
  "port": 53317,
  "protocol": "https",
  "download": true,
  "announce": true
}
```

`deviceType` vaut `mobile`, `desktop`, `web`, `headless` ou `server`. `fingerprint` est le SHA-256 hexadécimal du certificat (64 caractères). Pont ignore les annonces qui ne sont pas en `https` ou dont l'empreinte n'a pas 64 caractères hex, et il ignore sa propre empreinte.

Quand `announce` est `true`, le receveur répond par `POST /api/localsend/v2/register` (même corps). Si ce POST échoue, il renvoie une annonce UDP avec `announce: false`.

Un pair vu seulement en multicast disparaît après 12 secondes sans nouvelle. Un pair ajouté à la main n'est pas retiré.

`visible: false` coupe les annonces. `POST /register` répond alors `404`. `GET /info` continue de répondre, pour l'ajout manuel.

### Repli

Si le multicast ne suffit pas :

1. Balayage HTTP(S) des adresses IPv4 du `/24` de la machine, hors elle-même, concurrence 48, port `53317` seulement. Un second Pont sur un autre port se trouve par le multicast (l'annonce porte le vrai port) ou par une IP saisie avec le port.
2. Ajout manuel `192.168.1.20` ou `192.168.1.20:53318`.
3. QR Pont (ce n'est pas un champ LocalSend) :

```json
{
  "v": 1,
  "alias": "PC de Régis",
  "ip": "192.168.1.24",
  "port": 53317,
  "fingerprint": "a3f1c0…",
  "protocol": "https"
}
```

mDNS n'est pas implémenté.

## Sécurité

Au premier lancement, Pont écrit un certificat auto-signé (rcgen) dans son dossier de données. Le nom couvre `localhost`, `pont.local` et `127.0.0.1`. La clé est en PEM, mode `0600` sur Unix.

Le code de confiance affiché (par exemple `A3F1`) est les 4 premiers caractères hexadécimaux de l'empreinte, en majuscules. L'écran de demande montre le code de l'expéditeur à côté du code local, pour que la personne puisse les comparer.

Confiance :

- Annonce multicast : le client épingle l'empreinte annoncée. Un certificat différent fait échouer le TLS.
- Ajout par IP, QR ou balayage : la première poignée de main accepte le certificat, puis Pont l'épingle. Les envois suivants refusent un changement.
- `POST /register` retient l'empreinte déclarée dans le JSON et l'adresse IP source. Le TLS de Pont ne présente pas le certificat client. L'envoi ultérieur épingle l'empreinte retenue : une annonce mensongère échoue au moment du transfert, pas au moment de l'inscription.

Le code PIN LocalSend (`401`) n'est pas dans le MVP.

## Transfert

Le receveur héberge le serveur HTTPS. Un seul envoi entrant à la fois : le suivant reçoit `409`.

Les octets circulent par blocs de 64 Kio. L'expéditeur calcule le SHA-256 en lisant le fichier, sans le charger. Le receveur écrit `nom.pontpart`, vérifie la taille et le condensat, puis renomme.

### `GET /api/localsend/v2/info`

Réponse : l'annonce de l'appareil, sans le champ `announce`.

### `POST /api/localsend/v2/register`

Corps : annonce de l'appelant. Réponse : annonce du receveur.

`400` si le JSON est illisible. `404` si l'appareil est invisible.

### `POST /api/localsend/v2/prepare-upload`

```json
{
  "info": {
    "alias": "iPhone de Awa",
    "version": "2.0",
    "deviceModel": "iOS",
    "deviceType": "mobile",
    "fingerprint": "7c2e…",
    "port": 53317,
    "protocol": "https",
    "download": true
  },
  "files": {
    "f1": {
      "id": "f1",
      "fileName": "notes-cours.pdf",
      "size": 1048576,
      "fileType": "application/pdf",
      "sha256": "abdc…64 hex…",
      "preview": null
    }
  }
}
```

Un texte est un fichier `text/plain`. `preview` porte le début du message, et le nom est dérivé de la première ligne avec le suffixe `.txt`.

Le receveur affiche la demande et attend au plus 120 secondes. Si « toujours demander » est désactivé, il accepte seul.

Réponse `200` :

```json
{
  "sessionId": "6f1c…",
  "files": { "f1": "jeton-aléatoire" }
}
```

| Code | Sens |
| --- | --- |
| 400 | JSON illisible, ou liste de fichiers vide |
| 403 | Refus, ou délai dépassé |
| 409 | Un autre envoi est déjà en cours |
| 500 | Session impossible à créer |

### `POST /api/localsend/v2/upload?sessionId&fileId&token`

Corps : octets du fichier, en flux. L'adresse IP doit être celle qui a appelé `prepare-upload`.

`200` quand le fichier est rangé. `400` si la session, le fichier, la taille ou le jeton ne correspondent pas. `403` si l'IP n'est pas celle de la préparation. `422` si le SHA-256 reçu ne vaut pas celui annoncé. `500` si l'écriture échoue.

Le jeton est comparé en temps constant.

### `POST /api/localsend/v2/cancel?sessionId`

`200`. La session est fermée et le fichier partiel supprimé. Un envoi déjà terminé n'est pas défait.

Une session sans activité est abandonnée au bout de 10 minutes.

### Téléchargement inverse

Présent pour coller à la spec, utilisé surtout par les tests et un futur mode « le receveur tire les fichiers » :

- `POST /api/localsend/v2/prepare-download` — même idée que la préparation, mais le pair distant servira les octets.
- `GET /api/localsend/v2/download?sessionId&fileId` — flux du fichier déjà accepté.

L'interface actuelle pousse les fichiers (`prepare-upload` + `upload`). Elle n'appelle pas ces deux routes.

## Page navigateur

Propre à Pont. HTTP clair, parce qu'un navigateur refuse le certificat auto-signé. Un autre port éphémère que le HTTPS.

Le jeton de session fait 8 caractères et figure dans le chemin. Un mauvais jeton répond `401`.

| Route | Rôle |
| --- | --- |
| `GET /s/{token}` | Page française, réception et envoi |
| `GET /s/{token}/api/manifest` | Liste des fichiers proposés par l'hôte |
| `GET /s/{token}/api/files/{id}` | Téléchargement d'un fichier |
| `POST /s/{token}/api/upload` | `multipart/form-data`, champ `file`, en flux |

Un envoi depuis le navigateur passe par la même confirmation que `prepare-upload` (l'alias affiché est « Navigateur »). Le fichier n'est renommé qu'après l'acceptation. Le code de confiance montré est celui de l'hôte.

Le QR Wi-Fi, quand le point d'accès existera, suit `WIFI:T:WPA;S:{ssid};P:{mot de passe};;`. Le MVP ne le génère pas : le plugin Android n'est pas enregistré, et les autres plateformes ne créent pas de point d'accès.

## Hors protocole

L'historique (SQLite) et les réglages restent sur l'appareil. Ils ne circulent pas.
