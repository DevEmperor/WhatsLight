#!/usr/bin/env bash
# The key for the window right after an installation, while the desktop goes on running. KDE then adds what a program
# registers a second time and leaves that one switched off: the key stands in the settings and does nothing before the
# next login. Presses real keys in a KWin of its own, on an invisible screen with made-up chats.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
app=$(realpath "${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight")
file=net.devemperor.whatslight.window.desktop

if [[ ${1:-} != inside ]]; then
    work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-shortcut.XXXXXX")
    trap 'rm -rf "$work"' EXIT
    mkdir -p "$work"/{home/.config,share/{kglobalaccel,applications},system,bin}
    # Everything of the system but the keys of an installed WhatsLight
    for folder in /usr/share/*; do
        [[ $folder == */kglobalaccel ]] || ln -s "$folder" "$work/system/"
    done
    printf '#!/bin/sh\nexec "%s" --demo --outside "$@"\n' "$app" >"$work/bin/whatslight"
    chmod +x "$work/bin/whatslight"
    export work HOME=$work/home XDG_CONFIG_HOME=$work/home/.config XDG_STATE_HOME=$work/home/.state XDG_DATA_HOME=$work/home/.local
    export XDG_CACHE_HOME=$work/home/.cache XDG_DATA_DIRS=$work/share:$work/system OWN_HOME=1
    mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
    [[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
    result=$(WHATSLIGHT_DEV=$(dirname "$(dirname "$app")") timeout 60 "$root/tools/headless.sh" 1600x1000 "$0" inside 2>"$work/err") || true
    echo "$result"
    if grep -q FAILED <<<"$result" || [[ $(grep -c "^ok" <<<"$result") != 8 ]]; then
        echo "✗ shortcut"
        grep -v "portal\|dbus-daemon\|^$\|statusnotifier" "$work/err" | tail -8
        exit 1
    fi
    echo "✓ shortcut"
    exit
fi

keys() { busctl --user call org.kde.kglobalaccel /kglobalaccel org.kde.KGlobalAccel "$@" 2>/dev/null; }
running() { pgrep -f "^$app --demo" >/dev/null; }
press() { "$root/tools/press-key.py" "$1"; }
# Whether a window of ours is in front
shown() {
    local mark=$RANDOM$RANDOM id
    echo "print('$mark', workspace.windowList().some(w => String(w.resourceClass).includes('whatslight')))" >"$work/kwin.js"
    id=$(busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting loadScript ss "$work/kwin.js" "test$mark" | cut -d' ' -f2)
    busctl --user call org.kde.KWin "/Scripting/Script$id" org.kde.kwin.Script run >/dev/null
    sleep 0.15
    grep -q "$mark true" "$XDG_RUNTIME_DIR/kwin.log"
}
expect() { # what, command …
    local what=$1
    shift
    for _ in {1..40}; do
        "$@" && echo "ok      $what" && return
        sleep 0.1
    done
    echo "FAILED  $what"
}
hidden() { ! shown; }
ended() { ! running; }

for _ in {1..80}; do
    busctl --user list 2>/dev/null | grep -q "^org.kde.kglobalaccel " && break
    sleep 0.1
done
# Version 0.3 came while the desktop was running, and a key was chosen for it in the settings
printf '[Desktop Entry]\nType=Application\nName=WhatsLight\nActions=toggle;\n\n[Desktop Action toggle]\nName=Show or hide the window\nExec=%s --toggle\n' \
    "$work/bin/whatslight" >"$work/share/kglobalaccel/$file"
keys doRegister as 4 "$file" toggle WhatsLight "Show or hide the window" >/dev/null
keys setForeignShortcut asai 4 "$file" toggle WhatsLight "Show or hide the window" 1 $((0x10000000 + 0x04000000 + 0x57)) >/dev/null
press Meta+Ctrl+W
sleep 1
running && echo "note    KDE does not need our help any more"
# Then this one
sed "s|^Exec=whatslight|Exec=$work/bin/whatslight|" "$root/packaging/$file" >"$work/share/kglobalaccel/$file"
# The one KWin looks into for the icon beside the pointer lies in the home folder, as the AppImage puts it there
mkdir -p "$XDG_DATA_HOME/applications"
sed "s|^Exec=whatslight|Exec=$app|; s|^X-KDE-StartupNotify=false|X-KDE-StartupNotify=true |" "$(dirname "$app")/applications/$file" >"$XDG_DATA_HOME/applications/$file"
# And the one of the menu, whose name is on the notifications
menu=$XDG_DATA_HOME/applications/net.devemperor.whatslight.desktop
sed "s|^Exec=whatslight|Exec=$app|; s|^StartupNotify=true|&\nX-KDE-StartupNotify=true |" "$root/packaging/net.devemperor.whatslight.desktop" >"$menu"
bounces() { [[ $(grep -hx "X-KDE-StartupNotify=$1 *" "$XDG_DATA_HOME/applications/$file" "$menu" | wc -l) == 2 ]]; }
"$app" --demo --outside >/dev/null 2>&1 &
expect "the window is there" shown
expect "now neither a key nor a notification announces a start" bounces false
sleep 1
press Meta+Ctrl+W
expect "the key hides it" hidden
press Meta+Ctrl+W
expect "and shows it" shown
"$app" --demo --outside --quit >/dev/null 2>&1 || true
expect "nothing runs" ended
expect "then it announces one" bounces true
press Meta+Ctrl+W
expect "the same key starts it" shown
names=$(busctl --user call org.kde.kglobalaccel /component/net_devemperor_whatslight_window_desktop org.kde.kglobalaccel.Component shortcutNames)
[[ $names != *_launch* && $names == *toggle* ]] && echo "ok      one key for starting and showing" || echo "FAILED  one key for starting and showing: $names"
"$app" --demo --outside --quit >/dev/null 2>&1 || true
