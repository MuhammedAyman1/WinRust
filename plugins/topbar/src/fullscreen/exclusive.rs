//! Whether a game owns a screen exclusively, and Windows `SHQueryUserNotificationState` classification.

use super::*;

#[link(name = "gdi32")]
unsafe extern "system" {
    /// d3dkmthk.h: TRUE while any device owns a video present source exclusively. No arguments; any process may ask.
    fn D3DKMTCheckExclusiveOwnership() -> u8;
}

pub(crate) fn quns_is_fullscreen(state: i32) -> bool {
    matches!(state, 2..=4) // QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE
}

/// Exclusive Direct3D fullscreen or presentation mode only — borderless windowed games report `QUNS_BUSY` (2).
pub(crate) fn quns_is_exclusive_fullscreen(state: i32) -> bool {
    matches!(state, 3 | 4) // QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE
}

/// Whether Windows' word `state` means a fullscreen app. QUNS_BUSY is any window over a whole screen, also one behind the
/// window in front: where the bar hides itself nothing is `reserved` and every maximized window is one, so there it says
/// nothing (no tip of the bar ever came up). The bar's own look at the window in front (`fullscreen_now`) finds the real ones.
fn believed(state: i32, reserved: bool) -> bool {
    quns_is_exclusive_fullscreen(state) || (reserved && quns_is_fullscreen(state))
}

/// Whether a maximized window leaves room on the bar's screen, for the bar or for anything else.
unsafe fn room_reserved() -> bool {
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(MonitorFromWindow(BAR.load(Relaxed) as HWND, MONITOR_DEFAULTTOPRIMARY), &mut mi) == 0 { return true; }
    let (m, w) = (mi.rcMonitor, mi.rcWork);
    (m.left, m.top, m.right, m.bottom) != (w.left, w.top, w.right, w.bottom)
}

/// True when Windows reports a fullscreen game, video, or presentation via `SHQueryUserNotificationState`.
pub(crate) unsafe fn quns_fullscreen() -> bool {
    let mut q = 0;
    windows_sys::Win32::UI::Shell::SHQueryUserNotificationState(&mut q) >= 0 && believed(q, room_reserved())
}

#[test]
fn a_maximized_window_under_a_hiding_bar_is_no_fullscreen_app() {
    let says = |reserved| (0..8).filter(|&q| believed(q, reserved)).collect::<Vec<_>>();
    assert_eq!(says(true), [2, 3, 4], "busy, Direct3D, presentation");
    assert_eq!(says(false), [3, 4]);
}

/// True when Windows reports exclusive Direct3D fullscreen or presentation mode via `SHQueryUserNotificationState`.
pub(crate) unsafe fn quns_exclusive_fullscreen() -> bool {
    let mut q = 0;
    windows_sys::Win32::UI::Shell::SHQueryUserNotificationState(&mut q) >= 0 && quns_is_exclusive_fullscreen(q)
}

/// `quns`: Windows' notification state, if it gave one; `kernel`: the graphics kernel says a screen is owned.
pub(super) fn owns_the_screen(quns: Option<i32>, kernel: bool) -> bool {
    kernel || quns == Some(3) // QUNS_RUNNING_D3D_FULL_SCREEN
}

/// A game owns a screen exclusively: not a borderless window, and not a game under "fullscreen optimizations", which
/// Windows composes like one. A window raised over such a game makes it lose full screen and minimize (#723), so what
/// is only shown, not needed, stays away. Two answers that do not depend on each other, and either is enough: Windows'
/// notification state and the graphics kernel's own.
pub(crate) unsafe fn exclusive_fullscreen() -> bool {
    let mut q = 0;
    let quns = (windows_sys::Win32::UI::Shell::SHQueryUserNotificationState(&mut q) >= 0).then_some(q);
    owns_the_screen(quns, D3DKMTCheckExclusiveOwnership() != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_owns_the_screen_when_either_answer_says_so() {
        assert!(owns_the_screen(Some(3), false)); // Windows: a Direct3D app in exclusive full screen
        assert!(owns_the_screen(Some(5), true) && owns_the_screen(None, true)); // the graphics kernel
        // a fullscreen window, a presentation, nothing at all: none of them owns it
        for quns in [None, Some(1), Some(2), Some(4), Some(5), Some(6), Some(7)] {
            assert!(!owns_the_screen(quns, false), "{quns:?}");
        }
    }
}
