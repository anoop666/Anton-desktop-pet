// Modular avatar renderer, built on PixiJS (vendored in src/vendor, no downloads).
//
// Reads src/assets/avatar/<id>/manifest.json, builds a rig out of separate
// images (legs, torso, arms, head, eyes, mouth, accessories) and plays the
// mood that Anton's brain asks for. Moods are lists of reusable sequences,
// so arms, legs and head all move on their own.
(function () {
  "use strict";
  const DEG = Math.PI / 180;

  // Smooth interpolation between [time, value] keys, time in 0..1.
  function sample(keys, t) {
    if (!keys || !keys.length) return 0;
    if (t <= keys[0][0]) return keys[0][1];
    for (let i = 1; i < keys.length; i++) {
      const [t1, v1] = keys[i];
      if (t <= t1) {
        const [t0, v0] = keys[i - 1];
        const f = t1 === t0 ? 1 : (t - t0) / (t1 - t0);
        return v0 + (v1 - v0) * (f * f * (3 - 2 * f));
      }
    }
    return keys[keys.length - 1][1];
  }

  async function loadJson(url) {
    const r = await fetch(url);
    if (!r.ok) throw new Error(`${url}: ${r.status}`);
    return r.json();
  }

  class ModularAvatar {
    /**
     * @param host element to put the canvas in (Anton's #pet box)
     * @param base folder of the avatar, ending in "/"
     * @param box size of the pet box in CSS pixels
     */
    static async create(host, base, box = 110) {
      const a = new ModularAvatar();
      await a.init(host, base, box);
      return a;
    }

    async init(host, base, box) {
      this.base = base;
      this.missing = [];
      const m = (this.manifest = await loadJson(base + "manifest.json"));
      this.moods = {};
      await Promise.all(
        Object.entries(m.moods).map(async ([name, file]) => {
          try {
            this.moods[name] = await loadJson(base + file);
          } catch (e) {
            this.missing.push(file);
          }
        })
      );

      // The canvas is larger than the pet box so spins and raised arms aren't cut off.
      const padX = 30, padTop = 50;
      const app = (this.app = new PIXI.Application());
      await app.init({
        width: box + padX * 2,
        height: box + padTop,
        backgroundAlpha: 0,
        antialias: true,
        resolution: window.devicePixelRatio || 1,
        autoDensity: true,
        preference: "webgl",
      });
      app.ticker.maxFPS = 30; // plenty for a pet, and easy on the CPU
      const canvas = app.canvas;
      canvas.className = "avatar-canvas";
      canvas.style.left = `${-padX}px`;
      canvas.style.top = `${-padTop}px`;
      host.appendChild(canvas);

      const rig = m.rig;
      const unit = box / rig.width;
      const ppu = rig.pixelsPerUnit || 4;
      const world = new PIXI.Container();
      world.position.set(padX, padTop);
      world.scale.set(unit);
      app.stage.addChild(world);

      this.flip = new PIXI.Container();
      this.flip.pivot.set(rig.width / 2, 0);
      this.flip.position.set(rig.width / 2, 0);
      world.addChild(this.flip);

      const root = new PIXI.Container();
      root.pivot.set(rig.feet[0], rig.feet[1]);
      root.position.set(rig.feet[0], rig.feet[1]);
      root.sortableChildren = true;
      this.flip.addChild(root);

      this.nodes = { root };
      this.origin = { root: [0, 0] };
      this.basePos = { root: [root.x, root.y] };

      const sprite = async (file, anchor) => {
        let tex = null;
        try {
          tex = await PIXI.Assets.load(base + file);
        } catch (e) {
          this.missing.push(file);
        }
        if (!tex) {
          // A missing file shows as a see-through pink box, so it's easy to spot.
          const g = new PIXI.Graphics().rect(-4, -4, 8, 8).fill({ color: 0xff3399, alpha: 0.5 });
          return g;
        }
        const s = new PIXI.Sprite(tex);
        s.anchor.set(anchor[0], anchor[1]);
        s.scale.set(1 / ppu);
        return s;
      };

      const attach = (name, parent, at, z) => {
        const p = this.nodes[parent] || root;
        const o = this.origin[parent] || [0, 0];
        const node = new PIXI.Container();
        node.position.set(at[0] - o[0], at[1] - o[1]);
        node.zIndex = z || 0;
        node.sortableChildren = true;
        p.addChild(node);
        this.nodes[name] = node;
        this.origin[name] = at;
        this.basePos[name] = [node.x, node.y];
        return node;
      };

      // Body parts, parents first.
      const pending = Object.entries(m.parts);
      let guard = 0;
      while (pending.length && guard++ < 50) {
        const [name, part] = pending.shift();
        const parent = part.parent || "root";
        if (!this.nodes[parent]) {
          pending.push([name, part]);
          continue;
        }
        const node = attach(name, parent, part.at, part.z);
        node.addChild(await sprite(part.file, part.anchor || [0.5, 0.5]));
      }

      // Interchangeable eyes and mouths.
      this.slots = {};
      for (const key of ["eyes", "mouth"]) {
        const slot = m.slots[key];
        const node = attach(`slot:${key}`, slot.parent, slot.at, slot.z);
        const options = {};
        for (const [opt, file] of Object.entries(slot.options)) {
          const s = await sprite(file, slot.anchor || [0.5, 0.5]);
          s.visible = false;
          node.addChild(s);
          options[opt] = s;
        }
        this.slots[key] = { options, current: null, fallback: slot.default };
      }

      // Accessories.
      this.accessories = {};
      for (const [name, acc] of Object.entries(m.slots.accessories.options)) {
        const node = attach(`acc:${name}`, acc.parent, acc.at, acc.z);
        node.addChild(await sprite(acc.file, acc.anchor || [0.5, 0.5]));
        node.visible = false;
        this.accessories[name] = node;
      }
      this.hideWhen = m.slots.accessories.hideWhen || {};

      this.buildEffects(world);
      this.setMood("idle");
      app.ticker.add(() => this.tick());
      if (this.missing.length) console.warn("Modular avatar: missing files", this.missing);
    }

    buildEffects(world) {
      const fx = (this.fx = {});
      const style = { fontFamily: "Segoe UI, sans-serif", fontWeight: "700", fill: 0x5e5476 };
      fx.zzz = new PIXI.Container();
      fx.zzzLetters = [11, 13, 15].map((size, i) => {
        const t = new PIXI.Text({ text: i === 2 ? "Z" : "z", style: { ...style, fontSize: size } });
        fx.zzz.addChild(t);
        return t;
      });
      fx.sweat = new PIXI.Graphics()
        .moveTo(0, 0).quadraticCurveTo(4.5, 6.5, 0, 9.5).quadraticCurveTo(-4.5, 6.5, 0, 0)
        .fill({ color: 0x7cc6f2 }).stroke({ color: 0x3f8cbf, width: 0.8 });
      fx.stars = new PIXI.Container();
      for (let i = 0; i < 3; i++) {
        const s = new PIXI.Graphics().star(0, 0, 5, 4, 2).fill({ color: 0xf6c744 });
        s.angle0 = (i * Math.PI * 2) / 3;
        fx.stars.addChild(s);
      }
      // Music notes, snowflakes, raindrops and wind lines for Anton's newer moods.
      const bits = (make, n) => {
        const c = new PIXI.Container();
        for (let i = 0; i < n; i++) c.addChild(make(i));
        return c;
      };
      fx.notes = bits((i) => new PIXI.Text({ text: i % 2 ? "\u266B" : "\u266A", style: { ...style, fontSize: 13, fill: 0x8e6fd8 } }), 3);
      fx.snow = bits(() => new PIXI.Text({ text: "\u2744", style: { ...style, fontSize: 9, fill: 0x9fc9ee } }), 4);
      fx.rain = bits(() => new PIXI.Graphics().moveTo(0, 0).lineTo(-2, 7).stroke({ color: 0x5aa7e0, width: 1.4 }), 7);
      fx.wind = bits(() => new PIXI.Graphics().moveTo(0, 0).quadraticCurveTo(10, -3, 22, 0).stroke({ color: 0xb3c1d6, width: 1.4 }), 3);
      for (const c of [fx.zzz, fx.sweat, fx.stars, fx.notes, fx.snow, fx.rain, fx.wind]) {
        c.visible = false;
        world.addChild(c);
      }
    }

    show(slotName, option) {
      const slot = this.slots[slotName];
      if (!slot) return;
      const want = slot.options[option] ? option : slot.fallback;
      if (slot.current === want) return;
      for (const [k, s] of Object.entries(slot.options)) s.visible = k === want;
      slot.current = want;
    }

    setMood(name) {
      const mood = this.moods[name] || this.moods.idle || { play: [] };
      this.mood = name;
      this.moodData = mood;
      this.moodStart = performance.now();
      this.pose = mood.pose || {};
      const seqs = this.manifest.sequences || {};
      this.play = (mood.play || [])
        .map((p) => {
          const seq = seqs[p.seq];
          if (!seq) return null;
          return {
            channels: seq.channels || {},
            period: seq.period || 1,
            target: p.target || seq.target,
            phase: p.phase || 0,
            speed: p.speed || 1,
            scale: p.scale == null ? 1 : p.scale,
            once: !!p.once,
          };
        })
        .filter(Boolean);
      const effects = new Set(mood.effects || []);
      this.fx.zzz.visible = effects.has("zzz");
      this.fx.sweat.visible = effects.has("sweat");
      this.fx.stars.visible = effects.has("stars");
      for (const k of ["notes", "snow", "rain", "wind"]) this.fx[k].visible = effects.has(k);
      this.show("eyes", mood.eyes);
      this.show("mouth", mood.mouth);
    }

    setView(v) {
      if (v.mode !== this.mood) this.setMood(v.mode);
      this.flip.scale.x = v.facing < 0 ? -1 : 1;
      const on = new Set(v.accessories || []);
      for (const [boss, hidden] of Object.entries(this.hideWhen)) {
        if (on.has(boss)) hidden.forEach((h) => on.delete(h));
      }
      for (const [name, node] of Object.entries(this.accessories)) node.visible = on.has(name);
    }

    tick() {
      const t = (performance.now() - this.moodStart) / 1000;

      // Start every part from its rest position plus the mood's pose...
      for (const [name, node] of Object.entries(this.nodes)) {
        const base = this.basePos[name] || [node.x, node.y];
        const pose = this.pose[name] || {};
        node.x = base[0] + (pose.x || 0);
        node.y = base[1] + (pose.y || 0);
        node.rotation = (pose.rotation || 0) * DEG;
        node.scale.set(1 + (pose.scaleX || 0), 1 + (pose.scaleY || 0));
        node.alpha = 1 + (pose.alpha || 0);
      }
      // ...then add every sequence the mood plays.
      for (const p of this.play) {
        const node = this.nodes[p.target];
        if (!node) continue;
        let f = (t * p.speed) / p.period + p.phase;
        f = p.once ? Math.min(f, 1) : f - Math.floor(f);
        for (const [prop, keys] of Object.entries(p.channels)) {
          const v = sample(keys, f) * p.scale;
          if (prop === "x") node.x += v;
          else if (prop === "y") node.y += v;
          else if (prop === "rotation") node.rotation += v * DEG;
          else if (prop === "scaleX") node.scale.x += v;
          else if (prop === "scaleY") node.scale.y += v;
          else if (prop === "alpha") node.alpha += v;
        }
      }

      // Blinking.
      if (this.moodData.blink) {
        const cycle = t % 4.2;
        this.show("eyes", cycle > 4.07 ? "closed" : this.moodData.eyes);
      }

      // Little effects.
      const fx = this.fx;
      if (fx.zzz.visible) {
        fx.zzzLetters.forEach((z, i) => {
          const f = ((t + i) % 3) / 3;
          z.x = 84 + i * 8 + f * 6;
          z.y = 40 - i * 10 - f * 10;
          z.alpha = f < 0.3 ? f / 0.3 : 1 - (f - 0.3) / 0.7;
        });
      }
      if (fx.sweat.visible) {
        const f = (t % 1.6) / 1.6;
        fx.sweat.x = 84;
        fx.sweat.y = 28 + f * 8;
        fx.sweat.alpha = f < 0.3 ? f / 0.3 : 1 - (f - 0.3) / 0.7;
      }
      this.tickWeather(t);
      if (fx.stars.visible) {
        fx.stars.children.forEach((s) => {
          const a = s.angle0 + t * 5;
          s.x = 60 + Math.cos(a) * 22;
          s.y = 14 + Math.sin(a) * 6;
        });
      }
    }

    tickWeather(t) {
      const fx = this.fx;
      const fade = (f) => (f < 0.2 ? f / 0.2 : 1 - (f - 0.2) / 0.8);
      if (fx.notes.visible) {
        fx.notes.children.forEach((n, i) => {
          const f = ((t * 0.8 + i / 3) % 1);
          n.x = 30 + i * 26 + Math.sin(f * 6 + i) * 4;
          n.y = 40 - f * 30;
          n.alpha = fade(f);
        });
      }
      if (fx.snow.visible) {
        fx.snow.children.forEach((n, i) => {
          const f = ((t * 0.35 + i / 4) % 1);
          n.x = 20 + i * 24 + Math.sin(f * 8 + i) * 5;
          n.y = -6 + f * 100;
          n.alpha = fade(f);
        });
      }
      if (fx.rain.visible) {
        fx.rain.children.forEach((n, i) => {
          const f = ((t * 1.6 + i / 7) % 1);
          n.x = 10 + i * 15;
          n.y = -10 + f * 115;
          n.alpha = 0.8;
        });
      }
      if (fx.wind.visible) {
        fx.wind.children.forEach((n, i) => {
          const f = ((t * 0.9 + i / 3) % 1);
          n.x = 110 - f * 120;
          n.y = 40 + i * 18;
          n.alpha = fade(f) * 0.9;
        });
      }
    }

    destroy() {
      try {
        this.app.destroy(true, { children: true });
      } catch (e) {
        /* already gone */
      }
    }
  }

  window.ModularAvatar = ModularAvatar;
})();
