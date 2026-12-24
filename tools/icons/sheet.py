#!/usr/bin/env python3
"""Draws all icons on one sheet to compare weight and size: python3 -I tools/icons/sheet.py sheet.png"""

import subprocess
import sys
from pathlib import Path

icons = sorted((Path(__file__).resolve().parents[2] / "icons").glob("*.svg"))
columns, cell = 14, 92
rows = (len(icons) + columns - 1) // columns
parts = [f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
         f'width="{columns * cell}" height="{rows * cell}"><rect width="100%" height="100%" fill="#fff"/>']
for index, icon in enumerate(icons):
    x, y = index % columns * cell, index // columns * cell
    parts.append(f'<image x="{x + 22}" y="{y + 10}" width="48" height="48" href="{icon.as_uri()}"/>'
                 f'<text x="{x + cell / 2}" y="{y + 78}" font-size="10" font-family="sans-serif" '
                 f'text-anchor="middle" fill="#555">{icon.stem}</text>')
parts.append("</svg>")
sheet = Path(sys.argv[1]).with_suffix(".svg")
sheet.write_text("".join(parts))
subprocess.run(["rsvg-convert", "--unlimited", "-o", sys.argv[1], str(sheet)], check=True)
