#!/usr/bin/env python3
"""Draws every sign written in aura.rs into glyphs.png, in the order of glyphs.txt.
Needs Pillow and Noto Serif CJK (SIL Open Font License); the trigrams are drawn by hand."""
import os, re
from PIL import Image, ImageDraw, ImageFont
here = os.path.dirname(os.path.abspath(__file__))
COLS, CELL = 16, 72
src = "\n".join(l.split("//")[0] for l in open(here + "/../aura.rs", encoding="utf-8"))
signs = []
for s in re.findall(r'"([^"]*)"', src):
    for c in s:
        if ord(c) > 0x2000 or c == "·":
            if c not in signs: signs.append(c)
font = ImageFont.truetype("/usr/share/fonts/opentype/noto/NotoSerifCJK-Bold.ttc", 62, index=2)
img = Image.new("L", (COLS * CELL, -(-len(signs) // COLS) * CELL))
d = ImageDraw.Draw(img)
for i, c in enumerate(signs):
    x, y = i % COLS * CELL, i // COLS * CELL
    if 0x2630 <= ord(c) <= 0x2637:
        bits = ord(c) - 0x2630
        for k in range(3):
            t = y + 14 + k * 18
            # the top line is the lowest bit
            if bits >> k & 1: d.rectangle((x + 10, t, x + 31, t + 8), 255); d.rectangle((x + 41, t, x + 62, t + 8), 255)
            else: d.rectangle((x + 10, t, x + 62, t + 8), 255)
    else:
        d.text((x + CELL / 2, y + CELL / 2), c, 255, font=font, anchor="mm")
img.save(here + "/glyphs.png", optimize=True)
open(here + "/glyphs.txt", "w", encoding="utf-8").write("".join(signs))
print(len(signs), "sinais", img.size)
