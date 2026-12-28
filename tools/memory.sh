#!/usr/bin/env bash
# How much memory the app takes after the same steps each time: started, every chat opened, all pages seen, hidden. In
# megabytes: what it has for itself, and with its part of what several programs share. Uses made-up chats.
# Usage: tools/memory.sh                     the development build
#        APP=…/AppRun tools/memory.sh        the program of an AppImage, which is what people have
#        DETAILS=folder                      also saves everything the system says about it at each step
#        ALL_DRIVERS=1                       it may load the drivers of all graphics cards, as on a laptop with two
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
app=${APP:-${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight}
[[ $app != */AppRun ]] || export APPDIR=${app%/AppRun} APPIMAGE=$app
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-memory.XXXXXX")
trap 'rm -rf "$work"' EXIT
cat >"$work/steps.js" <<'END'
const mark = name => { hand.wait(2500); console.log("MARK " + name); hand.wait(1200) }
mark("started")
const rows = Array.from({ length: Core.chats.count }, (_, at) => Core.chats.at(at)).filter(row => row && row.title)
for (const row of rows) {
    Ui.openChat(row.id)
    hand.wait(350)
    for (let i = 0; i < 6; ++i)
        hand.wheel(window.width - 200, 300, 3)
    hand.wait(250)
}
mark("chats")
for (const page of ["status", "channels", "calls", "settings", "chats"]) {
    Ui.go(page)
    hand.wait(500)
}
for (const row of rows.slice(0, 6)) {
    Ui.openChat(row.id)
    Ui.showInfo(row.id)
    hand.wait(400)
}
Ui.closeDrawer()
mark("pages")
hand.wait(20000)
mark("rest")
END
mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
[[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
export app work
timeout 170 "$root/tools/headless.sh" 1400x900 bash -c '
    [[ -z ${ALL_DRIVERS:-} ]] || unset __EGL_VENDOR_LIBRARY_FILENAMES
    "$app" --demo --size 1400x900 --script "$work/steps.js" >"$work/log" 2>&1 & program=$!
    seen=0
    while kill -0 $program 2>/dev/null; do
        marks=$(grep -c "MARK " "$work/log" || true)
        if [[ $marks -gt $seen ]]; then
            seen=$marks
            name=$(grep -o "MARK .*" "$work/log" | tail -1 | cut -c6-)
            awk -v name="$name" "/^Pss:/ {pss = \$2} /^Private_(Clean|Dirty):/ {own += \$2} /^Anonymous:/ {anonymous = \$2} /^AnonHugePages:/ {huge = \$2} /^Rss:/ {rss = \$2}
                END {printf \"%-8s own %4d  shared part %4d  all %4d  of it written %4d  in large pages %4d\n\", name, own/1024, pss/1024, rss/1024, anonymous/1024, huge/1024}" /proc/$program/smaps_rollup
            [[ -z ${DETAILS:-} ]] || cat /proc/$program/smaps >"$DETAILS/$name.smaps"
        fi
        sleep 0.2
    done'
grep -q "MARK rest" "$work/log" || { cat "$work/log"; exit 1; }
