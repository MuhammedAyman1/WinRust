//! The widgets on the islands of the Smooth styles: each on one of its own.
use super::*;
use crate::isles;
use winrust_common::mods::parts::{Part, decode};

/// Between two pills, logical px: the gap between two islands.
pub(super) fn gap() -> i32 {
    if isles::on() { isles::GAP } else { 4 }
}

/// Inside a pill, each side, logical px.
pub(super) fn pad() -> i32 {
    if isles::on() { 12 } else { 10 }
}

/// The gap before the processor's bars, which otherwise bring their own air.
pub(super) fn lead() -> i32 {
    if isles::on() { sc(isles::GAP) } else { 0 }
}

/// The width of the processor's bars, with the gap before their island.
pub(super) fn meter() -> i32 {
    if isles::on() { sc(46) + lead() } else { sc(30) }
}

/// The room of the processor's bars, `meter` px, when they are the only widget: an island has a gap on both sides.
pub(super) fn alone(meter: i32) -> i32 {
    if meter > 0 { meter + lead() } else { 0 }
}

/// The colour under a pill's text.
pub(super) fn under() -> u32 {
    if isles::on() { pal().bg } else { mix(pal().bg, pal().hover, 0.8) }
}

/// A widget that is more than its text: a mod's own parts, or on an island a built-in load.
pub(super) enum Drawn {
    Parts(Vec<Part>),
    Load(loads::Load),
}

pub(super) fn drawn(s: &str) -> Option<Drawn> {
    decode(s).map(Drawn::Parts).or_else(|| if isles::on() { loads::parse(s).map(Drawn::Load) } else { None })
}

impl Drawn {
    pub(super) unsafe fn width(&self, dc: HDC, f: HFONT) -> i32 {
        match self {
            Drawn::Parts(p) => draw::content_width(dc, f, p),
            Drawn::Load(l) => l.width(dc),
        }
    }

    pub(super) unsafe fn paint(&self, dc: HDC, f: HFONT, r: RECT, under: u32) {
        match self {
            Drawn::Parts(p) => draw::pill(dc, f, p, r, under),
            Drawn::Load(l) => l.paint(dc, r, under),
        }
    }
}

/// The islands of the widgets whose strip starts at `x0`, as (left, right).
pub(crate) fn spans(x0: i32) -> Vec<(i32, i32)> {
    let meter = meter_width();
    let mut v = Vec::new();
    if meter > 0 {
        v.push((x0 + lead(), x0 + meter));
    }
    let t = texts();
    if t.is_empty() {
        return v;
    }
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let mut x = x0 + meter + sc(gap());
        for w in slots(dc, bar_fonts()[1], &t) {
            v.push((x, x + w));
            x += w + sc(gap());
        }
        DeleteDC(dc);
    }
    v
}
