//! How Start lists its apps: the recent ones, and tiles or a list.

use super::*;

/// Windows-style Start's Recent layout. The original toggle saved 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub(crate) enum StartRecentLayout {
    Off = 0,
    Vertical = 1,
    Horizontal = 2,
}

impl StartRecentLayout {
    pub(crate) fn from_opt(value: u32) -> Self {
        match value {
            1 => Self::Vertical,
            2 => Self::Horizontal,
            _ => Self::Off,
        }
    }
}

/// Nothing chosen (0) means Off, but in the islands style the row of two columns that is part of its look.
pub(crate) fn start_recent_layout() -> StartRecentLayout {
    match opt(Opt::StartRecent) {
        0 if style().islands() => StartRecentLayout::Horizontal,
        v => StartRecentLayout::from_opt(v),
    }
}

/// What is kept for `layout`: 3 is an Off that was chosen, where nothing chosen would show them.
pub(crate) fn start_recent_opt(layout: StartRecentLayout) -> u32 {
    if layout == StartRecentLayout::Off && style().islands() { 3 } else { layout as u32 }
}

/// Start as a grid of tiles: chosen (1), or by itself in the islands style; 2 is a list that was chosen there.
pub(crate) fn start_tiles() -> bool { start_tiles_of(opt(Opt::StartGrid), style().islands()) }
fn start_tiles_of(set: u32, islands: bool) -> bool { set == 1 || set == 0 && islands }
pub(crate) fn flip_start_tiles() {
    let islands = style().islands();
    let to = !start_tiles();
    set_opt(Opt::StartGrid, if to == start_tiles_of(0, islands) { 0 } else if to { 1 } else { 2 });
}

#[cfg(test)]
#[test]
fn start_is_a_grid_by_itself_only_in_the_islands_style() {
    assert_eq!([0, 1, 2].map(|v| start_tiles_of(v, false)), [false, true, false]);
    assert_eq!([0, 1, 2].map(|v| start_tiles_of(v, true)), [true, true, false]);
}

#[cfg(test)]
#[test]
fn start_recent_layout_preserves_the_legacy_flag() {
    use StartRecentLayout::*;
    assert_eq!(StartRecentLayout::from_opt(0), Off);
    assert_eq!(StartRecentLayout::from_opt(1), Vertical);
    assert_eq!(StartRecentLayout::from_opt(2), Horizontal);
    assert_eq!(StartRecentLayout::from_opt(3), Off);
    assert_eq!([Off as u32, Vertical as u32, Horizontal as u32], [0, 1, 2]);
}
