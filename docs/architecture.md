# Architecture

See the [traffic and motion audit](traffic-motion-audit-2026-12-16.md) for direct and TRACE evidence rules, loading behaviour and upgrade limitations.

CartoLite is designed around a single bounded event loop rather than a database-backed application platform.

```text
MeshCore MQTT
      |
 bounded ingest channel
      |
 single-owner engine ---- atomic /data/state-v1.json (internal schema)
      |
 normalized public v2 projection
      +---- GET /api/state
      +---- GET /api/events (SSE)
      +---- embedded MapLibre map
      +---- embedded Canvas2D Netgraph
      +---- Terminal document and on-demand glyph renderer
```

The engine alone owns nodes, observers, prefix indexes, routes, sequence numbers, and counters. Each route retains only its newest sanitized packet kind and one activity scalar capped at 64 with a 15-minute half-life; there is no traffic history. MQTT callbacks decode and enqueue bounded input. Slow SSE clients are disconnected, so they cannot apply backpressure to ingest. Dirty public state is serialized at most once per second. Routes reference node IDs instead of embedding repeated endpoint objects.

## Route truth

A public route exists only when every path prefix selects exactly one forwarder-capable node in the same allowlisted region and each segment has coordinates and RF evidence. Duplicate or ambiguous prefixes, non-forwarder roles, missing coordinates, missing RF evidence, non-trace four-byte paths, and distance-gated segments fail closed. Unresolved activity produces an observer aura, never an invented line.

## Durable state

The checkpoint contains current sanitized topology plus private resolver keys required to recover it. It contains no packet or event history, message text, credentials, or live capture. Dirty state is saved at most once every five minutes and again during a clean shutdown. Before each save, routes older than 24 hours are removed and nodes that have been unreferenced for more than 30 days are removed. Writes use a same-directory temporary file, fsync, mode `0600`, and atomic rename. A failed write keeps the checkpoint dirty for retry and fails readiness. Corrupt or incompatible existing state is an explicit startup error, not silently discarded state.

## Client recovery

`/api/state` is authoritative. SSE supplies low-latency deltas and retains a bounded 4,096-event replay window. The browser reconnects with its `bootId` and last applied sequence; a changed boot, sequence gap, expired cursor, or `reset` event triggers one state refresh. Snapshot recovery updates topology without replaying animations.

The browser batches route events for one second and resolves endpoint IDs through its node index. Nodes and heat use incremental MapLibre GeoJSON updates. Stable route data has no visual count ceiling: every valid route in the complete 24-hour public topology remains an exact straight geographic segment at every zoom. Route generation runs in time-budgeted slices and coalesces live updates into one refresh at most every eight seconds. Every zoom uses batched WebGL stroke geometry, with a relative coordinate origin to retain precision during close inspection. These strokes are part of the map scene, so pan, zoom, pitch, and resize cannot cause screen-relative route drift, and switching Routes does not retessellate thousands of GeoJSON features. The selected node keeps a small native MapLibre source for connected-route emphasis; terrain hit tests use the projected stroke geometry inside the active age window. The custom route layer recreates its GPU resources after a restored WebGL context. A one-minute clock moves routes across age bands and removes expired routes. A minimal CARTO vector style supplies land, water, boundaries, roads, and place labels below the live overlays. National scale starts with clusters, six packet-kind heat layers, and a 15-minute automatic route window. A separate unclustered node source lets visitors reveal individual nodes at every zoom without reloading topology. The heat summary keeps the 600 strongest active-node weights and assigns each hotspot its strongest recent packet kind. Mapzen `raster-dem` data supplies attributed hillshade and 3D terrain beneath the live overlays; it is elevation input, not a raster basemap fallback. The complete node and route topology remains available to route rendering, live processing, packet animation, and sound. The window expands through one hour and six hours to 24 hours at local detail. The optional MeshCore.ca national partition and registry are fetched from CartoLite's own content-hashed assets only when Regions is enabled. A persistent dedicated Web Worker fails closed unless the exact registry version, matching 193-tag sets, and all 381,683 finite closed-ring vertices remain valid. It supplies stable feature IDs and unchanged Polygon and MultiPolygon features to a zero-tolerance native MapLibre source. This geographic overlay is static: the map does not resolve live endpoint regions, mutate polygon feature state, or create OUT and IN label markers.

Canvas2D owns only event-driven packet motion: a sharp coloured core, short tapered glow, restrained trailing sparks, protocol signature, relay handoff, endpoint light, observer pings, six-second node wakes, and 45-second sparkling route residue. All travel uses the same straight projected segment as the MapLibre historical route. A route spanning at least 75 km receives a bounded DX presentation: stronger colour-faithful live emphasis and a compact head marker, with no change to its timing, geometry, or sound. The geographic map uses endpoint distance only as a visual long-haul candidate and never adds regional direction labels. Completed route glow uses its own offscreen bitmap buffer, while sparkles and node wakes stay on the display-cadence canvas. Every visible route keeps its travel and relay cues at the browser's animation-frame cadence; narrow, coarse-pointer, or heavily active views reduce only secondary detail, residue capacity, and pixel ratio. Effects wholly outside the viewport remain discarded. Hiding historical routes never hides recent packet motion. Live Follow frames valid activity, holds each activity card for ten seconds, and then moves to queued activity with nearby events preferred; selecting a node narrows Follow to traffic touching that node, and manual map interaction pauses it with a Resume action. The saved viewport uses browser-local storage and never leaves the visitor's device.

Route sonification is opt-in and visitor-local. The browser stores only `{enabled, volume, scene}` under `cartolite:sound:v2` and never creates or resumes its native Web Audio context without a fresh user gesture. Remembered sound therefore starts as Tap to Resume. The enabling gesture starts one zero-gain buffer frame synchronously before the first await so Android Chrome unlocks its output; this source is silent and does not alter the one-oscillator-per-visible-hop contract. All 31 sound voices use cached native `PeriodicWave` definitions with deterministic packet, route, and hop variation. Every public route segment crossing the exact viewport becomes one articulation and one oscillator, scheduled with the same distance-weighted handoff timeline as its Canvas2D animation and panned from its on-screen midpoint. Burst density shortens and softens envelopes but never discards a visible hop. Off-screen hops and observer-only events are silent, and hiding the page stops active sound. No audio, query, visitor telemetry, or expanded packet fields leave the browser.

The browser maintains a node-to-route adjacency index as topology deltas arrive. Inspector and selected-route work therefore scales with one node's degree instead of the complete route set. Desktop uses a camera-stable native MapLibre popup; phones use a bounded bottom sheet. The Node Finder ranks matching public labels entirely in memory and discards its query. Desktop and mobile view preferences use separate versioned browser keys. A restored view is accepted only when its bounds contain a node active in the last 24 hours; otherwise CartoLite returns to the live activity home view. Layer visibility, route window, and legend state use a separate versioned browser-local preference. On phones, Finder, secondary map layers, and the route-age window stay in one compact disclosure while status, Follow, Sound, and Home remain directly available.

On supported coarse-pointer and phone layouts, CartoLite requests the native screen wake lock while the document is visible, releases it when hidden, and reacquires it on return. Visibility restoration, back-forward cache restoration, and network reconnection all use the existing single-flight recovery path: fetch a no-store state snapshot, atomically replace browser state, close the old EventSource, and reconnect from the refreshed boot and sequence cursor.

## Netgraph runtime

`/netgraph/` is a third Vite HTML entry embedded in the same Go binary. It consumes the existing `LiveStore` and `LiveFeed`; there is no topology endpoint or second subscription. Before the first public layout, a Web Worker resolves Canadian node coordinates against the same 193-leaf MeshCore.ca partition used by the main map and returns only node-to-area assignments. Nodes outside the Canadian partition use a small nearby-metro fallback catalogue. The deterministic, screen-filling layout groups every connected node around its region seed with enlarged spacing, so transient long-distance routes cannot merge Waterloo, Hamilton, Toronto, or other local meshes. Packet-count and last-heard updates repaint the static graph without moving it. Recovery snapshots reuse the already-loaded worker dataset, and camera interaction never triggers force simulation or topology jitter.

The static topology and transient traffic use separate Canvas2D layers. All active-window routes remain individual straight links with no visual count cap or trunk representation; inter-area history uses a quieter dashed stroke without changing route membership. Packet cores, tapered trails, sparks, handoffs, destination shimmer, observer wakes, and 45-second residue share the geographic map's packet timing and colour vocabulary. Netgraph alone turns its exact area assignments into bounded packet-coloured LOCAL, OUT, and IN label pulses; long-distance cross-region traffic receives the DX label and stronger area halo. The shared sonifier uses endpoint-aware screen projection so each visible Netgraph hop retains one note and off-screen hops remain silent. Search uses downloaded public labels only; the inspector uses the indexed adjacent routes of the selected node.

## Three views

Map and Terminal share a document template, snapshot request and feed lifecycle. Terminal loads its own glyph renderer. Netgraph loads its geographic layout separately. The view picker carries the selected public node between destinations. Retired links return to Map without loading an old renderer.

## Android shell

The Android app is one native `Activity` containing a hardened WebView for the exact `https://carto.canadaverse.org` origin. It adds no application backend, API, state store, JavaScript bridge, analytics SDK, or downloaded media. Android owns immersive window presentation, the keep-screen-on flag, secure external-link handoff, connection recovery UI, and lifecycle/network resume signals. The web client continues to own map rendering, live state, SSE, preferences, animation, and Web Audio. Release links are associated through the public signing certificate in `/.well-known/assetlinks.json`; debug certificates are never trusted by production.

## Terrain-aware motion

The same custom stroke layer renders flat and terrain views. It retains every confirmed route and age band; terrain changes rebuild only the needed projected geometry. No duplicate terrain-history layer or route texture is maintained.

Confirmed hops use bounded adaptive terrain sampling with explicit geographic progress. Date-line breaks never become extra hops or cross-world strokes. The same projection governs packet movement, visible-hop audio and route inspection; camera/DEM changes invalidate bounded caches without changing packet clocks. Batched WebGL stroke meshes preserve sharp widths, casings and patterns at every zoom. Canvas2D retains transient motion and ground-aligned rings. Readable network paths deliberately remain visible through terrain/buildings. Desktop buildings use approximate OpenFreeMap heights while CARTO remains the basemap. Terrain height starts at 1×, independently of zoom-aware Topo shading. See [display and camera controls](map-customization.md).
