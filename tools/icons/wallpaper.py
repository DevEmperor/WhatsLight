#!/usr/bin/env python3
"""Draws the pattern behind the messages: icons/app/wallpaper.svg, a tile that repeats without a seam.

Every drawing is made for WhatsLight. It sits around (0, 0) in a box of about 40 x 40 units and only has lines.
"""

import math
import random
from pathlib import Path

SIZE = 412
COLUMNS = 8
ROWS = 9


def circle(x, y, r):
    return f"M{x - r} {y}a{r} {r} 0 1 0 {2 * r} 0a{r} {r} 0 1 0 {-2 * r} 0"


def polygon(points, count, inner, outer, turn=-90):
    parts = []
    for i in range(count * 2):
        radius = outer if i % 2 == 0 else inner
        angle = math.radians(turn + i * 180 / count)
        parts.append(f"{radius * math.cos(angle):.1f} {radius * math.sin(angle):.1f}")
    return "M" + "L".join(parts) + "z" + points


DRAWINGS = {
    "bubble": "M-15-12h30a4 4 0 0 1 4 4V5a4 4 0 0 1-4 4H-4l-8 7V9h-3a4 4 0 0 1-4-4V-8a4 4 0 0 1 4-4z" + circle(-8, -1.5, 1) + circle(0, -1.5, 1) + circle(8, -1.5, 1),
    "phone": "M-9-18H9a3 3 0 0 1 3 3v30a3 3 0 0 1-3 3H-9a3 3 0 0 1-3-3v-30a3 3 0 0 1 3-3zM-12-12h24M-12 11h24M-2 14.500h4",
    "camera": "M-17-8h7l3-5H7l3 5h7a2 2 0 0 1 2 2v17a2 2 0 0 1-2 2h-34a2 2 0 0 1-2-2V-6a2 2 0 0 1 2-2z" + circle(0, 2, 7) + circle(0, 2, 3),
    "letter": "M-18-11h36v23h-36zM-18-11L0 4l18-15M-18 12l13-12M18 12L5 0",
    "plane": "M-18-1L18-15 9 15-2 6zM18-15L-2 6v10l5-6",
    "heart": "M0 15C-24 0-16-15-7-13c4 .8 6 3.500 7 6 1-2.500 3-5.200 7-6 9-2 17 13-7 28zM-10-6c-1.500 1.500-1.800 4-.8 6.500",
    "star": polygon("", 5, 7.5, 17),
    "note": "M-7 11V-13L11-17V7" + circle(-11, 11, 4) + circle(7, 7, 4) + "M-7-7L11-11",
    "headphones": "M-16 5V1a16 16 0 0 1 32 0v4M-16 4h3a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-1a4 4 0 0 1-4-4V6a2 2 0 0 1 2-2zM16 4h-3a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h1a4 4 0 0 0 4-4V6a2 2 0 0 0-2-2z",
    "cup": "M-13-3h22v9a9 9 0 0 1-9 9h-4a9 9 0 0 1-9-9zM9-1h3a4.500 4.500 0 0 1 0 9H8.500M-7-8c-3-3 3-4 0-8M1-8c-3-3 3-4 0-8",
    "cupcake": "M-12 2h24L8 17H-8zM-12 2c-5-1-4-8 1-8 0-7 7-9 11-6 5-3 11 0 11 6 5 0 6 7 1 8M-4 6l1 7M4 6l-1 7" + circle(0, -15, 2),
    "pizza": "M-16-11C-6-17 6-17 16-11L0 18zM-13-6C-5-11 5-11 13-6" + circle(-4, -1, 2.2) + circle(4, 0, 2.2) + circle(0, 8, 1.6),
    "icecream": "M-9 0L0 19 9 0M-11 0h22M-10-2a10 10 0 1 1 20 0M-5.500 7L4 3M-3 13L6 7M-4-7c1-2.500 2.500-3.500 5-4",
    "apple": "M0-7c-4-3.500-14-2.500-14 7C-14 9-7 17-3.500 17c1.500 0 2-1 3.500-1s2 1 3.500 1C7 17 14 9 14 0c0-9.500-10-10.500-14-7zM0-7c0-4 1.500-7 4.500-9M4-10c2 .5 5-.5 6-4-3-.8-5.500 1-6 4",
    "cat": "M-14-3v-13l8 5H6l8-5v13c0 10-5 17-14 17S-14 7-14-3zM-6-1v2.500M6-1v2.500M-2 5h4l-2 2zM0 7c-.5 3-4 3-5 1M0 7c.5 3 4 3 5 1M-19 3l6 1M-19 9l7-1.500M19 3l-6 1M19 9l-7-1.500",
    "fish": "M-18 0C-10-12 5-12 11 0c-6 12-21 12-29 0zM11 0l8-8v16zM-3-8c4 5 4 11 0 16M4-3l3 3-3 3" + circle(-11, -2, 1),
    "bird": "M-17 1c6 1 8-2 9-6 1-5 5-8 9-8s8 3 8 8c0 9-5 16-14 16-6 0-10-4-12-10zM9-7l7 2.500L9-2M-6 2c3 4 9 4 11-1M-5 11l-2 6M1 11v6" + circle(3, -7, 0.8),
    "cactus": "M-8 9H8l-2 9H-6zM-5 9V-11a5 5 0 0 1 10 0V9M-5 1h-4a4 4 0 0 1-4-4v-3M5-3h4a4 4 0 0 0 4-4v-3M0-9v3M0-1v3",
    "flower": "".join(
        f"M0 0c{6 * math.cos(math.radians(a - 40)):.1f} {6 * math.sin(math.radians(a - 40)) - 0:.1f} "
        f"{16 * math.cos(math.radians(a - 28)):.1f} {16 * math.sin(math.radians(a - 28)):.1f} "
        f"{13 * math.cos(math.radians(a)):.1f} {13 * math.sin(math.radians(a)):.1f}"
        f"s{-10 * math.cos(math.radians(a - 60)) + 0:.1f} {-10 * math.sin(math.radians(a - 60)):.1f} "
        f"{-13 * math.cos(math.radians(a)):.1f} {-13 * math.sin(math.radians(a)):.1f}"
        for a in range(-90, 270, 72)
    ),
    "leaf": "M-14 14C-20-6-4-18 16-16 18 6 6 18-14 14zM-17 18C-9 6-2-1 8-8M-5 3v-9M1-2h9M-10 8h12",
    "tree": "M0-18L10-5H5L13 7H-13L-5-5h-5zM-3 7v10M3 7v10M-3 17h6",
    "sun": circle(0, 0, 7.5) + "".join(
        f"M{11.5 * math.cos(math.radians(a)):.1f} {11.5 * math.sin(math.radians(a)):.1f}L{17 * math.cos(math.radians(a)):.1f} {17 * math.sin(math.radians(a)):.1f}"
        for a in range(0, 360, 45)
    ),
    "cloud": "M-11 9a7 7 0 0 1-1-14 11 11 0 0 1 20.500-3A8.500 8.500 0 0 1 10 9zM-6 14l-2 4M1 14l-2 4M8 14l-2 4",
    "moon": "M5-16A16 16 0 1 0 16 6 13 13 0 0 1 5-16zM11-12v5M8.500-9.500h5M15-3v3M13.500-1.500h3",
    "umbrella": "M-17 1a17 17 0 0 1 34 0c-3-3-8-3-11 0-3-3-9-3-12 0-3-3-8-3-11 0zM0-16v-3M0-1v14a3.500 3.500 0 0 1-7 0",
    "balloon": "M0 7c-7 0-12-7-12-14S-7-18 0-18 12-14 12-7 7 7 0 7zM-2.500 10L0 7l2.500 3zM0 10c-5 4 5 6 0 10M-7-8c0-3 2-5 4-5.500",
    "gift": "M-15-6h30v6h-30zM-13 0h26v16h-26zM-3-6v22M3-6v22M0-6c-5-1-10-4-8-8s7 1 8 8c1-7 6-12 8-8S5-7 0-6z",
    "key": circle(-9, 0, 7) + circle(-9, 0, 2.5) + "M-2 0h20M12 0v6M17 0v5",
    "lock": "M-11-3h22a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-22a2 2 0 0 1-2-2V-1a2 2 0 0 1 2-2zM-7-3v-6a7 7 0 0 1 14 0v6M0 5v4" + circle(0, 4, 1.8),
    "bulb": "M-5 9c0-5-6-7-6-14a11 11 0 0 1 22 0c0 7-6 9-6 14zM-5 13H5M-3 17h6M-3 9v-8l3 2 3-2v8",
    "pencil": "M-16 16l3-10L9-16l7 7L-6 13zM-13 6l7 7M5-12l7 7M-15 12l3 3",
    "book": "M0-9c-5-4-11-4-17-2v21c6-2 12-2 17 2 5-4 11-4 17-2v-21c-6-2-12-2-17 2zM0-9v21M-12-5c3-.6 5-.3 7 .8M-12 1c3-.6 5-.3 7 .8M12-5c-3-.6-5-.3-7 .8M12 1c-3-.6-5-.3-7 .8",
    "glasses": circle(-10, 2, 7.5) + circle(10, 2, 7.5) + "M-2.500 1c1.500-2 3.500-2 5 0M-17.500 1l2-9M17.500 1l-2-9",
    "clock": circle(0, 0, 15) + "M0-9v9l6 5M0-12.500v1M0 11.500v1M-12.500 0h1M11.500 0h1",
    "bicycle": circle(-11, 6, 7) + circle(11, 6, 7) + "M-11 6l5-12H6L0 6zM11 6L5-10h5M-9-9h6M-6-6L0 6",
    "car": "M-18 7V0l5-2 4-7H6l6 7 6 2v7zM-7-9l0 0M-11-2h22M-1-9v7" + circle(-9, 8, 3.8) + circle(9, 8, 3.8),
    "rocket": "M0-19c7 5 9 13 6 24H-6C-9-6-7-14 0-19zM-7-1l-6 7v7l7-5M7-1l6 7v7L6 8M-3 9c0 4 1 6 3 10 2-4 3-6 3-10" + circle(0, -6, 3),
    "planet": circle(0, 0, 10) + "M-9 4.500C-16 8-19 11-18 12.500 -16 16 4 7 13-1c5-5 7-8 5-10-1-1.500-5-.5-10 2.500M-5-4h4M2 3h3",
    "mountain": "M-19 13L-6-11 2 4 6-2 19 13zM-10-3l3 2 2-3 3 4",
    "boat": "M-17 7h34l-6 9h-22zM-1 7v-24M-1-16L-13 3H-1M2-12c7 4 10 9 11 15H2zM-19 19c3-2 5-2 8 0s5 2 8 0 5-2 8 0 5 2 8 0",
    "house": "M-17-1L0-16 17-1M-13-4v19h26V-4M-4 15V5h8v10M8-9v-6h4v10",
    "tent": "M0-13L-18 14h36zM0-13l-3-4M0-13l3-4M0-3L-7 14H7z",
    "bell": "M-13 9c3-3 4-6 4-11a9 9 0 0 1 18 0c0 5 1 8 4 11zM-3.500 12.500a3.500 3.500 0 0 0 7 0M0-11v-4M-16-6c0-3 1-5 3-7M16-6c0-3-1-5-3-7",
    "dice": "M-15-6L0-14 15-6V8L0 16-15 8zM-15-6L0 2 15-6M0 2v14" + circle(0, -6, 1.2) + circle(-9.5, 1, 1.1) + circle(-5, 9, 1.1) + circle(7.500, 5, 1.1),
    "crown": "M-16 10l-2-17 9 7 9-12 9 12 9-7-2 17zM-16 14h32" + circle(0, -14, 1.8),
    "anchor": circle(0, -14, 3) + "M0-11v27M-7-6H7M-15 5c0 7 7 11 15 11s15-4 15-11M-18 9l3-5 4 4M18 9l-3-5-4 4",
    "mushroom": "M-16 1C-16-9-9-15 0-15S16-9 16 1zM-5 1c0 6 0 9-2 14H7C5 10 5 7 5 1" + circle(-7, -5, 2.2) + circle(2, -9, 2) + circle(8, -4, 2),
    "smiley": circle(0, 0, 14.5) + "M-5.500-5v2.500M5.500-5v2.500M-7.500 3c3 6.500 12 6.500 15 0",
    "bolt": "M3-18L-10 2h8L-4 18 10-4H2z",
    "magnifier": circle(-4, -4, 11) + "M4 4L16 16M-10-5c0-3 2-5.500 5-6",
    "tulip": "M0 18V0M0 0c-7 0-9-6-8-15l5 5 3-6 3 6 5-5c1 9-1 15-8 15zM0 14c-6 0-9-3-10-8 5 0 9 3 10 8M0 11c4 0 7-3 8-7-4 0-7 3-8 7",
    "whale": "M-18 1c0-8 7-11 14-11C5-10 9-2 11 1c3 0 5-3 5-7-3 0-4-2-4-4 3-1 5 0 6 2 2-2 3-2 4-1 0 3-1 4-3 5 0 9-6 15-16 15h-11C-14 11-18 7-18 1zM-14 5c4 2 8 2 11 0M-6-14c0-3-2-4-4-4M-6-14c0-3 2-4 4-4" + circle(-10, -2, 0.9),
    "sock": "M-7-17H6v18l9 8c4 5-2 10-7 7L-5 6c-1.500-1.500-2-3-2-5zM-7-11H6M-7-7H6M8 16c0-4 2-6 6-7",
    "cherry": circle(-8, 9, 6) + circle(8, 11, 6) + "M-7 3C-6-5-2-11 6-16M9 5C10-3 9-10 6-16M6-16c-6-3-11-2-14 2 5 3 11 2 14-2",
}

FILLERS = [
    circle(0, 0, 2),
    circle(0, 0, 3.4),
    "M0-4V4M-4 0H4",
    "M-3-3L3 3M3-3L-3 3",
    polygon("", 4, 1.8, 5),
    "M0 4C-7-.5-4-4.500-2-4c1.200.2 1.700 1 2 1.800C.3-3 .8-3.800 2-4c2-.5 5 3.500-2 8z",
    "M-6 0c2-3 4-3 6 0s4 3 6 0",
    "M0-4L4 3H-4z",
]


def place(path, x, y, turn, scale):
    """The drawing, and once more on the other side if it crosses an edge"""
    reach = 24 * scale
    result = []
    for dx in (-SIZE, 0, SIZE):
        for dy in (-SIZE, 0, SIZE):
            if -reach < x + dx < SIZE + reach and -reach < y + dy < SIZE + reach:
                result.append(
                    f'<path transform="translate({x + dx:.1f} {y + dy:.1f}) rotate({turn:.0f}) scale({scale:.2f})" d="{path}"/>'
                )
    return result


def main():
    chance = random.Random(11)
    names = list(DRAWINGS)
    chance.shuffle(names)
    # The second time a drawing appears far away from the first
    order = names + names[: COLUMNS * ROWS - len(names)]
    lines = []
    dx, dy = SIZE / COLUMNS, SIZE / ROWS
    for row in range(ROWS):
        for column in range(COLUMNS):
            # Every other column is lower, so no straight lines show
            x = (column + 0.5) * dx + chance.uniform(-2.5, 2.5)
            y = (row + (0.5 if column % 2 else 0)) * dy + chance.uniform(-2, 2)
            lines += place(DRAWINGS[order[row * COLUMNS + column]], x, y, chance.uniform(-24, 24), chance.uniform(0.92, 1.02))
            # The gap below, between two columns
            lines += place(chance.choice(FILLERS), x + dx / 2, y + chance.choice((-1, 1)) * dy * 0.25 + 1, chance.uniform(-40, 40), 0.72)
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" width="{SIZE}" height="{SIZE}">\n'
        '<g fill="none" stroke="#000" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">\n'
        + "\n".join(lines)
        + "\n</g>\n</svg>\n"
    )
    (Path(__file__).resolve().parents[2] / "icons/app/wallpaper.svg").write_text(svg)


main()
