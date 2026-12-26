//! The fingers in the open Alt+Tab grid: which of the eight ways they go, and when that is a step. Pure, like gesture.rs.
//!
//! The way is that of the last few millimetres, not of the whole path since the last step: whoever goes right past a card and
//! then down means the card under it, not the one aside.

/// How far the fingers travel for each further card sideways, in mm.
const STEP: f32 = 8.0;
/// The same for each further row. Shorter: three fingers stand one over the other, so the upper one is soon at the pad's edge.
const ROW: f32 = 7.0;
/// Added to the first card sideways as long as the swipe that opened the grid just runs on, which is no choice of a card.
const RUN: f32 = 5.0;
/// The hand rests when it moved less than this, in mm, in so many frames.
const REST: (f32, u8) = (0.25, 8);
/// Going back this far, in mm, is a turn: the way back is counted from where it began.
const BACK: f32 = 1.5;
/// The way is judged over this length of path, in mm.
const TOW: f32 = 2.0;
/// From this much of the longer axis on, the shorter one counts too and the way is a slanting one (27 degrees).
const SLANT: f32 = 0.5;
/// A finger more or less for fewer frames than this is a blip of the pad, or the hand being lifted finger by finger.
const BLIP: u8 = 10;

/// A step in the grid: a card to the left or right (`dx`), a row up or down (`dy`, which grows downwards), or both at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Way {
    pub dx: i32,
    pub dy: i32,
}

impl Way {
    /// As `ALT_TAB`'s wp: 0 the next card, 1 the one before (as from the keyboard), 2 to 7 to another row.
    pub(crate) fn wp(self) -> usize {
        if self.dy == 0 { (self.dx < 0) as usize } else { (2 * (self.dx + 2)) as usize + (self.dy < 0) as usize }
    }

    pub(crate) fn of(wp: usize) -> Way {
        if wp < 2 { Way { dx: 1 - 2 * wp as i32, dy: 0 } } else { Way { dx: (wp / 2) as i32 - 2, dy: 1 - 2 * (wp % 2) as i32 } }
    }
}

/// The path along one axis since the last step, rest or turn, and the furthest it was.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Path {
    now: f32,
    far: f32,
}

impl Path {
    fn at(v: f32) -> Path {
        Path { now: v, far: v }
    }

    /// On by `d`; true when that is a turn back.
    fn on(&mut self, d: f32) -> bool {
        self.now += d;
        if self.now * self.far >= 0.0 && self.now.abs() >= self.far.abs() {
            self.far = self.now;
        } else if (self.now - self.far).abs() >= BACK {
            *self = Path::at(self.now - self.far);
            return true;
        }
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Drag {
    /// how many fingers are followed, and for how many frames there was another number
    fingers: (usize, u8),
    last: (f32, f32),
    /// a point towed behind the fingers on a line of `TOW`: from it to them is the way they go
    tail: (f32, f32),
    /// whether that way goes sideways and up or down
    lean: (bool, bool),
    path: (Path, Path),
    /// `RUN` until the opening swipe is over
    run: f32,
    /// where the fingers were so many frames ago
    then: ((f32, f32), u8),
}

impl Drag {
    /// The grid was opened by a sideways swipe that is now at `at`.
    pub(super) fn new(fingers: usize, at: (f32, f32), back: bool) -> Drag {
        let tail = (if back { at.0 + TOW } else { at.0 - TOW }, at.1);
        Drag { fingers: (fingers, 0), last: at, tail, lean: (true, false), path: Default::default(), run: RUN, then: (at, 0) }
    }

    pub(super) fn frame(&mut self, fingers: usize, at: (f32, f32)) -> Option<Way> {
        let (dx, dy) = (at.0 - self.last.0, at.1 - self.last.1);
        if fingers != self.fingers.0 {
            self.fingers.1 += 1;
            if self.fingers.1 >= BLIP {
                // one slid over the edge of the pad, or came back: the middle of the others is elsewhere, the hand is not
                self.fingers = (fingers, 0);
                self.tail = (self.tail.0 + dx, self.tail.1 + dy);
                self.last = at;
                self.then = (at, 0);
            }
            return None;
        }
        self.fingers.1 = 0;
        self.last = at;
        self.then.1 += 1;
        if self.then.1 >= REST.1 {
            if (at.0 - self.then.0.0).hypot(at.1 - self.then.0.1) < REST.0 {
                // whatever comes next is a way of its own, from here
                (self.path, self.run, self.tail) = (Default::default(), 0.0, at);
            }
            self.then = (at, 0);
        }
        let (tx, ty) = (at.0 - self.tail.0, at.1 - self.tail.1);
        let len = tx.hypot(ty);
        if len > TOW {
            self.tail = (at.0 - tx * TOW / len, at.1 - ty * TOW / len);
        }
        let was = self.lean;
        if len > TOW / 2.0 {
            // shorter: turning back on the same line, which stays the way
            self.lean = (tx.abs() >= ty.abs() * SLANT, ty.abs() >= tx.abs() * SLANT);
        }
        // what the fingers drift aside of a straight way is forgotten; when they turn, the turn is part of the new way
        let along = |on: bool, was: bool, path: &mut Path, d: f32, tow: f32| {
            if on && was { return path.on(d); }
            *path = Path::at(if on { tow } else { 0.0 });
            false
        };
        if along(self.lean.0, was.0, &mut self.path.0, dx, tx) {
            self.run = 0.0;
        }
        along(self.lean.1, was.1, &mut self.path.1, dy, ty);
        let (x, y) = (self.path.0.now, self.path.1.now);
        let part = (x.abs() / (STEP + self.run), y.abs() / ROW);
        let most = part.0.max(part.1);
        if most < 1.0 || (self.lean == (true, true) && part.0.min(part.1) < 0.5) {
            return None;
        }
        let sign = |on: bool, v: f32| if on { v.signum() as i32 } else { 0 };
        let way = Way { dx: sign(self.lean.0, x), dy: sign(self.lean.1, y) };
        // what is left of the path counts for the next step
        self.path = (Path::at(x * (1.0 - 1.0 / most)), Path::at(y * (1.0 - 1.0 / most)));
        self.run = 0.0;
        Some(way)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT: Way = Way { dx: 1, dy: 0 };
    const LEFT: Way = Way { dx: -1, dy: 0 };
    const DOWN: Way = Way { dx: 0, dy: 1 };
    const UP: Way = Way { dx: 0, dy: -1 };

    /// The fingers go by `legs` mm, one after the other, a quarter of a millimetre per frame.
    fn go(d: &mut Drag, legs: &[(f32, f32)]) -> Vec<Way> {
        let mut out = vec![];
        for &(x, y) in legs {
            let (n, from) = ((x.hypot(y) * 4.0).ceil(), d.last);
            out.extend((1..=n as i32).filter_map(|i| d.frame(d.fingers.0, (from.0 + x * i as f32 / n, from.1 + y * i as f32 / n))));
        }
        out
    }

    fn open() -> Drag {
        Drag::new(3, (57.0, 30.0), false)
    }

    /// The same, with the first card behind it: every further one is `STEP` away.
    fn on() -> Drag {
        Drag { run: 0.0, ..open() }
    }

    #[test]
    fn every_way_is_a_step_and_back_again() {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if (dx, dy) == (0, 0) { continue; }
                let (way, back) = (Way { dx, dy }, Way { dx: -dx, dy: -dy });
                // from any way the fingers went before; 11 mm along each axis is one step, not two
                let (x, y) = (dx as f32 * 11.0, dy as f32 * 11.0);
                assert_eq!(go(&mut on(), &[(x, y)]), [way], "{way:?}");
                assert_eq!(go(&mut on(), &[(x, y), (-x, -y)]), [way, back], "{way:?} and back");
                assert_eq!(Way::of(way.wp()), way);
            }
        }
        assert_eq!([RIGHT.wp(), LEFT.wp()], [0, 1], "as the keyboard's Tab and Shift+Tab");
    }

    #[test]
    fn a_hand_is_never_quite_level() {
        // 20 degrees off a straight way is that way, however long; 27 and more is the slanting one
        assert_eq!(go(&mut on(), &[(33.0, 12.0)]), [RIGHT; 4]);
        assert_eq!(go(&mut on(), &[(-33.0, 12.0)]), [LEFT; 4]);
        assert_eq!(go(&mut on(), &[(8.0, 22.0)]), [DOWN; 3]);
        assert_eq!(go(&mut on(), &[(8.0, -22.0)]), [UP; 3]);
        assert_eq!(go(&mut on(), &[(17.0, 11.0)]), [Way { dx: 1, dy: 1 }; 2]);
        assert_eq!(go(&mut on(), &[(-10.0, -15.0)]), [Way { dx: -1, dy: -1 }; 2]);
    }

    #[test]
    fn a_turn_is_a_new_way_not_a_slanting_one() {
        // nearly on to the next card, then down: the card under this one. The same the other way round
        assert_eq!(go(&mut on(), &[(15.0, 0.0), (0.0, 10.0)]), [RIGHT, DOWN]);
        assert_eq!(go(&mut on(), &[(15.0, 0.0), (0.0, -10.0)]), [RIGHT, UP]);
        assert_eq!(go(&mut on(), &[(0.0, 13.0), (-12.0, 0.0)]), [DOWN, LEFT]);
        assert_eq!(go(&mut on(), &[(0.0, 10.0), (12.0, 0.0), (0.0, -10.0), (-12.0, 0.0)]), [DOWN, RIGHT, UP, LEFT]);
    }

    #[test]
    fn the_opening_swipe_runs_on_without_a_card() {
        assert!(go(&mut open(), &[(12.0, 1.0)]).is_empty());
        assert_eq!(go(&mut open(), &[(22.0, 1.0)]), [RIGHT; 2]);
        // over when the hand turns back or rests: from there a card is as far as any
        assert_eq!(go(&mut open(), &[(10.0, 1.0), (-9.0, 0.0)]), [LEFT]);
        let mut d = open();
        assert_eq!(go(&mut d, &[(10.0, 1.0)]), []);
        let at = d.last;
        assert!((0..2 * REST.1).all(|_| d.frame(3, at).is_none()));
        assert_eq!(go(&mut d, &[(7.0, 0.0)]), []);
        assert_eq!(go(&mut d, &[(2.0, 0.0)]), [RIGHT]);
        // up, down and aslant are no running on
        assert_eq!(go(&mut open(), &[(0.0, 10.0)]), [DOWN]);
        assert_eq!(go(&mut open(), &[(10.0, 10.0)]), [Way { dx: 1, dy: 1 }]);
    }

    #[test]
    fn a_finger_over_the_edge_leaves_the_others_going() {
        // the upper finger slides off the pad: the middle of the two left is 9 mm lower, which is no movement
        let mut d = on();
        assert_eq!(go(&mut d, &[(0.0, -5.0)]), []);
        let (x, y) = d.last;
        assert!((0..BLIP).all(|_| d.frame(2, (x, y + 9.0)).is_none()));
        assert_eq!(go(&mut d, &[(0.0, -5.0)]), [UP]);
        // a blip of a few frames is not even followed
        let (x, y) = d.last;
        assert!((0..BLIP - 1).all(|_| d.frame(3, (x + 20.0, y)).is_none()));
        assert_eq!(go(&mut d, &[(1.0, 0.0)]), []);
    }
}
