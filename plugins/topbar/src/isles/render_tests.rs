//! The whole bar as its window gets it, painted offscreen: a hidden window of the test, never the bar itself.
use super::*;
use i18n::style::{OwnStyle, Style, set_own_style};

#[test]
fn the_bar_is_painted_as_islands_with_clear_gaps() {
    // the style and the options belong to the whole process: a child of its own, with an empty profile
    const CHILD: &str = "WINRUST_ISLES_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let profile = std::env::temp_dir().join(format!("winrust-isles-{}", std::process::id()));
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "isles::render_tests::the_bar_is_painted_as_islands_with_clear_gaps", "--nocapture"])
            .env(CHILD, "1").env("APPDATA", &profile).env_remove("WINRUST_STYLE").output().unwrap();
        let _ = std::fs::remove_dir_all(&profile);
        assert!(result.status.success() && String::from_utf8_lossy(&result.stdout).contains("1 passed"),
            "{}\n{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
        return;
    }
    unsafe {
        let (mut tok, mut inp): (usize, GdiplusStartupInput) = (0, zeroed());
        inp.GdiplusVersion = 1;
        assert_eq!(GdiplusStartup(&mut tok, &inp, null_mut()), 0);
        let hi = GetModuleHandleW(null());
        let class = wide("isles_render_test");
        assert_ne!(RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(DefWindowProcW), hInstance: hi, lpszClassName: class.as_ptr(), ..zeroed() }), 0);
        let button = || Btn { pin: None, wins: vec![], icon: null_mut(), mon: 0, title: String::new() };
        BTNS.set((0..4).map(|_| button()).collect());
        opt_vals()[Opt::MemWidget as usize].store(1, Relaxed);
        widgets::poll();
        BAT.set((80, false));
        // the clock's digits are not all as wide as each other: a minute that ends meanwhile would move what is beside it
        let mut now: SYSTEMTIME = zeroed();
        GetLocalTime(&mut now);
        if now.wSecond >= 50 { std::thread::sleep(std::time::Duration::from_secs(61 - now.wSecond as u64)); }
        crate::devbat::set_test(vec![crate::devbat::Dev { name: "Mouse".into(), pct: 40, glyph: "\u{E962}" }]);
        // the third screen is a little too narrow for the bar, however long this PC's clock is: its buttons are squeezed; the
        // last bar is only as long as what is on it
        for (style, scale, narrow, hugs) in [(Style::Smooth, 1.0f32, false, false), (Style::SmoothLight, 1.5, false, false), (Style::SmoothLight, 1.5, true, false), (Style::Smooth, 1.0, false, true)] {
            opt_vals()[Opt::FitContent as usize].store(u32::from(hugs), Relaxed);
            set_own_style(OwnStyle::Fixed(style));
            SCALE.set(scale);
            SCALE_BITS.store(scale.to_bits(), Relaxed);
            let screen = if narrow { fit_content_w().unwrap() + 2 * dock_gap() - sc(40) } else { 1920 };
            crate::barmon::set_test_screen(screen, 1080);
            let (w, h) = (bar_x_w().1, bar_h());
            let squeezed = fit_content_w().unwrap() > w;
            assert_eq!((squeezed, w == screen - 2 * dock_gap()), (narrow, !hugs), "{style:?}: {w} px on a screen of {screen}");
            let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED, class.as_ptr(), null(), WS_POPUP, 0, 0, w, h, null_mut(), null_mut(), hi, null());
            assert!(!hwnd.is_null());
            crate::paint::paint(hwnd);
            let (px, l) = (crate::paint::last_frame(w, h), layout(w));
            let alpha = |x: i32, y: i32| px[(y * w + x) as usize] >> 24;
            // the memory widget is a button, all of it and nothing beside it, and lights up inside its island only
            let island = spans(&l)[0];
            let at = |x| crate::buttons::hit(hwnd, x, h / 2);
            assert_eq!([at(island.0), at(island.1 - 1), at(island.1), at(island.0 - 1)], [RAM_METER, RAM_METER, NONE, NONE], "{style:?}");
            assert_eq!(tip_cx(&l, RAM_METER) - bar_x_w().0, (island.0 + island.1) / 2);
            // the batteries are icons without their numbers, each a button in the middle of its slot
            assert_eq!(l.sys.1 - l.sys.0, sc(lang_slot() + SYS_WIFI + SYS_VOL + SYS_BAT_ICON + SYS_DEV_ICON + SYS_END), "{style:?}");
            assert_eq!([BAT_I, DEV_I].map(|k| at(tip_cx(&l, k) - bar_x_w().0)), [BAT_I, DEV_I], "{style:?}");
            // what stands right of the buttons answers where it is painted, and the gaps on both sides of them are no button
            assert_eq!([at(l.start_x), at(l.power.0), at(l.clock.0), at(l.clock.1 - 1)], [0, power_keys()[0], CLOCK, CLOCK], "{style:?}");
            assert_eq!([at(island.1 + sc(GAP) / 2), at(l.apps.0 - sc(PAD) - sc(GAP) / 2), at(l.sys.0 - sc(PAD) - sc(GAP) / 2), at(w - 1)], [NONE; 4], "{style:?}");
            HOT.set(RAM_METER);
            for _ in 0..8 {
                crate::paint::paint(hwnd);
                std::thread::sleep(std::time::Duration::from_millis(40)); // its light fades in
            }
            let lit = crate::paint::last_frame(w, h);
            HOT.set(NONE);
            let changed: Vec<(i32, i32)> = (0..w * h).filter(|&i| px[i as usize] != lit[i as usize]).map(|i| (i % w, i / w)).collect();
            assert!(changed.len() > ((island.1 - island.0) * h / 4) as usize, "{style:?}: {} px lit", changed.len());
            assert!(changed.iter().all(|&(x, y)| x >= island.0 && x < island.1 && alpha(x, y) >= body(style.light())), "{style:?}: past the island's round ends");
            // music starts: its island stands in the free room beside the widget, with all of its buttons, and nothing moves
            let quiet = spans(&l);
            music::set_test(Some(("A track", "Somebody", null_mut(), 50)));
            let mut heard = spans(&l);
            assert_eq!(layout(w).start_x, l.start_x, "{style:?}");
            if squeezed || hugs {
                assert_eq!(heard, quiet, "{style:?}: no room for it");
            } else {
                let isle = heard.remove(1);
                assert_eq!((isle.0, &heard), (island.1 + sc(GAP), &quiet), "{style:?}");
                assert!(isle.1 + sc(GAP) < quiet[1].0, "{style:?}: {isle:?}");
                let keys = [music::OPEN, music::PREV, music::PLAY, music::NEXT];
                assert_eq!(keys.map(|k| at(music::middle(&l, k))), keys, "{style:?}");
                assert_eq!([at(isle.0), at(isle.1 - 1), at(isle.0 - 1), at(isle.1)], [music::OPEN, music::NEXT, NONE, NONE], "{style:?}");
                crate::paint::paint(hwnd);
                let px = crate::paint::last_frame(w, h);
                let alpha = |x: i32, y: i32| px[(y * w + x) as usize] >> 24;
                assert!((isle.0 + sc(20)..isle.1 - sc(20)).all(|x| alpha(x, sc(MARGIN) + 3) >= body(style.light())), "{style:?}: it is solid");
                let ink = |k| { let m = music::middle(&l, k); (m - sc(8)..m + sc(8)).any(|x| px[(h / 2 * w + x) as usize] != px[((sc(MARGIN) + 4) * w + x) as usize]) };
                assert_eq!(keys.map(ink), [true; 4], "{style:?}: and something is on every part of it");
                let line: Vec<i32> = (0..w).filter(|x| px[((h - sc(MARGIN) - 2) * w + x) as usize] & 0xFF_FFFF == 0x22_B14C).collect();
                let whole = (isle.0 + sc(16), isle.1 - sc(16));
                assert_eq!((line[0], line.len() as i32), (whole.0, line[line.len() - 1] - whole.0 + 1), "{style:?}: one line from the left end");
                assert!((2 * line.len() as i32 - (whole.1 - whole.0)).abs() <= 2, "{style:?}: half of the track, half of the way: {line:?} of {whole:?}");
            }
            music::set_test(None);
            DestroyWindow(hwnd);
            let row = spans(&l);
            assert_eq!(row.len(), 4, "{style:?}: the memory widget, the buttons, the tools, the status: {row:?}");
            assert_eq!((row[0].0, row[3].1), (sc(MARGIN), w - sc(MARGIN)), "{style:?}: they fill the bar");
            assert_eq!((row[1].0, row[2].1, row[3].1), (l.start_x - sc(PAD), l.power.1 + sc(PAD), l.clock.1 + sc(PAD)), "{style:?}: the clock is the last");
            if !squeezed && !hugs {
                assert!((row[1].0 + row[1].1 - w).abs() <= 1, "{style:?}: the buttons are in the middle of the screen: {row:?} of {w}");
                assert!((row[0].1 + sc(MARGIN + 60)..row[1].0 - sc(MARGIN + 60)).all(|x| alpha(x, h / 2) == 0), "{style:?}: nothing beside them");
            }
            for &(a, b) in &row {
                assert!((a + sc(20)..b - sc(20)).all(|x| alpha(x, sc(MARGIN) + 3) >= body(style.light())), "{style:?}: {a}..{b} is solid");
                assert_eq!(alpha(a, sc(MARGIN)), alpha(b - 1, sc(MARGIN)), "{style:?}: both ends are round");
                assert!(alpha(a, sc(MARGIN)) < 40, "{style:?}: the corner of {a}..{b} is clear");
            }
            for gap in row.windows(2) {
                // squeezed buttons are whole pixels: what the division leaves, less than one for each, stays in the gaps
                let spare = gap[1].0 - gap[0].1 - sc(GAP);
                let most = if squeezed { primary_n() as i32 } else if hugs || gap[1] == row[3] { 1 } else { w };
                assert!((0..most).contains(&spare), "{style:?} on {screen}: {row:?}");
                let mid = (gap[0].1 + gap[1].0) / 2;
                assert!((0..h).all(|y| alpha(mid, y) < 100), "{style:?}: only shadow between two islands");
            }
        }
    }
}
