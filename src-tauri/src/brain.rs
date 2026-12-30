//! Anton's brain: decides what to do, moves the window around and talks to
//! the web view that draws Anton. Runs on its own thread at 8 to 60 ticks a
//! second, and sleeps longer when nothing is moving.

use crate::personality::{now_secs, Dice, Profile};
use crate::quips::{self, Say};
use crate::sensors::{self, covered, platform, Ledge, Snapshot};
use crate::Event;
use chrono::{Local, Timelike};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, PhysicalPosition, WebviewWindow};

#[path = "brain_extras.rs"]
mod extras;
pub use extras::{summary_text, Shared};
use extras::{Extra, FocusView};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Walk,
    Idle,
    Groom,
    Chase,
    Shy,
    Climb,
    Sleep,
    Tired,
    Hungry,
    Sign,
    Held,
    Falling,
    Dizzy,
    Celebrate,
    Faint,
    Wake,
    Happy,
    Supervise,
    Hidden,
    Dance,
    Shiver,
    Fan,
    Dodge,
    Windy,
    Impressed,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Mode::Walk => "walk",
            Mode::Idle => "idle",
            Mode::Groom => "groom",
            Mode::Chase => "chase",
            Mode::Shy => "shy",
            Mode::Climb => "climb",
            Mode::Sleep => "sleep",
            Mode::Tired => "tired",
            Mode::Hungry => "hungry",
            Mode::Sign => "sign",
            Mode::Held => "held",
            Mode::Falling => "falling",
            Mode::Dizzy => "dizzy",
            Mode::Celebrate => "celebrate",
            Mode::Faint => "faint",
            Mode::Wake => "wake",
            Mode::Happy => "happy",
            Mode::Supervise => "supervise",
            Mode::Hidden => "hidden",
            Mode::Dance => "dance",
            Mode::Shiver => "shiver",
            Mode::Fan => "fan",
            Mode::Dodge => "dodge",
            Mode::Windy => "windy",
            Mode::Impressed => "impressed",
        }
    }
    fn moving(self) -> bool {
        matches!(
            self,
            Mode::Walk | Mode::Chase | Mode::Shy | Mode::Climb | Mode::Held | Mode::Falling
        )
    }
    /// Modes that a sensor (CPU, idle, builds, battery, breaks) may interrupt.
    fn casual(self) -> bool {
        matches!(
            self,
            Mode::Walk
                | Mode::Idle
                | Mode::Groom
                | Mode::Chase
                | Mode::Shy
                | Mode::Happy
                | Mode::Dance
                | Mode::Shiver
                | Mode::Fan
                | Mode::Dodge
                | Mode::Windy
                | Mode::Impressed
        )
    }
    /// Modes where Anton is in the air rather than standing on something.
    fn airborne(self) -> bool {
        matches!(self, Mode::Held | Mode::Falling | Mode::Climb)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SleepKind {
    /// You were away, so Anton dozed off. Wakes when you come back.
    Idle,
    /// An early-bird Anton napping late at night. Wakes when the nap ends.
    Nap,
    /// You tucked Anton in. Wakes only when you say so.
    TuckedIn,
}

/// What Anton is standing on.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Surface {
    Taskbar,
    Window(Ledge),
}

#[derive(Clone, Copy)]
struct ClimbPlan {
    ledge: Ledge,
    /// True if Anton climbs the window's left side, false for the right.
    left_side: bool,
    going_up: bool,
}

/// What the web view needs to draw Anton. Sent only when something changes.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct View {
    pub mode: &'static str,
    pub facing: i8,
    pub bubble: Option<String>,
    pub bubble_kind: &'static str,
    pub level: u32,
    pub scale: f32,
    pub accessories: Vec<&'static str>,
    pub hearts: u32,
    pub confetti: u32,
    pub name: String,
    /// Which side the wall is on while climbing: -1 left, 1 right, 0 none.
    pub wall: i8,
    pub avatar: String,
    /// The focus timer, while one is running.
    pub focus: Option<FocusView>,
    /// The microphone is on for "Hey Anton".
    pub listening: bool,
    /// On battery with the battery saver on: fewer animations.
    pub saver: bool,
    /// A second pet to play with, by avatar id.
    pub friend: Option<String>,
    /// The colour theme, so speech bubbles match the den.
    pub theme: String,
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

struct Bubble {
    text: String,
    until: Instant,
    kind: &'static str,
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
    hide_until: Option<Instant>,
    /// Set by "Come back now": stay visible until the full-screen state changes.
    stay_visible_while: Option<bool>,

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

    surface: Surface,
    climb: Option<ClimbPlan>,
    perch_until: Instant,
    ledges: Vec<Ledge>,
    ledges_at: Instant,
    ledge_check: Instant,

    cursor: Option<(f64, f64)>,
    grab: Option<Grab>,
    throw_peak: f64,
    ignoring_cursor: bool,
    hover: Option<(Instant, f64, f64, bool)>,
    stats_refresh: Instant,

    bubble: Option<Bubble>,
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
    work_mins: u32,
    last_reminder: u32,
    reminded: bool,
    thank_on_return: bool,
    pets_this_hour: (Instant, u32),
    building: bool,
    last_tired: Instant,
    hungry: bool,
    last_hungry: Instant,
    last_ram_note: Instant,
    last_save: Instant,
    shared: Shared,
    x2: Extra,
}

const WALK_SPEED: f64 = 38.0; // logical px per second
const CLIMB_SPEED: f64 = 55.0;
const GRAVITY: f64 = 2400.0;

impl Brain {
    pub fn new(
        app: AppHandle,
        win: WebviewWindow,
        profile: Arc<Mutex<Profile>>,
        sensors: Arc<Mutex<Snapshot>>,
        rx: Receiver<Event>,
        save_path: PathBuf,
        shared: Shared,
    ) -> Self {
        let now = Instant::now();
        let long_ago = now.checked_sub(Duration::from_secs(3600)).unwrap_or(now);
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
            hide_until: None,
            stay_visible_while: None,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            facing: 1,
            target_x: 0.0,
            ww: 250.0,
            wh: 260.0,
            dpi: 1.0,
            area: Area {
                x: 0.0,
                y: 0.0,
                w: 1920.0,
                h: 1040.0,
            },
            last_area_check: now,
            placed: (i32::MIN, i32::MIN),
            surface: Surface::Taskbar,
            climb: None,
            perch_until: now,
            ledges: Vec::new(),
            ledges_at: long_ago,
            ledge_check: now,
            cursor: None,
            grab: None,
            throw_peak: 0.0,
            ignoring_cursor: false,
            hover: None,
            stats_refresh: now,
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
            work_mins: 0,
            last_reminder: 0,
            reminded: false,
            thank_on_return: false,
            pets_this_hour: (now, 0),
            building: false,
            last_tired: long_ago,
            hungry: false,
            last_hungry: long_ago,
            last_ram_note: long_ago,
            last_save: now,
            shared,
            x2: Extra::new(),
        }
    }

    fn with_profile<R>(&self, f: impl FnOnce(&mut Profile) -> R) -> R {
        let mut p = self.profile.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut p)
    }

    fn profile_copy(&self) -> Profile {
        self.with_profile(|p| p.clone())
    }

    fn snapshot(&self) -> Snapshot {
        self.sensors.lock().map(|s| s.clone()).unwrap_or_default()
    }

    // ---- Geometry -----------------------------------------------------------------

    fn k(&self) -> f64 {
        self.with_profile(|p| p.stage_scale()) as f64
    }

    fn taskbar_ground(&self) -> f64 {
        self.area.y + self.area.h - self.wh
    }

    fn ground(&self) -> f64 {
        match self.surface {
            Surface::Taskbar => self.taskbar_ground(),
            Surface::Window(l) => l.top - self.wh,
        }
    }

    fn center(&self) -> f64 {
        self.x + self.ww / 2.0
    }

    fn area_bounds(&self) -> (f64, f64) {
        let pad = 40.0 * self.dpi;
        (self.area.x + pad, self.area.x + self.area.w - pad)
    }

    fn center_bounds(&self) -> (f64, f64) {
        let (lo, hi) = self.area_bounds();
        match self.surface {
            Surface::Taskbar => (lo, hi),
            Surface::Window(l) => {
                let pad = 30.0 * self.dpi * self.k();
                let a = (l.left + pad).max(lo);
                let b = (l.right - pad).min(hi);
                if a < b {
                    (a, b)
                } else {
                    (lo, hi)
                }
            }
        }
    }

    /// Where Anton's body is inside the window, matching how index.html draws it.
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
        // If the point is on no monitor at all (unplugged screen, odd layout), use the main one.
        let monitor = match self.app.monitor_from_point(at.0, at.1) {
            Ok(Some(m)) => Some(m),
            _ => self.win.primary_monitor().ok().flatten(),
        };
        if let Some(m) = monitor {
            let wa = m.work_area();
            let (pos, size) = if wa.size.width > 0 && wa.size.height > 0 {
                (wa.position, wa.size)
            } else {
                (*m.position(), *m.size())
            };
            self.area = Area {
                x: pos.x as f64,
                y: pos.y as f64,
                w: size.width as f64,
                h: size.height as f64,
            };
        }
        if let Ok(size) = self.win.outer_size() {
            if size.width > 0 && size.height > 0 {
                self.ww = size.width as f64;
                self.wh = size.height as f64;
            }
        }
        if let Ok(f) = self.win.scale_factor() {
            self.dpi = f;
        }
        self.last_area_check = Instant::now();
    }

    /// True if Anton's feet are somewhere on the current monitor's work area.
    fn on_screen(&self) -> bool {
        let c = self.center();
        let feet = self.y + self.wh;
        c >= self.area.x
            && c <= self.area.x + self.area.w
            && feet >= self.area.y
            && feet <= self.area.y + self.area.h + 4.0
    }

    /// Put Anton back on the main monitor's taskbar, visible and on top.
    fn rescue(&mut self) {
        let start = self.win.primary_monitor().ok().flatten().map(|m| {
            let wa = m.work_area();
            (
                wa.position.x as f64 + wa.size.width as f64 * 0.75,
                wa.position.y as f64 + wa.size.height as f64 - 10.0,
            )
        });
        self.refresh_area(start.unwrap_or((100.0, 100.0)));
        self.surface = Surface::Taskbar;
        self.climb = None;
        self.x = self.area.x + self.area.w * 0.75 - self.ww / 2.0;
        self.y = self.taskbar_ground();
        self.placed = (i32::MIN, i32::MIN);
        self.place_window();
        let _ = self.win.show();
        self.keep_transparent();
        let _ = self.win.set_always_on_top(true);
        self.log(&format!(
            "rescued to x={:.0} y={:.0} area=({:.0},{:.0} {:.0}x{:.0}) window={:.0}x{:.0} dpi={:.2}",
            self.x, self.y, self.area.x, self.area.y, self.area.w, self.area.h, self.ww, self.wh, self.dpi
        ));
    }

    /// A small local log for when something looks wrong. Positions and modes only.
    fn log(&self, msg: &str) {
        use std::io::Write;
        let path = self.save_path.with_file_name("bugsy-log.txt");
        if std::fs::metadata(&path)
            .map(|m| m.len() > 64 * 1024)
            .unwrap_or(false)
        {
            let _ = std::fs::remove_file(&path);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(f, "{} {msg}", Local::now().format("%Y-%m-%d %H:%M:%S"));
        }
    }

    fn keep_transparent(&self) {
        #[cfg(windows)]
        if let Ok(h) = self.win.hwnd() {
            platform::keep_transparent(h.0 as isize);
        }
    }

    fn place_window(&mut self) {
        let p = (self.x.round() as i32, self.y.round() as i32);
        if p != self.placed {
            let _ = self.win.set_position(PhysicalPosition::new(p.0, p.1));
            self.placed = p;
        }
    }

    fn fresh_ledges(&mut self, max_age: Duration) -> Vec<Ledge> {
        if self.ledges_at.elapsed() > max_age {
            self.ledges = platform::windows();
            self.ledges_at = Instant::now();
        }
        self.ledges.clone()
    }

    // ---- Talking ------------------------------------------------------------------

    fn bubble_for(&mut self, text: String, kind: &'static str, secs: f64) {
        self.bubble = Some(Bubble {
            text,
            until: Instant::now() + Duration::from_secs_f64(secs),
            kind,
        });
    }

    fn say_text(&mut self, text: String) {
        if self.with_profile(|p| p.quiet) {
            return;
        }
        let secs = 3.5 + text.len() as f64 / 18.0;
        self.bubble_for(text, "say", secs);
        self.last_chat = Instant::now();
        let drama = self.with_profile(|p| p.traits.drama) as f64;
        self.chat_gap = self.dice.range(45.0, 140.0) * (1.25 - drama / 200.0);
    }

    fn say(&mut self, what: Say) {
        let p = self.profile_copy();
        let text = quips::line(what, &p, &mut self.dice);
        self.say_text(text);
    }

    /// Speak only if Anton hasn't spoken for a while, so it never gets naggy.
    fn maybe_say(&mut self, what: Say, chance: f64) {
        if self.focus_working() {
            return;
        }
        if self.last_chat.elapsed().as_secs_f64() >= self.chat_gap && self.dice.chance(chance) {
            self.say(what);
        }
    }

    /// The PC check-up. You asked for it, so it shows even in Quiet mode.
    fn show_stats(&mut self, secs: f64) {
        let snap = self.snapshot();
        let text = format!("{}\n{}", sensors::verdict(&snap), sensors::report(&snap));
        self.bubble_for(text, "stats", secs);
        self.stats_refresh = Instant::now();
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
            if !self.mode.airborne() && self.mode != Mode::Hidden {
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
        WALK_SPEED * (1.0 + (t.curiosity as f64 - t.laziness as f64) / 250.0) * self.dpi
    }

    fn fall(&mut self, vx: f64, vy: f64) {
        self.surface = Surface::Taskbar;
        self.climb = None;
        self.vx = vx;
        self.vy = vy;
        self.throw_peak = 0.0;
        self.mode = Mode::Falling;
    }

    /// Find a window to climb: wide enough, a good height, with a free top edge.
    fn pick_ledge(&mut self) -> Option<ClimbPlan> {
        let k = self.k();
        let (lo, hi) = self.area_bounds();
        let windows = self.fresh_ledges(Duration::from_millis(500));
        let reach = 30.0 * self.dpi * k;
        let mut best: Option<(f64, ClimbPlan)> = None;
        for l in &windows {
            let tall_enough = l.top < self.area.y + self.area.h - 160.0 * self.dpi;
            let room_above = l.top > self.area.y + 90.0 * self.dpi;
            let wide = l.right - l.left > 260.0 * self.dpi;
            if !(tall_enough && room_above && wide) {
                continue;
            }
            for left_side in [true, false] {
                let side_x = if left_side {
                    l.left - reach
                } else {
                    l.right + reach
                };
                if side_x < lo || side_x > hi {
                    continue;
                }
                let perch_x = if left_side {
                    l.left + 50.0 * self.dpi
                } else {
                    l.right - 50.0 * self.dpi
                };
                if covered(&windows, l.id, perch_x, l.top + 3.0) {
                    continue;
                }
                let dist = (side_x - self.center()).abs();
                if best.as_ref().map_or(true, |b| dist < b.0) {
                    best = Some((
                        dist,
                        ClimbPlan {
                            ledge: *l,
                            left_side,
                            going_up: false,
                        },
                    ));
                }
            }
        }
        best.map(|b| b.1)
    }

    fn decide(&mut self, snap: &Snapshot) {
        let p = self.profile_copy();
        let t = p.traits.clone();
        let hour = Local::now().hour();
        let late = hour >= 23 || hour < 5;
        let on_window = matches!(self.surface, Surface::Window(_));

        if on_window && Instant::now() >= self.perch_until {
            let dir = if self.dice.chance(0.5) { 1.0 } else { -1.0 };
            self.fall(dir * 160.0 * self.dpi, -520.0 * self.dpi);
            self.say(Say::JumpDown);
            return;
        }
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
        if snap.ram_percent() > 92.0 && self.last_ram_note.elapsed() > Duration::from_secs(900) {
            self.last_ram_note = Instant::now();
            self.set_mode(Mode::Tired, 6.0);
            self.say(Say::RamFull);
            return;
        }
        if self.extra_decide(snap) {
            return;
        }

        // Moth to a flame: the cursor is the brightest thing around. A shy Anton scoots away instead.
        if let (Some((cx, cy)), false) = (self.cursor, on_window) {
            let dx = cx - self.center();
            let near_y = cy > self.area.y + self.area.h - 420.0 * self.dpi;
            if p.is_shy() && near_y && dx.abs() < 260.0 * self.dpi && self.dice.chance(0.5) {
                let (lo, hi) = self.center_bounds();
                self.target_x = (self.center() - dx.signum() * 220.0 * self.dpi).clamp(lo, hi);
                self.set_mode(Mode::Shy, 3.0);
                self.maybe_say(Say::Shy, 0.6);
                return;
            }
            let mut urge = 0.08 + t.curiosity as f64 / 300.0 + t.affection as f64 / 350.0;
            if p.is_shy() {
                urge *= 0.3;
            }
            if near_y && dx.abs() < 480.0 * self.dpi && self.dice.chance(urge) {
                let secs = self.dice.range(2.5, 6.0);
                self.set_mode(Mode::Chase, secs);
                self.maybe_say(Say::Chase, 0.6);
                return;
            }
        }

        // Curious, brave moths climb windows.
        if !on_window
            && self
                .dice
                .chance(0.05 + t.curiosity as f64 / 800.0 + t.courage as f64 / 1000.0)
        {
            if let Some(plan) = self.pick_ledge() {
                self.climb = Some(plan);
                self.set_mode(Mode::Climb, 40.0);
                self.maybe_say(Say::Climb, 0.7);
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
            let min_step = (100.0 * self.dpi).min((hi - lo) / 3.0);
            if (target - self.center()).abs() < min_step {
                target = if target > self.center() {
                    (target + 2.0 * min_step).min(hi)
                } else {
                    (target - 2.0 * min_step).max(lo)
                };
            }
            self.target_x = target;
            self.set_mode(Mode::Walk, 14.0);
            self.maybe_say(if on_window { Say::Perch } else { Say::Walk }, 0.35);
        } else if roll < walk + idle {
            let secs = self.dice.range(3.0, 7.0) + t.laziness as f64 / 15.0;
            self.set_mode(Mode::Idle, secs);
            if late && p.is_night_owl() {
                self.maybe_say(Say::NightOwl, 0.5);
            } else {
                self.maybe_say(if on_window { Say::Perch } else { Say::Idle }, 0.35);
            }
        } else {
            let secs = self.dice.range(2.5, 4.5);
            self.set_mode(Mode::Groom, secs);
            self.maybe_say(Say::Groom, 0.3);
        }
    }

    fn think(&mut self, snap: &Snapshot) {
        let now = Instant::now();
        if self.mode.airborne() || self.mode == Mode::Hidden {
            return;
        }

        if self.thank_on_return && snap.idle_secs < 3 && self.mode != Mode::Sleep {
            self.thank_on_return = false;
            self.say(Say::BreakThanks);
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

        // Battery: hungry when low, fed when plugged in.
        match snap.battery {
            Some((pct, false)) if pct <= 15 => {
                if self.mode.casual() && self.last_hungry.elapsed() > Duration::from_secs(600) {
                    self.last_hungry = now;
                    self.hungry = true;
                    self.set_mode(Mode::Hungry, 10.0);
                    self.say(Say::Hungry);
                    return;
                }
            }
            Some((_, true)) if self.hungry => {
                self.hungry = false;
                if self.with_profile(|p| p.milestone("fed")) {
                    self.diary("hungry");
                }
                if self.mode != Mode::Sleep {
                    self.hearts += 1;
                    self.set_mode(Mode::Happy, 2.5);
                    self.say(Say::Fed);
                }
            }
            _ => {}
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
                        if self.thank_on_return {
                            self.thank_on_return = false;
                            self.say(Say::BreakThanks);
                        } else {
                            self.say(Say::Wake);
                        }
                    }
                    SleepKind::Nap if done => self.set_mode(Mode::Wake, 2.2),
                    SleepKind::TuckedIn => self.mode_until = now + Duration::from_secs(3600),
                    _ => self.mode_until = self.mode_until.max(now + Duration::from_secs(1)),
                }
                return;
            }
            m if (m.casual() || m == Mode::Tired || m == Mode::Sign)
                && snap.idle_secs as f64 > sleep_after =>
            {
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

    /// Keep up with the window Anton is sitting on, and fall if it goes away.
    fn track_perch(&mut self, dt: f64) {
        let Surface::Window(old) = self.surface else {
            return;
        };
        if self.ledge_check.elapsed() < Duration::from_millis(120) {
            return;
        }
        let since = self.ledge_check.elapsed().as_secs_f64().max(dt);
        self.ledge_check = Instant::now();
        match platform::ledge(old.id) {
            None => {
                self.fall(0.0, 0.0);
                self.say(Say::FellOff);
                if self.with_profile(|p| p.milestone("fell_off")) {
                    self.diary("fell_off");
                }
            }
            Some(new) => {
                let dx = new.left - old.left;
                let dy = new.top - old.top;
                if dx.abs() + dy.abs() > 70.0 * self.dpi {
                    // Someone dragged the window fast. Anton is flung off.
                    self.fall(dx / since * 0.6, (dy / since * 0.6).min(0.0));
                    self.say(Say::Quake);
                    return;
                }
                self.x += dx;
                self.y += dy;
                self.surface = Surface::Window(new);
                let windows = self.fresh_ledges(Duration::from_secs(1));
                if covered(&windows, new.id, self.center(), new.top + 3.0) && !self.mode.airborne()
                {
                    self.fall(self.facing as f64 * 120.0 * self.dpi, -380.0 * self.dpi);
                    self.say(Say::JumpDown);
                }
            }
        }
    }

    fn climb_step(&mut self, dt: f64) {
        let Some(mut plan) = self.climb else {
            self.set_mode(Mode::Idle, 1.0);
            return;
        };
        if self.ledge_check.elapsed() > Duration::from_millis(150) {
            self.ledge_check = Instant::now();
            match platform::ledge(plan.ledge.id) {
                Some(l) => plan.ledge = l,
                None => {
                    if plan.going_up {
                        self.fall(0.0, 0.0);
                        self.say(Say::FellOff);
                    } else {
                        self.climb = None;
                        self.set_mode(Mode::Idle, 1.5);
                    }
                    return;
                }
            }
        }
        let reach = 30.0 * self.dpi * self.k();
        let side_x = if plan.left_side {
            plan.ledge.left - reach
        } else {
            plan.ledge.right + reach
        };
        if !plan.going_up {
            // Walk over to the wall first.
            let diff = side_x - self.center();
            if diff.abs() > 4.0 * self.dpi {
                self.facing = if diff > 0.0 { 1 } else { -1 };
                self.x += diff.signum() * (self.walk_speed() * 1.3 * dt).min(diff.abs());
            } else {
                plan.going_up = true;
                self.facing = if plan.left_side { 1 } else { -1 };
            }
            self.climb = Some(plan);
            if Instant::now() >= self.mode_until {
                self.climb = None;
                self.set_mode(Mode::Idle, 2.0);
            }
            return;
        }
        // Flutter up the side of the window.
        self.x = side_x - self.ww / 2.0;
        self.y -= CLIMB_SPEED * self.dpi * dt;
        let top = plan.ledge.top - self.wh;
        if self.y <= top {
            self.y = top;
            let inward = 50.0 * self.dpi * self.k();
            let c = if plan.left_side {
                plan.ledge.left + inward
            } else {
                plan.ledge.right - inward
            };
            self.x = c - self.ww / 2.0;
            self.surface = Surface::Window(plan.ledge);
            self.climb = None;
            let secs = self.dice.range(25.0, 75.0);
            self.perch_until = Instant::now() + Duration::from_secs_f64(secs);
            self.set_mode(Mode::Celebrate, 1.2);
            self.say(Say::Perch);
            self.with_profile(|p| p.traits.nudge(crate::personality::Trait::Courage, 0.5));
            let first = self.with_profile(|p| p.milestone("climbed"));
            if first || self.dice.chance(0.1) {
                self.diary("climbed");
            }
        } else {
            self.climb = Some(plan);
        }
    }

    fn physics(&mut self, dt: f64) {
        // A press becomes a pick-up once the mouse moves a few pixels.
        if let (Some(g), Some((cx, cy))) = (self.grab.as_mut(), self.cursor) {
            if !g.moved && ((cx - g.start_x).abs() + (cy - g.start_y).abs()) > 6.0 * self.dpi {
                g.moved = true;
                self.mode = Mode::Held;
                self.surface = Surface::Taskbar;
                self.climb = None;
                self.vx = 0.0;
                self.vy = 0.0;
                self.maybe_say(Say::Held, 0.6);
            }
        }

        if !self.mode.airborne() {
            self.track_perch(dt);
        }
        let (lo, hi) = self.center_bounds();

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
                let feet_before = self.y + self.wh;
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
                // Landing on a window on the way down.
                if self.vy > 0.0 {
                    let feet = self.y + self.wh;
                    let c = self.center();
                    let margin = 25.0 * self.dpi;
                    let windows = self.fresh_ledges(Duration::from_millis(250));
                    let landing = windows.iter().copied().find(|l| {
                        feet_before <= l.top
                            && feet >= l.top
                            && c > l.left + margin
                            && c < l.right - margin
                            && l.top > self.area.y + 90.0 * self.dpi
                            && !covered(&windows, l.id, c, l.top + 3.0)
                    });
                    if let Some(l) = landing {
                        self.surface = Surface::Window(l);
                        self.y = l.top - self.wh;
                        self.vx = 0.0;
                        self.vy = 0.0;
                        let secs = self.dice.range(20.0, 60.0);
                        self.perch_until = Instant::now() + Duration::from_secs_f64(secs);
                        self.land();
                    }
                }
                let ground = self.taskbar_ground();
                if self.mode == Mode::Falling && self.y >= ground {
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
            Mode::Climb => self.climb_step(dt),
            Mode::Walk | Mode::Chase | Mode::Shy | Mode::Tired => {
                let target = if self.mode == Mode::Chase {
                    self.cursor.map(|c| c.0).unwrap_or(self.center())
                } else {
                    self.target_x
                };
                let mut speed = self.walk_speed();
                if self.mode == Mode::Chase {
                    speed *= 2.2;
                } else if self.mode == Mode::Shy {
                    speed *= 2.6;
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

        // Anything that isn't in the air should be standing on something.
        if !self.mode.airborne() && self.mode != Mode::Hidden {
            let ground = self.ground();
            if self.y < ground - 2.0 {
                self.fall(0.0, 0.0);
            } else {
                self.y = ground;
                let (lo, hi) = self.center_bounds();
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
            if matches!(self.surface, Surface::Window(_)) {
                self.maybe_say(Say::Perch, 0.6);
            }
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
                } else if !self.mode.airborne() && self.mode != Mode::Hidden {
                    self.sleep(SleepKind::TuckedIn, 3600.0);
                    self.bubble = None;
                }
            }
            Event::BuildStart => {
                if !self.mode.airborne() && self.mode != Mode::Hidden {
                    self.set_mode(Mode::Supervise, 600.0);
                    self.say(Say::BuildStart);
                }
            }
            Event::BuildPass | Event::BuildFail => {
                let passed = matches!(e, Event::BuildPass);
                self.with_profile(|p| {
                    if passed {
                        p.today.builds_passed += 1;
                    } else {
                        p.today.builds_failed += 1;
                    }
                });
                if passed {
                    self.sfx("fanfare");
                } else {
                    self.sfx("sad");
                }
                let levelled = self.with_profile(|p| p.on_build(passed));
                let (n_pass, n_fail) =
                    self.with_profile(|p| (p.habits.builds_passed, p.habits.builds_failed));
                if !self.mode.airborne() && self.mode != Mode::Hidden {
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
            Event::ShowStats => {
                if self.mode == Mode::Hidden {
                    self.unhide();
                }
                self.show_stats(9.0);
            }
            Event::HideFor(secs) => {
                if self.grab.is_none() {
                    let _ = self.win.hide();
                    self.bubble = None;
                    self.climb = None;
                    self.mode = Mode::Hidden;
                    self.stay_visible_while = None;
                    self.hide_until = Some(Instant::now() + Duration::from_secs(secs));
                    self.log("hidden from the tray menu");
                }
            }
            Event::ShowNow => {
                // Always works: back on screen, visible, and not auto-hidden again
                // until a full-screen app actually starts or stops.
                let snap = self.snapshot();
                self.stay_visible_while = Some(self.fullscreen_here(&snap));
                self.rescue();
                if self.mode == Mode::Hidden || self.mode.airborne() {
                    self.set_mode(Mode::Idle, 2.0);
                }
                self.bubble_for("I'm here! I'm here.".to_string(), "say", 4.0);
            }
            Event::Ready | Event::ProfileChanged => self.force_emit = true,
            other => self.handle_extra(other),
        }
    }

    fn release(&mut self) {
        let Some(g) = self.grab.take() else { return };
        if g.moved {
            let cap = 6000.0 * self.dpi;
            self.vx = self.vx.clamp(-cap, cap);
            self.vy = self.vy.clamp(-cap, cap);
            self.throw_peak = self.vx.hypot(self.vy);
            self.surface = Surface::Taskbar;
            self.mode = Mode::Falling;
            let c = (self.center(), self.y + self.wh / 2.0);
            self.refresh_area(c);
            return;
        }
        // A click without moving.
        match self.mode {
            Mode::Sleep => {
                self.set_mode(Mode::Wake, 2.2);
                self.say(Say::WakeGrumpy);
                return;
            }
            Mode::Sign => {
                self.set_mode(Mode::Idle, 1.5);
                self.say(Say::BreakSnoozed);
                return;
            }
            _ => {}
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
            None => false,
        };
        let ignore = !(over || self.grab.is_some());
        if ignore != self.ignoring_cursor {
            let _ = self.win.set_ignore_cursor_events(ignore);
            self.keep_transparent();
            self.ignoring_cursor = ignore;
        }

        // Hover over Anton for a moment and it tells you how the PC is doing.
        let calm = !self.mode.airborne()
            && self.grab.is_none()
            && !matches!(self.mode, Mode::Chase | Mode::Shy);
        match (over && calm, self.hover, self.cursor) {
            (true, None, Some((cx, cy))) => self.hover = Some((Instant::now(), cx, cy, false)),
            (true, Some((since, sx, sy, shown)), Some((cx, cy))) => {
                let still = (cx - sx).abs() + (cy - sy).abs() < 14.0 * self.dpi;
                if !shown && still && since.elapsed() > Duration::from_millis(1100) {
                    self.show_stats(6.0);
                    self.hover = Some((since, sx, sy, true));
                } else if !shown && !still {
                    self.hover = Some((Instant::now(), cx, cy, false));
                } else if shown && self.stats_refresh.elapsed() > Duration::from_secs(2) {
                    // Keep the numbers live while you keep hovering.
                    if self.bubble.as_ref().map_or(false, |b| b.kind == "stats") {
                        self.show_stats(4.0);
                    }
                }
            }
            _ => self.hover = None,
        }
    }

    fn unhide(&mut self) {
        self.hide_until = None;
        self.surface = Surface::Taskbar;
        self.y = self.taskbar_ground();
        if !self.on_screen() {
            self.rescue();
        } else {
            self.place_window();
            let _ = self.win.show();
            self.keep_transparent();
        }
        self.set_mode(Mode::Idle, 2.0);
    }

    /// Is a full-screen app covering the monitor Anton is on?
    fn fullscreen_here(&self, snap: &Snapshot) -> bool {
        match snap.fullscreen {
            Some(r) => {
                let c = self.center();
                let feet = self.y + self.wh - 10.0;
                c >= r[0] && c <= r[2] && feet >= r[1] && feet <= r[3]
            }
            None => false,
        }
    }

    fn handle_hiding(&mut self, snap: &Snapshot) {
        let fs = self.fullscreen_here(snap);
        // "Come back now" wins until the full-screen state changes.
        if let Some(was) = self.stay_visible_while {
            if fs == was {
                return;
            }
            self.stay_visible_while = None;
        }
        if fs && self.grab.is_none() && self.mode != Mode::Hidden {
            let _ = self.win.hide();
            self.bubble = None;
            self.climb = None;
            self.mode = Mode::Hidden;
            self.log("hid for a full-screen app");
        } else if self.mode == Mode::Hidden && !fs {
            let asked_to_hide = self.hide_until.map_or(false, |t| Instant::now() < t);
            if !asked_to_hide {
                self.unhide();
                self.log("back after full screen or a timed hide");
                self.maybe_say(Say::Back, 0.5);
            }
        }
    }

    fn minute_tick(&mut self, snap: &Snapshot) {
        if self.last_minute.elapsed() < Duration::from_secs(60) {
            return;
        }
        self.last_minute = Instant::now();
        let now = Local::now();
        let (hour, minute) = (now.hour(), now.minute());
        self.daily_entry();
        self.extra_minute(snap);

        if snap.idle_secs < 60 {
            self.streak += 1;
            self.work_mins += 1;
            self.on_break = false;
            let first_today = self.with_profile(|p| p.habits.today_first.is_none());
            let levelled = self.with_profile(|p| p.on_active_minute(hour, minute));
            self.after_xp(levelled);
            if first_today {
                self.greet_by_the_clock(hour, minute);
            }
            if self.streak > 0 && self.streak % 45 == 0 {
                let levelled = self.with_profile(|p| p.on_focus_session());
                let n = self.with_profile(|p| p.habits.focus_sessions);
                if n == 1 || n % 5 == 0 {
                    self.diary("focus");
                }
                self.after_xp(levelled);
            }
            self.maybe_remind_break();
        } else {
            if snap.idle_secs >= 180 && self.work_mins >= 20 {
                // You took a break.
                self.with_profile(|p| p.today.breaks += 1);
                if self.reminded {
                    self.with_profile(|p| p.habits.breaks_taken += 1);
                    let n = self.with_profile(|p| p.habits.breaks_taken);
                    if n == 1 || n % 5 == 0 {
                        self.diary("break_taken");
                    }
                    self.thank_on_return = true;
                }
                self.work_mins = 0;
                self.last_reminder = 0;
                self.reminded = false;
            }
            if snap.idle_secs >= 600 && !self.on_break {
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
        }

        let (owl, bird, shy, minutes) = self.with_profile(|p| {
            (
                p.is_night_owl(),
                p.is_early_bird(),
                p.is_shy(),
                p.habits.minutes_together,
            )
        });
        if owl && self.with_profile(|p| p.milestone("night_owl")) {
            self.diary("night_owl");
        }
        if bird && self.with_profile(|p| p.milestone("early_bird")) {
            self.diary("early_bird");
        }
        if !shy && minutes > 30 && self.with_profile(|p| p.milestone("not_shy")) {
            self.diary("not_shy");
        }
    }

    fn maybe_remind_break(&mut self) {
        let every = self.with_profile(|p| p.break_minutes);
        if self.focus_working()
            || every == 0
            || self.work_mins < every
            || self.work_mins - self.last_reminder < every
        {
            return;
        }
        if !(self.mode.casual() || self.mode == Mode::Tired) {
            return;
        }
        self.last_reminder = self.work_mins;
        self.reminded = true;
        self.with_profile(|p| p.habits.breaks_reminded += 1);
        self.set_mode(Mode::Sign, 25.0);
        let p = self.profile_copy();
        let line = quips::line(Say::Break, &p, &mut self.dice);
        let text = format!("{} minutes of work. {line}", self.work_mins);
        // A reminder you turned on, so it shows even in Quiet mode.
        self.bubble_for(text, "say", 10.0);
        self.last_chat = Instant::now();
    }

    /// Anton knows your usual hours and notices when you're early or late.
    fn greet_by_the_clock(&mut self, hour: u32, minute: u32) {
        let p = self.profile_copy();
        if !p.knows_your_hours() {
            return;
        }
        let diff = hour as f32 + minute as f32 / 60.0 - p.habits.start_hour_avg;
        if diff < -1.0 {
            self.say(Say::Early);
        } else if diff > 1.5 {
            self.say(Say::Late);
        }
    }

    fn daily_entry(&mut self) {
        let today = Local::now().format("%Y-%m-%d").to_string();
        let new_day = self.with_profile(|p| {
            if p.last_day == today {
                false
            } else {
                p.on_new_day();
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
        for a in self.extra_accessories() {
            if !accessories.contains(&a) {
                accessories.push(a);
            }
        }
        match self.mode {
            Mode::Supervise => accessories.push("hardhat"),
            Mode::Sign => accessories.push("sign"),
            _ => {}
        }
        let wall = match (self.mode, self.climb) {
            (Mode::Climb, Some(c)) if c.going_up => {
                if c.left_side {
                    1
                } else {
                    -1
                }
            }
            _ => 0,
        };
        View {
            mode: self.mode.name(),
            facing: self.facing,
            bubble: self.bubble.as_ref().map(|b| b.text.clone()),
            bubble_kind: self.bubble.as_ref().map_or("say", |b| b.kind),
            level: p.level(),
            scale: p.stage_scale(),
            accessories,
            hearts: self.hearts,
            confetti: self.confetti,
            name: p.name.clone(),
            wall,
            avatar: p.avatar.clone(),
            focus: self.focus_view(),
            listening: crate::voice::listening(),
            saver: self.x2.saver,
            theme: p.settings.theme.clone(),
            friend: p.settings.friend.then(|| {
                if p.avatar == "bugsy" {
                    "naruto"
                } else {
                    "bugsy"
                }
                .to_string()
            }),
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
        self.keep_transparent();
        self.log(&format!(
            "started at x={:.0} y={:.0} area=({:.0},{:.0} {:.0}x{:.0}) window={:.0}x{:.0} dpi={:.2}",
            self.x, self.y, self.area.x, self.area.y, self.area.w, self.area.h, self.ww, self.wh, self.dpi
        ));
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
            // If the mouse button was let go somewhere we didn't hear about, drop Anton.
            if self.grab.is_some() && platform::left_button_down() == Some(false) {
                self.release();
            }

            let snap = self.snapshot();
            self.handle_hiding(&snap);
            self.extra_tick(&snap);

            if self.mode != Mode::Hidden {
                if !self.mode.airborne() && self.last_area_check.elapsed() > Duration::from_secs(5)
                {
                    let c = (self.center(), self.y + self.wh / 2.0);
                    self.refresh_area(c);
                    if !self.on_screen() {
                        self.rescue();
                    }
                }
                if let Some(at) = self.hello_at {
                    if now >= at {
                        self.hello_at = None;
                        let hour = Local::now().hour();
                        let (owl, named) = self.with_profile(|p| (p.is_night_owl(), p.named));
                        if !named {
                            // A brand-new moth asks for a name. Shown even in Quiet mode.
                            let p = self.profile_copy();
                            self.bubble_for(quips::name_me(&p), "say", 9.0);
                        } else {
                            self.say(if (hour >= 22 || hour < 5) && owl {
                                Say::NightOwl
                            } else {
                                Say::Hello
                            });
                        }
                    }
                }
                self.update_cursor_passthrough();
                self.think(&snap);
                self.physics(dt);
            }

            self.minute_tick(&snap);
            if self.bubble.as_ref().map_or(false, |b| now >= b.until) {
                self.bubble = None;
            }
            self.emit();
            if self.last_save.elapsed() > Duration::from_secs(60) {
                self.save();
            }

            let busy = self.mode.moving() || self.grab.is_some();
            let nap = if busy && self.x2.saver && self.grab.is_none() {
                33
            } else if busy {
                16
            } else if self.x2.saver {
                150
            } else if self.mode == Mode::Hidden {
                500
            } else if self.mode == Mode::Sleep {
                120
            } else {
                50
            };
            std::thread::sleep(Duration::from_millis(nap));
        }
    }
}
