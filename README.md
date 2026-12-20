# CartoLite Canada

[What changed in 0.34.1](docs/releases/0.34.1.md) · [Connect MeshMapper directly](#direct-meshmapper-setup) with a regional key.

**See and hear the Canadian MeshCore network in motion.**

[Open the live map](https://carto.canadaverse.org/) · [Windows 1.1.0](#windows-desktop) · [Android app](https://canadaverse.org/cartolite/) · [Latest server release](https://github.com/n30nex/CartoLite/releases/latest) · [Host your own mesh](https://github.com/n30nex/CartoLite-Server)

CartoLite turns the Canada MQTT feed into a compact live map, an interactive topology diagram and a customisable Terminal. Packets animate only when observed. Retained routes show confirmed links.

[Repeater details](docs/repeater-inspector.md) lets you search neighbours, compare distances and inspect links. Connect MeshMapper, Beacon or both for optional radio and site records.

<p align="center"><a href="docs/visual-assets.md"><img src="web/public/cartolite-cover.jpg" width="680" alt="CartoLite Canada under the northern lights, with a tower above a glacial lake"></a></p>

<details>
<summary>See the map with sample traffic</summary>

![CartoLite map with scope controls](https://github.com/n30nex/CartoLite/releases/download/v0.32.0/scope-focus-1280.png)

*Screenshots use synthetic traffic. [More screenshots and verification](https://github.com/n30nex/CartoLite/releases/latest).*

</details>

## Windows desktop

[Installer (2.66 MB)](https://github.com/n30nex/CartoLite/releases/download/windows-v1.1.0/CartoLite-Windows-1.1.0-x64-Setup.exe) · [Portable EXE (661 KB)](https://github.com/n30nex/CartoLite/releases/download/windows-v1.1.0/CartoLite-Windows-1.1.0-x64-Portable.exe) · [1.1.0 release notes and checksums](https://github.com/n30nex/CartoLite/releases/tag/windows-v1.1.0)

The Rust viewer opens Canada by default. Press **Ctrl+L** to switch to EastMesh or Flatus Lifir, or add your own Worldwide server. Requires Windows 10 or 11 x64 and Microsoft WebView2.

For portable use, save the single EXE in a writable folder. When upgrading, keep your existing `Data` folder beside it to retain saved servers and settings. Both downloads are unsigned. [Setup, verification and keyboard shortcuts](windows/README.md).

## Choose a view

| View | What you can do |
|---|---|
| **Map** | Watch confirmed hops on a geographic map. Explore terrain, buildings, heatmaps and optional 3D. |
| **Netgraph** | Follow the topology with recognizable geographic groups, optional 3D, region filters and draggable region layouts. |
| **Terminal** | Explore the same traffic in Braille, ASCII, pixel or cel-shaded styles with your own colours and fonts. |

Open the current view button to switch destinations. Select a station first to carry it across views. Netgraph shows stations with confirmed connections. Use **3D** for terrain or to orbit the graph.

<p>
  <img src="https://github.com/n30nex/CartoLite/releases/download/v0.32.0/find-map.png" width="49%" alt="Searching for a station on the map">
  <img src="https://github.com/n30nex/CartoLite/releases/download/v0.32.0/netgraph-inspected-traffic.png" width="49%" alt="Inspecting a station in Netgraph">
</p>

## Read live activity

The counter at the top left tracks packets received during this visit. The arcs light up on new traffic. On Map and Netgraph, a glint follows the packet, a ripple marks each relay and a ring marks arrival. Retained links stay still. Choose **Calm** or **Minimal** under **Display** for fewer effects.

<p>
  <img src="https://github.com/n30nex/CartoLite/releases/download/v0.32.0/live-signal.png" width="49%" alt="Live packet counter and signal arcs">
  <img src="https://github.com/n30nex/CartoLite/releases/download/v0.32.0/signal-views.png" width="49%" alt="View picker in version 0.32.0">
</p>

## Preview your settings

Compare the map styles and layers, then fine-tune lines, glow and trails in the route sample. The previews are silent. In Netgraph the top-down view follows your region spacing and placement. In Terminal the sample combines your colours, fonts and characters.

<p>
  <img src="https://github.com/n30nex/CartoLite/releases/download/v0.32.0/layer-picker.png" width="49%" alt="Map layer illustrations and style swatches">
  <img src="https://github.com/n30nex/CartoLite/releases/download/v0.32.0/route-picker.png" width="49%" alt="Route presets and line preview">
</p>
<p>
  <img src="https://github.com/n30nex/CartoLite/releases/download/v0.32.0/graph-picker.png" width="49%" alt="Top-down preview of Netgraph regions and links">
  <img src="https://github.com/n30nex/CartoLite/releases/download/v0.32.0/terminal-swatches.png" width="49%" alt="Terminal palette swatches and sample scene">
</p>

## Everyday controls

Open **Find** at the upper right or press **/** to search for a node. The dock keeps **Follow**, **3D** and **Sound** within reach. Open a tip in Layers or Display for more detail. Press **Escape** to close the tip and keep editing.

**Follow → Ignore** skips the selected nodes in every Follow area. Pick a node from the current activity, search by label or use **Ignore in Follow** on its card. **Allow** and **Clear list** undo the choice. This browser remembers the list for this site. Packets still animate and sound as usual.

- **Find, inspect and follow:** search public node names, inspect confirmed neighbours and routes, or use ten-second Live Follow with a countdown, area/node scopes and Hold/Next controls.
- **Make it yours:** Aurora, Glacier, Ember and Violet interface palettes; light/dark panels; Night, Daylight and Streets scenes; six route presets and advanced line controls. Terminal has its own colour/font studio.
- **Scopes** highlights visible stations. Select a scope in the legend and compare local activity with published and planning boundaries.
- **Hear the mesh:** [31 opt-in sound voices](docs/sound-voices.md), including Dial-up Modem, with preview and volume controls. Only eligible visible live hops make sound.
- **Phone-friendly:** one compact view picker, coordinated sheets, touch controls, reduced-motion support and recovery after sleep or a lost connection.
- **A small service:** one Go process, bounded memory and one atomic topology checkpoint. No database, accounts, chat, visitor analytics or persistent packet history.

Canada adds maintained MQTT region coverage, detailed region outlines and a local legend. Map uses CARTO vector tiles; relief uses Mapzen and buildings use OpenFreeMap, with attribution retained.

The **Canada-only Android app** adds immersive display, keep-awake, native settings and launcher shortcuts for Netgraph and Terminal. [Download the signed APK](https://canadaverse.org/cartolite/).

## Hosting

For another local or national mesh, use **[CartoLite Server](https://github.com/n30nex/CartoLite-Server)**: key-free maps, optional pages and published AMD64/ARM64 images.

This repository powers the Canadian instance. Its published image is `ghcr.io/n30nex/cartolite` for `linux/amd64`. Follow the [Canada deployment guide](docs/deployment.md) to configure the existing edge/origin setup, MQTT subscription, exact image digest and persistent data volume. No build tools are needed on the server.

CartoLite is an **MQTT client, not a broker**. A reachable MeshCore broker and its subscription details are required; installing CartoLite does not open an MQTT listener on port 1883. Operator logs are available with `docker compose logs --tail=100 cartolite` from the installation directory.

## Direct MeshMapper setup

CartoLite can show a repeater’s radio, antenna, power, site height, reported scopes and measured mobile distances **without Beacon**. MQTT still supplies the map and links.

1. Ask your [MeshMapper regional or group admin](https://wiki.meshmapper.net/api-keys/) for an **integration key** with Repeaters access and the matching region or group subdomain. Publishing observer data alone does not grant read access.
2. Use the [0.34.1 Compose file](https://github.com/n30nex/CartoLite/releases/download/v0.34.1/compose.yml). On upgrade, keep your existing `.env`, volume and custom settings. Pin `CARTOLITE_IMAGE` to the image digest from the release manifest. If you maintain your own Compose file, pass both new variables through to the service.
3. Edit the private `.env` beside `compose.yml`. For a site at `abc.meshmapper.net`, use `abc`. Replace both example values. A blank `BEACON_ORIGIN` disables Beacon.

```dotenv
MESHMAPPER_REGION=abc
MESHMAPPER_API_KEY=replace_with_your_integration_key
BEACON_ORIGIN=
```

4. Apply the settings from the Compose directory.

```sh
chmod 600 .env
docker compose pull
docker compose up -d --force-recreate cartolite
docker compose ps
```

5. Open a matching repeater and choose **Repeater details** → **Radio & site**. Look for **MeshMapper · Direct**. If the lookup fails, check `docker compose logs --tail=50 cartolite` and confirm the region and permissions with the key issuer. Never post your key or resolved Compose configuration.

Leave both MeshMapper fields empty to disable direct reads. Canada defaults to Beacon when `BEACON_ORIGIN` is omitted. A key **without** a region retains Canada’s scheduled catalogue mode. Choosing a region switches off that importer and clears its previous provider evidence while preserving MQTT observations. See [lookup limits and troubleshooting](docs/repeater-inspector.md#operator-settings).

## Repeater scopes

Map → Layers → Map details → **Repeater scopes** shows native repeat reports in
1h, 6h or 24h windows. Select a visible-area legend row to highlight or isolate
members, and inspect a node for proportions, timestamps and separately labelled
reported configuration. Settings stay on this device; **Copy scope link** shares
exact, case-sensitive focus and window settings.

Color requires one largest observed repeat count. Ties, missing evidence,
unresolved scoped traffic and palette overflow stay neutral. Reports can include
several observers of one transmission; they are not RF airtime or unique packet
counts. Windows include the current partial UTC hour, with coverage gaps stated.
Filtering markers does not claim that a connection carried a particular scope.

Canada optionally uses a cached backend MeshMapper catalogue for names and
reported/default metadata. Its key stays on the server, and provider totals
never become native repeat counts.

## Privacy and scope

Public data contains sanitized node labels, locations and confirmed topology. It does **not** expose keys, observer identities, raw paths, packet hashes, payloads, message text, credentials or resolver details. Route interpretation stays fail-closed; terrain and diagram heights are visual context, not radio coverage or antenna measurements. See [privacy](docs/privacy.md), [public API v2](docs/public-api.md) and [security reporting](SECURITY.md).

## Development and releases

Maintainer builds, tests, lockfile refreshes, screenshots and releases run in **GitHub Actions**. The toolchains are Node **24.22.1 LTS**, Go **1.27.5** and Playwright **1.61.1** with its matching pinned browser image. CI covers all npm dependencies, Go tests/vet/race, synthetic MQTT and privacy checks, browser/mobile rendering, long-session and performance checks, and container scanning.

The CI workflow's **Refresh dependency lockfiles** option exports a patch tied to its source commit for review. It does not run the qualification suite or publish an image. Apply the reviewed patch on the same branch, then run normal PR CI. See the [maintenance review](docs/maintenance-2026-10-26.md).

Green `main` publishes an attested `sha-<full-commit>` candidate. Versioned releases promote that tested digest without rebuilding and include installation files, a manifest, checksums and Actions screenshots.

Canada CI also checks the Android shell on API 26 and 36. A web release does not imply a newly signed APK or a new physical-device acceptance check.

## Documentation

[Deployment](docs/deployment.md) · [Operations and recovery](docs/operations.md) · [Architecture](docs/architecture.md) · [Data sources](docs/data-sources.md) · [Netgraph](docs/netgraph.md) · [Terminal](docs/terminal-view-plan-2026-10-17.md) · [Android](docs/android.md) · [Roadmap](docs/roadmap.md)

[MIT licensed](LICENSE).
