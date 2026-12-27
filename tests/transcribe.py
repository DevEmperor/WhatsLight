#!/usr/bin/env python3
"""Turns a computer voice into text with the real helper and model, on every device, and says how long that takes.

Needs espeak-ng, ffmpeg and the model, which Handy or WhatsLight downloaded before. It is only read. Without it there is
nothing to test. The helper runs without network and without the home folder.
Usage: tests/transcribe.py [folder with whatslight-ai]
"""
import array
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time

if "GENTLE" not in os.environ:
    gently = pathlib.Path(__file__).resolve().parent.parent / "tools/gently.sh"
    os.execv(gently, [str(gently), *sys.argv])

home = pathlib.Path.home()
cache = pathlib.Path(os.environ.get("WHATSLIGHT_DEV", home / ".cache/whatslight-dev"))
program = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else cache / "app/ai").resolve()
stores = (home / ".cache/huggingface/hub").glob("models--handy-computer--parakeet-ultra-gguf/snapshots/*/*Q8_0.gguf")
model = next(stores, None)
if model is None:
    print("no model on this computer, nothing tested")
    sys.exit()

SENTENCE = "Guten Morgen, wir treffen uns heute um halb neun am Bahnhof und fahren dann gemeinsam weiter. "
PAUSE = array.array("f", bytes(4 * 8_000))
failed = False


def check(name, right, seen=""):
    global failed
    failed |= not right
    print(f"{'ok     ' if right else 'FAILED '} {name}{'' if right else f': {seen}'}")


def voice(text):
    """A computer voice as the helper wants it: numbers at 16 kHz."""
    with tempfile.NamedTemporaryFile(suffix=".wav") as file:
        subprocess.run(["espeak-ng", "-v", "de", "-s", "150", "-w", file.name, text], check=True)
        command = ["ffmpeg", "-v", "error", "-i", file.name, "-ac", "1", "-ar", "16000", "-f", "f32le", "pipe:1"]
        return array.array("f", subprocess.run(command, check=True, capture_output=True).stdout)


class Helper:
    def __init__(self, *arguments):
        seal = ["bwrap", "--dev-bind", "/", "/", "--tmpfs", "/home", "--ro-bind", str(program), "/tmp/ai",
                "--ro-bind", str(model.resolve()), "/tmp/model.gguf", "--unshare-net", "--die-with-parent", "--setenv", "HOME", "/home"]
        self.process = subprocess.Popen([*seal, "/tmp/ai/whatslight-ai", *arguments], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=subprocess.DEVNULL)

    def line(self):
        return json.loads(self.process.stdout.readline() or b"{}")

    def text(self, samples):
        """The answer, and the parts it was worked on in."""
        self.process.stdin.write(json.dumps({"id": "a", "samples": len(samples)}).encode() + b"\n" + samples.tobytes())
        self.process.stdin.flush()
        parts = []
        while "from" in (answer := self.line()):
            parts.append(answer)
        return answer, parts

    def end(self):
        self.process.stdin.close()
        return self.process.wait(20)


cards = Helper("cards").line()
print("graphics cards:", ", ".join(card["name"] for card in cards) or "none")
short = voice(SENTENCE)
long = array.array("f")
while len(long) < 150 * 16_000:
    long += short + PAUSE

for device, name in [("auto", "the best there is"), *((card["id"], card["name"]) for card in cards), ("0000:99:00.0", "a card that is gone"),
                     ("cpu", "the processor")]:
    start = time.monotonic()
    helper = Helper("/tmp/model.gguf", device, "6")
    ready = helper.line()
    loaded = time.monotonic() - start
    check(f"ready with {name}", ready.get("ready") is True and (ready["card"] == name or name.startswith(("a card", "the "))), ready)
    times = []
    for _ in range(2):
        start = time.monotonic()
        answer, _parts = helper.text(short)
        times.append(time.monotonic() - start)
    words = answer.get("text", "").lower()
    check("  hears the sentence", all(word in words for word in ["guten morgen", "bahnhof", "gemeinsam"]), answer)
    starts = answer.get("times", [])
    check("  and when each word starts", len(starts) == len(words.split()) and starts == sorted(starts) and starts[-1] > 20, answer)
    start = time.monotonic()
    answer, parts = helper.text(long)
    whole = time.monotonic() - start
    check("  a long message in parts", len(parts) >= 3 and parts[-1]["to"] == 1 and answer.get("text", "").count("Bahnhof") >= 20, (parts, answer))
    check("  ends with its input", helper.end() == 0)
    print(f"         {ready.get('card') or 'processor'}: loaded in {loaded:.2f} s, {len(short) / 16_000:.0f} s of voice in {times[0]:.2f} s, "
          f"again in {times[1]:.2f} s, {len(long) / 16_000:.0f} s in {whole:.2f} s")
sys.exit(failed)
