//! `--fake-pill`: what the main pill tells of, one thing after another, all of it made up: a song, an app's
//! volume, notifications that grow into their card and wait for each other, an answer that writes itself, a code and a call. Each step is told on stderr, and it
//! ends by itself, as it began.
//!
//! The pointer and what is typed are only the bar's: nothing is posted to any window, Windows hears of nothing, and what a
//! button would do is said.
use super::*;
use lumbak_core::toast::{Button, Reply, Tone};

/// What the loop does itself, by its number in `WM_FAKE_PILL`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// The pointer goes onto what is there: its middle, or a thing of it. Then away.
    Over,
    Out,
    /// The notification that shows is put away with its cross.
    Cross,
    /// Its box is clicked, that is typed in it, and it is sent.
    Box,
    Type,
    Send,
    /// The code it brings is copied: it is only said.
    Copy,
    /// An app is that loud, or muted.
    Loud(u8),
    Hush,
}

const STEPS: [Step; 11] = [Step::Over, Step::Out, Step::Cross, Step::Box, Step::Type, Step::Send, Step::Copy, Step::Loud(40), Step::Loud(46), Step::Loud(70), Step::Hush];

/// Whose volume is turned.
const LOUD: &str = r"C:\Windows\System32\mspaint.exe";

pub fn note(id: u32, app: &str, name: &str, title: &str, text: &str, extra: Extra) -> notes::Note {
    let app = if app.is_empty() { String::new() } else { format!(r"C:\Windows\System32\{app}.exe") };
    notes::Note { id, app, app_name: name.into(), title: title.into(), text: text.into(), when: std::time::SystemTime::now(), extra: Arc::new(extra) }
}

pub fn hold(all: &[notes::Note]) {
    *NOTES.lock().unwrap_or_else(PoisonError::into_inner) = Some(all.to_vec());
    post(WM_NOTES_READ);
}

/// The play, on a thread of its own.
pub fn begin() {
    let button = |label: &str, tone| Button { label: label.into(), go: Go::App(label.into()), tone };
    let mail = note(1, "notepad", "Made-up mail", "Nobody in particular", "This is a made-up message, long enough to need a second line and to be cut at the end of it, for there are never three", Extra { buttons: vec![button("Mark as read", Tone::Plain)], ..Extra::default() });
    let chat = note(2, "mspaint", "Made-up chat", "Somebody", "Shall we?", Extra { reply: Some(Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) }), ..Extra::default() });
    let code = note(4, "", "Made-up messages", "A made-up bank", "482 913 is your made-up code. Tell nobody", Extra::default());
    let call = note(3, "", "Made-up calls", "Somebody is calling", "", Extra { call: true, buttons: vec![button("Answer", Tone::Good), button("Decline", Tone::Bad)], ..Extra::default() });
    std::thread::spawn(move || {
        let from = Instant::now();
        let step = |what: &str, wait: u64| {
            eprintln!("pill at {:.1} s: {what}", from.elapsed().as_secs_f32());
            std::thread::sleep(Duration::from_millis(wait));
        };
        let does = |step: Step| {
            let n = STEPS.iter().position(|s| *s == step).unwrap_or(0);
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_FAKE_PILL, WPARAM(n), LPARAM(0)) };
        };
        let song = |on: bool| {
            let track = media::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: String::new(), playing: true, position: None, length: None, can_next: true, can_previous: true, can_seek: false, shuffle: None, repeat: None, rate: 1.0, read: Instant::now() };
            *MEDIA.lock().unwrap_or_else(PoisonError::into_inner) = (on.then_some(track), None);
            post(WM_MEDIA_READ);
        };
        hold(&[]);
        song(true);
        step("a song", 800);
        does(Step::Over);
        step("the pointer is on it: its artist and its waves give way to the buttons", 800);
        does(Step::Out);
        step("and come back", 500);
        for loud in [40, 46, 70] {
            does(Step::Loud(loud));
            step("the wheel turns over an app: how loud it is", 450);
        }
        does(Step::Hush);
        step("it is muted", 1900);
        hold(std::slice::from_ref(&mail));
        step("a notification: the pill grows into its card", 1100);
        hold(&[chat.clone(), mail.clone()]);
        step("another waits for it", 700);
        does(Step::Over);
        step("the pointer is on it: its ring fills and stops", 900);
        does(Step::Out);
        step("and leaves: all its time again", 700);
        does(Step::Cross);
        step("it is put away, and the other takes the card", 800);
        does(Step::Box);
        step("its box is open", 300);
        does(Step::Type);
        step("something is typed", 600);
        does(Step::Send);
        step("and sent: the card closes", 1300);
        hold(std::slice::from_ref(&code));
        step("a code: big, on its plates", 1200);
        does(Step::Copy);
        step("it is copied: they fill one after another", 1300);
        does(Step::Cross);
        hold(std::slice::from_ref(&call));
        step("somebody calls: it stays", 1500);
        hold(&[]);
        step("they have hung up", 800);
        song(false);
        step("done", 900);
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

/// `--fake-note-pace`: a notification comes and goes, four times, and when each of those was (`pace`, as `fake_switch` says it), to
/// be set beside the frames the screen had.
pub fn pace() {
    std::thread::spawn(|| {
        hold(&[]);
        // (What the program does as it starts is not of this.)
        std::thread::sleep(Duration::from_secs(4));
        let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f64() * 1e3 % 1e8);
        for n in 1..=4 {
            let one = note(n, "notepad", "Made-up mail", "Nobody in particular", "This is a made-up message, long enough to need a second line and to be cut at the end of it, for there are never three", Extra::default());
            // (Under our own sign, as what lumbak itself says.)
            let one = notes::Note { app: crate::ourselves().into(), ..one };
            let step = |what: &str, all: &[notes::Note]| {
                let at = now();
                hold(all);
                std::thread::sleep(Duration::from_millis(650));
                eprintln!("pace {what} {at:.1} {:.1}", now());
                std::thread::sleep(Duration::from_millis(250));
            };
            step("open", &[one]);
            step("away", &[]);
        }
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

/// The loop's part of a step.
pub fn play(n: usize, bar: &mut Bar, painter: &Painter, mind: &mut Mind) -> Result<()> {
    let now = Instant::now();
    let shown = mind.state.notified(now).map(|n| n.id);
    match (STEPS.get(n), shown) {
        (Some(Step::Over), _) => {
            let middle = bar.pill_middle();
            bar.point(Some(middle))?;
        }
        (Some(Step::Out), _) => bar.point(None)?,
        (Some(Step::Cross), Some(id)) => mind.state.away(id, now),
        (Some(Step::Box), Some(id)) => bar.answer(painter, id)?,
        (Some(Step::Type), _) => bar.answer_typed(painter, "A made-up answer".encode_utf16())?,
        (Some(Step::Loud(level)), _) => mind.state.app_changed(LOUD, pill::Volume { level: *level, muted: false }, now),
        (Some(Step::Hush), _) => mind.state.app_changed(LOUD, pill::Volume { level: 70, muted: true }, now),
        (Some(Step::Copy), Some(id)) => {
            if let Some(code) = bar.code(id) {
                copy(id, code, true);
            }
        }
        (Some(Step::Send), Some(id)) => _ = send_answer(bar, painter, mind, id, true)?,
        _ => {}
    }
    Ok(())
}
