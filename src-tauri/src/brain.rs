//! Lint's brain: decides what to do, moves the window around and talks to
//! the web view that draws Lint. Runs on its own thread at 20 to 60 ticks a
//! second, and sleeps longer when nothing is moving.

use crate::personality::{now_secs, Dice, Profile};
use crate::quips::{self, Say};
use crate::sensors::{platform, Snapshot};
use crate::Event;
use chrono::{Local, Timelike};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, PhysicalPosition, WebviewWindow};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Walk,
    Idle,
    Groom,
    Chase,
    Sleep,
    Tired,
    Held,
    Falling,
    Dizzy,
    Celebrate,
    Faint,
    Wake,
    Happy,
    Supervise,
    Hidden,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Mode::Walk => "walk",
            Mode::Idle => "idle",
            Mode::Groom => "groom",
            Mode::Chase => "chase",
            Mode::Sleep => "sleep",
            Mode::Tired => "tired",
            Mode::Held => "held",
            Mode::Falling => "falling",
            Mode::Dizzy => "dizzy",
            Mode::Celebrate => "celebrate",
            Mode::Faint => "faint",
            Mode::Wake => "wake",
            Mode::Happy => "happy",
            Mode::Supervise => "supervise",
            Mode::Hidden => "hidden",
        }
    }
    fn moving(self) -> bool {
        matches!(self, Mode::Walk | Mode::Chase | Mode::Held | Mode::Falling)
    }
    /// Modes that a sensor (CPU, idle, builds) is allowed to interrupt.
    fn casual(self) -> bool {
        matches!(
            self,
            Mode::Walk | Mode::Idle | Mode::Groom | Mode::Chase | Mode::Happy
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SleepKind {
    /// You were away, so Lint dozed off. Wakes when you come back.
    Idle,
    /// An early-bird Lint napping late at night. Wakes when the nap ends.
    Nap,
    /// You tucked Lint in. Wakes only when you say so.
    TuckedIn,
}

/// What the web view needs to draw Lint. Sent only when something changes.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct View {
    pub mode: &'static str,
    pub facing: i8,
    pub bubble: Option<String>,
    pub level: u32,
    pub scale: f32,
    pub accessories: Vec<&'static str>,
    pub hearts: u32,
    pub confetti: u32,
    pub name: String,
}

#[derive(Clone, Copy)]
struct Area {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

struct Grab {
    off_x: f64,
    off_y: f64,
    start_x: f64,
    start_y: f64,
    moved: bool,
}

pub struct Brain {
    app: AppHandle,
    win: WebviewWindow,
    profile: Arc<Mutex<Profile>>,
    sensors: Arc<Mutex<Snapshot>>,
    rx: Receiver<Event>,
    save_path: PathBuf,
    dice: Dice,

    mode: Mode,
    mode_until: Instant,
    sleep_kind: SleepKind,

    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    facing: i8,
    target_x: f64,
    ww: f64,
    wh: f64,
    dpi: f64,
    area: Area,
    last_area_check: Instant,
    placed: (i32, i32),

    cursor: Option<(f64, f64)>,
    grab: Option<Grab>,
    throw_peak: f64,
    ignoring_cursor: bool,

    bubble: Option<(String, Instant)>,
    last_chat: Instant,
    chat_gap: f64,
    hello_at: Option<Instant>,
    hearts: u32,
    confetti: u32,

    last_view: Option<View>,
    force_emit: bool,

    last_minute: Instant,
    streak: u32,
    on_break: bool,
    pets_this_hour: (Instant, u32),
    building: bool,
    last_tired: Instant,
    last_save: Instant,
}

const WALK_SPEED: f64 = 38.0; // logical px per second
const GRAVITY: f64 = 2400.0;

impl Brain {
    pub fn new(
        app: AppHandle,
        win: WebviewWindow,
        profile: Arc<Mutex<Profile>>,
        sensors: Arc<Mutex<Snapshot>>,
        rx: Receiver<Event>,
        save_path: PathBuf,
    ) -> Self {
        let now = Instant::now();
        let long_ago = now.checked_sub(Duration::from_secs(600)).unwrap_or(now);
        Brain {
            app,
            win,
            profile,
            sensors,
            rx,
            save_path,
            dice: Dice::new(),
            mode: Mode::Idle,
            mode_until: now + Duration::from_secs(2),
            sleep_kind: SleepKind::Idle,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            facing: 1,
            target_x: 0.0,
            ww: 240.0,
            wh: 210.0,
            dpi: 1.0,
            area: Area {
                x: 0.0,
                y: 0.0,
                w: 1920.0,
                h: 1040.0,
            },
            last_area_check: now,
            placed: (i32::MIN, i32::MIN),
            cursor: None,
            grab: None,
            throw_peak: 0.0,
            ignoring_cursor: false,
            bubble: None,
            last_chat: now,
            chat_gap: 40.0,
            hello_at: Some(now + Duration::from_millis(2500)),
            hearts: 0,
            confetti: 0,
            last_view: None,
            force_emit: true,
            last_minute: now,
            streak: 0,
            on_break: false,
            pets_this_hour: (now, 0),
            building: false,
            last_tired: long_ago,
            last_save: now,
        }
    }

    fn with_profile<R>(&self, f: impl FnOnce(&mut Profile) -> R) -> R {
        let mut p = self.profile.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut p)
    }

    fn profile_copy(&self) -> Profile {
        self.with_profile(|p| p.clone())
    }

    // ---- Geometry -----------------------------------------------------------------

    fn k(&self) -> f64 {
        self.with_profile(|p| p.stage_scale()) as f64
    }

    fn ground(&self) -> f64 {
        self.area.y + self.area.h - self.wh
    }

    fn center(&self) -> f64 {
        self.x + self.ww / 2.0
    }

    fn center_bounds(&self) -> (f64, f64) {
        let pad = 40.0 * self.dpi;
        (self.area.x + pad, self.area.x + self.area.w - pad)
    }

    /// Where Lint's body is inside the window, matching how index.html draws it.
    fn pet_rect(&self) -> (f64, f64, f64, f64) {
        let k = self.k();
        let pw = 84.0 * self.dpi * k;
        let ph = 100.0 * self.dpi * k;
        let cx = self.center();
        (
            cx - pw / 2.0,
            self.y + self.wh - ph,
            cx + pw / 2.0,
            self.y + self.wh,
        )
    }

    fn refresh_area(&mut self, at: (f64, f64)) {
        if let Ok(Some(m)) = self.app.monitor_from_point(at.0, at.1) {
            let wa = m.work_area();
            self.area = Area {
                x: wa.position.x as f64,
                y: wa.position.y as f64,
                w: wa.size.width as f64,
                h: wa.size.height as f64,
            };
        }
        if let Ok(size) = self.win.outer_size() {
            self.ww = size.width as f64;
            self.wh = size.height as f64;
        }
        if let Ok(f) = self.win.scale_factor() {
            self.dpi = f;
        }
        self.last_area_check = Instant::now();
    }

    fn place_window(&mut self) {
        let p = (self.x.round() as i32, self.y.round() as i32);
        if p != self.placed {
            let _ = self.win.set_position(PhysicalPosition::new(p.0, p.1));
            self.placed = p;
        }
    }

    // ---- Talking ------------------------------------------------------------------

    fn say_text(&mut self, text: String) {
        if self.with_profile(|p| p.quiet) {
            return;
        }
        let secs = 3.5 + text.len() as f64 / 18.0;
        self.bubble = Some((text, Instant::now() + Duration::from_secs_f64(secs)));
        self.last_chat = Instant::now();
        let drama = self.with_profile(|p| p.traits.drama) as f64;
        self.chat_gap = self.dice.range(45.0, 140.0) * (1.25 - drama / 200.0);
    }

    fn say(&mut self, what: Say) {
        let p = self.profile_copy();
        let text = quips::line(what, &p, &mut self.dice);
        self.say_text(text);
    }

    /// Speak only if Lint hasn't spoken for a while, so it never gets naggy.
    fn maybe_say(&mut self, what: Say, chance: f64) {
        if self.last_chat.elapsed().as_secs_f64() >= self.chat_gap && self.dice.chance(chance) {
            self.say(what);
        }
    }

    fn diary(&mut self, event: &str) {
        let p = self.profile_copy();
        let text = quips::diary_for(event, &p, &mut self.dice);
        self.with_profile(|p| p.write_diary(text));
    }

    fn after_xp(&mut self, levelled: Option<u32>) {
        if let Some(level) = levelled {
            let title = self.with_profile(|p| p.title());
            self.say_text(quips::level_up(level, title));
            self.with_profile(|p| {
                p.write_diary(format!("Grew up a little today. I am now level {level}, \"{title}\". Fluffier than ever."))
            });
            self.confetti += 1;
            if !matches!(self.mode, Mode::Held | Mode::Falling | Mode::Hidden) {
                self.set_mode(Mode::Celebrate, 3.0);
            }
            self.save();
        }
    }

    // ---- Modes ---------------------------------------------------------------------

    fn set_mode(&mut self, mode: Mode, secs: f64) {
        self.mode = mode;
        self.mode_until = Instant::now() + Duration::from_secs_f64(secs.max(0.1));
    }

    fn sleep(&mut self, kind: SleepKind, secs: f64) {
        self.sleep_kind = kind;
        self.set_mode(Mode::Sleep, secs);
    }

    fn walk_speed(&self) -> f64 {
        let p = self.profile_copy();
        let t = &p.traits;
        let s = WALK_SPEED * (1.0 + (t.curiosity as f64 - t.laziness as f64) / 250.0);
        s * self.dpi
    }

    fn decide(&mut self, snap: &Snapshot) {
        let p = self.profile_copy();
        let t = p.traits.clone();
        let hour = Local::now().hour();
        let late = hour >= 23 || hour < 5;

        if self.building {
            self.set_mode(Mode::Supervise, 4.0);
            return;
        }
        if snap.cpu > 85.0 && self.last_tired.elapsed() > Duration::from_secs(60) {
            self.last_tired = Instant::now();
            let secs = self.dice.range(9.0, 16.0);
            self.set_mode(Mode::Tired, secs);
            self.maybe_say(Say::Tired, 0.8);
            return;
        }
        if late && p.is_early_bird() && self.dice.chance(0.2) {
            let secs = self.dice.range(40.0, 90.0);
            self.sleep(SleepKind::Nap, secs);
            self.maybe_say(Say::Bedtime, 0.7);
            return;
        }

        // Moth to a flame: the cursor is the brightest thing around.
        if let Some((cx, cy)) = self.cursor {
            let near_x = (cx - self.center()).abs() < 480.0 * self.dpi;
            let near_y = cy > self.area.y + self.area.h - 420.0 * self.dpi;
            let urge = 0.08 + t.curiosity as f64 / 300.0 + t.affection as f64 / 350.0;
            if near_x && near_y && self.dice.chance(urge) {
                let secs = self.dice.range(2.5, 6.0);
                self.set_mode(Mode::Chase, secs);
                self.maybe_say(Say::Chase, 0.6);
                return;
            }
        }

        let walk = 30.0 + t.curiosity as f64 * 0.5;
        let idle = 20.0 + t.laziness as f64 * 0.6;
        let groom = 10.0 + t.laziness as f64 * 0.1;
        let roll = self.dice.range(0.0, walk + idle + groom);
        if roll < walk {
            let (lo, hi) = self.center_bounds();
            let mut target = self.dice.range(lo, hi);
            if (target - self.center()).abs() < 100.0 * self.dpi {
                target = if target > self.center() {
                    (target + 200.0 * self.dpi).min(hi)
                } else {
                    (target - 200.0 * self.dpi).max(lo)
                };
            }
            self.target_x = target;
            self.set_mode(Mode::Walk, 14.0);
            self.maybe_say(Say::Walk, 0.35);
        } else if roll < walk + idle {
            let secs = self.dice.range(3.0, 7.0) + t.laziness as f64 / 15.0;
            self.set_mode(Mode::Idle, secs);
            if late && p.is_night_owl() {
                self.maybe_say(Say::NightOwl, 0.5);
            } else {
                self.maybe_say(Say::Idle, 0.35);
            }
        } else {
            let secs = self.dice.range(2.5, 4.5);
            self.set_mode(Mode::Groom, secs);
            self.maybe_say(Say::Groom, 0.3);
        }
    }

    fn think(&mut self, snap: &Snapshot) {
        let now = Instant::now();
        if matches!(self.mode, Mode::Held | Mode::Falling | Mode::Hidden) {
            return;
        }

        // Builds starting and stopping.
        if snap.building && !self.building {
            self.building = true;
            if self.mode.casual() || self.mode == Mode::Tired {
                self.set_mode(Mode::Supervise, 4.0);
                self.say(Say::BuildStart);
            }
        } else if !snap.building && self.building {
            self.building = false;
        }

        let p = self.profile_copy();
        // Lazier moths doze off sooner: 3 to 8 minutes after you stop.
        let sleep_after = 180.0 + (100.0 - p.traits.laziness as f64) * 3.0;

        match self.mode {
            Mode::Sleep => {
                let awake_again = snap.idle_secs < 2;
                let done = now >= self.mode_until;
                match self.sleep_kind {
                    SleepKind::Idle if awake_again => {
                        self.set_mode(Mode::Wake, 2.2);
                        self.say(Say::Wake);
                    }
                    SleepKind::Nap if done => {
                        self.set_mode(Mode::Wake, 2.2);
                    }
                    SleepKind::TuckedIn => self.mode_until = now + Duration::from_secs(3600),
                    _ => self.mode_until = self.mode_until.max(now + Duration::from_secs(1)),
                }
                return;
            }
            m if (m.casual() || m == Mode::Tired) && snap.idle_secs as f64 > sleep_after => {
                self.sleep(SleepKind::Idle, 3600.0);
                self.maybe_say(Say::Sleep, 0.5);
                return;
            }
            m if m.casual()
                && snap.cpu > 92.0
                && self.last_tired.elapsed() > Duration::from_secs(90) =>
            {
                self.last_tired = now;
                self.set_mode(Mode::Tired, 10.0);
                self.maybe_say(Say::Tired, 0.8);
                return;
            }
            Mode::Supervise if self.building => {
                self.mode_until = now + Duration::from_secs(3);
                return;
            }
            _ => {}
        }

        if now >= self.mode_until {
            self.decide(snap);
        }
    }

    // ---- Movement --------------------------------------------------------------------

    fn physics(&mut self, dt: f64) {
        let ground = self.ground();
        let (lo, hi) = self.center_bounds();

        // A press becomes a pick-up once the mouse moves a few pixels.
        if let (Some(g), Some((cx, cy))) = (self.grab.as_mut(), self.cursor) {
            if !g.moved && ((cx - g.start_x).abs() + (cy - g.start_y).abs()) > 6.0 * self.dpi {
                g.moved = true;
                self.mode = Mode::Held;
                self.vx = 0.0;
                self.vy = 0.0;
                self.maybe_say(Say::Held, 0.6);
            }
        }

        match self.mode {
            Mode::Held => {
                if let (Some(g), Some((cx, cy))) = (self.grab.as_ref(), self.cursor) {
                    let nx = cx - g.off_x;
                    let ny = cy - g.off_y;
                    if dt > 0.0 {
                        self.vx = self.vx * 0.5 + (nx - self.x) / dt * 0.5;
                        self.vy = self.vy * 0.5 + (ny - self.y) / dt * 0.5;
                    }
                    if (nx - self.x).abs() > 1.0 {
                        self.facing = if nx > self.x { 1 } else { -1 };
                    }
                    self.x = nx;
                    self.y = ny;
                }
            }
            Mode::Falling => {
                self.vy += GRAVITY * self.dpi * dt;
                self.vx *= 1.0 - 0.4 * dt;
                self.x += self.vx * dt;
                self.y += self.vy * dt;
                let c = self.center();
                if c < lo || c > hi {
                    self.x = c.clamp(lo, hi) - self.ww / 2.0;
                    self.vx = -self.vx * 0.5;
                    self.facing = -self.facing;
                }
                let top = self.area.y - self.wh * 0.5;
                if self.y < top {
                    self.y = top;
                    self.vy = self.vy.abs() * 0.3;
                }
                if self.y >= ground {
                    self.y = ground;
                    if self.vy > 450.0 * self.dpi {
                        self.vy = -self.vy * 0.38;
                        self.vx *= 0.7;
                    } else {
                        self.vy = 0.0;
                        self.vx = 0.0;
                        self.land();
                    }
                }
            }
            Mode::Walk | Mode::Chase | Mode::Tired => {
                let target = if self.mode == Mode::Chase {
                    self.cursor.map(|c| c.0).unwrap_or(self.center())
                } else {
                    self.target_x
                };
                let mut speed = self.walk_speed();
                if self.mode == Mode::Chase {
                    speed *= 2.2;
                }
                let diff = target.clamp(lo, hi) - self.center();
                if self.mode == Mode::Tired {
                    // Too hot to walk. Just pant.
                } else if diff.abs() > 4.0 * self.dpi {
                    let dir = diff.signum();
                    self.facing = if dir > 0.0 { 1 } else { -1 };
                    self.x += dir * (speed * dt).min(diff.abs());
                } else if self.mode == Mode::Walk {
                    self.mode_until = Instant::now();
                }
            }
            _ => {}
        }

        // Anything that isn't being held or flying should be standing on the taskbar.
        if !matches!(self.mode, Mode::Held | Mode::Falling) {
            if self.y < ground - 2.0 {
                self.vx = 0.0;
                self.vy = 0.0;
                self.mode = Mode::Falling;
            } else {
                self.y = ground;
                let c = self.center().clamp(lo, hi);
                self.x = c - self.ww / 2.0;
            }
        }
        self.place_window();
    }

    fn land(&mut self) {
        let speed = self.throw_peak / self.dpi;
        self.throw_peak = 0.0;
        if speed < 300.0 {
            self.set_mode(Mode::Idle, 1.5);
            return;
        }
        let brave = self.with_profile(|p| {
            p.on_thrown(speed as f32);
            p.traits.courage >= 50.0
        });
        let throws = self.with_profile(|p| p.habits.times_thrown);
        if throws == 1 || throws % 7 == 0 {
            self.diary(if brave {
                "thrown_brave"
            } else {
                "thrown_scared"
            });
        }
        if speed > 2000.0 {
            self.set_mode(Mode::Dizzy, 2.8);
            self.say(if brave { Say::LandedBrave } else { Say::Dizzy });
        } else {
            self.set_mode(if brave { Mode::Happy } else { Mode::Idle }, 1.8);
            self.say(if brave {
                Say::LandedBrave
            } else {
                Say::LandedScared
            });
        }
    }

    // ---- Events ------------------------------------------------------------------------

    fn handle(&mut self, e: Event) {
        match e {
            Event::PointerDown => {
                if let Some((cx, cy)) = self.cursor {
                    self.grab = Some(Grab {
                        off_x: cx - self.x,
                        off_y: cy - self.y,
                        start_x: cx,
                        start_y: cy,
                        moved: false,
                    });
                }
            }
            Event::PointerUp => self.release(),
            Event::ToggleSleep => {
                if self.mode == Mode::Sleep {
                    self.set_mode(Mode::Wake, 2.2);
                    self.say(Say::Wake);
                } else if !matches!(self.mode, Mode::Held | Mode::Falling | Mode::Hidden) {
                    self.sleep(SleepKind::TuckedIn, 3600.0);
                    self.bubble = None;
                }
            }
            Event::BuildStart => {
                if !matches!(self.mode, Mode::Held | Mode::Falling | Mode::Hidden) {
                    self.set_mode(Mode::Supervise, 600.0);
                    self.say(Say::BuildStart);
                }
            }
            Event::BuildPass | Event::BuildFail => {
                let passed = matches!(e, Event::BuildPass);
                let levelled = self.with_profile(|p| p.on_build(passed));
                let (n_pass, n_fail) =
                    self.with_profile(|p| (p.habits.builds_passed, p.habits.builds_failed));
                if !matches!(self.mode, Mode::Held | Mode::Falling | Mode::Hidden) {
                    if passed {
                        self.confetti += 1;
                        self.set_mode(Mode::Celebrate, 3.5);
                        self.say(Say::BuildPass);
                    } else {
                        let drama = self.with_profile(|p| p.traits.drama) as f64;
                        self.set_mode(Mode::Faint, 3.5 + drama / 20.0);
                        self.say(Say::BuildFail);
                    }
                }
                if (passed && (n_pass == 1 || n_pass % 10 == 0))
                    || (!passed && (n_fail == 1 || n_fail % 10 == 0))
                {
                    self.diary(if passed { "build_pass" } else { "build_fail" });
                }
                self.after_xp(levelled);
            }
            Event::Ready | Event::ProfileChanged => self.force_emit = true,
        }
    }

    fn release(&mut self) {
        let Some(g) = self.grab.take() else { return };
        if g.moved {
            let cap = 6000.0 * self.dpi;
            self.vx = self.vx.clamp(-cap, cap);
            self.vy = self.vy.clamp(-cap, cap);
            self.throw_peak = self.vx.hypot(self.vy);
            self.mode = Mode::Falling;
            let c = (self.center(), self.y + self.wh / 2.0);
            self.refresh_area(c);
            return;
        }
        // A click without moving.
        if self.mode == Mode::Sleep {
            self.set_mode(Mode::Wake, 2.2);
            self.say(Say::WakeGrumpy);
            return;
        }
        if self.pets_this_hour.0.elapsed() > Duration::from_secs(3600) {
            self.pets_this_hour = (Instant::now(), 0);
        }
        self.pets_this_hour.1 += 1;
        let counts = self.pets_this_hour.1 <= 15;
        let levelled = self.with_profile(|p| p.on_petted(counts));
        self.hearts += 1;
        self.set_mode(Mode::Happy, 1.6);
        if self.last_chat.elapsed() > Duration::from_secs(8) && self.dice.chance(0.4) {
            self.say(Say::Petted);
        }
        if self.with_profile(|p| p.habits.times_petted % 30 == 0) {
            self.diary("petted_lots");
        }
        self.after_xp(levelled);
    }

    // ---- Housekeeping --------------------------------------------------------------------

    fn update_cursor_passthrough(&mut self) {
        let over = match self.cursor {
            Some((cx, cy)) => {
                let (l, t, r, b) = self.pet_rect();
                cx >= l && cx <= r && cy >= t && cy <= b
            }
            None => true,
        };
        let ignore = !(over || self.grab.is_some());
        if ignore != self.ignoring_cursor {
            let _ = self.win.set_ignore_cursor_events(ignore);
            self.ignoring_cursor = ignore;
        }
    }

    fn handle_fullscreen(&mut self, snap: &Snapshot) {
        if snap.fullscreen
            && self.grab.is_none()
            && self.mode != Mode::Hidden
            && self.mode != Mode::Falling
        {
            let _ = self.win.hide();
            self.bubble = None;
            self.mode = Mode::Hidden;
        } else if !snap.fullscreen && self.mode == Mode::Hidden {
            let _ = self.win.show();
            self.set_mode(Mode::Idle, 2.0);
            self.maybe_say(Say::Back, 0.5);
        }
    }

    fn minute_tick(&mut self, snap: &Snapshot) {
        if self.last_minute.elapsed() < Duration::from_secs(60) {
            return;
        }
        self.last_minute = Instant::now();
        let hour = Local::now().hour();
        self.daily_entry();

        if snap.idle_secs < 60 {
            self.streak += 1;
            self.on_break = false;
            let levelled = self.with_profile(|p| p.on_active_minute(hour));
            self.after_xp(levelled);
            if self.streak > 0 && self.streak % 45 == 0 {
                let levelled = self.with_profile(|p| p.on_focus_session());
                let n = self.with_profile(|p| p.habits.focus_sessions);
                if n == 1 || n % 5 == 0 {
                    self.diary("focus");
                }
                self.after_xp(levelled);
            }
        } else if snap.idle_secs >= 600 && !self.on_break {
            self.on_break = true;
            if self.streak >= 20 {
                self.with_profile(|p| p.on_long_break());
                let n = self.with_profile(|p| p.habits.long_breaks);
                if n == 1 || n % 5 == 0 {
                    self.diary("long_break");
                }
            }
            self.streak = 0;
        }

        let (owl, bird) = self.with_profile(|p| (p.is_night_owl(), p.is_early_bird()));
        if owl && self.with_profile(|p| p.milestone("night_owl")) {
            self.diary("night_owl");
        }
        if bird && self.with_profile(|p| p.milestone("early_bird")) {
            self.diary("early_bird");
        }
    }

    fn daily_entry(&mut self) {
        let today = Local::now().format("%Y-%m-%d").to_string();
        let new_day = self.with_profile(|p| {
            if p.last_day == today {
                false
            } else {
                p.last_day = today.clone();
                p.days_seen += 1;
                true
            }
        });
        if new_day {
            let p = self.profile_copy();
            if p.days_seen > 1 {
                let text = quips::daily_entry(p.days_seen, &p, &mut self.dice);
                self.with_profile(|p| p.write_diary(text));
            }
        }
    }

    fn view(&self) -> View {
        let p = self.profile_copy();
        let mut accessories = p.accessories();
        if self.mode == Mode::Supervise {
            accessories.push("hardhat");
        }
        View {
            mode: self.mode.name(),
            facing: self.facing,
            bubble: self.bubble.as_ref().map(|b| b.0.clone()),
            level: p.level(),
            scale: p.stage_scale(),
            accessories,
            hearts: self.hearts,
            confetti: self.confetti,
            name: p.name.clone(),
        }
    }

    fn emit(&mut self) {
        let v = self.view();
        if self.force_emit || self.last_view.as_ref() != Some(&v) {
            let _ = self.app.emit("view", &v);
            self.last_view = Some(v);
            self.force_emit = false;
        }
    }

    fn save(&mut self) {
        let p = self.profile_copy();
        p.save(&self.save_path);
        self.last_save = Instant::now();
    }

    // ---- Main loop ------------------------------------------------------------------------

    pub fn run(mut self) {
        let start = self.win.primary_monitor().ok().flatten().map(|m| {
            let wa = m.work_area();
            (
                wa.position.x as f64 + wa.size.width as f64 * 0.75,
                wa.position.y as f64 + wa.size.height as f64 - 10.0,
            )
        });
        self.refresh_area(start.unwrap_or((100.0, 100.0)));
        self.x = self.area.x + self.area.w * 0.75 - self.ww / 2.0;
        self.y = self.ground();
        self.place_window();
        let _ = self.win.set_ignore_cursor_events(true);
        self.ignoring_cursor = true;
        let _ = self.win.show();
        self.daily_entry();
        self.with_profile(|p| p.born = if p.born == 0 { now_secs() } else { p.born });

        let mut last = Instant::now();
        loop {
            let now = Instant::now();
            let dt = (now - last).as_secs_f64().min(0.1);
            last = now;

            self.cursor = self.app.cursor_position().ok().map(|c| (c.x, c.y));
            while let Ok(e) = self.rx.try_recv() {
                self.handle(e);
            }
            // If the mouse button was let go somewhere we didn't hear about, drop Lint.
            if self.grab.is_some() && platform::left_button_down() == Some(false) {
                self.release();
            }

            let snap = self.sensors.lock().map(|s| s.clone()).unwrap_or_default();
            self.handle_fullscreen(&snap);

            if self.mode != Mode::Hidden {
                if !matches!(self.mode, Mode::Held | Mode::Falling)
                    && self.last_area_check.elapsed() > Duration::from_secs(5)
                {
                    let c = (self.center(), self.y + self.wh / 2.0);
                    self.refresh_area(c);
                }
                if let Some(at) = self.hello_at {
                    if now >= at {
                        self.hello_at = None;
                        let hour = Local::now().hour();
                        let owl = self.with_profile(|p| p.is_night_owl());
                        self.say(if (hour >= 22 || hour < 5) && owl {
                            Say::NightOwl
                        } else {
                            Say::Hello
                        });
                    }
                }
                self.update_cursor_passthrough();
                self.think(&snap);
                self.physics(dt);
            }

            self.minute_tick(&snap);
            if let Some((_, until)) = &self.bubble {
                if now >= *until {
                    self.bubble = None;
                }
            }
            self.emit();
            if self.last_save.elapsed() > Duration::from_secs(60) {
                self.save();
            }

            let busy = self.mode.moving() || self.grab.is_some();
            let nap = if busy {
                16
            } else if self.mode == Mode::Sleep {
                120
            } else {
                50
            };
            std::thread::sleep(Duration::from_millis(nap));
        }
    }
}
