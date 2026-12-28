//! What Lint can sense about the computer. All of it is coarse: how busy the
//! CPU is, how long since the last keyboard or mouse input (not what it was),
//! whether a full-screen app is showing, and whether a compiler is running
//! (process names only, never their arguments or windows).

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    /// Smoothed total CPU use, 0 to 100.
    pub cpu: f32,
    /// Seconds since the user last touched the keyboard or mouse.
    pub idle_secs: u64,
    /// A full-screen game, video or presentation is showing.
    pub fullscreen: bool,
    /// A compiler or build tool is running right now.
    pub building: bool,
}

/// Process names that mean "something is being compiled".
const BUILD_TOOLS: &[&str] = &[
    "rustc",
    "cl",
    "msbuild",
    "javac",
    "gcc",
    "g++",
    "clang",
    "clang++",
    "cc1",
    "cc1plus",
    "ninja",
    "make",
    "mingw32-make",
    "cmake",
    "zig",
    "swiftc",
    "ghc",
    "csc",
    "tsc",
    "esbuild",
    "gradle",
    "kotlinc",
];

fn is_build_tool(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let n = n.strip_suffix(".exe").unwrap_or(&n);
    BUILD_TOOLS.contains(&n)
}

pub fn start() -> Arc<Mutex<Snapshot>> {
    let shared = Arc::new(Mutex::new(Snapshot::default()));
    let out = shared.clone();
    thread::spawn(move || {
        let mut sys = System::new();
        let mut cpu = 0.0f32;
        let mut tick: u64 = 0;
        let mut building = false;
        loop {
            sys.refresh_cpu_usage();
            let now = sys.global_cpu_usage();
            cpu = if tick == 0 {
                now
            } else {
                cpu * 0.7 + now * 0.3
            };
            // Scanning processes is the most expensive thing Lint does, so only every 10 s.
            if tick % 5 == 0 {
                sys.refresh_processes_specifics(
                    ProcessesToUpdate::All,
                    true,
                    ProcessRefreshKind::nothing(),
                );
                building = sys
                    .processes()
                    .values()
                    .any(|p| is_build_tool(&p.name().to_string_lossy()));
            }
            let snap = Snapshot {
                cpu,
                idle_secs: platform::idle_secs(),
                fullscreen: platform::fullscreen_app_showing(),
                building,
            };
            if let Ok(mut s) = shared.lock() {
                *s = snap;
            }
            tick += 1;
            thread::sleep(Duration::from_secs(2));
        }
    });
    out
}

#[cfg(windows)]
pub mod platform {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON,
    };
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE,
        QUNS_RUNNING_D3D_FULL_SCREEN,
    };

    pub fn idle_secs() -> u64 {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        // SAFETY: `info` is a valid, correctly sized LASTINPUTINFO.
        unsafe {
            if GetLastInputInfo(&mut info) != 0 {
                (GetTickCount().wrapping_sub(info.dwTime) / 1000) as u64
            } else {
                0
            }
        }
    }

    pub fn fullscreen_app_showing() -> bool {
        let mut state = 0;
        // SAFETY: we pass a valid pointer to a QUERY_USER_NOTIFICATION_STATE.
        unsafe {
            SHQueryUserNotificationState(&mut state) == 0
                && matches!(
                    state,
                    QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
                )
        }
    }

    /// `Some(true)` while the left mouse button is held down anywhere.
    pub fn left_button_down() -> Option<bool> {
        // SAFETY: plain query with a valid virtual-key code.
        let state = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) };
        Some((state as u16 & 0x8000) != 0)
    }
}

#[cfg(not(windows))]
pub mod platform {
    pub fn idle_secs() -> u64 {
        0
    }
    pub fn fullscreen_app_showing() -> bool {
        false
    }
    pub fn left_button_down() -> Option<bool> {
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn spots_compilers() {
        assert!(super::is_build_tool("rustc.exe"));
        assert!(super::is_build_tool("MSBuild.exe"));
        assert!(!super::is_build_tool("chrome.exe"));
    }
}
