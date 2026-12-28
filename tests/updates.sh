#!/usr/bin/env bash
# WhatsLight as a single file: it installs itself, finds a new version, refuses a wrong one, puts the right one into its
# place, hands over to it and removes itself again. The development build with made-up chats, a stand-in for the
# releases at GitHub with a key of its own, and a home folder made for this.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-updates.XXXXXX")
server=
trap '[[ -z $server ]] || kill $server 2>/dev/null; rm -rf "$work"' EXIT
version=$(cat "$root/VERSION")
mkdir -p "$work/home/Downloads" "$work/pages"

# A small program that behaves like the start of an AppImage, with the mark of one in its head
image() { # version, file
    cc -O1 -D "VERSION=\"$1\"" -D "FOLDER=\"$(realpath "$app")\"" -x c -o "$2" - <<'EOF'
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
int main(int count, char **words)
{
    char self[PATH_MAX] = "";
    if (count == 2 && strcmp(words[1], "--version") == 0)
        return puts("whatslight " VERSION) < 0;
    setenv("APPIMAGE", realpath("/proc/self/exe", self), 1);
    setenv("APPDIR", FOLDER, 1);
    return execv(FOLDER "/whatslight", words);
}
EOF
    printf 'AI\x02' | dd of="$2" bs=1 seek=8 conv=notrunc status=none
}
image "$version" "$work/home/Downloads/WhatsLight.AppImage"
image 9.9.9 "$work/pages/WhatsLight-9.9.9-x86_64.AppImage"

openssl genrsa -out "$work/key.pem" 2048 2>/dev/null
openssl rsa -in "$work/key.pem" -RSAPublicKey_out -outform DER -out "$work/key.der" 2>/dev/null
python3 - "$work" <<'EOF'
import base64, hashlib, json, pathlib, subprocess, sys
work = pathlib.Path(sys.argv[1])
image = work / "pages/WhatsLight-9.9.9-x86_64.AppImage"
data = image.read_bytes()
news = json.dumps({"format": 1, "version": "9.9.9", "notes": ["Letters fly to the other side", "Chats are sorted by the weather"],
                   "files": {"linux-x86_64": {"name": image.name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}}})
for name, first in ("right", "WhatsLight release\n"), ("foreign", "Another release\n"):
    signature = subprocess.run(["openssl", "dgst", "-sha256", "-sign", work / "key.pem"], input=(first + news).encode(), capture_output=True, check=True).stdout
    (work / f"pages/{name}.json").write_text(json.dumps({"signed": news, "signature": base64.b64encode(signature).decode()}))
EOF
# "/now/…" says what comes with the next questions
cat >"$work/server.py" <<'EOF'
import http.server, pathlib, sys
pages = pathlib.Path(sys.argv[1])
now = {"news": "right", "file": "whole"}
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        path = self.path
        if path.startswith("/now/"):
            _, _, what, how = path.split("/")
            now[what] = how
            data = b"ok"
        elif path == "/latest/download/release.json":
            data = (pages / (now["news"] + ".json")).read_bytes()
        elif path == "/download/v9.9.9/WhatsLight-9.9.9-x86_64.AppImage":
            data = (pages / path.rsplit("/", 1)[1]).read_bytes()
            if now["file"] == "broken":
                data = data[:-1] + b"?"
        else:
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)
    def log_message(self, *_):
        pass
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
print(server.server_port, flush=True)
server.serve_forever()
EOF
python3 "$work/server.py" "$work/pages" >"$work/port" &
server=$!
until [[ -s $work/port ]]; do sleep 0.05; done
address=http://127.0.0.1:$(cat "$work/port")

script() { # name, what it does
    {
        echo "const aloud = 0, shots = \"${SHOTS:+$(realpath "$SHOTS")/}\", server = \"$address\""
        cat "$root/tests/click/prelude.js"
        cat <<'EOF'
const tell = (what, how) => { const ask = new XMLHttpRequest(); ask.open("GET", server + "/now/" + what + "/" + how); let done = false; ask.onreadystatechange = () => { if (ask.readyState === 4) done = true }; ask.send(); until(() => done) }
EOF
        cat
    } >"$work/$1.js"
}
script first <<'EOF'
opened()
sees("offers to install itself", "Install WhatsLight on this computer?")
picture("install")
Desktop.autostart = true
click("Install", 300)
sees("says that it is installed", "WhatsLight is installed")
hand.check("and knows it", Installation.settled && Installation.file === "~/.local/bin/whatslight")
sees("finds the new version", "New version 9.9.9")
picture("update")
click("See what is new")
opened()
sees("shows what is new in it", "Letters fly to the other side")
picture("update-news")
hand.press("Escape")
until(() => Ui.covers === 0)

// One that somebody has changed on the way
tell("file", "broken")
click("Update", 100)
sees("refuses a changed file", "The update failed")
picture("update-failed")
hand.check("and says why", Updater.problem.includes("isn't the file"))

Ui.push("settings", { name: "general" })
hand.wait(500)
reach("What is new", 300, 600)
picture("update-settings")
Ui.go("chats")

// News somebody else has signed
tell("news", "foreign")
Updater.look()
holds("ignores news with another signature", () => Updater.state === "failed" && Updater.problem.includes("isn't signed"))
tell("news", "right")
tell("file", "whole")

// A dialog is open, so it does not start again under the hands of somebody
Updater.look()
holds("looks again", () => Updater.state === "")
Ui.dialog("news")
opened()
Updater.update()
holds("puts the new version into its place", () => Updater.state === "ready")
hand.wait(2500)
hand.check("and waits with the start", Updater.state === "ready" && Updater.busy)
hand.press("Escape", 0)
sees("offers to start it", "Version 9.9.9 is ready")
picture("update-ready")
Ui.dialog("news")
opened()
EOF
script second <<'EOF'
until(() => Core.chats.count)
hand.check("the file from the download hands over", Installation.settled && Installation.file === "~/.local/bin/whatslight")
Ui.dialog("uninstall")
opened()
picture("uninstall")
click("Remove", 100)
EOF
export root app work address
mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
[[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
export WHATSLIGHT_TEST_RELEASES=$address WHATSLIGHT_TEST_RELEASE_KEY=$work/key.der
unset XDG_CONFIG_HOME XDG_STATE_HOME XDG_CACHE_HOME XDG_DATA_HOME
start() { # script
    HOME=$work/home OWN_HOME=1 timeout "${PATIENCE:-80}" "$root/tools/headless.sh" "${SCREENSIZE:-1200x800}" "$work/home/Downloads/WhatsLight.AppImage" \
        --demo --outside --size 1200x800 --theme "${THEME:-light}" --script "$work/$1.js" >"$work/log" 2>&1 || true
    cat "$work/log" >>"$work/all"
}
failed=()
check() { # what, command
    if "${@:2}"; then echo "ok $1"; else failed+=("$1"); fi
}
[[ -n ${SHOTS:-} ]] && mkdir -p "$SHOTS"
place=$work/home/.local/bin/whatslight
start first
check "the new version is in its place" test "$("$place" --version)" = "whatslight 9.9.9"
check "the menu starts it there" grep -qxF "Exec=$place %u" "$work/home/.local/share/applications/net.devemperor.whatslight.desktop"
check "so does the key" grep -qxF "Exec=$place --toggle" "$work/home/.local/share/kglobalaccel/net.devemperor.whatslight.window.desktop"
check "its name is hidden from the menu" grep -qx "NoDisplay=true" "$work/home/.local/share/applications/net.devemperor.whatslight.window.desktop"
check "after the end the desktop shows a start again" grep -qx "X-KDE-StartupNotify=true " "$work/home/.local/share/applications/net.devemperor.whatslight.desktop"
check "so does the start with the desktop" grep -qxF "Exec=$place --hidden" "$work/home/.config/autostart/net.devemperor.whatslight.desktop"
check "nothing is left of the download" test ! -e "$work/home/.local/bin/.whatslight-update"
start second
check "nothing is left after removing it" test -z "$(find "$work/home/.local/share" "$work/home/.local/bin" "$work/home/.config/autostart" -type f -iname "*whatslight*")"
grep "^ok\|FAILED" "$work/all" || true
if [[ ${#failed[@]} -eq 0 ]] && ! grep -q "FAILED\|qml:.*\(Unable\|undefined\)" "$work/all" && (($(grep -c "^ok" "$work/all") > 12)); then
    echo "✓ updates"
else
    printf '✗ %s\n' "updates" "${failed[@]}"
    grep -v "^ok\|dbus-daemon\|portal\|^$" "$work/all" | tail -30
    exit 1
fi
