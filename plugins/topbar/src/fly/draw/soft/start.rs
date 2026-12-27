//! Start's search field and foot in the islands style; what is between them is drawn as in the other styles.

use super::*;
use crate::fly::soft;

pub(in crate::fly::draw) unsafe fn start_field(dc: HDC, w: i32, query: &str, over: Option<Act>, [f_glyph, f_txt]: [HFONT; 2]) {
    wash(dc, soft::start_field(), 0.09, sc(14));
    SelectObject(dc, f_glyph);
    control(dc, "\u{E721}", r(26, 17, 54, 65), soft_ink(), DT_CENTER);
    let key = over == Some(Act::Keyboard);
    glyph_button(dc, "\u{E765}", r(w - 57, 25, w - 25, 57), key, pal().dim);
    SelectObject(dc, f_txt);
    let field = r(62, 23, w - 64, 59);
    if !ime::paint(dc, query, field) {
        text(dc, pages::search_hint(), field, pal().dim, DT_LEFT);
    }
}

/// Who is signed in, or what the button under the pointer does, and the buttons.
pub(in crate::fly::draw) unsafe fn start_foot(dc: HDC, w: i32, h: i32, over: Option<Act>, [f_glyph, f_txt, f_semi]: [HFONT; 3]) {
    let hot = |a: Act| over == Some(a);
    for (rc, a) in power_rects(w, h) {
        let (glyph, ink) = match a {
            Act::Power(p) => (power_face(p).0, soft_ink()),
            Act::PowerMenu => ("\u{E7E8}", soft_ink()),
            Act::PowerMenuClose => ("\u{E711}", pal().dim),
            Act::Settings(_) => ("\u{E713}", soft_ink()),
            Act::PowerGo(_) | Act::PowerNo => {
                // the question after a power button: the red one does it
                let go = a != Act::PowerNo;
                if go { tint(dc, rc, BAD, if hot(a) { 1.0 } else { 0.6 }, 12) } else { wash(dc, rc, if hot(a) { 0.2 } else { 0.12 }, sc(12)) }
                SelectObject(dc, f_txt);
                let label = if let Act::PowerGo(p) = a { crate::power_verb(p) } else { crate::power_cancel() };
                text(dc, label, rc, pal().text, DT_CENTER);
                continue;
            }
            _ => continue,
        };
        SelectObject(dc, f_glyph);
        glyph_button(dc, glyph, rc, hot(a), ink);
    }
    let room = if asks_power() { 274 } else { 340 };
    let who = r(12, h - 58, w - room, h - 16);
    let asks = CONFIRM.get() >= 0;
    if hot(Act::Settings("ms-settings:yourinfo")) && !asks { wash(dc, who, 0.07, sc(14)); }
    let user = crate::mac::user_name();
    let mut line = RECT { left: sc(26), ..who };
    if !asks {
        let disc = r(18, h - 52, 48, h - 22);
        if !crate::mac::draw_avatar(dc, disc.left as f32, disc.top as f32, (disc.right - disc.left) as f32) {
            tint(dc, disc, pal().accent, 1.0, 15);
            SelectObject(dc, f_semi);
            let first = user.chars().next().map_or(String::new(), |c| c.to_uppercase().collect());
            text(dc, &first, disc, on_accent(), DT_CENTER);
        }
        line.left = sc(58);
    }
    SelectObject(dc, f_semi);
    let note = NOTE.with_borrow(Clone::clone);
    text(dc, &pages::power_hint(over, CONFIRM.get(), &note, || user), line, pal().text, DT_LEFT);
    SelectObject(dc, f_txt);
}
