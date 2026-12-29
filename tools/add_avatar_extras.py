"""Adds Anton's newer moods and props to the modular avatar.

Only adds what is missing: existing art, moods and manifest entries are never
changed, so your own drawings stay as they are. New images are placeholders;
replace any of them with your own art of the same name and size.

Run from the repo root:  python3 tools/add_avatar_extras.py
"""
import json
import os
from PIL import Image, ImageDraw, PngImagePlugin

ROOT = os.path.join("src", "assets", "avatar", "naruto")
PPU = 4
INK = (40, 42, 52, 255)


def u(*v):
    return [x * PPU for x in v]


def save(img, rel):
    path = os.path.join(ROOT, rel)
    if os.path.exists(path):
        return
    os.makedirs(os.path.dirname(path), exist_ok=True)
    meta = PngImagePlugin.PngInfo()
    meta.add_text("Description", f"Placeholder for {rel}. Replace with your own art of the same size.")
    img.save(path, pnginfo=meta)


def canvas(w, h):
    img = Image.new("RGBA", (w * PPU, h * PPU), (0, 0, 0, 0))
    return img, ImageDraw.Draw(img)


def props():
    W = 2 * PPU // 2
    img, d = canvas(40, 18)
    d.chord(u(2, 2, 38, 30), 180, 360, fill=(224, 96, 63, 255), outline=INK, width=W)
    d.rounded_rectangle(u(1, 12, 39, 17), radius=2 * PPU, fill=(243, 195, 74, 255), outline=INK, width=W)
    d.ellipse(u(16, 0, 24, 7), fill=(245, 239, 230, 255), outline=INK, width=W)
    save(img, "accessories/beanie.png")

    img, d = canvas(20, 26)
    d.polygon(u(10, 2, 18, 25, 2, 25), fill=(185, 174, 207, 255), outline=INK)
    for y in (10, 16, 22):
        d.line(u(10 - (y - 2) * 0.35, y, 10 + (y - 2) * 0.35, y), fill=(245, 196, 81, 255), width=2 * PPU)
    d.ellipse(u(7, 0, 13, 6), fill=(232, 160, 180, 255), outline=INK, width=W)
    save(img, "accessories/partyhat.png")

    img, d = canvas(46, 26)
    d.polygon(u(4, 22, 16, 6, 30, 2, 40, 10, 42, 20, 36, 22), fill=(217, 54, 62, 255), outline=INK)
    d.rounded_rectangle(u(1, 18, 39, 25), radius=3 * PPU, fill=(245, 239, 230, 255), outline=INK, width=W)
    d.ellipse(u(38, 16, 45, 23), fill=(245, 239, 230, 255), outline=INK, width=W)
    save(img, "accessories/santahat.png")

    img, d = canvas(34, 12)
    d.rounded_rectangle(u(1, 1, 15, 11), radius=3 * PPU, fill=(30, 27, 46, 255), outline=INK, width=W)
    d.rounded_rectangle(u(19, 1, 33, 11), radius=3 * PPU, fill=(30, 27, 46, 255), outline=INK, width=W)
    d.line(u(15, 4, 19, 4), fill=INK, width=W)
    d.line(u(4, 3, 8, 3), fill=(255, 255, 255, 180), width=PPU)
    d.line(u(22, 3, 26, 3), fill=(255, 255, 255, 180), width=PPU)
    save(img, "accessories/sunglasses.png")

    img, d = canvas(50, 60)
    d.pieslice(u(2, 2, 48, 40), 180, 360, fill=(111, 179, 224, 255), outline=INK, width=W)
    d.pieslice(u(16, 2, 34, 40), 180, 360, fill=(246, 199, 68, 255), outline=INK, width=W)
    d.line(u(25, 21, 25, 54), fill=INK, width=2 * PPU)
    d.arc(u(25, 50, 33, 58), 0, 180, fill=INK, width=2 * PPU)
    save(img, "accessories/umbrella.png")

    img, d = canvas(14, 18)
    d.polygon(u(1, 2, 13, 2, 11, 17, 3, 17), fill=(223, 241, 251, 255), outline=(63, 140, 191, 255))
    d.rectangle(u(2.5, 8, 11.5, 16), fill=(124, 198, 242, 255))
    d.line(u(9, 0, 7, 10), fill=(224, 96, 63, 255), width=PPU)
    save(img, "accessories/cup.png")

    img, d = canvas(26, 30)
    d.rectangle(u(1, 1, 25, 29), fill=(255, 255, 255, 255), outline=INK, width=W)
    d.rectangle(u(4, 4, 22, 21), fill=(111, 179, 224, 255))
    d.polygon(u(4, 21, 11, 12, 16, 18, 19, 15, 22, 21), fill=(123, 196, 127, 255))
    d.ellipse(u(16, 6, 20, 10), fill=(246, 199, 68, 255))
    save(img, "accessories/photo.png")

    img, d = canvas(22, 26)
    d.rectangle(u(1, 1, 21, 25), fill=(255, 244, 184, 255), outline=(201, 162, 58, 255), width=W)
    for y in (7, 12, 17):
        d.line(u(4, y, 18, y), fill=(160, 130, 60, 255), width=PPU)
    save(img, "accessories/note.png")

    img, d = canvas(22, 18)
    d.chord(u(2, 4, 20, 17), 0, 180, fill=(200, 116, 46, 255), outline=INK, width=W)
    d.polygon(u(11, 0, 14, 7, 11, 10, 8, 7), fill=(255, 179, 71, 255))
    save(img, "accessories/diya.png")

    img, d = canvas(16, 30)
    d.arc(u(4, 0, 12, 8), 180, 360, fill=INK, width=PPU)
    d.polygon(u(8, 4, 13, 9, 3, 9), fill=(184, 137, 30, 255))
    d.rectangle(u(3, 9, 13, 24), fill=(246, 199, 68, 255), outline=(184, 137, 30, 255), width=W)
    d.ellipse(u(6, 13, 10, 20), fill=(255, 240, 180, 255))
    d.polygon(u(3, 24, 13, 24, 8, 29), fill=(184, 137, 30, 255))
    save(img, "accessories/lantern.png")

    img, d = canvas(44, 12)
    for i in range(9):
        x = 3 + i * 4.75
        y = 4 + (1 - abs(i - 4) / 4) * 4
        d.ellipse(u(x - 2.5, y - 2.5, x + 2.5, y + 2.5), fill=[(246, 199, 68, 255), (224, 96, 63, 255)][i % 2], outline=INK, width=PPU // 2)
    save(img, "accessories/garland.png")

    img, d = canvas(40, 40)
    for (x, y, r, c) in [(8, 10, 4, (232, 96, 160, 190)), (30, 8, 3, (123, 196, 127, 190)), (14, 28, 5, (111, 179, 224, 190)), (32, 30, 4, (246, 199, 68, 190)), (22, 18, 3, (185, 120, 230, 190))]:
        d.ellipse(u(x - r, y - r, x + r, y + r), fill=c)
    save(img, "accessories/colors.png")

    img, d = canvas(18, 18)
    d.ellipse(u(1, 3, 17, 17), fill=(224, 96, 63, 255), outline=INK, width=W)
    d.polygon(u(9, 4, 6, 1, 9, 2.5, 12, 1), fill=(123, 196, 127, 255))
    d.line(u(9, 10, 9, 6), fill=(255, 255, 255, 255), width=PPU)
    d.line(u(9, 10, 12, 10), fill=(255, 255, 255, 255), width=PPU)
    save(img, "accessories/timer.png")


ACC = {
    "beanie": {"file": "accessories/beanie.png", "parent": "head", "at": [60, 24], "z": 6},
    "partyhat": {"file": "accessories/partyhat.png", "parent": "head", "at": [60, 12], "z": 6},
    "santahat": {"file": "accessories/santahat.png", "parent": "head", "at": [62, 20], "z": 6},
    "sunglasses": {"file": "accessories/sunglasses.png", "parent": "head", "at": [62, 48.5], "z": 5},
    "umbrella": {"file": "accessories/umbrella.png", "parent": "root", "at": [86, 26], "z": 7},
    "cup": {"file": "accessories/cup.png", "parent": "root", "at": [84, 78], "z": 7},
    "photo": {"file": "accessories/photo.png", "parent": "root", "at": [88, 66], "z": 7},
    "note": {"file": "accessories/note.png", "parent": "root", "at": [88, 68], "z": 7},
    "diya": {"file": "accessories/diya.png", "parent": "root", "at": [86, 84], "z": 7},
    "lantern": {"file": "accessories/lantern.png", "parent": "root", "at": [88, 74], "z": 7},
    "garland": {"file": "accessories/garland.png", "parent": "torso", "at": [60, 60], "z": 3},
    "colors": {"file": "accessories/colors.png", "parent": "root", "at": [60, 64], "z": 8},
    "timer": {"file": "accessories/timer.png", "parent": "root", "at": [32, 80], "z": 7},
}
HIDE = {"beanie": ["crown", "headlamp"], "santahat": ["crown", "headlamp"], "partyhat": ["crown"]}

SEQ = {
    "shake": {"target": "root", "period": 0.12, "channels": {"x": [[0, -1.2], [0.5, 1.2], [1, -1.2]]}},
    "dance_bounce": {"target": "root", "period": 0.5, "channels": {"y": [[0, 0], [0.25, -6], [0.5, 0], [0.75, -6], [1, 0]], "rotation": [[0, -8], [0.5, 8], [1, -8]]}},
    "fan_arm": {"target": "arm_right", "period": 0.25, "channels": {"rotation": [[0, -60], [0.5, -110], [1, -60]]}},
    "side_hop": {"target": "root", "period": 0.7, "channels": {"x": [[0, -7], [0.5, 7], [1, -7]], "y": [[0, 0], [0.25, -5], [0.5, 0], [0.75, -5], [1, 0]]}},
    "lean": {"target": "root", "period": 1.2, "channels": {"rotation": [[0, -10], [0.5, -16], [1, -10]]}},
    "pop": {"target": "root", "period": 0.6, "channels": {"y": [[0, 0], [0.3, -8], [0.6, 0], [1, 0]]}},
}

MOODS = {
    "dance": {"eyes": "happy", "mouth": "grin", "play": [{"seq": "dance_bounce"}, {"seq": "arm_wave", "target": "arm_left", "speed": 1.6}, {"seq": "arm_wave", "target": "arm_right", "phase": 0.5, "speed": 1.6}, {"seq": "step", "speed": 1.1}], "effects": ["notes"]},
    "shiver": {"eyes": "wide", "mouth": "wavy", "pose": {"arm_left": {"rotation": 35}, "arm_right": {"rotation": -35}}, "play": [{"seq": "shake"}], "effects": ["snow"]},
    "fan": {"eyes": "tired", "mouth": "open", "play": [{"seq": "fan_arm"}, {"seq": "pant"}], "effects": ["sweat"]},
    "dodge": {"eyes": "wide", "mouth": "open", "play": [{"seq": "side_hop"}, {"seq": "step", "speed": 1.5}], "effects": ["rain"]},
    "windy": {"eyes": "closed", "mouth": "wavy", "pose": {"arm_left": {"rotation": 40}}, "play": [{"seq": "lean"}, {"seq": "arm_swing", "target": "arm_right", "speed": 2}], "effects": ["wind"]},
    "impressed": {"eyes": "sparkle", "mouth": "open", "play": [{"seq": "pop", "once": True}, {"seq": "breathe"}], "effects": ["stars"]},
}


def main():
    props()
    path = os.path.join(ROOT, "manifest.json")
    m = json.load(open(path))
    opts = m["slots"]["accessories"]["options"]
    for name, acc in ACC.items():
        opts.setdefault(name, {"file": acc["file"], "parent": acc["parent"], "at": acc["at"], "anchor": [0.5, 0.5], "z": acc["z"]})
    hide = m["slots"]["accessories"].setdefault("hideWhen", {})
    for k, v in HIDE.items():
        hide.setdefault(k, v)
    for k, v in SEQ.items():
        m["sequences"].setdefault(k, v)
    for name, mood in MOODS.items():
        rel = f"animations/{name}.json"
        m["moods"].setdefault(name, rel)
        p = os.path.join(ROOT, rel)
        if not os.path.exists(p):
            json.dump({"mood": name, **mood}, open(p, "w"), indent=2)
    json.dump(m, open(path, "w"), indent=2)


if __name__ == "__main__":
    main()
