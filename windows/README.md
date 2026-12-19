# CartoLite for Windows

A desktop viewer for the Canada map and your own CartoLite Worldwide servers. The Windows shell handles server selection, window controls and recovery. Microsoft Edge WebView2 renders each server's live views. You need access to the chosen server. Its operator determines which views are available.

## Install

Choose one download on the [Windows 1.0.0 release](https://github.com/n30nex/CartoLite/releases/tag/windows-v1.0.0). Both include .NET and target Intel and AMD x64 PCs running Windows 10 or 11. If the app reports a missing runtime, install Microsoft's [WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/#download-section) and retry.

* **Setup.exe** installs for your Windows account and adds a Start menu shortcut. Close CartoLite before updating and run the newer setup. Remove it from Windows Settings → Apps.
* **Portable.zip** works without installation. Extract **all** files to a writable folder. Keep `portable.flag` beside `CartoLite.exe` and launch the executable. For updates, extract into a fresh folder and move the old `Data` folder there while the viewer is closed.

The packages have GitHub attestations and SHA-256 checksums. They lack an Authenticode publisher signature, so Windows may display an unknown publisher warning. Download only from this repository. Compare the full hash from PowerShell with the matching line in `SHA256SUMS`.

```powershell
Get-FileHash .\CartoLite-Windows-1.0.0-x64-Setup.exe -Algorithm SHA256
Get-FileHash .\CartoLite-Windows-1.0.0-x64-Portable.zip -Algorithm SHA256
```

With the GitHub CLI, run `gh attestation verify <downloaded-file> --repo n30nex/CartoLite` to check the release provenance.

## Connect a mesh

1. Start with Canada, or select the server name in the toolbar and choose **Add server**.
2. Enter a display name and the root URL for a trusted CartoLite web interface such as `https://mesh.example.org`. No MQTT credentials, API keys or Docker installation are needed. Public addresses require HTTPS. On trusted private networks you can also use a local HTTP address such as `http://192.168.1.10:8080`. HTTP traffic is unencrypted.
3. Choose **Save and open**. Use the view selector inside CartoLite to switch to Netgraph or Terminal where enabled. To switch servers, select another entry and press **Open**. Removing the current entry returns you to Canada.

| Action | Shortcut |
| --- | --- |
| Choose or manage servers | Ctrl+L |
| Reload this page | Ctrl+R or F5 |
| Go back | Alt+Left |
| Toggle full screen | F11 |
| Leave full screen | Esc or the exit strip |

Pin the viewer above other windows with the pushpin. The arrow opens the current page in your default browser. If a server redirects to another domain, enter its final address as the saved server. The viewer keeps top-level navigation on the selected origin and blocks downloads, device permission requests and external protocols.

## Local data

The installed app writes `settings.json` and a separate WebView2 browser profile for each server under `%LOCALAPPDATA%\CartoLite`. Portable mode uses the adjacent `Data` folder. The server list, last choice, window size and pin setting stay local. Web profiles can contain site settings, caches and cookies. Keep them private. Removing a server entry or uninstalling retains this data. To reset everything, close CartoLite and delete only the appropriate data folder.

## Release process

Windows CI builds the self-contained viewer once, checks server settings, launches both distributions against a synthetic loopback server, verifies the Start menu entry and tests uninstall. A `windows-vX.Y.Z` tag matching the project version promotes the successful main commit's packages and publishes checksums, build metadata and GitHub attestations. Windows tags leave the container release stream independent.
