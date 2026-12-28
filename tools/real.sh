#!/usr/bin/env bash
# Runs the development build with the real chats of whoever sits at this computer, on an invisible screen, to see how
# everything looks with them. It works with a copy that is deleted afterwards and has no network, so the WhatsLight that
# is in use just goes on and nobody hears of it. The home folder can only be read.
#
# LIVE=1 takes the account itself, with a connection. Only one program may use it, so the usual WhatsLight has to be closed
# before. The core then holds back whatever others could notice and lets messages go to the chat with oneself alone, see
# core/src/guard.rs. New messages and downloads end up in the folders of WhatsLight, as always. The settings are a copy.
# Usage: tools/real.sh [WIDTHxHEIGHT] <options of whatslight, for example --script look.js>
#        SCALE=1.375 for a screen with larger things, WHATSLIGHT_REAL_BIN=…/AppRun for another program, time=300 seconds
#        SMAPS=file  saves what the system says about its memory, once a second
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
program=$(realpath "${WHATSLIGHT_REAL_BIN:-${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight}")
size=1400x900
if [[ ${1:-} =~ ^[0-9]+x[0-9]+$ ]]; then
    size=$1
    shift
fi
name=net.devemperor.whatslight
state=${XDG_STATE_HOME:-$HOME/.local/state}/whatslight
cache=${XDG_CACHE_HOME:-$HOME/.cache}/whatslight
[[ -e $state/session.db ]] || { echo "there is no linked account" >&2; exit 1; }

work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-real.XXXXXX")
chmod 700 "$work"
copy=
trap 'kill "${proxy:-}" 2>/dev/null || true; rm -rf "$work" ${copy:+"$copy"}' EXIT
mkdir -p "$work/config" "$work/data"
[[ ! -d ${XDG_CONFIG_HOME:-$HOME/.config}/whatslight ]] || cp -r "${XDG_CONFIG_HOME:-$HOME/.config}/whatslight" "$work/config/"
if [[ -n ${LIVE:-} ]]; then
    if busctl --user status "$name" >/dev/null 2>&1; then
        echo "WhatsLight runs, close it first" >&2
        exit 1
    fi
    places=(--bind "$state" "$state" --bind "$cache" "$cache")
    own=(--own="$name")
else
    # Beside the real ones, so on the same disk with the same encryption. In the program they are at the usual place, which
    # is also where its key belongs to
    copy=$(mktemp -d "${cache%/*}/whatslight-look.XXXXXX")
    cp -r --reflink=auto "$state" "$copy/state"
    cp -r --reflink=auto "$cache" "$copy/cache"
    places=(--unshare-net --bind "$copy/state" "$state" --bind "$copy/cache" "$cache")
    own=()
fi
# Of the desktop it only reaches the password store
xdg-dbus-proxy "$DBUS_SESSION_BUS_ADDRESS" "$work/bus" --filter --talk=org.freedesktop.secrets "${own[@]}" & proxy=$!
for _ in {1..50}; do
    [[ -S $work/bus ]] && break
    sleep 0.05
done
[[ $program != */AppRun ]] || export APPDIR=${program%/AppRun} APPIMAGE=$program
mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
[[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
SMAPS=${SMAPS:+$(realpath "$SMAPS")} PROGRAM=$program "$root/tools/headless.sh" "$size" bash -c '
    "$@" & child=$!
    while [[ -n $SMAPS ]] && kill -0 $child 2>/dev/null; do
        # The one that has the window, not those that started it
        for one in /proc/[0-9]*; do
            [[ $(tr "\0" " " <"$one/cmdline" 2>/dev/null) == "$PROGRAM "* ]] && cat "$one/smaps" >"$SMAPS.new" 2>/dev/null && mv "$SMAPS.new" "$SMAPS"
        done
        sleep 1
    done
    wait $child' look bwrap --dev-bind / / --ro-bind "$HOME" "$HOME" "${places[@]}" --bind "$work" "$work" --die-with-parent \
    --setenv DBUS_SESSION_BUS_ADDRESS "unix:path=$work/bus" --setenv XDG_STATE_HOME "${state%/*}" --setenv XDG_CACHE_HOME "${cache%/*}" \
    --setenv XDG_CONFIG_HOME "$work/config" --setenv XDG_DATA_HOME "$work/data" --setenv WHATSLIGHT_ONLY_LOOK 1 \
    timeout "${time:-120}" "$program" --size "$size" "$@"
