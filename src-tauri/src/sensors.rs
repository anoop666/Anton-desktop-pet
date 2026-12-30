//! What Anton can sense about the computer. All of it is coarse: how busy the
//! CPU, memory, disk and network are, the battery level, how long since the
//! last keyboard or mouse input (not what it was), whether a full-screen app
//! is showing, whether a compiler is running (process names only), and where
//! other windows' top edges are so Anton can climb onto them.

use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use sysinfo::{Disks, Networks, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Clone, Debug, Default, Serialize)]
pub struct Snapshot {
    /// Smoothed total CPU use, 0 to 100.
    pub cpu: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    /// Free and total space on the system drive (C: on Windows).
    pub disk_free: u64,
    pub disk_total: u64,
    /// Bytes per second, averaged over the last couple of seconds.
    pub net_down: u64,
    pub net_up: u64,
    /// Battery percentage and whether it's charging. None on a desktop PC.
    pub battery: Option<(u8, bool)>,
    pub uptime_secs: u64,
    /// Seconds since the user last touched the keyboard or mouse.
    #[serde(skip)]
    pub idle_secs: u64,
    /// A full-screen game, video or presentation is showing, and on which
    /// monitor: [left, top, right, bottom] in physical pixels. A rect that
    /// covers everything means "all monitors" (a presentation, a D3D game).
    #[serde(skip)]
    pub fullscreen: Option<[f64; 4]>,
    /// A compiler or build tool is running right now.
    #[serde(skip)]
    pub building: bool,
    /// Something has been playing through the speakers for a few seconds.
    pub audio_playing: bool,
    /// Typing speed over the last minute, in words per minute.
    pub wpm: f32,
    /// Key presses counted so far (just a number).
    pub keys_total: u64,
}

impl Snapshot {
    pub fn ram_percent(&self) -> f32 {
        if self.ram_total == 0 {
            0.0
        } else {
            self.ram_used as f32 * 100.0 / self.ram_total as f32
        }
    }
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

const TICK: Duration = Duration::from_secs(2);

pub fn start() -> Arc<Mutex<Snapshot>> {
    let shared = Arc::new(Mutex::new(Snapshot::default()));
    let out = shared.clone();
    thread::spawn(move || {
        let mut sys = System::new();
        let mut disks = Disks::new_with_refreshed_list();
        let mut nets = Networks::new_with_refreshed_list();
        let mut cpu = 0.0f32;
        let mut tick: u64 = 0;
        let mut building = false;
        let mut disk = (0u64, 0u64);
        let mut meter = crate::audio::Meter::new();
        let mut loud_ticks = 0u32;
        let mut key_log: std::collections::VecDeque<(std::time::Instant, u64)> =
            std::collections::VecDeque::new();
        loop {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            let now = sys.global_cpu_usage();
            cpu = if tick == 0 {
                now
            } else {
                cpu * 0.7 + now * 0.3
            };

            nets.refresh(true);
            let (down, up) = nets.list().values().fold((0u64, 0u64), |(d, u), n| {
                (d + n.received(), u + n.transmitted())
            });
            let secs = TICK.as_secs().max(1);

            // Scanning processes and disks is the most expensive thing Anton does, so not often.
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
            if tick % 15 == 0 {
                disks.refresh(true);
                let list = disks.list();
                let system = list
                    .iter()
                    .find(|d| {
                        let m = d.mount_point().to_string_lossy().to_ascii_uppercase();
                        m == "C:\\" || m == "/"
                    })
                    .or_else(|| list.first());
                if let Some(d) = system {
                    disk = (d.available_space(), d.total_space());
                }
            }

            // Listen to the output level a few times across the tick.
            let mut peak = 0.0f32;
            for _ in 0..4 {
                peak = peak.max(meter.peak());
                thread::sleep(TICK / 4);
            }
            loud_ticks = if peak > 0.02 {
                (loud_ticks + 1).min(10)
            } else {
                loud_ticks.saturating_sub(2)
            };

            let now_i = std::time::Instant::now();
            let keys = crate::typing::total();
            key_log.push_back((now_i, keys));
            while key_log
                .front()
                .map_or(false, |(t, _)| now_i.duration_since(*t).as_secs() > 60)
            {
                key_log.pop_front();
            }
            let wpm = match key_log.front() {
                Some((t, k)) if now_i.duration_since(*t).as_secs_f64() > 10.0 => {
                    crate::typing::wpm(keys - k, now_i.duration_since(*t).as_secs_f64())
                }
                _ => 0.0,
            };

            let snap = Snapshot {
                cpu,
                ram_used: sys.used_memory(),
                ram_total: sys.total_memory(),
                disk_free: disk.0,
                disk_total: disk.1,
                net_down: if tick == 0 { 0 } else { down / secs },
                net_up: if tick == 0 { 0 } else { up / secs },
                battery: platform::battery(),
                uptime_secs: System::uptime(),
                idle_secs: platform::idle_secs(),
                fullscreen: platform::fullscreen_app_showing(),
                building,
                audio_playing: loud_ticks >= 2,
                wpm,
                keys_total: keys,
            };
            if let Ok(mut s) = shared.lock() {
                *s = snap;
            }
            tick += 1;
        }
    });
    out
}

/// A window Anton could climb onto. Coordinates are physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    pub id: isize,
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

impl Ledge {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }
}

/// Is the point at (x, y) on `target`'s top edge hidden by a window above it?
/// `windows` is in z-order, top-most first.
pub fn covered(windows: &[Ledge], target: isize, x: f64, y: f64) -> bool {
    for w in windows {
        if w.id == target {
            return false;
        }
        if w.contains(x, y) {
            return true;
        }
    }
    true
}

#[cfg(windows)]
pub mod platform {
    /// Makes the window see-through again. Windows can drop the see-through
    /// effect when a window's style changes (Anton switches click-through on
    /// and off all the time), after the display or graphics driver resets, or
    /// when a menu pops up, and then the whole window shows black. This puts it
    /// back. It's cheap, so Anton calls it often.
    pub fn keep_transparent(hwnd: isize) {
        use windows_sys::Win32::Graphics::Dwm::{
            DwmEnableBlurBehindWindow, DwmExtendFrameIntoClientArea, DWM_BB_BLURREGION,
            DWM_BB_ENABLE, DWM_BLURBEHIND,
        };
        use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject};
        use windows_sys::Win32::UI::Controls::MARGINS;
        if hwnd == 0 {
            return;
        }
        // SAFETY: plain Win32 calls on our own window handle with a region we free.
        unsafe {
            let region = CreateRectRgn(0, 0, -1, -1);
            let bb = DWM_BLURBEHIND {
                dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
                fEnable: 1,
                hRgnBlur: region,
                fTransitionOnMaximized: 0,
            };
            DwmEnableBlurBehindWindow(hwnd as _, &bb);
            DeleteObject(region as _);
            // A "sheet of glass" over the whole window: a second way of saying the
            // same thing, which also holds when Windows' transparency effects are off.
            let glass = MARGINS {
                cxLeftWidth: -1,
                cxRightWidth: -1,
                cyTopHeight: -1,
                cyBottomHeight: -1,
            };
            DwmExtendFrameIntoClientArea(hwnd as _, &glass);
        }
    }

    use super::Ledge;
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Dwm::{
        DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
    };
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONULL,
    };
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON,
    };
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowTextLengthW,
        GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed, GWL_EXSTYLE,
        WS_EX_TOOLWINDOW,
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

    /// Is a game, video or presentation filling a screen?
    ///
    /// Windows' own "busy" state is not used on purpose: it is also reported
    /// while Do not disturb or Focus is on, which hid Anton for good.
    pub fn fullscreen_app_showing() -> Option<[f64; 4]> {
        let mut state = 0;
        // SAFETY: we pass a valid pointer to a QUERY_USER_NOTIFICATION_STATE.
        let everywhere = unsafe { SHQueryUserNotificationState(&mut state) } == 0
            && matches!(state, QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE);
        if everywhere {
            return Some([f64::MIN, f64::MIN, f64::MAX, f64::MAX]);
        }
        foreground_fills_its_monitor()
    }

    /// The monitor rect, if the window in front fills that whole monitor.
    fn foreground_fills_its_monitor() -> Option<[f64; 4]> {
        // SAFETY: read-only queries on the foreground window handle.
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() || !usable(hwnd) {
                return None;
            }
            let r = frame(hwnd)?;
            let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
            if mon.is_null() {
                return None;
            }
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(mon, &mut mi) == 0 {
                return None;
            }
            let m = mi.rcMonitor;
            let fills =
                r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom;
            fills.then_some([m.left as f64, m.top as f64, m.right as f64, m.bottom as f64])
        }
    }

    /// `Some(true)` while the left mouse button is held down anywhere.
    pub fn left_button_down() -> Option<bool> {
        // SAFETY: plain query with a valid virtual-key code.
        let state = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) };
        Some((state as u16 & 0x8000) != 0)
    }

    pub fn battery() -> Option<(u8, bool)> {
        let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        // SAFETY: `s` is a valid SYSTEM_POWER_STATUS to fill in.
        if unsafe { GetSystemPowerStatus(&mut s) } == 0 {
            return None;
        }
        // 128 means "no system battery"; 255 means "unknown".
        if s.BatteryFlag & 128 != 0 || s.BatteryLifePercent > 100 {
            return None;
        }
        Some((s.BatteryLifePercent, s.ACLineStatus == 1))
    }

    fn frame(hwnd: HWND) -> Option<RECT> {
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: valid out-pointer and size for DWMWA_EXTENDED_FRAME_BOUNDS.
        let hr = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS as u32,
                &mut r as *mut RECT as *mut _,
                std::mem::size_of::<RECT>() as u32,
            )
        };
        (hr == 0).then_some(r)
    }

    fn usable(hwnd: HWND) -> bool {
        // SAFETY: all calls are read-only queries on a window handle from EnumWindows.
        unsafe {
            if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
                return false;
            }
            if GetWindowTextLengthW(hwnd) == 0 {
                return false;
            }
            if (GetWindowLongW(hwnd, GWL_EXSTYLE) as u32) & WS_EX_TOOLWINDOW != 0 {
                return false;
            }
            let mut cloaked: u32 = 0;
            let hr = DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED as u32,
                &mut cloaked as *mut u32 as *mut _,
                4,
            );
            if hr == 0 && cloaked != 0 {
                return false;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == GetCurrentProcessId() {
                return false;
            }
            let mut class = [0u16; 64];
            let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
            let class = String::from_utf16_lossy(&class[..n.max(0) as usize]);
            !matches!(
                class.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
            )
        }
    }

    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: lparam is the &mut Vec we passed to EnumWindows below.
        let out = unsafe { &mut *(lparam as *mut Vec<Ledge>) };
        if usable(hwnd) {
            if let Some(r) = frame(hwnd) {
                if r.right - r.left > 80 && r.bottom - r.top > 60 {
                    out.push(Ledge {
                        id: hwnd as isize,
                        left: r.left as f64,
                        right: r.right as f64,
                        top: r.top as f64,
                        bottom: r.bottom as f64,
                    });
                }
            }
        }
        1
    }

    /// Normal app windows, top-most first.
    pub fn windows() -> Vec<Ledge> {
        let mut out: Vec<Ledge> = Vec::new();
        // SAFETY: the callback only touches `out` for the duration of this call.
        unsafe {
            EnumWindows(Some(collect), &mut out as *mut Vec<Ledge> as LPARAM);
        }
        out
    }

    /// Where a window is now, or None if it closed, minimised or went full screen.
    pub fn ledge(id: isize) -> Option<Ledge> {
        let hwnd = id as HWND;
        // SAFETY: IsWindow is safe to call with any value.
        if unsafe { IsWindow(hwnd) } == 0 || !usable(hwnd) {
            return None;
        }
        frame(hwnd).map(|r| Ledge {
            id,
            left: r.left as f64,
            right: r.right as f64,
            top: r.top as f64,
            bottom: r.bottom as f64,
        })
    }
}

#[cfg(not(windows))]
pub mod platform {
    pub fn keep_transparent(_hwnd: isize) {}

    use super::Ledge;
    pub fn idle_secs() -> u64 {
        0
    }
    pub fn fullscreen_app_showing() -> Option<[f64; 4]> {
        None
    }
    pub fn left_button_down() -> Option<bool> {
        None
    }
    pub fn battery() -> Option<(u8, bool)> {
        None
    }
    pub fn windows() -> Vec<Ledge> {
        Vec::new()
    }
    pub fn ledge(_id: isize) -> Option<Ledge> {
        None
    }
}

/// "1.2 GB", "340 KB" and so on.
pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{n} B")
    } else if v >= 100.0 {
        format!("{v:.0} {}", UNITS[i])
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}

/// The multi-line read-out Anton shows when you hover over it.
pub fn report(s: &Snapshot) -> String {
    let gb = |b: u64| b as f64 / (1024.0 * 1024.0 * 1024.0);
    let mut lines = vec![
        format!("CPU   {:>3.0}%", s.cpu),
        format!(
            "RAM   {:>3.0}%  {:.1}/{:.1} GB",
            s.ram_percent(),
            gb(s.ram_used),
            gb(s.ram_total)
        ),
    ];
    if s.disk_total > 0 {
        lines.push(format!("Disk  {} free", bytes(s.disk_free)));
    }
    lines.push(format!(
        "Net   \u{2193}{}/s \u{2191}{}/s",
        bytes(s.net_down),
        bytes(s.net_up)
    ));
    if let Some((pct, charging)) = s.battery {
        lines.push(format!(
            "Batt  {pct}%{}",
            if charging { " charging" } else { "" }
        ));
    }
    if s.wpm >= 1.0 {
        lines.push(format!("Type  {:.0} wpm", s.wpm));
    }
    let h = s.uptime_secs / 3600;
    let m = (s.uptime_secs % 3600) / 60;
    lines.push(format!("Up    {h}h {m}m"));
    lines.join("\n")
}

/// One line of commentary to go with the numbers.
pub fn verdict(s: &Snapshot) -> &'static str {
    let ram = s.ram_percent();
    let disk_low = s.disk_total > 0 && (s.disk_free as f64) < s.disk_total as f64 * 0.08;
    if let Some((pct, false)) = s.battery {
        if pct <= 15 {
            return "Battery's nearly empty. Feed me a charger.";
        }
    }
    if s.cpu > 85.0 {
        "Your CPU is sweating. So am I."
    } else if ram > 90.0 {
        "RAM's almost full. I'm getting squished in here."
    } else if disk_low {
        "Your drive is nearly full. Time to delete some memes."
    } else if s.cpu < 15.0 && ram < 60.0 {
        "Barely breaking a sweat. Lovely."
    } else {
        "All systems fluffy."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_compilers() {
        assert!(is_build_tool("rustc.exe"));
        assert!(is_build_tool("MSBuild.exe"));
        assert!(!is_build_tool("chrome.exe"));
    }

    #[test]
    fn formats_bytes() {
        assert_eq!(bytes(512), "512 B");
        assert_eq!(bytes(1536), "1.5 KB");
        assert_eq!(bytes(16 * 1024 * 1024 * 1024), "16.0 GB");
    }

    #[test]
    fn report_has_the_basics() {
        let s = Snapshot {
            cpu: 42.0,
            ram_used: 8 << 30,
            ram_total: 16 << 30,
            battery: Some((76, true)),
            ..Default::default()
        };
        let r = report(&s);
        assert!(
            r.contains("CPU")
                && r.contains("42%")
                && r.contains("50%")
                && r.contains("76% charging")
        );
    }

    #[test]
    fn covered_checks_z_order() {
        let a = Ledge {
            id: 1,
            left: 0.0,
            right: 100.0,
            top: 0.0,
            bottom: 100.0,
        };
        let b = Ledge {
            id: 2,
            left: 50.0,
            right: 300.0,
            top: 50.0,
            bottom: 300.0,
        };
        assert!(!covered(&[a, b], 1, 10.0, 0.0));
        assert!(!covered(&[a, b], 2, 200.0, 50.0));
        assert!(covered(&[a, b], 2, 60.0, 50.0));
    }
}
