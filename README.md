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

<p align="center"><img src="docs/poses.png" width="720" alt="Ten of Anton's moods and outfits: happy, scarf, sleepy, headlamp, starry-eyed, fainted, glasses, dizzy, hard hat and crown"></p>

---

Anton is convinced that its great-great-grand-larva was the first actual bug ever found in a computer, back in 1947. It therefore considers itself senior staff. It walks along your taskbar, chases your cursor like it's a tiny sun, naps when you step away, sweats when your CPU is busy, supervises your builds in a hard hat, does a spin when they pass and drops dead (belly up, legs in the air) when they fail.

No two moths are the same. Each one hatches with slightly random traits that change with how you treat it and how you work. The first time it hatches it asks what you'd like to call it (Anton is the default), and you can rename it any time.

Everything is free: no accounts, no subscriptions, no paid services.

## Install

1. Open the [Releases page](https://github.com/anoop666/Anton-desktop-pet/releases) and download the newest `Anton_x.y.z_x64-setup.exe`. For a test build, open the newest run on the [Build page](https://github.com/anoop666/Anton-desktop-pet/actions/workflows/build.yml) and download the installer under **Artifacts** (you need to be signed in to GitHub).
2. Run it. It installs for your user only, with no admin rights.
3. Windows may show a blue "Windows protected your PC" screen, because the installer isn't code-signed. Click **More info**, then **Run anyway**.

## What Anton does

**On your taskbar**
- **Walks, naps, grooms and wanders**, and chases your cursor, because the cursor is the brightest thing on the screen.
- **Climbs your windows.** Brave, curious moths flutter up the side of a window and sit on top. Move the window and Anton rides along. Close it and Anton falls off, loudly.
- **Pick it up and throw it.** It bounces off the screen edges and lands on the taskbar, or on a window.
- **Click to pet**, double-click for its card, right-click to tuck it in.
- **Hides during full-screen games, videos and presentations**, then comes back. For calls, the tray menu has "Hide for 30 minutes".
- **Clicks pass straight through** everywhere except Anton itself.

**Keeping an eye on things**
- **PC check-up:** hover over Anton for a second for CPU, RAM, disk, network, battery and uptime, with a comment.
- **Tired when your CPU is hot**, hungry when your battery is low, fed when you plug in.
- **Break reminders:** after 50 minutes of work Anton holds up a "BREAK?" sign. You can change the time or turn it off.

**For developers**
- **Supervises builds:** a hard hat while a compiler runs (rustc, MSBuild, cl, javac, gcc, clang and more).
- **Celebrates passing builds and faints at failing ones**, if you tell it how the build went (see below).

**Avatars**
- Anton the moth is the default. There's also a **modular avatar** drawn with PixiJS from separate images: body, arms, legs, 8 eyes, 6 mouths and 6 accessories, with all moods built from reusable animation sequences. Its art and settings are in [`src/assets/avatar/naruto/`](src/assets/avatar/naruto/). Switch with **Switch avatar** in the tray menu or the Avatar setting on the card.

## Coming in the next build

These are being built now and will be listed above once they're in a release:

- Start with Windows, on by default
- A focus timer Anton holds, cheering at the end of each session
- Dancing when music is playing
- Typing speed reactions and words per minute (key presses are counted, never recorded)
- The Keeper: keep notes and files on your PC, with reminders Anton delivers
- Keyboard shortcuts, including one that calls Anton to your cursor
- A git watcher that cheers your commits and nudges about uncommitted work
- Weather from Open-Meteo for a city you choose: outfits, announcements and dramatic gestures
- Sound effects with a mute switch
- Clipboard history (off by default) and a screenshot helper
- A daily summary, water and posture nudges, and a countdown to your next meeting from a calendar link or file you add
- A quick launcher on right-click, two avatars on screen together, seasonal outfits for New Year, Diwali, Eid, Onam and more, and a battery saver
- "Hey Anton" voice commands, off by default and fully offline, with spoken answers
- A redesigned card and settings, and a short first-run walkthrough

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

Anton doesn't connect to the internet. It knows how busy your CPU, memory, disk and network are, your battery level, how long since you last touched the keyboard or mouse (not what you typed or clicked), whether a full-screen app is showing, the names of running compiler processes, and where open windows are so it can climb them (never their titles or contents). Its personality, level and diary are saved in `%APPDATA%\io.github.anoop666.bugsy\`. Delete `bugsy.json` there to hatch a brand-new moth. If Anton ever goes missing, pick **Come back now** in the tray menu; `bugsy-log.txt` in the same folder notes when and why it hid.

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
- `src/` draws Anton: one SVG with every pose in CSS, plus the PixiJS modular avatar in `src/avatar/`.

To release a new version, bump the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, then open **Actions > Release > Run workflow**. GitHub builds the installer and attaches it to a draft release; check it, then press **Publish release**.

## License

MIT. See [LICENSE](LICENSE).
