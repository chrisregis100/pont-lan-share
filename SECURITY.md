# Politique de sécurité

Pont envoie des fichiers sur le réseau local. Un défaut dans le TLS, le jeton de la page navigateur, l’écriture des fichiers ou la découverte peut exposer des données qui ne quittent pas la maison, mais qui restent privées.

## Signaler

Écrivez en privé : [ouvrir un avis de sécurité GitHub](https://github.com/chrisregis100/pont-lan-share/security/advisories/new).

Vous pouvez aussi passer par [regiskiki.me](https://regiskiki.me). N’ouvrez pas d’issue publique pour une faille exploitable, et n’y joignez pas de fichier personnel.

Indiquez la version (`0.1.0` aujourd’hui, ou le commit), le système, et de quoi reproduire le problème. Nous répondons dès que le rapport est lu. Nous ne versons pas de prime.

## Portée

En portée : le certificat et l’épinglage TLS, le code affiché, le jeton de la page navigateur, l’acceptation d’un envoi, l’écriture dans le dossier de réception, la découverte sur le réseau local.

Hors portée : les avertissements Windows SmartScreen et macOS Gatekeeper sur des installeurs non signés, un réseau Wi‑Fi déjà hostile, et le fait qu’un appareil du même réseau local puisse voir une annonce.

## Ce qui est assumé

Ces points sont connus. Les signaler ne corrige pas un oubli :

- Les installeurs ne sont pas signés avec un certificat d’éditeur payant.
- Entre deux applications, le transfert est en HTTPS avec un certificat auto-signé, créé sur l’appareil. Une annonce du réseau est épinglée tout de suite. Un ajout par IP, QR ou balayage accepte le certificat à la première poignée de main, puis l’épingle. Le code à 4 caractères (le début de l’empreinte SHA-256) sert à comparer les deux écrans.
- La page navigateur est en HTTP clair, uniquement sur le réseau local, parce qu’un navigateur refuse le certificat auto-signé. Le jeton fait 8 caractères et figure dans l’adresse.
- Il n’y a pas de compte, pas de serveur de rendez-vous, et pas de télémétrie dans l’application.

## Versions

La version publiée est celle de `apps/desktop-mobile/src-tauri/tauri.conf.json` (aujourd’hui `0.1.0`). Seule cette ligne est maintenue.

## English

Report a vulnerability in private via [GitHub security advisories](https://github.com/chrisregis100/pont-lan-share/security/advisories/new). Do not open a public issue. Unsigned installers, the local HTTP browser page, and trust-on-first-use for a manual add are known and described above.
