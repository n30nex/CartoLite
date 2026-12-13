# Data sources

## Canada MQTT coverage

MQTT topic regions are exact broker labels such as `YQA`; they are separate from the geographic partition tags used by the Regions overlay and Netgraph. Enabling a map layer cannot recover packets rejected at ingestion.

The default allowlist in `backend/internal/config/config.go` was compared with [Beacon Canada's public region catalog](https://dev.meshcore.ca/api/v1/iatas) on 2026-09-10. All 38 observed labels are covered, including ten previously omitted labels: `XCM`, `YJN`, `YLK`, `YML`, `YQA`, `YSN`, `YTA`, `YTF`, `YVE`, and `YYY`. Existing allowed regions remain supported. This is a reviewed, bundled list, not a runtime dependency on Beacon or automatic acceptance of arbitrary topic regions.

Keep `REGION_ALLOWLIST` blank to receive the maintained defaults with each release, or supply exact labels for an intentional restriction. Review new Canadian broker labels when reported; the defaults are not a claim that every possible future region is known. Node coordinates still pass the existing Canada geographic checks, and unresolved paths or missing RF evidence still cannot create routes. An accepted, positioned advert can show a node independently of route resolution.

After correcting coverage, nodes appear as their adverts are received. CartoLite cannot replay packets previously discarded by its allowlist; Beacon's retained node history is not imported into CartoLite.

## Optional terrain elevation

Map uses [Mapzen Terrain Tiles on AWS Open Data](https://registry.opendata.aws/terrain-tiles/) for hillshade and optional 3D. Separate Terrarium sources use 256-pixel PNGs at `https://elevation-tiles-prod.s3.amazonaws.com/terrarium/{z}/{x}/{y}.png`. Neither a CARTO key nor mesh data is sent to that host. New map views request shaded relief after starting the network layers. Switch off Topo and 3D to avoid elevation requests. Terminal retains its separate flat default.

Canada terrain contains information licensed under the [Open Government Licence – Canada](https://open.canada.ca/en/open-government-licence-canada). Terrain credits include USGS, NOAA, ArcticDEM and regional data providers. See the [full source credits and terms](https://github.com/tilezen/joerd/blob/master/docs/attribution.md).

## MeshCore Canada regions

CartoLite snapshots the public national region partition and registry used by [MeshCore.ca's region map](https://meshcore.ca/config/map/). These two source files power both the optional Regions overlay and Netgraph's Canadian node grouping:

- Partition source: `https://meshcore.ca/assets/regions/canada-region-partition.geojson`
- Registry source: `https://meshcore.ca/assets/regions/canada-regions.json`
- Retrieved: 2026-09-02
- Registry version: `2026-07-18-mcc-reg-1.1-proposed`
- Scope: 193 non-overlapping Canadian leaf regions
- Geometry: 7,886 closed rings and 381,683 published cartographic vertices; CartoLite removes, rounds, and simplifies none of them
- Partition: 8,869,764 bytes; SHA-256 `ff7ddd6ae9d08e46df00add98878fa2189a831d58fb37a7653a333b8d4159814`
- Registry: 186,627 bytes; SHA-256 `e91e0d394b7863ec87d9fff63bb38586eb95bfc8ee541390e043da60c4dc5d0b`

The partition derives region ownership from Statistics Canada 2021 Census geography under the Statistics Canada Open Licence. MeshCore community definitions, MeshMapper boundaries, and other inputs guide that deterministic ownership process as documented by the source project's [`NOTICE.txt`](https://meshcore.ca/assets/regions/NOTICE.txt) and [region standard](https://meshcore.ca/config/standard/). CartoLite preserves visible MeshCore Canada and Statistics Canada attribution.

Vite emits both files as content-hashed assets. They are served from CartoLite's own origin with immutable caching, so no node coordinates, search query, visitor identifier, or traffic data is sent to MeshCore.ca. A Web Worker validates the exact registry version, matching 193-tag sets, Polygon/MultiPolygon geometry, finite coordinates, and closed rings before use.

The main map fetches the pair only when a visitor enables Regions, then gives the unchanged polygon geometry directly to a zero-tolerance native MapLibre source. Netgraph loads the pair once before its first layout, resolves each Canadian node by point-in-polygon against the same partition, and keeps nearby U.S. fallback anchors separate. Boundaries, labels, routes, and the basemap share one camera transform.

Refresh both committed snapshots from the repository root with:

```sh
node scripts/update-meshcore-canada-regions.mjs
```

The updater fails closed unless the registry version, 193-feature count, uniqueness, and partition/seed tag sets remain exact. After a reviewed upstream release changes those contracts, update the expected version and documentation in the same commit.

## Retained and delayed MQTT observations

Retained packets and bridge-envelope timestamps older than five minutes are
metadata-only: they do not create live packet animations, sounds or route counts.
Dated observations within the existing node-retention window may fill missing
metadata, without replacing newer names, roles or coordinates. Retained messages
with missing, future or expired envelope times are ignored. This does not use the
radio advert clock. See the [bug-fix audit](system-bugfix-audit-2026-10-27.md).

The ingestion queue has both its configured message-count limit and an 8 MiB
budget for normalized message data plus conservative per-message overhead. Unused
JSON fields are discarded before queueing. Rejected burst messages increment the
existing dropped counter. This bounds queued input, not total process memory.

## IATA display overlay

Map offers an independent IATA overlay when Scopes is on. The [combined IATA boundary snapshot](https://meshcore.ca/assets/regions/iata-boundaries.geojson) retrieved 13 December 2026 has SHA-256 `452e5545efee8a448d8694d41e521302fa1cc8bf3fcb2be32f39820335801840`. The unchanged source contains 97 features for 62 codes. Preserve separate published and planning features even if the tag matches. Keep the 193-area legacy partition separate for existing tools. Neither the IATA shapes nor Beacon names assign any scope to a node.

See the [source notice](https://meshcore.ca/assets/regions/NOTICE.txt) and [catalogue](https://meshcore.ca/assets/regions/iata-regions.json). Credit MeshCore Canada, [MeshMapper zone owners](https://meshmapper.net/), [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) under [ODbL](https://opendatacommons.org/licenses/odbl/1-0/), [geoBoundaries](https://www.geoboundaries.org/) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) and Statistics Canada under the [Statistics Canada Open Licence](https://www.statcan.gc.ca/en/reference/licence). These data retain their respective licences.
