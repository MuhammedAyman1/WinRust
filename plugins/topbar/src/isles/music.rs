//! What plays, on an island of its own: the cover (or the player's icon), the track, and previous, play / pause, next.
//! It stands in the free room between the widgets and the app buttons and takes only what is free there: nothing else on the
//! bar moves when the music starts. With little room the name goes first, then the picture, then the buttons beside play.
//! A bar that hugs its content has no such room, and no player. A hairline along its lower edge says how far the track is,
//! if the player tells Windows (those of `by_buttons.rs` do not).
use super::*;
use std::sync::Mutex;

pub(crate) const OPEN: i32 = -44; // the picture and the name: a click shows the player
pub(crate) const PREV: i32 = -45;
pub(crate) const PLAY: i32 = -46;
pub(crate) const NEXT: i32 = -47;

// logical px
const END: i32 = 8; // between the island's end and what is on it
const ART: i32 = 24;
const AIR: i32 = 8; // around the name
const KEY: i32 = 28; // a button
const NAME: (i32, i32) = (48, 180); // the least of the name that is worth showing, and the most it takes
const LINE: (i32, u32) = (16, rgb(34, 177, 76)); // the line of the time: how far from the island's ends it stays, its colour
const KEPT_MS: u64 = 5 * 60_000; // paused music stays this long

#[derive(Clone)]
struct Track {
    title: String,
    artist: String,
    playing: bool,
    app: String,
    window: isize,
    time: (i64, i64, u64), // ms: where it was, how long it is (0: not known), and when that was
}

impl Track {
    /// What of it the island shows, but for the line, which moves by itself.
    fn face(&self) -> (&str, &str, bool, &str, isize) {
        (&self.title, &self.artist, self.playing, &self.app, self.window)
    }

    /// How much of it has played at `now`, 0 to 1.
    fn part(&self, now: u64) -> f32 {
        let (pos, len, at) = self.time;
        let moved = if self.playing { now.saturating_sub(at) as i64 } else { 0 };
        if len <= 0 { 0.0 } else { (pos + moved).clamp(0, len) as f32 / len as f32 }
    }
}

static SHOWN: Mutex<Option<Track>> = Mutex::new(None);
static PLAYED: Mutex<(String, u64)> = Mutex::new((String::new(), 0)); // the player that was heard last, and when

/// Whether what `app` plays is shown at `now`: while it plays, and for a while after.
fn stays(last: &mut (String, u64), app: &str, playing: bool, now: u64) -> bool {
    if playing {
        *last = (app.into(), now);
    }
    playing || last.0 == app && now.saturating_sub(last.1) < KEPT_MS
}

/// `quick::MEDIA` was read again (on any thread): the island follows.
pub(crate) fn note() {
    let media = if style().islands() && opt(Opt::NoMusic) == 0 { crate::quick::MEDIA.lock().unwrap().clone() } else { None };
    let new = media.filter(|m| !m.title.trim().is_empty() && stays(&mut PLAYED.lock().unwrap(), &m.app_id, m.playing, crate::quick::wall_ms()))
        .map(|m| Track { title: m.title, artist: m.artist, playing: m.playing, app: m.app_id, window: m.window, time: (m.pos, m.len, m.at) });
    let mut shown = SHOWN.lock().unwrap();
    let same = shown.as_ref().map(Track::face) == new.as_ref().map(Track::face);
    *shown = new;
    if !same {
        repaint();
    }
}

fn repaint() {
    unsafe { InvalidateRect(BAR.load(Relaxed) as HWND, null(), 0) };
}

/// Once a second. Windows reports what its players do; the slow poll is only a net under that.
pub(crate) fn tick() {
    if style().islands() && opt(Opt::NoMusic) == 0 {
        crate::quick::by_buttons::watch();
        if TICK.get().is_multiple_of(6) {
            crate::island::watch_media();
            crate::quick::poll_media();
        }
    }
    note();
    // the line is some 250 px long: only a step that can be seen is worth a repaint
    thread_local! { static STEP: Cell<i32> = const { Cell::new(0) }; }
    let step = SHOWN.lock().unwrap().as_ref().map_or(0, |t| (t.part(crate::quick::wall_ms()) * 300.0) as i32);
    if STEP.replace(step) != step {
        repaint();
    }
}

/// What fits in `room` px for a name `name` px long: whether there is a picture, the name's width and how many buttons.
fn pieces(room: i32, name: i32, px: impl Fn(i32) -> i32) -> Option<(bool, i32, i32)> {
    let keys = |n: i32| 2 * px(END) + n * px(KEY);
    let free = room - keys(3) - px(ART);
    let text = name.min(free - 2 * px(AIR));
    if name > 0 && text >= name.min(px(NAME.0)) {
        Some((true, text, 3))
    } else if free >= 0 {
        Some((true, 0, 3))
    } else {
        [3, 1].into_iter().find(|&n| keys(n) <= room).map(|n| (false, 0, n))
    }
}

struct Place {
    span: (i32, i32),
    name: (i32, i32),
    art: Option<i32>, // its left end
    keys: i32,        // where the buttons start
    n: i32,
}

impl Place {
    fn key(&self, i: i32) -> (i32, i32) {
        let x = self.keys + i * sc(KEY);
        (x, x + sc(KEY))
    }

    /// The buttons that fit, from the left.
    fn codes(&self) -> &'static [i32] {
        if self.n == 1 { &[PLAY] } else { &[PREV, PLAY, NEXT] }
    }

    fn of(&self, code: i32) -> (i32, i32) {
        self.codes().iter().position(|&c| c == code).map_or((self.span.0, self.keys), |i| self.key(i as i32))
    }
}

/// How wide the title and the artist after it are.
unsafe fn widths(dc: HDC, t: &Track) -> (i32, i32) {
    let [_, f_small, _, f_bold] = bar_fonts();
    let artist = if t.artist.is_empty() { 0 } else { sc(6) + text_size(dc, f_small, &t.artist).0 + sc(2) };
    (text_size(dc, f_bold, &t.title).0 + sc(2), artist)
}

fn place(l: &Layout) -> Option<Place> {
    let shown = SHOWN.lock().unwrap();
    let t = shown.as_ref()?;
    // between the widgets and Start; where that stands at the left, between it and the apps
    let mut from = l.wid.1;
    let mut rooms = Vec::new();
    for (a, b) in row(l) {
        rooms.push((from, a - sc(GAP)));
        from = b + sc(GAP);
    }
    let (x, end) = rooms.into_iter().max_by_key(|r| r.1 - r.0)?;
    let name = unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let (title, artist) = widths(dc, t);
        DeleteDC(dc);
        (title + artist).min(sc(NAME.1))
    };
    let (art, name, n) = pieces(end - x, name, sc)?;
    let art_end = x + sc(END) + if art { sc(ART) } else { 0 };
    let name = if name > 0 { (art_end + sc(AIR), art_end + sc(AIR) + name) } else { (art_end, art_end) };
    let keys = if name.1 > name.0 { name.1 + sc(AIR) } else { art_end };
    Some(Place { span: (x, keys + n * sc(KEY) + sc(END)), name, art: art.then_some(x + sc(END)), keys, n })
}

pub(super) fn span(l: &Layout) -> Option<(i32, i32)> {
    place(l).map(|p| p.span)
}

/// What is at `x`: None beside the island. Its round ends belong to what is next to them.
pub(super) fn hit(l: &Layout, x: i32) -> Option<i32> {
    let p = place(l).filter(|p| x >= p.span.0 && x < p.span.1)?;
    if x < p.keys && p.art.is_some() {
        return Some(OPEN);
    }
    let i = ((x - p.keys).max(0) / sc(KEY)).min(p.n - 1);
    Some(p.codes()[i as usize])
}

pub(crate) fn middle(l: &Layout, code: i32) -> i32 {
    place(l).map_or(l.wid.1, |p| { let (a, b) = p.of(code); (a + b) / 2 })
}

/// The whole name, for the island's own `code`s.
pub(crate) fn tip(code: i32) -> String {
    SHOWN.lock().unwrap().as_ref().filter(|_| (NEXT..=OPEN).contains(&code)).map_or(String::new(), |t| if t.artist.is_empty() { t.title.clone() } else { format!("{} · {}", t.title, t.artist) })
}

pub(crate) unsafe fn click(code: i32) {
    match code {
        PREV => crate::quick::media(0),
        PLAY => crate::quick::media(1),
        NEXT => crate::quick::media(2),
        _ => {
            let Some(t) = SHOWN.lock().unwrap().clone() else { return };
            if let Some(w) = window(&t) { bring(w); }
        }
    }
}

/// The player's window: known, or the one of its app whose title has the track, or any of them.
unsafe fn window(t: &Track) -> Option<HWND> {
    if t.window != 0 {
        return Some(t.window as HWND);
    }
    let of_app = |w: &HWND| crate::quick::media_matches_app(&t.app, &exe_of(*w), &win_aumid(*w));
    let all: Vec<HWND> = BTNS.with_borrow(|b| b.iter().flat_map(|b| b.wins.clone()).collect());
    let all: Vec<HWND> = all.into_iter().filter(of_app).collect();
    all.iter().find(|&&w| win_title(w).contains(t.title.trim())).or(all.first()).copied()
}

pub(crate) unsafe fn paint(dc: HDC, l: &Layout) {
    let Some(p) = place(l) else { return };
    let Some(t) = SHOWN.lock().unwrap().clone() else { return };
    let ([_, f_small, f_glyph, f_bold], ink, hot) = (bar_fonts(), pal(), HOT.get());
    let mid = bar_h() / 2;
    let lit = |code: i32, r: RECT| crate::glow(dc, code, hot == code, r, ink.bg, mix(ink.bg, ink.text, 0.1), r.bottom - r.top); // `fill` takes the corner's diameter
    if let Some(x) = p.art {
        let half = sc(ART) / 2;
        lit(OPEN, RECT { left: x - sc(4), top: mid - half - sc(4), right: p.keys - if p.name.1 > p.name.0 { sc(2) } else { -sc(4) }, bottom: mid + half + sc(4) });
        let art = RECT { left: x, top: mid - half, right: x + 2 * half, bottom: mid + half };
        if t.window != 0 {
            crate::icon_contrast::draw(dc, art.left + sc(1), art.top + sc(1), icon_of(t.window as HWND), sc(ART - 2));
        } else {
            fly::cover_art(dc, art, f_glyph);
        }
    }
    if p.name.1 > p.name.0 {
        let line = |left: i32, right: i32| RECT { left, top: 0, right, bottom: bar_h() };
        let (title, artist) = widths(dc, &t);
        // the title comes first: the artist gets what it leaves
        let cut = (p.name.0 + title).min(p.name.1);
        SelectObject(dc, f_bold);
        text(dc, &t.title, line(p.name.0, cut), ink.text, DT_LEFT);
        if artist > 0 && p.name.1 - cut >= artist.min(sc(30)) {
            SelectObject(dc, f_small);
            text(dc, &t.artist, line(cut + sc(6), p.name.1), mix(ink.dim, ink.text, 0.35), DT_LEFT);
        }
    }
    let (left, bottom) = (p.span.0 + sc(LINE.0), bar_h() - sc(MARGIN) - 1); // on the rim's inner side
    let played = ((p.span.1 - sc(LINE.0) - left) as f32 * t.part(crate::quick::wall_ms())).round() as i32;
    if played > 0 {
        fill(dc, RECT { left, top: bottom - sc(1).max(1), right: left + played, bottom }, LINE.1, 0);
    }
    SelectObject(dc, f_glyph);
    for (i, &code) in p.codes().iter().enumerate() {
        let (a, b) = p.key(i as i32);
        let r = RECT { left: a, top: mid - sc(KEY) / 2, right: b, bottom: mid + sc(KEY) / 2 };
        lit(code, r);
        let glyph = match code { PREV => "\u{E892}", NEXT => "\u{E893}", _ if t.playing => "\u{E769}", _ => "\u{E768}" };
        text(dc, glyph, r, ink.text, DT_CENTER);
    }
}

#[cfg(test)]
pub(super) fn set_test(track: Option<(&str, &str, HWND, i64)>) {
    // paused, or its line would go on while it is looked at
    *SHOWN.lock().unwrap() = track.map(|(title, artist, w, percent)| Track { title: title.into(), artist: artist.into(), playing: false, app: "Test.exe".into(), window: w as isize, time: (percent, 100, 0) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_goes_first_then_the_picture_then_the_buttons_beside_play() {
        let of = |room, name| pieces(room, name, |x| x);
        let all = 2 * END + 3 * KEY + ART;
        assert_eq!(of(400, 150), Some((true, 150, 3)), "no more than it needs");
        assert_eq!(of(all + 2 * AIR + 90, 150), Some((true, 90, 3)));
        assert_eq!(of(all + 2 * AIR + NAME.0, 150), Some((true, NAME.0, 3)));
        assert_eq!(of(all + 2 * AIR + NAME.0 - 1, 150), Some((true, 0, 3)), "two letters say nothing");
        assert_eq!(of(all + 2 * AIR + 20, 20), Some((true, 20, 3)), "a short name fits where a long one does not");
        assert_eq!(of(all - 1, 150), Some((false, 0, 3)));
        assert_eq!(of(2 * END + 3 * KEY - 1, 150), Some((false, 0, 1)));
        assert_eq!(of(2 * END + KEY - 1, 150), None);
        assert_eq!(of(-8, 150), None);
    }

    #[test]
    fn the_line_goes_on_while_it_plays_and_ends_with_the_track() {
        let t = |playing, time| Track { title: String::new(), artist: String::new(), playing, app: String::new(), window: 0, time };
        assert_eq!([1000, 51_000, 101_000, 900_000].map(|now| t(true, (0, 100_000, 1000)).part(now)), [0.0, 0.5, 1.0, 1.0]);
        assert_eq!(t(false, (25_000, 100_000, 1000)).part(900_000), 0.25, "paused");
        assert_eq!(t(true, (25_000, 100_000, 5000)).part(1000), 0.25, "the clock was set back");
        assert_eq!(t(true, (0, 0, 1000)).part(9000), 0.0, "the player does not say");
    }

    #[test]
    fn paused_music_stays_for_a_while_and_only_the_player_that_was_heard() {
        let mut last = (String::new(), 0);
        assert!(!stays(&mut last, "a", false, 10), "a tab that has not played yet");
        assert!(stays(&mut last, "a", true, 1000));
        assert!(stays(&mut last, "a", false, 1000 + KEPT_MS - 1) && !stays(&mut last, "b", false, 1001));
        assert!(!stays(&mut last, "a", false, 1000 + KEPT_MS));
    }
}
