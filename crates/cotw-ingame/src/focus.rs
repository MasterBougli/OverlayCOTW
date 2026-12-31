//! One gate for both menus. Only release controls after two quiet frames.
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
fn host_foreground() -> bool {
    let mut pid = 0;
    // SAFETY: the foreground HWND is borrowed and pid is a valid output buffer.
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
    }
    pid == std::process::id()
}
pub(crate) static BLOCKED: AtomicBool = AtomicBool::new(true);
#[derive(Default)]
pub struct Guard {
    closed: bool,
    quiet: u8,
}
impl Guard {
    pub fn blocking(&self) -> bool {
        self.closed
    }
    fn release_ready(&mut self, held: bool) -> bool {
        self.quiet = if held {
            0
        } else {
            self.quiet.saturating_add(1)
        };
        self.quiet >= 2
    }
    pub fn update(&mut self, open: bool) {
        if open {
            self.closed = true;
            self.quiet = 0;
        } else if self.closed {
            // No keystroke history. Only check if a gameplay control is still held.
            let held = host_foreground()
                && [
                    1, 2, 4, 5, 6, 0x10, 0x11, 0x12, 0x20, 0x2d, 0x79, 0x25, 0x26, 0x27, 0x28,
                    0x41, 0x44, 0x45, 0x51, 0x53, 0x57, 0x5a,
                ]
                .iter()
                .any(|key| unsafe { GetAsyncKeyState(*key) } < 0);
            if self.release_ready(held) {
                self.closed = false;
            }
        }
        BLOCKED.store(self.closed, Ordering::Release);
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        BLOCKED.store(false, Ordering::Release);
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn closing_waits_for_release_and_two_quiet_frames() {
        let mut guard = super::Guard::default();
        for held in [true, true, false, true, false] {
            assert!(!guard.release_ready(held));
        }
        assert!(guard.release_ready(false));
    }
}
