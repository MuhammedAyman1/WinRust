//! The Smooth styles: the bar is a row of separate rounded islands. This file says where they are (pure sums, tested);
//! `glass.rs` paints them.
//!
//! The look follows the bar of github.com/fursonek/smooth. That program is GPL and WinRust is not, so it was made from
//! its pictures and description alone: no line of its code is here.
//!
//! The widgets stand at the left end of the screen, one island each, and after them what plays (`music.rs`). Start and the
//! app buttons are in its middle. At the right end is the island of the system icons and the clock, and before it the one
//! of the tray icons and the tools (search, Task View, the gear, the power buttons). The gaps between them are clear
//! pixels, so a click there reaches the window behind the bar.
use super::*;

mod glass;
pub(crate) mod music;
#[cfg(test)]
mod render_tests;
pub(crate) use glass::{base, body, composite, distance};

pub(crate) const MARGIN: i32 = 4; // logical px around the row of islands: their shadow fades out in it
pub(crate) const PAD: i32 = 10; // between an island's end and what is on it
pub(crate) const GAP: i32 = 8; // between two islands
pub(crate) const AMBER: u32 = rgb(246, 185, 59); // what wants to be looked at

/// The bar is drawn as islands: a Smooth style at the top or bottom edge. A side bar is too narrow for them.
pub(crate) fn on() -> bool {
    style().islands() && !vert()
}

/// Whether `w` is one of the bars (their windows get an alpha for every pixel), not a flyout.
pub(crate) fn is_bar(w: HWND) -> bool {
    let mut name = [0u16; 16];
    let n = unsafe { GetClassNameW(w, name.as_mut_ptr(), name.len() as i32) }.max(0) as usize;
    ["topbar", "topbar_second"].iter().any(|class| class.encode_utf16().eq(name[..n].iter().copied()))
}

#[derive(Clone, Copy)]
pub(crate) struct Air {
    pad: i32,
    gap: i32,
    small: i32, // between the clock, the power buttons and the system group, which share an island
}

/// What everything but the app buttons takes, in px. The widgets bring the gaps on both their sides with them.
#[derive(Clone, Copy)]
pub(crate) struct Sizes {
    clock: i32,
    tools: i32,
    sys: i32,
    wid: i32,
    tray: i32,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Groups {
    pub(crate) wid: (i32, i32),
    pub(crate) sys: (i32, i32),
    pub(crate) clock: (i32, i32),
    pub(crate) row: (i32, i32), // the room of Start and the app buttons
    pub(crate) apps: (i32, i32),
    pub(crate) power: (i32, i32),
}

/// Places the groups between `start` and `end`, the outer ends of the first and the last island: the widgets from the left,
/// the status and before it the tray and the tools from the right. The buttons get what is left between them. An empty
/// group takes no island.
pub(crate) fn groups(start: i32, end: i32, a: Air, s: Sizes) -> Groups {
    let wid = if s.wid > 0 { (start - a.gap, start - a.gap + s.wid) } else { (start, start) };
    let small = |x: i32, y: i32| if x > 0 && y > 0 { a.small } else { 0 };
    let status = s.sys + s.clock > 0;
    let x = end - if status { a.pad } else { 0 };
    let clock = (x - s.clock, x);
    let x = clock.0 - small(s.sys, s.clock);
    let sys = (x - s.sys, x);
    let x = sys.0 - if status { a.pad + a.gap } else { 0 };
    let tools = s.tray + s.tools > 0;
    let x = x - if tools { a.pad } else { 0 };
    let power = (x - s.tools, x);
    let x = power.0 - small(s.tray, s.tools);
    let apps = (x - s.tray, x);
    let row_end = apps.0 - if tools { a.pad + a.gap } else { 0 } - a.pad;
    Groups { wid, sys, clock, row: (wid.1 + a.pad, row_end), apps, power }
}

/// The groups on a bar `w` px long, as they are now.
pub(crate) fn placed(w: i32) -> Groups {
    let argus = argus::width();
    let lead = if argus > 0 && widgets::width() == 0 { sc(GAP) } else { 0 };
    let sizes = Sizes { clock: clock_w(), tools: sc(32) * power_keys().len() as i32, sys: sys_w(), wid: widgets::width() + argus + lead, tray: sc(24) * tray_count() as i32 };
    groups(sc(MARGIN), w - sc(MARGIN), Air { pad: sc(PAD), gap: sc(GAP), small: sc(4) }, sizes)
}

/// The length everything but the app buttons takes on a bar that hugs its content.
pub(crate) fn reserve() -> i32 {
    let g = placed(0);
    g.row.0 - g.row.1
}

/// The islands of the main bar as (left, right), in client px, from the left.
pub(crate) fn spans(l: &Layout) -> Vec<(i32, i32)> {
    let pad = sc(PAD);
    let mut v = widgets::isle::spans(l.wid.0);
    if argus::width() > 0 {
        v.push((l.wid.1 - argus::width(), l.wid.1 - sc(6)));
    }
    v.extend(row(l));
    v.extend(music::span(l));
    v.sort_unstable(); // the player stands before the apps, on either side of Start
    if l.power.1 > l.apps.0 {
        v.push((l.apps.0 - pad, l.power.1 + pad));
    }
    if l.clock.1 > l.sys.0 {
        v.push((l.sys.0 - pad, l.clock.1 + pad));
    }
    v
}

/// The island of Start and the app buttons, or the two of them.
fn row(l: &Layout) -> Vec<(i32, i32)> {
    let n = primary_n() as i32;
    let start = (l.start_x, l.start_x + l.bw);
    let apps = (n > 1).then(|| (l.btn_pos(1), l.btn_pos(n - 1) + l.btn_width(n - 1)));
    row_islands(start, apps, sc(PAD), sc(GAP))
}

/// The island of Start and the app buttons (each as left and right end); two of them where Start stays at the left and
/// the buttons in the middle leave room for a gap.
fn row_islands(start: (i32, i32), apps: Option<(i32, i32)>, pad: i32, gap: i32) -> Vec<(i32, i32)> {
    let around = |r: (i32, i32)| (r.0 - pad, r.1 + pad);
    match (around(start), apps.map(around)) {
        (s, Some(a)) if s.1 + gap <= a.0 => vec![s, a],
        (s, a) => vec![(s.0, a.map_or(s.1, |a| a.1))],
    }
}

/// What stands at `x` outside the row of buttons, None inside it. The gaps between the islands belong to nothing.
pub(crate) fn group_at(l: &Layout, x: i32) -> Option<i32> {
    if let Some(k) = music::hit(l, x) {
        return Some(k);
    }
    let at = |r: (i32, i32)| x >= r.0 && x < r.1;
    Some(if at(l.clock) {
        CLOCK
    } else if at(l.sys) {
        buttons::sys_at(l, x)
    } else if at(l.power) {
        buttons::power_at(l, x)
    } else if at(l.apps) {
        buttons::tray_at(l, x)
    } else if at(l.wid) {
        buttons::meter_at(l, x)
    } else if x < l.start_x.min(l.x0) || x >= l.apps.0 {
        NONE
    } else {
        return None;
    })
}

/// Where on the bar a panel opens: over the middle of the island its button is on.
pub(crate) unsafe fn anchor(k: fly::Kind, w: i32) -> Option<i32> {
    if !on() {
        return None;
    }
    let l = layout(w);
    let of = |r: (i32, i32)| (r.0 + r.1) / 2;
    Some(match k {
        fly::Kind::Start | fly::Kind::Tools => {
            let row = l.start_x - sc(PAD);
            of(spans(&l).into_iter().find(|s| s.0 == row).unwrap_or((l.start_x, l.start_x + l.bw)))
        }
        fly::Kind::Cal => of(l.clock),
        _ => of(l.sys),
    })
}

/// The islands of a bar `w` px long on another monitor: the row of buttons (`row`, left and right end) and the right group,
/// `side` px wide; one island when the two would touch.
pub(crate) fn second_spans(w: i32, row: Option<(i32, i32)>, side: i32) -> Vec<(i32, i32)> {
    second_islands(w - sc(MARGIN), row, w - side, side, sc(PAD), sc(GAP))
}

fn second_islands(end: i32, row: Option<(i32, i32)>, side_x: i32, side: i32, pad: i32, gap: i32) -> Vec<(i32, i32)> {
    let row = row.map(|(a, b)| (a - pad, b + pad));
    let group = (side > 0).then_some((side_x - pad, end));
    match (row, group) {
        (Some(r), Some(g)) if r.1 + gap > g.0 => vec![(r.0, g.1)],
        _ => row.into_iter().chain(group).collect(),
    }
}

/// The air after the clock of a bar on another monitor: an island's own when the bar is made of them.
pub(crate) fn end_air() -> i32 {
    if on() { sc(MARGIN) + sc(PAD) } else { sc(6) }
}

/// The date and the time side by side: their widths and the air between them, when there are both.
pub(crate) fn clock_line_w(time: i32, date: i32, air: i32) -> i32 {
    time + date + if time > 0 && date > 0 { air } else { 0 }
}

/// The clock in its cell: the time over the date, or on an island the date and then the time on one line.
pub(crate) unsafe fn clock(dc: HDC, cb: RECT, mid: i32, f_small: HFONT, f_bold: HFONT) {
    let (tm, dt) = clock_texts();
    let dim = mix(pal().dim, pal().text, 0.35);
    if on() {
        let (tw, dw) = (text_size(dc, f_bold, &tm).0, text_size(dc, f_small, &dt).0);
        SelectObject(dc, f_small);
        text(dc, &dt, RECT { left: cb.left + sc(4), right: cb.left + sc(4) + dw + sc(4), ..cb }, dim, DT_LEFT);
        SelectObject(dc, f_bold);
        text(dc, &tm, RECT { left: cb.right - sc(4) - tw, ..cb }, pal().text, DT_LEFT);
        return;
    }
    SelectObject(dc, f_bold);
    text(dc, &tm, RECT { bottom: if dt.is_empty() { cb.bottom } else { mid + sc(1) }, ..cb }, pal().text, DT_CENTER);
    SelectObject(dc, f_small);
    text(dc, &dt, RECT { top: mid - sc(1), ..cb }, dim, DT_CENTER);
}

#[cfg(test)]
mod tests {
    use super::*;

    const AIR: Air = Air { pad: 10, gap: 8, small: 4 };
    const ALL: Sizes = Sizes { clock: 100, tools: 64, sys: 90, wid: 156, tray: 72 };

    #[test]
    fn every_group_stands_on_its_own_island() {
        let g = groups(4, 1000, AIR, ALL);
        assert_eq!(g.wid, (-4, 152), "the first widget starts at the bar's end: its gap lies outside");
        assert_eq!((g.sys, g.clock), ((796, 886), (890, 990)), "the status is the last island");
        assert_eq!((g.apps, g.power), ((628, 700), (704, 768)));
        assert_eq!(g.row, (162, 600), "pad, gap and pad lie between the buttons and what is on the next island");
    }

    #[test]
    fn a_hidden_group_leaves_no_hole() {
        let g = groups(4, 1000, AIR, Sizes { wid: 0, tools: 0, tray: 0, ..ALL });
        assert_eq!((g.sys, g.clock, g.row), ((796, 886), (890, 990), (14, 768)));
        let bare = Sizes { clock: 0, tools: 0, sys: 0, wid: 0, tray: 0 };
        assert_eq!(groups(4, 1000, AIR, bare).row, (14, 990), "only the buttons: their island is the bar");
        let clock = groups(4, 1000, AIR, Sizes { clock: 100, ..bare });
        assert_eq!((clock.sys, clock.clock), ((890, 890), (890, 990)));
        let tray = groups(4, 1000, AIR, Sizes { tray: 72, ..bare });
        assert_eq!((tray.apps, tray.power, tray.row.1), ((918, 990), (990, 990), 890));
        assert_eq!(groups(4, 1000, AIR, Sizes { wid: 156, ..bare }).row.0, 162, "a widget, its gap, and the buttons' own air");
    }

    #[test]
    fn start_kept_at_the_left_has_an_island_of_its_own() {
        assert_eq!(row_islands((100, 140), Some((144, 400)), 10, 8), [(90, 410)], "beside the apps it shares theirs");
        assert_eq!(row_islands((100, 140), Some((168, 400)), 10, 8), [(90, 150), (158, 410)]);
        assert_eq!(row_islands((100, 140), Some((167, 400)), 10, 8), [(90, 410)], "no room for a gap");
        assert_eq!(row_islands((100, 140), None, 10, 8), [(90, 150)]);
    }

    #[test]
    fn the_length_of_a_bar_that_hugs_its_content_moves_nothing() {
        let taken = |w: i32| { let g = groups(4, w, AIR, ALL); w - (g.row.1 - g.row.0) };
        assert_eq!(taken(1000), taken(0));
    }

    #[test]
    fn another_monitors_bar_has_two_islands_until_they_touch() {
        assert_eq!(second_islands(1916, Some((800, 1100)), 1700, 220, 10, 8), [(790, 1110), (1690, 1916)]);
        assert_eq!(second_islands(1916, Some((800, 1685)), 1700, 220, 10, 8), [(790, 1916)]);
        assert_eq!(second_islands(1916, None, 1700, 220, 10, 8), [(1690, 1916)]);
        assert_eq!(second_islands(1916, Some((800, 1100)), 1920, 0, 10, 8), [(790, 1110)]);
    }

    #[test]
    fn a_hidden_date_or_time_takes_no_air() {
        assert_eq!((clock_line_w(40, 60, 8), clock_line_w(40, 0, 8), clock_line_w(0, 60, 8)), (108, 40, 60));
    }
}
