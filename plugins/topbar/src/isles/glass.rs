//! The islands' pixels: a tinted pane with round ends, a thin rim lit from above and a soft shadow, each with its own
//! alpha. The bar's icons and text are then drawn over the panes with GDI as in every style, and `composite` gives the
//! frame its alpha. The panes only change with the layout, the colours or the scale, so they are kept between frames.
use super::*;

/// One set of islands, ready to be copied under a frame.
struct Panes {
    key: u64,
    px: Vec<u32>,   // colour, 0x00RRGGBB
    alpha: Vec<u8>, // how solid the bar is there: 0 between the islands
}

thread_local! {
    static PANES: RefCell<Vec<Panes>> = const { RefCell::new(Vec::new()) }; // the last one is the frame being painted
}
const KEEP: usize = 4; // the main bar and those of three more monitors

/// The alpha of a pane at 100 % bar opacity. Nothing blurs what is behind it, so it is only a little see-through.
pub(crate) fn body(light: bool) -> u32 {
    if light { 214 } else { 219 }
}

/// Colours of one set of panes, 0x00RRGGBB, and their alphas.
#[derive(Clone, Copy, Hash)]
struct Look {
    bg: u32,
    text: u32,
    alpha: u8,
    shadow: u8,
}

/// How far (`x`, `y`) is from the edge of the box [left, top, right, bottom] with corners of `radius`: below 0 is inside.
pub(crate) fn distance(x: f32, y: f32, [l, t, r, b]: [f32; 4], radius: f32) -> f32 {
    let (hw, hh) = ((r - l) / 2.0, (b - t) / 2.0);
    let radius = radius.min(hw).min(hh);
    let (dx, dy) = ((x - (l + r) / 2.0).abs() - hw + radius, (y - (t + b) / 2.0).abs() - hh + radius);
    dx.max(dy).min(0.0) + dx.max(0.0).hypot(dy.max(0.0)) - radius
}

/// One pixel of a pane `d` px from its edge, at `v` of its height (0 = top): colour and alpha.
fn pane(look: Look, d: f32, v: f32, reach: f32) -> (u32, u8) {
    let cover = (0.5 - d).clamp(0.0, 1.0);
    let fade = (1.0 - d.max(0.0) / reach).clamp(0.0, 1.0);
    let shadow = look.shadow as f32 / 255.0 * fade * fade * (1.0 - cover);
    let rim = (d + 1.5).clamp(0.0, 1.0) * (0.22 - 0.12 * v);
    let colour = mix(mix(look.bg, look.text, 0.05 * (1.0 - v)), look.text, rim);
    let glass = cover * look.alpha as f32 / 255.0;
    let alpha = glass + shadow;
    if alpha <= 0.0 {
        return (0, 0);
    }
    (mix(0, colour, glass / alpha), (alpha * 255.0).round() as u8) // the shadow is black: it darkens the edge's colour
}

/// The panes `spans` of a bar `w` x `h` px, `margin` px from its top and bottom; their ends are half circles, or `square`.
fn panes(w: i32, h: i32, spans: &[(i32, i32)], margin: i32, square: bool, look: Look) -> (Vec<u32>, Vec<u8>) {
    let n = (w * h).max(0) as usize;
    let (mut px, mut alpha) = (vec![0; n], vec![0; n]);
    let (top, bottom) = (margin as f32, (h - margin) as f32);
    let radius = if square { 0.0 } else { (bottom - top) / 2.0 };
    let reach = margin.max(1) as f32 + 1.0;
    for &(l, r) in spans.iter().filter(|s| s.1 > s.0) {
        let island = [l as f32, top, r as f32, bottom];
        for y in 0..h {
            let v = ((y as f32 + 0.5 - top) / (bottom - top).max(1.0)).clamp(0.0, 1.0);
            for x in (l - margin - 1).max(0)..(r + margin + 1).min(w) {
                let (c, a) = pane(look, distance(x as f32 + 0.5, y as f32 + 0.5, island, radius), v, reach);
                let at = (y * w + x) as usize;
                if a > alpha[at] {
                    (px[at], alpha[at]) = (c, a);
                }
            }
        }
    }
    (px, alpha)
}

/// A COLORREF as a pixel of a DIB, and back.
fn swap(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255)
}

/// Puts the islands under the frame in `bits`. False in every other style: the bar paints its own background then.
pub(crate) unsafe fn base(bits: *mut u32, w: i32, h: i32, spans: impl FnOnce() -> Vec<(i32, i32)>) -> bool {
    if !on() || bits.is_null() || w <= 0 || h <= 0 {
        return false;
    }
    let (spans, p, light) = (spans(), pal(), style().light());
    let look = Look { bg: swap(p.bg), text: if light { 0xFF_FF_FF } else { swap(p.text) }, alpha: crate::paint::bar_alpha(), shadow: if light { 44 } else { 84 } };
    let (margin, square) = (sc(MARGIN), style().square());
    let key = crate::paint::key_of((w, h, &spans, margin, square, look));
    PANES.with_borrow_mut(|all| {
        let set = match all.iter().position(|s| s.key == key) {
            Some(i) => all.remove(i),
            None => {
                let (px, alpha) = panes(w, h, &spans, margin, square, look);
                Panes { key, px, alpha }
            }
        };
        GdiFlush();
        std::slice::from_raw_parts_mut(bits, set.px.len()).copy_from_slice(&set.px);
        all.push(set);
        if all.len() > KEEP { all.remove(0); }
    });
    true
}

/// Gives the finished frame `px` its alpha: `bg` is the frame as `base` left it. False when the bar has no islands.
pub(crate) fn composite(px: &mut [u32], bg: &[u32]) -> bool {
    on() && PANES.with_borrow(|all| {
        let Some(set) = all.last().filter(|s| s.alpha.len() == px.len()) else { return false };
        for ((p, &b), &a) in px.iter_mut().zip(bg).zip(&set.alpha) {
            *p = crate::paint::composite_pixel(b, *p, a);
        }
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOK: Look = Look { bg: 0x14_14_1C, text: 0xF5_F4_FA, alpha: 219, shadow: 84 };

    #[test]
    fn islands_are_glass_and_the_gap_between_them_is_clear() {
        let (w, h) = (200, 48);
        let (px, alpha) = panes(w, h, &[(4, 90), (110, 196)], 4, false, LOOK);
        let at = |x: i32, y: i32| (y * w + x) as usize;
        assert_eq!(alpha[at(47, 24)], 219, "the middle of an island has the pane's own alpha");
        assert_eq!((alpha[at(100, 24)], px[at(100, 24)]), (0, 0), "a click between two islands goes to the window behind");
        assert_eq!(alpha[at(5, 5)], 0, "the ends are round");
        assert!((1..100).contains(&alpha[at(47, 45)]), "a soft shadow under the island");
        assert!(alpha[at(47, 47)] < alpha[at(47, 44)], "which fades");
    }

    #[test]
    fn square_corners_follow_the_corner_setting() {
        let (_, alpha) = panes(100, 48, &[(4, 96)], 4, true, LOOK);
        assert_eq!(alpha[4 * 100 + 4], 219);
    }

    #[test]
    fn the_rim_is_lighter_at_the_top() {
        let red = |d: f32, v: f32| pane(LOOK, d, v, 5.0).0 >> 16;
        assert!(red(-0.5, 0.0) > red(-0.5, 1.0) && red(-0.5, 1.0) > red(-8.0, 1.0));
    }

    #[test]
    fn a_colour_survives_the_way_to_a_dib_and_back() {
        assert_eq!(swap(0x01_02_03), 0x03_02_01);
        assert_eq!(swap(swap(0xAB_CD_EF)), 0xAB_CD_EF);
    }
}
