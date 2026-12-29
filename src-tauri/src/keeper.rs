//! The Keeper: notes and files kept on this PC, each with an optional
//! reminder that Anton delivers. Stored in Anton's own folder, never uploaded.

use crate::personality::now_secs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub note: String,
    pub files: Vec<String>,
    pub created: u64,
    pub updated: u64,
    /// When to remind you, Unix seconds.
    pub remind_at: Option<u64>,
    pub reminded: bool,
    /// "note" or "screenshot".
    pub kind: String,
    pub pinned: bool,
}

pub struct Keeper {
    pub dir: PathBuf,
}

impl Keeper {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(dir.join("files"));
        Keeper { dir }
    }

    fn index(&self) -> PathBuf {
        self.dir.join("items.json")
    }

    pub fn list(&self) -> Vec<Item> {
        let mut items: Vec<Item> = std::fs::read_to_string(self.index())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        items.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.updated.cmp(&a.updated)));
        items
    }

    fn write(&self, items: &[Item]) {
        if let Ok(json) = serde_json::to_string_pretty(items) {
            let tmp = self.index().with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(tmp, self.index());
            }
        }
    }

    pub fn new_id() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as u64)
            .unwrap_or(0);
        format!(
            "{}{:06}",
            now_secs(),
            (nanos / 1000 + COUNT.fetch_add(1, Ordering::Relaxed)) % 1_000_000
        )
    }

    /// Adds or updates an item. A changed reminder time is armed again.
    pub fn save(&self, mut item: Item) -> Item {
        let mut items = self.list();
        item.updated = now_secs();
        if item.id.is_empty() {
            item.id = Self::new_id();
            item.created = item.updated;
        }
        if item.kind.is_empty() {
            item.kind = "note".into();
        }
        if let Some(old) = items.iter_mut().find(|i| i.id == item.id) {
            // The window may hold an older copy: only a new reminder time re-arms it.
            item.reminded = if old.remind_at != item.remind_at {
                false
            } else {
                old.reminded
            };
            item.files = old.files.clone();
            item.created = old.created;
            *old = item.clone();
        } else {
            items.push(item.clone());
        }
        self.write(&items);
        item
    }

    pub fn delete(&self, id: &str) {
        let items: Vec<Item> = self.list().into_iter().filter(|i| i.id != id).collect();
        self.write(&items);
        let dir = self.dir.join("files").join(safe(id));
        if dir.starts_with(self.dir.join("files")) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    /// Copies files into the item. The originals are left where they were.
    pub fn add_files(&self, id: &str, paths: &[String]) -> Result<Item, String> {
        let mut items = self.list();
        let item = items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or("That item is gone")?;
        let dir = self.dir.join("files").join(safe(id));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        for p in paths {
            let src = Path::new(p);
            if !src.is_file() {
                continue;
            }
            let name = src
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "file".into());
            let mut target = name.clone();
            let mut n = 2;
            while dir.join(&target).exists() {
                target = format!("{n} {name}");
                n += 1;
            }
            std::fs::copy(src, dir.join(&target)).map_err(|e| e.to_string())?;
            item.files.push(target);
        }
        item.updated = now_secs();
        let out = item.clone();
        self.write(&items);
        Ok(out)
    }

    pub fn remove_file(&self, id: &str, name: &str) {
        let mut items = self.list();
        if let Some(item) = items.iter_mut().find(|i| i.id == id) {
            item.files.retain(|f| f != name);
            let _ = std::fs::remove_file(self.file_path(id, name));
        }
        self.write(&items);
    }

    pub fn file_path(&self, id: &str, name: &str) -> PathBuf {
        self.dir.join("files").join(safe(id)).join(safe(name))
    }

    /// Items whose reminder time has come, marked as reminded.
    pub fn take_due(&self, now: u64) -> Vec<Item> {
        let mut items = self.list();
        let mut due = Vec::new();
        for i in items.iter_mut() {
            if let Some(at) = i.remind_at {
                if !i.reminded && at <= now {
                    i.reminded = true;
                    due.push(i.clone());
                }
            }
        }
        if !due.is_empty() {
            self.write(&items);
        }
        due
    }

    /// Reminders still to come today and overdue ones.
    pub fn upcoming(&self, now: u64, within: u64) -> Vec<Item> {
        self.list()
            .into_iter()
            .filter(|i| {
                i.remind_at
                    .map_or(false, |t| !i.reminded && t <= now + within)
            })
            .collect()
    }
}

/// Keeps a file or folder name to one plain path segment.
fn safe(s: &str) -> String {
    let name: String = s
        .chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    let name = name.trim_matches('.').trim().to_string();
    if name.is_empty() {
        "_".into()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let dir = std::env::temp_dir().join(format!("keeper-test-{}", std::process::id()));
        let k = Keeper::new(dir.clone());
        let item = k.save(Item {
            title: "Pay rent".into(),
            remind_at: Some(10),
            ..Default::default()
        });
        assert_eq!(k.list().len(), 1);
        let f = dir.join("hello.txt");
        std::fs::write(&f, "hi").unwrap();
        let with = k
            .add_files(&item.id, &[f.to_string_lossy().to_string()])
            .unwrap();
        assert_eq!(with.files, vec!["hello.txt"]);
        assert!(k.file_path(&item.id, "hello.txt").exists());
        assert_eq!(k.take_due(20).len(), 1);
        assert_eq!(k.take_due(30).len(), 0);
        k.delete(&item.id);
        assert!(k.list().is_empty());
        assert_eq!(safe("../x"), "x");
        let _ = std::fs::remove_dir_all(dir);
    }
}
