#!/usr/bin/env python3
"""Draws all looks of the tray icon on a light and a dark panel, as Desktop::refreshTray makes them.

    tools/icons/tray.py FILE.png
"""

import pathlib
import re
import subprocess
import sys

ICONS = pathlib.Path(__file__).resolve().parent.parent.parent / "icons/app"
PLACE, SIZE = 40, 22  # of one icon in units of its drawing, and the icon in it


def drawing(name, ink):
    text = (ICONS / f"{name}.svg").read_text()
    return re.search(r"<svg[^>]*>(.*)</svg>", re.sub(r"<defs>.*?</defs>|<!--.*?-->", "", text, flags=re.S), re.S)[1].replace("currentColor", ink)


parts = []
for row, (panel, ink) in enumerate((("#eff0f1", "#232629"), ("#2a2e32", "#fcfcfc"))):
    parts.append(f'<rect y="{row * PLACE}" width="{8 * PLACE}" height="{PLACE}" fill="{panel}"/>')
    for column, (kind, dot) in enumerate((kind, dot) for plain in ("", "-symbolic") for kind in ("tray", "tray-quiet") for dot in (False, True)):
        plain = column > 3
        icon = drawing(kind + ("-unread" if dot and plain else "") + ("-symbolic" if plain else ""), ink)
        if dot and not plain:
            icon += f'<circle cx="17.38" cy="4.62" r="5.72" fill="{panel}"/><circle cx="17.38" cy="4.62" r="4.62" fill="#ea0038"/>'
        edge = (PLACE - SIZE) / 2
        parts.append(f'<g transform="translate({column * PLACE + edge} {row * PLACE + edge})">{icon}</g>')
svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {8 * PLACE} {2 * PLACE}">{"".join(parts)}</svg>'
subprocess.run(["rsvg-convert", "--width", "1600", "-o", sys.argv[1]], input=svg.encode(), check=True)
