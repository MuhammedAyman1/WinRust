//! topbar: the selection of the Alt+Tab grid one row up or down, for a three-finger swipe (gesture.rs).

use super::*;

/// The card under card `i` (`up`: over it): of the nearest row that way, the one whose middle is nearest. None past the last row.
fn next_row(cards: &[RECT], i: usize, up: bool) -> Option<usize> {
    let from = cards.get(i)?;
    let mid = |r: &RECT| r.left + r.right;
    let that_way = |r: &RECT| if up { r.top < from.top } else { r.top > from.top };
    // a short last row is centered, half a card aside: down takes the left one of two, up the right one, so up undoes down
    let near = |r: &RECT| ((r.top - from.top).abs(), (mid(r) - mid(from)).abs(), if up { -mid(r) } else { mid(r) });
    cards.iter().enumerate().filter(|(_, r)| that_way(r)).min_by_key(|(_, r)| near(r)).map(|(k, _)| k)
}

/// Selects the card a row down or up; the first and the last row are the end, a swipe does not come out on the other side.
pub(crate) unsafe fn alt_row(up: bool) {
    let sw = SWWND.get();
    if IsWindowVisible(sw) == 0 { return; }
    let Some((old, new)) = SW.with_borrow_mut(|(_, i)| {
        let to = SW_CARDS.with_borrow(|(cards, _)| next_row(cards, *i, up))?;
        Some((std::mem::replace(i, to), to))
    }) else { return };
    switcher_hover::cancel(sw);
    invalidate_sw_cards(sw, &[Some(old), Some(new)]);
}

#[test]
fn a_row_down_and_up_stays_in_its_column() {
    // 11 windows, four to a row: 0..=3, 4..=7 and 8..=10, the last row centered
    let (cards, ..) = thumbs::grid(11, 1000, 1000, 220, 160, 10);
    assert_eq!(cards.iter().filter(|r| r.top == 0).count(), 4);
    assert_eq!([next_row(&cards, 1, false), next_row(&cards, 5, true)], [Some(5), Some(1)]);
    assert_eq!([next_row(&cards, 7, false), next_row(&cards, 4, false)], [Some(10), Some(8)]);
    for k in 5..=7 {
        assert_eq!(next_row(&cards, next_row(&cards, k, false).unwrap(), true), Some(k), "down and up again from card {k}");
    }
    // the ends: nothing over the first row, nothing under the last, and no card at all
    assert_eq!([next_row(&cards, 2, true), next_row(&cards, 9, false), next_row(&[], 0, true)], [None; 3]);
    let (one, ..) = thumbs::grid(3, 1000, 1000, 220, 160, 10);
    assert_eq!([next_row(&one, 1, true), next_row(&one, 1, false)], [None; 2]);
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
        let go = |to: usize| { wndproc(sw, ALT_TAB, to, 0); SW.with_borrow(|(_, i)| *i) };
        assert_eq!(go(2), 1, "a closed grid has no rows");
        SW_MON.set(RECT { left: 0, top: 0, right: 1920, bottom: 1080 });
        sw_layout(sw);
        assert_eq!([go(2), go(2), go(2), go(3), go(0), go(1)], [5, 8, 8, 5, 6, 5]);
        DestroyWindow(sw);
        SWWND.set(null_mut());
        UnregisterClassW(class.as_ptr(), hi);
    }
}
