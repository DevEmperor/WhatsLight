#!/usr/bin/env python3
"""Looks whether WhatsApp or the libraries of WhatsLight have changed. No account takes part in it.

GitHub runs it once a month (.github/workflows/watch.yml) and opens an issue with the results. Every check writes one
file into a folder, "issue" makes the text of the issue from them. docs/MAINTENANCE.md says what to do then.

Usage: tools/watch.py <folder> reach <program>   connect up to the QR code, with engine/examples/reach.rs
       tools/watch.py <folder> requests <files>  compare our requests with files of tools/wa-reference/fetch.sh
       tools/watch.py <folder> versions          newer versions of what WhatsLight is built on
       tools/watch.py <folder> security          known holes in the libraries, needs cargo-audit
       tools/watch.py <folder> newest [commit]   build and test a copy with the newest whatsapp-rust, or with this one
       tools/watch.py <folder> note <name> <fine|look|broken> <text>
       tools/watch.py <folder> issue
"""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
LIBRARY = "oxidezap/whatsapp-rust"
ORDER = {"build": "WhatsLight on today's Arch Linux", "reach": "Connection", "requests": "Requests of our own",
         "versions": "Newer versions", "newest": "Newest whatsapp-rust", "security": "Known security holes"}
MARKS = {"fine": "✅", "look": "🔎", "broken": "❌"}

# What the engine asks by hand because the library cannot, with the words that have to stand in WhatsApp Web's files
BY_HAND = {
    "Reports about the account (reports.rs)": ['"gdpr"', '"urn:xmpp:whatsapp:account"', "report_type"],
    "Exceptions of the privacy settings (privacy.rs)": ['"contact_blacklist"', "addressing_mode"],
}

ACCOUNT = """## By hand, with a real account

The checks above end where an account begins. This takes about ten minutes:

- [ ] Send and receive a text, a photo, a voice message and a document
- [ ] Reply, react, edit, delete for everyone
- [ ] Read marks and "typing" arrive on both sides
- [ ] Write in a group with a mention, open its info
- [ ] Watch a status, open a channel
- [ ] A voice call and a video call, in both directions
- [ ] Load an old photo, which has to come from the phone
- [ ] Settings → Privacy opens without an error
"""


def note(folder, name, state, text, details=""):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{name}.json").write_text(json.dumps({"state": state, "text": text, "details": details}), encoding="utf-8")
    print(f"{state}: {text}" + (f"\n{details}" if details else ""))


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "monthly-check"})
    if url.startswith("https://api.github.com/") and os.environ.get("GITHUB_TOKEN"):
        request.add_header("Authorization", "Bearer " + os.environ["GITHUB_TOKEN"])
    with urllib.request.urlopen(request, timeout=30) as answer:
        return answer.read().decode()


def github(path):
    return json.loads(fetch("https://api.github.com/repos/" + path))


def run(command, **options):
    return subprocess.run(command, capture_output=True, text=True, **options)


def pinned():
    """The commit of whatsapp-rust that WhatsLight uses"""
    return re.search(rf'{LIBRARY}", rev = "([0-9a-f]+)"', (ROOT / "engine/Cargo.toml").read_text()).group(1)


def reach(folder, program):
    with tempfile.TemporaryDirectory() as home:
        env = {"HOME": home, "TMPDIR": home, "PATH": os.environ["PATH"]}
        for attempt in range(3):
            answer = run([program], env=env, timeout=150)
            if answer.returncode == 0:
                break
    text = answer.stdout.strip() or "The program ended without an answer"
    note(folder, "reach", "broken" if answer.returncode else "fine", text, answer.stderr.strip()[-3000:] if answer.returncode else "")


def requests(folder, files):
    """Every numbered request that WhatsLight or the library sends still has to be one WhatsApp Web knows."""
    command = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "x86_64-unknown-linux-gnu"]
    packages = json.loads(run(command, cwd=ROOT, check=True).stdout)["packages"]
    library = next(pathlib.Path(p["manifest_path"]).parent for p in packages if p["name"] == "whatsapp-rust")
    known = (library / "wacore/src/iq/mex_operations.rs").read_text(encoding="utf-8")
    numbers = dict(re.findall(r'^pub mod (\w+) \{.*?DOC_ID: &str = "(\d+)"', known, re.M | re.S))
    used = {}
    for place, who in ((library / "src", "whatsapp-rust"), (ROOT / "engine/src", "WhatsLight")):
        for file in place.rglob("*.rs"):
            for name in re.findall(r"(?:mex_operations|known)::(\w+)", file.read_text(encoding="utf-8")):
                if name in numbers:
                    used[name] = who
    scripts = "\n".join(file.read_text(encoding="utf-8", errors="replace") for file in sorted(pathlib.Path(files).glob("js/*.js")))
    if len(used) < 10 or len(scripts) < 5_000_000:
        return note(folder, "requests", "broken", f"Nothing to compare: {len(used)} requests, {len(scripts)} characters of WhatsApp Web")
    gone = [f"- `{name}` ({used[name]}): number {numbers[name]} is gone" for name in sorted(used) if numbers[name] not in scripts]
    for what, words in BY_HAND.items():
        gone += [f"- {what}: `{word}` is gone" for word in words if word not in scripts]
    many = len(used) + len(BY_HAND)
    revision = re.search(r'client_revision\\*"?:\s*(\d+)', (pathlib.Path(files) / "index.html").read_text(encoding="utf-8", errors="replace"))
    where = f"WhatsApp Web {revision.group(1)}" if revision else "WhatsApp Web"
    if gone:
        note(folder, "requests", "look", f"{where} no longer has {len(gone)} of {many} requests. Old ones often work for a while", "\n".join(gone))
    else:
        note(folder, "requests", "fine", f"{where} still has all {many} requests")


def versions(folder):
    lines = []
    number = lambda text: tuple(int(part) for part in re.findall(r"\d+", text)[:3])
    ahead = github(f"{LIBRARY}/compare/{pinned()}...main")
    if ahead["ahead_by"]:
        newest = github(f"{LIBRARY}/releases/latest")
        since = ahead["base_commit"]["commit"]["committer"]["date"][:10]
        lines.append(f"- [whatsapp-rust]({ahead['html_url']}): {ahead['ahead_by']} commits since ours of {since}, "
                     f"last release [{newest['tag_name']}]({newest['html_url']}) of {newest['published_at'][:10]}")
    ours = re.search(r'^version = "([\d.]+)"', (ROOT / "engine/Cargo.toml").read_text(), re.M).group(1)
    newest = github("crmne/zapfast/releases/latest")
    if number(newest["tag_name"]) > number(ours):
        lines.append(f"- ZapFast: [{newest['tag_name']}]({newest['html_url']}), the engine is based on {ours}")
    ours = re.search(r'transcribe-cpp = \{ version = "=([\d.]+)"', (ROOT / "ai/Cargo.toml").read_text()).group(1)
    listed = [json.loads(line) for line in fetch("https://index.crates.io/tr/an/transcribe-cpp").splitlines()]
    newest = max((one["vers"] for one in listed if not one["yanked"] and "-" not in one["vers"]), key=number)
    if number(newest) > number(ours):
        lines.append(f"- transcribe-cpp: {newest}, ours is {ours}")
    note(folder, "versions", "look" if lines else "fine", f"{len(lines)} of 3 have something newer" if lines else "Everything is current",
         "\n".join(lines))


def security(folder):
    answer = run(["cargo", "audit", "--json"], cwd=ROOT)
    if not answer.stdout:
        return note(folder, "security", "broken", "cargo-audit did not run", answer.stderr[-2000:])
    report = json.loads(answer.stdout)
    lines = []
    for hole in report["vulnerabilities"]["list"]:
        about, package = hole["advisory"], hole["package"]
        fixed = ", ".join(hole["versions"]["patched"]) or "no version yet"
        lines.append(f"- {package['name']} {package['version']}: [{about['title']}](https://rustsec.org/advisories/{about['id']}), fixed in {fixed}")
    text = f"{len(lines)} in {report['lockfile']['dependency-count']} libraries"
    note(folder, "security", "look" if lines else "fine", text, "\n".join(lines))


def newest(folder, commit=""):
    """Works in a copy, because it changes the version in engine/Cargo.toml."""
    head = commit or github(f"{LIBRARY}/commits/main")["sha"]
    if head == pinned() and not commit:
        return note(folder, "newest", "fine", "WhatsLight already uses it")
    name = f"[{head[:7]}](https://github.com/{LIBRARY}/commit/{head})"
    # The tools ask git for the top of the project, so the copy is a work tree and not only files
    copy = pathlib.Path(tempfile.mkdtemp(prefix="whatslight-newest-")) / "whatslight"
    subprocess.run(["git", "worktree", "add", "-q", "--detach", copy, "HEAD"], cwd=ROOT, check=True)
    try:
        manifest = copy / "engine/Cargo.toml"
        manifest.write_text(manifest.read_text().replace(pinned(), head))
        tests = run([copy / "tools/unit.sh"], cwd=copy)
        answer = tests.stdout.strip()
        details = f"```\n{answer[:4000] or tests.stderr[-3000:]}\n```"
        counts = re.search(r"(\d+) passed, (\d+) failed", answer)
        if not counts:
            places = len(re.findall(r": error", answer))
            note(folder, "newest", "look", f"{name} needs changes in {places or 'some'} places", details)
        elif tests.returncode:
            note(folder, "newest", "look", f"{name} builds without a change, {counts.group(2)} of the tests fail", details)
        else:
            note(folder, "newest", "fine", f"{name} builds without a change and all {counts.group(1)} tests pass. It can be taken over")
    finally:
        subprocess.run(["git", "worktree", "remove", "--force", copy], cwd=ROOT)
        shutil.rmtree(copy.parent, ignore_errors=True)


def issue(folder):
    rows, details = [], []
    for name, title in ORDER.items():
        file = folder / f"{name}.json"
        found = json.loads(file.read_text(encoding="utf-8")) if file.exists() else {"state": "broken", "text": "Did not run to its end", "details": ""}
        rows.append(f"| {MARKS[found['state']]} | {title} | {found['text']} |")
        if found["details"]:
            details += [f"<details><summary>{title}</summary>", "", found["details"], "", "</details>", ""]
    guide = "[docs/MAINTENANCE.md](../blob/main/docs/MAINTENANCE.md)"
    print("WhatsApp changes without notice, so this looks once a month whether WhatsLight still fits.", "",
          "| | Check | Result |", "|---|---|---|", *rows, "", *details,
          f"{MARKS['look']} means that there is something to look at, not that something is broken. {guide} says what to do.", "",
          ACCOUNT, sep="\n")


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    folder, what, *rest = sys.argv[1:]
    checks = {"reach": reach, "requests": requests, "versions": versions, "security": security, "newest": newest, "note": note, "issue": issue}
    checks[what](pathlib.Path(folder), *rest)


if __name__ == "__main__":
    main()
