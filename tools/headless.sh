#!/usr/bin/env bash
# Runs a program on an invisible screen with the real graphics card, separate from the desktop session.
# It gets its own XDG_RUNTIME_DIR and D-Bus, so nothing it starts can reach the user's session.
# Usage: tools/headless.sh [WIDTHxHEIGHT] <command …>
set -euo pipefail
size=1400x900
if [[ ${1:-} =~ ^[0-9]+x[0-9]+$ ]]; then
    size=$1
    shift
fi
runtime=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-headless.XXXXXX")
chmod 700 "$runtime"
cleanup() {
    fusermount3 -u -q "$runtime/doc" 2>/dev/null || true
    rm -rf "$runtime"
}
trap cleanup EXIT

env -u DISPLAY -u WAYLAND_DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_CURRENT_DESKTOP=Test QT_FORCE_STDERR_LOGGING=1 \
    QT_NO_XDG_DESKTOP_PORTAL=1 dbus-run-session -- bash -c '
        kwin_wayland --virtual --no-lockscreen --width "${1%x*}" --height "${1#*x}" --socket whatslight-test \
            >"$XDG_RUNTIME_DIR/kwin.log" 2>&1 &
        kwin=$!
        for _ in {1..100}; do
            [[ -S $XDG_RUNTIME_DIR/whatslight-test ]] && break
            sleep 0.05
        done
        shift
        status=0
        WAYLAND_DISPLAY=whatslight-test QT_QPA_PLATFORM=wayland "$@" || status=$?
        kill "$kwin"
        wait "$kwin" 2>/dev/null
        exit "$status"
    ' headless "$size" "$@"
