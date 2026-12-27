//! The day panel's three lists: what was copied, what is to do, and the notifications.

use super::*;
use crate::fly::day::{M, Plan, TABS_H, W};

/// The mark at the panel's edge that says where in a longer list these `rows` are.
pub(super) unsafe fn mark(dc: HDC, top: i32, end: i32, rows: usize, first: usize, total: usize) {
    let thumb = ((end - top) * rows as i32 / total as i32).max(sc(12));
    let y = top + (end - top - thumb) * first as i32 / (total - rows).max(1) as i32;
    tint(dc, RECT { left: sc(W - 9), top: y, right: sc(W - 6), bottom: y + thumb }, pal().dim, 0.8, 2);
}

unsafe fn icon(dc: HDC, f: &Fonts, row: RECT, glyph: &str) {
    let b = RECT { left: row.left + sc(6), top: row.top + sc(5), right: row.left + sc(40), bottom: row.top + sc(39) };
    wash(dc, b, 0.1, sc(10));
    SelectObject(dc, f.glyph);
    control(dc, glyph, b, soft_ink(), DT_CENTER);
}

/// A row's words: `title`, and under it `sub` if there is one. Up to `right`, real px.
unsafe fn words(dc: HDC, f: &Fonts, row: RECT, right: i32, title: &str, sub: &str) {
    let area = RECT { left: row.left + sc(50), right, bottom: row.top + sc(44), ..row };
    if sub.is_empty() {
        SelectObject(dc, f.txt);
        return text(dc, title, area, pal().text, DT_LEFT);
    }
    SelectObject(dc, f.semi);
    text(dc, title, RECT { top: area.top + sc(5), bottom: area.top + sc(24), ..area }, pal().text, DT_LEFT);
    SelectObject(dc, f.small);
    text(dc, sub, RECT { top: area.top + sc(22), bottom: area.top + sc(40), ..area }, soft_ink(), DT_LEFT);
}

pub(super) unsafe fn paint(dc: HDC, f: &Fonts, hot: &dyn Fn(Act) -> bool, p: &Plan, page: &CalendarPage) {
    let own = &page.own;
    let names = [
        t!("Буфер", "Clipboard", ar: "الحافظة", ja: "クリップボード", pt: "Copiados", zh: "剪贴板", cs: "Schránka", es: "Copiado", de: "Kopiert", fr: "Copiés", tr: "Pano", tw: "剪貼簿", ko: "클립보드", uk: "Буфер"),
        t!("Дела", "To do", ar: "المهام", ja: "やること", pt: "A fazer", zh: "待办", cs: "Úkoly", es: "Pendiente", de: "Zu tun", fr: "À faire", tr: "Yapılacak", tw: "待辦", ko: "할 일", uk: "Справи"),
        notes_title(),
    ];
    wash(dc, r(M, p.tabs, W - M, p.tabs + TABS_H), 0.07, sc(14));
    for (i, name) in names.into_iter().enumerate() {
        let (rc, on) = (p.tab(i as i32), own.tab as usize == i);
        if on || hot(Act::DayTab(i as u8)) {
            wash(dc, rc, if on { 0.15 } else { 0.06 }, sc(11));
        }
        SelectObject(dc, if on { f.semi } else { f.txt });
        let label = if own.counts[i] > 0 { format!("{name}  {}", own.counts[i]) } else { name.to_string() };
        text(dc, &label, shrunk(rc, 2), if on { pal().text } else { soft_ink() }, DT_CENTER);
    }
    let closer = |x: RECT, a: Act| {
        SelectObject(dc, f.gs);
        glyph_button(dc, "\u{E711}", x, hot(a), soft_ink());
    };
    let empty = |s: &str| {
        SelectObject(dc, f.txt);
        text(dc, s, p.row(0, false), pal().dim, DT_CENTER);
    };
    let mut shown = 0;
    match own.tab {
        0 => {
            for (i, (at, c)) in own.copies.iter().enumerate() {
                let (rc, x) = (p.row(i, false), p.row_x(i));
                if hot(Act::Copy(*at)) { wash(dc, rc, 0.07, sc(12)); }
                let link = ["http://", "https://", "www."].iter().any(|s| c.text.starts_with(s));
                icon(dc, f, rc, if c.picture.is_some() { "\u{E91B}" } else if link { "\u{E71B}" } else { "\u{E8D2}" });
                let picture = c.picture.map(|(w, h)| tf!("Картинка, {w} × {h}", "Picture, {w} × {h}", ar: "صورة، {w} × {h}", ja: "画像 {w} × {h}", pt: "Imagem, {w} × {h}", zh: "图片，{w} × {h}", cs: "Obrázek, {w} × {h}", es: "Imagen, {w} × {h}", de: "Bild, {w} × {h}", fr: "Image, {w} × {h}", tr: "Resim, {w} × {h}", tw: "圖片，{w} × {h}", ko: "이미지, {w} × {h}", uk: "Зображення, {w} × {h}"));
                let right = x.left - sc(if c.pinned { 26 } else { 6 });
                words(dc, f, rc, right, picture.as_deref().unwrap_or(&c.text), "");
                if c.pinned {
                    SelectObject(dc, f.gs);
                    control(dc, "\u{E718}", RECT { left: x.left - sc(24), right: x.left - sc(4), ..x }, pal().accent, DT_CENTER);
                }
                closer(x, Act::CopyDel(*at));
            }
            shown = own.copies.len();
            if shown == 0 {
                empty(t!("Здесь будет то, что вы скопируете", "What you copy appears here", ar: "ما تنسخه يظهر هنا", ja: "コピーしたものがここに表示されます", pt: "O que você copiar aparece aqui", zh: "复制的内容会显示在这里", cs: "Zde se objeví, co zkopírujete", es: "Lo que copies aparece aquí", de: "Was Sie kopieren, erscheint hier", fr: "Ce que vous copiez apparaît ici", tr: "Kopyaladıkların burada görünür", tw: "複製的內容會顯示在這裡", ko: "복사한 내용이 여기에 표시됩니다", uk: "Тут з’явиться те, що ви скопіюєте"));
            }
        }
        1 => {
            let n = crate::rem::now();
            for (i, (at, rem)) in own.todo.iter().enumerate() {
                let (rc, x) = (p.row(i, false), p.row_x(i));
                icon(dc, f, rc, "\u{E823}");
                let day = (rem.at.0, rem.at.1, rem.at.2);
                let when = format!("{:02}:{:02}", rem.at.3, rem.at.4);
                let when = if day == (n.0, n.1, n.2) { when } else { format!("{} {}, {when}", day.2, month_name(day.1)) };
                let every = every_label(rem.every);
                words(dc, f, rc, x.left - sc(6), &rem.text, &if every.is_empty() { when } else { format!("{when} · {every}") });
                closer(x, Act::TodoDel(*at));
            }
            shown = own.todo.len();
            if shown == 0 {
                empty(t!("Дел нет", "Nothing to do", ar: "لا توجد مهام", ja: "やることはありません", pt: "Nada a fazer", zh: "没有待办", cs: "Žádné úkoly", es: "Nada pendiente", de: "Nichts zu tun", fr: "Rien à faire", tr: "Yapılacak bir şey yok", tw: "沒有待辦", ko: "할 일이 없습니다", uk: "Справ немає"));
            }
        }
        _ => match page.notes.as_deref() {
            Some(notes @ [_, ..]) => {
                for (n, rc, x) in note_cards(notes, W) {
                    note(dc, f, hot, n, rc, x.left - sc(6));
                    closer(x, Act::Note(n.id));
                }
                shown = notes.len();
            }
            Some([]) => empty(no_notes()),
            None => empty(not_shared()),
        },
    }
    let (total, first) = (own.counts[own.tab as usize], if own.tab == 2 { page.first } else { own.first });
    if total > shown && shown > 0 && READING.get().is_none() {
        mark(dc, p.row(0, false).top, p.row(shown - 1, false).bottom, shown, first, total);
    }
}

/// A notification: its app and a line of it, or, opened, all of it.
unsafe fn note(dc: HDC, f: &Fonts, hot: &dyn Fn(Act) -> bool, n: &crate::notif::Note, rc: RECT, right: i32) {
    let open = READING.get() == Some(n.id);
    if open || hot(Act::NoteOpen(n.id)) { wash(dc, rc, 0.07, sc(12)); }
    let b = (rc.left as f32 + sc(6) as f32, rc.top as f32 + sc(5) as f32);
    let ic = if n.aumid.is_empty() { null_mut() } else { crate::apps::app_aumid_icon(&n.aumid) };
    if ic.is_null() {
        icon(dc, f, rc, "\u{EA8F}");
    } else {
        crate::mac::draw_icon(dc, ic, b.0 + sc(3) as f32, b.1 + sc(3) as f32, sc(28) as f32, 0.0);
    }
    if !open {
        return words(dc, f, rc, right, &n.app, &n.text);
    }
    SelectObject(dc, f.semi);
    let left = rc.left + sc(50);
    text(dc, &n.app, RECT { left, top: rc.top + sc(5), right, bottom: rc.top + sc(24) }, pal().text, DT_LEFT);
    SelectObject(dc, f.small);
    let area = RECT { left, top: rc.top + sc(26), right, bottom: rc.bottom - sc(6) };
    let flags = DT_WORDBREAK | DT_NOPREFIX;
    let (_, h) = winrust_common::dwrite::measure_text(dc, &n.text, area.right - area.left, flags);
    let high = area.bottom - area.top;
    let offset = NOTE_SCROLL.get().min((h - high).max(0));
    NOTE_SCROLL.set(offset);
    if h > high {
        mark(dc, area.top, area.bottom, high as usize, offset as usize, h as usize);
    }
    winrust_common::dwrite::draw_text_clipped(dc, &n.text, RECT { top: area.top - offset, bottom: area.top + h - offset, ..area }, area, soft_ink(), flags);
}
