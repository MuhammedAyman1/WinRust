use super::*;
use crate::fly::soft;

/// Quick settings (the layout is in fly/soft.rs).
pub(in crate::fly::draw) unsafe fn quick(dc: HDC, h: i32, hot: &dyn Fn(Act) -> bool, [f_txt, f_small, f_glyph, f_gs, f_semi, f_tiny]: [HFONT; 6]) {
    let (q, states, tiles) = tile_faces();
    let drawn = tiles_drawn();
    let vis = visible_tiles();
    let grab = TILE_GRAB.get().filter(|&g| dragging(g) && vis.contains(&g.0));
    let lifted = grab.map(|g| g.0 as usize);
    // the place each tile is in or makes for; the dragged one keeps the shape of the place it was taken from
    let order = grab.map_or(order(), |(t, _, (x, y))| tile_under(x, y).map_or(order(), |u| moved(order(), t, u)));
    let to = visible_order(order, tile_caps());
    let mut ids: Vec<usize> = vis.into_iter().map(|i| i as usize).filter(|&i| Some(i) != lifted).collect();
    ids.extend(lifted); // last, so it passes over the others
    for i in ids {
        let (glyph, label, sub) = &tiles[i];
        let up = lifted == Some(i);
        if up { winrust_common::dwrite::flush_text_frame(); }
        let p = if up { place_of(i as u8) } else { to.iter().position(|&x| x as usize == i).unwrap_or(0) };
        let ((l, t), (w, th)) = (drawn[i], slot_size(p));
        let (on, over) = (states[i], hot(Act::Tile(i as u8)) && lifted.is_none());
        let icon = |rc: RECT, ink: u32| {
            if crate::status::themes::tile(dc, i, q, rc, ink) {
                return;
            }
            if i == 0 {
                let faint = mix(ink, if on { pal().accent } else { pal().bg }, 0.55);
                wifi_glyph(dc, (rc.left + rc.right) / 2, (rc.top + rc.bottom) / 2 - sc(1), sc(15), if q >= 0 { arcs_lit(q) } else { 0 }, ink, faint, if q < 0 { 1 } else { 0 });
            } else {
                SelectObject(dc, f_glyph);
                text(dc, glyph, rc, ink, DT_CENTER);
            }
        };
        let full = r(l, t, l + w, t + th);
        if p < 4 {
            if on {
                tint(dc, full, pal().accent, if up { 0.42 } else if over { 0.36 } else { 0.28 }, 18);
            } else {
                wash(dc, full, if up { 0.2 } else if over { 0.13 } else { 0.08 }, sc(18));
            }
            let b = r(l + 11, t + 13, l + 47, t + 49);
            if on { tint(dc, b, pal().accent, 1.0, 18) } else { wash(dc, b, 0.11, sc(18)) }
            icon(b, if on { on_accent() } else { pal().text });
            let arrow = more_rect(i as u8).filter(|_| !up);
            let right = l + w - if arrow.is_some() { 36 } else { 10 };
            SelectObject(dc, f_semi);
            if sub.is_empty() {
                text(dc, label, r(l + 57, t, right, t + th), pal().text, DT_LEFT);
            } else {
                text(dc, label, r(l + 57, t + 13, right, t + 32), pal().text, DT_LEFT);
                SelectObject(dc, f_small);
                text(dc, sub, r(l + 57, t + 31, right, t + 49), mix(pal().dim, pal().text, 0.25), DT_LEFT);
            }
            if let Some((mr, ma)) = arrow {
                wash(dc, mr, if hot(ma) { 0.14 } else { 0.0 }, sc(16));
                SelectObject(dc, f_gs);
                control(dc, "\u{E76C}", mr, if hot(ma) { pal().text } else { pal().dim }, DT_CENTER);
            }
        } else {
            if on {
                tint(dc, full, if over { mix(pal().accent, pal().text, 0.12) } else { pal().accent }, 1.0, 16);
            } else {
                wash(dc, full, if up { 0.2 } else if over { 0.13 } else { 0.07 }, sc(16));
            }
            let ink = if on { on_accent() } else { pal().text };
            icon(r(l, t + 9, l + w, t + 35), ink);
            // the name under the icon: on one line, or in small print over two
            SelectObject(dc, f_small);
            let line = r(l + 5, t + 39, l + w - 5, t + 58);
            let room = line.right - line.left;
            let broad = |dc| winrust_common::dwrite::measure_text(dc, label, sc(400), DT_SINGLELINE | DT_NOPREFIX).0;
            let mut fits = broad(dc) <= room;
            if !fits {
                SelectObject(dc, f_tiny);
                fits = broad(dc) <= room + sc(6);
            }
            if fits {
                text(dc, label, RECT { left: line.left - sc(3), right: line.right + sc(3), ..line }, ink, DT_CENTER);
            } else {
                SetTextColor(dc, ink);
                let mut rc = r(l + 4, t + 34, l + w - 4, t + 64);
                DrawTextW(dc, wide(label).as_ptr(), -1, &mut rc, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX | DT_END_ELLIPSIS | 0x2000 /* DT_EDITCONTROL: no half line */);
            }
        }
    }
    sliders_on(dc, hot, [f_glyph, f_gs]);

    let (pct, ac) = BAT.get();
    let line = r(16 + 40, h - 50, 230, h - 16);
    SelectObject(dc, f_txt);
    if pct >= 0 {
        SelectObject(dc, f_glyph);
        control(dc, if ac { "\u{E83E}" } else { "\u{E83F}" }, r(16 + 4, h - 50, 16 + 32, h - 16), battery_color(pct, ac, SAVER.load(Relaxed), pal().text), DT_CENTER);
        SelectObject(dc, f_txt);
        text(dc, &soft::battery_line(pct, soft::battery_seconds()), line, soft_ink(), DT_LEFT);
    } else {
        text(dc, &crate::mac::user_name(), RECT { left: sc(16 + 6), ..line }, soft_ink(), DT_LEFT);
    }
    SelectObject(dc, f_glyph);
    for (rc, a) in soft::quick_rects() {
        let Some((_, glyph)) = soft::FOOT_ACTS.iter().find(|f| f.0 == a) else { continue };
        wash(dc, rc, if hot(a) { 0.14 } else { 0.0 }, sc(17));
        control(dc, glyph, rc, if hot(a) { pal().text } else { soft_ink() }, DT_CENTER);
    }
    SelectObject(dc, f_txt);
}

/// The brightness and the volume: a capsule filled in the accent, its icon in the fill; at the end of the volume's the
/// arrow to the sound outputs.
unsafe fn sliders_on(dc: HDC, hot: &dyn Fn(Act) -> bool, [f_glyph, f_gs]: [HFONT; 2]) {
    let (vol, muted) = VOL.get();
    let bright = BRIGHT.get();
    let quiet = muted || vol == 0;
    let volume = (vol.max(0) as f32 / 100.0, if quiet { "\u{E74F}" } else { "\u{E767}" });
    let rows = [(bright as f32 / 100.0, "\u{E706}")].into_iter().filter(|_| bright >= 0).chain([volume]).enumerate();
    for (i, (frac, glyph)) in rows {
        let c = soft::capsule(i as i32);
        let sound = glyph != "\u{E706}";
        let high = c.bottom - c.top;
        wash(dc, c, 0.13, high / 2);
        let off = sound && muted;
        let ink = if off { mix(pal().bg, pal().text, 0.34) } else { pal().accent };
        fill_round(dc, c.left as f32, c.top as f32, soft::filled(c, frac), high as f32, high as f32 / 2.0, ink, 1.0);
        let disc = RECT { right: c.left + high, ..c };
        if sound && hot(Act::Mute) {
            tint(dc, disc, on_accent(), 0.14, 19);
        }
        SelectObject(dc, f_glyph);
        control(dc, glyph, disc, if off { pal().text } else { on_accent() }, DT_CENTER);
        if sound {
            let end = RECT { left: c.right - high, ..c };
            // on the fill the arrow is dark, on the empty end light
            let covered = c.left as f32 + soft::filled(c, frac) > (end.left + high * 3 / 5) as f32 && !off;
            let ink = if covered { on_accent() } else if hot(Act::Outputs) { pal().text } else { pal().dim };
            if hot(Act::Outputs) {
                tint(dc, end, if covered { on_accent() } else { pal().text }, 0.14, 19);
            }
            SelectObject(dc, f_gs);
            control(dc, "\u{E76C}", end, ink, DT_CENTER);
        }
    }
}
