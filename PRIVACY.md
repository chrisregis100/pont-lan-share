# Privacy policy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

## Local network only

Pont operates strictly on the local network (LAN). It transfers files only between devices the user explicitly selects. It runs without internet, without telemetry, without analytics, without cloud servers, and without user accounts.

Nothing in a transfer is uploaded to the publisher. There is no Pont account, no rendezvous server, and no cloud copy of the files. Settings and the transfer history stay on the device.

A transfer starts when the user chooses the files and the destination device, and the person at that device accepts. Pont does not send files to a device the user did not select.

## What stays on the device

- The self-signed certificate created at first launch stays on the device.
- The display name, the download folder, and the other settings stay on the device.
- The transfer history stays on the device, in a local SQLite database.
- Received files are written to the folder the user chose.

## How two devices talk

On the local network, Pont announces itself with UDP multicast (`224.0.0.167`, port 53317) and can scan the local IPv4 subnet. A transfer between two Pont applications uses HTTPS on that same network, on TCP port 53317 by default, with the device's own self-signed certificate. The browser share page is HTTP on the local network, and only while the user keeps that page open. A short token is part of that local address.

Those exchanges stay between the devices on the LAN. They are not relayed through an internet service operated for Pont.

## Windows installer

The NSIS installer asks for administrator privileges (`perMachine`) and adds 3 Windows Firewall rules for local-network discovery and transfer: TCP port 53317, UDP port 53317, and the Pont executable. Uninstallation removes those three rules automatically.

If Microsoft Edge WebView2 is not already installed, that same installer downloads the WebView2 runtime from Microsoft. The person installing Pont requests that step by running the installer. The Pont application does not send the user's files as part of it.

The firewall rules and the other installer behavior are described in [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) and at [https://transfer.regiskiki.me/code-signing-policy](https://transfer.regiskiki.me/code-signing-policy).

## Download page

The download page at [https://transfer.regiskiki.me](https://transfer.regiskiki.me) is a static site. It does not ask for an account. The visitor's browser may request the public GitHub star count from GitHub. That request goes from the browser to GitHub. The Pont application does not receive it, and the page still works when GitHub does not answer.

## Contact

[Régis KIKI](https://github.com/chrisregis100) (`@chrisregis100`) — [https://regiskiki.me](https://regiskiki.me). Security reports go through the private channel described in [SECURITY.md](https://github.com/chrisregis100/pont-lan-share/blob/main/SECURITY.md).
