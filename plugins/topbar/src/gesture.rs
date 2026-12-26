//! Three-finger touchpad swipes, read from the touchpad's own contacts (touchpad.rs). Pure, so the rule is tested on the host.
//!
//! Which directions are the bar's comes from Windows' swipe setting (swipes.rs): those Explorer was told to leave alone. A frame
//! is the touching contacts at one moment, each as (x, y) in millimetres from the pad's top left corner, so a swipe is the same
//! length across and down whatever the pad's shape.

mod drag;

use crate::swipes::{Dir, Take};
use drag::Drag;
pub(crate) use drag::Way;

/// What a frame asks the bar to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Act {
    ShowDesktop,
    /// open the app switcher on the next window (`back`: the one before), like Alt+Tab / Alt+Shift+Tab
    Switch { back: bool },
    /// the fingers moved on by another step (drag.rs): select the next card that way, one of eight
    Step(Way),
    /// the fingers were lifted: switch to the selected window
    Commit,
    /// a fourth finger came: close the switcher without switching (four-finger gestures are Windows')
    Cancel,
}

/// How far the three fingers travel before the swipe counts, in mm.
const MOVE: f32 = 7.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Idle,
    /// three fingers down at this centroid; no direction yet
    Armed(f32, f32),
    /// switching apps: the fingers' way through the grid
    Switching(Drag),
    /// the gesture is decided (or is not ours): nothing more until every finger is lifted
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tracker {
    state: State,
}

impl Default for Tracker {
    fn default() -> Self {
        Tracker { state: State::Idle }
    }
}

fn centroid(pts: &[(f32, f32)]) -> (f32, f32) {
    let n = pts.len() as f32;
    let (x, y) = pts.iter().fold((0.0, 0.0), |(ax, ay), &(x, y)| (ax + x, ay + y));
    (x / n, y / n)
}

impl Tracker {
    /// A gesture has started: a frame with no fingers must still come (or is made up when the pad goes quiet).
    pub(crate) fn busy(&self) -> bool {
        self.state != State::Idle
    }

    /// Feeds one frame of touching contacts; `take` says per direction (`Dir` order) what is the bar's.
    pub(crate) fn frame(&mut self, pts: &[(f32, f32)], take: [Take; 4]) -> Option<Act> {
        match (self.state, pts.len()) {
            (State::Switching(_), 0) => {
                self.state = State::Idle;
                return Some(Act::Commit);
            }
            (_, 0) => self.state = State::Idle,
            // four or more fingers are Windows' own (desktops, Task View): not ours until all are lifted
            (State::Switching(_), n) if n > 3 => {
                self.state = State::Done;
                return Some(Act::Cancel);
            }
            (_, n) if n > 3 => self.state = State::Done,
            (State::Idle, 3) => {
                let (x, y) = centroid(pts);
                self.state = State::Armed(x, y);
            }
            (State::Armed(x0, y0), 3) => {
                let (x, y) = centroid(pts);
                let (dx, dy) = (x - x0, y - y0);
                if dx.abs().max(dy.abs()) < MOVE {
                    return None;
                }
                // y grows downwards on the pad
                let dir = if dx.abs() > dy.abs() {
                    if dx < 0.0 { Dir::Left } else { Dir::Right }
                } else if dy < 0.0 {
                    Dir::Up
                } else {
                    Dir::Down
                };
                self.state = State::Done;
                match take[dir as usize] {
                    Take::Desktop => return Some(Act::ShowDesktop),
                    Take::Switch => {
                        self.state = State::Switching(Drag::new(3, (x, y), dir == Dir::Left));
                        return Some(Act::Switch { back: dir == Dir::Left });
                    }
                    Take::None => {}
                }
            }
            (State::Switching(mut drag), n @ 2..=3) => {
                let way = drag.frame(n, centroid(pts));
                self.state = State::Switching(drag);
                return way.map(Act::Step);
            }
            // a finger lifted or landed for a frame (the pad reports such blips mid-swipe): keep the start point
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default setting: switch apps left and right, show desktop down (Task View up stays Windows').
    const DEFAULT: [Take; 4] = [Take::Switch, Take::None, Take::Switch, Take::Desktop];
    const NONE: [Take; 4] = [Take::None; 4];

    /// Three fingers 15 mm apart around (x, y) mm.
    fn three(x: f32, y: f32) -> [(f32, f32); 3] {
        [(x - 15.0, y), (x, y + 3.0), (x + 15.0, y)]
    }

    /// A swipe from (50, 30) mm by `to` mm in ten frames, then the fingers lifted.
    fn swipe(t: &mut Tracker, to: (f32, f32), take: [Take; 4]) -> Vec<Act> {
        let mut out = vec![];
        for i in 0..=10 {
            let f = i as f32 / 10.0;
            out.extend(t.frame(&three(50.0 + to.0 * f, 30.0 + to.1 * f), take));
        }
        out.extend(t.frame(&[], take));
        out
    }

    #[test]
    fn three_finger_swipe_down_shows_the_desktop_once() {
        let mut t = Tracker::default();
        assert_eq!(swipe(&mut t, (0.0, 25.0), DEFAULT), vec![Act::ShowDesktop]);
        // and again on the next swipe (desktop::toggle brings the windows back)
        assert_eq!(swipe(&mut t, (2.0, 20.0), DEFAULT), vec![Act::ShowDesktop]);
        assert!(!t.busy());
    }

    #[test]
    fn up_short_and_still_do_nothing() {
        let mut t = Tracker::default();
        assert!(swipe(&mut t, (0.0, -25.0), DEFAULT).is_empty()); // Task View: Windows'
        assert!(swipe(&mut t, (0.0, 5.0), DEFAULT).is_empty()); // a three-finger tap barely moves
        assert!(swipe(&mut t, (0.0, 0.0), DEFAULT).is_empty());
    }

    #[test]
    fn direction_is_judged_in_millimetres() {
        // 12 mm across and 11 mm down is sideways, whatever the pad's aspect ratio
        let mut t = Tracker::default();
        assert_eq!(swipe(&mut t, (12.0, 11.0), DEFAULT).first(), Some(&Act::Switch { back: false }));
        assert_eq!(swipe(&mut t, (11.0, 12.0), DEFAULT), vec![Act::ShowDesktop]);
    }

    #[test]
    fn a_direction_taken_for_the_desktop_anywhere_shows_it() {
        let up_desktop = [Take::None, Take::Desktop, Take::None, Take::None];
        let mut t = Tracker::default();
        assert_eq!(swipe(&mut t, (0.0, -25.0), up_desktop), vec![Act::ShowDesktop]);
        assert!(swipe(&mut t, (0.0, 25.0), up_desktop).is_empty());
        assert!(swipe(&mut t, (30.0, 0.0), up_desktop).is_empty());
    }

    #[test]
    fn four_fingers_and_two_fingers_are_not_ours() {
        let mut t = Tracker::default();
        let four = |y: f32| [(20.0, y), (40.0, y), (60.0, y), (80.0, y)];
        for i in 0..10 {
            assert_eq!(t.frame(&four(20.0 + i as f32 * 4.0), DEFAULT), None);
        }
        t.frame(&[], DEFAULT);
        for i in 0..10 {
            let y = 20.0 + i as f32 * 4.0;
            assert_eq!(t.frame(&[(40.0, y), (60.0, y)], DEFAULT), None); // scrolling
        }
    }

    #[test]
    fn a_fourth_finger_mid_gesture_hands_it_to_windows() {
        let mut t = Tracker::default();
        t.frame(&three(50.0, 20.0), DEFAULT);
        t.frame(&[(10.0, 20.0), (30.0, 20.0), (50.0, 20.0), (70.0, 20.0)], DEFAULT);
        assert_eq!(t.frame(&three(50.0, 50.0), DEFAULT), None);
    }

    #[test]
    fn a_one_frame_blip_keeps_the_start_point() {
        let mut t = Tracker::default();
        t.frame(&three(50.0, 20.0), DEFAULT);
        t.frame(&[(40.0, 23.0), (50.0, 23.0)], DEFAULT);
        assert_eq!(t.frame(&three(50.0, 35.0), DEFAULT), Some(Act::ShowDesktop));
    }

    #[test]
    fn nothing_taken_nothing_done() {
        let mut t = Tracker::default();
        assert!(swipe(&mut t, (0.0, 25.0), NONE).is_empty());
        assert!(swipe(&mut t, (30.0, 0.0), NONE).is_empty());
    }

    #[test]
    fn a_sideways_swipe_opens_the_switcher_steps_and_switches_on_lift() {
        let mut t = Tracker::default();
        // 35 mm to the right in ten frames: opens past 7 mm (next window), then the cards the fingers pass (drag.rs)
        let right = Act::Step(Way { dx: 1, dy: 0 });
        let acts = swipe(&mut t, (35.0, 0.0), DEFAULT);
        assert_eq!(acts, vec![Act::Switch { back: false }, right, right, Act::Commit]);
        let acts = swipe(&mut t, (-12.0, 2.0), DEFAULT);
        assert_eq!(acts, vec![Act::Switch { back: true }, Act::Commit]);
    }

    #[test]
    fn in_the_open_switcher_every_way_is_a_card() {
        let mut t = Tracker::default();
        t.frame(&three(50.0, 30.0), DEFAULT);
        assert_eq!(t.frame(&three(60.0, 30.0), DEFAULT), Some(Act::Switch { back: false }));
        // a swipe down is a row there, never the desktop; then up and to the left at once
        assert_eq!(t.frame(&three(60.0, 38.0), DEFAULT), Some(Act::Step(Way { dx: 0, dy: 1 })));
        let back: Vec<_> = (1..=20).filter_map(|i| t.frame(&three(60.0 - i as f32 * 0.5, 38.0 - i as f32 * 0.5), DEFAULT)).collect();
        assert_eq!(back, [Act::Step(Way { dx: -1, dy: -1 })]);
        assert_eq!(t.frame(&[(60.0, 30.0)], DEFAULT), None); // fingers lifting one by one
        assert!(t.busy());
        assert_eq!(t.frame(&[], DEFAULT), Some(Act::Commit));
    }

    #[test]
    fn a_fourth_finger_while_switching_cancels() {
        let mut t = Tracker::default();
        t.frame(&three(50.0, 30.0), DEFAULT);
        assert_eq!(t.frame(&three(65.0, 30.0), DEFAULT), Some(Act::Switch { back: false }));
        assert_eq!(t.frame(&[(10.0, 30.0), (30.0, 30.0), (50.0, 30.0), (70.0, 30.0)], DEFAULT), Some(Act::Cancel));
        assert_eq!(t.frame(&[], DEFAULT), None);
    }
}
