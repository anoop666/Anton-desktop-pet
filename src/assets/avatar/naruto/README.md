# Modular avatar

This folder holds a complete modular avatar for Anton's app: a rig of separate
images that PixiJS puts together and animates. Everything here ships inside
the app, so nothing is downloaded or installed separately.

The body, mouths, tray icon, most of the eyes and the scarf, headlamp and glasses
have finished art. The `x` and `dizzy` eyes and all the other accessories are still
simple placeholders.

To change any image, replace the file with your own art, keeping the same file
name and pixel size, and the app uses it the next time it's built. A missing
file shows as a small pink square, so a gap is easy to spot.

Pick the avatar in Settings (Avatar) or with **Switch avatar** in the tray menu.

## How the rig works

- The rig is 120 x 120 units, with the feet at 60, 116. Art is drawn at 4 pixels per unit, so the whole rig is 480 x 480 px.
- **Anchor** is the point inside an image that sits on its spot, as fractions of the image (0, 0 is the top-left corner, 1, 1 the bottom-right). It is also the point the part turns around, so put a shoulder, hip or neck there.
- **Placed at** is where that anchor goes, in rig units.
- Eyes, mouth and accessories ride on their parent part, so they move when the head or torso moves.
- PNG with a transparent background. Draw everything facing the viewer; the app mirrors the rig when the pet walks left.

## Files

| File | Size (px) | Anchor | Placed at (units) | What it is |
| --- | --- | --- | --- | --- |
| `body/leg_left.png` | 44 x 124 | 0.5, 0.04 | 53, 86 | part `leg_left` on `root` |
| `body/leg_right.png` | 44 x 124 | 0.5, 0.04 | 67, 86 | part `leg_right` on `root` |
| `body/torso.png` | 120 x 128 | 0.5, 0.03 | 60, 56 | part `torso` on `root` |
| `body/arm_left.png` | 40 x 104 | 0.5, 0.12 | 45, 60 | part `arm_left` on `root` |
| `body/arm_right.png` | 40 x 104 | 0.5, 0.12 | 75, 60 | part `arm_right` on `root` |
| `body/head.png` | 192 x 184 | 0.5, 0.95 | 60, 58 | part `head` on `root` |
| `eyes/open.png` | 120 x 48 | 0.5, 0.5 | 62, 48.5 | eyes `open` on `head` |
| `eyes/closed.png` | 120 x 48 | 0.5, 0.5 | 62, 48.5 | eyes `closed` on `head` |
| `eyes/happy.png` | 120 x 48 | 0.5, 0.5 | 62, 48.5 | eyes `happy` on `head` |
| `eyes/wide.png` | 120 x 48 | 0.5, 0.5 | 62, 48.5 | eyes `wide` on `head` |
| `eyes/tired.png` | 120 x 48 | 0.5, 0.5 | 62, 48.5 | eyes `tired` on `head` |
| `eyes/x.png` | 120 x 48 | 0.5, 0.5 | 62, 48.5 | eyes `x` on `head` |
| `eyes/sparkle.png` | 120 x 48 | 0.5, 0.5 | 62, 48.5 | eyes `sparkle` on `head` |
| `eyes/dizzy.png` | 120 x 48 | 0.5, 0.5 | 62, 48.5 | eyes `dizzy` on `head` |
| `mouths/smile.png` | 56 x 32 | 0.5, 0.5 | 62, 55.3 | mouth `smile` on `head` |
| `mouths/open.png` | 56 x 32 | 0.5, 0.5 | 62, 55.3 | mouth `open` on `head` |
| `mouths/grin.png` | 56 x 32 | 0.5, 0.5 | 62, 55.3 | mouth `grin` on `head` |
| `mouths/flat.png` | 56 x 32 | 0.5, 0.5 | 62, 55.3 | mouth `flat` on `head` |
| `mouths/wavy.png` | 56 x 32 | 0.5, 0.5 | 62, 55.3 | mouth `wavy` on `head` |
| `mouths/tongue.png` | 56 x 32 | 0.5, 0.5 | 62, 55.3 | mouth `tongue` on `head` |
| `accessories/scarf.png` | 136 x 36 | 0.5, 0.5 | 60, 59 | accessory `scarf` on `torso` |
| `accessories/headlamp.png` | 184 x 56 | 0.5, 0.5 | 60, 29 | accessory `headlamp` on `head` |
| `accessories/glasses.png` | 136 x 56 | 0.5, 0.5 | 62, 48.5 | accessory `glasses` on `head` |
| `accessories/crown.png` | 96 x 64 | 0.5, 0.5 | 60, 14 | accessory `crown` on `head` |
| `accessories/hardhat.png` | 216 x 104 | 0.5, 0.5 | 60, 19 | accessory `hardhat` on `head` |
| `accessories/sign.png` | 168 x 176 | 0.5, 0.5 | 92, 30 | accessory `sign` on `root` |
| `accessories/beanie.png` | 160 x 72 | 0.5, 0.5 | 60, 24 | accessory `beanie` on `head` |
| `accessories/partyhat.png` | 80 x 104 | 0.5, 0.5 | 60, 12 | accessory `partyhat` on `head` |
| `accessories/santahat.png` | 184 x 104 | 0.5, 0.5 | 62, 20 | accessory `santahat` on `head` |
| `accessories/sunglasses.png` | 136 x 48 | 0.5, 0.5 | 62, 48.5 | accessory `sunglasses` on `head` |
| `accessories/umbrella.png` | 200 x 240 | 0.5, 0.5 | 86, 26 | accessory `umbrella` on `root` |
| `accessories/cup.png` | 56 x 72 | 0.5, 0.5 | 84, 78 | accessory `cup` on `root` |
| `accessories/photo.png` | 104 x 120 | 0.5, 0.5 | 88, 66 | accessory `photo` on `root` |
| `accessories/note.png` | 88 x 104 | 0.5, 0.5 | 88, 68 | accessory `note` on `root` |
| `accessories/diya.png` | 88 x 72 | 0.5, 0.5 | 86, 84 | accessory `diya` on `root` |
| `accessories/lantern.png` | 64 x 120 | 0.5, 0.5 | 88, 74 | accessory `lantern` on `root` |
| `accessories/garland.png` | 176 x 48 | 0.5, 0.5 | 60, 60 | accessory `garland` on `torso` |
| `accessories/colors.png` | 160 x 160 | 0.5, 0.5 | 60, 64 | accessory `colors` on `root` |
| `accessories/timer.png` | 72 x 72 | 0.5, 0.5 | 32, 80 | accessory `timer` on `root` |
| `tray/face.png` | 64 x 64 | - | - | tray icon |

## Moods and animation

`manifest.json` lists the parts, the slots and a set of reusable **sequences**
(`bob`, `breathe`, `pant`, `head_nod`, `head_tilt`, `step`, `arm_swing`, `arm_wave`, `climb_reach`, `flail`, `kick`, `hop`, `sway`, `swing_hold`, `wag`, `spin_jump`, `stretch`, `rumble`, `twitch`, `shake`, `dance_bounce`, `fan_arm`, `side_hop`, `lean`, `pop`). Each sequence moves one part with keyframes: `[time 0..1, amount]`,
with rotation in degrees, x and y in rig units, and scale as a change from 1.

Each file in `animations/` is one of the 25 moods (`walk`, `idle`, `groom`, `chase`, `shy`, `climb`, `sleep`, `tired`, `hungry`, `sign`, `held`, `falling`, `dizzy`, `celebrate`, `faint`, `wake`, `happy`, `supervise`, `hidden`, `dance`, `shiver`, `fan`, `dodge`, `windy`, `impressed`). A mood says which
eyes and mouth to show, an optional resting `pose` for any part, which
sequences to `play` (a sequence can be pointed at another part with `target`,
shifted with `phase`, sped up with `speed`, made bigger or smaller with
`scale`, or played once with `once`), and optional `effects` (`zzz`, `sweat`,
`stars`). Anton's brain picks the mood; this folder only decides how it looks.

`tools/make_avatar_placeholders.py` draws the original placeholder art. **Don't run
it on this folder without a backup:** it overwrites the finished images.
