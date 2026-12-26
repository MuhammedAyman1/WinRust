//! The panels of the islands style: what is behind them, deeply blurred, under a veil of the style's ground colour with a
//! thin rim lit from above. Made on the CPU from a copy an eighth of the size, so it waits for no GPU and needs none.

use super::*;
use super::capture::{Area, CACHE, HOME, cut, grab_for, keep, trace};
use super::fade::Key;
use crate::{mix, pal, style};

/// How much of the ground colour lies over the blurred picture: text stays readable over a white window.
const VEIL: f32 = 0.74;
const VEIL_LIGHT: f32 = 0.85; // a pale ground goes grey sooner over a dark wallpaper
/// The blur: three passes of a box this many cells to each side.
const REACH: i32 = 4;

fn veil() -> f32 { if crate::style().light() { VEIL_LIGHT } else { VEIL } }

/// Makes a panel's window ready for its frosted surface: its own corners, no border or blur by Windows.
pub(crate) unsafe fn panel_window(hwnd: HWND) {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    let (square, none) = (1i32, 0xFFFF_FFFEu32); // DWMWCP_DONOTROUND, DWMWA_COLOR_NONE
    DwmSetWindowAttribute(hwnd, 33, &square as *const i32 as _, 4);
    winrust_common::style::set_glass(hwnd, 0, None);
    DwmSetWindowAttribute(hwnd, 34, &none as *const u32 as _, 4);
    adopt(hwnd);
}

/// A colour of the style as what lies on the frosted panel: the shades between the ground and the text (cards, hovers,
/// lines) and those with a tint of the accent are that much text or accent colour over the glass, and the ground itself is
/// nothing at all. None: a colour of its own, which stays solid.
pub(crate) fn see_through(c: u32, ground: u32, text: u32, accent: u32) -> Option<(u32, f32)> {
    let v = |c: u32| [(c & 255) as f32, (c >> 8 & 255) as f32, (c >> 16 & 255) as f32];
    let (g, dot) = (v(ground), |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2]);
    let from = |c: u32| { let c = v(c); [c[0] - g[0], c[1] - g[1], c[2] - g[2]] };
    let (d, t, a) = (from(c), from(text), from(accent));
    // d = i * t + k * a, the best fit over the three channels
    let (tt, aa, ta, dt, da) = (dot(t, t), dot(a, a), dot(t, a), dot(d, t), dot(d, a));
    let det = tt * aa - ta * ta;
    let (i, k) = if det.abs() < 1.0 { (dt / tt.max(1.0), 0.0) } else { ((dt * aa - da * ta) / det, (da * tt - dt * ta) / det) };
    let miss = (0..3).map(|n| (d[n] - i * t[n] - k * a[n]).abs()).fold(0.0, f32::max);
    let (i, k) = (i.max(0.0), k.max(0.0));
    let sum = i + k;
    if miss > 6.0 || sum > 0.96 {
        return None;
    }
    if sum < 0.004 {
        return Some((text, 0.0));
    }
    Some((mix(text, accent, k / sum), sum))
}

/// The radius of a box whose corners have this diameter: the cards on the frosted panels are rounder, as the panels are.
pub(crate) fn corner(diameter: i32) -> f32 {
    diameter.max(0) as f32 / if crate::style().islands() { 1.3 } else { 2.0 }
}

/// What `fill` puts on a frosted panel for the colour `c` of the style: see `see_through`.
pub(crate) fn on_frost(c: u32) -> (u32, f32) {
    if !style().islands() {
        return (c, 1.0);
    }
    let p = pal();
    see_through(c, p.bg, p.text, p.accent).unwrap_or((c, 1.0))
}

/// Three box blurs along the lines of a picture of `w` columns, which comes back turned (its columns are lines).
fn blur_and_turn(px: &[[f32; 3]], w: usize, h: usize) -> Vec<[f32; 3]> {
    let (r, n) = (REACH, (2 * REACH + 1) as f32);
    let mut out = vec![[0.0; 3]; px.len()];
    let mut line = vec![[0.0; 3]; w];
    for y in 0..h {
        let mut from = px[y * w..(y + 1) * w].to_vec();
        for _ in 0..3 {
            for (x, to) in line.iter_mut().enumerate() {
                *to = [0.0; 3];
                for d in -r..=r {
                    let p = from[(x as i32 + d).clamp(0, w as i32 - 1) as usize];
                    (0..3).for_each(|c| to[c] += p[c] / n);
                }
            }
            from.copy_from_slice(&line);
        }
        for (x, p) in from.iter().enumerate() {
            out[x * h + y] = *p;
        }
    }
    out
}

/// The picture `px` of the screen area `cap`, shrunk to cells of `f` px that cover `scene`: its colours as numbers.
fn shrink(px: &[u32], cap: Area, scene: Area, f: i32, (lw, lh): (i32, i32)) -> Vec<[f32; 3]> {
    let (cw, ch) = (cap.right - cap.left, cap.bottom - cap.top);
    let step = (f / 4).max(1) as usize;
    let mut out = Vec::with_capacity((lw * lh) as usize);
    for y in 0..lh {
        for x in 0..lw {
            let (mut sum, mut n) = ([0u32; 3], 0);
            for dy in (0..f).step_by(step) {
                let sy = (scene.top - cap.top + y * f + dy).clamp(0, ch - 1); // the edge of the screen goes on past it
                for dx in (0..f).step_by(step) {
                    let p = px[(sy * cw + (scene.left - cap.left + x * f + dx).clamp(0, cw - 1)) as usize];
                    (0..3).for_each(|c| sum[c] += p >> (16 - 8 * c) & 255);
                    n += 1;
                }
            }
            out.push(sum.map(|s| s as f32 / n as f32));
        }
    }
    out
}

/// The frosted surface, 0xFFRRGGBB: `small` stretched to `w` x `h` px (it reaches `m` px past every edge), under the veil.
fn pane(small: &[[f32; 3]], (lw, lh): (i32, i32), f: i32, m: i32, (w, h): (i32, i32), ground: [f32; 3], light: bool) -> Vec<u32> {
    let at = |v: i32, max: i32| {
        let u = ((v + m) as f32 + 0.5) / f as f32 - 0.5;
        let i = (u.floor() as i32).clamp(0, max - 2);
        (i as usize, (u - i as f32).clamp(0.0, 1.0))
    };
    let xs: Vec<_> = (0..w).map(|x| at(x, lw)).collect();
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let (y0, ky) = at(y, lh);
        let sheen = if light { 0.0 } else { 7.0 * (1.0 - y as f32 / h as f32) };
        for (x, &(x0, kx)) in xs.iter().enumerate() {
            let cell = |x: usize, y: usize| small[y * lw as usize + x];
            let (a, b, c, d) = (cell(x0, y0), cell(x0 + 1, y0), cell(x0, y0 + 1), cell(x0 + 1, y0 + 1));
            let p: [f32; 3] = std::array::from_fn(|n| (a[n] * (1.0 - kx) + b[n] * kx) * (1.0 - ky) + (c[n] * (1.0 - kx) + d[n] * kx) * ky);
            let grey = p[0] * 0.3 + p[1] * 0.59 + p[2] * 0.11;
            // a grain of under one step of colour: a wide blur shows bands otherwise
            let grain = ((x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77)).wrapping_mul(0xC2B2_AE3D) >> 24;
            let grain = grain as f32 / 255.0;
            let c = |n: usize| {
                let vivid = (grey + (p[n] - grey) * 1.4).clamp(0.0, 255.0);
                (vivid * (1.0 - veil()) + ground[n] * veil() + sheen + grain).clamp(0.0, 255.0) as u32
            };
            out.push(0xFF00_0000 | c(0) << 16 | c(1) << 8 | c(2));
        }
    }
    out
}

/// A thin line along the edge, brighter at the top.
fn rim(px: &mut [u32], w: i32, h: i32, radius: i32, light: bool) {
    let edge = [0.0, 0.0, w as f32, h as f32];
    let line = crate::sc(1).max(1) as f32;
    for y in 0..h {
        let near_y = y.min(h - 1 - y);
        let k = if light { 0.75 } else { 0.19 - 0.10 * y as f32 / h as f32 };
        for x in 0..w {
            let near_x = x.min(w - 1 - x);
            if near_x.min(near_y) > line as i32 && (near_x > radius || near_y > radius) {
                continue;
            }
            let d = crate::isles::distance(x as f32 + 0.5, y as f32 + 0.5, edge, radius as f32);
            let a = (d + line + 0.5).clamp(0.0, 1.0) * k;
            if a > 0.0 {
                let p = &mut px[(y * w + x) as usize];
                *p = 0xFF00_0000 | mix(*p & 0xFF_FFFF, 0xFF_FFFF, a);
            }
        }
    }
}

/// The frosted surface of the panel `hwnd` in `frame`, made anew only when the panel moved, grew or got another picture.
pub(super) unsafe fn base(hwnd: HWND, frame: &mut [u32], w: i32, h: i32, radius: i32) {
    let (id, light) = (hwnd as isize, style().light());
    let mut wr: RECT = std::mem::zeroed();
    GetWindowRect(hwnd, &mut wr);
    if let Some((x, y)) = HOME.get() {
        (wr.left, wr.top) = (x, y);
    }
    let (f, m) = (crate::sc(8).max(4), crate::sc(56));
    let (vx, vy) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
    let (vr, vb) = (vx + GetSystemMetrics(SM_CXVIRTUALSCREEN), vy + GetSystemMetrics(SM_CYVIRTUALSCREEN));
    let scene = Area { left: wr.left - m, top: wr.top - m, right: wr.left + w + m, bottom: wr.top + h + m };
    let left = scene.left.clamp(vx, vr - 1);
    let top = scene.top.clamp(vy, vb - 1);
    let need = Area { left, top, right: scene.right.clamp(left + 1, vr), bottom: scene.bottom.clamp(top + 1, vb) };
    let (have, shown) = CACHE.with_borrow_mut(|c| {
        c.retain(|&k, _| k == id || IsWindow(k as HWND) != 0); // closed windows: each keeps its pictures
        let e = c.entry(id).or_default();
        let covers = !e.cap_px.is_empty() && e.cap.left <= need.left && e.cap.right >= need.right && e.cap.top <= need.top && e.cap.bottom >= need.bottom;
        (covers, e.shown)
    });
    if !have {
        let t0 = std::time::Instant::now();
        let px = grab_for(hwnd, shown, need);
        trace("frost-capture", t0, need.right - need.left, need.bottom - need.top);
        CACHE.with_borrow_mut(|c| keep(c.entry(id).or_default(), need, px));
    }
    CACHE.with_borrow_mut(|c| {
        let e = c.entry(id).or_default();
        let key = Key { serial: e.serial, x: scene.left, y: scene.top, w, h, radius, mat: Mat::Panel as u8, light, ..Key::default() };
        if e.key != key || e.baked.len() != frame.len() {
            let t0 = std::time::Instant::now();
            let (lw, lh) = (((w + 2 * m) / f + 2).max(2), ((h + 2 * m) / f + 2).max(2));
            let small = shrink(&e.cap_px, e.cap, scene, f, (lw, lh));
            let turned = blur_and_turn(&small, lw as usize, lh as usize);
            let small = blur_and_turn(&turned, lh as usize, lw as usize);
            let bg = pal().bg;
            let ground = [(bg & 255) as f32, (bg >> 8 & 255) as f32, (bg >> 16 & 255) as f32]; // COLORREF: red is the low byte
            e.baked = pane(&small, (lw, lh), f, m, (w, h), ground, light);
            rim(&mut e.baked, w, h, radius, light);
            e.spans = cut(&mut e.baked, w, h, radius);
            e.key = key;
            trace("frost", t0, w, h);
        }
        frame.copy_from_slice(&e.baked);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUND: u32 = 0x1C_14_14;
    const TEXT: u32 = 0xFA_F4_F5;
    const ACCENT: u32 = 0xFF_7E_8F;

    fn seen(c: u32) -> Option<(u32, f32)> { see_through(c, GROUND, TEXT, ACCENT) }

    #[test]
    fn shades_of_the_style_let_the_glass_through() {
        let (ink, a) = seen(mix(GROUND, TEXT, 0.06)).unwrap();
        assert!((a - 0.06).abs() < 0.02 && ink >> 16 > 0xF0, "{ink:06x} {a}");
        assert!(seen(GROUND).unwrap().1 < 0.01, "the ground is the glass itself");
        let (ink, a) = seen(mix(GROUND, ACCENT, 0.3)).unwrap();
        assert!((a - 0.3).abs() < 0.03 && (ink >> 8 & 255) < 0x98, "{ink:06x} {a}");
    }

    #[test]
    fn colours_of_their_own_stay_solid() {
        assert_eq!(seen(ACCENT), None);
        assert_eq!(seen(TEXT), None);
        assert_eq!(seen(0x30_30_E0), None, "red");
    }

    #[test]
    fn a_plain_picture_stays_plain_under_the_blur() {
        let px = vec![[40.0, 80.0, 120.0]; 12 * 9];
        let out = blur_and_turn(&blur_and_turn(&px, 12, 9), 9, 12);
        assert!(out.iter().all(|p| (0..3).all(|c| (p[c] - px[0][c]).abs() < 0.01)));
    }

    #[test]
    fn the_blur_turns_twice_back_to_the_same_way_up() {
        let mut px = vec![[0.0; 3]; 40 * 30];
        px[5 * 40 + 30] = [255.0; 3];
        let out = blur_and_turn(&blur_and_turn(&px, 40, 30), 30, 40);
        let top = (0..out.len()).max_by(|&a, &b| out[a][0].total_cmp(&out[b][0])).unwrap();
        assert!((top % 40).abs_diff(30) <= 1 && (top / 40).abs_diff(5) <= 1, "{} {}", top % 40, top / 40);
    }
}
