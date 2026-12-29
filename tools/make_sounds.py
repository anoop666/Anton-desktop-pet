"""Makes Anton's little sound effects from scratch, so there are no licences to worry about.

Run from the repo root:  python3 tools/make_sounds.py
"""
import math, os, random, struct, wave

RATE = 22050
OUT = os.path.join("src", "assets", "sounds")


def env(t, dur, attack=0.01, release=None):
    release = release or dur * 0.6
    if t < attack:
        return t / attack
    if t > dur - release:
        return max(0.0, (dur - t) / release)
    return 1.0


def tone(freq_fn, dur, vol=0.5, shape="sine", attack=0.01, release=None):
    out, phase = [], 0.0
    for i in range(int(dur * RATE)):
        t = i / RATE
        phase += 2 * math.pi * freq_fn(t) / RATE
        if shape == "sine":
            s = math.sin(phase)
        elif shape == "tri":
            s = 2 / math.pi * math.asin(math.sin(phase))
        else:
            s = math.sin(phase) + 0.3 * math.sin(2 * phase) + 0.15 * math.sin(3 * phase)
        out.append(s * vol * env(t, dur, attack, release))
    return out


def noise(dur, vol=0.4, lowpass=0.2, attack=0.002, release=None):
    out, y = [], 0.0
    for i in range(int(dur * RATE)):
        t = i / RATE
        y += lowpass * (random.uniform(-1, 1) - y)
        out.append(y * vol * env(t, dur, attack, release) * 3)
    return out


def seq(*parts, gap=0.0):
    out = []
    for p in parts:
        out += p + [0.0] * int(gap * RATE)
    return out


def mix(a, b):
    n = max(len(a), len(b))
    return [(a[i] if i < len(a) else 0) + (b[i] if i < len(b) else 0) for i in range(n)]


def write(name, samples):
    peak = max(1e-6, max(abs(s) for s in samples))
    k = min(1.0, 0.9 / peak)
    with wave.open(os.path.join(OUT, f"{name}.wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<h", int(s * k * 32767)) for s in samples))


def main():
    random.seed(7)
    os.makedirs(OUT, exist_ok=True)
    write("chirp", seq(tone(lambda t: 1400 + 2600 * t / 0.08, 0.08, 0.5), tone(lambda t: 2200 + 1800 * t / 0.06, 0.06, 0.4), gap=0.02))
    write("pop", tone(lambda t: 900 * (1 - t / 0.09) + 300, 0.09, 0.7, attack=0.002))
    write("ding", mix(tone(lambda t: 1318.5, 0.9, 0.5, attack=0.003, release=0.85), tone(lambda t: 2637, 0.6, 0.15, attack=0.003, release=0.55)))
    notes = [523.25, 659.25, 783.99, 1046.5]
    write("fanfare", seq(*[tone(lambda t, f=f: f, 0.11, 0.45, "rich", release=0.05) for f in notes[:3]], tone(lambda t: 1046.5, 0.45, 0.5, "rich", release=0.35), gap=0.015))
    write("sad", seq(tone(lambda t: 392 - 20 * t, 0.22, 0.45, "tri"), tone(lambda t: 370 - 20 * t, 0.22, 0.45, "tri"), tone(lambda t: 349 - 60 * t, 0.55, 0.45, "tri", release=0.4), gap=0.03))
    write("tick", seq(*[mix(tone(lambda t: 2000, 0.025, 0.5, attack=0.001), noise(0.02, 0.2, 0.6)) for _ in range(3)], gap=0.11))
    write("shutter", seq(noise(0.04, 0.6, 0.7), noise(0.07, 0.4, 0.4), gap=0.05))
    write("whoosh", [s * math.sin(math.pi * i / int(0.45 * RATE)) for i, s in enumerate(noise(0.45, 0.5, 0.05, attack=0.05, release=0.3))])
    sparkle = []
    for i, f in enumerate([1568, 2093, 2637, 3136, 2637, 3520]):
        part = [0.0] * int(i * 0.05 * RATE) + tone(lambda t, f=f: f, 0.25, 0.25, attack=0.002, release=0.22)
        sparkle = mix(sparkle, part)
    write("sparkle", sparkle)


if __name__ == "__main__":
    main()
