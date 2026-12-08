#!/usr/bin/env python3
"""Bind a built HTML page to the exact leaderboard script it was built with."""
import hashlib
from pathlib import Path
import re
import sys

root = Path(sys.argv[1])
index = root / "index.html"
html = index.read_text(encoding="utf-8")
script = re.search(r'<script\b[^>]*\bsrc="((?:\./)?leaderboard(?:\.[0-9a-f]{16})?\.js)"[^>]*>', html)
if not script:
    raise SystemExit("Leaderboard-Skript fehlt in der gebauten index.html.")

original = root / script.group(1)
content = original.read_bytes()
digest = hashlib.sha256(content).hexdigest()[:16]
versioned = root / f"leaderboard.{digest}.js"
versioned.write_bytes(content)
index.write_text(html[:script.start(1)] + "./" + versioned.name + html[script.end(1):], encoding="utf-8")
