# Browser and Android app privacy

CartoLite publishes only schema v2 node, route, status, and sanitized packet-kind data. Full public keys, observer keys, raw paths, packet hashes, packet payloads, message text, credentials, resolver reasons, and visitor analytics remain outside the public response and event stream.

The Node Finder searches the public node labels already present in `/api/state`. Queries never leave the browser and are neither logged nor persisted. Duplicate labels stay distinct internally by opaque public node ID, but the Finder and inspector do not expose public or private keys.

The browser stores only these visitor choices:

- separate versioned desktop and mobile map views;
- layer choices including Clusters, Topography, and 3D, plus route-window and legend preferences;
- `{enabled, volume, scene}` under `cartolite:sound:v2`.

Netgraph and CartoLite Labs use the same `/api/state` and `/api/events` public boundary as the map. Netgraph derives only a deterministic topology layout and stores only its route-window choice; labels searched in Finder remain in memory and queries are never sent or persisted. Its MeshCore.ca partition and registry are bundled content-hashed assets fetched from CartoLite's own origin; node coordinates and visitor data are never sent to MeshCore.ca. Labs derives hop count, distance, bearing, recent route reuse, bounded session rates, and temporary Village grouping in memory. Neither view connects to MQTT, persists the packet stream, logs events to the console, adds analytics, or contacts a new third party. Pond and Meadow artwork is bundled into CartoLite as inert content-hashed WebP files. Loom and Village sound characters, changing experiments, pausing, resetting, and exhibition mode are session-only choices. The synthetic demo mode uses invented fixtures and makes no live API request.

The v1 sound record is read only for migration to the Aurora scene. Remembered sound still shows **Tap to Resume** and cannot create or resume an `AudioContext` before a user gesture. Inspector selection and Finder queries are session state only.

The node inspector uses DOM text nodes for labels and route context. Public labels are never inserted as HTML.

New Map views enable Topo by default. The browser requests Mapzen elevation tiles for the visible area from `elevation-tiles-prod.s3.amazonaws.com`. The provider receives the visitor’s network address and requested tile coordinates. CartoLite adds no traffic data, browser keys or visitor identifiers. Turn off both Topo and 3D to stop new elevation requests. Terminal starts with both off. CARTO supplies vector geography. The optional region partition is served locally.

The Android app requests only `INTERNET` and `ACCESS_NETWORK_STATE`, both normal permissions with no runtime prompt. It disables cookies, cleartext traffic, file and content access, cloud backup, device transfer, JavaScript bridges, and all WebView permission requests. Top-level navigation stays on the exact CartoLite HTTPS origin; deliberate external web links open in the visitor's browser. The APK contains no MQTT credentials, CARTO key, live state, visitor identifier, or update tracker.

## Optional regional records

When configured, CartoLite requests a regional MeshMapper repeater export on demand. MeshMapper receives the server address, time and integration credential over HTTPS. It receives no selected station identifier or browser headers. CartoLite matches records privately in memory and omits identity keys, exported coordinates, notes, administrator names and uploaded neighbour tables. See [directory privacy and caching](repeater-inspector.md#operator-settings).
