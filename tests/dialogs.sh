#!/usr/bin/env bash
# The AppImage lets the desktop show its dialogs for files. A stand-in for the desktop answers here instead of the real
# one, so this test shows what WhatsLight asks for and what it does with the answer.
# APP=…/AppRun takes the program of an AppImage instead of the development build.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
app=${APP:-${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight}
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-dialogs.XXXXXX")
trap 'rm -rf "$work"' EXIT
ffmpeg -v error -f lavfi -i color=teal:size=640x480 -frames:v 1 "$work/A lake & more.png"

cat >"$work/desktop.py" <<'EOF'
import pathlib, sys
from gi.repository import Gio, GLib
work = pathlib.Path(sys.argv[1])
known = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="org.freedesktop.portal.FileChooser">
  <method name="OpenFile"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
  <method name="SaveFile"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
  <property name="version" type="u" access="read"/></interface></node>""")
bus = Gio.bus_get_sync(Gio.BusType.SESSION)

def call(connection, sender, path, interface, method, given, invocation):
    window, title, options = given.unpack()
    print(method, "|", title, "|", "several" if options.get("multiple") else "one", "|", window.split(":")[0], "|",
          " ".join(kind for _, kinds in options.get("filters", []) for _, kind in kinds)[:60], flush=True)
    request = f"/org/freedesktop/portal/desktop/request/{sender[1:].replace('.', '_')}/{options.get('handle_token', 'none')}"
    invocation.return_value(GLib.Variant("(o)", (request,)))
    chosen = (work / "A lake & more.png").as_uri()
    def answer():
        bus.emit_signal(sender, request, "org.freedesktop.portal.Request", "Response",
                        GLib.Variant("(ua{sv})", (0, {"uris": GLib.Variant("as", [chosen])})))
    GLib.timeout_add(300, answer)

bus.register_object("/org/freedesktop/portal/desktop", known.interfaces[0], call, lambda *_: GLib.Variant("u", 4), None)
Gio.bus_own_name_on_connection(bus, "org.freedesktop.portal.Desktop", Gio.BusNameOwnerFlags.NONE, None, None)
GLib.MainLoop().run()
EOF

{
    echo "const aloud = 0, shots = '', clip = '', painting = ''"
    cat "$root/tests/click/prelude.js" - <<'EOF'
open("Emma Clarke")
click("Attach")
hand.wait(400)
click("Photos & videos")
const panel = find(window.contentItem, "documents")
holds("the file from the dialog of the desktop is there", () => panel.files.length === 1 && panel.files[0].path.endsWith("/A lake & more.png"))
EOF
} >"$work/script.js"

export app work
timeout 60 "$root/tools/headless.sh" 1200x800 bash -c '
    unset QT_NO_XDG_DESKTOP_PORTAL
    python3 "$work/desktop.py" "$work" >"$work/asked" & desktop=$!
    until busctl --user --no-pager list 2>/dev/null | grep -q org.freedesktop.portal.Desktop; do sleep 0.1; done
    # As the start of an AppImage does it
    APPDIR=$(dirname "$app") APPIMAGE=$app "$app" --demo --size 1200x800 --theme light --script "$work/script.js"
    kill $desktop' >"$work/log" 2>&1 || true
grep "^ok\|^FAILED" "$work/log" || cat "$work/log"
cat "$work/asked"
# The dialog also has to know the window it belongs to, which only exists on a screen
window=wayland
[[ ${SCREEN:-} != none ]] || window=
if ! grep -q "^FAILED" "$work/log" && grep -q "^ok .*dialog of the desktop" "$work/log" && grep -q "^OpenFile | Photos & videos | several | $window | " "$work/asked"; then
    echo "✓ dialogs of the desktop"
else
    echo "✗ dialogs of the desktop"
    exit 1
fi
