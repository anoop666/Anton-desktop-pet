//! Typing speed. Counts key presses and nothing else: which key was pressed
//! is thrown away inside the hook and never stored, sent or written down.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static KEYS: AtomicU64 = AtomicU64::new(0);
static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// Total key presses counted since Anton started.
pub fn total() -> u64 {
    KEYS.load(Ordering::Relaxed)
}

/// Words per minute from key presses over a window of seconds (5 keys = 1 word).
pub fn wpm(keys: u64, seconds: f64) -> f32 {
    if seconds <= 0.0 {
        0.0
    } else {
        (keys as f64 / 5.0 / (seconds / 60.0)) as f32
    }
}

#[cfg(windows)]
pub fn start() {
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage, MSG,
        WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
    };

    unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0
            && ENABLED.load(Ordering::Relaxed)
            && (wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN)
        {
            // Only the fact that a key went down is counted. lparam (which key) is not read.
            KEYS.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: passing the event on, as every hook must.
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    std::thread::spawn(|| {
        // SAFETY: standard low-level keyboard hook with a message loop on this thread.
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let h = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), module, 0);
            if h.is_null() {
                return;
            }
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn start() {}

#[cfg(test)]
mod tests {
    #[test]
    fn wpm_math() {
        assert_eq!(super::wpm(300, 60.0), 60.0);
        assert_eq!(super::wpm(0, 0.0), 0.0);
    }
}
