# Deployment

## Requirements

- Docker Engine with Compose v2
- a private MeshCore MQTT endpoint reachable from the container
- a persistent Docker volume for `/data`
- a TLS edge or reverse proxy for public use

Published images receive the browser-visible CARTO vector project key at build time through the `carto_basemap_api_key` BuildKit secret. The normal path sources it from the `CARTO_BASEMAP_API_KEY` GitHub Actions secret. The custom style requests CARTO TileJSON, vector PBF tiles, and glyph PBFs; it contains no raster source or PNG fallback. The key is intentionally visible to browsers but must remain out of source, logs, Compose, and runtime `.env` files. All three vector resources must authorize before publishing an image.

An owner-approved no-Actions release follows the separate [manual Pi release exception](manual-release.md). Native ARM64 build stages cross-compile the final binary from BuildKit's `TARGETOS` and `TARGETARCH`; the published image remains `linux/amd64` and must execute successfully on both the Pi's emulated validation path and the native x86_64 pre-production host.

## Optional regional repeater details

For [direct MeshMapper setup](../README.md#direct-meshmapper-setup), use the updated Compose file and add `MESHMAPPER_REGION` and `MESHMAPPER_API_KEY` to the private `.env`. `BEACON_ORIGIN` operates independently. See [lookup settings](repeater-inspector.md).

## Candidate checks

Actions builds and scans one Linux image per revision. Six isolated browser suites load that same image, verify the image ID and revision, and start separate synthetic brokers. The startup suite measures a cold renderer before the functional checks. Only the graphics driver’s shader cache can persist between its later control and palette checks. Browser profiles and responses are fresh. The main-branch publisher verifies the image again after all browser and Android checks pass. Release tags promote the attested digest.

## Install

Copy `.env.example` to `.env`, pin `CARTOLITE_IMAGE` to a release digest, and add private MQTT values. Leave `REGION_ALLOWLIST` blank to use the release's maintained Canada MQTT region list. Set an exact comma-separated list only to intentionally restrict coverage. Then:

```bash
docker compose pull
docker compose up -d
docker compose ps
curl --fail http://127.0.0.1:39476/readyz
```

The production defaults publish `0.0.0.0:80` for an edge proxy and `127.0.0.1:39476` for local health checks. Restrict the public port to the edge provider's current address ranges. The public edge must redirect HTTP to HTTPS and validate the origin certificate strictly; CartoLite supplies HSTS on responses. Do not make `.env` or the data volume public. The Compose service has a read-only root filesystem, no Linux capabilities, a non-root user, a 256 MiB memory limit, and bounded JSON logs.

## Upgrade

From 0.15.3, an empty `MQTT_CLIENT_ID` generates a unique clean-session identity at startup. Explicit IDs are preserved. If several installations copied the same old default, clear that setting or give each instance a different broker-approved ID; shared IDs disconnect one another.

When upgrading from 0.12.1 or earlier, install the release's `compose.yml` and clear a copied national `REGION_ALLOWLIST` in `.env` to adopt the maintained defaults. Previously shipped lists omitted active regions, including Muskoka (`YQA`). Preserve intentional regional restrictions. Outside Compose, an unset/blank `REGION_ALLOWLIST` still honors the legacy `PUBLIC_REGIONS` setting before using the defaults. See [MQTT coverage](data-sources.md#canada-mqtt-coverage).

1. Record the current `CARTOLITE_IMAGE` digest and copy the named `cartolite-data` volume using your normal encrypted backup process.
2. Set `CARTOLITE_IMAGE` to the new digest from the GitHub release manifest.
3. Run `docker compose pull cartolite && docker compose up -d --no-deps cartolite` so no unrelated container is recreated.
4. Verify `/healthz`, `/readyz`, schema v2 at `/api/state`, a live SSE packet, the desktop and phone portrait/landscape browser map, `/netgraph/`, `/terminal/`, the three-view picker and old page redirects, successful CARTO TileJSON/PBF/glyph requests, no raster basemap request, Mapzen DEM/hillshade/3D loading, Android-style audio unlock on Map, Netgraph and Terminal, the HTTP-to-HTTPS redirect, and HSTS.

## Roll back

Restore the previous image digest. If the new release changed the checkpoint schema and cannot read the old schema, also restore the checkpoint backup taken before upgrade. Never delete a checkpoint merely to force readiness without first preserving it for investigation.

## Replace MC-CartoLive at carto.canadaverse.org

Preserve both existing handoffs: public `0.0.0.0:80` and local verification at `127.0.0.1:39476`. No DNS change should be needed.

1. Record the old container/image digest and configuration for the short cutover window. Keep copied credentials outside the repository.
2. Stop the old MC-CartoLive container and its watchdog/release-audit/mount systemd units so its MQTT client and both ports are released. Do not start CartoLite with the old MQTT client ID; use a unique value such as `cartolite-production`.
3. Start CartoLite with the release-manifest digest, public port `80`, loopback port `39476`, and a new CartoLite-only data volume.
4. Require local `/healthz`, `/readyz`, schema v2 at `/api/state`, the public HTTPS page, HTTP redirect, HSTS, and a live SSE/packet animation check to pass. Confirm every route ID resolves to a public node and the public response contains none of the forbidden fields before declaring cutover.
5. Once acceptance passes, disable and remove the old systemd units and mounts, then remove the stopped container, CartoLive images, `/opt/MC-CartoLive`, CartoLive-only `/var/lib` state, logs, snapshots, and the old multi-gigabyte SQLite/WAL state. Do not copy old state into CartoLite and do not leave a CartoLive rollback copy on this droplet.

If any check fails before cleanup, stop CartoLite, restart the old service, and re-run the public privacy and readiness checks. Destructive cleanup occurs only after CartoLite is proven live.

## Operations

`healthz` answers whether the process lives. `readyz` answers whether it is safe to serve current data. A disconnected broker, corrupt checkpoint, subscription failure, queue drops, or missing frontend assets must fail readiness. A connected but quiet RF feed remains ready and reports `activity: quiet`. See [operations](operations.md) for the optional Pi watchdog, DigitalOcean Spaces/restic schedule, Cloudflare region cache rule, and release cutover/rollback proof.

Dirty public snapshots are capped at one per second. Dirty durable state is written no more than once every five minutes and on clean shutdown; packet volume must not trigger extra checkpoints. Each checkpoint removes routes older than 24 hours and nodes unreferenced for more than 30 days. The process logs a bounded operational summary every five minutes with ingest count, sequence, queue depth, drops, SSE clients, public counts, snapshot bytes, checkpoint bytes and duration, and cumulative pruning counts. Alert on failed readiness, any drops, restart growth, checkpoint failures, or an unexpected rise in checkpoint size or duration.

## Proxy content integrity

Preserve the HTML response's `Cache-Control: public, no-cache, no-transform` header at
reverse proxies and CDNs. This prevents automatic script injection, including
Cloudflare Web Analytics, without weakening CartoLite's Content Security Policy.
Do not add analytics hosts to the script allowlist to silence CSP errors. See
[Cloudflare's automatic setup documentation](https://developers.cloudflare.com/web-analytics/get-started/).
