//! `--fake-fullscreen-notice`: notifications over a full-screen app, all of it made up, the app too: the bars are only told that one has their
//! monitor. The card of one comes by itself; the pointer on it brings the bar under it, and takes both away as it leaves. Another goes when its
//! time is over; of two, one is put away and the other takes its card; a call stays. Then an app takes the monitor from under a card, and lets
//! go of it. Each step is told on stderr, and it ends by itself.
//!
//! The pointer is only the bar's: nothing is posted to any window, and Windows hears of nothing.
use crate::trial::pill::{hold, note};
use crate::*;
use lumbak_core::toast::{Button, Reply, Tone};

/// What the loop does itself, by its number in `WM_FAKE_FULL`.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    /// A full-screen app has every monitor, or none.
    Taken,
    Free,
    /// The pointer goes onto the first bar's card, onto the bar itself, and away.
    Over,
    Bar,
    Out,
    /// The notification that shows is put away with its cross.
    Cross,
}

const STEPS: [Step; 6] = [Step::Taken, Step::Free, Step::Over, Step::Bar, Step::Out, Step::Cross];

/// The play, on a thread of its own.
pub fn begin() {
    let button = |label: &str, tone| Button { label: label.into(), go: Go::App(label.into()), tone };
    let mail = move |id: u32, title: &str| note(id, "notepad", "Made-up mail", title, "This is a made-up message, long enough to need a second line on its card", Extra { buttons: vec![button("Mark as read", Tone::Plain)], ..Extra::default() });
    let chat = |id: u32, text: &str| note(id, "mspaint", "Made-up chat", "Somebody", text, Extra { reply: Some(Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) }), ..Extra::default() });
    let call = note(6, "", "Made-up calls", "Somebody is calling", "", Extra { call: true, buttons: vec![button("Answer", Tone::Good), button("Decline", Tone::Bad)], ..Extra::default() });
    std::thread::spawn(move || {
        let from = Instant::now();
        let step = |what: &str, wait: u64, step: Option<Step>| {
            eprintln!("full screen at {:.1} s: {what}", from.elapsed().as_secs_f32());
            if let Some(n) = step.and_then(|step| STEPS.iter().position(|s| *s == step)) {
                unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_FAKE_FULL, WPARAM(n), LPARAM(0)) };
            }
            std::thread::sleep(Duration::from_millis(wait));
        };
        hold(&[]);
        step("an app takes the screen: the bar goes", 1500, Some(Step::Taken));
        hold(&[mail(1, "Nobody in particular")]);
        step("a notification: its card alone", 1700, None);
        step("the pointer is on it: the bar comes under it, and it stays where it is", 1500, Some(Step::Over));
        step("the pointer goes down to the bar: nothing changes", 1000, Some(Step::Bar));
        step("and leaves: the bar goes, and the card with it", 1700, Some(Step::Out));
        hold(&[chat(2, "Shall we?")]);
        step("another, which nobody looks at: it goes when its time is over", 7300, None);
        hold(&[mail(3, "Somebody")]);
        step("another", 900, None);
        hold(&[chat(4, "And now?"), mail(3, "Somebody")]);
        step("and one that waits for it", 1000, None);
        step("the pointer is on the card", 1000, Some(Step::Over));
        step("it is put away: the other takes the card", 1300, Some(Step::Cross));
        step("the pointer leaves: all of it goes", 1700, Some(Step::Out));
        hold(&[call]);
        step("somebody calls", 1200, None);
        step("the pointer is on it", 1200, Some(Step::Over));
        step("and leaves: the bar goes, the call stays", 1700, Some(Step::Out));
        hold(&[]);
        step("they have hung up", 1200, None);
        step("the app lets go of the screen: the bar is back", 1200, Some(Step::Free));
        hold(&[mail(5, "Nobody else")]);
        step("a notification on the pill", 1300, None);
        step("an app takes the screen: the bar goes from under the card", 1700, Some(Step::Taken));
        step("and lets go of it: the bar comes back under it", 1300, Some(Step::Free));
        hold(&[]);
        step("the card closes into the pill", 1200, None);
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

/// The loop's part of a step.
pub fn play(n: usize, bars: &mut [Bar], mind: &mut Mind) -> Result<()> {
    let now = Instant::now();
    match STEPS.get(n) {
        Some(step @ (Step::Taken | Step::Free)) => bars.iter_mut().for_each(|bar| bar.pretend_taken(*step == Step::Taken)),
        Some(Step::Cross) => {
            if let Some(id) = mind.state.notified(now).map(|n| n.id) {
                mind.state.away(id, now);
            }
        }
        Some(step) => {
            if let Some(bar) = bars.first_mut() {
                let at = match step {
                    Step::Over => Some(bar.pill_middle()),
                    Step::Bar => Some(bar.tile(0)),
                    _ => None,
                };
                bar.point(at)?;
            }
        }
        None => {}
    }
    Ok(())
}