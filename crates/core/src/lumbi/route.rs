//! The way Lumbi's own pointer goes from one place of the screen to another: as a hand would, a little bent, quick to leave
//! and slow to arrive.
use std::time::Duration;

/// How long it takes: more the farther, and never so long that it is waited for.
pub fn lasts(from: (f32, f32), to: (f32, f32)) -> Duration {
    let far = (to.0 - from.0).hypot(to.1 - from.1);
    // (With what is as far as a small monitor is wide it takes nearly all.)
    Duration::from_millis(250 + (200.0 * (far / 1400.0).min(1.0).sqrt()) as u64)
}

/// Where it is at that part (0 to 1) of its time.
pub fn at(from: (f32, f32), to: (f32, f32), part: f32) -> (f32, f32) {
    let part = part.clamp(0.0, 1.0);
    // (Its speed is highest at a third of the way.)
    let done = 1.0 - (1.0 - part * part * (3.0 - 2.0 * part)).powf(1.6);
    let (x, y) = (to.0 - from.0, to.1 - from.1);
    let far = x.hypot(y);
    if far < 1.0 {
        return if part < 1.0 { from } else { to };
    }
    // Bent to the side that is up, for that is how a thing that is thrown goes.
    let bend = (far * 0.12).min(110.0) * 4.0 * done * (1.0 - done);
    let side = if x >= 0.0 { 1.0 } else { -1.0 };
    (from.0 + x * done + y / far * bend * side, from.1 + y * done - x / far * bend * side)
}

/// How much it leans the way it goes, degrees.
pub fn leans(from: (f32, f32), to: (f32, f32)) -> f32 {
    ((to.0 - from.0) / 40.0).clamp(-12.0, 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAYS: [((f32, f32), (f32, f32)); 5] = [((0.0, 0.0), (900.0, 0.0)), ((-1900.0, 900.0), (2400.0, -300.0)), ((10.0, 700.0), (10.0, 20.0)), ((500.0, 5.0), (460.0, 9.0)), ((3.0, 3.0), (3.0, 3.0))];

    #[test]
    fn it_gets_there_in_a_moment() {
        for (from, to) in WAYS {
            assert!((250..=450).contains(&lasts(from, to).as_millis()), "{from:?} {to:?}");
            let (start, end) = (at(from, to, 0.0), at(from, to, 1.0));
            assert!((start.0 - from.0).hypot(start.1 - from.1) < 0.01 && (end.0 - to.0).hypot(end.1 - to.1) < 0.01, "{start:?} {end:?}");
        }
        assert!(lasts(WAYS[0].0, WAYS[0].1) > lasts(WAYS[3].0, WAYS[3].1));
    }

    /// Bent, up and only a little, and it never goes back nor jumps.
    #[test]
    fn it_goes_as_a_hand_does() {
        let (from, to) = ((0.0, 0.0), (900.0, 0.0));
        let way: Vec<_> = (0..=30).map(|n| at(from, to, n as f32 / 30.0)).collect();
        assert!(way.windows(2).all(|two| two[1].0 >= two[0].0 && two[1].0 - two[0].0 < 90.0));
        let high = way.iter().map(|p| p.1).fold(0.0, f32::min);
        assert!((-111.0..-60.0).contains(&high), "{high}");
        assert!(way[15].0 > 450.0, "slow to arrive");
        assert!(leans(from, to) > 0.0 && leans(to, from) < 0.0);
    }
}
