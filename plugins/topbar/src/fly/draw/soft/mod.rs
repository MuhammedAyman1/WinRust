//! The panels of the islands style, drawn on frosted glass (liquid/frost.rs).
#![allow(unsafe_op_in_unsafe_fn)]

use super::*;
use crate::mac::{fill_round, wash};
use crate::status::themes::control;

mod cover;
pub(crate) use cover::cover_art;
mod day;
mod lists;
mod quick;
mod start;
pub(super) use day::day;
pub(super) use quick::quick;
pub(super) use start::{start_field, start_foot};

/// The day panel's fonts.
pub(super) struct Fonts {
    pub txt: HFONT,
    pub small: HFONT,
    pub glyph: HFONT,
    pub title: HFONT,
    pub semi: HFONT,
    pub gs: HFONT,
    pub tiny: HFONT,
    pub head: HFONT,
    pub big: HFONT,
}

/// A rounded box in colour `c`, `a` solid; `rad` in logical px.
unsafe fn tint(dc: HDC, rc: RECT, c: u32, a: f32, rad: i32) {
    fill_round(dc, rc.left as f32, rc.top as f32, (rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32, sc(rad) as f32, c, a);
}

/// Quieter than the text, but not as dim as a hint.
fn soft_ink() -> u32 { mix(pal().dim, pal().text, 0.35) }

/// A round button that has a ground only under the pointer.
unsafe fn glyph_button(dc: HDC, glyph: &str, rc: RECT, hot: bool, ink: u32) {
    if hot { wash(dc, rc, 0.14, (rc.bottom - rc.top) / 2); }
    control(dc, glyph, rc, if hot { pal().text } else { ink }, DT_CENTER);
}

/// `r` in real px, `by` logical px smaller on each side.
fn shrunk(r: RECT, by: i32) -> RECT { RECT { left: r.left + sc(by), top: r.top + sc(by), right: r.right - sc(by), bottom: r.bottom - sc(by) } }
