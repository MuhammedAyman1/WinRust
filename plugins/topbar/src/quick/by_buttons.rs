//! A player that does not tell Windows what it plays (Anghami and other apps on an older Electron), known by the buttons it
//! puts under its taskbar preview: previous, play or pause, next. The title of its window names the track.
use super::media::{Media, wall_ms};
use crate::thumbs::thumbbar::{self, TbButton};
use std::sync::Mutex;
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::IsWindow};

#[derive(Clone, Debug, PartialEq)]
struct Player {
    window: isize,
    ids: [u32; 3], // the buttons: previous, play / pause, next
    playing: bool,
}

/// Those that have played since the bar started, the last one to start at the end. One that was only opened has no track.
static PLAYERS: Mutex<Vec<Player>> = Mutex::new(Vec::new());

// What such a button says, in the languages of the bar.
const PLAY: [&str; 18] = ["play", "resume", "تشغيل", "استئناف", "играть", "воспроизвести", "відтворити", "再生", "播放", "reproduzir", "reproducir", "wiedergabe", "wiedergeben", "abspielen", "lecture", "lire", "oynat", "재생"];
const PAUSE: [&str; 13] = ["pause", "إيقاف مؤقت", "пауза", "приостановить", "призупинити", "一時停止", "暂停", "暫停", "pausar", "anhalten", "pausieren", "duraklat", "일시 중지"];
const NEXT: [&str; 14] = ["next", "التالي", "следующ", "наступн", "次", "下一", "próxim", "siguiente", "nächst", "suivant", "sonraki", "다음", "skip", "forward"];

/// The three buttons and whether it plays now: the middle one says what a click would do.
fn transport(buttons: &[TbButton]) -> Option<([u32; 3], bool)> {
    let says = |b: &TbButton| b.tip.as_deref().unwrap_or("").split('(').next().unwrap_or("").trim().to_lowercase(); // "Play (Space)"
    buttons.windows(3).find_map(|b| {
        let (middle, next) = (says(&b[1]), says(&b[2]));
        let playing = PAUSE.contains(&middle.as_str());
        let player = (playing || PLAY.contains(&middle.as_str())) && NEXT.iter().any(|w| next.contains(w));
        player.then(|| ([b[0].id, b[1].id, b[2].id], playing))
    })
}

/// Takes over what the buttons of `window` say; true when that is news.
fn update(all: &mut Vec<Player>, window: isize, now: Option<([u32; 3], bool)>) -> bool {
    let at = all.iter().position(|p| p.window == window);
    let had = at.map(|i| all[i].clone());
    let new = now.filter(|n| n.1 || had.is_some()).map(|(ids, playing)| Player { window, ids, playing });
    if new == had {
        return false;
    }
    let started = new.as_ref().is_some_and(|n| n.playing) && !had.is_some_and(|h| h.playing);
    match (at, new) {
        (Some(i), Some(n)) if !started => all[i] = n,
        (at, n) => {
            if let Some(i) = at { all.remove(i); }
            all.extend(n);
        }
    }
    true
}

/// The buttons a window shows under its preview are new, changed or gone.
pub(crate) fn hear(window: isize, buttons: &[TbButton]) {
    if update(&mut PLAYERS.lock().unwrap(), window, transport(buttons)) {
        super::poll_media();
    }
}

/// The one that plays, else the last one that did.
fn current() -> Option<Player> {
    let mut all = PLAYERS.lock().unwrap();
    all.retain(|p| unsafe { IsWindow(p.window as HWND) != 0 });
    all.iter().rev().find(|p| p.playing).or(all.last()).cloned()
}

/// The track and its artist from "Track - Artist" or "Track - Artist - App".
fn names(title: &str, app: &str) -> (String, String) {
    let t = title.trim();
    let t = t.rsplit_once(" - ").filter(|(_, last)| last.trim().eq_ignore_ascii_case(app)).map_or(t, |(rest, _)| rest);
    let (track, artist) = t.rsplit_once(" - ").unwrap_or((t, ""));
    (track.trim().into(), artist.trim().into())
}

pub(super) fn now() -> Option<Media> {
    let p = current()?;
    let w = p.window as HWND;
    let (title, exe) = unsafe { (crate::win_title(w), crate::exe_of(w)) };
    let app_id = exe.rsplit(['\\', '/']).next().unwrap_or("").to_string();
    let (title, artist) = names(&title, app_id.strip_suffix(".exe").unwrap_or(&app_id));
    Some(Media { window: p.window, title, artist, playing: p.playing, app_id, at: wall_ms(), ..Default::default() })
}

/// Once a second: the next track changes the title alone, which nobody reports.
pub(crate) fn watch() {
    let shown = super::MEDIA.lock().unwrap().clone().filter(|m| m.window != 0);
    let Some(shown) = shown else { return };
    let same = now().is_some_and(|m| (m.window, m.playing, &m.title, &m.artist) == (shown.window, shown.playing, &shown.title, &shown.artist));
    if !same {
        super::poll_media();
    }
}

/// `cmd` as in `media::media`.
pub(super) fn press(window: isize, cmd: u8) {
    let Some(p) = PLAYERS.lock().unwrap().iter().find(|p| p.window == window).cloned() else { return };
    if let Some(i) = button(cmd, p.playing) {
        unsafe { thumbbar::click(window as HWND, p.ids[i]) };
    }
}

/// Which of the three buttons does it; None when there is nothing to do.
fn button(cmd: u8, playing: bool) -> Option<usize> {
    match cmd {
        0 => Some(0),
        2 => Some(2),
        3 | 5 => playing.then_some(1),
        4 => (!playing).then_some(1),
        _ => Some(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buttons(tips: &[&str]) -> Vec<TbButton> {
        (0..).zip(tips).map(|(id, t)| TbButton { id, tip: Some(t.to_string()), ..Default::default() }).collect()
    }

    #[test]
    fn previous_play_next_is_a_player_and_other_buttons_are_not() {
        assert_eq!(transport(&buttons(&["Previous", "Pause", "Next"])), Some(([0, 1, 2], true)));
        assert_eq!(transport(&buttons(&["Like", "Previous", "Play (Space)", "Next track"])), Some(([1, 2, 3], false)));
        assert_eq!(transport(&buttons(&["السابق", "إيقاف مؤقت", "التالي"])), Some(([0, 1, 2], true)));
        for other in [&["Mute", "Camera", "Leave"][..], &["Stop", "Pause", "Mark"], &["Play", "Next"], &["", "", ""]] {
            assert_eq!(transport(&buttons(other)), None, "{other:?}");
        }
    }

    #[test]
    fn a_player_counts_from_its_first_track_and_the_last_to_start_comes_first() {
        let mut all = Vec::new();
        assert!(!update(&mut all, 7, Some(([0, 1, 2], false))), "only opened");
        assert!(update(&mut all, 7, Some(([0, 1, 2], true))));
        assert!(!update(&mut all, 7, Some(([0, 1, 2], true))), "no news");
        assert!(update(&mut all, 8, Some(([4, 5, 6], true))));
        assert!(update(&mut all, 7, Some(([0, 1, 2], false))), "paused: it stays");
        assert_eq!(all.iter().map(|p| (p.window, p.playing)).collect::<Vec<_>>(), [(7, false), (8, true)]);
        assert!(update(&mut all, 7, Some(([0, 1, 2], true))));
        assert_eq!(all.iter().map(|p| p.window).collect::<Vec<_>>(), [8, 7]);
        assert!(update(&mut all, 7, None), "its buttons are gone");
        assert!(!update(&mut all, 7, None));
        assert_eq!(all.len(), 1);
    }

    #[test]
    fn the_windows_title_names_the_track() {
        let names = |t| { let (a, b) = names(t, "anghami"); format!("{a}|{b}") };
        assert_eq!(names("Without Me - Eminem"), "Without Me|Eminem");
        assert_eq!(names("Lose Yourself - Live - Eminem - Anghami"), "Lose Yourself - Live|Eminem");
        assert_eq!(names("Anghami"), "Anghami|");
        assert_eq!(names("Twenty-One"), "Twenty-One|");
    }

    #[test]
    fn stop_and_pause_press_the_middle_button_only_while_it_plays() {
        assert_eq!([0, 1, 2].map(|c| button(c, true)), [Some(0), Some(1), Some(2)]);
        assert_eq!([3, 4, 5].map(|c| button(c, true)), [Some(1), None, Some(1)]);
        assert_eq!([3, 4, 5].map(|c| button(c, false)), [None, Some(1), None]);
    }
}
