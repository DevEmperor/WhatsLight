#!/usr/bin/env bash
# Runs a program on an invisible screen with the real graphics card, separate from the desktop session.
# It gets its own XDG_RUNTIME_DIR, settings, temporary files and D-Bus, so nothing it starts can reach the user's
# session. Nothing stays behind: all programs and files of it go when the command ends, also when it is stopped.
# Usage: tools/headless.sh [WIDTHxHEIGHT] <command …>
#        SOUND=1 tools/headless.sh …  with a silent speaker and microphone
#        SCALE=1.25 tools/headless.sh …  on a screen with larger things, as many laptops have it
#        SCREEN=none tools/headless.sh …  without a graphics card, as at GitHub: no KWin, the processor draws. Pictures
#                                     then lack the bubbles and other things that are drawn in the graphics card
#        OWN_HOME=1 tools/headless.sh …  only where HOME is already a folder made for the test
set -euo pipefail
[[ -n ${GENTLE:-} ]] || exec "$(dirname "$(realpath "$0")")/gently.sh" "$0" "$@"
size=1400x900
if [[ ${1:-} =~ ^[0-9]+x[0-9]+$ ]]; then
    size=$1
    shift
fi
runtime=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-headless.XXXXXX")
chmod 700 "$runtime"
cleanup() { # When the test was stopped, its last programs may still write
    for _ in {1..30}; do
        rm -rf --one-file-system "$runtime" 2>/dev/null && return
        sleep 0.1
    done
}
trap cleanup EXIT
mkdir "$runtime/tmp"
export SOUND_SERVER=
[[ -n ${SOUND:-} ]] && SOUND_SERVER=$(dirname "$(realpath "$0")")/sound-server.sh

# Never the settings of the user: KWin stores its screens and the shortcuts of programs there, and several at once
# overwrite the file with the real screens. Nor the cache: WhatsLight clears away what programs that no longer run left
# in its outbox, and from in here the real one does not seem to run.
if [[ -z ${OWN_HOME:-} ]]; then
    mkdir "$runtime/config" "$runtime/state" "$runtime/cache"
    export XDG_CONFIG_HOME=$runtime/config XDG_STATE_HOME=$runtime/state XDG_CACHE_HOME=$runtime/cache
fi

# Nor the speech models of Handy, tests of the download need a computer without one
export HF_HUB_CACHE=${HF_HUB_CACHE:-$runtime/models}

# A bus that starts no services. Those of the desktop, such as the portal and the password store, find no screen here
# and crash, and every crash writes a large file.
cat >"$runtime/bus.conf" <<END
<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:dir=$runtime</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
END

# In bwrap the programs have process numbers of their own, so all of them end with the first one. It also keeps KWin
# from taking the real-time priority its file allows, which would put it before the real desktop.
bwrap --dev-bind / / --proc /proc --unshare-pid --die-with-parent \
    env -u DISPLAY -u WAYLAND_DISPLAY -u PIPEWIRE_REMOTE -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" \
    TMPDIR="$runtime/tmp" XDG_CURRENT_DESKTOP=Test QT_FORCE_STDERR_LOGGING=1 QT_NO_XDG_DESKTOP_PORTAL=1 \
    dbus-run-session --config-file="$runtime/bus.conf" -- bash -c '
        if [[ ${SCREEN:-} == none ]]; then
            sound=
            [[ -n $SOUND_SERVER ]] && sound=$("$SOUND_SERVER")
            shift
            status=0
            QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software "$@" || status=$?
            kill $sound 2>/dev/null
            exit "$status"
        fi
        kwin_wayland --virtual --no-lockscreen --width "${1%x*}" --height "${1#*x}" --socket whatslight-test \
            >"$XDG_RUNTIME_DIR/kwin.log" 2>&1 &
        kwin=$!
        sound=
        [[ -n $SOUND_SERVER ]] && sound=$("$SOUND_SERVER")
        for _ in {1..100}; do
            [[ -S $XDG_RUNTIME_DIR/whatslight-test ]] && break
            sleep 0.05
        done
        [[ ${SCALE:-1} == 1 ]] || WAYLAND_DISPLAY=whatslight-test QT_QPA_PLATFORM=wayland kscreen-doctor "output.Virtual-0.scale.$SCALE"
        shift
        status=0
        WAYLAND_DISPLAY=whatslight-test QT_QPA_PLATFORM=wayland "$@" || status=$?
        kill "$kwin" $sound 2>/dev/null
        wait "$kwin" 2>/dev/null
        exit "$status"
    ' headless "$size" "$@" <&0 &
child=$!
trap 'kill "$child" 2>/dev/null' INT TERM HUP
status=0
wait "$child" || status=$?
# A signal ends the waiting before the program is gone
while kill -0 "$child" 2>/dev/null; do wait "$child" || status=$?; done
exit "$status"
