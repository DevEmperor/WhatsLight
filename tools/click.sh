#!/usr/bin/env bash
# Clicks through the development build with made-up chats, on an invisible screen. Two tests run at once.
# Usage: tools/click.sh [test …]      all tests of tests/click without a name
#        SHOTS=folder tools/click.sh  saves the pictures the tests take
#        ALOUD=1                      also looks for things without a name for a screen reader
#        THEME=dark SIZE=800x560
#        JOBS=5                       more at once, only while nobody works on this computer
#        PATIENCE=300                 seconds for one test, for computers without a graphics card
#        APP=…/AppDir-test/AppRun     the program out of an AppImage, see packaging/appimage/build.sh
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
app=${APP:-${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight}
# As the start of an AppImage does it
[[ $app != */AppRun ]] || export APPDIR=${app%/AppRun} APPIMAGE=$app
size=${SIZE:-1400x900}
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-click.XXXXXX")
trap 'rm -rf "$work"' EXIT
[[ -n ${SHOTS:-} ]] && mkdir -p "$SHOTS"
if [[ $# -eq 0 ]]; then
    mapfile -t tests < <(cd "$root/tests/click" && printf '%s\n' *.js | grep -v '^prelude' | sed 's/\.js$//')
else
    tests=("$@")
fi
# A short video and a picture for the tests that need one
ffmpeg -v error -f lavfi -i testsrc=size=640x360:rate=25:duration=4 -f lavfi -i sine=duration=4 -pix_fmt yuv420p "$work/clip.mkv"
# A photo with music, as many post it as a status: the second picture comes after half of it
ffmpeg -v error -f lavfi -i testsrc=size=360x640:rate=2/15:duration=15 -f lavfi -i sine=duration=15 -pix_fmt yuv420p "$work/slow.mp4"
# The same with 48 MB of nothing at its end, so it is a large file that takes no room
{ cat "$work/slow.mp4"; printf '\x03\x00\x00\x00free'; } >"$work/large.mp4"
truncate -s +$((0x3000000 - 8)) "$work/large.mp4"
ffmpeg -v error -f lavfi -i gradients=size=1600x1000:c0=0x3b6e8f:c1=0xe8c39e:x0=0:y0=0:x1=0:y1=1000 -frames:v 1 "$work/painting.png"
# A picture one can look through in the middle
ffmpeg -v error -f lavfi -i "color=0xc1121f:size=600x600,format=rgba,geq=r='r(X,Y)':g='g(X,Y)':b='b(X,Y)':a='if(lt(hypot(X-300,Y-300),180),0,255)'" -frames:v 1 "$work/ring.png"
# And files nobody can open
for broken in broken.jpg broken.mkv hopeless.jpg; do head -c 5000 /dev/urandom >"$work/$broken"; done
mkdir "$work/dictionaries"
bash "$root/tests/click/dictionaries.sh" "$work/dictionaries"
for name in "${tests[@]}"; do
    { echo "const aloud = ${ALOUD:-0}, shots =\"${SHOTS:+$(realpath "$SHOTS")/}\", work = \"$work/\", clip = \"$work/clip.mkv\", painting = \"$work/painting.png\""; cat "$root/tests/click/prelude.js" "$root/tests/click/$name.js"; } >"$work/$name.js"
done
# Several windows at once can fill the memory of a dedicated NVIDIA card, the integrated one shares that of the system
mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
[[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
export root app size work
printf '%s\n' "${tests[@]}" | xargs -P "${JOBS:-2}" -I{} bash -c '
    # On a busy computer the invisible screen stands still at times, that says nothing about the program
    [[ {} != spelling ]] || export WHATSLIGHT_TEST_DICTIONARIES=$work/dictionaries
    for try in 1 2 3; do
        status=0
        SOUND=1 timeout "${PATIENCE:-80}" "$root/tools/headless.sh" "$size" "$app" --demo --size "$size" --theme "${THEME:-light}" \
            --script "$work/{}.js" >"$work/{}.log" 2>&1 || status=$?
        [[ $status -eq 0 ]] || ! grep -q "was not painted" "$work/{}.log" && break
        [[ $try -lt 3 ]] && command rm -f "$work/{}.js"-failed-*.png
    done
    [[ $status -eq 124 ]] && echo "FAILED: takes too long" >>"$work/{}.log"
    out=$(grep -v "dbus-daemon\|portal\|^$\|Gtk-WARNING\|kf.windowsystem" "$work/{}.log")
    if [[ $status -ne 0 ]] || grep -q "FAILED\|Error\|qml:.*\(Unable\|undefined\)" <<<"$out" || ! grep -q "^ok" <<<"$out"; then
        echo "✗ {}"; echo "$out"; touch "$work/failed"
        [[ -n ${SHOTS:-} ]] && command cp -f "$work/{}.js"-failed-*.png "$SHOTS" 2>/dev/null
    else echo "✓ {} ($(grep -c "^ok" <<<"$out") checks)"; fi
'
[[ ! -e $work/failed ]]
