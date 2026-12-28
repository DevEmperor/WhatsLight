#!/usr/bin/env bash
# Sends a made-up picture through a PipeWire server of its own and checks that the engine reads it like a shared screen.
# Nothing of the desktop is touched: runtime folder, home folder and D-Bus are temporary.
# Usage: tools/screen.sh <engine test program>
set -euo pipefail
program=$(realpath "$1")
if [ -z "${WHATSLIGHT_SCREEN:-}" ]; then
    home=$(mktemp -d)
    trap 'rm -rf "$home"' EXIT
    mkdir -m 700 "$home/runtime"
    env -u DISPLAY -u WAYLAND_DISPLAY -u PIPEWIRE_REMOTE -u XDG_CONFIG_HOME -u XDG_STATE_HOME -u XDG_DATA_HOME \
        HOME="$home" XDG_RUNTIME_DIR="$home/runtime" WHATSLIGHT_SCREEN=1 dbus-run-session -- "$0" "$program"
    exit
fi

server=$("$(dirname "$(realpath "$0")")/sound-server.sh")
trap 'kill $(jobs -p) $server 2>/dev/null; wait 2>/dev/null' EXIT
gst-launch-1.0 -q videotestsrc is-live=true ! video/x-raw,format=BGRx,width=1600,height=900,framerate=30/1 \
    ! pipewiresink mode=provide stream-properties="props,node.name=made-up-screen,media.class=Video/Source" \
    > "$HOME/picture.log" 2>&1 &

node=
for _ in $(seq 50); do
    node=$(pw-dump 2>/dev/null | jq -r '.[] | select(.info.props."node.name" == "made-up-screen") | .id' | head -1)
    [ -n "$node" ] && break
    sleep 0.1
done
if [ -z "$node" ]; then
    echo "The made-up picture did not start" >&2
    tail -n 5 "$HOME"/*.log >&2
    exit 1
fi
export WHATSLIGHT_TEST_NODE=$node
# Then as in a call, where the desktop asks which screen
"$(dirname "$(realpath "$0")")/test-portal.py" >"$HOME/portal.log" 2>&1 &
for _ in $(seq 50); do
    busctl --user list 2>/dev/null | grep -q "^org.freedesktop.portal.Desktop .*python" && break
    sleep 0.1
done
for test in a_stream_delivers_pictures the_desktop_shares_a_screen; do
    timeout 30 "$program" --ignored --nocapture "$test" || {
        tail -n 5 "$HOME"/*.log >&2
        exit 1
    }
done
