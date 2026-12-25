#!/usr/bin/env bash
# Runs a test program without network, sound, desktop session and access to the home folder. The project, the build
# folder and the system are readable, only a temporary home folder is writable.
# Usage: tools/isolated.sh <program …>
set -euo pipefail
project=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
program=$(realpath "$(command -v "$1")")
shift
exec bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /run --tmpfs /tmp --tmpfs /home \
    --ro-bind "$project" "$project" --ro-bind "$program" "$program" ${WHATSLIGHT_TEST_BIND:+--ro-bind "$WHATSLIGHT_TEST_BIND" "$WHATSLIGHT_TEST_BIND"} \
    --dir /tmp/home --dir /tmp/runtime --unshare-net --unshare-ipc --unshare-pid --die-with-parent \
    --unsetenv DISPLAY --unsetenv WAYLAND_DISPLAY --unsetenv DBUS_SESSION_BUS_ADDRESS \
    --setenv HOME /tmp/home --setenv XDG_RUNTIME_DIR /tmp/runtime --setenv TMPDIR /tmp \
    --unsetenv XDG_CONFIG_HOME --unsetenv XDG_DATA_HOME --unsetenv XDG_STATE_HOME --unsetenv XDG_CACHE_HOME \
    "$program" "$@"
