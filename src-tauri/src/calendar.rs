//! Upcoming meetings from a calendar you add yourself: a calendar link
//! (an .ics or webcal address, like Google or Outlook's "secret address")
//! or an .ics file on this PC. No account, no sign-in.

use crate::personality::Profile;
use chrono::{
    DateTime, Datelike, Duration as CDuration, Local, NaiveDate, NaiveDateTime, TimeZone, Utc,
    Weekday,
};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static REFRESH: AtomicBool = AtomicBool::new(true);

pub fn refresh_soon() {
    REFRESH.store(true, Ordering::Relaxed);
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Meeting {
    /// Start time, Unix seconds.
    pub start: i64,
    pub title: String,
}

fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if (line.starts_with(' ') || line.starts_with('\t')) && !out.is_empty() {
            out.last_mut().unwrap().push_str(&line[1..]);
        } else {
            out.push(line.to_string());
        }
    }
    out
}

/// Parses DTSTART-style values. Times without "Z" are read as local time.
fn parse_time(value: &str) -> Option<(DateTime<Local>, bool)> {
    let v = value.trim();
    if v.len() == 8 {
        let d = NaiveDate::parse_from_str(v, "%Y%m%d").ok()?;
        return Some((
            Local
                .from_local_datetime(&d.and_hms_opt(0, 0, 0)?)
                .earliest()?,
            true,
        ));
    }
    if let Some(utc) = v.strip_suffix('Z') {
        let n = NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S").ok()?;
        return Some((Utc.from_utc_datetime(&n).with_timezone(&Local), false));
    }
    let n = NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S").ok()?;
    Some((Local.from_local_datetime(&n).earliest()?, false))
}

fn weekday(code: &str) -> Option<Weekday> {
    Some(
        match code.trim_start_matches(|c: char| c == '+' || c == '-' || c.is_ascii_digit()) {
            "MO" => Weekday::Mon,
            "TU" => Weekday::Tue,
            "WE" => Weekday::Wed,
            "TH" => Weekday::Thu,
            "FR" => Weekday::Fri,
            "SA" => Weekday::Sat,
            "SU" => Weekday::Sun,
            _ => return None,
        },
    )
}

/// Meetings starting between now and `days` from now, soonest first.
/// Supports one-off events and simple daily or weekly repeats.
pub fn parse(text: &str, now: DateTime<Local>, days: i64) -> Vec<Meeting> {
    let horizon = now + CDuration::days(days);
    let mut out = Vec::new();
    let lines = unfold(text);
    let mut i = 0;
    while i < lines.len() {
        if lines[i] != "BEGIN:VEVENT" {
            i += 1;
            continue;
        }
        let (mut start, mut summary, mut rrule, mut exdates, mut cancelled) =
            (None, String::new(), None, Vec::new(), false);
        i += 1;
        while i < lines.len() && lines[i] != "END:VEVENT" {
            let line = &lines[i];
            if let Some((key, value)) = line.split_once(':') {
                let name = key.split(';').next().unwrap_or(key);
                match name {
                    "DTSTART" => start = parse_time(value),
                    "SUMMARY" => {
                        summary = value
                            .replace("\\,", ",")
                            .replace("\\;", ";")
                            .replace("\\n", " ")
                    }
                    "RRULE" => rrule = Some(value.to_string()),
                    "EXDATE" => {
                        exdates.extend(value.split(',').filter_map(|v| parse_time(v).map(|t| t.0)))
                    }
                    "STATUS" => cancelled = value.eq_ignore_ascii_case("CANCELLED"),
                    _ => {}
                }
            }
            i += 1;
        }
        let Some((first, all_day)) = start else {
            continue;
        };
        if all_day || cancelled {
            continue;
        }
        let title = if summary.is_empty() {
            "A meeting".to_string()
        } else {
            summary
        };
        let mut push = |t: DateTime<Local>| {
            if t >= now && t <= horizon && !exdates.contains(&t) {
                out.push(Meeting {
                    start: t.timestamp(),
                    title: title.clone(),
                });
            }
        };
        match rrule {
            None => push(first),
            Some(rule) => {
                let mut freq = "";
                let mut interval = 1i64;
                let mut until: Option<DateTime<Local>> = None;
                let mut count: Option<u32> = None;
                let mut byday: Vec<Weekday> = Vec::new();
                for part in rule.split(';') {
                    match part.split_once('=') {
                        Some(("FREQ", v)) => {
                            freq = if v == "DAILY" {
                                "D"
                            } else if v == "WEEKLY" {
                                "W"
                            } else {
                                ""
                            }
                        }
                        Some(("INTERVAL", v)) => interval = v.parse().unwrap_or(1).max(1),
                        Some(("UNTIL", v)) => until = parse_time(v).map(|t| t.0),
                        Some(("COUNT", v)) => count = v.parse().ok(),
                        Some(("BYDAY", v)) => byday = v.split(',').filter_map(weekday).collect(),
                        _ => {}
                    }
                }
                if freq.is_empty() {
                    push(first);
                    continue;
                }
                if byday.is_empty() {
                    byday.push(first.weekday());
                }
                let mut n = 0u32;
                let mut day = first;
                let week0 = first.date_naive().iso_week().week() as i64 + first.year() as i64 * 53;
                while day <= horizon {
                    if until.map_or(false, |u| day > u) || count.map_or(false, |c| n >= c) {
                        break;
                    }
                    let days_since = (day.date_naive() - first.date_naive()).num_days();
                    let ok = if freq == "D" {
                        days_since % interval == 0
                    } else {
                        let week =
                            day.date_naive().iso_week().week() as i64 + day.year() as i64 * 53;
                        byday.contains(&day.weekday()) && (week - week0) % interval == 0
                    };
                    if ok {
                        n += 1;
                        push(day);
                    }
                    day = day + CDuration::days(1);
                }
            }
        }
    }
    out.sort_by_key(|m| m.start);
    out
}

fn load(source: &str) -> Result<String, String> {
    let s = source.trim();
    if s.starts_with("http://") || s.starts_with("https://") || s.starts_with("webcal://") {
        let url = s.replacen("webcal://", "https://", 1);
        crate::net::agent()
            .get(&url)
            .call()
            .map_err(|e| e.to_string())?
            .body_mut()
            .read_to_string()
            .map_err(|e| e.to_string())
    } else {
        std::fs::read_to_string(s).map_err(|e| e.to_string())
    }
}

pub fn start(
    profile: Arc<Mutex<Profile>>,
    out: Arc<Mutex<Vec<Meeting>>>,
    error: Arc<Mutex<String>>,
) {
    std::thread::spawn(move || {
        let mut last = Instant::now() - Duration::from_secs(3600);
        let mut text = String::new();
        loop {
            let source = profile
                .lock()
                .map(|p| p.settings.calendar.clone())
                .unwrap_or_default();
            if REFRESH.swap(false, Ordering::Relaxed)
                || last.elapsed() > Duration::from_secs(10 * 60)
            {
                last = Instant::now();
                if source.trim().is_empty() {
                    text.clear();
                    *error.lock().unwrap() = String::new();
                } else {
                    match load(&source) {
                        Ok(t) => {
                            text = t;
                            *error.lock().unwrap() = String::new();
                        }
                        Err(e) => *error.lock().unwrap() = e,
                    }
                }
            }
            // Re-read the times every 30 s from the copy we have, so "in 5 minutes" stays right.
            *out.lock().unwrap() = if text.is_empty() {
                Vec::new()
            } else {
                parse(&text, Local::now(), 7)
            };
            std::thread::sleep(Duration::from_secs(30));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_events() {
        let now = Local.with_ymd_and_hms(2027, 1, 4, 8, 0, 0).unwrap(); // a Monday
        let ics = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nDTSTART:20270104T093000\r\nSUMMARY:Stand-up\r\nRRULE:FREQ=WEEKLY;BYDAY=MO,WE\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20270105\r\nSUMMARY:Holiday\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20270104T140000\r\nSUMMARY:Design\r\n  review\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let m = parse(ics, now, 7);
        let titles: Vec<_> = m.iter().map(|m| m.title.as_str()).collect();
        assert_eq!(titles, vec!["Stand-up", "Design review", "Stand-up"]);
    }
}
