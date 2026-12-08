#!/usr/bin/env python3
"""Create the browser and Windows icon from the existing 16px U238 sprite."""
from io import BytesIO
from pathlib import Path
import struct

from PIL import Image

root = Path(__file__).resolve().parents[1]
sprite = Image.open(root / "assets/icons/U238_16.png").convert("RGBA")
assert sprite.size == (16, 16)

sizes = (16, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 80, 96, 128, 256)
directory = bytearray(struct.pack("<HHH", 0, 1, len(sizes)))
body = bytearray()
for size in sizes:
    # Bei DPI-Zwischengrößen auffüllen, statt die Quellpixel ungleich zu strecken.
    pixels = 16 * (size // 16)
    frame = Image.new("RGBA", (size, size))
    pad = (size - pixels) // 2
    frame.paste(sprite.resize((pixels, pixels), Image.Resampling.NEAREST), (pad, pad))
    encoded = BytesIO()
    frame.save(encoded, format="PNG", optimize=True)
    data = encoded.getvalue()
    offset = 6 + 16 * len(sizes) + len(body)
    directory.extend(struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset))
    body.extend(data)
(root / "web/favicon.ico").write_bytes(directory + body)
