//! The cover of the track that plays, and the colour its card takes from it.

use super::*;
use windows_sys::Win32::Graphics::GdiPlus::{GdipBitmapGetPixel, GdipDisposeImage, GdipGetImageHeight, GdipGetImageWidth, GpBitmap, GpImage};

#[link(name = "gdiplus")]
unsafe extern "system" {
    fn GdipCreateBitmapFromStream(stream: *mut std::ffi::c_void, bitmap: *mut *mut GpBitmap) -> i32;
}

struct Art {
    track: String,
    picture: *mut GpBitmap,
    colour: Option<u32>,
}

impl Drop for Art {
    fn drop(&mut self) {
        if !self.picture.is_null() { unsafe { GdipDisposeImage(self.picture as *mut GpImage) }; }
    }
}

thread_local! { static ART: RefCell<Art> = const { RefCell::new(Art { track: String::new(), picture: null_mut(), colour: None }) }; }

unsafe fn load(bytes: &[u8]) -> *mut GpBitmap {
    use windows::core::Interface;
    let mut b = null_mut();
    if !bytes.is_empty() {
        if let Some(stream) = windows::Win32::UI::Shell::SHCreateMemStream(Some(bytes)) {
            GdipCreateBitmapFromStream(stream.as_raw(), &mut b); // it keeps the stream as long as it needs it
        }
    }
    b
}

/// The mean of `pixels` (0xAARRGGBB), the vivid ones counting more, as a colour that is told apart from the ground.
fn colour_of(pixels: impl Iterator<Item = u32>) -> Option<u32> {
    let (mut sum, mut all) = ([0.0f32; 3], 0.0);
    for p in pixels.filter(|p| p >> 24 > 128) {
        let c = [p >> 16 & 255, p >> 8 & 255, p & 255].map(|v| v as f32);
        let (hi, lo) = (c.iter().fold(0.0f32, |a, &b| a.max(b)), c.iter().fold(255.0f32, |a, &b| a.min(b)));
        let weight = 1.0 + (hi - lo) * (hi - lo) / 400.0;
        for i in 0..3 { sum[i] += c[i] * weight; }
        all += weight;
    }
    if all == 0.0 { return None; }
    let c = sum.map(|v| v / all);
    let hi = c.iter().fold(1.0f32, |a, &b| a.max(b));
    let lift = (210.0 / hi).max(1.0); // a dark cover: the same hue, brighter
    Some(rgb((c[0] * lift).min(255.0) as u8, (c[1] * lift).min(255.0) as u8, (c[2] * lift).min(255.0) as u8))
}

unsafe fn colour(b: *mut GpBitmap) -> Option<u32> {
    if b.is_null() { return None; }
    let (mut w, mut h) = (0, 0);
    GdipGetImageWidth(b as *mut GpImage, &mut w);
    GdipGetImageHeight(b as *mut GpImage, &mut h);
    let at = |i: u32| {
        let mut p = 0;
        GdipBitmapGetPixel(b, ((i % 16 * 2 + 1) * w / 32) as i32, ((i / 16 * 2 + 1) * h / 32) as i32, &mut p);
        p
    };
    colour_of((0..256).map(at))
}

/// Draws the cover, or a note in its place, and gives the colour of the card: the cover's, else the accent.
pub(super) unsafe fn paint(dc: HDC, rc: RECT, glyph: HFONT) {
    let drawn = ART.with_borrow(|a| crate::mac::draw_picture(dc, a.picture as *mut GpImage, rc.left as f32, rc.top as f32, (rc.right - rc.left) as f32, sc(12) as f32));
    if !drawn {
        tint(dc, rc, pal().accent, 0.45, 12);
        SelectObject(dc, glyph);
        control(dc, "\u{E8D6}", rc, pal().text, DT_CENTER);
    }
}

/// The cover (or a note in its place) for the bar.
pub(crate) unsafe fn cover_art(dc: HDC, rc: RECT, glyph: HFONT) {
    card_colour(); // reads the cover of a new track
    paint(dc, rc, glyph);
}

pub(super) unsafe fn card_colour() -> u32 {
    ART.with_borrow_mut(|a| {
        let mut new = None;
        crate::quick::cover::changed(&a.track, |track, bytes| {
            let picture = load(bytes);
            new = Some(Art { track: track.into(), picture, colour: colour(picture) });
        });
        if let Some(new) = new { *a = new; }
        a.colour.unwrap_or(pal().accent)
    })
}

#[test]
fn the_colour_of_a_cover_is_its_vivid_part_made_bright() {
    assert_eq!(colour_of([].into_iter()), None);
    assert_eq!(colour_of([0x00FF_0000].into_iter()), None); // clear pixels say nothing
    let c = colour_of([0xFF60_1010, 0xFF20_2020, 0xFF20_2020].into_iter()).unwrap();
    let (red, blue) = (c & 255, c >> 16 & 255); // a COLORREF
    assert!(red >= 200 && blue < 120, "{red} {blue}");
}
