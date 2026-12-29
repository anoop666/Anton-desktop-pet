//! Weather from Open-Meteo (free, no account, no key). Only runs once you type
//! a city in settings: the city name goes to Open-Meteo's geocoding service
//! once, then only its coordinates are sent, every 30 minutes.

use crate::personality::Profile;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static REFRESH: AtomicBool = AtomicBool::new(true);

pub fn refresh_soon() {
    REFRESH.store(true, Ordering::Relaxed);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Sky {
    Clear,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}

#[derive(Clone, Debug, Serialize)]
pub struct Weather {
    pub place: String,
    pub temp: f32,
    pub feels: f32,
    pub code: u32,
    pub wind: f32,
    pub is_day: bool,
    pub sky: Sky,
    pub words: &'static str,
}

pub fn sky(code: u32) -> Sky {
    match code {
        0 | 1 => Sky::Clear,
        2 | 3 => Sky::Cloudy,
        45 | 48 => Sky::Fog,
        51..=67 | 80..=82 => Sky::Rain,
        71..=77 | 85 | 86 => Sky::Snow,
        95..=99 => Sky::Storm,
        _ => Sky::Cloudy,
    }
}

pub fn words(code: u32, is_day: bool) -> &'static str {
    match code {
        0 => {
            if is_day {
                "sunny"
            } else {
                "clear"
            }
        }
        1 => "mostly clear",
        2 => "partly cloudy",
        3 => "cloudy",
        45 | 48 => "foggy",
        51..=57 => "drizzly",
        61..=67 => "rainy",
        71..=77 => "snowy",
        80..=82 => "showery",
        85 | 86 => "snow showers",
        95..=99 => "stormy",
        _ => "hard to describe",
    }
}

impl Weather {
    /// "32 degrees and sunny in Dubai".
    pub fn sentence(&self) -> String {
        let mut s = format!(
            "{:.0} degrees and {} in {}",
            self.temp, self.words, self.place
        );
        if (self.feels - self.temp).abs() >= 3.0 {
            s.push_str(&format!(", feels like {:.0}", self.feels));
        }
        if self.wind >= 30.0 {
            s.push_str(&format!(", with {:.0} km/h wind", self.wind));
        }
        s
    }
    pub fn cold(&self) -> bool {
        self.feels < 10.0
    }
    pub fn hot(&self) -> bool {
        self.feels > 32.0
    }
    pub fn windy(&self) -> bool {
        self.wind >= 30.0
    }
    pub fn wet(&self) -> bool {
        matches!(self.sky, Sky::Rain | Sky::Storm)
    }
}

#[derive(Deserialize)]
struct GeoResults {
    results: Option<Vec<GeoPlace>>,
}
#[derive(Deserialize)]
struct GeoPlace {
    name: String,
    latitude: f64,
    longitude: f64,
    country: Option<String>,
}
#[derive(Deserialize)]
struct Forecast {
    current: Current,
}
#[derive(Deserialize)]
struct Current {
    temperature_2m: f32,
    apparent_temperature: f32,
    weather_code: u32,
    wind_speed_10m: f32,
    is_day: u8,
}

fn geocode(city: &str) -> Result<(f64, f64, String), String> {
    let r: GeoResults = ureq::get("https://geocoding-api.open-meteo.com/v1/search")
        .query("name", city)
        .query("count", "1")
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())?;
    let p = r
        .results
        .and_then(|v| v.into_iter().next())
        .ok_or("city not found")?;
    let place = match p.country {
        Some(c) if !c.is_empty() => format!("{}, {}", p.name, c),
        _ => p.name,
    };
    Ok((p.latitude, p.longitude, place))
}

fn fetch(lat: f64, lon: f64, place: &str) -> Result<Weather, String> {
    let f: Forecast = ureq::get("https://api.open-meteo.com/v1/forecast")
        .query("latitude", &format!("{lat:.4}"))
        .query("longitude", &format!("{lon:.4}"))
        .query(
            "current",
            "temperature_2m,apparent_temperature,weather_code,wind_speed_10m,is_day",
        )
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())?;
    let c = f.current;
    let short = place.split(',').next().unwrap_or(place).trim().to_string();
    Ok(Weather {
        place: short,
        temp: c.temperature_2m,
        feels: c.apparent_temperature,
        code: c.weather_code,
        wind: c.wind_speed_10m,
        is_day: c.is_day == 1,
        sky: sky(c.weather_code),
        words: words(c.weather_code, c.is_day == 1),
    })
}

pub fn start(
    profile: Arc<Mutex<Profile>>,
    save_path: PathBuf,
    out: Arc<Mutex<Option<Weather>>>,
    error: Arc<Mutex<String>>,
) {
    std::thread::spawn(move || {
        let mut last = Instant::now() - Duration::from_secs(3600);
        loop {
            let due = REFRESH.swap(false, Ordering::Relaxed)
                || last.elapsed() > Duration::from_secs(30 * 60);
            if due {
                last = Instant::now();
                let s = profile
                    .lock()
                    .map(|p| p.settings.clone())
                    .unwrap_or_default();
                let city = s.weather_city.trim().to_string();
                if city.is_empty() {
                    *out.lock().unwrap() = None;
                    *error.lock().unwrap() = String::new();
                } else {
                    let known = s.weather_lat.zip(s.weather_lon).filter(|_| {
                        s.weather_place
                            .to_lowercase()
                            .starts_with(&city.to_lowercase())
                    });
                    let place = match known {
                        Some((lat, lon)) => Ok((lat, lon, s.weather_place.clone())),
                        None => geocode(&city).inspect(|(lat, lon, place)| {
                            if let Ok(mut p) = profile.lock() {
                                p.settings.weather_lat = Some(*lat);
                                p.settings.weather_lon = Some(*lon);
                                p.settings.weather_place = place.clone();
                                p.save(&save_path);
                            }
                        }),
                    };
                    match place.and_then(|(lat, lon, place)| fetch(lat, lon, &place)) {
                        Ok(w) => {
                            *out.lock().unwrap() = Some(w);
                            *error.lock().unwrap() = String::new();
                        }
                        Err(e) => *error.lock().unwrap() = e,
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(3));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sentences() {
        let w = Weather {
            place: "Dubai".into(),
            temp: 32.4,
            feels: 36.0,
            code: 0,
            wind: 12.0,
            is_day: true,
            sky: sky(0),
            words: words(0, true),
        };
        assert_eq!(w.sentence(), "32 degrees and sunny in Dubai, feels like 36");
        assert!(w.hot() && !w.wet());
        assert_eq!(sky(63), Sky::Rain);
    }
}
