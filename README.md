<p align="center"><img src="docs/anton.svg" width="170" alt="Anton, a round lilac moth with big eyes"></p>

<h1 align="center">Anton</h1>

<p align="center"><b>A small, round, overdramatic moth that lives on your Windows taskbar.</b><br>
It chases your cursor, climbs your windows, keeps an eye on your PC and faints when your build fails.</p>

<p align="center">
  <a href="https://github.com/anoop666/Anton-desktop-pet/actions/workflows/build.yml"><img src="https://github.com/anoop666/Anton-desktop-pet/actions/workflows/build.yml/badge.svg" alt="Build"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#what-anton-does">Features</a> ·
  <a href="#a-personality-that-grows-with-you">Personality</a> ·
  <a href="#tell-anton-how-your-build-went">Build hook</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="#build-it-yourself">Build it yourself</a>
</p>

<p align="center"><img src="docs/poses.png" width="720" alt="Ten of Anton's looks: happy, rainy with an umbrella, cold in a beanie, sunny in sunglasses, holding the focus timer, holding a screenshot, Christmas, Diwali, New Year and fully grown"></p>

---

Anton is convinced that its great-great-grand-larva was the first actual bug ever found in a computer, back in 1947. It therefore considers itself senior staff. It walks along your taskbar, chases your cursor like it's a tiny sun, naps when you step away, sweats when your CPU is busy, supervises your builds in a hard hat, does a spin when they pass and drops dead (belly up, legs in the air) when they fail.

No two moths are the same. Each one hatches with slightly random traits that change with how you treat it and how you work. The first time it hatches it asks what you'd like to call it (Anton is the default), and you can rename it any time.

Everything is free: no accounts, no subscriptions, no paid services.

## Install

1. Open the [Releases page](https://github.com/anoop666/Anton-desktop-pet/releases) and download the newest `Anton_x.y.z_x64-setup.exe`. For a test build, open the newest run on the [Build page](https://github.com/anoop666/Anton-desktop-pet/actions/workflows/build.yml) and download the installer under **Artifacts** (you need to be signed in to GitHub).
2. Run it. It installs for your user only, with no admin rights.
3. Windows may show a blue "Windows protected your PC" screen, because the installer isn't code-signed. Click **More info**, then **Run anyway**.
4. If you had the older "Bugsy the Moth" installed, quit it from its tray icon and uninstall it in Settings > Apps first. Anton keeps your moth's name, level and diary.

## What Anton does

**On your taskbar**
- **Walks, naps, grooms and wanders**, and chases your cursor, because the cursor is the brightest thing on the screen.
- **Climbs your windows.** Brave, curious moths flutter up the side of a window and sit on top. Move the window and Anton rides along. Close it and Anton falls off, loudly.
- **Pick it up and throw it.** It bounces off the screen edges and lands on the taskbar, or on a window.
- **Click to pet**, double-click to open Anton's den, right-click for its menu and your quick launcher.
- **Dances when music plays**, and brings a friend along to play if you like.
- **Hides during full-screen games, videos and presentations**, then comes back. For calls, the tray menu has "Hide for 30 minutes".
- **Clicks pass straight through** everywhere except Anton itself.
- **Starts with Windows**, on by default. Turn it off in the tray menu or in Settings.

**Helping you work**
- **Focus timer:** Anton holds a little tomato timer, keeps quiet while you work, and cheers with confetti when the session ends. Then it times your break.
- **The Keeper:** keep notes and any files on your PC, each with an optional reminder that Anton delivers at the right time. Not Windows Sticky Notes: it's Anton's own vault.
- **Screenshot helper:** press Ctrl+Alt+S, snip any part of the screen, and Anton holds up the picture and keeps it in the Keeper, ready to copy or save.
- **Clipboard history:** off by default. When on, it remembers your last 30 copies in memory only, skips anything that looks like a password, and has a Clear all button.
- **Meeting countdown:** add a calendar link or .ics file and Anton warns you before each meeting.
- **Daily summary:** time at the keyboard, focus sessions, best typing speed, builds, commits and breaks, at the end of your day or when you ask.
- **Nudges** to take a break, drink water and fix your posture, each with its own timing or off.
- **Quick launcher:** favourite apps and folders on Anton's right-click menu.
- **Keyboard shortcuts** from anywhere: Ctrl+Alt+A calls Anton to your pointer, F starts the focus timer, K opens the Keeper, S takes a screenshot, W asks the weather, H hides or brings Anton back.

**Weather and seasons**
- **Weather** from the free Open-Meteo service for a city you choose. Anton announces it in a speech bubble, dresses for it (umbrella, beanie, sunglasses), and acts it out: shivering, fanning itself, dodging raindrops, leaning into the wind. Ask any time from the tray, the right-click menu or Ctrl+Alt+W.
- **Seasonal outfits** for New Year, Christmas, Diwali, Eid, Onam and Holi.

**For developers**
- **Supervises builds:** a hard hat while a compiler runs (rustc, MSBuild, cl, javac, gcc, clang and more).
- **Celebrates passing builds and faints at failing ones**, if you tell it how the build went (see below).
- **Git watcher:** pick your repositories and Anton cheers each new commit and nudges you about changes left uncommitted for over an hour.
- **Typing speed:** Anton is impressed when you type fast and shows your words per minute. Key presses are counted, never recorded.
- **PC check-up:** hover over Anton for a second for CPU, RAM, disk, network, battery and uptime, with a comment.

**"Hey Anton" voice commands**
- Off until you turn it on in Settings. It uses Windows' own offline speech recognition, listens only for a fixed list of phrases, and shows a red "Listening" light under Anton while the microphone is on.
- Ask "Hey Anton, what's the weather?", "what are my next meetings?", "start focus", "open the Keeper", "take a screenshot", "how was my day?" and more. Anton answers in a bubble and out loud with a voice installed in Windows.
- "What notifications do I have?" answers with Anton's own reminders and meetings. Windows only lets apps from the Microsoft Store read your notifications, so Anton can't see them.

**Anton's den**
- One window for everything, in five colour themes (Lamplight, Ocean, Forest, Sakura and Ember), light or dark or matching Windows: a home page with today's numbers, the weather, your next meetings and a PC check-up; the focus timer; the Keeper; Anton's personality and diary; and all the settings. A short walkthrough shows the basics the first time.

**Avatars**
- Anton the moth is the default. Prefer a ninja? Switch to the **modular avatar** with **Switch avatar** in the tray menu or the Avatar setting in Settings.
- The modular avatar is drawn with PixiJS from separate images: body, arms, legs, eyes, mouths and accessories, with every mood built from reusable animation sequences. Its art and settings are in [`src/assets/avatar/naruto/`](src/assets/avatar/naruto/), with a guide to swapping in your own.

<p align="center"><img src="docs/modular-avatar.png" width="150" alt="The modular avatar: a pixel-art ninja with spiky yellow hair, a headband and an orange and black jacket"></p>

## A personality that grows with you

| Trait | From | To | What changes it |
| --- | --- | --- | --- |
| Curiosity | Homebody | Explorer | Time spent together |
| Laziness | Go-getter | Couch potato | Long focus sessions make Anton keener; long breaks make it lazier |
| Drama | Chill | Drama queen | Failing builds and scary throws raise it; pets and passing builds calm it |
| Courage | Scaredy-moth | Daredevil | Being thrown, climbing, and passing builds |
| Affection | Aloof | Clingy | Pets and time together; very hard throws hurt its feelings a little |

Every moth starts out a little shy and warms up as you spend time together. It learns when you usually start and finish, notices when you're early or late, and becomes a night owl if you are one. Every minute together earns XP: Anton levels up from **Dust Speck** to **The Original Bug**, gets a little bigger and unlocks a scarf, a headlamp, glasses and a crown. Its card shows its traits, what it has learned about you, and **its diary**, written in its own voice.

## Tell Anton how your build went

Anton listens on `127.0.0.1:47823`, which only programs on your own PC can reach. Add one of these to the end of your build command:

```powershell
# PowerShell
npm run build; if ($?) { curl.exe -X POST http://127.0.0.1:47823/build/pass } else { curl.exe -X POST http://127.0.0.1:47823/build/fail }
```

```bash
# Command Prompt, Git Bash, WSL
cargo build && curl -X POST http://127.0.0.1:47823/build/pass || curl -X POST http://127.0.0.1:47823/build/fail
```

`POST /build/start` puts the hard hat on, and the tray menu has "Pretend a build passed / failed".

## Privacy

Everything Anton keeps stays on your PC, in `%APPDATA%\io.github.anoop666.bugsy\`: its personality, level and diary in `bugsy.json`, and the Keeper's notes and files in the `keeper` folder. Delete `bugsy.json` to hatch a brand-new moth. If Anton ever goes missing, pick **Come back now** in the tray menu; `bugsy-log.txt` notes when and why it hid.

- **What it senses:** how busy your CPU, memory, disk and network are, your battery level, how long since you last touched the keyboard or mouse, how many keys you press (never which ones), whether sound is playing (not what), whether a full-screen app is showing, the names of running compiler processes, and where open windows are so it can climb them (never their titles or contents).
- **When it goes online:** only for the weather, if you set a city (your city's name goes to Open-Meteo), and your calendar, if you add a link (Anton downloads it). Nothing else leaves your PC.
- **Off until you turn them on:** voice commands, which run fully offline in Windows, and clipboard history, which is kept in memory only and gone when Anton quits.
- **Git watcher:** runs `git` on this PC for the folders you pick. Nothing is uploaded.

## Build it yourself

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 20 or newer, and the [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/).

```powershell
npm install
npm run dev      # run Anton
npm run build    # make the installer in src-tauri/target/release/bundle/nsis
```

- `src-tauri/src/brain.rs` decides what Anton does and moves its window.
- `src-tauri/src/personality.rs` holds the traits, levels, habits and diary.
- `src-tauri/src/quips.rs` is everything Anton says.
- `src-tauri/src/sensors.rs` reads CPU, memory, idle time, full-screen state and running compilers.
- `src-tauri/src/brain_extras.rs` holds the focus timer, weather moods, reminders, nudges, voice answers and the daily summary.
- `src-tauri/src/keeper.rs`, `weather.rs`, `calendar.rs`, `gitwatch.rs`, `clip.rs`, `voice.rs`, `typing.rs` and `audio.rs` are the Keeper, weather, calendar, git watcher, clipboard and screenshots, voice commands, typing speed and music meter.
- `src/` draws Anton: one SVG with every pose in CSS (made by `tools/moth.py` and `tools/build_front.py`), the PixiJS modular avatar in `src/avatar/`, sounds made by `tools/make_sounds.py`, and Anton's den in `card.html`.

To release a new version, bump the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, then open **Actions > Release > Run workflow**. GitHub builds the installer and attaches it to a draft release; check it, then press **Publish release**.

## License

MIT. See [LICENSE](LICENSE).
