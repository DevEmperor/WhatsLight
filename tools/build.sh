#!/usr/bin/env bash
# Development build outside the project folder, with fast Rust builds.
# Usage: tools/build.sh [target …]
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
cache=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6}
cmake -S "$root" -B "$cache/app" -G Ninja -DCMAKE_BUILD_TYPE=RelWithDebInfo -DWHATSLIGHT_DEVELOPMENT=ON \
    -DCMAKE_CXX_FLAGS_RELWITHDEBINFO="-O1" \
    -DWHATSLIGHT_CARGO_PROFILE=dev -DWHATSLIGHT_CARGO_DIR="$cache/target" >"$cache/cmake.log" || { tail -30 "$cache/cmake.log"; exit 1; }
for target in "${@:-all}"; do
    cmake --build "$cache/app" --parallel 6 --target "$target"
done
