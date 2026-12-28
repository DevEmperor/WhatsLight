#!/usr/bin/env bash
# The window comes back where and as large as it was, the key for it also starts the program, and brings it to the front
# from behind another one. Runs the development build with made-up chats on an invisible screen, with a home folder of
# its own. APP=…/AppRun takes the program of an AppImage instead.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
built=$(realpath "${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}")
app=$(realpath "${APP:-$built/app/whatslight}")

if [[ ${1:-} != inside ]]; then
    work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-window.XXXXXX")
    trap 'rm -rf "$work"' EXIT
    mkdir -p "$work"/{home/.config,share/{kglobalaccel,applications},bin}
    # What the desktop starts for the key
    printf '#!/bin/sh\nexec "%s" --demo --outside "$@"\n' "$app" >"$work/bin/whatslight"
    chmod +x "$work/bin/whatslight"
    file=net.devemperor.whatslight.window.desktop
    sed "s|^Exec=whatslight|Exec=$work/bin/whatslight|" "$root/packaging/$file" >"$work/share/kglobalaccel/$file"
    sed "s|^Exec=whatslight|Exec=$work/bin/whatslight|" "$built/app/applications/$file" >"$work/share/applications/$file"
    # A key from the time when only the running program had it
    cat >"$work/home/.config/kglobalshortcutsrc" <<'EOF'
[net.devemperor.whatslight]
_k_friendly_name=WhatsLight
mute=Meta+Ctrl+M,none,Turn the microphone on or off in a call
show=Meta+Ctrl+W,none,Show or hide the window
EOF
    export work HOME=$work/home XDG_CONFIG_HOME=$work/home/.config XDG_STATE_HOME=$work/home/.state XDG_DATA_HOME=$work/home/.local
    export XDG_CACHE_HOME=$work/home/.cache XDG_DATA_DIRS=$work/share:/usr/local/share:/usr/share OWN_HOME=1
    mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
    [[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
    result=$(WHATSLIGHT_DEV=$built timeout 80 "$root/tools/headless.sh" 1600x1000 "$0" inside 2>"$work/err") || true
    echo "$result"
    if grep -q FAILED <<<"$result" || [[ $(grep -c "^ok" <<<"$result") != 16 ]]; then
        echo "✗ window"
        grep -v "portal\|dbus-daemon\|^$\|statusnotifier" "$work/err" | tail -8
        exit 1
    fi
    echo "✓ window"
    exit
fi

call() { busctl --user call "$@" 2>/dev/null; }
# Something for every window of ours inside of KWin
kwin() {
    echo "for (const w of workspace.windowList()) if (String(w.resourceClass).includes('whatslight')) { $1 }" >"$work/kwin.js"
    local id
    id=$(call org.kde.KWin /Scripting org.kde.kwin.Scripting loadScript ss "$work/kwin.js" "test$RANDOM$RANDOM" | cut -d' ' -f2)
    call org.kde.KWin "/Scripting/Script$id" org.kde.kwin.Script run >/dev/null
}
# Position, size and whether it is maximized, or "none"
place() {
    local mark=$RANDOM$RANDOM
    kwin "print('$mark', w.x, w.y, w.width, w.height, w.maximizeMode, w.active)"
    sleep 0.2
    grep -oP "(?<=$mark ).*" "$XDG_RUNTIME_DIR/kwin.log" || echo none
}
# Waits until the window is as expected
expect() {
    local is=
    for _ in {1..50}; do
        is=$(place)
        [[ $is == $2 ]] && echo "ok      $1" && return
        sleep 0.1
    done
    echo "FAILED  $1: $is instead of $2"
}
key() { "$root/tools/press-key.py" Meta+Ctrl+W; }
start() { "$app" --demo --outside >/dev/null 2>&1 & }
quit() { "$app" --demo --outside --quit >/dev/null 2>&1; sleep 1; }

for _ in {1..80}; do
    busctl --user list 2>/dev/null | grep -q "^org.kde.kglobalaccel " && break
    sleep 0.1
done
taken=$(call org.kde.kglobalaccel /kglobalaccel org.kde.KGlobalAccel shortcutKeys as 4 net.devemperor.whatslight.window.desktop toggle "" "")
[[ $taken == "a(ai) 1 4 "[1-9]* ]] && echo "ok      the key is taken over" || echo "FAILED  the key is taken over: $taken"
listed() { call org.kde.kglobalaccel /kglobalaccel org.kde.KGlobalAccel allComponents | grep -o "whatslight[a-z_]*" | sort | tr '\n' ' '; }
names=$(call org.kde.kglobalaccel /component/net_devemperor_whatslight_window_desktop org.kde.kglobalaccel.Component shortcutNames)
[[ $names == *accept* && $names == *end* && $names == *mute* && $names == *toggle* ]] && echo "ok      with the keys for calls" || echo "FAILED  with the keys for calls: $names"
expect "nothing runs" none
key
expect "the key starts it" "160 86 1280 828 0 true"
sleep 0.5
# The entry of the time before would stand in the settings beside the new one
[[ $(listed) == "whatslight_window_desktop " ]] && echo "ok      one entry in the settings" || echo "FAILED  one entry in the settings: $(listed)"
taken=$(call org.kde.kglobalaccel /kglobalaccel org.kde.KGlobalAccel shortcutKeys as 4 net.devemperor.whatslight.window.desktop mute "" "")
[[ $taken == "a(ai) 1 4 "[1-9]* ]] && echo "ok      the key to mute is taken over" || echo "FAILED  the key to mute is taken over: $taken"
kwin "w.frameGeometry = {x: 210, y: 130, width: 940, height: 640}"
expect "moved" "210 130 940 640 0 true"
sleep 1
key
expect "the key hides it" none
key
expect "and brings it back to its place" "210 130 940 640 0 true"
# KWin gives the program the right to come to the front only while it has a window of its own. Here it has none, and on a
# desktop often neither, so both ways have to work
echo 'import QtQuick; Window { visible: true; width: 1200; height: 900; title: "Something else" }' >"$work/other.qml"
cover() { "$(command -v qml6 || echo /usr/lib/qt6/bin/qml)" "$work/other.qml" >/dev/null 2>&1 & other=$!; }
cover
expect "another window is in front" "210 130 940 640 0 false"
key
expect "the key brings it to the front" "210 130 940 640 0 true"
kill "$other"
call org.kde.KWin /KWin org.kde.KWin showDebugConsole
sleep 1
cover
expect "another one is in front" "210 130 940 640 0 false"
key
expect "the key brings it to the front with the right to do so" "210 130 940 640 0 true"
kill "$other"
quit
start
expect "a new start has the same place" "210 130 940 640 0 true"
kwin "w.setMaximize(true, true)"
sleep 1.2
quit
start
expect "maximized as before" "0 0 1600 1000 3 true"
kwin "w.setMaximize(false, false)"
# KWin forgets where it was before that, the size is ours
expect "and back to its size" "* 940 640 0 true"
quit
