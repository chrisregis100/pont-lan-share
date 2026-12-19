# Code signing policy

Free code signing provided by SignPath.io, certificate by SignPath Foundation.

This is the code signing policy for Pont. It names who may change the source, who reviews contributions, and who approves a signed release. It also describes how a release build is produced, and which changes the Windows installer makes on the machine.

The same text is published at [https://transfer.regiskiki.me/code-signing-policy](https://transfer.regiskiki.me/code-signing-policy).

## Project

Pont sends files between devices on the same local network. The program is free software under the MIT license. The whole project, including the build scripts and the GitHub Actions workflow, is in one public repository.

- Repository: [https://github.com/chrisregis100/pont-lan-share](https://github.com/chrisregis100/pont-lan-share)
- License: [MIT](https://github.com/chrisregis100/pont-lan-share/blob/main/LICENSE)
- Download page: [https://transfer.regiskiki.me](https://transfer.regiskiki.me)
- Maintainer: [Régis KIKI](https://github.com/chrisregis100) (`@chrisregis100`)

## Project roles

Pont has a single maintainer. The same person is the only committer, the only reviewer, and the only approver.

- Committers / Authors: Régis KIKI (`@chrisregis100`)
- Reviewers: Régis KIKI (`@chrisregis100`)
- Approvers: Régis KIKI (`@chrisregis100`)

Committers and authors may change the source in the public repository. A contribution from anyone else is reviewed by the reviewer above before it is merged. The approver is the person who may approve a release for code signing. There is no second maintainer and no organization team.

## Builds and signing

Signed releases are built from the public MIT repository [https://github.com/chrisregis100/pont-lan-share](https://github.com/chrisregis100/pont-lan-share).

- A release is a Git tag `v*` on that repository.
- GitHub Actions runs the build on official GitHub-hosted runners. The Windows installer is built on `windows-latest`. The workflow is [`.github/workflows/release.yml`](https://github.com/chrisregis100/pont-lan-share/blob/main/.github/workflows/release.yml), which is part of the public source.
- The build uses the source of the tag, including the build scripts and the workflow. No private patch is applied on the way to signing.
- The approver, Régis KIKI (`@chrisregis100`), manually approves each release before it is signed. A release is not signed without that approval.
- The Windows file submitted for signing is the NSIS installer produced by that tagged build (`Pont_<version>_x64-setup.exe`).

SignPath keeps the code-signing key. This repository does not contain a signing certificate or a private key. The submission of an artifact to SignPath is added to the workflow only after SignPath accepts the project. Until that acceptance, the workflow publishes unsigned installers.

## System changes made by the Windows installer

The NSIS installer is the Windows package that changes the system. It requests administrator privileges and adds 3 Windows Firewall rules for local-network discovery and transfer. It does not install a driver, a Windows service, or a scheduled task, and it does not put a certificate of its own into the Windows certificate store.

In [`tauri.conf.json`](https://github.com/chrisregis100/pont-lan-share/blob/main/apps/desktop-mobile/src-tauri/tauri.conf.json) the NSIS `installMode` is `perMachine`. Windows shows a User Account Control prompt, and the installer runs with administrator rights. The program files are installed for all users of the machine. Those rights are what allow the installer to add and later remove the firewall rules.

After the files are copied, [`hooks.nsh`](https://github.com/chrisregis100/pont-lan-share/blob/main/apps/desktop-mobile/src-tauri/windows/hooks.nsh) (`NSIS_HOOK_POSTINSTALL`) adds exactly three inbound firewall rules. Each rule uses profile `any`, so discovery and transfer still work when Windows classifies the Wi-Fi network as Public:

1. **Pont programme** — the Pont executable. This allows the installed program, including local HTTPS transfers and the local browser share page.
2. **Pont TCP 53317** — inbound TCP on port 53317, for encrypted file transfer between Pont devices on the local network.
3. **Pont UDP 53317** — inbound UDP on port 53317, for local-network discovery (multicast `224.0.0.167`).

The person installing Pont sees the administrator prompt before these rules are added. The rules allow traffic on the local network so that devices the user selects can see each other and exchange files.

On uninstall, `NSIS_HOOK_PREUNINSTALL` deletes all three rules. The firewall rules are removed automatically upon uninstallation, together with the application files.

If the Microsoft Edge WebView2 runtime is not already installed, the NSIS installer also downloads and installs it. That is the Tauri default for `webviewInstallMode` (`downloadBootstrapper`, silent). WebView2 is a Microsoft component used to draw the window. When the runtime is already present, the installer does not install it again.

The MSI package (`Pont_<version>_x64_en-US.msi`) does not add these firewall rules.

## Privacy

Pont does not include telemetry. The privacy policy is [PRIVACY.md](PRIVACY.md). The same text is published at [https://transfer.regiskiki.me/privacy](https://transfer.regiskiki.me/privacy).
