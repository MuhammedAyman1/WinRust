//! The islands style's day panel, under the clock: a greeting, what plays, a timer, the copied things, what is to do and
//! the notifications in one list, the week or the whole month, and the picked day's reminders with the field for a new one.
//! It has the calendar's data (calendar.rs, rem_rows.rs, quick_time.rs) in a layout of its own.

use super::*;
use crate::rem::Rem;

mod plan;
mod words;
pub(super) use plan::{MEDIA_H, M, Plan, TABS_H, TIMER_H, W, Want};
use plan::{fitted, layout};
pub(super) use words::{clock, date, greeting, weekdays};

type Date = (i32, i32, i32);
pub(super) const TABS: usize = 3; // the copied things, what is to do, the notifications

#[derive(Clone, PartialEq)]
pub(super) struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub at: i64, // s
    pub len: i64,
}

/// A day of the weeks in view.
#[derive(Clone, PartialEq)]
pub(super) struct Cell7 {
    pub place: i32,
    pub date: Date,
    pub dots: usize, // its reminders, 3 at most
    pub mark: Option<crate::days::Day>,
    pub small: Option<String>, // its name in the user's file, or its lunar day
}

/// What the panel shows besides the calendar's page.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Look {
    pub time: String,
    pub track: Option<Track>,
    pub timer: u64, // s left, 0 = none
    pub tab: u8,
    pub first: usize, // the topmost row in view of the first two lists
    pub whole: bool,
    pub want: Want,
    pub cells: Vec<Cell7>,
    pub todo: Vec<(usize, Rem)>, // in view, with their places in the whole list
    pub copies: Vec<(usize, crate::hist::Row)>,
    pub counts: [usize; TABS],
}

thread_local! {
    static TAB: Cell<u8> = const { Cell::new(2) };
    static WHOLE: Cell<bool> = const { Cell::new(false) };
    static FIRST: Cell<usize> = const { Cell::new(0) }; // of the first two lists; the notifications have their own
    static WHEEL: Cell<i32> = const { Cell::new(0) };
}

/// This panel is the calendar now (not the month alone, which the island's date opens).
pub(super) fn on() -> bool { style().islands() && !CAL_MINI.get() }
pub(super) fn whole() -> bool { WHOLE.get() }

/// The panel opens, on the notifications if there are any.
pub(super) fn opened() {
    if !on() { return; }
    WHOLE.set(false);
    FIRST.set(0);
    let notes = crate::notif::LIST.lock().unwrap().as_ref().is_some_and(|l| !l.is_empty());
    TAB.set(if notes { 2 } else if !crate::rem::all().is_empty() { 1 } else { 0 });
    crate::quick::poll_media();
    refresh_calendar();
}

fn weeks() -> i32 {
    let (y, m) = CAL.get();
    let (first, days) = cal_grid(y, m);
    if whole() { (first + days + 6) / 7 } else { 1 }
}

/// The most that fits on the screen.
fn most() -> Want {
    let px = match BAR_ROOM.get() { 0 => unsafe { crate::pop_room() }, other => other };
    let media = crate::quick::MEDIA.lock().unwrap().is_some();
    let all = Want { media, timer: true, rows: crate::notif::ROWS as i32, weeks: weeks(), line: true, events: REM_ROWS as i32 };
    fitted(all, (px as f32 / crate::display_scale()) as i32)
}

/// How many notifications and how many reminders of the day the calendar shows at once.
pub(super) fn rows_max() -> usize { if on() { most().rows as usize } else { crate::notif::ROWS } }
pub(super) fn events_max() -> usize { if on() { most().events as usize } else { REM_ROWS } }

/// The days of the week the picked one is in, from Monday.
pub(super) fn week() -> [Date; 7] {
    let picked = pick_day();
    let back = (cal_grid(picked.0, picked.1).0 + picked.2 - 1) % 7;
    let mut day = (0..back).fold(picked, |d, _| cal_keys::step(d, VK_LEFT).unwrap_or(d));
    std::array::from_fn(|i| {
        if i > 0 { day = cal_keys::step(day, VK_RIGHT).unwrap_or(day); }
        day
    })
}

pub(super) fn pick(day: Date) {
    CAL.set((day.0, day.1));
    SELDAY.set(day);
    REM_PAST.set(false);
}

pub(super) fn turn_week(next: bool) {
    pick(cal_keys::step(pick_day(), if next { VK_DOWN } else { VK_UP }).unwrap_or_else(pick_day));
}

fn cells() -> Vec<Cell7> {
    let (y, m) = CAL.get();
    let (first, days) = cal_grid(y, m);
    let all: Vec<(i32, Date)> = if whole() { (1..=days).map(|d| (first + d - 1, (y, m, d))).collect() } else { (0..).zip(week()).collect() };
    all.into_iter().map(|(place, date)| {
        let mark = crate::days::on(date);
        let small = mark.as_ref().map(|x| x.label.clone()).filter(|l| !l.is_empty()).or_else(|| lunar_ui().and_then(|tw| lunar_day(date.0, date.1, date.2, tw)));
        Cell7 { place, date, dots: crate::rem::on_day(date).len().min(3), mark, small }
    }).collect()
}

fn track() -> Option<Track> {
    let m = crate::quick::MEDIA.lock().unwrap();
    let m = m.as_ref()?;
    let moved = if m.playing { crate::quick::wall_ms().saturating_sub(m.at) as i64 } else { 0 };
    let len = m.len.max(0);
    Some(Track { title: m.title.clone(), artist: m.artist.clone(), playing: m.playing, at: (m.pos + moved).clamp(0, len) / 1000, len: len / 1000 })
}

/// For the page `calendar.rs` puts together: `notes` of all the notifications, `events` of the day in view.
pub(super) fn look(notes: usize, events: usize) -> Look {
    if !on() { return Look::default(); }
    let most = most();
    let todo = crate::rem::all();
    let counts = [crate::hist::count(), todo.len(), notes];
    let tab = TAB.get();
    let total = counts[tab as usize];
    let first = FIRST.get().min(total.saturating_sub(most.rows as usize));
    FIRST.set(first);
    let rows = if tab == 2 && READING.get().is_some() { most.rows } else { most.rows.min(total as i32).max(1) };
    let n = crate::rem::now();
    let picked = pick_day();
    let line = REM_PAST.get() || picked != (n.0, n.1, n.2) || crate::days::on(picked).is_some();
    let view = |on: u8| if tab == on { rows as usize } else { 0 };
    Look {
        time: unsafe { crate::clock_texts() }.0,
        track: track().filter(|_| most.media),
        timer: match crate::island::timer() { 0 => 0, end => end.saturating_sub(unsafe { now_ms() }).div_ceil(1000) },
        tab, first, whole: whole(), cells: cells(), counts,
        want: Want { rows, line, events: events as i32, ..most },
        todo: todo.into_iter().enumerate().skip(first).take(view(1)).collect(),
        copies: crate::hist::rows(first, view(0)),
    }
}

pub(super) fn plan() -> Plan { layout(calendar_page().own.want) }
pub(super) fn size() -> (i32, i32) { (W, plan().h) }

/// What the timer's buttons do: more minutes, or, while it runs, the last one stops it.
pub(super) fn chips(running: bool) -> [Act; 3] { [Act::Timer(5), Act::Timer(15), Act::Timer(if running { 0 } else { 25 })] }

pub(super) fn gear() -> RECT { r(W - M - 34, 27, W - M - 4, 57) }

pub(super) fn rects() -> Vec<(RECT, Act)> {
    let page = calendar_page();
    let (p, own) = (plan(), &page.own);
    let mut v = vec![(gear(), Act::BarSettings), (p.fold(), Act::Fold), (p.turn(false), Act::CalPrev), (p.turn(true), Act::CalNext)];
    v.extend((0..3).filter_map(|j| Some((p.play(j)?, Act::Media(j as u8)))));
    v.extend(p.track().filter(|_| own.track.as_ref().is_some_and(|t| t.len > 0)).map(|rc| (rc, Act::Seek)));
    v.extend(chips(own.timer != 0).into_iter().enumerate().filter_map(|(i, a)| Some((p.chip(i)?, a))));
    v.extend((0..TABS as u8).map(|i| (p.tab(i as i32), Act::DayTab(i))));
    match own.tab {
        0 => v.extend(own.copies.iter().enumerate().flat_map(|(i, c)| [(p.row(i, false), Act::Copy(c.0)), (p.row_x(i), Act::CopyDel(c.0))])),
        1 => v.extend(own.todo.iter().enumerate().map(|(i, t)| (p.row_x(i), Act::TodoDel(t.0)))),
        _ => v.extend(page.notes.iter().flat_map(|l| note_cards(l, W)).flat_map(|(n, rc, x)| [(rc, Act::NoteOpen(n.id)), (x, Act::Note(n.id))])),
    }
    v.extend(own.cells.iter().map(|c| (p.cell(c.place), if own.whole { Act::CalDay(c.date.2) } else { Act::WeekDay(c.place as u8) })));
    v.extend(p.today().map(|rc| (rc, Act::CalToday)));
    v.extend((0..page.reminders.0.len()).map(|i| (p.event_x(i as i32), Act::RemDel(i))));
    v.extend([(p.input_add(), Act::RemAdd), (p.input_every(), Act::RemEvery)]);
    v
}

pub(super) unsafe fn act(a: Act, x: i32) {
    match a {
        Act::Fold => WHOLE.set(!whole()),
        Act::DayTab(i) => {
            TAB.set(i);
            FIRST.set(0);
            READING.set(None);
        }
        Act::TodoDel(i) => if let Some(r) = crate::rem::all().get(i) { crate::rem::remove(r) },
        Act::Copy(i) => if crate::hist::copy(crate::BAR.load(Relaxed) as HWND, i) { close() },
        Act::CopyDel(i) => crate::hist::forget(i),
        Act::Timer(minutes) => crate::island::set_timer(minutes),
        Act::Seek => if let Some(rc) = plan().track() {
            crate::quick::seek(((x - rc.left) as f32 / (rc.right - rc.left) as f32).clamp(0.0, 1.0));
        },
        _ => {}
    }
}

/// The wheel over the list. true = it was one of the first two.
pub(super) fn wheel_list(delta: i16) -> bool {
    if !on() || TAB.get() == 2 { return false; }
    let mut acc = WHEEL.get();
    let steps = wheel_detents(&mut acc, delta);
    WHEEL.set(acc);
    FIRST.set(FIRST.get().saturating_add_signed(-steps as isize)); // cut to the list by `look`
    if refresh_calendar() { unsafe { InvalidateRect(FH.get(), null(), 0) }; }
    true
}

#[test]
fn a_week_starts_on_monday_and_crosses_months() {
    SELDAY.set((2026, 5, 1)); // a Friday
    assert_eq!(week(), [(2026, 4, 27), (2026, 4, 28), (2026, 4, 29), (2026, 4, 30), (2026, 5, 1), (2026, 5, 2), (2026, 5, 3)]);
    turn_week(true);
    assert_eq!((pick_day(), CAL.get()), ((2026, 5, 8), (2026, 5)));
    turn_week(false);
    turn_week(false);
    assert_eq!((pick_day(), CAL.get()), ((2026, 4, 24), (2026, 4)));
    SELDAY.set((0, 0, 0));
}
