//! topbar: the selection of the Alt+Tab grid to another row, straight or aslant, for a three-finger swipe (gesture.rs).

use super::*;
use crate::gesture::Way;

/// The card `way` leads to from card `i`: in the next row up or down the one whose middle is nearest, or nearest to one card
/// aside. Past the first and the last row only the aside counts, and at the end of a row the card stays.
fn next_row(cards: &[RECT], i: usize, way: Way) -> usize {
    let Some(from) = cards.get(i) else { return i };
    let mid = |r: &RECT| r.left + r.right; // twice the middle
    let row = cards.iter().map(|r| r.top).filter(|t| (t - from.top) * way.dy > 0).min_by_key(|t| (t - from.top).abs()).unwrap_or(from.top);
    let to = mid(from) + way.dx * 2 * (from.right - from.left);
    // a short last row is centered, half a card aside: straight down takes the left one of two, up the right one, so up undoes down
    let near = |r: &RECT| ((mid(r) - to).abs(), mid(r) * way.dy);
    cards.iter().enumerate().filter(|(_, r)| r.top == row).min_by_key(|(_, r)| near(r)).map_or(i, |(k, _)| k)
}

/// Selects the card in the row up or down that `ALT_TAB`'s `wp` asks for (`Way::wp`).
pub(crate) unsafe fn alt_row(wp: usize) {
    let sw = SWWND.get();
    if IsWindowVisible(sw) == 0 { return; }
    let (old, new) = SW.with_borrow_mut(|(_, i)| {
        let to = SW_CARDS.with_borrow(|(cards, _)| next_row(cards, *i, Way::of(wp)));
        (std::mem::replace(i, to), to)
    });
    switcher_hover::cancel(sw);
    if old != new { invalidate_sw_cards(sw, &[Some(old), Some(new)]); }
}

#[test]
fn a_row_down_and_up_stays_in_its_column() {
    // 11 windows, four to a row: 0..=3, 4..=7 and 8..=10, the last row centered
    let (cards, ..) = thumbs::grid(11, 1000, 1000, 220, 160, 10);
    assert_eq!(cards.iter().filter(|r| r.top == 0).count(), 4);
    let go = |i, dx, dy| next_row(&cards, i, Way { dx, dy });
    assert_eq!([go(1, 0, 1), go(5, 0, -1), go(7, 0, 1), go(4, 0, 1)], [5, 1, 10, 8]);
    for k in 5..=7 {
        assert_eq!(go(go(k, 0, 1), 0, -1), k, "down and up again from card {k}");
    }
    // the ends: nothing over the first row, nothing under the last, and no card at all
    assert_eq!([go(2, 0, -1), go(9, 0, 1), next_row(&[], 0, Way { dx: 0, dy: -1 })], [2, 9, 0]);
    let (one, ..) = thumbs::grid(3, 1000, 1000, 220, 160, 10);
    assert_eq!([-1, 1].map(|dy| next_row(&one, 1, Way { dx: 0, dy })), [1; 2]);
}

#[test]
fn aslant_is_a_row_and_a_card_at_once() {
    let (cards, ..) = thumbs::grid(11, 1000, 1000, 220, 160, 10);
    let go = |i, dx, dy| next_row(&cards, i, Way { dx, dy });
    assert_eq!([go(1, 1, 1), go(1, -1, 1), go(5, 1, -1), go(5, -1, -1)], [6, 4, 2, 0]);
    // to the centered last row and back: 9 stands under the gap of 5 and 6
    assert_eq!([go(5, 1, 1), go(5, -1, 1), go(6, -1, 1), go(9, 1, -1), go(9, -1, -1)], [9, 8, 9, 6, 5]);
    // along the edge what is left of the way counts: the side at the last row, the row at the last column; a corner stays
    assert_eq!([go(8, 1, 1), go(1, 1, -1), go(3, 1, 1), go(4, -1, -1)], [9, 2, 7, 0]);
    assert_eq!([go(10, 1, 1), go(0, -1, -1)], [10, 0]);
}

#[test]
fn the_bars_message_moves_the_selection_a_row() {
    unsafe {
        let (hi, class) = (GetModuleHandleW(null()), wide("topbar_rows_test"));
        assert_ne!(RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(DefWindowProcW), hInstance: hi, lpszClassName: class.as_ptr(), ..zeroed() }), 0);
        let sw = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), null(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), hi, null());
        DwmSetWindowAttribute(sw, 13, &1i32 as *const _ as _, 4); // DWMWA_CLOAK: open for the code, never seen on the screen
        SWWND.set(sw);
        SW.set(((1..=11).map(|k| k as HWND).collect(), 1));
        let go = |dx, dy| { wndproc(sw, ALT_TAB, Way { dx, dy }.wp(), 0); SW.with_borrow(|(_, i)| *i) };
        assert_eq!(go(0, 1), 1, "a closed grid has no rows");
        SW_MON.set(RECT { left: 0, top: 0, right: 1920, bottom: 1080 });
        sw_layout(sw);
        assert_eq!([go(0, 1), go(0, 1), go(0, 1), go(0, -1), go(1, 0), go(-1, 0)], [5, 8, 8, 5, 6, 5]);
        assert_eq!([go(1, -1), go(-1, 1), go(1, 1), go(-1, -1)], [2, 5, 9, 5]);
        DestroyWindow(sw);
        SWWND.set(null_mut());
        UnregisterClassW(class.as_ptr(), hi);
    }
}
