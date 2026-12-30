//! `--fake-windows`: a made-up run of what the bar does with an app's windows. It makes windows of its own, clicks on
//! their tile and drags their pictures about, by messages to the bar's own window (no real pointer, no real key), and
//! says on stderr what came of each. No other window is brought or moved: the trial sees to it (`wins::ours`).
use crate::*;
use bar::Control;
use lumbak_core::buttons::Put;
use lumbak_compose::Shape;
use std::sync::atomic::AtomicIsize;
use windows::Win32::Foundation::COLORREF;
use windows::Win32::Graphics::Gdi::CreateSolidBrush;
use windows::core::PCWSTR;

/// What the run asks of the loop, by its number: where things are, and to turn an option over.
const PLACES: usize = 0;
const MARKS: usize = 1;
const DRAGS: usize = 3;
/// What each bar shows, said; each bar with its own windows, or all with all; and their app pinned, or not.
const SHOWN: usize = 4;
const APART: usize = 5;
const TOGETHER: usize = 6;
const PIN: usize = 7;

/// What the loop answers, in px of the first bar's window.
#[derive(Clone, Default)]
struct Places {
    tile: (f32, f32),
    /// The windows whose pictures are out, and the middle of each.
    pictures: Vec<(isize, (f32, f32))>,
    /// What each of those windows' cards can be asked, and where.
    controls: Vec<(isize, Control, Shape)>,
    /// The middle of another monitor, if there is one.
    other: Option<(f32, f32)>,
    /// The corner of each bar's monitor, on the desktop.
    corners: Vec<(i32, i32)>,
}

static ANSWER: Mutex<Option<Places>> = Mutex::new(None);

/// The made-up window that has a made-up sound, for `--fake-previews`.
static SOUNDS: AtomicIsize = AtomicIsize::new(0);

pub fn sounds(window: isize) -> bool {
    SOUNDS.load(Relaxed) == window
}

/// Its made-up player plays, or pauses.
pub fn plays() {
    if let Some(track) = &mut MEDIA.lock().unwrap().0 {
        track.playing = !track.playing;
    }
    post(WM_MEDIA_READ);
}

/// The number of the second monitor `--fake-monitors` makes up on a PC with one (Windows' are never so low), whether it
/// does, and the windows that are said to be on it.
const ELSEWHERE: isize = 1;
static MADE_UP: AtomicBool = AtomicBool::new(false);
static AWAY: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// The monitor a window is on.
pub fn monitor(window: isize) -> isize {
    if MADE_UP.load(Relaxed) && AWAY.lock().unwrap().contains(&window) { ELSEWHERE } else { wins::monitor(window) }
}

/// The bars' monitors, and the made-up one after the only one there is.
pub fn with_made_up(mut monitors: Vec<isize>) -> Vec<isize> {
    if MADE_UP.load(Relaxed) && monitors.len() == 1 {
        monitors.push(ELSEWHERE);
    }
    monitors
}

/// Whether that app is that of the windows made here.
fn made_here(app: &wins::Button) -> bool {
    app.windows.first().is_some_and(|w| wins::ours(w.hwnd))
}

/// What each bar shows, on stderr: the windows of the made-up ones' app, and how many other apps.
fn say_shown(bars: &[Bar], apps: &Apps) {
    let ours = apps.list.iter().find(|b| made_here(b)).map(|b| &b.app);
    for i in 0..bars.len().max(apps.each.len()) {
        let shown = apps.on(i);
        let titles = |b: &wins::Button| b.windows.iter().map(|w| format!("{}{}", w.title.trim_start_matches("Made-up window "), if w.minimized { " (minimised)" } else { "" })).collect::<Vec<_>>().join(", ");
        let app = shown.iter().find(|b| Some(&b.app) == ours).map_or("not there".into(), |b| format!("there, with windows [{}]", titles(b)));
        eprintln!("  bar {}{}: the made-up windows' app is {app}; {} others", i + 1, if i < bars.len() { "" } else { " (made up)" }, shown.iter().filter(|b| Some(&b.app) != ours).count());
    }
}

/// The loop's part. True if an option or the pins changed.
pub fn answer(what: usize, bars: &[Bar], apps: &Apps, chosen: &mut Settings, pins: &mut State) -> bool {
    match what {
        SHOWN => say_shown(bars, apps),
        APART | TOGETHER => chosen.apps_by_monitor = what == APART,
        PIN => {
            let Some(app) = apps.list.iter().find(|b| made_here(b)).map(|b| &b.app) else { return false };
            if state::is_pinned(pins, app) { state::unpin(pins, app) } else { state::pin(pins, app, None) }
        }
        MARKS => chosen.window_marks = !chosen.window_marks,
        DRAGS => chosen.drag_previews = !chosen.drag_previews,
        _ => {
            let Some(bar) = bars.first() else { return false };
            let corner = bar.screen.rect;
            let apps = apps.on(0);
            let ours = apps.iter().position(made_here);
            let windows = ours.map_or(&[][..], |n| &apps[n].windows[..]);
            let middle = |w: isize| bar.picture_of(w).map(|at| (w, (at.x + at.w / 2.0 - corner.left as f32, at.y + at.h / 2.0 - corner.top as f32)));
            *ANSWER.lock().unwrap() = Some(Places {
                tile: ours.map_or((0.0, 0.0), |n| bar.tile(n)),
                pictures: windows.iter().filter_map(|w| middle(w.hwnd)).collect(),
                controls: windows.iter().flat_map(|w| bar.controls_of(w.hwnd).into_iter().map(|(what, at)| (w.hwnd, what, at))).collect(),
                other: bars.get(1).map(|b| ((b.screen.rect.left + b.screen.rect.right) as f32 / 2.0 - corner.left as f32, (b.screen.rect.top + b.screen.rect.bottom) as f32 / 2.0 - corner.top as f32)),
                corners: bars.iter().map(|b| (b.screen.rect.left, b.screen.rect.top)).collect(),
            });
        }
    }
    !matches!(what, PLACES | SHOWN)
}

unsafe extern "system" fn made_up(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, msg, w, l) }
}

/// Made-up window number `n`, shown without taking the keyboard.
pub fn window(n: usize) -> HWND {
    let wide = |s: String| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (class, title) = (wide(format!("lumbak2-made-up-{n}")), wide(format!("Made-up window {n}")));
    let place = 60 * n as i32;
    unsafe {
        let tint = COLORREF([0x0080_5030, 0x0030_7050, 0x0040_40A0, 0x0070_3080][n % 4]);
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(made_up), lpszClassName: PCWSTR(class.as_ptr()), hbrBackground: CreateSolidBrush(tint), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() });
        let h = CreateWindowExW(Default::default(), PCWSTR(class.as_ptr()), PCWSTR(title.as_ptr()), WS_OVERLAPPEDWINDOW, 160 + place, 100 + place, 760, 460, None, None, None, None).unwrap_or_default();
        _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        h
    }
}

/// Let `ms` go by, with this thread's windows alive meanwhile.
pub fn pause(ms: u64) {
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until {
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            unsafe { DispatchMessageW(&m) };
        }
        std::thread::sleep(Duration::from_millis(4));
    }
}

/// The made-up pointer, on the bar's window.
struct Hand(HWND);

impl Hand {
    fn post(&self, message: u32, (x, y): (f32, f32)) {
        let at = (y as i16 as u16 as isize) << 16 | x as i16 as u16 as isize;
        _ = unsafe { PostMessageW(Some(self.0), message, WPARAM(0), LPARAM(at)) };
    }

    fn click(&self, at: (f32, f32)) {
        for message in [WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP] {
            self.post(message, at);
        }
    }

    fn glide(&self, from: (f32, f32), to: (f32, f32)) {
        for n in 1..=60 {
            let t = n as f32 / 60.0;
            let t = t * t * (3.0 - 2.0 * t);
            self.post(WM_MOUSEMOVE, (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t));
            pause(8);
        }
    }

    fn places(&self) -> Places {
        *ANSWER.lock().unwrap() = None;
        tell(PLACES);
        loop {
            pause(10);
            if let Some(places) = ANSWER.lock().unwrap().take() {
                return places;
            }
        }
    }

    /// The previews out: the middle of that window's picture.
    fn picture(&self, window: HWND) -> Option<(f32, f32)> {
        self.post(WM_MOUSEMOVE, self.places().tile);
        pause(1000);
        self.places().pictures.into_iter().find(|p| p.0 == window.0 as isize).map(|p| p.1)
    }

    /// That window's picture taken by its middle, and brought to `to`.
    fn pull(&self, window: HWND, to: (f32, f32)) {
        let Some(from) = self.picture(window) else { return eprintln!("  no picture of it") };
        self.post(WM_MOUSEMOVE, from);
        self.post(WM_LBUTTONDOWN, from);
        self.glide(from, to);
        pause(250);
    }
}

fn tell(what: usize) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_FAKE_WINDOWS, WPARAM(what), LPARAM(0)) };
}

/// The run, over the first bar, whose input window is `bar`.
pub fn play(bar: HWND) {
    let bar = bar.0 as isize;
    std::thread::spawn(move || {
        let (hand, started) = (Hand(HWND(bar as _)), Instant::now());
        let step = |what: &str| eprintln!("step {:>5} ms: {what}", started.elapsed().as_millis());
        pause(1500);
        let mut made = Vec::new();
        for n in 1..=4 {
            step(&format!("window {n} opens"));
            made.push(window(n));
            pause(650);
        }
        // Which of them is in front.
        let front = |made: &[HWND]| made.iter().position(|h| *h == unsafe { GetForegroundWindow() }).map_or("none of them".into(), |n| format!("window {}", n + 1));
        let click = |made: &[HWND], what: &str| {
            step(what);
            hand.click(hand.places().tile);
            pause(550);
            eprintln!("  in front: {}", front(made));
        };
        for _ in 0..5 {
            click(&made, "click on the app");
        }
        step("one mark for all");
        tell(MARKS);
        pause(600);
        step("a mark for each");
        tell(MARKS);
        pause(600);
        for _ in 0..2 {
            step("a window closes");
            _ = made.pop().map(|h| unsafe { DestroyWindow(h) });
            pause(450);
        }

        // Where a window is after its picture was dropped at `to`: its middle should be there.
        let dropped = |h: HWND, to: (f32, f32)| {
            hand.post(WM_LBUTTONUP, to);
            pause(600);
            let state = unsafe { (IsIconic(h).as_bool(), IsZoomed(h).as_bool()) };
            eprintln!("  dropped at {to:?}: its middle is at {:?}, box {:?}; minimised, maximised: {state:?}", wins::place(h.0 as isize).map(|r| ((r.left + r.right) / 2, (r.top + r.bottom) / 2)), wins::place(h.0 as isize));
        };
        step("a click on the first one's picture");
        _ = hand.picture(made[0]).map(|at| hand.click(at));
        pause(500);
        eprintln!("  in front: {}", front(&made));
        step("a picture dragged out");
        hand.pull(made[1], (1300.0, 480.0));
        dropped(made[1], (1300.0, 480.0));
        eprintln!("  in front: {}", front(&made));
        step("the same, of a maximised one");
        _ = unsafe { ShowWindow(made[0], SW_MAXIMIZE) };
        pause(300);
        hand.pull(made[0], (700.0, 500.0));
        dropped(made[0], (700.0, 500.0));
        step("the same, of a minimised one, high up");
        _ = unsafe { ShowWindow(made[1], SW_MINIMIZE) };
        pause(300);
        hand.pull(made[1], (900.0, 40.0));
        dropped(made[1], (900.0, 40.0));
        step("Esc with a picture in the air");
        hand.pull(made[0], (1200.0, 300.0));
        _ = unsafe { PostMessageW(Some(hand.0), WM_KEYDOWN, WPARAM(0x1B), LPARAM(0)) };
        pause(150);
        dropped(made[0], (1200.0, 300.0));
        step("a picture let go over the bar");
        let tile = hand.places().tile;
        hand.pull(made[0], tile);
        dropped(made[0], tile);
        if let Some(other) = hand.places().other {
            step("a picture dropped on another monitor");
            hand.pull(made[0], other);
            dropped(made[0], other);
        }
        step("no dragging: it is a click");
        tell(DRAGS);
        hand.pull(made[1], (1000.0, 500.0));
        hand.post(WM_LBUTTONUP, (1000.0, 500.0));
        pause(500);
        step("one closes with its picture in the air");
        tell(DRAGS);
        hand.pull(made[0], (1200.0, 300.0));
        _ = unsafe { DestroyWindow(made.remove(0)) };
        pause(500);
        hand.post(WM_LBUTTONUP, (1200.0, 300.0));
        pause(100);
        for _ in 0..3 {
            click(&made, "click on the app, with one window");
        }
        step("the end");
        _ = unsafe { DestroyWindow(made.remove(0)) };
        pause(300);
    });
}

/// `--fake-previews`: what a window can be asked from its card among the previews, over the first bar. Three windows, the
/// first with buttons of its own, the second with a made-up sound, and a made-up song of their app; their controls are used one after another, then
/// the Space key over a card (as the message Windows would post: the real key isn't asked for), and each is closed by its
/// cross. It takes about 30 s.
pub fn previews(bar: HWND) {
    let bar = bar.0 as isize;
    std::thread::spawn(move || {
        let (hand, started) = (Hand(HWND(bar as _)), Instant::now());
        let step = |what: &str| eprintln!("step {:>5} ms: {what}", started.elapsed().as_millis());
        pause(1500);
        step("three windows open, the second with a sound, and their app has a song");
        let made: Vec<HWND> = (1..=3).map(window).collect();
        SOUNDS.store(made[1].0 as isize, Relaxed);
        let track = media::Track { title: "Made-up song".into(), artist: "Nobody".into(), app: wins::app_key(made[0]).unwrap_or_default(), playing: true, position: None, length: None, can_next: true, can_previous: false, can_seek: true, shuffle: None, repeat: None, rate: 1.0, read: Instant::now() };
        *MEDIA.lock().unwrap() = (Some(track), None);
        post(WM_MEDIA_READ);
        // The first puts buttons of its own: the like, one that can't be used and one that isn't seen.
        let puts = |liked: bool| buttons::pretend(made[0].0 as isize, vec![Put::new(1, "Like", crate::trial::calls::like(liked), 0), Put::new(2, "", crate::trial::calls::drawn(), 1), Put::new(3, "", crate::trial::calls::drawn(), 8)]);
        puts(false);
        pause(1200);
        let number = |w: isize| made.iter().position(|h| h.0 as isize == w).map_or(0, |n| n + 1);
        let out = || eprintln!("  previews out: {:?}; in front: {:?}", hand.places().pictures.iter().map(|p| number(p.0)).collect::<Vec<_>>(), number(unsafe { GetForegroundWindow() }.0 as isize));
        // Where a control is, across it by `part`.
        let find = |n: usize, what: Control, part: f32| {
            let at = hand.places().controls.into_iter().find(|c| c.0 == made[n].0 as isize && c.1 == what).map(|c| (c.2.x + c.2.w * part, c.2.y + c.2.h / 2.0));
            if at.is_none() {
                eprintln!("  window {} has no {what:?}", n + 1);
            }
            at
        };
        let click = |n: usize, what: Control| {
            step(&format!("{what:?} of window {}", n + 1));
            if let Some(at) = find(n, what, 0.5) {
                hand.post(WM_MOUSEMOVE, at);
                pause(500);
                hand.click(at);
            }
            pause(700);
            out();
        };
        step("the previews open");
        hand.post(WM_MOUSEMOVE, hand.places().tile);
        pause(1200);
        for (n, h) in made.iter().enumerate() {
            eprintln!("  window {} offers {:?}", n + 1, hand.places().controls.iter().filter(|c| c.0 == h.0 as isize).map(|c| c.1).collect::<Vec<_>>());
        }
        for (n, h) in made.iter().enumerate() {
            step(&format!("the pointer on the card of window {}", n + 1));
            _ = hand.places().pictures.iter().find(|p| p.0 == h.0 as isize).map(|p| hand.post(WM_MOUSEMOVE, p.1));
            pause(900);
        }
        click(1, Control::Mute);
        click(1, Control::Mute);
        click(1, Control::Mute);
        step("the slider of window 2, which unmutes it: down at a fifth, to nine tenths, and let go far over the card");
        if let (Some(from), Some(to)) = (find(1, Control::Level, 0.2), find(1, Control::Level, 0.9)) {
            hand.post(WM_MOUSEMOVE, from);
            hand.post(WM_LBUTTONDOWN, from);
            pause(400);
            hand.glide(from, to);
            hand.glide(to, (to.0, to.1 - 250.0));
            hand.post(WM_LBUTTONUP, (to.0, to.1 - 250.0));
            hand.post(WM_MOUSEMOVE, to);
            pause(700);
        }
        out();
        click(1, Control::Play);
        click(1, Control::Play);
        click(1, Control::Previous); // (it has none: nothing is done)
        click(1, Control::Next);
        click(0, Control::Own(1));
        step("window 1 is liked: its button is another");
        puts(true);
        post(WM_MEDIA_READ);
        pause(700);
        click(0, Control::Own(2)); // (it can't be used: nothing is done)
        step("a press on the cross of window 1 let go off it: nothing");
        if let (Some(cross), Some(card)) = (find(0, Control::Close, 0.5), hand.places().pictures.iter().find(|p| p.0 == made[0].0 as isize).map(|p| p.1)) {
            hand.post(WM_MOUSEMOVE, cross);
            hand.post(WM_LBUTTONDOWN, cross);
            hand.glide(cross, card);
            hand.post(WM_LBUTTONUP, card);
            pause(700);
        }
        out();
        let onto = |n: usize| {
            step(&format!("the pointer on the card of window {}", n + 1));
            _ = hand.places().pictures.iter().find(|p| p.0 == made[n].0 as isize).map(|p| hand.post(WM_MOUSEMOVE, p.1));
            pause(700);
        };
        let space = |what: &str| {
            step(&format!("Space: {what}"));
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_HOTKEY, WPARAM(cards::SPACE as usize), LPARAM(0)) };
            pause(900);
            eprintln!("  the song plays: {:?}", MEDIA.lock().unwrap().0.as_ref().map(|t| t.playing));
        };
        onto(1);
        space("the song pauses");
        space("it plays again");
        step("the song is over: window 2 has only its volume, and window 3 nothing");
        *MEDIA.lock().unwrap() = (None, None);
        post(WM_MEDIA_READ);
        pause(700);
        space("window 2 is muted");
        space("and no longer");
        onto(0);
        space("nothing, window 1 has no sound");
        for n in 0..3 {
            click(n, Control::Close);
        }
        step("the end");
        pause(300);
    });
}

/// `--fake-monitors`: each bar with only the windows of its monitor. Three windows go between the first two monitors, moved
/// as a program would: the bar hears of it from Windows. With one monitor they stay where they are and are said to be on a
/// second one. What each bar shows is said at each step.
pub fn monitors(bar: HWND) {
    let bar = bar.0 as isize;
    std::thread::spawn(move || {
        let (hand, started) = (Hand(HWND(bar as _)), Instant::now());
        let step = |what: &str| eprintln!("step {:>5} ms: {what}", started.elapsed().as_millis());
        let shown = || {
            pause(1100);
            tell(SHOWN);
            pause(100);
        };
        pause(1500);
        tell(TOGETHER);
        let corners = hand.places().corners;
        MADE_UP.store(corners.len() == 1, Relaxed);
        eprintln!("{}", if corners.len() == 1 { "one monitor: the second is made up, and only said" } else { "between the first two monitors" });
        // Window `h` to the monitor of the first bar, or of the second.
        let go = |h: HWND, second: bool| {
            if let [first, other, ..] = corners[..] {
                let (x, y) = if second { other } else { first };
                _ = unsafe { SetWindowPos(h, None, x + 200, y + 140, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
                return;
            }
            let mut away = AWAY.lock().unwrap();
            away.retain(|w| *w != h.0 as isize);
            if second {
                away.push(h.0 as isize);
            }
            drop(away);
            wins_changed();
        };
        let front = |made: &[HWND]| made.iter().position(|h| *h == unsafe { GetForegroundWindow() }).map_or("none of them".into(), |n| format!("window {}", n + 1));

        step("three windows open, the third on the second monitor; every bar with all");
        let made: Vec<HWND> = (1..=3).map(window).collect();
        go(made[2], true);
        shown();
        step("each bar with its own");
        tell(APART);
        shown();
        step("the previews of the first bar");
        hand.post(WM_MOUSEMOVE, hand.places().tile);
        pause(1300);
        eprintln!("  {} pictures", hand.places().pictures.len());
        for _ in 0..3 {
            step("a click on the app on the first bar: never window 3");
            hand.click(hand.places().tile);
            pause(500);
            eprintln!("  in front: {}", front(&made));
        }
        step("window 3 goes to the first: the app leaves the second bar");
        go(made[2], false);
        shown();
        step("and back: it comes");
        go(made[2], true);
        shown();
        step("window 3 minimised: its app stays there");
        _ = unsafe { ShowWindow(made[2], SW_MINIMIZE) };
        shown();
        step("and up again");
        _ = unsafe { ShowWindow(made[2], SW_SHOWNOACTIVATE) };
        shown();
        step("windows 1 and 2 go to the second: the app leaves the first bar");
        go(made[0], true);
        go(made[1], true);
        shown();
        step("pinned, it is on both");
        tell(PIN);
        shown();
        step("no longer pinned");
        tell(PIN);
        shown();
        step("window 1 comes back");
        go(made[0], false);
        shown();
        step("and closes: the last one there");
        _ = unsafe { DestroyWindow(made[0]) };
        shown();
        step("every bar with all again");
        tell(TOGETHER);
        shown();
        step("the end");
        made[1..].iter().for_each(|h| _ = unsafe { DestroyWindow(*h) });
        pause(300);
    });
}
