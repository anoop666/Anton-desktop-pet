<p align="center"><img src="docs/bugsy.svg" width="160" alt="Bugsy the Moth"></p>

<h1 align="center">Bugsy the Moth</h1>

<p align="center"><b>A small, round, overdramatic moth that lives on your Windows taskbar.</b><br>
It chases your cursor, climbs your windows, supervises your builds and faints when they fail.</p>

<p align="center">
  <a href="https://github.com/anoop666/bugsy-desktop-pet/actions/workflows/build.yml"><img src="https://github.com/anoop666/bugsy-desktop-pet/actions/workflows/build.yml/badge.svg" alt="Build"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/works-100%25%20offline-6E56CF" alt="Works fully offline">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#what-bugsy-does">Features</a> ·
  <a href="#a-personality-that-grows-with-you">Personality</a> ·
  <a href="#tell-bugsy-how-your-build-went">Build hook</a> ·
  <a href="#build-it-yourself">Build it yourself</a> ·
  <a href="#ideas-and-bug-reports">Ideas</a>
</p>

<p align="center"><img src="docs/poses.png" width="720" alt="Ten of Bugsy's moods and outfits: happy, scarf, sleepy, headlamp, starry-eyed, fainted, glasses, dizzy, hard hat and crown"></p>

---

Bugsy is convinced that its great-great-grand-larva was the first actual bug ever found in a computer, back in 1947. It therefore considers itself senior staff. It walks along your taskbar, chases your cursor like it's a tiny sun, naps when you step away, sweats when your CPU is busy, supervises your builds in a hard hat, does a spin when they pass and drops dead (belly up, legs in the air) when they fail.

No two moths are the same. Each one hatches with slightly random traits, and those traits slowly change with how you treat it and how you work. **You name your own moth**: the first time it hatches it asks what you'd like to call it (Bugsy is the default), and you can rename it any time from its card or the tray menu.

### At a glance

| | |
| --- | --- |
| 🦋 **Alive on your taskbar** | Walks, naps, grooms, chases your cursor and climbs your open windows |
| 🛠️ **A build buddy** | Hard hat while you compile, a happy spin when the build passes, belly up when it fails |
| 📊 **PC check-up** | CPU, RAM, disk, network, battery and uptime, with commentary |
| 🌱 **Grows a personality** | Five traits, levels from Dust Speck to The Original Bug, and a diary in its own voice |
| 🔒 **Private and silent** | No internet, no sounds, clicks pass straight through it |

## What Bugsy does

- **Walks the taskbar** and wanders, grooms its antennae, sits around, or chases your cursor. Bugsy is a moth, and the cursor is the brightest thing on the screen.
- **Climbs your windows.** Curious, brave moths flutter up the side of an open window and sit on top of it. Move the window and Bugsy rides along. Drag it too fast, minimise it or close it, and Bugsy falls off, loudly. Throw Bugsy and it can land on a window too.
- **Tells you how your PC is doing.** Hover over Bugsy for a second, or pick "PC check-up" in the tray menu, for CPU, RAM, disk space, network speed, battery and uptime, with a comment from Bugsy. The card shows live meters too.
- **Reminds you to take breaks.** After 50 minutes of work (you can change it, or turn it off) Bugsy holds up a "BREAK?" sign. Click Bugsy to snooze it. Take the break and Bugsy notices.
- **Gets hungry on low battery** and has a snack when you plug in the charger.
- **Pick it up and throw it.** Bugsy bounces off the screen edges and lands on the taskbar. Brave ones shout "again!". Scared ones get dizzy and write about it in their diary.
- **Click to pet.** Hearts. A bond builds over time.
- **Naps when you're away** and wakes up when you come back, pretending it was never asleep.
- **Gets tired when your CPU is hot**: droopy antennae, sweat drops, panting.
- **Supervises builds.** Bugsy notices when a compiler is running (rustc, MSBuild, cl, javac, gcc, clang and more) and puts on a hard hat.
- **Celebrates passing builds and faints at failing ones**, if you tell it how the build went (see below).
- **Hides during full-screen games, videos and presentations**, then comes back. Windows can't tell apps when you're sharing your screen, so for calls there's "Hide for 30 minutes" in the tray menu.
- **Clicks pass straight through** everywhere except Bugsy itself, so it never gets in your way.
- **Silent.** No sounds, ever. Speech bubbles are rare, and Quiet mode turns them off.

## A personality that grows with you

Bugsy has five traits, each on a scale:

| Trait | From | To | What changes it |
| --- | --- | --- | --- |
| Curiosity | Homebody | Explorer | Time spent together |
| Laziness | Go-getter | Couch potato | Long focus sessions make Bugsy keener; long breaks make it lazier |
| Drama | Chill | Drama queen | Failing builds and scary throws raise it; pets and passing builds calm it |
| Courage | Scaredy-moth | Daredevil | Being thrown, and passing builds |
| Affection | Aloof | Clingy | Pets and time together; very hard throws hurt its feelings a little |

Traits change what Bugsy does (how far it wanders, how soon it naps, how often it chases you, how big its reactions are) and what it says.

Every Bugsy starts out a little shy: it scoots away from your cursor and hides its face. Pet it and spend time together and it warms up, until it's the one following you around.

Bugsy also learns your rhythm. It works out when you usually start and finish, notices when you're early or late, and spots your busiest hour. Work late and Bugsy becomes a night owl too. Start early and it gets sleepy late at night.

It grows up as well. Every minute you spend working together earns XP, and Bugsy levels up from **Dust Speck** to **The Original Bug**, getting a little bigger and unlocking a scarf, a headlamp, glasses and finally a crown.

Double-click Bugsy (or left-click the tray icon) to open its card: traits, level, what it has learned about you, and **its diary**, written in Bugsy's own voice ("The human threw me across the screen. I have decided this is love.").

## Avatars

Bugsy the moth is the default. There's also a **modular avatar**, drawn with PixiJS from separate images for the body, arms, legs, 8 eyes, 6 mouths and 6 accessories, with all 19 moods as reusable animation sequences. Its art and configuration live in [`src/assets/avatar/naruto/`](src/assets/avatar/naruto/), and every image there is a neutral placeholder you can swap for your own. Switch with **Switch avatar** in the tray menu or the Avatar setting on the pet card.

## Tell Bugsy how your build went

Bugsy listens on `127.0.0.1:47823`, which only programs on your own PC can reach. Add one of these to the end of your build command:

```powershell
# PowerShell
npm run build; if ($?) { curl.exe -X POST http://127.0.0.1:47823/build/pass } else { curl.exe -X POST http://127.0.0.1:47823/build/fail }
```

```bash
# Command Prompt, Git Bash, WSL
cargo build && curl -X POST http://127.0.0.1:47823/build/pass || curl -X POST http://127.0.0.1:47823/build/fail
```

There's also `POST /build/start` to make Bugsy put its hard hat on, and the tray menu has "Pretend a build passed / failed" if you just want to see the show.

## Install

1. Download the latest `Bugsy the Moth_x.y.z_x64-setup.exe` from the [Releases page](https://github.com/anoop666/bugsy-desktop-pet/releases).
2. Run it. It installs for your user only, with no admin rights.
3. Windows may show a blue **"Windows protected your PC"** screen (SmartScreen), because the installer isn't code-signed yet. Click **More info**, then **Run anyway**.
4. Bugsy hatches on your taskbar and asks what you'd like to call it.

Requires Windows 10 or 11 (64-bit). To uninstall, use **Settings > Apps** like any other app.

No release yet, or want the very latest? Every push to `main` builds an installer: open the newest run under [Actions > Build](https://github.com/anoop666/bugsy-desktop-pet/actions/workflows/build.yml) and download it from **Artifacts** (you need to be signed in to GitHub). Or [build it yourself](#build-it-yourself).

## Controls

| Do this | Bugsy does |
| --- | --- |
| Click | Gets petted (or snoozes a break reminder) |
| Hover for a second | Shows a PC check-up |
| Drag and let go | Gets thrown |
| Double-click | Opens its card |
| Right-click | Tucks in for a nap, or wakes up |
| Tray icon, right-click | Card, rename, PC check-up, nap, hide for 30 minutes, Quiet mode, pretend builds, Quit |

## Privacy

Bugsy never connects to the internet. It knows how busy your CPU, memory, disk and network are, your battery level, how long since you last touched the keyboard or mouse (not what you typed or clicked), whether a full-screen app is showing, the names of running compiler processes, and the positions of open windows so it can climb them (never their titles or contents). It saves its personality, level and diary to `%APPDATA%\io.github.anoop666.bugsy\bugsy.json`. Delete that file to hatch a brand-new Bugsy. If Bugsy ever goes missing, pick **Come back now** in the tray menu; `bugsy-log.txt` in the same folder notes when and why it hid (positions only).

## Build it yourself

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 20 or newer, and the [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/) (Microsoft C++ Build Tools and WebView2, which Windows 10 and 11 already have).

```powershell
npm install
npm run dev      # run Bugsy
npm run build    # make the installer in src-tauri/target/release/bundle/nsis
```

### How it's put together

- `src-tauri/src/brain.rs` decides what Bugsy does each moment, moves its window and handles throwing physics.
- `src-tauri/src/personality.rs` holds the traits, levels, habits and diary, and how each one changes.
- `src-tauri/src/quips.rs` is everything Bugsy says.
- `src-tauri/src/sensors.rs` reads CPU use, idle time, full-screen state and running compilers.
- `src-tauri/src/hook.rs` is the local build hook.
- `src/` draws Bugsy: one SVG, with every pose done in CSS. `tools/build_front.py` regenerates the SVG in `src/index.html` from `tools/moth.py`.

### Releasing a new version

Bump the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` and push. Then on GitHub open **Actions > Release > Run workflow** (or push a tag like `v0.2.0`).

GitHub Actions builds the Windows installer and attaches it to a draft release. Check it on the Releases page, then press **Publish release**.

Every push to `main` also builds the installer, which you can download from that run's page under **Artifacts** for testing.

## Ideas and bug reports

Bugsy is young and has a lot of growing up to do. If you have an idea for something Bugsy should do, or it did something it shouldn't, [open an issue](https://github.com/anoop666/bugsy-desktop-pet/issues). Pull requests are welcome too.

If Bugsy made you smile, a ⭐ helps other people find it.

## License

MIT. See [LICENSE](LICENSE).
