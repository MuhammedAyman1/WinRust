//! The islands style's quick settings: two rows of wide tiles, thick capsule sliders, a grid of four small tiles a row and
//! a foot with the battery and three buttons. A tile takes the shape of the place it is dragged to, as on the glass panel.

use super::*;

const W: i32 = 384;
const M: i32 = 16; // the panel's margin
const GAP: i32 = 8;
const WIDE: (i32, i32) = (172, 62);
const CELL: (i32, i32) = (82, 66);
const WIDE_N: usize = 4;
const CELLS: i32 = 4; // small tiles in a row
const BAR_H: i32 = 38; // a slider
const BAR_DY: i32 = 48;
const FOOT: i32 = 64; // from the last tile to the panel's lower edge

/// Wi-Fi, Bluetooth, energy saver and the hotspot wide; then quiet, the dark look, night light, projecting, accessibility,
/// live captions, the VPN and airplane mode.
pub(super) const ORDER: [u8; TILES as usize] = [0, 1, 4, 6, 11, 10, 7, 8, 3, 5, 9, 2];

/// The panels of the islands style are laid out in their own way.
pub(super) fn on() -> bool { style().islands() }

/// The first slider's top.
pub(super) fn bars_top() -> i32 { M + 2 * (WIDE.1 + GAP) + 4 }

fn cells_top() -> i32 { bars_top() + BAR_DY * sliders() }

pub(super) fn quick_size() -> (i32, i32) {
    let rows = (visible_tiles().len().saturating_sub(WIDE_N) as i32 + CELLS - 1) / CELLS;
    (W, cells_top() + (CELL.1 + GAP) * rows - GAP + FOOT)
}

pub(super) fn slot(p: usize) -> (i32, i32) {
    if p < WIDE_N {
        return (M + (WIDE.0 + GAP) * (p % 2) as i32, M + (WIDE.1 + GAP) * (p / 2) as i32);
    }
    let i = (p - WIDE_N) as i32;
    (M + (CELL.0 + GAP) * (i % CELLS), cells_top() + (CELL.1 + GAP) * (i / CELLS))
}

pub(super) fn slot_size(p: usize) -> (i32, i32) { if p < WIDE_N { WIDE } else { CELL } }

/// The arrow of the wide tile at grid place `p`; a small one has no room for it (its right click opens the same).
pub(super) fn more_at(p: usize) -> Option<RECT> {
    let (l, t) = slot(p);
    (p < WIDE_N).then(|| r(l + WIDE.0 - 38, t + 15, l + WIDE.0 - 6, t + 47))
}

/// The capsule of slider row `i`, unscaled place of the panel in a scaled rectangle.
pub(super) fn capsule(i: i32) -> RECT {
    let y = bars_top() + BAR_DY * i;
    r(M, y, W - M, y + BAR_H)
}

/// How far the capsule `c` is filled at `frac`: at 0 there is still the disc its icon stands on.
pub(super) fn filled(c: RECT, frac: f32) -> f32 {
    let (w, d) = ((c.right - c.left) as f32, (c.bottom - c.top) as f32);
    d + (w - d) * frac.clamp(0.0, 1.0)
}

/// What `slide` reads a slider's place from: it takes a margin of 8 at the left, and 8 and the room of a label at the
/// right, off this rectangle, and the rest is the way from the capsule's disc to its end.
fn track(c: RECT) -> RECT {
    RECT { left: c.left + sc(BAR_H - 8), right: c.right + sc(8 + SL_PCT_W), ..c }
}

fn foot_button(i: i32) -> RECT {
    let (_, h) = quick_size();
    let l = W - M - 36 * (3 - i) + 2;
    r(l, h - 50, l + 34, h - 16)
}

/// Lock, Windows' settings and the power menu, from the left.
pub(super) const FOOT_ACTS: [(Act, &str); 3] = [(Act::PowerGo(0), "\u{E72E}"), (Act::Settings("ms-settings:"), "\u{E713}"), (Act::PowerMenu, "\u{E7E8}")];

/// Everything but the tiles: `act_at` looks from the end, so what lies on a slider comes after it.
pub(super) fn quick_rects() -> Vec<(RECT, Act)> {
    let mut v = vec![];
    let mut row = 0;
    if BRIGHT.get() >= 0 {
        v.push((track(capsule(0)), Act::BrightSlide));
        row = 1;
    }
    let c = capsule(row);
    v.push((track(c), Act::VolSlide));
    v.push((RECT { right: c.left + sc(BAR_H), ..c }, Act::Mute));
    v.push((RECT { left: c.right - sc(BAR_H), ..c }, Act::Outputs));
    v.extend((0..3).map(|i| (foot_button(i), FOOT_ACTS[i as usize].0)));
    v
}

/// The battery's line of the foot: "78%", and how long it lasts when Windows knows: "78% · 5h 12m".
pub(super) fn battery_line(pct: i32, seconds: u32) -> String {
    let minutes = seconds / 60;
    if seconds == u32::MAX || minutes == 0 {
        return format!("{pct}%");
    }
    let (h, m) = (minutes / 60, minutes % 60);
    let left = if h == 0 {
        tf!("{m} мин", "{m}m", ar: "{m} د", ja: "{m}分", zh: "{m} 分钟", tw: "{m} 分鐘", es: "{m} min", de: "{m} Min.", fr: "{m} min", pt: "{m} min", tr: "{m} dk", ko: "{m}분", uk: "{m} хв")
    } else {
        tf!("{h} ч {m} мин", "{h}h {m}m", ar: "{h} س {m} د", ja: "{h}時間{m}分", zh: "{h} 小时 {m} 分钟", tw: "{h} 小時 {m} 分鐘", es: "{h} h {m} min", de: "{h} Std. {m} Min.", fr: "{h} h {m} min", pt: "{h} h {m} min", tr: "{h} sa {m} dk", ko: "{h}시간 {m}분", uk: "{h} год {m} хв")
    };
    format!("{pct}% · {left}")
}

/// How many seconds the battery lasts, u32::MAX when Windows does not say (it charges, or was just unplugged).
pub(super) fn battery_seconds() -> u32 {
    let mut p: SYSTEM_POWER_STATUS = unsafe { zeroed() };
    if unsafe { GetSystemPowerStatus(&mut p) } != 0 && p.ACLineStatus != 1 { p.BatteryLifeTime } else { u32::MAX }
}

/// The power button of the foot: a menu with Start's power buttons but Lock, which is beside it.
pub(super) unsafe fn power_pick() {
    let list: Vec<u8> = power_order().into_iter().filter(|&p| p != 0).collect();
    let items = list.iter().map(|&p| MItem::new(power_face(p).1)).collect();
    tile_menu(None, items, move |i| {
        let p = list[i];
        if p == 1 || crate::ask_power(p) {
            actions_panel::run_panel_act(Act::PowerGo(p), RECT::default(), 0);
        }
    });
}

/// Start: its size, and what its foot takes.
pub(super) const START: (i32, i32) = (640, 604);
pub(super) const START_FOOT: i32 = 74;

/// Where Start's list begins: under the search field.
pub(super) fn start_top(search: bool) -> i32 { if search { 74 } else { 16 } }
pub(super) fn start_field() -> RECT { r(17, 17, START.0 - 17, 65) }

/// The buttons at the right of Start's foot: Windows' settings, Lock, and the power button, which puts all of the power
/// buttons in their place, with a cross that takes them away again.
pub(super) fn start_buttons(w: i32, h: i32, order: &[u8]) -> Vec<(RECT, Act)> {
    let acts: Vec<Act> = if POWER_MENU.get() {
        order.iter().map(|&p| Act::Power(p)).chain([Act::PowerMenuClose]).collect()
    } else {
        let lock = order.contains(&0).then_some(Act::Power(0));
        let others = order.iter().any(|&p| p != 0).then_some(Act::PowerMenu);
        [Some(Act::Settings("ms-settings:")), lock, others].into_iter().flatten().collect()
    };
    let n = acts.len() as i32;
    (0..).zip(acts).map(|(i, a)| { let l = w - 20 - 40 * (n - i); (r(l, h - 55, l + 36, h - 19), a) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_battery_line_is_short_and_says_what_is_known() {
        assert_eq!(battery_line(78, u32::MAX), "78%");
        assert_eq!(battery_line(78, 40), "78%");
        assert!(battery_line(78, 5 * 3600 + 12 * 60).contains('5') && battery_line(78, 5 * 3600 + 12 * 60).contains("12"));
        assert!(!battery_line(9, 50 * 60).contains(" 0"));
    }

    #[test]
    fn a_slider_ends_where_the_pointer_is() {
        let c = capsule(0);
        let t = track(c);
        let (left, len) = (t.left + sc(8), t.right - t.left - sc(16 + SL_PCT_W)); // as `slide` reads it
        for frac in [0.0, 0.5, 1.0] {
            let x = left as f32 + len as f32 * frac;
            assert!((c.left as f32 + filled(c, frac) - x).abs() <= 1.5, "{frac}");
        }
    }

    #[test]
    fn places_do_not_overlap_and_stay_in_the_panel() {
        let all: Vec<RECT> = (0..TILES as usize).map(|p| { let ((l, t), (w, h)) = (slot(p), slot_size(p)); r(l, t, l + w, t + h) }).collect();
        for (i, a) in all.iter().enumerate() {
            assert!(a.left >= sc(M) && a.right <= sc(W - M));
            for b in &all[i + 1..] {
                assert!(a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top);
            }
        }
    }
}
