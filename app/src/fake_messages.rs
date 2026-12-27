//! `--fake-messages`: the notifications out of the main pill, all of them made up. In a pill of their own first: it comes with
//! the first one, takes in the next, grows into its panel, loses some and goes with the last. Then with the clock: they are
//! by the time, and their number goes quiet once its panel is seen. Each step is told on stderr, and it ends by itself with the options it began
//! with. Nothing is clicked or typed, nothing is written down, and Windows hears of nothing.
use super::fake_pill::{hold, note};
use super::*;
use lumbak_core::settings::News;
use lumbak_core::toast::{Button, Reply, Tone};

/// What the loop does itself, by its number in `WM_FAKE_MESSAGES`.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    /// They are there from now on; or where they were, and the calendar too.
    Go(News),
    Back,
    /// Their panel opens on the first bar, or shuts.
    Open,
    Shut,
}

const STEPS: [Step; 5] = [Step::Go(News::Own), Step::Go(News::Clock), Step::Back, Step::Open, Step::Shut];

/// The options it began with.
static BEFORE: Mutex<Option<(News, bool)>> = Mutex::new(None);

/// The play, on a thread of its own.
pub fn begin() {
    let read = Button { label: "Mark as read".into(), go: Go::App("read".into()), tone: Tone::Plain };
    let answer = Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) };
    // (The newest first, as Windows has them.)
    let all = [
        note(5, "", "Made-up updates", "Something made up is ready", "Nothing has to be done about it", Extra::default()),
        note(4, "write", "Made-up calendar", "A made-up meeting", "In a while, nowhere", Extra::default()),
        note(3, "notepad", "Made-up mail", "Nobody else", "A second made-up message", Extra::default()),
        note(2, "mspaint", "Made-up chat", "Somebody", "Shall we?", Extra { reply: Some(answer), ..Extra::default() }),
        note(1, "notepad", "Made-up mail", "Nobody in particular", "This is a made-up message, long enough to be cut before the end of its card, for it is only one line there", Extra { buttons: vec![read], ..Extra::default() }),
    ];
    std::thread::spawn(move || {
        let from = Instant::now();
        let step = |what: &str, wait: u64| {
            eprintln!("messages at {:.1} s: {what}", from.elapsed().as_secs_f32());
            std::thread::sleep(Duration::from_millis(wait));
        };
        let does = |step: Step| {
            let n = STEPS.iter().position(|s| *s == step).unwrap_or(0);
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_FAKE_MESSAGES, WPARAM(n), LPARAM(0)) };
        };
        hold(&[]);
        does(Step::Go(News::Own));
        step("on their own, and there are none: there is no pill", 900);
        hold(&all[4..]);
        step("the first: its pill comes beside the status one", 1300);
        hold(&all[3..]);
        step("another app's: its icon comes over the first", 1000);
        hold(&all);
        step("five of four apps: the two newest, and the number", 1200);
        does(Step::Open);
        step("the pill grows into their panel", 1900);
        hold(&all[2..]);
        step("two go: the panel is lower", 1100);
        does(Step::Shut);
        step("it is a pill again", 700);
        hold(&[]);
        step("they all go, and the pill with them", 1000);
        does(Step::Go(News::Clock));
        // (Others, as Windows' are: these ones have been seen.)
        let all = all.map(|note| notes::Note { id: note.id + 10, ..note });
        hold(&all[4..]);
        step("with the clock: one, after the time", 1100);
        hold(&all[2..]);
        step("and three", 1200);
        does(Step::Open);
        step("the clock's panel: they are over the month, and seen", 2000);
        does(Step::Shut);
        step("they are by the time still, and their number is quiet", 900);
        hold(&[]);
        does(Step::Back);
        step("done", 800);
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

/// The loop's part of a step.
pub fn play(n: usize, chosen: &mut Settings, bars: &mut [Bar], painter: &Painter, start: &mut Start, mind: &mut Mind, icons: &mut Icons) -> Result<()> {
    let mut before = BEFORE.lock().unwrap_or_else(PoisonError::into_inner);
    let (news, calendar) = *before.get_or_insert((chosen.notifications, chosen.calendar_on_clock));
    match STEPS.get(n) {
        Some(Step::Go(to)) => (chosen.notifications, chosen.calendar_on_clock) = (*to, true),
        Some(Step::Back) => (chosen.notifications, chosen.calendar_on_clock) = (news, calendar),
        Some(Step::Open) => {
            if let Some(bar) = bars.first_mut() {
                let panel = bar.news_panel();
                mind.home(|home| bar.aside(painter, panel, home, icons))?;
                bar.open(Some(panel))?;
            }
        }
        Some(Step::Shut) => bars.first_mut().map_or(Ok(()), |bar| bar.open(None))?,
        None => {}
    }
    give(bars, painter, start, chosen)
}
