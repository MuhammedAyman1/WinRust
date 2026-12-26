//! The clipboard history as rows of another panel (the day panel of the islands style), newest first.

use super::*;
use super::store::remove;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub text: String,               // its first line with something in it
    pub picture: Option<(i32, i32)>, // an image, this large
    pub pinned: bool,
}

pub(crate) fn count() -> usize { HIST.with_borrow(Vec::len) }

/// `n` of them from the one at `first`, with their places.
pub(crate) fn rows(first: usize, n: usize) -> Vec<(usize, Row)> {
    HIST.with_borrow(|v| v.iter().enumerate().skip(first).take(n).map(|(i, e)| (i, match &e.content {
        Content::Text(s) => Row { text: line(s), picture: None, pinned: e.pinned },
        Content::Image { w, h, .. } => Row { text: String::new(), picture: Some((*w, *h)), pinned: e.pinned },
    })).collect())
}

fn line(s: &str) -> String {
    s.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default().chars().take(120).collect()
}

/// Puts the one at `i` back on the clipboard.
pub(crate) unsafe fn copy(bar: HWND, i: usize) -> bool {
    let entry = HIST.with_borrow(|v| v.get(i).cloned());
    entry.is_some_and(|e| clipboard::set_entry(bar, &e))
}

pub(crate) fn forget(i: usize) { HIST.with_borrow_mut(|v| remove(v, i)); }

#[test]
fn a_row_is_the_first_line_with_text() {
    assert_eq!(line("\r\n  \n  let x = 1;  \nlet y = 2;"), "let x = 1;");
    assert_eq!(line(&"a".repeat(500)).len(), 120);
}
