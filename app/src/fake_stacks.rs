//! `--fake-stacks`: the notifications of one app together, their menu and the key that quiets them, all of them made up. A stack unfolds and
//! folds from the same place in the panel of a pill of their own, in the clock's and in the main pill's. There it takes in one that comes, is
//! turned off from its menu and back, and is cleared; they are quieted, and heard again with none left. Then the menu on the card of one that
//! comes. Each step is told on stderr, and it ends by itself with the options it began with.
//!
//! The clicks are posted to the bar's own window, each where the thing it is for is. Nothing is written down, and Windows hears of nothing.
use super::fake_pill::{hold, note};
use super::*;
use lumbak_core::quick::Tile;
use lumbak_core::settings::News;
use lumbak_core::toast::{Button, Reply, Tone};

/// What the loop does itself, by its number in `WM_FAKE_STACKS`.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    /// They are there from now on; or where they were, and the calendar too.
    Go(News),
    Back,
    /// Their panel opens on the first bar, or shuts.
    Open,
    Shut,
    /// A click there, a right click, and one on that of the menu.
    Click(Spot),
    Right(Spot),
    /// The pointer rests there.
    Over(Spot),
    Choose(Act),
}

const QUIET: Spot = Spot::Tile(Tile::Quiet);
/// (By their ids: the first of the mail's stack, as others come, and the one that comes last.)
const STEPS: [Step; 20] = [
    Step::Go(News::Pill), Step::Go(News::Own), Step::Go(News::Clock), Step::Back, Step::Open, Step::Shut,
    Step::Click(Spot::Group(9)), Step::Click(Spot::Group(10)), Step::Click(Spot::Group(11)),
    Step::Right(Spot::Note(11)), Step::Choose(Act::Hush(11)), Step::Click(Spot::Allow), Step::Choose(Act::Clear(Spot::Forget(11))),
    Step::Click(QUIET), Step::Click(Spot::Clear), Step::Over(Spot::Note(9)), Step::Over(Spot::Note(8)),
    Step::Right(Spot::Note(20)), Step::Choose(Act::Hush(20)), Step::Click(Spot::Act(OURS, 0)),
];

/// The options it began with.
static BEFORE: Mutex<Option<(News, bool)>> = Mutex::new(None);

/// The play, on a thread of its own.
pub fn begin() {
    let of = |id: u32, app: &str, name: &str, title: &str, text: &str, extra: Extra| notes::Note { app: format!(r"shell:AppsFolder\{app}"), ..note(id, "", name, title, text, extra) };
    let mail = |id: u32, title: &str| {
        let read = Button { label: "Mark as read".into(), go: Go::App("read".into()), tone: Tone::Plain };
        of(id, "MSEdge", "Made-up mail", title, "A made-up message that says nothing", if id == 9 { Extra { buttons: vec![read], ..Extra::default() } } else { Extra::default() })
    };
    let chat = |id: u32| {
        let answer = Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) };
        of(id, "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Made-up chat", "Somebody", "Shall we?", Extra { reply: Some(answer), ..Extra::default() })
    };
    // (The newest first, as Windows has them.)
    let first = [mail(9, "Nobody in particular"), chat(8), mail(7, "Nobody else"), mail(6, "Somebody"), of(5, "Microsoft.Paint_8wekyb3d8bbwe!App", "Made-up updates", "Something made up is ready", "", Extra::default()), chat(4), mail(3, "The first of them")];
    let with = |new: &[notes::Note]| new.iter().chain(&first).cloned().collect::<Vec<_>>();
    let (one, two) = (with(&[mail(10, "One that has just come")]), with(&[mail(11, "And another"), mail(10, "One that has just come")]));
    let (last, alone) = ([mail(20, "One that comes with the panel shut")], first.to_vec());
    std::thread::spawn(move || {
        let from = Instant::now();
        let does = |step: Step| {
            let n = STEPS.iter().position(|s| *s == step).unwrap_or(0);
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_FAKE_STACKS, WPARAM(n), LPARAM(0)) };
        };
        let step = |what: &str, wait: u64, step: Option<Step>| {
            eprintln!("stacks at {:.1} s: {what}", from.elapsed().as_secs_f32());
            step.into_iter().for_each(does);
            std::thread::sleep(Duration::from_millis(wait));
        };
        // (These were there before: none of them has a card.)
        hold(&alone);
        for (what, news) in [("seven of three apps, in a pill of their own", News::Own), ("with the clock, over the month", News::Clock)] {
            step(what, 1000, Some(Step::Go(news)));
            step("its panel: three stacks", 1400, Some(Step::Open));
            step("unfolded", 1600, Some(Step::Click(Spot::Group(9))));
            step("folded", 1200, Some(Step::Click(Spot::Group(9))));
            step("the pointer on the first card: it opens", 1300, Some(Step::Over(Spot::Note(9))));
            step("and on the second", 1300, Some(Step::Over(Spot::Note(8))));
            step("and back", 1200, Some(Step::Over(Spot::Note(9))));
            step("shut", 800, Some(Step::Shut));
        }
        step("with the main pill: two icons and the number at its end", 1500, Some(Step::Go(News::Pill)));
        step("the main pill's panel: three stacks", 1600, Some(Step::Open));
        step("the mail's unfolds", 1700, Some(Step::Click(Spot::Group(9))));
        step("and a click on the same place folds it", 1300, Some(Step::Click(Spot::Group(9))));
        step("again", 1000, Some(Step::Click(Spot::Group(9))));
        hold(&one);
        step("one comes for it, unfolded", 1500, None);
        step("folded", 1200, Some(Step::Click(Spot::Group(10))));
        hold(&two);
        step("and another, on top of it", 1500, None);
        step("its menu", 1600, Some(Step::Right(Spot::Note(11))));
        step("no more from that app: its place says so", 1900, Some(Step::Choose(Act::Hush(11))));
        step("undone", 1500, Some(Step::Click(Spot::Allow)));
        step("its menu again", 1100, Some(Step::Right(Spot::Note(11))));
        step("the whole stack is cleared", 1500, Some(Step::Choose(Act::Clear(Spot::Forget(11)))));
        step("they are quiet", 1300, Some(Step::Click(QUIET)));
        step("all cleared: the line stays, with its key", 1500, Some(Step::Click(Spot::Clear)));
        step("heard again, and it stays until the panel shuts", 1300, Some(Step::Click(QUIET)));
        step("shut", 1000, Some(Step::Shut));
        hold(&last);
        step("one comes with the panel shut: its card", 1300, None);
        step("its menu, and the card waits for it", 7500, Some(Step::Right(Spot::Note(20))));
        step("no more from that app: the card says so", 2200, Some(Step::Choose(Act::Hush(20))));
        step("undone", 1300, Some(Step::Click(Spot::Act(OURS, 0))));
        hold(&[]);
        step("done", 800, Some(Step::Back));
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

/// The loop's part of a step.
pub fn play(n: usize, chosen: &mut Settings, bars: &mut [Bar], painter: &Painter, start: &mut Start, mind: &mut Mind, icons: &mut Icons) -> Result<()> {
    let mut before = BEFORE.lock().unwrap_or_else(PoisonError::into_inner);
    let (news, calendar) = *before.get_or_insert((chosen.notifications, chosen.calendar_on_clock));
    let (Some(step), Some(bar)) = (STEPS.get(n), bars.first_mut()) else { return Ok(()) };
    match *step {
        Step::Go(to) => (chosen.notifications, chosen.calendar_on_clock) = (to, true),
        Step::Back => (chosen.notifications, chosen.calendar_on_clock) = (news, calendar),
        Step::Open => {
            let panel = bar.news_panel();
            mind.home(|home| if panel == Panel::Home { bar.head(painter, home, icons) } else { bar.aside(painter, panel, home, icons) })?;
            return bar.open(Some(panel));
        }
        Step::Shut => return bar.open(None),
        Step::Click(spot) => return click(bar, place(bar, spot), false),
        Step::Right(spot) => return click(bar, place(bar, spot), true),
        Step::Over(spot) => {
            if let Some((x, y)) = place(bar, spot) {
                unsafe { PostMessageW(Some(bar.screen.input()), WM_MOUSEMOVE, WPARAM(0), LPARAM((y as isize) << 16 | x as isize & 0xFFFF))? };
            }
            return Ok(());
        }
        Step::Choose(act) => return click(bar, bar.acts().iter().find(|(a, _)| *a == act).map(|(_, at)| (at.x + at.w / 2.0, at.y + at.h / 2.0)), false),
    }
    give(bars, painter, start, chosen)
}

/// Where that is: in the panel, or on the card of one that comes, which is looked over for it.
fn place(bar: &Bar, spot: Spot) -> Option<(f32, f32)> {
    if !bar.noticed() {
        return bar.middle_of(spot);
    }
    let (x, y) = bar.pill_middle();
    let around = |by: i32| (0..by).flat_map(|n| [n as f32 * 8.0, n as f32 * -8.0]);
    around(30).flat_map(|down| around(60).map(move |along| (x + along, y + down))).find(|(x, y)| bar.beneath(*x, *y) == Some(Hit::Home(spot)))
}

fn click(bar: &Bar, at: Option<(f32, f32)>, right: bool) -> Result<()> {
    let Some((x, y)) = at else {
        eprintln!("  (that isn't there)");
        return Ok(());
    };
    let at = LPARAM((y as isize) << 16 | x as isize & 0xFFFF);
    for (message, held) in if right { [(WM_MOUSEMOVE, 0), (WM_RBUTTONUP, 0)].to_vec() } else { [(WM_MOUSEMOVE, 0), (WM_LBUTTONDOWN, 1), (WM_LBUTTONUP, 0)].to_vec() } {
        unsafe { PostMessageW(Some(bar.screen.input()), message, WPARAM(held), at)? };
    }
    Ok(())
}
