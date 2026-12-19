# CartoLite for Windows

A native Rust desktop viewer for Canada, EastMesh, Flatus Lifir and your own CartoLite Worldwide servers. The Win32 shell handles server selection, window controls and recovery. Microsoft Edge WebView2 renders each server's live views. You need access to the chosen server. Its operator determines which views are available.

## Install

Choose one download on the [Windows 1.1.0 release](https://github.com/n30nex/CartoLite/releases/tag/windows-v1.1.0). Both target Intel and AMD x64 PCs running Windows 10 or 11. If the app reports a missing runtime, install Microsoft's [WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/#download-section) and retry.

* **Setup.exe** installs for your Windows account and adds a Start menu shortcut. Close CartoLite before updating and run the newer setup. Remove it from Windows Settings → Apps.
* **Portable.exe** is a single file. Save it in its own writable folder and run it. CartoLite creates a `Data` folder beside the EXE on first use. This contains your settings and WebView2 profiles. No extraction, .NET runtime or additional DLL downloads are needed.

## Upgrading from 1.0.0

Close CartoLite first. For the installed edition, run Setup under the same Windows account. It keeps the existing settings and per-server web data, and removes unchanged application files from the old .NET package.

For the former portable ZIP, put the new EXE in a fresh folder and copy the old **Data** folder beside it. Keep the original until you verify your servers. The new EXE also works directly beside the original Data folder. It needs no `portable.flag` file. For subsequent portable upgrades just replace the EXE. Keep your data private when sharing the application.

## Verify your download

The packages have GitHub attestations and SHA-256 checksums. They lack an Authenticode publisher signature, so Windows may display an unknown publisher warning. Download only from this repository. Compare the full hash from PowerShell with the matching line in `SHA256SUMS`.

```powershell
Get-FileHash .\CartoLite-Windows-1.1.0-x64-Setup.exe -Algorithm SHA256
Get-FileHash .\CartoLite-Windows-1.1.0-x64-Portable.exe -Algorithm SHA256
```

With the GitHub CLI, run `gh attestation verify <downloaded-file> --repo n30nex/CartoLite` to check the release provenance.

## Connect a mesh

1. Canada is selected on a fresh launch. Press **Ctrl+L** to open [EastMesh](https://carto.eastmesh.au/) or [Flatus Lifir](https://move.flatuslifir.is/), or select the server name in the toolbar and choose **Add server**.
2. Enter a display name and the root URL for a trusted CartoLite web interface such as `https://mesh.example.org`. No MQTT credentials, API keys or Docker installation are needed. Public addresses require HTTPS. On trusted private networks you can also use a local HTTP address such as `http://192.168.1.10:8080`. HTTP traffic is unencrypted.
3. Choose **Save and open**. Use the view selector inside CartoLite to switch to Netgraph or Terminal where enabled. To switch servers, select another entry and press **Open**. To remove an entry, select it, choose **Remove**, confirm, then press **Open** to accept the chosen server. Cancel discards changes in the list. The two community examples are added once, and you can edit or remove them. Servers you have already named keep your labels. The viewer only connects to the selected server.

| Action | Shortcut |
| --- | --- |
| Choose or manage servers | Ctrl+L |
| Reload this page | Ctrl+R or F5 |
| Go back | Alt+Left |
| Toggle full screen | F11 |
| Leave full screen | Esc or the exit strip |

Pin the viewer above other windows with **Pin**. **Browser** opens the current page in your default browser. If a server redirects to another domain, enter its final address as the saved server. The viewer keeps top-level navigation on the selected origin and blocks downloads, device permission requests and external protocols.

## Local data

The installed app writes `settings.json` and a separate WebView2 browser profile for each server under `%LOCALAPPDATA%\CartoLite`. Portable mode uses the adjacent `Data` folder. The server list, last choice, window size and pin setting stay local. Web profiles can contain site settings, caches and cookies. Keep them private. Removing a server entry or uninstalling retains this data. To reset everything, close CartoLite and delete only the appropriate data folder.

## Release process

Windows CI builds a single x64 Rust executable with the WebView2 loader linked in. It checks server settings, launches both distributions against synthetic loopback servers, verifies the Start menu entry and tests both uninstallation and upgrade from 1.0.0. A `windows-vX.Y.Z` tag matching the project version promotes the successful main commit's packages and publishes checksums, build metadata and GitHub attestations. Windows tags leave the container release stream independent.
