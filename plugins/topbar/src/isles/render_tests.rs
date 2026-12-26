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
        // the last screen is too narrow for the bar, whatever the clock's digits take: its buttons are squeezed
        for (style, scale, screen) in [(Style::Smooth, 1.0f32, 1920), (Style::SmoothLight, 1.5, 1920), (Style::SmoothLight, 1.5, 1024)] {
            crate::barmon::set_test_screen(screen, 1080);
            set_own_style(OwnStyle::Fixed(style));
            SCALE.set(scale);
            SCALE_BITS.store(scale.to_bits(), Relaxed);
            let (w, h) = (bar_x_w().1, bar_h());
            let squeezed = fit_content_w().unwrap() > w;
            assert_eq!((squeezed, w == screen), (screen == 1024, screen == 1024), "{style:?}: {w} px on a screen of {screen}");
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
            DestroyWindow(hwnd);
            let row = spans(&l);
            assert_eq!(row.len(), 4, "{style:?}: the memory widget, the status, the buttons, the tools: {row:?}");
            assert_eq!((row[0].0, row[3].1), (sc(MARGIN), w - sc(MARGIN)), "{style:?}: they fill the bar");
            for &(a, b) in &row {
                assert!((a + sc(20)..b - sc(20)).all(|x| alpha(x, sc(MARGIN) + 3) >= body(style.light())), "{style:?}: {a}..{b} is solid");
                assert_eq!(alpha(a, sc(MARGIN)), alpha(b - 1, sc(MARGIN)), "{style:?}: both ends are round");
                assert!(alpha(a, sc(MARGIN)) < 40, "{style:?}: the corner of {a}..{b} is clear");
            }
            for gap in row.windows(2) {
                // squeezed buttons are whole pixels: what the division leaves, less than one for each, stays in the gaps
                let spare = gap[1].0 - gap[0].1 - sc(GAP);
                assert!((0..if squeezed { primary_n() as i32 } else { 1 }).contains(&spare), "{style:?} on {screen}: {row:?}");
                let mid = (gap[0].1 + gap[1].0) / 2;
                assert!((0..h).all(|y| alpha(mid, y) < 100), "{style:?}: only shadow between two islands");
            }
        }
    }
}
