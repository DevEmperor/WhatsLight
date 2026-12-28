#!/usr/bin/env bash
# Makes the two folders of the builds small again. Nothing of it has to be downloaded a second time.
# Usage: tools/tidy.sh        only what no build needs any more: unpacked packages and sources
#        tools/tidy.sh all    also everything built, after a release. The next build then takes some minutes longer
set -euo pipefail
dev=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}
build=${WHATSLIGHT_BUILD:-$HOME/.cache/whatslight-build}
size() { du -csh "$dev" "$build" 2>/dev/null | tail -n 1 | cut -f1; }
before=$(size)

# The compiler and the libraries stay in mamba/envs, these are the packages they came in
leftovers=("$build"/mamba/pkgs "$build"/ffmpeg "$build"/kde "$build"/AppDir-test "$build"/test "$build"/*.log
    "$dev"/package "$dev"/target/release "$dev"/*.log)
for source in "$build"/src/*/; do leftovers+=("${source%/}"); done
if [[ ${1:-} == all ]]; then
    leftovers+=("$build"/{target,program,installed,AppDir,app.squashfs,release} "$dev"/{target,app})
fi
rm -rf -- "${leftovers[@]}"
echo "$before before, $(size) now"
