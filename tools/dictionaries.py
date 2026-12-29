#!/usr/bin/env python3
"""Writes app/desktop/dictionaries.tsv, the dictionaries that somebody can download inside the app.

They are the ones LibreOffice brings, taken from https://github.com/LibreOffice/dictionaries in the state of one day:

    python3 -I tools/dictionaries.py [commit]      without a commit the newest state

Nothing is downloaded here but the list of files. It names the size and the checksum of each, so the app takes nothing
else.
"""

import json
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE = ROOT / "app/desktop/dictionaries.tsv"
API = "https://api.github.com/repos/LibreOffice/dictionaries/"

# Names without a country, or ones that are written in another way
CODES = {
    "ar": "ar", "be-official": "be_BY", "ca": "ca_ES", "ca-valencia": "ca_ES_VALENCIA", "ckb": "ckb_IQ", "de_AT_frami": "de_AT",
    "de_CH_frami": "de_CH", "de_DE_frami": "de_DE", "eo": "eo", "fa-IR": "fa_IR", "fr": "fr_FR", "is": "is_IS", "lt": "lt_LT",
    "sr": "sr_RS", "sr-Latn": "sr_Latn_RS",
}
# With so few words nearly everything would be wrong, and the last two are written without spaces between the words
WITHOUT = {"bo", "gug", "kmr_Latn", "kn_IN", "or_IN", "pa_IN", "lo_LA", "th_TH"}


def ask(path):
    request = urllib.request.Request(API + path, headers={"User-Agent": "WhatsLight", "Accept": "application/vnd.github+json"})
    with urllib.request.urlopen(request, timeout=60) as answer:
        return json.load(answer)


def main():
    commit = sys.argv[1] if len(sys.argv) > 1 else ask("commits/master")["sha"]
    tree = ask(f"git/trees/{commit}?recursive=1")
    if tree["truncated"]:
        sys.exit("The list is not complete")
    files = {entry["path"]: entry for entry in tree["tree"] if entry["type"] == "blob"}
    lines = {}
    for path in files:
        name = Path(path).name.removesuffix(".dic")
        rules = path.removesuffix(".dic") + ".aff"
        if not path.endswith(".dic") or name.startswith("hyph_") or name in WITHOUT or rules not in files:
            continue
        code = CODES.get(name, name)
        if not re.fullmatch(r"[a-z]{2,3}(_[A-Z][a-z]{3})?(_[A-Z]{2})?(_[A-Z]+)?", code) or code in lines:
            sys.exit(f"{path}: which language is {code}?")
        aff, dic = files[rules], files[path]
        lines[code] = [code, path.removesuffix(".dic"), aff["size"], aff["sha"], dic["size"], dic["sha"]]
    rows = [[commit]] + [lines[code] for code in sorted(lines)]
    FILE.write_text("".join("\t".join(map(str, row)) + "\n" for row in rows))
    print(f"{len(lines)} dictionaries of {commit}")


main()
