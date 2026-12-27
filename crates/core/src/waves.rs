//! From sound to the bars of the pill's waves: how strong each band is, from the low notes on the
//! left to the high ones on the right, thirty times a second. From v1's `media/levels.rs`, made
//! smaller: a quarter of the samples and of the transform, for a drawing two dozen px high.

/// How many bars. (The compositor is told four at a time: a multiple of 4.)
pub const BARS: usize = 16;
/// How strong each bar's band is, 0 to 1.
pub type Levels = [f32; BARS];
/// How many [`Levels`] come out of a second of sound.
pub const A_SECOND: u32 = 30;

/// Samples looked at each time: 43 ms of sound at `RATE`, in steps of 23 Hz.
const N: usize = 512;
/// The sound is brought down to about this many samples a second: what the bars show ends under
/// half of it.
const RATE: u32 = 12_000;
/// The bands go from here to there, Hz, each as many times wider than the last.
const LOW: f32 = 50.0;
const HIGH: f32 = 5_000.0;
/// How much of the way to a new level a bar goes in one step: up fast, down slowly (v1's, at 30 a second).
const UP: f32 = 0.8;
const DOWN: f32 = 0.34;

/// Hears samples and says the bars.
pub struct Ear {
    /// How many samples of the device's make one of ours, and those so far of the next.
    every: u32,
    sum: f32,
    count: u32,
    /// How many of our samples make a step, and those left of this one.
    step: u32,
    left: u32,
    /// The last `N` samples; the oldest is at `at`.
    ring: [f32; N],
    at: usize,
    /// The Hann window, and the transform's e^(-2πik/N) for k < N/2.
    window: [f32; N],
    turns: [(f32, f32); N / 2],
    /// The samples each bar takes of the transform, and what makes the high ones, which are weaker
    /// in any music, count as the low ones: 3 dB an octave.
    bands: [(usize, usize, f32); BARS],
    shown: Levels,
}

impl Ear {
    /// For a sound of `rate` samples a second.
    pub fn new(rate: u32) -> Self {
        let every = ((rate + RATE / 2) / RATE).max(1);
        let ours = (rate.max(1) as f32) / every as f32;
        let tau = std::f32::consts::TAU;
        let edge = |bar: usize| LOW * (HIGH / LOW).powf(bar as f32 / BARS as f32);
        let bin = |hz: f32| ((hz * N as f32 / ours) as usize).min(N / 2 - 1);
        Ear {
            every,
            sum: 0.0,
            count: 0,
            step: (ours as u32 / A_SECOND).max(1),
            left: (ours as u32 / A_SECOND).max(1),
            ring: [0.0; N],
            at: 0,
            window: std::array::from_fn(|i| 0.5 - 0.5 * (tau * i as f32 / (N - 1) as f32).cos()),
            turns: std::array::from_fn(|k| {
                let (sin, cos) = (-tau * k as f32 / N as f32).sin_cos();
                (cos, sin)
            }),
            bands: std::array::from_fn(|bar| {
                let from = bin(edge(bar));
                (from, bin(edge(bar + 1)).max(from + 1), 3.0 * (edge(bar) / 1000.0).log2())
            }),
            shown: [0.0; BARS],
        }
    }

    /// One sample, its channels already in one. The bars, each time a step of sound is complete.
    // ponytail: the samples are averaged, which lets some of what is over 6 kHz fold back into the
    // bars. Nobody can tell in a drawing; a real filter if these ever measure anything.
    pub fn hear(&mut self, sample: f32) -> Option<Levels> {
        self.sum += sample;
        self.count += 1;
        if self.count < self.every {
            return None;
        }
        self.ring[self.at] = self.sum / self.every as f32;
        self.at = (self.at + 1) % N;
        (self.sum, self.count) = (0.0, 0);
        self.left -= 1;
        if self.left > 0 {
            return None;
        }
        self.left = self.step;
        Some(self.look())
    }

    /// A step of silence, for when nobody plays: Windows gives no samples then.
    pub fn silence(&mut self) -> Levels {
        for _ in 0..self.step {
            self.ring[self.at] = 0.0;
            self.at = (self.at + 1) % N;
        }
        self.left = self.step;
        self.look()
    }

    /// The bars now, from the last `N` samples and where they were.
    fn look(&mut self) -> Levels {
        let mut re: [f32; N] = std::array::from_fn(|i| self.ring[(self.at + i) % N] * self.window[i]);
        let mut im = [0.0; N];
        transform(&mut re, &mut im, &self.turns);
        let raw: Levels = std::array::from_fn(|bar| {
            let (from, to, tilt) = self.bands[bar];
            let most = (from..to).map(|i| re[i] * re[i] + im[i] * im[i]).fold(0.0, f32::max);
            // In dB (a full sine through the window peaks at N / 4): -55 is nothing and -5 all of it.
            let db = 10.0 * (most * 16.0 / (N * N) as f32 + 1e-12).log10() + tilt;
            ((db + 55.0) / 50.0).clamp(0.0, 1.0)
        });
        for (bar, shown) in self.shown.iter_mut().enumerate() {
            // Each with a little of its neighbours, and less towards both ends: a wave, not a fence.
            let beside = (raw[bar.saturating_sub(1)] + raw[(bar + 1).min(BARS - 1)]) / 2.0;
            let ends = ((bar + 1) as f32 / (BARS + 1) as f32 * std::f32::consts::PI).sin().powf(0.4);
            let to = (raw[bar] + beside) / 2.0 * ends;
            *shown += (to - *shown) * if to > *shown { UP } else { DOWN };
        }
        self.shown
    }
}

/// Nothing of it can be seen.
pub fn still(levels: &Levels) -> bool {
    levels.iter().all(|&l| l < 0.01)
}

/// The Fourier transform, in place (radix 2, `N` long).
fn transform(re: &mut [f32; N], im: &mut [f32; N], turns: &[(f32, f32); N / 2]) {
    for i in 0..N {
        let j = i.reverse_bits() >> (usize::BITS - N.trailing_zeros());
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= N {
        for start in (0..N).step_by(len) {
            for k in 0..len / 2 {
                let (cos, sin) = turns[k * (N / len)];
                let (a, b) = (start + k, start + k + len / 2);
                let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        len *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the bars say after `seconds` of a sine.
    fn after(rate: u32, hz: f32, loud: f32, seconds: f32) -> (Vec<Levels>, Ear) {
        let mut ear = Ear::new(rate);
        let sine = |i: u32| (std::f32::consts::TAU * hz * i as f32 / rate as f32).sin() * loud;
        let all = (0..(rate as f32 * seconds) as u32).filter_map(|i| ear.hear(sine(i))).collect();
        (all, ear)
    }

    fn highest(levels: &Levels) -> usize {
        (0..BARS).max_by(|&a, &b| levels[a].total_cmp(&levels[b])).unwrap()
    }

    #[test]
    fn a_note_stands_in_its_band() {
        // Each band is 1.33 times the last, from 50 Hz: 1000 Hz is 10.4 of them up.
        for rate in [44_100, 48_000, 96_000, 192_000] {
            let last = *after(rate, 1000.0, 0.5, 0.5).0.last().unwrap();
            assert!((9..=11).contains(&highest(&last)), "at {rate}: {last:?}");
            assert!(last[highest(&last)] > 0.4 && last[1] < 0.15 && last[15] < 0.15, "at {rate}: {last:?}");
        }
        let (low, high) = (*after(48_000, 80.0, 0.5, 0.5).0.last().unwrap(), *after(48_000, 4000.0, 0.5, 0.5).0.last().unwrap());
        assert!(highest(&low) < 4 && highest(&high) > 12, "{low:?} {high:?}");
    }

    #[test]
    fn thirty_a_second_whatever_the_device() {
        for rate in [8_000, 44_100, 48_000, 96_000, 192_000] {
            let count = after(rate, 440.0, 0.5, 2.0).0.len() as i32;
            assert!((count - 2 * A_SECOND as i32).abs() <= 2, "{count} at {rate}");
        }
    }

    #[test]
    fn never_out_of_its_box() {
        for loud in [0.0, 1.0, 40.0, f32::NAN, f32::INFINITY] {
            for levels in after(48_000, 300.0, loud, 0.2).0 {
                assert!(levels.iter().all(|l| (0.0..=1.0).contains(l)), "at {loud}: {levels:?}");
            }
        }
    }

    #[test]
    fn silence_lies_down_softly_and_stays() {
        let (heard, mut ear) = after(48_000, 440.0, 0.8, 0.5);
        let was = heard.last().unwrap().iter().copied().fold(0.0, f32::max);
        // (The first steps still hold some of the sound.)
        let mut now = ear.silence().iter().copied().fold(0.0, f32::max);
        assert!(now > was / 2.0, "not a cut");
        let mut steps = 1;
        while now >= 0.01 {
            let next = ear.silence().iter().copied().fold(0.0, f32::max);
            assert!(next <= now);
            (now, steps) = (next, steps + 1);
        }
        assert!((5..A_SECOND).contains(&steps), "{steps} steps to lie down");
        assert!(still(&ear.silence()));
    }

    /// What a second of sound costs here. `cargo test --release -p lumbak-core a_second_costs -- --nocapture`
    /// says it; a debug build only has to keep up.
    #[test]
    fn a_second_costs_little() {
        let mut ear = Ear::new(48_000);
        let start = std::time::Instant::now();
        let mut most = 0.0f32;
        for i in 0..480_000u32 {
            if let Some(l) = ear.hear((i % 97) as f32 / 97.0 - 0.5) {
                most = most.max(l[8]);
            }
        }
        let each = start.elapsed() / 10;
        println!("a second of sound: {each:?} (highest {most:.2})");
        assert!(each.as_millis() < 100);
    }
}
