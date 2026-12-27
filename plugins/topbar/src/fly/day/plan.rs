//! Where each part of the day panel is, in logical px. The panel is as tall as what it lists; when the screen has less room
//! than that, the lists get shorter first, then the timer and the track go.

use super::*;

pub(in crate::fly) const W: i32 = 456;
pub(in crate::fly) const M: i32 = 17; // the margin
const HEAD_H: i32 = 80; // the greeting and the clock
pub(in crate::fly) const MEDIA_H: i32 = 116;
pub(in crate::fly) const TIMER_H: i32 = 52;
pub(in crate::fly) const TABS_H: i32 = 36;
const ROW_DY: i32 = 46; // a row of the list
const EVENT_DY: i32 = 40;
const WEEK_DY: i32 = 40;
const NOTE_H: i32 = 28; // the line over the reminders of another day
const FIELD_H: i32 = 36;

/// What the panel has to show.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::fly) struct Want {
    pub media: bool,
    pub timer: bool,
    pub rows: i32,   // of the list under the tabs
    pub weeks: i32,  // of the month
    pub line: bool,  // the line over the reminders
    pub events: i32, // the reminders of the day
}

/// The upper edges of the parts, and the panel's height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::fly) struct Plan {
    pub media: Option<i32>,
    pub timer: Option<i32>,
    pub tabs: i32,
    pub rows: i32,
    pub month: i32,
    pub days: i32,
    pub line: Option<i32>,
    pub events: i32,
    pub field: i32,
    pub h: i32,
    of: Want,
}

pub(super) fn layout(of: Want) -> Plan {
    let mut y = HEAD_H;
    let mut part = |on: bool, h: i32| {
        let top = y;
        if on { y += h; }
        on.then_some(top)
    };
    let media = part(of.media, MEDIA_H + 10);
    let timer = part(of.timer, TIMER_H + 9);
    let tabs = y;
    let rows = tabs + TABS_H + 10;
    let month = rows + ROW_DY * of.rows + 12;
    let days = month + 56;
    let under = days + WEEK_DY * of.weeks + 8;
    let line = of.line.then_some(under);
    let events = under + if of.line { NOTE_H } else { 0 };
    let field = events + EVENT_DY * of.events + if of.events > 0 { 6 } else { 0 };
    Plan { media, timer, tabs, rows, month, days, line, events, field, h: field + FIELD_H + M, of }
}

/// `most`, cut to what `room` takes.
pub(super) fn fitted(mut most: Want, room: i32) -> Want {
    let cuts: [fn(&mut Want); 6] = [
        |w| w.events = w.events.min(2), |w| w.rows = w.rows.min(2), |w| w.events = w.events.min(1),
        |w| w.rows = w.rows.min(1), |w| w.timer = false, |w| w.media = false,
    ];
    for cut in cuts {
        if layout(most).h <= room { break; }
        cut(&mut most);
    }
    most
}

impl Plan {
    /// Row `i` of the list; an open notification has all the rows.
    pub(in crate::fly) fn row(&self, i: usize, open: bool) -> RECT {
        let top = self.rows + ROW_DY * i as i32;
        r(M, top, W - M, if open { self.rows + ROW_DY * self.of.rows - 4 } else { top + 44 })
    }
    pub(in crate::fly) fn row_x(&self, i: usize) -> RECT {
        let top = self.rows + ROW_DY * i as i32;
        r(W - M - 32, top + 8, W - M - 4, top + 36)
    }
    pub(in crate::fly) fn tab(&self, i: i32) -> RECT {
        let w = (W - 2 * M - 6) / TABS as i32;
        r(M + 3 + w * i, self.tabs + 3, M + 3 + w * (i + 1), self.tabs + TABS_H - 3)
    }
    /// The cell of the day at place `i` of the weeks in view.
    pub(in crate::fly) fn cell(&self, i: i32) -> RECT {
        let (x, y) = (M + (W - 2 * M) * (2 * (i % 7) + 1) / 14, self.days + WEEK_DY * (i / 7));
        r(x - 18, y, x + 18, y + 36)
    }
    pub(in crate::fly) fn event(&self, i: i32) -> RECT { r(M, self.events + EVENT_DY * i, W - M, self.events + EVENT_DY * i + 35) }
    pub(in crate::fly) fn event_x(&self, i: i32) -> RECT { r(W - M - 31, self.events + EVENT_DY * i + 4, W - M - 4, self.events + EVENT_DY * i + 31) }

    pub(in crate::fly) fn play(&self, j: i32) -> Option<RECT> {
        let (x, y) = (M + 263 + 48 * (j - 1), self.media? + 88);
        Some(r(x - 17, y - 17, x + 17, y + 17))
    }
    /// The line of the track, as high as a finger needs it.
    pub(in crate::fly) fn track(&self) -> Option<RECT> { self.media.map(|y| r(M + 118, y + 53, W - M - 12, y + 69)) }
    pub(in crate::fly) fn chip(&self, i: usize) -> Option<RECT> {
        let (a, b) = [(160, 216), (222, 284), (292, 410)][i];
        self.timer.map(|y| r(M + a, y + 9, M + b, y + 43))
    }

    pub(in crate::fly) fn fold(&self) -> RECT { r(M, self.month, M + 200, self.month + 32) }
    pub(in crate::fly) fn turn(&self, next: bool) -> RECT { let l = W - M - if next { 30 } else { 60 }; r(l, self.month + 1, l + 30, self.month + 31) }
    pub(in crate::fly) fn today(&self) -> Option<RECT> { self.line.map(|y| r(W - M - 90, y - 2, W - M, y + 24)) }

    pub(in crate::fly) fn field(&self) -> RECT { r(M, self.field, W - M, self.field + FIELD_H) }
    pub(in crate::fly) fn input_add(&self) -> RECT { r(M + 4, self.field + 3, M + 34, self.field + 33) }
    pub(in crate::fly) fn input_time(&self) -> (i32, i32) { (W - M - 33, self.field + 3) }
    pub(in crate::fly) fn input_every(&self) -> RECT {
        let right = W - M - 35;
        r(right - if every_label(REM_EVERY.get()).is_empty() { 30 } else { 92 }, self.field + 3, right, self.field + 33)
    }
    pub(in crate::fly) fn input_text(&self) -> RECT { RECT { right: self.input_every().left - sc(4), ..r(M + 26, self.field + 3, 0, self.field + 33) } }

    /// Left to right, and the upper and lower edges, of what the wheel turns: the list, and the days with their reminders.
    pub(in crate::fly) fn list_area(&self) -> (i32, i32, i32) { (W, self.rows, self.month) }
    pub(in crate::fly) fn events_area(&self) -> (i32, i32, i32) { (W, self.month, self.h) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST: Want = Want { media: true, timer: true, rows: 3, weeks: 6, line: true, events: 3 };

    #[test]
    fn the_panel_gets_shorter_with_the_room() {
        assert_eq!(fitted(MOST, 4000), MOST);
        let mut last = layout(MOST).h;
        for room in (560..last).rev().step_by(20) {
            let cut = fitted(MOST, room);
            let h = layout(cut).h;
            assert!(h <= last && cut.rows > 0 && cut.events > 0, "{room}");
            assert!(h <= room || !cut.media, "{room}: {h}");
            last = h;
        }
        assert!(layout(fitted(Want { weeks: 1, ..MOST }, 680)).h <= 680); // a 1080 px screen at 150%
    }

    #[test]
    fn parts_follow_each_other() {
        for of in [MOST, Want { media: false, timer: false, line: false, events: 0, rows: 1, weeks: 1 }] {
            let p = layout(of);
            let tops: Vec<i32> = [p.media, p.timer, Some(p.tabs), Some(p.rows), Some(p.month), Some(p.days), p.line, Some(p.events)].into_iter().flatten().collect();
            assert!(tops.is_sorted_by(|a, b| a < b) && p.events <= p.field && p.field + FIELD_H < p.h);
            assert!(p.cell(7 * of.weeks - 1).bottom < p.event(0).top);
            assert!(p.input_text().right < p.input_every().left && p.input_every().right <= sc(p.input_time().0));
        }
    }
}
