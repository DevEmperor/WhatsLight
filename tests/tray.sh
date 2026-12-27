#!/usr/bin/env bash
# The tray icon: green, or in one colour. That one goes by its name where it is installed, so that the panel paints it,
# and is a dark or a light picture everywhere else.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-tray.XXXXXX")
trap 'rm -rf "$work"' EXIT
cat >"$work/script.js" <<'EOF'
hand.wait(1200)
Ui.set("tray_plain", true)
hand.wait(700)
Desktop.setUnread(0, 0)
hand.wait(700)
Ui.set("tray_plain", false)
hand.wait(700)
EOF
export root app work
mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
[[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
look() { # name, folder with icons
    export log=$work/$1 data=$2
    mkdir -p "$work/$1-config"
    timeout 50 "$root/tools/headless.sh" 1200x800 bash -c '
        python3 "$root/tools/test-tray.py" >"$log" & watcher=$!
        XDG_DATA_DIRS=$data:/usr/share XDG_CONFIG_HOME=$log-config "$app" --demo --outside --size 1200x800 --theme light --script "$work/script.js" || true
        kill $watcher' >"$log.log" 2>&1 || true
}
icons=$work/share/icons/hicolor/symbolic/apps
mkdir -p "$icons" "$work/none"
cp "$root/icons/app/tray-symbolic.svg" "$icons/net.devemperor.whatslight-tray-symbolic.svg"
cp "$root/icons/app/tray-unread-symbolic.svg" "$icons/net.devemperor.whatslight-tray-unread-symbolic.svg"
look installed "$work/share" & look bare "$work/none" & wait

failed=0
check() { # what, file, pattern of the whole course
    if tr '\n' ' ' <"$work/$2" | grep -qE "$3"; then echo "✓ $1"; else echo "✗ $1"; cat "$work/$2"; grep "qml:\|script" "$work/$2.log" || true; failed=1; fi
}
check "by its name where it is installed" installed 'TRAY net\.devemperor\.whatslight-tray-unread-symbolic TRAY net\.devemperor\.whatslight-tray-symbolic TRAY #[0-9a-f]{6}'
if [[ ! -e /usr/share/icons/hicolor/symbolic/apps/net.devemperor.whatslight-tray-symbolic.svg ]]; then
    check "a dark picture beside a light desktop without it" bare 'TRAY #232629 .*TRAY #[0-9a-f]{6}'
fi
exit "$failed"
