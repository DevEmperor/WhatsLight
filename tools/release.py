#!/usr/bin/env python3
"""Builds everything that belongs to a release into one folder, and publishes it if asked to.

    tools/release.py              the AppImage and the signed release.json, in ~/.cache/whatslight-build/release, and beside
                                  them AppDir-test for the click tests, before anybody is asked whether to publish
    tools/release.py --publish    a release at GitHub with them. The AppImage is only built again if a file has changed since.
                                  Nothing of it stays on this computer
    tools/release.py FOLDER       puts them somewhere else, where they stay

What is new comes from the section of this version in CHANGELOG.md, the version itself from the file VERSION. "Updates"
in docs/ARCHITECTURE.md explains release.json. The key for it never comes near this folder: the setting
whatslight.keystore of git (git config whatslight.keystore FILE) names a file with storeFile and storePassword, as Android
projects have it.
"""

import base64
import datetime
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import padding
from cryptography.hazmat.primitives.serialization import pkcs12

ROOT = pathlib.Path(__file__).resolve().parent.parent
# tools/tidy.sh all clears it away
FOLDER = pathlib.Path(os.environ.get("WHATSLIGHT_BUILD") or pathlib.Path.home() / ".cache/whatslight-build") / "release"
WIKI = "https://github.com/DevEmperor/WhatsLight/wiki"


def run(*command, **options):
    print("+", *command, flush=True)
    return subprocess.run([str(word) for word in command], cwd=ROOT, check=True, **options)


def say(*command):
    return run(*command, capture_output=True, text=True).stdout


def state():
    """All files as git would commit them now. A commit of exactly these has the same one."""
    with tempfile.TemporaryDirectory() as folder:
        beside = {"env": {**os.environ, "GIT_INDEX_FILE": f"{folder}/index"}, "capture_output": True, "text": True}
        run("git", "read-tree", "HEAD", **beside)
        run("git", "add", "--all", **beside)
        return run("git", "write-tree", **beside).stdout.strip()


def section(version):
    """What CHANGELOG.md says about this version."""
    found = re.search(rf"^## {re.escape(version)} \([^\n]*\)\n(.*?)(?=^## |\Z)", (ROOT / "CHANGELOG.md").read_text(), re.M | re.S)
    if not found:
        sys.exit(f"CHANGELOG.md says nothing about {version}")
    return found[1].strip()


def highlights(text):
    """The first list of the section. WhatsLight shows it before somebody updates."""
    lines = []
    for line in text.splitlines():
        if line.startswith("- "):
            lines.append(line[2:].strip())
        elif lines and line.startswith("  "):
            lines[-1] += " " + line.strip()
        elif lines:
            break
    lines = [re.sub(r"\[([^]]*)\]\([^)]*\)|[*`]", r"\1", line) for line in lines]
    if not lines or len(lines) > 8 or any(len(line) > 95 for line in lines):
        sys.exit("The first list of this version has to be short enough to be read before an update, with at most 8 lines "
                 "of 95 characters. The rest belongs into a second one below it")
    return lines


def sign(text):
    where = say("git", "config", "whatslight.keystore").strip()
    entries = dict(line.split("=", 1) for line in pathlib.Path(where).read_text().splitlines() if "=" in line and not line.startswith("#"))
    store = pathlib.Path(where).parent / entries["storeFile"].strip()
    key = pkcs12.load_pkcs12(store.read_bytes(), entries["storePassword"].strip().encode()).key
    # The first line keeps the signature from being used for anything else
    signed = ("WhatsLight release\n" + text).encode()
    signature = key.sign(signed, padding.PKCS1v15(), hashes.SHA256())
    # The programs that are already out there use exactly this one
    known = serialization.load_der_public_key((ROOT / "packaging/release-key.der").read_bytes())
    known.verify(signature, signed, padding.PKCS1v15(), hashes.SHA256())
    return base64.b64encode(signature).decode()


def main():
    named = [word for word in sys.argv[1:] if word != "--publish"]
    if len(named) > 1 or any(word.startswith("-") for word in named):
        sys.exit(__doc__)
    folder = pathlib.Path(named[0]).resolve() if named else FOLDER
    folder.mkdir(parents=True, exist_ok=True)
    version = (ROOT / "VERSION").read_text().strip()
    text = section(version)
    notes = highlights(text)
    if version not in (ROOT / "docs/pictures/badge-version.svg").read_text():
        sys.exit("The sign in README.md has another version, run tools/badges.py")
    if f'version="{version}"' not in (ROOT / "packaging/net.devemperor.whatslight.metainfo.xml").read_text():
        sys.exit("packaging/net.devemperor.whatslight.metainfo.xml does not know this version")
    if "--publish" in sys.argv:
        if say("git", "status", "--porcelain"):
            sys.exit("There are changes that are not committed")
        if f"v{version}" not in say("git", "tag", "--points-at", "HEAD").split():
            sys.exit(f"The current commit does not have the tag v{version}")

    image = folder / f"WhatsLight-{version}-x86_64.AppImage"
    built, now = folder / "built-from", state()
    if "--publish" in sys.argv and image.exists() and built.exists() and built.read_text() == now:
        print("The AppImage has been built from exactly these files already")
    else:
        built.unlink(missing_ok=True)
        run("packaging/appimage/build.sh", folder, env={**os.environ, "TEST": "" if "--publish" in sys.argv else "both"})
        if state() != now:
            sys.exit("Files were changed while the AppImage was built")
        built.write_text(now)
    if (said := say(image, "--version").split()) != ["whatslight", version]:
        sys.exit(f"The AppImage says that it is {said}")

    data = image.read_bytes()
    news = json.dumps({"format": 1, "version": version, "date": datetime.date.today().isoformat(), "notes": notes,
                       "files": {"linux-x86_64": {"name": image.name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}}},
                      ensure_ascii=False, indent=1)
    release = folder / "release.json"
    release.write_text(json.dumps({"signed": news, "signature": sign(news)}, ensure_ascii=False, indent=1))
    print(news)

    if "--publish" in sys.argv:
        said = folder / "notes.md"
        said.write_text(f"{text}\n\n**Install:** download `{image.name}`, allow it to run, and open it. The [wiki]({WIKI}/Install) shows how. "
                        "An installed WhatsLight updates itself.\n")
        run("git", "push", "origin", "HEAD", f"v{version}")
        # The files first, so that nobody finds a release without them
        run("gh", "release", "create", f"v{version}", image, release, "--draft", "--verify-tag", "--title", f"WhatsLight {version}", "--notes-file", said)
        run("gh", "release", "edit", f"v{version}", "--draft=false", "--latest")
        said.unlink()
        # The folders of the builds grow to 40 GB and more otherwise
        run("tools/tidy.sh", "all")


if __name__ == "__main__":
    main()
