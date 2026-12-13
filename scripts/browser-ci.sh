#!/usr/bin/env bash
set -euo pipefail

# The same Actions suites and limits, with exact browser dependencies already
# installed. Avoid slow package mirrors on ephemeral hosted runners.
test "${GITHUB_ACTIONS:-}" = true
test "$(node -p "require('./node_modules/@playwright/test/package.json').version")" = 1.61.1
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
image='mcr.microsoft.com/playwright:v1.61.1-noble@sha256:5b8f294aff9041b7191c34a4bab3ac270157a28774d4b0660e9743297b697e48'
# Retain only the Linux graphics driver's compiled shaders across functional
# browser runs on the same ephemeral machine. Profiles, storage, responses and
# the cold startup/performance checks stay isolated.
driver_cache=()
case "${PLAYWRIGHT_HTML_OUTPUT_DIR:-}" in
  startup-playwright-report|live-map-playwright-report|polish-playwright-report)
    cache="${RUNNER_TEMP:?}/cartolite-mesa"
    mkdir -p "$cache"
    driver_cache=(--env MESA_SHADER_CACHE_DIR=/tmp/cartolite-mesa
      --mount "type=bind,source=$cache,target=/tmp/cartolite-mesa")
    ;;
esac
exec docker run --rm --init --ipc=host --network=host \
  "${driver_cache[@]}" \
  --mount "type=bind,source=$root,target=/work" --workdir /work/web \
  --env CI=true --env CARTOLITE_BASE_URL --env PLAYWRIGHT_HTML_OUTPUT_DIR --env CARTOLITE_PROFILE_ROUTES \
  "$image" ./node_modules/.bin/playwright test "$@"
