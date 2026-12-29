"""Draws the neutral placeholder art for the modular avatar.

Every file this writes is a stand-in. Replace any of them with your own art
using the same file name and size, and the renderer picks it up. Sizes and
anchor points are listed in src/assets/avatar/naruto/README.md.

Run from the repo root:  python3 tools/make_avatar_placeholders.py
"""
import json
import os
from PIL import Image, ImageDraw, PngImagePlugin

ROOT = os.path.join("src", "assets", "avatar", "naruto")
PPU = 4  # pixels per rig unit; the rig is 120 x 120 units

SKIN = (200, 204, 214, 255)
CLOTH = (150, 156, 172, 255)
LINE = (62, 66, 80, 255)
INK = (40, 42, 52, 255)
WHITE = (255, 255, 255, 255)


def canvas(w, h):
    return Image.new("RGBA", (w * PPU, h * PPU), (0, 0, 0, 0))


def u(*v):
    return [x * PPU for x in v]


def save(img, rel):
    path = os.path.join(ROOT, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    meta = PngImagePlugin.PngInfo()
    meta.add_text("Description", f"Placeholder for {rel}. Replace with your own art of the same size.")
    img.save(path, pnginfo=meta)


def body():
    w = 4 * PPU // 4 * 1  # outline width in px
    img = canvas(48, 46)
    d = ImageDraw.Draw(img)
    d.ellipse(u(2, 1, 46, 43), fill=SKIN, outline=LINE, width=2 * w)
    save(img, "body/head.png")

    img = canvas(30, 32)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle(u(1, 1, 29, 31), radius=8 * PPU, fill=CLOTH, outline=LINE, width=2 * w)
    save(img, "body/torso.png")

    for side in ("left", "right"):
        img = canvas(10, 26)
        d = ImageDraw.Draw(img)
        d.rounded_rectangle(u(1, 1, 9, 25), radius=4 * PPU, fill=SKIN, outline=LINE, width=2 * w)
        save(img, f"body/arm_{side}.png")

        img = canvas(11, 31)
        d = ImageDraw.Draw(img)
        d.rounded_rectangle(u(1, 1, 10, 26), radius=4 * PPU, fill=CLOTH, outline=LINE, width=2 * w)
        d.rounded_rectangle(u(0.5, 24, 10.5, 30.5), radius=3 * PPU, fill=LINE)
        save(img, f"body/leg_{side}.png")


EYE_L, EYE_R, EYE_Y = 8, 22, 6  # inside a 30 x 12 eyes image


def eyes():
    def pair(draw_one):
        img = canvas(30, 12)
        d = ImageDraw.Draw(img)
        for x in (EYE_L, EYE_R):
            draw_one(d, x, EYE_Y)
        return img

    lw = int(1.6 * PPU)
    shapes = {
        "open": lambda d, x, y: (d.ellipse(u(x - 4, y - 4.5, x + 4, y + 4.5), fill=INK),
                                 d.ellipse(u(x + 0.5, y - 3, x + 2.5, y - 1), fill=WHITE)),
        "closed": lambda d, x, y: d.arc(u(x - 4.5, y - 4, x + 4.5, y + 3), 20, 160, fill=INK, width=lw),
        "happy": lambda d, x, y: d.arc(u(x - 4.5, y - 2, x + 4.5, y + 6), 200, 340, fill=INK, width=lw),
        "wide": lambda d, x, y: (d.ellipse(u(x - 4.5, y - 4.5, x + 4.5, y + 4.5), fill=WHITE, outline=INK, width=lw // 2 + 1),
                                 d.ellipse(u(x - 1.6, y - 1.6, x + 1.6, y + 1.6), fill=INK)),
        "tired": lambda d, x, y: (d.chord(u(x - 4, y - 4, x + 4, y + 4), 0, 180, fill=INK),
                                  d.line(u(x - 4.5, y, x + 4.5, y), fill=INK, width=lw)),
        "x": lambda d, x, y: (d.line(u(x - 3, y - 3, x + 3, y + 3), fill=INK, width=lw),
                              d.line(u(x + 3, y - 3, x - 3, y + 3), fill=INK, width=lw)),
        "sparkle": lambda d, x, y: (d.ellipse(u(x - 4.5, y - 5, x + 4.5, y + 5), fill=INK),
                                    d.ellipse(u(x + 0.3, y - 3.6, x + 3, y - 0.9), fill=WHITE),
                                    d.ellipse(u(x - 2.6, y + 1, x - 1, y + 2.6), fill=WHITE)),
        "dizzy": lambda d, x, y: [d.arc(u(x - r, y - r, x + r, y + r), a, a + 270, fill=INK, width=PPU)
                                  for r, a in ((1.5, 0), (3, 90), (4.5, 180))],
    }
    for name, fn in shapes.items():
        save(pair(fn), f"eyes/{name}.png")
    return list(shapes)


def mouths():
    lw = int(1.4 * PPU)
    out = {}

    def make(name, fn):
        img = canvas(14, 8)
        fn(ImageDraw.Draw(img))
        save(img, f"mouths/{name}.png")
        out[name] = f"mouths/{name}.png"

    make("smile", lambda d: d.arc(u(3, -1, 11, 5.5), 20, 160, fill=INK, width=lw))
    make("open", lambda d: (d.ellipse(u(5, 1, 9, 7), fill=INK), d.ellipse(u(5.8, 4.4, 8.2, 6.6), fill=(232, 140, 160, 255))))
    make("grin", lambda d: (d.chord(u(2, -3, 12, 7), 0, 180, fill=INK), d.chord(u(4.5, 3.5, 9.5, 7), 180, 360, fill=(232, 140, 160, 255))))
    make("flat", lambda d: d.line(u(4, 4, 10, 4), fill=INK, width=lw))
    make("wavy", lambda d: d.line(u(2, 4, 4.5, 3, 7, 5, 9.5, 3, 12, 4), fill=INK, width=lw, joint="curve"))
    make("tongue", lambda d: (d.arc(u(3, -1, 11, 5), 20, 160, fill=INK, width=lw),
                              d.chord(u(6, 2, 10, 8), 0, 180, fill=(232, 140, 160, 255), outline=INK)))
    return list(out)


def accessories():
    img = canvas(34, 9)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle(u(1, 1, 33, 8), radius=3 * PPU, fill=(214, 108, 80, 255), outline=LINE, width=PPU // 2)
    save(img, "accessories/scarf.png")

    img = canvas(46, 14)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle(u(1, 7, 45, 11), radius=2 * PPU, fill=(70, 70, 84, 255))
    d.ellipse(u(17, 1, 29, 13), fill=(255, 226, 130, 255), outline=(190, 150, 60, 255), width=PPU // 2)
    save(img, "accessories/headlamp.png")

    img = canvas(34, 14)
    d = ImageDraw.Draw(img)
    d.ellipse(u(1, 1, 15, 13), outline=INK, width=PPU // 2)
    d.ellipse(u(19, 1, 33, 13), outline=INK, width=PPU // 2)
    d.line(u(15, 6, 19, 6), fill=INK, width=PPU // 2)
    save(img, "accessories/glasses.png")

    img = canvas(24, 16)
    d = ImageDraw.Draw(img)
    d.polygon(u(1, 15, 3, 2, 8, 9, 12, 1, 16, 9, 21, 2, 23, 15), fill=(246, 199, 68, 255), outline=(180, 135, 30, 255))
    save(img, "accessories/crown.png")

    img = canvas(54, 26)
    d = ImageDraw.Draw(img)
    d.chord(u(5, 2, 49, 44), 180, 360, fill=(242, 181, 29, 255), outline=(180, 128, 10, 255), width=PPU // 2)
    d.rounded_rectangle(u(1, 20, 53, 25), radius=2 * PPU, fill=(242, 181, 29, 255), outline=(180, 128, 10, 255), width=PPU // 2)
    save(img, "accessories/hardhat.png")

    img = canvas(42, 44)
    d = ImageDraw.Draw(img)
    d.line(u(21, 20, 21, 43), fill=(138, 90, 43, 255), width=int(2.5 * PPU))
    d.rounded_rectangle(u(1, 1, 41, 22), radius=3 * PPU, fill=(243, 217, 164, 255), outline=(168, 116, 58, 255), width=PPU // 2)
    for i, x in enumerate(range(6, 36, 6)):
        d.rectangle(u(x, 9, x + 3, 14), fill=INK)  # stands in for the word BREAK?
    save(img, "accessories/sign.png")
    return ["scarf", "headlamp", "glasses", "crown", "hardhat", "sign"]


def tray():
    img = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.ellipse((3, 3, 61, 61), fill=SKIN, outline=LINE, width=3)
    d.ellipse((18, 24, 26, 34), fill=INK)
    d.ellipse((38, 24, 46, 34), fill=INK)
    d.arc((24, 32, 40, 46), 20, 160, fill=INK, width=3)
    save(img, "tray/face.png")


if __name__ == "__main__":
    body()
    e = eyes()
    m = mouths()
    a = accessories()
    tray()
    print(json.dumps({"eyes": e, "mouths": m, "accessories": a}))
