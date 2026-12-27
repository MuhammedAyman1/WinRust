//! The day panel (its layout is in fly/day): the greeting, what plays, the timer, and the days with their reminders.

use super::*;
use crate::fly::day::{self as panel, M, MEDIA_H, Plan, TIMER_H, W};

pub(in crate::fly::draw) unsafe fn day(dc: HDC, f: &Fonts, hot: &dyn Fn(Act) -> bool) {
    let page = calendar_page();
    let (p, own) = (panel::plan(), &page.own);
    head(dc, f, hot, &own.time);
    if let (Some(y), Some(t)) = (p.media, &own.track) {
        track(dc, f, hot, &p, y, t);
    }
    if let Some(y) = p.timer {
        timer(dc, f, hot, &p, y, own.timer);
    }
    lists::paint(dc, f, hot, &p, &page);
    month(dc, f, hot, &p, own);
    events(dc, f, hot, &p, &page);
    SelectObject(dc, f.txt);
}

unsafe fn head(dc: HDC, f: &Fonts, hot: &dyn Fn(Act) -> bool, time: &str) {
    SelectObject(dc, f.big);
    let wide = winrust_common::dwrite::measure_text(dc, time, sc(W), DT_SINGLELINE | DT_NOPREFIX).0;
    let clock = r(M, 20, W - M - 40, 64);
    text(dc, time, clock, pal().text, DT_RIGHT);
    let right = clock.right - wide - sc(12);
    SelectObject(dc, f.head);
    text(dc, &panel::greeting(display_now().wHour, &crate::mac::user_name()), RECT { right, ..r(M, 21, 0, 47) }, pal().text, DT_LEFT);
    SelectObject(dc, f.small);
    text(dc, &panel::date(), RECT { right, ..r(M, 46, 0, 64) }, soft_ink(), DT_LEFT);
    SelectObject(dc, f.glyph);
    glyph_button(dc, "\u{E713}", panel::gear(), hot(Act::BarSettings), soft_ink());
}

unsafe fn track(dc: HDC, f: &Fonts, hot: &dyn Fn(Act) -> bool, p: &Plan, y: i32, t: &panel::Track) {
    let colour = cover::card_colour();
    tint(dc, r(M, y, W - M, y + MEDIA_H), colour, 0.2, 18);
    cover::paint(dc, r(M + 12, y + 12, M + 104, y + 104), f.glyph);
    let (l, right) = (M + 118, W - M - 12);
    SelectObject(dc, f.title);
    text(dc, &t.title, r(l, y + 12, right, y + 34), pal().text, DT_LEFT);
    SelectObject(dc, f.small);
    text(dc, &t.artist, r(l, y + 32, right, y + 50), mix(pal().dim, pal().text, 0.5), DT_LEFT);
    if t.len > 0 {
        let line = r(l, y + 59, right, y + 63);
        wash(dc, line, 0.16, sc(2));
        let bright = mix(colour, pal().text, 0.12);
        let at = line.left + ((line.right - line.left) as i64 * t.at / t.len) as i32;
        tint(dc, RECT { right: at.max(line.left + sc(4)), ..line }, bright, 1.0, 2);
        let (cy, k) = ((line.top + line.bottom) / 2, sc(if hot(Act::Seek) { 6 } else { 5 }));
        tint(dc, RECT { left: at - k, top: cy - k, right: at + k, bottom: cy + k }, bright, 1.0, 6);
        text(dc, &panel::clock(t.at), r(l, y + 78, l + 60, y + 98), soft_ink(), DT_LEFT);
        text(dc, &panel::clock(t.len), r(right - 60, y + 78, right, y + 98), soft_ink(), DT_RIGHT);
    }
    SelectObject(dc, f.glyph);
    // the solid ones of Windows 11's icons, as in its own media controls
    let solid = winrust_common::win11();
    let glyphs = if solid { ["\u{F8AC}", "\u{F5B0}", "\u{F8AD}", "\u{F8AE}"] } else { ["\u{E892}", "\u{E768}", "\u{E893}", "\u{E769}"] };
    for j in 0..3 {
        let glyph = glyphs[if j == 1 && t.playing { 3 } else { j }];
        let (Some(rc), over) = (p.play(j as i32), hot(Act::Media(j as u8))) else { continue };
        if j == 1 {
            tint(dc, shrunk(rc, 1), pal().text, if over { 1.0 } else { 0.94 }, 16);
            control(dc, glyph, rc, pal().bg, DT_CENTER);
        } else {
            glyph_button(dc, glyph, rc, over, mix(pal().dim, pal().text, 0.5));
        }
    }
}

unsafe fn timer(dc: HDC, f: &Fonts, hot: &dyn Fn(Act) -> bool, p: &Plan, y: i32, left: u64) {
    wash(dc, r(M, y, W - M, y + TIMER_H), 0.07, sc(17));
    let runs = left > 0;
    SelectObject(dc, f.glyph);
    control(dc, "\u{E916}", r(M + 6, y, M + 32, y + TIMER_H), if runs { pal().accent } else { soft_ink() }, DT_CENTER);
    let label = r(M + 36, y, M + 156, y + TIMER_H);
    if runs {
        SelectObject(dc, f.title);
        text(dc, &panel::clock(left as i64), label, pal().text, DT_LEFT);
    } else {
        SelectObject(dc, f.txt);
        text(dc, t!("Таймер", "Timer", ar: "المؤقّت", ja: "タイマー", pt: "Timer", zh: "计时器", cs: "Časovač", es: "Temporizador", de: "Timer", fr: "Minuteur", tr: "Zamanlayıcı", tw: "計時器", ko: "타이머", uk: "Таймер"), label, pal().dim, DT_LEFT);
    }
    let minutes = |n: u32| tf!("{n} мин", "{n} min", ar: "{n} د", ja: "{n}分", pt: "{n} min", zh: "{n} 分钟", cs: "{n} min", es: "{n} min", de: "{n} Min.", fr: "{n} min", tr: "{n} dk", tw: "{n} 分鐘", ko: "{n}분", uk: "{n} хв");
    for (i, a) in panel::chips(runs).into_iter().enumerate() {
        let (Some(rc), Act::Timer(n)) = (p.chip(i), a) else { continue };
        let last = i == 2;
        SelectObject(dc, f.semi);
        if !last {
            wash(dc, rc, if hot(a) { 0.2 } else { 0.12 }, sc(14));
            text(dc, &if runs { format!("+{n}") } else { minutes(n) }, rc, pal().text, DT_CENTER);
            continue;
        }
        tint(dc, rc, if hot(a) { mix(pal().accent, pal().text, 0.15) } else { pal().accent }, 1.0, 14);
        let label = if runs {
            t!("Стоп", "Stop", ar: "إيقاف", ja: "停止", pt: "Parar", zh: "停止", cs: "Zastavit", es: "Parar", de: "Stopp", fr: "Arrêter", tr: "Durdur", tw: "停止", ko: "중지", uk: "Стоп").to_string()
        } else {
            tf!("Фокус {n}", "Focus {n}", ar: "تركيز {n}", ja: "集中 {n}", pt: "Foco {n}", zh: "专注 {n}", cs: "Soustředění {n}", es: "Enfoque {n}", de: "Fokus {n}", fr: "Focus {n}", tr: "Odak {n}", tw: "專注 {n}", ko: "집중 {n}", uk: "Фокус {n}")
        };
        // the glyph and the word as one, in the middle
        let wide = winrust_common::dwrite::measure_text(dc, &label, rc.right - rc.left, DT_SINGLELINE | DT_NOPREFIX).0.min(rc.right - rc.left - sc(34));
        let x = (rc.left + rc.right - wide - sc(22)) / 2;
        text(dc, &label, RECT { left: x + sc(22), right: rc.right - sc(4), ..rc }, on_accent(), DT_LEFT);
        SelectObject(dc, f.glyph);
        control(dc, if runs { "\u{E71A}" } else { "\u{F272}" }, RECT { left: x, right: x + sc(17), ..rc }, on_accent(), DT_CENTER);
    }
}

unsafe fn month(dc: HDC, f: &Fonts, hot: &dyn Fn(Act) -> bool, p: &Plan, own: &panel::Look) {
    let (y, m) = CAL.get();
    let title = month_title(y, m);
    SelectObject(dc, f.title);
    let wide = winrust_common::dwrite::measure_text(dc, &title, sc(W), DT_SINGLELINE | DT_NOPREFIX).0;
    text(dc, &title, p.fold(), pal().text, DT_LEFT);
    let ink = |a: Act| if hot(a) { pal().text } else { soft_ink() };
    SelectObject(dc, f.gs);
    let arrow = RECT { left: p.fold().left + wide + sc(8), right: p.fold().left + wide + sc(28), ..p.fold() };
    control(dc, if own.whole { "\u{E70E}" } else { "\u{E70D}" }, arrow, ink(Act::Fold), DT_CENTER);
    glyph_button(dc, "\u{E76B}", p.turn(false), hot(Act::CalPrev), ink(Act::CalPrev));
    glyph_button(dc, "\u{E76C}", p.turn(true), hot(Act::CalNext), ink(Act::CalNext));
    SelectObject(dc, f.small);
    if let Some(lunar) = lunar_ui().and_then(|tw| lunar_today(y, m, tw)) {
        text(dc, &lunar, RECT { left: arrow.right + sc(8), right: p.turn(false).left - sc(8), ..p.fold() }, pal().dim, DT_RIGHT);
    }
    for (i, name) in (0..).zip(panel::weekdays()) {
        let c = p.cell(i);
        text(dc, &name, RECT { left: c.left - sc(11), top: c.top - sc(23), right: c.right + sc(11), bottom: c.top - sc(3) }, pal().dim, DT_CENTER);
    }
    let rule = week_rule();
    if settings::clock_format::shows_week() && rule.first_day == 0 {
        SelectObject(dc, f.tiny);
        for c in own.cells.iter().filter(|c| c.place % 7 == 0 || c.date.2 == 1 && own.whole) {
            let at = p.cell(c.place / 7 * 7);
            text(dc, &crate::week::number(c.date.0, c.date.1, c.date.2, rule).to_string(), RECT { left: sc(1), right: at.left, ..at }, pal().dim, DT_CENTER);
        }
    }
    let n = crate::rem::now();
    let picked = pick_day();
    for c in &own.cells {
        let rc = p.cell(c.place);
        let (chosen, today) = (c.date == picked, c.date == (n.0, n.1, n.2));
        let act = if own.whole { Act::CalDay(c.date.2) } else { Act::WeekDay(c.place as u8) };
        if chosen {
            tint(dc, rc, pal().accent, 1.0, 11);
        } else if today || hot(act) {
            wash(dc, rc, if hot(act) { 0.15 } else { 0.1 }, sc(11));
        }
        let off = c.mark.as_ref().is_some_and(|x| x.off);
        let ink = if chosen { on_accent() } else if off { mix(BAD, pal().text, 0.2) } else if today { pal().accent } else { pal().text };
        if c.mark.is_some() && !off {
            // a working day: a short bar above the number
            let x = (rc.left + rc.right) / 2;
            tint(dc, RECT { left: x - sc(7), top: rc.top + sc(2), right: x + sc(7), bottom: rc.top + sc(4) }, ink, 1.0, 1);
        }
        SelectObject(dc, f.semi);
        let day = c.date.2.to_string();
        if let Some(small) = &c.small {
            text(dc, &day, RECT { bottom: rc.top + sc(21), ..rc }, ink, DT_CENTER);
            SelectObject(dc, f.tiny);
            text(dc, small, RECT { left: rc.left - sc(8), top: rc.top + sc(18), right: rc.right + sc(8), bottom: rc.bottom - sc(1) }, if chosen || off { ink } else { pal().dim }, DT_CENTER);
        } else {
            text(dc, &day, RECT { bottom: rc.bottom - sc(if c.dots > 0 { 3 } else { 0 }), ..rc }, ink, DT_CENTER);
        }
        // a dot for each reminder: under the number, or beside it when its name is there
        let (dot, step) = (sc(3), sc(5));
        let (x, y) = if c.small.is_some() { (rc.right - sc(7) - step * (c.dots as i32 - 1), rc.top + sc(4)) } else { ((rc.left + rc.right - step * (c.dots as i32 - 1) - dot) / 2, rc.bottom - sc(7)) };
        for i in 0..c.dots as i32 {
            tint(dc, RECT { left: x + step * i, top: y, right: x + step * i + dot, bottom: y + dot }, if chosen { on_accent() } else { pal().accent }, 1.0, 2);
        }
    }
}

unsafe fn events(dc: HDC, f: &Fonts, hot: &dyn Fn(Act) -> bool, p: &Plan, page: &CalendarPage) {
    let (rems, first, total) = &page.reminders;
    if let (Some(y), Some(today)) = (p.line, p.today()) {
        let picked = pick_day();
        let n = crate::rem::now();
        let now = (n.0, n.1, n.2);
        let mut line = RECT { right: today.left - sc(6), ..r(M, y - 2, 0, y + 24) };
        SelectObject(dc, f.small);
        if REM_PAST.get() {
            line.right = sc(W - M);
            text(dc, refused(), line, WARN, DT_LEFT);
        } else {
            let far = day_distance(now, picked).map_or(String::new(), |d| format!(" · {d}"));
            text(dc, &(day_heading(picked, page.picked_day.as_ref()) + &far), line, soft_ink(), DT_LEFT);
            if picked != now {
                text(dc, t!("Сегодня", "Today", ar: "اليوم", ja: "今日", pt: "Hoje", zh: "今天", cs: "Dnes", es: "Hoy", de: "Heute", fr: "Aujourd’hui", tr: "Bugün", tw: "今天", ko: "오늘", uk: "Сьогодні"), today, if hot(Act::CalToday) { pal().text } else { pal().accent }, DT_RIGHT);
            }
        }
    }
    for (i, rem) in rems.iter().enumerate() {
        let (rc, x) = (p.event(i as i32), p.event_x(i as i32));
        wash(dc, rc, 0.07, sc(12));
        let late = crate::rem::missed(rem.at, crate::rem::now());
        tint(dc, RECT { left: rc.left + sc(7), top: rc.top + sc(8), right: rc.left + sc(10), bottom: rc.bottom - sc(8) }, if late { WARN } else { pal().accent }, 1.0, 2);
        SelectObject(dc, f.semi);
        text(dc, &format!("{:02}:{:02}", rem.at.3, rem.at.4), RECT { left: rc.left + sc(18), right: rc.left + sc(74), ..rc }, if late { WARN } else { soft_ink() }, DT_LEFT);
        SelectObject(dc, f.txt);
        let area = RECT { left: rc.left + sc(80), right: x.left - sc(4), ..rc };
        text(dc, &rem.text, area, pal().text, DT_LEFT);
        let every = every_label(rem.every);
        if !every.is_empty() {
            let wide = winrust_common::dwrite::measure_text(dc, &rem.text, area.right - area.left, DT_SINGLELINE | DT_NOPREFIX).0;
            SelectObject(dc, f.small);
            text(dc, every, RECT { left: area.left + wide + sc(10), ..area }, pal().dim, DT_LEFT);
        }
        SelectObject(dc, f.gs);
        glyph_button(dc, "\u{E711}", x, hot(Act::RemDel(i)), soft_ink());
    }
    if *total > rems.len() {
        let (top, end) = (p.event(0).top, p.event(rems.len() as i32 - 1).bottom);
        lists::mark(dc, top, end, rems.len(), *first, *total);
    }
    wash(dc, p.field(), 0.07, sc(14));
    SelectObject(dc, f.glyph);
    glyph_button(dc, "\u{E710}", p.input_add(), hot(Act::RemAdd), if REM_TEXT.with_borrow(String::is_empty) { soft_ink() } else { pal().accent });
    let every = every_label(REM_EVERY.get());
    if every.is_empty() {
        glyph_button(dc, "\u{E8EE}", p.input_every(), hot(Act::RemEvery), pal().dim);
    } else {
        SelectObject(dc, f.small);
        text(dc, every, p.input_every(), pal().accent, DT_CENTER);
    }
    SelectObject(dc, f.txt);
    let typed = REM_TEXT.with_borrow(Clone::clone);
    let inner = RECT { left: p.input_text().left + sc(10), ..p.input_text() };
    if !ime::paint(dc, &typed, inner) {
        text(dc, reminder_hint(), inner, pal().dim, DT_LEFT);
    }
}
