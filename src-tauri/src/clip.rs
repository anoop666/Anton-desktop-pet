//! Clipboard history (off until you turn it on) and the screenshot helper.
//! Clipboard history lives in memory only and is gone when Anton quits.
//! Anything that looks like a password is skipped.

use crate::keeper::{Item, Keeper};
use crate::Event;
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static ENABLED: AtomicBool = AtomicBool::new(false);
const MAX: usize = 30;

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

#[derive(Clone, Debug, Serialize)]
pub struct Clip {
    pub text: String,
    pub at: u64,
}

pub type History = Arc<Mutex<VecDeque<Clip>>>;

/// A single "word" of 8 to 64 characters mixing letters, digits and symbols
/// is probably a password or a key, so it isn't kept.
pub fn looks_secret(text: &str) -> bool {
    let t = text.trim();
    if t.contains(char::is_whitespace) || t.len() < 8 || t.len() > 64 {
        return false;
    }
    let lower = t.chars().any(|c| c.is_ascii_lowercase());
    let upper = t.chars().any(|c| c.is_ascii_uppercase());
    let digit = t.chars().any(|c| c.is_ascii_digit());
    let symbol = t.chars().any(|c| !c.is_alphanumeric());
    let looks_like_link = t.starts_with("http") || t.contains('@') && t.contains('.');
    !looks_like_link && [lower, upper, digit, symbol].iter().filter(|b| **b).count() >= 3
}

pub fn start(history: History) {
    std::thread::spawn(move || {
        let mut last = String::new();
        loop {
            std::thread::sleep(Duration::from_millis(900));
            if !ENABLED.load(Ordering::Relaxed) {
                continue;
            }
            let Ok(mut cb) = arboard::Clipboard::new() else {
                continue;
            };
            let Ok(text) = cb.get_text() else { continue };
            if text == last || text.trim().is_empty() {
                continue;
            }
            last = text.clone();
            if looks_secret(&text) || text.len() > 20_000 {
                continue;
            }
            if let Ok(mut h) = history.lock() {
                h.retain(|c| c.text != text);
                h.push_front(Clip {
                    text,
                    at: crate::personality::now_secs(),
                });
                h.truncate(MAX);
            }
        }
    });
}

pub fn copy(text: &str) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut c| c.set_text(text.to_string()))
        .map_err(|e| e.to_string())
}

fn image_fingerprint(img: &arboard::ImageData) -> (usize, usize, u64) {
    let bytes = &img.bytes;
    let step = (bytes.len() / 512).max(1);
    let sum = bytes
        .iter()
        .step_by(step)
        .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(*b as u64));
    (img.width, img.height, sum)
}

/// After the Windows snipping tool opens, waits up to two minutes for a new
/// picture on the clipboard and keeps it in the Keeper.
pub fn catch_screenshot(keeper_dir: std::path::PathBuf, tx: Sender<Event>) {
    std::thread::spawn(move || {
        let before = arboard::Clipboard::new()
            .ok()
            .and_then(|mut c| c.get_image().ok())
            .map(|i| image_fingerprint(&i));
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(120) {
            std::thread::sleep(Duration::from_millis(700));
            let Some(img) = arboard::Clipboard::new()
                .ok()
                .and_then(|mut c| c.get_image().ok())
            else {
                continue;
            };
            if Some(image_fingerprint(&img)) == before {
                continue;
            }
            let keeper = Keeper::new(keeper_dir.clone());
            let stamp = chrono::Local::now();
            let item = keeper.save(Item {
                title: format!("Screenshot, {}", stamp.format("%d %b %H:%M")),
                kind: "screenshot".into(),
                ..Default::default()
            });
            let tmp = std::env::temp_dir().join(format!("anton-shot-{}.png", item.id));
            if write_png(&tmp, &img).is_ok() {
                let _ = keeper.add_files(&item.id, &[tmp.to_string_lossy().to_string()]);
                let _ = std::fs::remove_file(&tmp);
                let _ = tx.send(Event::ScreenshotSaved(item.id));
            } else {
                keeper.delete(&item.id);
            }
            return;
        }
    });
}

fn write_png(path: &std::path::Path, img: &arboard::ImageData) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(
        std::io::BufWriter::new(file),
        img.width as u32,
        img.height as u32,
    );
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(&img.bytes).map_err(|e| e.to_string())
}

/// Puts a PNG file on the clipboard as a picture.
pub fn copy_png(path: &std::path::Path) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => px
            .chunks(2)
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
        _ => return Err("That picture's format can't be copied".into()),
    };
    let img = arboard::ImageData {
        width: info.width as usize,
        height: info.height as usize,
        bytes: rgba.into(),
    };
    arboard::Clipboard::new()
        .and_then(|mut c| c.set_image(img))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn spots_passwords() {
        assert!(super::looks_secret("Hunter2!xyz"));
        assert!(!super::looks_secret("hello world"));
        assert!(!super::looks_secret("https://example.com/a1B?x=2"));
        assert!(!super::looks_secret("short"));
    }
}
