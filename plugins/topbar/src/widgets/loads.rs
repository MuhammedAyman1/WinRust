//! The built-in widgets on the islands of the Smooth styles: the processor as a chip, its load and a line of the last
//! seconds; memory and graphics as a ring that fills up, amber when there is little left; the network as two rates.
use super::draw::Canvas;
use super::*;

const POINTS: usize = 24; // seconds on the processor's line
static HISTORY_LINE: Mutex<[u8; POINTS]> = Mutex::new([0; POINTS]);
static USED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); // bytes of memory in use

const LINE: i32 = 52; // logical px: the processor's line,
const CHIP: i32 = 18; // its icon,
const RING: i32 = 26; // a ring,
const OUT: i32 = 4; // and how much nearer than a text it may stand to the round end of its island

#[derive(Debug, PartialEq)]
pub(super) enum Load {
    Cpu(u8),
    Ram(u8),
    Gpu(u8),
    Net(String, String),
}

/// The widget behind a built-in text ("RAM 84%"), None for a mod's own.
pub(super) fn parse(s: &str) -> Option<Load> {
    if let Some((down, up)) = s.strip_prefix('\u{2193}').and_then(|r| r.split_once(" \u{2191}")) {
        return Some(Load::Net(down.into(), up.into()));
    }
    let (name, pct) = s.split_once(' ')?;
    let v: u8 = pct.strip_suffix('%')?.parse().ok().filter(|v| *v <= 100)?;
    match name {
        "CPU" => Some(Load::Cpu(v)),
        "RAM" => Some(Load::Ram(v)),
        "GPU" => Some(Load::Gpu(v)),
        _ => None,
    }
}

/// Another second of processor load for the line; true when it looks different now.
pub(super) fn record(pct: u8) -> bool {
    let mut line = HISTORY_LINE.lock().unwrap();
    let before = *line;
    line.rotate_left(1);
    line[POINTS - 1] = pct;
    *line != before
}

pub(super) fn set_used(bytes: u64) {
    USED.store(bytes, std::sync::atomic::Ordering::Relaxed);
}

fn gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64)
}

/// The colour of a ring: the accent, amber when little is left and red when nothing is.
fn ring_color(pct: u8) -> u32 {
    match pct {
        0..80 => pal().accent,
        80..95 => crate::isles::AMBER,
        _ => BAD,
    }
}

impl Load {
    /// The width of its content, the same for every value it can have.
    pub(super) unsafe fn width(&self, dc: HDC) -> i32 {
        let [_, f_small, _, f_bold] = bar_fonts();
        let (bold, small) = (|s: &str| text_size(dc, f_bold, s).0, |s: &str| text_size(dc, f_small, s).0);
        match self {
            Load::Cpu(_) => sc(CHIP + 8) + bold("100%") + sc(8 + LINE),
            Load::Ram(_) => sc(RING - OUT + 8) + bold("100%") + sc(6) + small(&gb(USED.load(std::sync::atomic::Ordering::Relaxed).max(10 << 30))),
            Load::Gpu(_) => sc(RING - OUT + 8) + bold("100%") + sc(6) + small("GPU"),
            Load::Net(..) => 2 * (small("\u{2193}") + sc(3) + bold("999M")) + sc(8),
        }
    }

    /// Paints it in `r`, the island without its padding; `under` is the island's colour.
    pub(super) unsafe fn paint(&self, dc: HDC, r: RECT, under: u32) {
        let [_, f_small, _, f_bold] = bar_fonts();
        let (p, mid) = (pal(), (r.top + r.bottom) as f32 / 2.0);
        let (track, ink, quiet) = (mix(under, p.text, 0.16), mix(p.dim, p.text, 0.45), mix(p.dim, p.text, 0.2));
        let write = |f: HFONT, s: &str, x: i32, c: u32| {
            let w = text_size(dc, f, s).0;
            text(dc, s, RECT { left: x, right: x + w + sc(2), ..r }, c, DT_LEFT);
            x + w
        };
        match self {
            Load::Cpu(pct) => {
                let x = r.left + sc(CHIP + 8);
                write(f_bold, &format!("{pct}%"), x, p.text);
                let Some(cv) = Canvas::on(dc) else { return };
                chip(&cv, r.left as f32 + sc(CHIP) as f32 / 2.0, mid, sc(CHIP) as f32, ink);
                let (left, w, h) = ((x + text_size(dc, f_bold, "100%").0 + sc(8)) as f32, sc(LINE) as f32, sc(14) as f32);
                let line = *HISTORY_LINE.lock().unwrap();
                let pts: Vec<(f32, f32)> = line.iter().enumerate().map(|(i, &v)| (left + w * i as f32 / (POINTS - 1) as f32, mid + h / 2.0 - h * v as f32 / 100.0)).collect();
                cv.curve(p.accent, sc(16) as f32 / 10.0, &pts);
            }
            Load::Ram(pct) | Load::Gpu(pct) => {
                let ram = matches!(self, Load::Ram(_));
                let x = write(f_bold, &format!("{pct}%"), r.left + sc(RING - OUT + 8), p.text) + sc(6);
                let more = if ram { gb(USED.load(std::sync::atomic::Ordering::Relaxed)) } else { "GPU".into() };
                write(f_small, &more, x, quiet);
                let Some(cv) = Canvas::on(dc) else { return };
                let (cx, w) = ((r.left - sc(OUT)) as f32 + sc(RING) as f32 / 2.0, sc(28) as f32 / 10.0);
                let d = sc(RING) as f32 - w;
                cv.arc(track, w, cx, mid, d, 0.0, 360.0);
                if *pct > 0 {
                    cv.arc(ring_color(*pct), w, cx, mid, d, -90.0, 3.6 * *pct as f32);
                }
                card(&cv, cx, mid, sc(11) as f32, ink, ram);
            }
            Load::Net(down, up) => {
                let one = text_size(dc, f_small, "\u{2193}").0 + sc(3) + text_size(dc, f_bold, "999M").0;
                for (x, arrow, rate) in [(r.left, "\u{2193}", down), (r.left + one + sc(8), "\u{2191}", up)] {
                    let x = write(f_small, arrow, x, p.accent) + sc(3);
                    write(f_bold, rate, x, p.text);
                }
            }
        }
    }
}

/// A processor in an `s` px box round (cx, cy): a square in a square, three legs on each side.
unsafe fn chip(cv: &Canvas, cx: f32, cy: f32, s: f32, c: u32) {
    let w = (s * 0.075).max(1.0);
    let square = |a: f32| [(cx - a, cy - a), (cx + a, cy - a), (cx + a, cy + a), (cx - a, cy + a)];
    let (body, leg) = (s * 0.3, s * 0.46);
    cv.outline(c, w, &square(body));
    cv.outline(c, w, &square(s * 0.13));
    for k in [-0.18, 0.0, 0.18] {
        let at = s * k;
        cv.line(c, w, cx + at, cy - leg, cx + at, cy - body);
        cv.line(c, w, cx + at, cy + body, cx + at, cy + leg);
        cv.line(c, w, cx - leg, cy + at, cx - body, cy + at);
        cv.line(c, w, cx + body, cy + at, cx + leg, cy + at);
    }
}

/// A memory module (`ram`) or a graphics card, `s` px wide.
unsafe fn card(cv: &Canvas, cx: f32, cy: f32, s: f32, c: u32, ram: bool) {
    let (w, hw, hh) = ((s * 0.1).max(1.0), s * 0.5, s * 0.3);
    cv.outline(c, w, &[(cx - hw, cy - hh), (cx + hw, cy - hh), (cx + hw, cy + hh), (cx - hw, cy + hh)]);
    if ram {
        for k in [-0.22, 0.0, 0.22] {
            cv.line(c, w, cx + s * k, cy - s * 0.08, cx + s * k, cy + s * 0.08);
        }
    } else {
        cv.arc(c, w, cx, cy, s * 0.26, 0.0, 360.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_texts_are_loads_and_a_mods_own_are_not() {
        assert_eq!(parse("RAM 84%"), Some(Load::Ram(84)));
        assert_eq!(parse("CPU 100%"), Some(Load::Cpu(100)));
        assert_eq!(parse("GPU 0%"), Some(Load::Gpu(0)));
        assert_eq!(parse("\u{2193}34K \u{2191}2K"), Some(Load::Net("34K".into(), "2K".into())));
        for s in ["12:30", "CPU 9%\nRAM 7%", "Mod 50%", "CPU 180%", "CPU", "\u{2193}34K"] {
            assert_eq!(parse(s), None, "{s}");
        }
    }

    #[test]
    fn the_line_moves_with_the_load_and_rests_with_it() {
        assert!((1..=POINTS as u8).all(record));
        assert!((0..POINTS).filter(|_| record(30)).count() >= POINTS - 1);
        assert!(!record(30));
    }

    #[test]
    fn a_full_ring_warns() {
        assert_eq!((ring_color(41), ring_color(84), ring_color(99)), (pal().accent, crate::isles::AMBER, BAD));
        assert_eq!(gb(27 << 30), "27.0 GB");
    }
}
