//! `--fake-joined`: the clock goes into the status pill and comes out of it, and the panel both have opens in between, with the
//! month under made-up quick settings: it folds, unfolds and turns, and the panel comes again as it was left. Each step is told on
//! stderr, and it ends by itself with the options it began with. Nothing is clicked or typed, and nothing is written down. Before it ends the
//! two join and part once more, and then twice fast. With `--slow <times>` they do so that many times slower, for pictures.
use super::*;

/// What the loop does itself, by its number in `WM_FAKE_JOINED`.
type Step = (&'static str, u64);

const STEPS: [Step; 19] = [
    ("the clock and the tray are two pills", 1200),
    ("joined: the clock goes to the end of the status pill, and a quiet line comes before it", 1500),
    ("their panel opens, with the month under the quick settings", 1900),
    ("the month folds: its button stays where it is", 1200),
    ("and unfolds from the same place", 1400),
    ("the month after", 900),
    ("and the one after that", 900),
    ("today's again", 900),
    ("folded, and the panel shuts", 900),
    ("it opens folded, as it was left", 1300),
    ("it shuts", 800),
    ("apart: the clock is a pill again, in the place it had", 1500),
    ("joined once more", 1200),
    ("and apart", 1200),
    ("twice fast: joined", 160),
    ("apart", 160),
    ("joined", 160),
    ("and apart, from wherever it was", 1500),
    ("done", 500),
];

/// These are the switch, turned on and off; and at these it is clicked with the water still on its way.
const ON: [usize; 4] = [1, 12, 14, 16];
const OFF: [usize; 5] = [0, 11, 13, 15, 17];
const LAST: usize = STEPS.len() - 1;

static BEFORE: Mutex<Option<bool>> = Mutex::new(None);

/// How many times slower the two pills run together and part.
fn slow() -> f32 {
    let mut args = std::env::args().skip_while(|arg| arg != "--slow").skip(1);
    args.next().and_then(|times| times.parse().ok()).unwrap_or(1.0f32).clamp(1.0, 20.0)
}

/// The play, on a thread of its own.
pub fn begin() {
    std::thread::spawn(|| {
        let (from, slow) = (Instant::now(), slow());
        std::thread::sleep(Duration::from_millis(900));
        for (n, (says, wait)) in STEPS.iter().enumerate() {
            eprintln!("joined step {n}, {:.1} s: {says}", from.elapsed().as_secs_f32());
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_FAKE_JOINED, WPARAM(n), LPARAM(0)) };
            let waits = ON.contains(&n) || OFF.contains(&n);
            std::thread::sleep(Duration::from_millis(*wait).mul_f32(if waits { slow } else { 1.0 }));
        }
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

/// The loop's part of a step.
pub fn play(n: usize, chosen: &mut Settings, bars: &mut [Bar], painter: &Painter, start: &mut Start, mind: &mut Mind, (heard, tuned): (Option<status::Sound>, &Tuned)) -> Result<()> {
    let before = *BEFORE.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(chosen.clock_in_status);
    if n == 0 {
        bars.iter_mut().for_each(|bar| bar.slower(slow()));
    }
    if ON.contains(&n) || OFF.contains(&n) || n == LAST {
        chosen.clock_in_status = if n == LAST { before } else { ON.contains(&n) };
        return give(bars, painter, start, chosen);
    }
    let Some(bar) = bars.first_mut() else { return Ok(()) };
    let fold = |bar: &mut Bar| {
        bar::joined::FOLDED.store(bar.fold_month(), Relaxed);
        tune_one(bar, painter, heard, tuned, false)
    };
    match n {
        2 | 9 => open_quick(bar, painter, mind, heard, tuned),
        3 | 4 => fold(bar),
        5 | 6 => {
            mind.turn_month(Spot::Later);
            Ok(())
        }
        7 => {
            mind.month = None;
            Ok(())
        }
        8 => fold(bar).and_then(|()| bar.open(None)),
        10 => bar.open(None),
        _ => Ok(()),
    }
}
