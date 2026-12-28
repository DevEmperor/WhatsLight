#!/usr/bin/env bash
# The tray icon: green, or in one colour. That one goes by its name where it is installed, so that the panel paints it,
# and is a dark or a light picture everywhere else. Its dot comes with a message while nobody looks and goes with a
# look at the window, or tells of everything unread if that is wanted. A moon stands for "Do not disturb". Then its menu:
# every entry does what it says and has a drawing. SHOTS=folder saves a picture of it.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-tray.XXXXXX")
trap 'rm -rf "$work"' EXIT
cat >"$work/script.js" <<'EOF'
const until = done => { for (let i = 0; i < 100 && !done(); ++i) hand.wait(100); hand.check("in time", done()) }
hand.wait(1200)
Ui.set("tray_plain", true)
hand.wait(700)
hand.check("there are unread chats", Core.state.accounts.messages > 0)
window.hide()
Core.send({ do: "send_text", chat: "447700900101@s.whatsapp.net", text: "Are you there?" })
until(() => Core.state.accounts.unseen)
hand.wait(700)
Desktop.raise()
until(() => !Core.state.accounts.unseen)
hand.wait(700)
Ui.set("tray_new", false)
hand.wait(700)
Ui.set("quiet_until", -1)
hand.wait(700)
Ui.set("tray_new", true)
hand.wait(700)
Ui.set("quiet_until", 0)
hand.wait(700)
Ui.set("tray_plain", false)
hand.wait(700)
Ui.set("quiet_until", -1)
hand.wait(700)
// Whether the window shows up when the desktop starts
Desktop.autostart = true
hand.check("starts in the tray", Desktop.startsHidden)
Desktop.startsHidden = false
hand.check("or with a window", Desktop.autostart && !Desktop.startsHidden)
EOF
echo "const shots = \"${SHOTS:+$(realpath "$SHOTS")/}\"" >"$work/menu.js"
cat >>"$work/menu.js" <<'EOF'
const has = entry => hand.trayMenu().includes(entry)
const holds = (what, done) => { for (let i = 0; i < 60 && !done(); ++i) hand.wait(100); hand.check(what, done()) }
holds("chats of the last days", () => has("Recent chats/Emma Clarke"))
hand.check("all of them with a drawing: " + hand.trayMenu().filter(entry => entry.endsWith(" ?")).join(), !hand.trayMenu().some(entry => entry.endsWith(" ?")))
hand.check("and all in one colour: " + hand.trayMenu().filter(entry => entry.endsWith(" !")).join(), !hand.trayMenu().some(entry => entry.endsWith(" !")))
hand.check("nothing for a call and nothing to lock", !has("Lock") && !has("Hang up"))
if (shots)
    hand.trayPicture(shots + "tray-menu.png", "Recent chats")
window.hide()
hand.trayClick("Recent chats/Emma Clarke")
holds("opens the chat", () => window.visible && !!Core.state.chat && Core.state.chat.title === "Emma Clarke")
hand.trayClick("Settings")
holds("and the settings", () => Ui.page === "settings")
hand.trayClick("New chat")
holds("a new chat", () => Ui.page === "chats" && Ui.stack.length === 1)
hand.press("Escape")
hand.trayClick("Status")
holds("and the status", () => Ui.page === "status")
hand.trayClick("Mark all chats as read")
holds("asks before it marks everything as read", () => Ui.covers === 1 && hand.sees("Mark as read"))
hand.press("Escape")
hand.trayClick("Do not disturb/For 1 hour")
holds("quiet for an hour", () => Ui.more.quiet && Math.abs(Ui.settings.quiet_until - Date.now() / 1000 - 3600) < 60)
hand.check("which the menu ends again", !has("Do not disturb") && has("Turn off do not disturb"))
hand.trayClick("Turn off do not disturb")
holds("and it is over", () => !Ui.more.quiet && has("Do not disturb"))
Core.send({ do: "set_app_lock", code: "secret1" })
holds("there is something to lock", () => has("Lock"))
hand.trayClick("Lock")
holds("while it is locked the menu names nobody", () => Ui.more.locked && !hand.trayMenu().some(entry => entry.startsWith("Recent chats")))
EOF
export root app work
mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
[[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
look() { # name, folder with icons, script
    export log=$work/$1 data=$2 script=$work/$3.js
    mkdir -p "$work/$1-config"
    timeout 50 "$root/tools/headless.sh" 1200x800 bash -c '
        python3 "$root/tools/test-tray.py" >"$log" & watcher=$!
        XDG_DATA_DIRS=$data:/usr/share XDG_DATA_HOME=$log-data XDG_CONFIG_HOME=$log-config "$app" --demo --outside --size 1200x800 --theme "${THEME:-light}" --script "$script" || true
        kill $watcher' >"$log.log" 2>&1 || true
}
icons=$work/share/icons/hicolor/symbolic/apps
mkdir -p "$icons" "$work/none"
for icon in "$root"/icons/app/tray-*symbolic.svg; do
    cp "$icon" "$icons/net.devemperor.whatslight-$(basename "$icon")"
done
look installed "$work/share" script & look bare "$work/none" script & wait
look menu "$work/share" menu

failed=0
check() { # what, file, pattern of the whole course
    if tr '\n' ' ' <"$work/$2" | grep -qE "$3"; then echo "✓ $1"; else echo "✗ $1"; cat "$work/$2"; grep "qml:\|script\|FAILED" "$work/$2.log" || true; failed=1; fi
}
plain='TRAY net\.devemperor\.whatslight-tray-symbolic'
dot='TRAY net\.devemperor\.whatslight-tray-unread-symbolic'
moon='TRAY net\.devemperor\.whatslight-tray-quiet-symbolic'
both='TRAY net\.devemperor\.whatslight-tray-quiet-unread-symbolic'
check "by its name, and a dot only for what came while nobody looked" installed "$plain $dot $plain $dot"
check "a moon as long as nobody wants to be disturbed" installed "$dot $both $moon $plain TRAY #[0-9a-f]{6}"
if [[ ! -e /usr/share/icons/hicolor/symbolic/apps/net.devemperor.whatslight-tray-symbolic.svg ]]; then
    check "a dark picture beside a light desktop without it" bare 'TRAY #232629 .*TRAY #[0-9a-f]{6}'
fi
# shellcheck disable=SC2320
if grep -qx "Exec=whatslight" "$work"/installed-config/autostart/*.desktop && ! grep -q FAILED "$work/installed.log"; then
    echo "✓ starts with the desktop, with or without a window"
else
    echo "✗ starts with the desktop, with or without a window"
    grep FAILED "$work/installed.log" || true
    failed=1
fi
if [[ $(grep -c "^ok" "$work/menu.log") == 14 ]] && ! grep -q "FAILED\|script:" "$work/menu.log"; then
    echo "✓ the entries of its menu"
else
    echo "✗ the entries of its menu"
    grep "^ok\|FAILED\|script:\|qml:" "$work/menu.log" || true
    failed=1
fi
check "all of them reach the panel with a picture" menu 'MENU [0-9]+ entries, without a picture: none'
exit "$failed"
