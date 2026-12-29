//! Seasonal outfits from src/assets/seasons.json.

use chrono::{Duration, NaiveDate};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Season {
    pub name: String,
    pub accessory: String,
    pub greeting: String,
    #[serde(default)]
    every: Option<[String; 2]>,
    #[serde(default)]
    dates: Vec<String>,
}

#[derive(Deserialize)]
struct File {
    seasons: Vec<Season>,
}

const DATA: &str = include_str!("../../src/assets/seasons.json");

fn md(s: &str) -> Option<(u32, u32)> {
    let (m, d) = s.split_once('-')?;
    Some((m.parse().ok()?, d.parse().ok()?))
}

/// The season for a day, if any.
pub fn for_day(day: NaiveDate) -> Option<Season> {
    let file: File = serde_json::from_str(DATA).ok()?;
    let today = (chrono::Datelike::month(&day), chrono::Datelike::day(&day));
    file.seasons.into_iter().find(|s| {
        if let Some([from, to]) = &s.every {
            if let (Some(a), Some(b)) = (md(from), md(to)) {
                let inside = if a <= b {
                    today >= a && today <= b
                } else {
                    today >= a || today <= b
                };
                if inside {
                    return true;
                }
            }
        }
        s.dates
            .iter()
            .filter_map(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .any(|d| (day - d).num_days().abs() <= Duration::days(1).num_days())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_seasons() {
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        assert_eq!(for_day(d("2026-12-31")).unwrap().accessory, "partyhat");
        assert_eq!(for_day(d("2027-01-01")).unwrap().accessory, "partyhat");
        assert_eq!(for_day(d("2027-10-30")).unwrap().name, "Diwali");
        assert!(for_day(d("2027-06-15")).is_none());
    }
}
