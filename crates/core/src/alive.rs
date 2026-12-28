//! What keeps Lumbi alive on the bar while it has nothing to do: where its eyes go, when it blinks, glances or stretches, and
//! when it dozes off and wakes. Only what is decided: who asks where the pointer is, and how seldom, is told here too
//! ([`Beat::next`]), for whoever has the timer.

/// Something it does by itself, once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trick {
    Blink,
    Glance,
    Stretch,
}

/// What came of asking once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beat {
    /// When to ask again, ms.
    pub next: u32,
    pub trick: Option<Trick>,
    /// The eyes are on the pointer; else it looks ahead.
    pub looks: bool,
    pub asleep: bool,
}

/// The pointer moves, it is still, and nobody is there.
const MOVING: u32 = 60;
const STILL: u32 = 250;
const DOZING: u32 = 1500;
/// How long the pointer is asked for that often once it has stopped, and until the eyes leave it, ms.
const TAIL: u64 = 600;
const BORED: u64 = 5000;
/// How long nobody touches anything before it dozes off, ms.
const DOZE: u64 = 180_000;

pub struct Alive {
    at: (i32, i32),
    /// When the pointer moved, when anything of the PC was touched, and which touch that was.
    moved: u64,
    touched: u64,
    touch: u32,
    /// When it does something by itself, and what makes no two waits the same.
    trick: u64,
    seed: u32,
}

impl Alive {
    pub fn new(now: u64) -> Self {
        Alive { at: (i32::MIN, 0), moved: now, touched: now, touch: 0, trick: now + 3000, seed: now as u32 | 1 }
    }

    /// The pointer is there at `now` (ms), and the last time anything was touched is known by that number. `free`: it has
    /// nothing else to do, and may do something of its own.
    pub fn beat(&mut self, now: u64, at: (i32, i32), touch: u32, free: bool) -> Beat {
        if std::mem::replace(&mut self.touch, touch) != touch {
            self.touched = now;
        }
        if std::mem::replace(&mut self.at, at) != at {
            (self.moved, self.touched) = (now, now);
        }
        let (still, asleep) = (now - self.moved, free && now - self.touched >= DOZE);
        let mut trick = None;
        if now >= self.trick {
            let n = self.chance();
            // (Every four to eight seconds. Mostly a blink.)
            self.trick = now + 4000 + u64::from(n >> 8) % 4000;
            if free && !asleep {
                trick = Some(match n % 12 {
                    0 | 1 if still > BORED => Trick::Glance,
                    2 if still > BORED => Trick::Stretch,
                    _ => Trick::Blink,
                });
            }
        }
        let next = if asleep { DOZING } else if still < TAIL { MOVING } else { STILL };
        Beat { next, trick, looks: still < BORED, asleep }
    }

    /// (Xorshift: nobody has to be unable to guess it.)
    fn chance(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }
}

/// How many places the eyes have from the middle to a side, and up or down: between two of them nobody sees a difference, so
/// nothing is told to the compositor.
pub const ACROSS: i8 = 12;
pub const UP: i8 = 5;

/// Where the eyes go for something that far from them, px at 100 %: a lot for what is near, and little more for what is far.
pub fn gaze((x, y): (f32, f32)) -> (i8, i8) {
    let part = |far: f32, half: f32, places: i8| (far / (far.abs() + half) * f32::from(places)).round() as i8;
    (part(x, 160.0, ACROSS), part(y, 160.0, UP))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eyes_go_where_the_pointer_is() {
        assert_eq!(gaze((0.0, 0.0)), (0, 0));
        let (near, far, farther) = (gaze((60.0, -40.0)), gaze((900.0, -500.0)), gaze((-4000.0, 2000.0)));
        assert!(near.0 > 0 && near.1 < 0 && far.0 > near.0 && far.1 < near.1);
        assert!(farther.0 >= -ACROSS && farther.0 < -9 && farther.1 <= UP && farther.1 > 3);
        // A hand that shakes moves nothing.
        assert_eq!(gaze((900.0, -500.0)), gaze((903.0, -498.0)));
    }

    /// Asked often only while it moves; and still, some four times a second: the eyes have to be on it as it sets off.
    #[test]
    fn a_still_pointer_is_hardly_asked_for() {
        let mut alive = Alive::new(0);
        assert_eq!(alive.beat(100, (1, 1), 1, true).next, MOVING);
        assert_eq!(alive.beat(200, (2, 1), 2, true).next, MOVING);
        let (mut now, mut asked) = (200, 0);
        while now < 60_200 {
            now += u64::from(alive.beat(now, (2, 1), 2, true).next);
            asked += 1;
        }
        assert!(asked < 260, "{asked} in a minute");
        assert!(alive.beat(now, (3, 1), 3, true).looks);
    }

    /// It does something now and then, not while it is busy; the eyes leave a pointer that stays; and with nobody there it
    /// dozes, until something is touched: a key is enough.
    #[test]
    fn it_dozes_with_nobody_there() {
        let mut alive = Alive::new(0);
        let (mut now, mut tricks, mut slept) = (0, Vec::new(), None);
        while now < DOZE + 60_000 {
            let beat = alive.beat(now, (5, 5), 1, true);
            assert_eq!(beat.looks, now < BORED, "{now}");
            assert!(beat.trick.is_none() || !beat.asleep);
            tricks.extend(beat.trick);
            if beat.asleep {
                slept.get_or_insert(now);
            }
            now += u64::from(beat.next);
        }
        assert!(slept.is_some_and(|at| (DOZE..DOZE + 2000).contains(&at)));
        for trick in [Trick::Blink, Trick::Glance, Trick::Stretch] {
            assert!(tricks.contains(&trick), "{trick:?} in {tricks:?}");
        }
        assert!((20..=50).contains(&tricks.len()), "{}", tricks.len());
        assert!(!alive.beat(now, (5, 5), 2, true).asleep);
        let mut busy = Alive::new(0);
        assert!((0..600).all(|n| matches!(busy.beat(n * 1000, (5, 5), 1, false), Beat { trick: None, asleep: false, .. })));
    }
}
