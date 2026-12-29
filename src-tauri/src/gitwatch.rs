//! Watches git repositories you pick. Runs `git` read-only every minute:
//! the current commit and how many files have uncommitted changes.

use crate::personality::Profile;
use crate::Event;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn git(repo: &str, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo).args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flashing up
    }
    let out = cmd.output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn repo_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

/// Is `git` installed and is `path` a repository?
pub fn check(path: &str) -> Result<String, String> {
    if git(".", &["--version"]).is_none() {
        return Err("Git isn't installed, or isn't on the PATH".into());
    }
    git(path, &["rev-parse", "--show-toplevel"])
        .ok_or_else(|| "That folder isn't a git repository".into())
}

#[derive(Default)]
struct Seen {
    head: String,
    dirty_since: Option<Instant>,
    last_nudge: Option<Instant>,
}

pub fn start(profile: Arc<Mutex<Profile>>, tx: Sender<Event>) {
    std::thread::spawn(move || {
        let mut seen: HashMap<String, Seen> = HashMap::new();
        loop {
            let repos = profile
                .lock()
                .map(|p| p.settings.git_repos.clone())
                .unwrap_or_default();
            for repo in &repos {
                let Some(head) = git(repo, &["rev-parse", "HEAD"]) else {
                    continue;
                };
                let dirty = git(repo, &["status", "--porcelain"])
                    .map(|s| s.lines().count())
                    .unwrap_or(0);
                let entry = seen.entry(repo.clone()).or_default();
                if !entry.head.is_empty() && entry.head != head {
                    let subject = git(repo, &["log", "-1", "--format=%s"]).unwrap_or_default();
                    let _ = tx.send(Event::GitCommit(repo_name(repo), subject));
                }
                entry.head = head;
                if dirty == 0 {
                    entry.dirty_since = None;
                } else {
                    let since = *entry.dirty_since.get_or_insert_with(Instant::now);
                    let quiet_long_enough = entry
                        .last_nudge
                        .map_or(true, |t| t.elapsed() > Duration::from_secs(2 * 3600));
                    if since.elapsed() > Duration::from_secs(60 * 60) && quiet_long_enough {
                        entry.last_nudge = Some(Instant::now());
                        let _ = tx.send(Event::GitDirty(repo_name(repo), dirty as u32));
                    }
                }
            }
            seen.retain(|k, _| repos.contains(k));
            std::thread::sleep(Duration::from_secs(60));
        }
    });
}
