#!/usr/bin/env python3
"""Draws the small signs at the top of README.md into docs/pictures. Run it after VERSION has changed.

Signs from another website depend on it, and one of them came out broken at GitHub. The words are drawn as shapes, so
they look the same everywhere. Needs fonttools and the font DejaVu Sans.
"""
import pathlib
import subprocess

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
SIGNS = {
    "version": ("Version", (ROOT / "VERSION").read_text().strip()),
    "license": ("License", "MIT"),
    "system": ("Linux", "AppImage"),
    "qt": ("Made with", "Qt 6"),
}
HEIGHT, SIDE, SIZE = 22, 8, 11.5

font = TTFont(subprocess.run(["fc-match", "-f", "%{file}", "DejaVu Sans:style=Book"], check=True, capture_output=True, text=True).stdout)
letters, names, scale = font.getGlyphSet(), font.getBestCmap(), SIZE / font["head"].unitsPerEm


def write(text, x):
    """The shape of a text that starts at x, and where it ends."""
    pen = SVGPathPen(letters, ntos=lambda number: f"{number:.2f}".rstrip("0").rstrip("."))
    for letter in text:
        glyph = letters[names[ord(letter)]]
        glyph.draw(TransformPen(pen, (scale, 0, 0, -scale, x, HEIGHT / 2 + SIZE * 0.365)))
        x += glyph.width * scale
    return pen.getCommands(), x


for name, (left, right) in SIGNS.items():
    first, middle = write(left, SIDE)
    middle = round(middle + SIDE - 1)
    second, end = write(right, middle + SIDE - 1)
    width = round(end + SIDE)
    (ROOT / f"docs/pictures/badge-{name}.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{HEIGHT}" viewBox="0 0 {width} {HEIGHT}">'
        f'<title>{left}: {right}</title>'
        f'<path fill="#3b4a54" d="M5 0H{middle}V{HEIGHT}H5a5 5 0 0 1-5-5V5a5 5 0 0 1 5-5"/>'
        f'<path fill="#1a8a50" d="M{middle} 0H{width - 5}a5 5 0 0 1 5 5V{HEIGHT - 5}a5 5 0 0 1-5 5H{middle}"/>'
        f'<path fill="#fff" d="{first}{second}"/></svg>\n')
