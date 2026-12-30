//! An exact model of the springs Windows' compositor runs. It moves them on its own thread and
//! answers a frame late, so an interrupted movement reads its position and velocity here and hands
//! both to the next spring.
use std::cell::Cell;
use std::time::Instant;

thread_local! {
    /// When this turn of the thread's loop began, if it says so; and from when to when the last ones that took long were.
    static TURN: Cell<Option<Instant>> = const { Cell::new(None) };
    static LONG: Cell<[Option<(Instant, Instant)>; 16]> = const { Cell::new([None; 16]) };
}

/// The thread's loop begins a turn. What is told in a turn reaches the compositor as it ends: a spring told in one that takes long
/// starts that much later, and the model has to know, or who turns around soon after would start from where nothing was seen.
pub fn turn_begins() {
    TURN.set(Some(Instant::now()));
}

/// That turn is over.
pub fn turn_ends() {
    let (Some(begun), now) = (TURN.take(), Instant::now()) else { return };
    if now - begun > std::time::Duration::from_millis(2) {
        let mut long = LONG.get();
        long.rotate_right(1);
        long[0] = Some((begun, now));
        LONG.set(long);
    }
}

/// When what was told then started to move.
fn started(told: Instant) -> Instant {
    if TURN.get().is_some_and(|begun| told >= begun) {
        return told.max(Instant::now());
    }
    LONG.get().iter().flatten().find(|(from, to)| (*from..*to).contains(&told)).map_or(told, |(_, to)| *to)
}

/// One run of a spring, from `from` to `to`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spring {
    pub from: f32,
    pub to: f32,
    /// At the start, in units per second.
    pub velocity: f32,
    /// Damping ratio: below 1 it overshoots, from 1 on it doesn't.
    pub damping: f32,
    /// Seconds, above 0. 1/ω, with ω the undamped angular frequency in rad/s, and not the time of
    /// one oscillation, which is how Microsoft's documentation of `SpringScalarNaturalMotionAnimation`
    /// reads. Others who measured it say so.
    /// TODO: check it here against the real compositor; until then it is their word.
    pub period: f32,
}

impl Spring {
    /// Position and velocity `t` seconds after the start: x'' = -ω²(x - to) - 2ζω x', solved.
    pub fn at(&self, t: f32) -> (f32, f32) {
        let (t, w, z) = (t as f64, 1.0 / self.period as f64, self.damping as f64);
        let (d, v) = (self.from as f64 - self.to as f64, self.velocity as f64);
        let fade = (-z * w * t).exp();
        // The two solutions that start as (1, 0) and (0, 1), both already faded.
        let (c, s) = if z < 1.0 {
            let q = w * (1.0 - z * z).sqrt();
            (fade * (q * t).cos(), fade * (q * t).sin() / q)
        } else if z == 1.0 {
            (fade, fade * t)
        } else {
            // cosh and sinh, with the fade inside: on their own they overflow in a long rest.
            let q = w * (z * z - 1.0).sqrt();
            let (slow, fast) = (((q - z * w) * t).exp(), ((-q - z * w) * t).exp());
            ((slow + fast) / 2.0, (slow - fast) / (2.0 * q))
        };
        let x = d * c + (v + z * w * d) * s;
        let vel = v * c - (w * w * d + z * w * v) * s;
        ((self.to as f64 + x) as f32, vel as f32)
    }

    /// Whether at `t` it is within `eps` of its end, and slower than `eps` per second.
    pub fn settled(&self, t: f32, eps: f32) -> bool {
        let (x, v) = self.at(t);
        (x - self.to).abs() <= eps && v.abs() <= eps
    }
}

/// One moving number.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    spring: Spring,
    since: Instant,
}

impl Motion {
    /// Below this, in units and units per second, nobody sees it move.
    const STILL: f32 = 0.001;

    /// Still, at `value`.
    pub fn rest(value: f32) -> Self {
        let spring = Spring { from: value, to: value, velocity: 0.0, damping: 1.0, period: 1.0 };
        Motion { spring, since: Instant::now() }
    }

    /// At `value`, let go of there at that speed.
    pub fn thrown(value: f32, velocity: f32) -> Self {
        let mut motion = Motion::rest(value);
        motion.spring.velocity = velocity;
        motion
    }

    /// Head for `to` from wherever it is at `now`, keeping its speed. The compositor's spring has to
    /// start with the `from` and `velocity` of the one returned.
    pub fn go(&mut self, now: Instant, to: f32, damping: f32, period: f32) -> Spring {
        let (from, velocity) = self.spring.at(self.elapsed(now));
        self.spring = Spring { from, to, velocity, damping, period };
        self.since = now;
        self.spring
    }

    /// All of its way that much further on, with the speed it has.
    pub fn shift(&mut self, by: f32) {
        self.spring.from += by;
        self.spring.to += by;
    }

    /// The damping and the period of the spring that moves it.
    pub fn feel(&self) -> (f32, f32) {
        (self.spring.damping, self.spring.period)
    }

    pub fn value(&self, now: Instant) -> f32 {
        self.spring.at(self.elapsed(now)).0
    }

    /// Units per second.
    pub fn velocity(&self, now: Instant) -> f32 {
        self.spring.at(self.elapsed(now)).1
    }

    pub fn moving(&self, now: Instant) -> bool {
        !self.spring.settled(self.elapsed(now), Self::STILL)
    }

    fn elapsed(&self, now: Instant) -> f32 {
        now.saturating_duration_since(started(self.since)).as_secs_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Under-damped, critical (and a hair to each side of it), over-damped.
    const DAMPINGS: [f32; 6] = [0.3, 0.82, 0.999_999_9, 1.0, 1.000_000_1, 2.5];

    fn spring(damping: f32) -> Spring {
        Spring { from: 48.0, to: 600.0, velocity: -900.0, damping, period: 0.055 }
    }

    #[test]
    fn matches_the_equation_integrated_in_small_steps() {
        for damping in DAMPINGS {
            let s = spring(damping);
            let (w, z, to) = (1.0 / s.period as f64, damping as f64, s.to as f64);
            let (mut x, mut v) = (s.from as f64, s.velocity as f64);
            let pull = |x: f64, v: f64| -w * w * (x - to) - 2.0 * z * w * v;
            let h = 1e-5;
            for step in 0..=100_000 {
                if step % 1000 == 0 {
                    let (mx, mv) = s.at((step as f64 * h) as f32);
                    assert!((mx as f64 - x).abs() < 0.01, "ζ {damping}, step {step}: {mx} and {x}");
                    assert!((mv as f64 - v).abs() < 0.1, "ζ {damping}, step {step}: {mv} and {v}");
                }
                // The midpoint method.
                let (hx, hv) = (x + v * h / 2.0, v + pull(x, v) * h / 2.0);
                (x, v) = (x + hv * h, v + pull(hx, hv) * h);
            }
        }
    }

    #[test]
    fn ends_at_its_target_and_stays() {
        for damping in DAMPINGS {
            let s = spring(damping);
            assert!(!s.settled(0.0, 0.001) && !s.settled(0.1, 0.001));
            for t in [5.0, 60.0, 1e6] {
                assert!(s.settled(t, 0.001), "ζ {damping} at {t} s: {:?}", s.at(t));
            }
        }
    }

    #[test]
    fn a_change_of_mind_keeps_place_and_speed() {
        let start = Instant::now();
        let mut m = Motion::rest(48.0);
        m.go(start, 600.0, 0.82, 0.055);
        let mid = start + Duration::from_millis(60);
        let (x, v) = (m.value(mid), m.velocity(mid));
        assert!(x > 48.0 && x < 600.0 && v > 1000.0 && m.moving(mid));

        let back = m.go(mid, 48.0, 1.0, 0.04);
        assert_eq!((back.from, back.velocity, back.to), (x, v, 48.0));
        assert_eq!((m.value(mid), m.velocity(mid)), (x, v));
        assert!(m.value(mid + Duration::from_millis(2)) > x, "it still carries on a little");
        let end = mid + Duration::from_secs(2);
        assert!(!m.moving(end) && (m.value(end) - 48.0).abs() < 0.001);
    }

    #[test]
    fn what_is_told_in_a_long_turn_starts_as_it_ends() {
        turn_begins();
        let mut m = Motion::rest(48.0);
        m.go(Instant::now(), 600.0, 0.82, 0.055);
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(m.value(Instant::now()), 48.0, "nobody has seen it move yet");
        turn_ends();
        let over = Instant::now();
        assert!(m.value(over) < 60.0, "{}", m.value(over));
        let mut quick = Motion::rest(48.0);
        quick.go(over, 600.0, 0.82, 0.055);
        let later = over + Duration::from_millis(60);
        assert!((m.value(later) - quick.value(later)).abs() < 10.0, "and from there on as any other");
    }

    #[test]
    fn going_where_it_already_rests_is_not_moving() {
        let now = Instant::now();
        let mut m = Motion::rest(48.0);
        assert!(!m.moving(now));
        m.go(now, 48.0, 0.82, 0.055);
        for ms in [0, 10, 1000] {
            let t = now + Duration::from_millis(ms);
            assert!(!m.moving(t) && m.value(t) == 48.0 && m.velocity(t) == 0.0);
        }
    }
}
