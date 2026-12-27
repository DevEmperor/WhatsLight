#!/usr/bin/env bash
# From the click on Transcribe to the text in the bubble: the real app with a made-up account, the real helper, and the
# model as Handy keeps it. The first helper is killed, as a broken graphics driver would do it.
# Needs espeak-ng, ffmpeg and that model, which is only read. See tools/sample.sh for the account.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
export WHATSLIGHT_DEV=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}
app=$WHATSLIGHT_DEV/app/whatslight
place=models--handy-computer--parakeet-ultra-gguf/snapshots
if [[ -z ${OWN_HOME:-} ]]; then
    model=$(find -L "$HOME/.cache/huggingface/hub/$place" -name '*Q8_0.gguf' -print -quit 2>/dev/null) || true
    [[ -n $model ]] || { echo "no model on this computer, nothing tested"; exit; }
    home=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-sample.XXXXXX")
    # On the same disk a copy takes neither time nor space
    hub=$(mktemp -d "$WHATSLIGHT_DEV/speech.XXXXXX")
    trap 'rm -rf "$home" "$hub"' EXIT
    mkdir -p "$hub/$place/a1"
    cp --reflink=auto "$model" "$hub/$place/a1/"
    espeak-ng -v de -s 150 -w "$home/spoken.wav" "Guten Morgen, wir treffen uns heute um halb neun am Bahnhof."
    ffmpeg -v error -i "$home/spoken.wav" -ar 48000 -ac 1 -c:a libopus "$home/spoken.ogg"
    export HF_HUB_CACHE=$hub WHATSLIGHT_SAMPLE_HOME=$home WHATSLIGHT_SAMPLE_VOICE=/home/tester/spoken.ogg
    result=$(time=70 WHATSLIGHT_SAMPLE_BIN=$root/tests/speech.sh "$root/tools/sample.sh" test 2>&1) || true
    grep -E "^ok|^FAILED|transcribing on|helper ended" <<<"$result" | sed 's/.*\(transcribing on\|the transcription helper ended\)/        \1/' || true
    [[ $(grep -c "^ok" <<<"$result") == 6 ]] && ! grep -q "^FAILED" <<<"$result" && echo "✓ speech" && exit
    echo "✗ speech"
    tail -20 <<<"$result"
    exit 1
fi

# Inside, where the made-up account is. Without "test" it is only to be filled in.
[[ ${1:-} == test ]] || exec "$app"
{
    echo 'const aloud = 0, shots = "", clip = "", painting = ""'
    cat "$root/tests/click/prelude.js"
    cat <<'END'
open("Emma Clarke")
holds("the model of Handy is there", () => Core.state.speech.ready && Core.state.speech.models[0].handy && !Core.state.speech.models[0].own)
const words = () => (row("SPOKEN") && row("SPOKEN").message.extra.transcript || "").toLowerCase()
Core.send({ do: "transcribe", message: "SPOKEN" })
holds("the text, although the first helper was killed", () => words().includes("bahnhof"))
Core.send({ do: "forget_transcripts" })
holds("the text is gone", () => words() === "")
Ui.set("speech_device", "auto")
Core.send({ do: "transcribe", message: "SPOKEN" })
// The driver of a graphics card may need some seconds the first time
for (let i = 0; i < 30 && !words(); ++i)
    hand.wait(500)
holds("and comes again from the best device", () => words().includes("bahnhof"))
END
} >"$HOME/speech.js"
(until pkill -KILL -x whatslight-ai; do sleep 0.01; done; echo "ok      the first helper is killed") &
RUST_LOG=${RUST_LOG:-info} "$app" --script "$HOME/speech.js"
