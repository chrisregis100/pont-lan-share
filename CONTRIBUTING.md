# Contribuer à Pont

Merci de prendre le temps. Pont est un petit outil : un retour précis vaut mieux qu’une longue proposition.

Le code est sous [licence MIT](LICENSE). Le [code de conduite](CODE_OF_CONDUCT.md) s’applique aux échanges.

## Avant de commencer

- Lisez le [README](README.md) et, si le changement touche le réseau, [docs/protocol.md](docs/protocol.md).
- Cherchez si une [issue](https://github.com/chrisregis100/pont-lan-share/issues) existe déjà.
- Pour une faille de sécurité, suivez [SECURITY.md](SECURITY.md). N’ouvrez pas d’issue publique.

Les GitHub Discussions ne sont pas activées. Les questions, idées et retours passent par les issues.

## Signaler un bug

[Ouvrez une issue](https://github.com/chrisregis100/pont-lan-share/issues/new/choose) avec le modèle Bug.

Indiquez le système (Windows, macOS, Linux, Android ou navigateur), la version de Pont, ce que vous avez fait, ce que vous attendiez, et ce qui s’est passé. N’y joignez pas les fichiers que vous transfériez.

## Proposer une idée

Même formulaire, modèle Idée. Décrivez le problème avant la solution. Les dossiers, le code PIN, les favoris et la reprise d’un envoi interrompu sont déjà notés comme hors du MVP : une issue sert à en discuter, pas à les promettre.

## Environnement

Node 22, pnpm 10, Rust stable. Sur Linux, WebKitGTK 4.1 et GTK 3 (voir la [doc Tauri](https://tauri.app/start/prerequisites/)).

```sh
pnpm install
pnpm test
```

`pnpm test` lance les tests de l’interface et `cargo test --workspace`.

La page publique :

```sh
pnpm --dir apps/landing build
```

Le détail du bureau, d’Android et des installeurs est dans le README. iOS ne se compile pas ici : il faut un compte Apple Developer payant.

## Pull request

- Une idée par pull request.
- Décrivez le pourquoi, pas seulement la liste des fichiers.
- Ajoutez ou mettez à jour un test quand le comportement change.
- Ne commitez pas de secret, de keystore, ni d’installeur (`apps/landing/public/downloads/` reste vide dans git).
- Le français du dépôt est le français du README. La page publique tutoie ; gardez ce ton dans `apps/landing` seulement.

## English

Pont is local file transfer, MIT licensed. Open an issue before a large change. Security reports go through [SECURITY.md](SECURITY.md), not a public issue. GitHub Discussions are not enabled.

```sh
pnpm install
pnpm test
pnpm --dir apps/landing build
```

One idea per pull request. Say why the change exists. Add a test when behavior changes. Do not commit secrets or installer binaries.
