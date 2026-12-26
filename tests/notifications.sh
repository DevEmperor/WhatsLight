#!/usr/bin/env bash
# What the desktop gets to show: one notification for every message, and all of a chat go once it was read. Made-up
# chats, and a made-up desktop that writes down what it is asked.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-notifications.XXXXXX")
trap 'rm -rf "$work"' EXIT
cat >"$work/script.js" <<'EOF'
hand.wait(500)
const tell = (chat, message, title, body) => Desktop.notify({ account: "a", chat: chat, message: message, title: title, body: body, tone: "none" })
for (const [message, body] of [["1", "Emma: One"], ["2", "Noah: Two"], ["3", "Emma: Three"]]) {
    tell("group", message, "Book club", body)
    hand.wait(150)
}
tell("emma", "4", "Emma", "Hello")
tell("emma", "5", "Emma", "Are you there?")
hand.wait(300)
Desktop.closeNotification("a", "group")
hand.wait(300)
hand.check("finished", true)
EOF
export root app work
mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
[[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
timeout 50 "$root/tools/headless.sh" 1200x800 bash -c '
    python3 "$root/tools/test-notifications.py" >"$work/desktop" & service=$!
    sleep 0.5
    XDG_CONFIG_HOME=$work "$app" --demo --outside --size 1200x800 --theme light --script "$work/script.js" || true
    kill $service' >"$work/log" 2>&1 || true
# Everybody made up may write on their own, so only what the script told counts
expected='NOTIFY new Book club | Emma: One
NOTIFY new Book club | Noah: Two
NOTIFY new Book club | Emma: Three
NOTIFY new Emma | Hello
NOTIFY new Emma | Are you there?'
told=$(grep -E "\| (Emma: One|Noah: Two|Emma: Three|Hello|Are you there\?)$" "$work/desktop" | sed -E 's/^NOTIFY [0-9]+/NOTIFY/')
group=$(grep "Book club | \(Emma: One\|Noah: Two\|Emma: Three\)" "$work/desktop" | cut -d' ' -f2 | sort)
# The rest goes when the program ends
closed=$(sed -n 's/^CLOSE //p' "$work/desktop" | head -3 | sort)
if [[ $told == "$expected" && $group == "$closed" ]]; then
    echo "✓ notifications"
else
    echo "✗ notifications"
    cat "$work/desktop"
    grep "qml:\|script\|FAILED" "$work/log" || true
    exit 1
fi
