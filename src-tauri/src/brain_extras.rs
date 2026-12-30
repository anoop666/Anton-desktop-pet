//! Anton's newer tricks: the focus timer, dancing, typing speed, weather
//! moods, the Keeper's reminders, meeting countdowns, the git watcher, nudges,
//! the daily summary, voice commands, seasonal outfits and the battery saver.
//! A child of the brain module, so it can reach the brain's own state.

use super::*;
use crate::calendar::Meeting;
use crate::keeper::Keeper;
use crate::personality::Today;
use crate::seasons;
use crate::voice::Command;
use crate::weather::{Sky, Weather};
use chrono::{NaiveDate, TimeZone};
use std::collections::HashSet;
use std::sync::mpsc::Sender;

/// Things other threads find out and the brain reads.
#[derive(Clone)]
pub struct Shared {
    pub weather: Arc<Mutex<Option<Weather>>>,
    pub weather_error: Arc<Mutex<String>>,
    pub meetings: Arc<Mutex<Vec<Meeting>>>,
    pub calendar_error: Arc<Mutex<String>>,
    pub keeper_dir: PathBuf,
    pub tx: Sender<Event>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Work,
    Break,
}

pub struct Focus {
    phase: Phase,
    ends: Instant,
    ends_ms: u64,
    total: u64,
}

/// The focus timer as the pet window draws it. The web view counts down by itself.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct FocusView {
    pub phase: &'static str,
    /// When it ends, Unix milliseconds.
    pub ends: u64,
    pub total: u64,
}

/// Accessories that seasons may use. Anything else in seasons.json is ignored.
const SEASON_ACCESSORIES: &[&str] = &[
    "partyhat", "santahat", "diya", "lantern", "garland", "colors",
];

pub struct Extra {
    pub focus: Option<Focus>,
    weather_key: String,
    weather_sky: Option<Sky>,
    last_weather_talk: Instant,
    last_gesture: Instant,
    last_typing_note: Instant,
    keys_seen: u64,
    water_mins: u32,
    posture_mins: u32,
    prop: Option<(&'static str, Instant)>,
    last_keeper_check: Instant,
    last_calendar_check: Instant,
    last_weather_check: Instant,
    warned: HashSet<(i64, String, u8)>,
    season: Option<(NaiveDate, Option<(&'static str, String, String)>)>,
    pub saver: bool,
    dance_until: Option<Instant>,
    last_glass: Instant,
}

impl Extra {
    pub fn new() -> Self {
        let now = Instant::now();
        let long_ago = now.checked_sub(Duration::from_secs(3600)).unwrap_or(now);
        Extra {
            focus: None,
            weather_key: String::new(),
            weather_sky: None,
            last_weather_talk: long_ago,
            last_gesture: long_ago,
            last_typing_note: long_ago,
            keys_seen: crate::typing::total(),
            water_mins: 0,
            posture_mins: 0,
            prop: None,
            last_keeper_check: long_ago,
            last_calendar_check: long_ago,
            last_weather_check: long_ago,
            warned: HashSet::new(),
            season: None,
            saver: false,
            dance_until: None,
            last_glass: long_ago,
        }
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn hm(mins: u32) -> String {
    match (mins / 60, mins % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

/// "Today: 5h 20m at the keyboard, ..." from the day's numbers.
pub fn summary_text(name: &str, t: &Today) -> String {
    let mut parts = vec![format!("{} at the keyboard", hm(t.active_minutes))];
    if t.focus_sessions > 0 {
        parts.push(format!(
            "{} focus session{} ({})",
            t.focus_sessions,
            if t.focus_sessions == 1 { "" } else { "s" },
            hm(t.focus_minutes)
        ));
    }
    if t.best_wpm >= 1.0 {
        parts.push(format!("best typing speed {:.0} wpm", t.best_wpm));
    }
    if t.builds_passed + t.builds_failed > 0 {
        parts.push(format!(
            "{} build{} passed, {} failed",
            t.builds_passed,
            if t.builds_passed == 1 { "" } else { "s" },
            t.builds_failed
        ));
    }
    if t.commits > 0 {
        parts.push(format!(
            "{} commit{}",
            t.commits,
            if t.commits == 1 { "" } else { "s" }
        ));
    }
    if t.breaks > 0 {
        parts.push(format!(
            "{} break{}",
            t.breaks,
            if t.breaks == 1 { "" } else { "s" }
        ));
    }
    let verdict = if t.active_minutes >= 8 * 60 {
        "That's a full day. Go be a person now."
    } else if t.focus_sessions >= 3 {
        "Very focused. I'm almost intimidated."
    } else if t.active_minutes < 60 {
        "A gentle day. I approve."
    } else {
        "Solid work. I supervised the whole thing."
    };
    format!("{name}'s day report\n{}.\n{verdict}", parts.join(", "))
}

/// The next few meetings, as a sentence.
pub fn meetings_text(calendar_set: bool, error: &str, meetings: &[Meeting], now: i64) -> String {
    if !calendar_set {
        return "You haven't added a calendar yet. Add its link or file in Settings and I'll count down to your meetings.".into();
    }
    let next: Vec<&Meeting> = meetings
        .iter()
        .filter(|m| m.start >= now - 300 && m.start <= now + 7 * 86400)
        .take(3)
        .collect();
    if next.is_empty() {
        if !error.is_empty() {
            return format!("I couldn't read your calendar: {error}");
        }
        return "Nothing on your calendar for the next week. Enjoy the quiet.".into();
    }
    let today = Local::now().date_naive();
    let when = |m: &Meeting| -> String {
        let Some(t) = Local.timestamp_opt(m.start, 0).single() else {
            return String::new();
        };
        let clock = t.format("%H:%M").to_string();
        let mins = (m.start - now) / 60;
        if mins <= 0 {
            "now".to_string()
        } else if t.date_naive() == today && mins < 90 {
            format!("at {clock}, in {mins} minutes")
        } else if t.date_naive() == today {
            format!("at {clock}")
        } else if t.date_naive() == today.succ_opt().unwrap_or(today) {
            format!("tomorrow at {clock}")
        } else {
            t.format("on %A at %H:%M").to_string()
        }
    };
    let mut out = format!("Next up: {} {}.", next[0].title, when(next[0]));
    for (i, m) in next.iter().enumerate().skip(1) {
        out.push_str(&format!(
            "{} {} {}.",
            if i == 1 { " Then" } else { " After that," },
            m.title,
            when(m)
        ));
    }
    out
}

/// A line to go with the weather, by what the sky is doing.
fn weather_quip(w: &Weather, dice: &mut Dice) -> &'static str {
    let pool: &[&str] = if w.wet() && matches!(w.sky, Sky::Storm) {
        &[
            "Thunder! I'm hiding behind the Start button.",
            "Storm outside. Stay in, keep coding.",
            "That's a lot of noise for some water.",
        ]
    } else if w.wet() {
        &[
            "Umbrella out. My wings don't do wet.",
            "Rain. Perfect weather for not going anywhere.",
            "Drip drop. I'll stay on the taskbar, thanks.",
        ]
    } else if matches!(w.sky, Sky::Snow) {
        &[
            "Snow! I've never been so fluffy and so cold.",
            "It's snowing. Hot chocolate is now mandatory.",
        ]
    } else if w.cold() {
        &[
            "Brrr. Beanie on. Wings tucked.",
            "It's cold. I'm wearing every scarf I own.",
            "Too cold for moths. Too cold for humans too.",
        ]
    } else if w.hot() {
        &[
            "It's an oven out there. Sunglasses on.",
            "Too hot. I'm fanning myself with my own wing.",
            "Stay hydrated. That's an order.",
        ]
    } else if w.windy() {
        &[
            "Windy! Hold on to me.",
            "This wind wants to adopt me. No thank you.",
        ]
    } else if matches!(w.sky, Sky::Fog) {
        &[
            "Foggy. I can't see the other end of the taskbar.",
            "Spooky fog. Very mysterious. Very moth.",
        ]
    } else if matches!(w.sky, Sky::Clear) && w.is_day {
        &[
            "Lovely out. Open a window for me?",
            "Sunny. A great day to ship something.",
            "Blue skies. Even your bugs look friendlier.",
        ]
    } else {
        &[
            "Not bad out there.",
            "Decent weather. No complaints from the moth.",
            "Grey but fine. Like a good code review.",
        ]
    };
    dice.pick(pool)
}

impl Brain {
    // ---- Small helpers ----------------------------------------------------------------

    fn settings(&self) -> crate::personality::Settings {
        self.with_profile(|p| p.settings.clone())
    }

    pub(super) fn sfx(&self, name: &str) {
        let (on, volume) = self.with_profile(|p| (p.settings.sound, p.settings.volume));
        if on && volume > 0.0 {
            let _ = self
                .app
                .emit("sfx", serde_json::json!({ "name": name, "volume": volume }));
        }
    }

    fn speak(&self, text: &str) {
        if self.with_profile(|p| p.settings.speak_answers) {
            let _ = self.app.emit("speak", text.replace('\n', ". "));
        }
    }

    /// An answer to something you asked. Shows even in Quiet mode.
    fn answer(&mut self, text: String, kind: &'static str, out_loud: bool) {
        if self.mode == Mode::Hidden {
            self.unhide();
        }
        if out_loud {
            self.speak(&text);
        }
        let secs = (4.0 + text.len() as f64 / 16.0).min(16.0);
        self.bubble_for(text, kind, secs);
        self.last_chat = Instant::now();
    }

    fn hold(&mut self, prop: &'static str, secs: f64) {
        self.x2.prop = Some((prop, Instant::now() + Duration::from_secs_f64(secs)));
    }

    pub(super) fn focus_working(&self) -> bool {
        self.x2
            .focus
            .as_ref()
            .map_or(false, |f| f.phase == Phase::Work)
    }

    fn free(&self) -> bool {
        self.mode.casual() && !self.mode.airborne() && self.mode != Mode::Hidden
    }

    pub(super) fn focus_view(&self) -> Option<FocusView> {
        self.x2.focus.as_ref().map(|f| FocusView {
            phase: if f.phase == Phase::Work {
                "work"
            } else {
                "break"
            },
            ends: f.ends_ms,
            total: f.total,
        })
    }

    fn season_today(&mut self) -> Option<(&'static str, String, String)> {
        let today = Local::now().date_naive();
        if self.x2.season.as_ref().map(|s| s.0) != Some(today) {
            let found = seasons::for_day(today).and_then(|s| {
                SEASON_ACCESSORIES
                    .iter()
                    .find(|a| **a == s.accessory)
                    .map(|a| (*a, s.name.clone(), s.greeting.clone()))
            });
            self.x2.season = Some((today, found));
        }
        self.x2.season.as_ref().and_then(|s| s.1.clone())
    }

    /// Extra things to wear or hold right now, on top of the level accessories.
    pub(super) fn extra_accessories(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        let s = self.settings();
        if s.seasonal {
            if let Some(Some((acc, _, _))) = self.x2.season.as_ref().map(|s| s.1.clone()) {
                out.push(acc);
            }
        }
        if let Some(w) = self.shared.weather.lock().ok().and_then(|w| w.clone()) {
            if w.wet() {
                out.push("umbrella");
            } else if w.cold() {
                out.push("beanie");
            } else if w.hot() && w.is_day && matches!(w.sky, Sky::Clear) {
                out.push("sunglasses");
            }
        }
        if self.x2.focus.is_some() {
            out.push("timer");
        }
        if let Some((prop, until)) = self.x2.prop {
            if Instant::now() < until {
                out.push(prop);
            }
        }
        out
    }

    // ---- Focus timer -------------------------------------------------------------------

    pub(super) fn focus_start(&mut self) {
        let mins = self
            .with_profile(|p| p.settings.focus_minutes)
            .clamp(5, 120);
        self.start_phase(Phase::Work, mins);
        if self.mode == Mode::Hidden {
            self.unhide();
        }
        self.sfx("tick");
        self.answer(
            format!("Focus time: {mins} minutes. I'll guard the door and keep quiet."),
            "say",
            false,
        );
    }

    fn start_phase(&mut self, phase: Phase, mins: u32) {
        let total = mins as u64 * 60;
        self.x2.focus = Some(Focus {
            phase,
            ends: Instant::now() + Duration::from_secs(total),
            ends_ms: now_ms() + total * 1000,
            total,
        });
    }

    pub(super) fn focus_stop(&mut self) {
        if self.x2.focus.take().is_some() {
            self.answer(
                "Timer stopped. No judgement. Okay, a little judgement.".into(),
                "say",
                false,
            );
        }
    }

    fn focus_tick(&mut self) {
        let Some(f) = self.x2.focus.as_ref() else {
            return;
        };
        if Instant::now() < f.ends {
            return;
        }
        let (phase, total) = (f.phase, f.total);
        self.x2.focus = None;
        match phase {
            Phase::Work => {
                let mins = (total / 60) as u32;
                let levelled = self.with_profile(|p| {
                    p.today.focus_minutes += mins;
                    p.today.focus_sessions += 1;
                    p.on_focus_session()
                });
                let pause = self.with_profile(|p| p.settings.focus_break_minutes);
                if self.mode == Mode::Hidden {
                    self.unhide();
                }
                if !self.mode.airborne() {
                    self.set_mode(Mode::Celebrate, 3.5);
                }
                self.confetti += 1;
                self.sfx("fanfare");
                let text = if pause > 0 {
                    self.start_phase(Phase::Break, pause);
                    format!("{mins} minutes of focus. Legend! Take a {pause}-minute break, I'll time it.")
                } else {
                    format!("{mins} minutes of focus. Legend!")
                };
                self.answer(text, "say", false);
                self.after_xp(levelled);
                self.save();
            }
            Phase::Break => {
                self.sfx("ding");
                self.answer(
                    "Break's over. Ready for another round? Press Ctrl+Alt+F when you are.".into(),
                    "say",
                    false,
                );
            }
        }
    }

    // ---- Decisions ------------------------------------------------------------------------

    /// Called before Anton's ordinary choices. True if it chose something.
    pub(super) fn extra_decide(&mut self, snap: &Snapshot) -> bool {
        let s = self.settings();
        if self.x2.saver && self.dice.chance(0.5) {
            let secs = self.dice.range(8.0, 15.0);
            self.set_mode(Mode::Idle, secs);
            return true;
        }
        if s.dance
            && snap.audio_playing
            && !self.x2.saver
            && !self.focus_working()
            && self.dice.chance(0.55)
        {
            let secs = self.dice.range(8.0, 14.0);
            self.set_mode(Mode::Dance, secs);
            self.maybe_say_line(
                &[
                    "Is this my song? This is my song.",
                    "Music! My wings can't help it.",
                    "Look at these moves. Look at them.",
                    "Turn it up. I'm not stopping.",
                ],
                0.35,
            );
            return true;
        }
        if self.x2.last_gesture.elapsed() > Duration::from_secs(300) && self.dice.chance(0.15) {
            if let Some(w) = self.shared.weather.lock().ok().and_then(|w| w.clone()) {
                let gesture = if w.wet() {
                    Some(Mode::Dodge)
                } else if w.cold() {
                    Some(Mode::Shiver)
                } else if w.hot() {
                    Some(Mode::Fan)
                } else if w.windy() {
                    Some(Mode::Windy)
                } else {
                    None
                };
                if let Some(m) = gesture {
                    self.x2.last_gesture = Instant::now();
                    let secs = self.dice.range(3.5, 6.0);
                    self.set_mode(m, secs);
                    return true;
                }
            }
        }
        false
    }

    fn maybe_say_line(&mut self, pool: &[&str], chance: f64) {
        if self.last_chat.elapsed().as_secs_f64() >= self.chat_gap && self.dice.chance(chance) {
            let line = self.dice.pick(pool).to_string();
            self.say_text(line);
        }
    }

    /// Every loop: things that need checking more often than once a minute.
    pub(super) fn extra_tick(&mut self, snap: &Snapshot) {
        let s = self.settings();
        self.x2.saver = s.battery_saver && matches!(snap.battery, Some((_, false)));
        self.focus_tick();

        if self.mode == Mode::Dance {
            let forced = self.x2.dance_until.map_or(false, |t| Instant::now() < t);
            if !forced && !snap.audio_playing {
                self.mode_until = Instant::now();
            }
        }
        if self.x2.last_glass.elapsed() > Duration::from_secs(3) {
            self.x2.last_glass = Instant::now();
            self.keep_transparent();
        }
        if self.x2.prop.map_or(false, |(_, t)| Instant::now() >= t) {
            self.x2.prop = None;
        }
        if self.mode == Mode::Hidden {
            return;
        }
        if self.x2.last_keeper_check.elapsed() > Duration::from_secs(15) {
            self.x2.last_keeper_check = Instant::now();
            self.keeper_reminders();
        }
        if self.x2.last_calendar_check.elapsed() > Duration::from_secs(20) {
            self.x2.last_calendar_check = Instant::now();
            self.meeting_warnings(s.calendar_warn_minutes);
        }
        if self.x2.last_weather_check.elapsed() > Duration::from_secs(10) {
            self.x2.last_weather_check = Instant::now();
            self.weather_news();
        }
    }

    fn keeper_reminders(&mut self) {
        let due = Keeper::new(self.shared.keeper_dir.clone()).take_due(now_secs());
        if due.is_empty() {
            return;
        }
        let first = &due[0];
        let mut text = format!(
            "Reminder: {}",
            if first.title.is_empty() {
                "your note"
            } else {
                &first.title
            }
        );
        if let Some(line) = first.note.lines().find(|l| !l.trim().is_empty()) {
            let short: String = line.chars().take(90).collect();
            text.push('\n');
            text.push_str(&short);
        }
        if due.len() > 1 {
            text.push_str(&format!("\n(+{} more in the Keeper)", due.len() - 1));
        }
        self.hold("note", 20.0);
        if !self.mode.airborne() {
            self.set_mode(Mode::Impressed, 3.0);
        }
        self.sfx("ding");
        self.bubble_for(text, "remind", 20.0);
        self.last_chat = Instant::now();
        let _ = self.app.emit("keeper-changed", ());
    }

    fn meeting_warnings(&mut self, warn_minutes: u32) {
        let meetings = self
            .shared
            .meetings
            .lock()
            .map(|m| m.clone())
            .unwrap_or_default();
        let now = now_secs() as i64;
        let warn = warn_minutes.max(1) as i64 * 60;
        self.x2.warned.retain(|(start, _, _)| *start > now - 3600);
        for m in meetings
            .iter()
            .filter(|m| m.start > now - 60 && m.start <= now + warn)
        {
            let (stage, text) = if m.start <= now {
                (1u8, format!("{} is starting now!", m.title))
            } else {
                let mins = ((m.start - now) + 59) / 60;
                (
                    0u8,
                    format!(
                        "{} starts in {} minute{}.",
                        m.title,
                        mins,
                        if mins == 1 { "" } else { "s" }
                    ),
                )
            };
            if self.x2.warned.insert((m.start, m.title.clone(), stage)) {
                if stage == 1 || !self.x2.warned.contains(&(m.start, m.title.clone(), 1)) {
                    self.sfx("ding");
                    if !self.mode.airborne() && self.mode != Mode::Sleep {
                        self.set_mode(Mode::Impressed, 2.5);
                    }
                    self.bubble_for(text, "remind", 12.0);
                    self.last_chat = Instant::now();
                    return;
                }
            }
        }
    }

    fn weather_news(&mut self) {
        let Some(w) = self.shared.weather.lock().ok().and_then(|w| w.clone()) else {
            return;
        };
        let key = format!("{}|{}", w.place, w.code);
        if key == self.x2.weather_key {
            return;
        }
        let first = self.x2.weather_key.is_empty();
        let changed = self.x2.weather_sky != Some(w.sky);
        let long_enough = self.x2.last_weather_talk.elapsed() > Duration::from_secs(3 * 3600);
        if first || changed || long_enough {
            // Wait for a calm moment rather than skipping the news.
            if !self.free() || self.focus_working() || self.with_profile(|p| p.quiet) {
                if !self.with_profile(|p| p.quiet) {
                    return;
                }
            } else {
                self.x2.last_weather_talk = Instant::now();
                let text = format!("{}. {}", w.sentence(), weather_quip(&w, &mut self.dice));
                self.say_text(text);
                self.weather_gesture(&w);
            }
        }
        self.x2.weather_key = key;
        self.x2.weather_sky = Some(w.sky);
    }

    fn weather_gesture(&mut self, w: &Weather) {
        let m = if w.wet() {
            Mode::Dodge
        } else if w.cold() {
            Mode::Shiver
        } else if w.hot() {
            Mode::Fan
        } else if w.windy() {
            Mode::Windy
        } else if matches!(w.sky, Sky::Clear) && w.is_day {
            Mode::Happy
        } else {
            return;
        };
        if !self.mode.airborne() && self.mode != Mode::Hidden {
            self.x2.last_gesture = Instant::now();
            self.set_mode(m, 4.5);
        }
    }

    /// "What's the weather?" from the tray, a hotkey or your voice.
    pub(super) fn weather_answer(&mut self, out_loud: bool) {
        let s = self.settings();
        let w = self.shared.weather.lock().ok().and_then(|w| w.clone());
        let err = self
            .shared
            .weather_error
            .lock()
            .map(|e| e.clone())
            .unwrap_or_default();
        let text = match w {
            Some(w) => {
                let line = format!("{}. {}", w.sentence(), weather_quip(&w, &mut self.dice));
                self.weather_gesture(&w);
                line
            }
            None if s.weather_city.trim().is_empty() => {
                "Tell me your city in Settings and I'll keep an eye on the sky for you.".into()
            }
            None if !err.is_empty() => format!("I couldn't get the weather: {err}"),
            None => "Checking the sky... ask me again in a moment.".into(),
        };
        crate::weather::refresh_soon();
        self.answer(text, "say", out_loud);
    }

    // ---- Once a minute ----------------------------------------------------------------------

    pub(super) fn extra_minute(&mut self, snap: &Snapshot) {
        let now = Local::now();
        let date = now.format("%Y-%m-%d").to_string();
        let s = self.settings();
        let active = snap.idle_secs < 60;
        let keys = crate::typing::total();
        let new_keys = keys.saturating_sub(self.x2.keys_seen);
        self.x2.keys_seen = keys;
        self.with_profile(|p| {
            p.roll_today(&date);
            if active {
                p.today.active_minutes += 1;
            }
            p.today.keys += new_keys;
            if snap.wpm > p.today.best_wpm {
                p.today.best_wpm = snap.wpm;
            }
        });

        if let Some((_, name, greeting)) = self.season_today() {
            if s.seasonal && active && self.free() {
                let key = format!("season-{date}-{name}");
                if self.with_profile(|p| p.milestone(&key)) {
                    self.confetti += 1;
                    self.say_text(greeting);
                    return;
                }
            }
        }

        if active {
            self.x2.water_mins += 1;
            self.x2.posture_mins += 1;
        } else if snap.idle_secs >= 600 {
            self.x2.water_mins = 0;
            self.x2.posture_mins = 0;
        }
        let quiet_time = self.focus_working() || !self.free();

        if !quiet_time && s.water_minutes > 0 && self.x2.water_mins >= s.water_minutes {
            self.x2.water_mins = 0;
            self.hold("cup", 14.0);
            self.set_mode(Mode::Idle, 6.0);
            self.sfx("pop");
            let line = self.dice.pick(&[
                "Water break! I'm holding a cup. You hold one too.",
                "Sip some water. Moths can't, so do it for me.",
                "Hydration check. Your brain is mostly water and opinions.",
            ]);
            self.bubble_for(line.to_string(), "say", 9.0);
            self.last_chat = Instant::now();
            return;
        }
        if !quiet_time && s.posture_minutes > 0 && self.x2.posture_mins >= s.posture_minutes {
            self.x2.posture_mins = 0;
            self.set_mode(Mode::Wake, 2.2);
            self.sfx("pop");
            let line = self.dice.pick(&[
                "Posture check: shoulders down, back straight, chin up. Like me. Majestic.",
                "Stretch! Roll your shoulders. I'll wait.",
                "You're curling into a shrimp. Sit up, shrimp.",
            ]);
            self.bubble_for(line.to_string(), "say", 9.0);
            self.last_chat = Instant::now();
            return;
        }

        if s.typing
            && snap.wpm >= 75.0
            && self.x2.last_typing_note.elapsed() > Duration::from_secs(900)
            && !quiet_time
        {
            self.x2.last_typing_note = Instant::now();
            self.set_mode(Mode::Impressed, 3.0);
            let wpm = snap.wpm.round();
            let line = self.dice.pick(&[
                "{} words a minute! Your keyboard is smoking.",
                "{} wpm. Are you writing code or a novel?",
                "Whoa, {} words a minute. I can't even read that fast.",
            ]);
            self.say_text(line.replace("{}", &format!("{wpm}")));
            return;
        }

        let hour = s.summary_hour.unwrap_or(18);
        let ready = self.with_profile(|p| !p.today.summary_shown && p.today.active_minutes >= 30);
        if now.hour() >= hour && ready && !quiet_time {
            self.with_profile(|p| p.today.summary_shown = true);
            self.show_summary(false);
        }
    }

    pub(super) fn show_summary(&mut self, out_loud: bool) {
        let (name, today) = self.with_profile(|p| (p.name.clone(), p.today.clone()));
        let text = summary_text(&name, &today);
        if !self.mode.airborne() && self.mode != Mode::Hidden {
            self.set_mode(Mode::Impressed, 3.0);
        }
        self.answer(text, "summary", out_loud);
    }

    // ---- Events ---------------------------------------------------------------------------

    pub(super) fn handle_extra(&mut self, e: Event) {
        match e {
            Event::FocusToggle => {
                if self.x2.focus.is_some() {
                    self.focus_stop();
                } else {
                    self.focus_start();
                }
            }
            Event::Summon => self.summon(),
            Event::Screenshot => self.start_screenshot(),
            Event::ScreenshotSaved(_) => {
                if self.mode == Mode::Hidden {
                    self.unhide();
                }
                self.hold("photo", 10.0);
                if !self.mode.airborne() {
                    self.set_mode(Mode::Impressed, 3.0);
                }
                self.sfx("shutter");
                self.answer(
                    "Got it! The screenshot is in the Keeper. Open it there to save or copy it."
                        .into(),
                    "say",
                    false,
                );
                let _ = self.app.emit("keeper-changed", ());
            }
            Event::GitCommit(repo, subject) => {
                let levelled = self.with_profile(|p| {
                    p.today.commits += 1;
                    p.add_xp(3)
                });
                if self.free() {
                    self.hearts += 1;
                    self.set_mode(Mode::Happy, 2.5);
                    self.sfx("pop");
                    let subject: String = subject.chars().take(60).collect();
                    let line = self.dice.pick(&[
                        "Ship it!",
                        "Beautiful.",
                        "Another one for the history books.",
                        "I'd have written the same thing.",
                    ]);
                    if !self.focus_working() {
                        self.say_text(format!("New commit in {repo}: \"{subject}\". {line}"));
                    }
                }
                self.after_xp(levelled);
            }
            Event::GitDirty(repo, n) => {
                if self.free() && !self.focus_working() {
                    self.set_mode(Mode::Impressed, 2.5);
                    self.say_text(format!(
                        "{n} uncommitted change{} in {repo} for over an hour. Commit before something explodes?",
                        if n == 1 { "" } else { "s" }
                    ));
                }
            }
            Event::Voice(cmd) => self.voice_command(cmd),
            Event::AskWeather => self.weather_answer(false),
            Event::ShowSummary => self.show_summary(false),
            Event::Dance => self.dance(),
            _ => {}
        }
    }

    fn dance(&mut self) {
        if self.mode == Mode::Hidden {
            self.unhide();
        }
        if !self.mode.airborne() {
            self.x2.dance_until = Some(Instant::now() + Duration::from_secs(10));
            self.set_mode(Mode::Dance, 10.0);
            self.sfx("sparkle");
        }
    }

    fn summon(&mut self) {
        let Some((cx, cy)) = self.cursor else { return };
        if self.mode == Mode::Hidden {
            self.hide_until = None;
            let _ = self.win.show();
        }
        self.grab = None;
        self.climb = None;
        self.surface = Surface::Taskbar;
        self.refresh_area((cx, cy));
        let (lo, hi) = self.area_bounds();
        self.x = cx.clamp(lo, hi) - self.ww / 2.0;
        self.y = (cy - self.wh * 0.7).min(self.taskbar_ground());
        self.placed = (i32::MIN, i32::MIN);
        self.place_window();
        let snap = self.snapshot();
        self.stay_visible_while = Some(self.fullscreen_here(&snap));
        self.fall(0.0, -380.0 * self.dpi);
        self.sfx("whoosh");
        let line = self.dice.pick(&[
            "You rang?",
            "At your service!",
            "Teleported. Slightly dizzy.",
            "I came as fast as my tiny wings could.",
        ]);
        self.bubble_for(line.to_string(), "say", 4.0);
        self.last_chat = Instant::now();
    }

    pub(super) fn start_screenshot(&mut self) {
        use tauri_plugin_opener::OpenerExt;
        if self
            .app
            .opener()
            .open_url("ms-screenclip:", None::<&str>)
            .is_err()
        {
            self.answer("I couldn't open the Windows snipping tool. Press Windows+Shift+S and I'll catch the picture.".into(), "say", false);
        } else {
            self.answer(
                "Snip away! I'll catch the picture and keep it in the Keeper.".into(),
                "say",
                false,
            );
        }
        crate::clip::catch_screenshot(self.shared.keeper_dir.clone(), self.shared.tx.clone());
    }

    fn voice_command(&mut self, cmd: Command) {
        if self.mode == Mode::Hidden {
            self.unhide();
        }
        self.sfx("chirp");
        match cmd {
            Command::FocusStart => {
                if self.x2.focus.is_none() {
                    self.focus_start();
                    self.speak("Focus timer started.");
                }
            }
            Command::FocusStop => {
                self.focus_stop();
                self.speak("Timer stopped.");
            }
            Command::OpenKeeper => {
                crate::open_den_from_anywhere(&self.app, "keeper");
                self.speak("Opening the Keeper.");
            }
            Command::Weather => self.weather_answer(true),
            Command::Meetings => {
                let s = self.settings();
                let meetings = self
                    .shared
                    .meetings
                    .lock()
                    .map(|m| m.clone())
                    .unwrap_or_default();
                let err = self
                    .shared
                    .calendar_error
                    .lock()
                    .map(|e| e.clone())
                    .unwrap_or_default();
                let text = meetings_text(
                    !s.calendar.trim().is_empty(),
                    &err,
                    &meetings,
                    now_secs() as i64,
                );
                self.answer(text, "say", true);
            }
            Command::Notifications => {
                let text = self.notifications_text();
                self.answer(text, "say", true);
            }
            Command::Sleep => {
                if self.mode != Mode::Sleep && !self.mode.airborne() {
                    self.sleep(SleepKind::TuckedIn, 3600.0);
                    self.speak("Good night.");
                }
            }
            Command::Wake => {
                if self.mode == Mode::Sleep {
                    self.set_mode(Mode::Wake, 2.2);
                }
                self.answer("I'm up! I'm up.".into(), "say", true);
            }
            Command::Dance => self.dance(),
            Command::ComeHere => self.summon(),
            Command::Screenshot => self.start_screenshot(),
            Command::Summary => self.show_summary(true),
            Command::Stats => {
                let snap = self.snapshot();
                self.speak(&format!(
                    "{} CPU at {:.0} percent, memory at {:.0} percent.",
                    sensors::verdict(&snap),
                    snap.cpu,
                    snap.ram_percent()
                ));
                self.show_stats(10.0);
            }
        }
    }

    /// Windows only lets packaged Store apps read notifications, so Anton says
    /// so and lists what it is holding for you instead.
    fn notifications_text(&self) -> String {
        let now = now_secs();
        let keeper = Keeper::new(self.shared.keeper_dir.clone());
        let soon = keeper.upcoming(now, 24 * 3600);
        let meetings = self
            .shared
            .meetings
            .lock()
            .map(|m| m.clone())
            .unwrap_or_default();
        let next_meeting = meetings
            .iter()
            .find(|m| m.start >= now as i64 - 60 && m.start <= now as i64 + 12 * 3600);
        let mut parts = Vec::new();
        if !soon.is_empty() {
            parts.push(format!(
                "{} reminder{} coming up, the next is \"{}\"",
                soon.len(),
                if soon.len() == 1 { "" } else { "s" },
                soon[0].title
            ));
        }
        if let Some(m) = next_meeting {
            let mins = (m.start - now as i64).max(0) / 60;
            parts.push(format!("{} in {} minutes", m.title, mins));
        }
        let mine = if parts.is_empty() {
            "Nothing from me either: no reminders due and no meetings soon.".to_string()
        } else {
            format!("Here's what I'm holding: {}.", parts.join(", and "))
        };
        format!("I can't read your Windows notifications. Windows only lets Store-packaged apps do that. {mine}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_reads_well() {
        let t = Today {
            active_minutes: 320,
            focus_sessions: 2,
            focus_minutes: 50,
            best_wpm: 82.4,
            builds_passed: 1,
            commits: 3,
            ..Default::default()
        };
        let s = summary_text("Anton", &t);
        assert!(s.starts_with("Anton's day report\n5h 20m at the keyboard, 2 focus sessions (50 min), best typing speed 82 wpm, 1 build passed, 0 failed, 3 commits."));
    }

    #[test]
    fn meetings_sentence() {
        let now = Local::now().timestamp();
        let m = vec![Meeting {
            start: now + 25 * 60 + 5,
            title: "Standup".into(),
        }];
        let s = meetings_text(true, "", &m, now);
        assert!(s.starts_with("Next up: Standup"), "{s}");
        assert!(meetings_text(false, "", &[], now).starts_with("You haven't added a calendar"));
        assert!(meetings_text(true, "", &[], now).starts_with("Nothing on your calendar"));
    }
}
