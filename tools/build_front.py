"""Regenerates src/index.html, src/bugsy-happy.svg and docs/bugsy.svg from moth.py.

Run from the repo root:  python3 tools/build_front.py .
"""
import sys, os
sys.path.insert(0, os.path.dirname(__file__))
from moth import svg, EYES, MOUTHS
root = sys.argv[1]
src = os.path.join(root, "src")
os.makedirs(src, exist_ok=True)
pet_svg = svg(fx=True, extra_attrs='id="moth" data-eyes="open" data-mouth="smile"')
eyes_css = "\n".join(f'#moth[data-eyes="{k}"] .eyes-{k}{{display:inline}}' for k in EYES)
mouth_css = "\n".join(f'#moth[data-mouth="{k}"] .mouth-{k}{{display:inline}}' for k in MOUTHS)
acc_css = "\n".join(f'#moth.has-{a} .acc-{a}{{display:inline}}' for a in ["scarf","headlamp","glasses","crown","hardhat","sign"])
html = f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<title>Bugsy</title>
<link rel="stylesheet" href="pet.css" />
<style>
{eyes_css}
{mouth_css}
{acc_css}
</style>
</head>
<body>
<div id="stage">
  <div id="bubble" aria-live="polite"></div>
  <div id="pet" data-mode="idle">
{pet_svg}
  </div>
  <div id="particles"></div>
</div>
<script src="vendor/pixi.min.js"></script>
<script src="avatar/modular.js"></script>
<script src="pet.js"></script>
</body>
</html>
'''
open(os.path.join(src, "index.html"), "w").write(html)
# A static happy Bugsy for the card window and README.
open(os.path.join(src, "bugsy-happy.svg"), "w").write(svg("happy","grin",("scarf",),static=True,fx=False))
open(os.path.join(root, "docs", "bugsy.svg"), "w").write(svg("open","smile",(),static=True,fx=False))
