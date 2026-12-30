//! Anton's personality: traits that start a little random and slowly drift
//! based on how the user treats Anton and how the user works.
//!
//! Only counts and moods are stored. Nothing about what the user types,
//! which apps they use or what is on their screen is ever recorded.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Tiny xorshift generator so we don't need a random-number crate.
pub struct Dice(u64);

impl Dice {
    pub fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Dice(seed | 1)
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Uniform float in [0, 1).
    pub fn f(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f()
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next_u64() % items.len() as u64) as usize]
    }
}

/// Every trait goes from 0 to 100.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Traits {
    /// Homebody (0) to explorer (100): how much Anton wanders and chases the cursor.
    pub curiosity: f32,
    /// Go-getter (0) to couch potato (100): how much Anton naps and sits around.
    pub laziness: f32,
    /// Chill (0) to drama queen (100): how big the reactions are.
    pub drama: f32,
    /// Scaredy-moth (0) to daredevil (100): how Anton feels about being thrown.
    pub courage: f32,
    /// Aloof (0) to clingy (100): how attached Anton is to you.
    pub affection: f32,
}

impl Default for Traits {
    fn default() -> Self {
        Traits {
            curiosity: 50.0,
            laziness: 50.0,
            drama: 50.0,
            courage: 50.0,
            affection: 30.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trait {
    Curiosity,
    Laziness,
    Drama,
    Courage,
    Affection,
}

impl Traits {
    fn hatch(d: &mut Dice) -> Self {
        Traits {
            curiosity: d.range(30.0, 75.0) as f32,
            laziness: d.range(25.0, 70.0) as f32,
            drama: d.range(40.0, 85.0) as f32,
            courage: d.range(20.0, 70.0) as f32,
            affection: d.range(15.0, 35.0) as f32,
        }
    }
    #[allow(dead_code)]
    pub fn get(&self, t: Trait) -> f32 {
        match t {
            Trait::Curiosity => self.curiosity,
            Trait::Laziness => self.laziness,
            Trait::Drama => self.drama,
            Trait::Courage => self.courage,
            Trait::Affection => self.affection,
        }
    }
    pub fn nudge(&mut self, t: Trait, delta: f32) {
        let v = match t {
            Trait::Curiosity => &mut self.curiosity,
            Trait::Laziness => &mut self.laziness,
            Trait::Drama => &mut self.drama,
            Trait::Courage => &mut self.courage,
            Trait::Affection => &mut self.affection,
        };
        *v = (*v + delta).clamp(0.0, 100.0);
    }
    /// The trait that is furthest from "average", which is what gives Anton its flavour.
    pub fn loudest(&self) -> Trait {
        let all = [
            (Trait::Curiosity, self.curiosity),
            (Trait::Laziness, self.laziness),
            (Trait::Drama, self.drama),
            (Trait::Courage, self.courage),
            (Trait::Affection, self.affection),
        ];
        all.iter()
            .max_by(|a, b| (a.1 - 50.0).abs().total_cmp(&(b.1 - 50.0).abs()))
            .map(|x| x.0)
            .unwrap_or(Trait::Drama)
    }
}

/// What Anton has noticed about how you work. Counts only.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Habits {
    /// -100 is a firm early bird, +100 a firm night owl.
    pub night_owl: f32,
    pub focus_sessions: u32,
    pub long_breaks: u32,
    pub builds_passed: u32,
    pub builds_failed: u32,
    pub times_thrown: u32,
    pub times_petted: u32,
    pub minutes_together: u32,
    pub best_throw: f32,
    /// One-off things Anton has already written about, so it doesn't repeat itself.
    pub milestones: Vec<String>,
    /// Your usual start and finish times, as hours of the day (9.5 is 9:30).
    pub start_hour_avg: f32,
    pub end_hour_avg: f32,
    /// How many days have gone into those averages.
    pub hours_days: u32,
    /// Today's first and latest active times.
    pub today_first: Option<f32>,
    pub today_last: f32,
    /// Active minutes in each hour of the day, to find your busiest hour.
    pub hour_minutes: Vec<u32>,
    pub breaks_reminded: u32,
    pub breaks_taken: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiaryEntry {
    pub at: u64,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub version: u32,
    pub name: String,
    pub born: u64,
    pub xp: u32,
    pub traits: Traits,
    pub habits: Habits,
    pub diary: Vec<DiaryEntry>,
    pub quiet: bool,
    /// Local date (YYYY-MM-DD) Anton last saw you, for the daily diary entry.
    pub last_day: String,
    pub days_seen: u32,
    /// Remind you to take a break after this many minutes of work. 0 turns it off.
    pub break_minutes: u32,
    /// False until you've picked a name (or chosen to keep the default one).
    pub named: bool,
    /// Which avatar draws the pet: "bugsy" (the moth) or a folder in src/assets/avatar/.
    pub avatar: String,
    pub settings: Settings,
    pub today: Today,
    /// True once the first-run walkthrough has been seen.
    pub welcomed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LaunchItem {
    pub name: String,
    pub path: String,
}

/// Everything you can switch on, off or change. All of it stays on this PC.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Set once Anton has turned "Start with Windows" on for the first time.
    pub autostart_initialised: bool,
    pub sound: bool,
    pub volume: f32,
    pub typing: bool,
    pub dance: bool,
    pub clipboard: bool,
    pub voice: bool,
    pub speak_answers: bool,
    pub water_minutes: u32,
    pub posture_minutes: u32,
    pub focus_minutes: u32,
    pub focus_break_minutes: u32,
    pub weather_city: String,
    pub weather_place: String,
    pub weather_lat: Option<f64>,
    pub weather_lon: Option<f64>,
    pub git_repos: Vec<String>,
    pub calendar: String,
    pub calendar_warn_minutes: u32,
    pub launcher: Vec<LaunchItem>,
    pub friend: bool,
    pub battery_saver: bool,
    pub seasonal: bool,
    /// Hour of the day for the daily summary. None means "when you usually finish".
    pub summary_hour: Option<u32>,
    /// Colour theme for the den and speech bubbles: lamplight, ocean, forest, sakura or ember.
    pub theme: String,
    /// "auto" follows Windows, or "light" or "dark".
    pub appearance: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            autostart_initialised: false,
            sound: true,
            volume: 0.5,
            typing: true,
            dance: true,
            clipboard: false,
            voice: false,
            speak_answers: true,
            water_minutes: 60,
            posture_minutes: 45,
            focus_minutes: 25,
            focus_break_minutes: 5,
            weather_city: String::new(),
            weather_place: String::new(),
            weather_lat: None,
            weather_lon: None,
            git_repos: Vec::new(),
            calendar: String::new(),
            calendar_warn_minutes: 10,
            launcher: Vec::new(),
            friend: false,
            battery_saver: true,
            seasonal: true,
            summary_hour: None,
            theme: "lamplight".into(),
            appearance: "auto".into(),
        }
    }
}

/// Today's numbers, for the daily summary. Reset every morning.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Today {
    pub date: String,
    pub active_minutes: u32,
    pub focus_minutes: u32,
    pub focus_sessions: u32,
    pub keys: u64,
    pub best_wpm: f32,
    pub builds_passed: u32,
    pub builds_failed: u32,
    pub commits: u32,
    pub breaks: u32,
    pub summary_shown: bool,
}

impl Default for Profile {
    fn default() -> Self {
        Profile::hatch()
    }
}

/// Avatars that ship with the app: (id, label).
pub const AVATARS: [(&str, &str); 2] = [("bugsy", "Moth"), ("naruto", "Modular avatar")];

pub const DEFAULT_NAME: &str = "Anton";

pub const TITLES: [&str; 9] = [
    "Dust Speck",
    "Fluffling",
    "Lamp Chaser",
    "Night Shifter",
    "Junior Debugger",
    "Senior Bug",
    "Staff Moth",
    "Principal Fluff",
    "The Original Bug",
];

/// Total XP needed to reach a level. Level 2 takes about an hour together.
pub fn xp_for_level(level: u32) -> u32 {
    30 * (level.saturating_sub(1)) * level
}

impl Profile {
    pub fn hatch() -> Self {
        let mut d = Dice::new();
        Profile {
            version: 1,
            name: DEFAULT_NAME.into(),
            born: now_secs(),
            xp: 0,
            traits: Traits::hatch(&mut d),
            habits: Habits::default(),
            diary: vec![DiaryEntry {
                at: now_secs(),
                text:
                    "Day 1. Hatched on a taskbar. Smells like warm plastic. I already love it here."
                        .into(),
            }],
            quiet: false,
            last_day: String::new(),
            days_seen: 0,
            break_minutes: 50,
            named: false,
            avatar: "bugsy".into(),
            settings: Settings::default(),
            today: Today::default(),
            welcomed: false,
        }
    }

    pub fn load(path: &Path) -> Self {
        let mut p = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Profile>(&s).ok())
            .unwrap_or_else(Profile::hatch);
        // The app used to be called Bugsy. A moth that was never named takes the new default.
        if !p.named && p.name == "Bugsy" {
            p.name = DEFAULT_NAME.to_string();
        }
        p
    }

    /// Starts a fresh day of numbers, returning yesterday's if there were any.
    pub fn roll_today(&mut self, date: &str) -> Option<Today> {
        if self.today.date == date {
            return None;
        }
        let old = std::mem::replace(
            &mut self.today,
            Today {
                date: date.to_string(),
                ..Default::default()
            },
        );
        (!old.date.is_empty()).then_some(old)
    }

    pub fn save(&self, path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, path);
            }
        }
    }

    pub fn level(&self) -> u32 {
        let mut level = 1;
        while level < 99 && self.xp >= xp_for_level(level + 1) {
            level += 1;
        }
        level
    }

    pub fn title(&self) -> &'static str {
        let i = (self.level() as usize - 1).min(TITLES.len() - 1);
        TITLES[i]
    }

    /// Accessories unlock as Anton grows up.
    pub fn accessories(&self) -> Vec<&'static str> {
        let l = self.level();
        let mut a = Vec::new();
        if l >= 2 {
            a.push("scarf");
        }
        if l >= 4 {
            a.push("headlamp");
        }
        if l >= 6 {
            a.push("glasses");
        }
        if l >= 9 {
            a.push("crown");
        }
        a
    }

    /// Anton gets a little bigger with each stage of life.
    pub fn stage_scale(&self) -> f32 {
        let l = self.level().min(9) as f32;
        0.82 + 0.035 * (l - 1.0)
    }

    /// Adds XP and returns the new level if Anton levelled up.
    pub fn add_xp(&mut self, amount: u32) -> Option<u32> {
        let before = self.level();
        self.xp = self.xp.saturating_add(amount);
        let after = self.level();
        (after > before).then_some(after)
    }

    /// Gives Anton a new name. Returns the name actually used.
    pub fn rename(&mut self, wanted: &str) -> String {
        let clean: String = wanted
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(24)
            .collect();
        let name = if clean.is_empty() {
            DEFAULT_NAME.to_string()
        } else {
            clean
        };
        if !self.named {
            self.write_diary(format!(
                "The human named me {name}. It suits me. I will be answering to nothing else."
            ));
        } else if self.name != name {
            let old = std::mem::replace(&mut self.name, name.clone());
            self.write_diary(format!(
                "The human now calls me {name}. I used to be {old}. I like it."
            ));
        }
        self.name = name.clone();
        self.named = true;
        name
    }

    pub fn write_diary(&mut self, text: impl Into<String>) {
        self.diary.push(DiaryEntry {
            at: now_secs(),
            text: text.into(),
        });
        let len = self.diary.len();
        if len > 80 {
            self.diary.drain(0..len - 80);
        }
    }

    // ---- Things Anton learns from -------------------------------------------------

    pub fn on_petted(&mut self, count_for_xp: bool) -> Option<u32> {
        self.habits.times_petted += 1;
        self.traits.nudge(Trait::Affection, 0.8);
        self.traits.nudge(Trait::Drama, -0.15);
        if count_for_xp {
            self.add_xp(2)
        } else {
            None
        }
    }

    /// `speed` is in logical pixels per second.
    pub fn on_thrown(&mut self, speed: f32) {
        self.habits.times_thrown += 1;
        if speed > self.habits.best_throw {
            self.habits.best_throw = speed;
        }
        let hard = speed > 1800.0;
        if self.traits.courage >= 50.0 {
            // Daredevils learn to love it.
            self.traits
                .nudge(Trait::Courage, if hard { 1.2 } else { 0.6 });
        } else {
            // Scaredy-moths get more dramatic, but a little braver every time.
            self.traits
                .nudge(Trait::Drama, if hard { 1.0 } else { 0.4 });
            self.traits.nudge(Trait::Courage, 0.3);
        }
        if hard {
            self.traits.nudge(Trait::Affection, -0.4);
        }
    }

    /// Called once per minute while the user is active. `hour` is the hour of
    /// the day and `minute` the minute within it.
    pub fn on_active_minute(&mut self, hour: u32, minute: u32) -> Option<u32> {
        self.habits.minutes_together += 1;
        let h = hour as f32 + minute as f32 / 60.0;
        if self.habits.today_first.is_none() {
            self.habits.today_first = Some(h);
        }
        self.habits.today_last = h;
        if self.habits.hour_minutes.len() != 24 {
            self.habits.hour_minutes = vec![0; 24];
        }
        self.habits.hour_minutes[(hour as usize).min(23)] += 1;
        if hour >= 22 || hour < 5 {
            self.habits.night_owl = (self.habits.night_owl + 0.4).min(100.0);
        } else if (5..10).contains(&hour) {
            self.habits.night_owl = (self.habits.night_owl - 0.3).max(-100.0);
        }
        // Spending time together slowly builds a bond, and curiosity.
        self.traits.nudge(Trait::Affection, 0.02);
        self.traits.nudge(Trait::Curiosity, 0.01);
        self.add_xp(1)
    }

    pub fn on_focus_session(&mut self) -> Option<u32> {
        self.habits.focus_sessions += 1;
        self.traits.nudge(Trait::Laziness, -1.0);
        self.add_xp(10)
    }

    pub fn on_long_break(&mut self) {
        self.habits.long_breaks += 1;
        self.traits.nudge(Trait::Laziness, 0.8);
    }

    pub fn on_build(&mut self, passed: bool) -> Option<u32> {
        if passed {
            self.habits.builds_passed += 1;
            self.traits.nudge(Trait::Courage, 0.6);
            self.traits.nudge(Trait::Drama, -0.2);
            self.add_xp(15)
        } else {
            self.habits.builds_failed += 1;
            self.traits.nudge(Trait::Drama, 0.7);
            self.add_xp(5)
        }
    }

    /// Folds yesterday's start and finish times into the usual ones.
    pub fn on_new_day(&mut self) {
        let h = &mut self.habits;
        if let Some(first) = h.today_first.take() {
            if h.hours_days == 0 {
                h.start_hour_avg = first;
                h.end_hour_avg = h.today_last;
            } else {
                h.start_hour_avg = h.start_hour_avg * 0.8 + first * 0.2;
                h.end_hour_avg = h.end_hour_avg * 0.8 + h.today_last * 0.2;
            }
            h.hours_days += 1;
        }
    }

    /// Anton knows your hours once it has seen a few days.
    pub fn knows_your_hours(&self) -> bool {
        self.habits.hours_days >= 3
    }

    /// The hour of the day you're usually busiest, once Anton has seen enough.
    pub fn busiest_hour(&self) -> Option<u32> {
        let m = &self.habits.hour_minutes;
        if m.iter().sum::<u32>() < 120 {
            return None;
        }
        m.iter()
            .enumerate()
            .max_by_key(|(_, v)| **v)
            .map(|(i, _)| i as u32)
    }

    /// Is Anton still shy around you? Every Anton starts out shy.
    pub fn is_shy(&self) -> bool {
        self.traits.affection < 25.0
    }

    /// Returns true the first time a milestone is reached.
    pub fn milestone(&mut self, key: &str) -> bool {
        if self.habits.milestones.iter().any(|m| m == key) {
            false
        } else {
            self.habits.milestones.push(key.to_string());
            true
        }
    }

    pub fn is_night_owl(&self) -> bool {
        self.habits.night_owl > 25.0
    }
    pub fn is_early_bird(&self) -> bool {
        self.habits.night_owl < -25.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_grow() {
        let mut p = Profile::hatch();
        assert_eq!(p.level(), 1);
        assert_eq!(p.add_xp(59), None);
        assert_eq!(p.add_xp(1), Some(2));
        p.xp = xp_for_level(9);
        assert_eq!(p.level(), 9);
        assert_eq!(p.title(), "The Original Bug");
        assert!(p.accessories().contains(&"crown"));
    }

    #[test]
    fn traits_stay_in_range() {
        let mut p = Profile::hatch();
        for _ in 0..500 {
            p.on_thrown(5000.0);
            p.on_petted(true);
        }
        let t = &p.traits;
        for v in [t.curiosity, t.laziness, t.drama, t.courage, t.affection] {
            assert!((0.0..=100.0).contains(&v));
        }
        assert_eq!(p.affection_is_max(), true);
    }

    impl Profile {
        fn affection_is_max(&self) -> bool {
            self.traits.affection >= 99.0
        }
    }

    #[test]
    fn learns_your_hours() {
        let mut p = Profile::hatch();
        for day in 0..4 {
            p.on_active_minute(9, 0);
            p.on_active_minute(18, 30);
            p.on_new_day();
            assert_eq!(p.habits.hours_days, day + 1);
        }
        assert!(p.knows_your_hours());
        assert!((p.habits.start_hour_avg - 9.0).abs() < 0.01);
        assert!((p.habits.end_hour_avg - 18.5).abs() < 0.01);
        assert!(p.is_shy() || p.traits.affection >= 25.0);
    }

    #[test]
    fn renaming() {
        let mut p = Profile::hatch();
        assert_eq!(p.name, "Anton");
        assert!(!p.named);
        assert_eq!(p.rename("  Sir Flaps-a-Lot  "), "Sir Flaps-a-Lot");
        assert!(p.named);
        assert_eq!(p.rename(""), "Anton");
        assert_eq!(p.rename(&"x".repeat(60)).len(), 24);
    }

    #[test]
    fn old_save_files_still_load() {
        let p: Profile = serde_json::from_str(r#"{"name":"Fuzz","xp":200}"#).unwrap();
        assert_eq!(p.name, "Fuzz");
        assert_eq!(p.level(), 3);
        assert_eq!(p.break_minutes, 50);
    }
}
