//! What is dragged onto a bar from any other program, the loop's side: a program, a shortcut or an app of Start's is
//! pinned where it is let go. While it is over a bar there is a place for it among the apps ([`state::COMING`]), which
//! goes along as an app in the hand does (`hand.rs`, `bar/arrange.rs`): an empty one. And anything at all, held over an
//! open app, brings its window, to be let go there; or, if it has several, their previews, and held over one of those, that one.
//! Over the Start button (or the main pill, if that opens it) what can be pinned is for the Start menu, and a label says so. Files let go on
//! the Dock's recycle bin go to it.
//!
//! OLE's calls (`lumbak_platform::drops`) come with the other program waiting: they leave a word, and the loop does the rest.
use super::*;
use hand::Room;
use lumbak_core::state::COMING;
use lumbak_platform::drops::{Accepts, Drag, accept as hear_of, keys, refuse, to_bin};
use std::path::Path;

/// How long something is held over an open app, or over the preview of a window, before that window comes, ms.
const HELD: u32 = 500;
/// And how long the previews wait for it once it is over nothing: on its way to them, there is a gap between.
const PATIENT: u32 = 400;

/// What something dragged is over, that takes its time.
#[derive(Clone, PartialEq)]
enum On {
    App(String),
    /// The preview of that window.
    Window(isize),
    /// Nothing, with previews that show.
    Away,
}

/// What there is to do, for the loop.
enum Word {
    /// That happened over the bar with that window.
    Drag(isize, Drag),
    /// What was let go is this, by the bar's keys.
    Are(Vec<String>),
}

static WORDS: Mutex<Vec<Word>> = Mutex::new(Vec::new());

fn leave_word(word: Word) {
    let mut words = WORDS.lock().unwrap_or_else(PoisonError::into_inner);
    // (Of where it is, only the last matters.)
    if let (Word::Drag(now, Drag::Over { .. }), Some(Word::Drag(was, Drag::Over { .. }))) = (&word, words.last())
        && now == was
    {
        words.pop();
    }
    words.push(word);
    post(WM_DROP);
}

/// What is dragged over that bar is heard of from now on. None: OLE wouldn't.
pub fn accept(screen: &Screen) -> Option<Accepts> {
    hear_of(screen.input(), |window, drag| leave_word(Word::Drag(window.0 as isize, drag))).inspect_err(|e| eprintln!("lumbak: nothing can be let go on this bar: {e}")).ok()
}

/// What is being dragged onto the bars.
#[derive(Default)]
pub struct Drops {
    /// It was let go, and a worker is seeing what it is: its place waits for it.
    // ponytail: until it says, no other is taken; a path on a server that doesn't answer keeps it for Windows' own while.
    landing: bool,
    /// It is over the Start button, or was let go there: it is pinned to the Start menu, and the bar makes no room.
    to_start: bool,
    /// It is files, over the recycle bin.
    to_bin: bool,
    /// What it is over, on the bar with that window; the timer that waits for what comes of it (0: none); and whether a window
    /// came: from then on what is dragged is for the window, and the bar takes none of it while it stays there.
    over: Option<(isize, On)>,
    pub timer: usize,
    came: bool,
}

impl Drops {
    /// The words there are.
    pub fn come(&mut self, room: &mut Room) -> Result<()> {
        let words = std::mem::take(&mut *WORDS.lock().unwrap_or_else(PoisonError::into_inner));
        words.into_iter().try_for_each(|word| self.hear(word, room))
    }

    fn hear(&mut self, word: Word, room: &mut Room) -> Result<()> {
        let (window, drag) = match word {
            Word::Are(apps) => return self.land(&apps, room),
            Word::Drag(..) if self.landing => return Ok(()),
            Word::Drag(window, drag) => (window, drag),
        };
        // (A bar may have gone meanwhile.)
        let Some(i) = room.bars.iter().position(|b| b.screen.input().0 as isize == window) else { return Ok(()) };
        let corner = room.bars[i].screen.rect;
        let here = |x: i32, y: i32| ((x - corner.left) as f32, (y - corner.top) as f32);
        match drag {
            Drag::Over { x, y, pins, files } => {
                let at = here(x, y);
                let bin = room.bars[i].bin_under(at, self.to_bin).filter(|_| files);
                if let Some(on) = bin {
                    if !std::mem::replace(&mut self.to_bin, true) {
                        self.to_start = false;
                        self.hold(None);
                        to_bin(true);
                        room.bars[i].let_go()?;
                        close(room)?;
                        // (Without that place, it is another number.)
                        let on = room.bars[i].bin_under(at, true).unwrap_or(on);
                        room.bars[i].point(Some(at))?;
                        room.bars[i].peek(room.engine, room.painter, Some((on, say("Move to the Recycle Bin", "Mover a la papelera de reciclaje"))), &[])?;
                    }
                    return Ok(());
                }
                self.off_bin();
                if let Some(on) = self.for_start(room, i, at).filter(|_| pins) {
                    if !std::mem::replace(&mut self.to_start, true) {
                        self.hold(None);
                        room.bars[i].let_go()?;
                        close(room)?;
                        room.bars[i].point(Some(at))?;
                        room.bars[i].peek(room.engine, room.painter, Some((on, say("Pin to Start", "Anclar a Inicio"))), &[])?;
                    }
                    return Ok(());
                }
                self.to_start = false;
                if let Some(Hit::Peek(n)) = room.bars[i].hit(at.0, at.1) {
                    let on = room.bars[i].peeked().and_then(|p| p.1.get(n).copied());
                    self.hold(on.map(|on| (window, On::Window(on))));
                    room.bars[i].let_go()?;
                    close(room)?;
                    return room.bars[i].point(Some(at));
                }
                // (The previews of the app it is over stay, and for a while those of the one it comes from.)
                let shown = room.bars[i].peeked().map(|p| (p.0, p.1.is_empty()));
                let over = under(&room.bars[i], at, pins);
                if shown.is_some_and(|(of, name)| name || over.is_some() && room.bars[i].hit(at.0, at.1) != Some(of)) {
                    room.bars[i].peek(room.engine, room.painter, None, &[])?;
                }
                if over.is_none() && room.bars[i].peeked().is_some() {
                    self.hold(Some((window, On::Away)));
                    return room.bars[i].point(Some(at));
                }
                // (Over the middle of an open app the others don't start to move: that one would go from under it.)
                if pins && (room.apps.coming || room.bars[i].held_over(at, true).is_none()) {
                    make_room(room, i, at)?;
                }
                self.hold(under(&room.bars[i], at, pins).map(|on| (window, on)));
                room.bars[i].point(Some(at))
            }
            Drag::Leave => {
                if self.off_bin() | std::mem::take(&mut self.to_start) {
                    room.bars[i].peek(room.engine, room.painter, None, &[])?;
                }
                self.hold(room.bars[i].peeked().map(|_| (window, On::Away)));
                room.bars[i].let_go()?;
                close(room)?;
                room.bars[i].point(None)
            }
            // (Only if it is still there: it may have gone from over it since that was said.)
            Drag::Bin { x, y, files } => {
                if room.bars[i].bin_under(here(x, y), true).is_some() {
                    bin(files, room.trial);
                }
                self.hear(Word::Drag(window, Drag::Leave), room)
            }
            // (Let go before Windows had heard that it was over it.)
            Drag::Drop { x, y, things } if room.bars[i].bin_under(here(x, y), self.to_bin).is_some() && things.iter().all(|t| Path::new(t).is_absolute()) => {
                self.hear(Word::Drag(window, Drag::Bin { x, y, files: things }), room)
            }
            // (Let go before Windows had heard that it couldn't be.)
            Drag::Drop { x, y, .. } if self.came || { let at = here(x, y); matches!(room.bars[i].hit(at.0, at.1), Some(Hit::Peek(_))) } => self.hear(Word::Drag(window, Drag::Leave), room),
            Drag::Drop { x, y, things } => {
                self.hold(None);
                self.to_start = self.for_start(room, i, here(x, y)).is_some();
                if self.to_start {
                    room.bars[i].peek(room.engine, room.painter, None, &[])?;
                } else {
                    make_room(room, i, here(x, y))?;
                }
                room.bars[i].let_go()?;
                self.landing = true;
                let known: Vec<String> = room.apps.all.iter().map(|b| b.app.clone()).collect();
                std::thread::spawn(move || leave_word(Word::Are(keys(&things, &known))));
                room.bars[i].point(None)
            }
        }
    }

    /// It is over the bin no more. Whether it was.
    fn off_bin(&mut self) -> bool {
        to_bin(false);
        std::mem::take(&mut self.to_bin)
    }

    /// What opens the Start menu there, if that is ours.
    fn for_start(&self, room: &Room, i: usize, at: (f32, f32)) -> Option<Hit> {
        room.bars[i].start_under(at, self.to_start).filter(|_| own_start(room.chosen))
    }

    /// It is over that app now, or over none.
    fn hold(&mut self, over: Option<(isize, On)>) {
        if over == self.over {
            return;
        }
        if self.timer != 0 {
            unsafe { _ = KillTimer(None, self.timer) };
        }
        let wait = over.as_ref().map(|over| if over.1 == On::Away { PATIENT } else { HELD });
        self.timer = wait.map_or(0, |wait| unsafe { SetTimer(None, 0, wait, None) });
        self.over = over;
        if std::mem::take(&mut self.came) {
            refuse(false);
        }
    }

    /// It has been there long enough. Over an app its window comes to the front, if it isn't there, or the previews of all it has;
    /// over a preview, that one; and over nothing, they go.
    pub fn bring(&mut self, room: &mut Room) -> Result<()> {
        unsafe { _ = KillTimer(None, std::mem::take(&mut self.timer)) };
        let Some((window, on)) = self.over.clone() else { return Ok(()) };
        let Some(i) = room.bars.iter().position(|b| b.screen.input().0 as isize == window) else { return Ok(()) };
        // (Windows' Start would have to be closed with a key that ends the drag too: what comes from it is for the bar.)
        let front = |w: &wins::Win| w.hwnd == room.apps.front && !w.minimized;
        let (app, chosen) = match on {
            On::Away => {
                self.over = None;
                return room.bars[i].peek(room.engine, room.painter, None, &[]);
            }
            On::Window(chosen) => {
                let Some(button) = room.apps.on(i).iter().find(|b| b.windows.iter().any(|w| w.hwnd == chosen)) else { return Ok(()) };
                (button.app.clone(), chosen)
            }
            On::App(app) => {
                let Some(n) = room.apps.on(i).iter().position(|b| b.app == app) else { return Ok(()) };
                let button = &room.apps.on(i)[n];
                if button.windows.len() > 1 && !room.bars[i].titled() {
                    let windows: Vec<(isize, &str)> = button.windows.iter().map(|w| (w.hwnd, &w.title[..])).collect();
                    return room.bars[i].peek(room.engine, room.painter, Some((Hit::App(n), "")), &windows);
                }
                if button.recent == 0 || button.windows.iter().any(front) {
                    return Ok(());
                }
                (app, button.recent)
            }
        };
        if wins::start_in_front() {
            return Ok(());
        }
        if room.trial && !wins::ours(chosen) {
            eprintln!("would bring a window");
        } else {
            room.apps.go(&app, Click::Bring(chosen));
        }
        self.came = true;
        refuse(true);
        // (What is behind them is what it is for now.)
        if room.bars[i].peeked().is_some() { room.bars[i].peek(room.engine, room.painter, None, &[]) } else { Ok(()) }
    }

    /// What was let go is those apps: they are pinned in the place there is for them.
    fn land(&mut self, apps: &[String], room: &mut Room) -> Result<()> {
        self.landing = false;
        if std::mem::take(&mut self.to_start) {
            apps.iter().for_each(|app| state::pin_to_start(room.pins, app, true));
            room.save_pins();
            return Ok(());
        }
        if apps.is_empty() {
            return close(room);
        }
        let order = state::land(room.pins, apps, &folding::unfold(room.apps.list.iter().map(|b| &b.app)));
        room.apps.coming = false;
        room.apps.reorder(&order, room.pins);
        room.show()?;
        room.save_pins();
        wins_changed(); // (one may have come out of a folder that is open: see `folders::check`)
        Ok(())
    }
}

/// Those files go to the recycle bin, on a thread of their own: Windows may have something to ask. (None does in a trial.)
fn bin(files: Vec<String>, trial: bool) {
    if trial || cfg!(test) {
        #[cfg(test)]
        tests::BINNED.set(tests::BINNED.get() + files.len());
        return eprintln!("would move {} to the bin", files.len());
    }
    std::thread::spawn(move || {
        if let Err(e) = lumbak_platform::bin::put(&files) {
            eprintln!("lumbak: not all went to the bin: {}", e.code());
        }
    });
}

/// There is a place on every bar for what is at that point of bar `i`, the nearest one to it there.
/// What is under what is dragged, for it to wait for: an app, or its window if that has a button.
fn under(bar: &Bar, at: (f32, f32), pins: bool) -> Option<On> {
    bar.held_over(at, pins).map(|app| bar.window_at(at).map_or(On::App(app), On::Window))
}

fn make_room(room: &mut Room, i: usize, (x, y): (f32, f32)) -> Result<()> {
    if !room.apps.coming {
        let (near, last) = (room.bars[i].place_at((x, y)), room.bars[i].last_in_sight());
        room.apps.coming = true;
        room.apps.refold(room.pins);
        // It comes last, and goes at once to where it is; on a flat bar with more rows of apps, in the one that shows.
        let from = room.apps.on(i).iter().position(|b| b.app == COMING).unwrap_or(0);
        let to = [Some(from), near, last].into_iter().flatten().min().unwrap_or(from);
        room.shift(i, from, to)?;
    }
    let along = room.bars[i].along_at(x, y);
    if !room.bars[i].carrying() {
        room.bars[i].take(COMING.into(), along);
    }
    match room.bars[i].haul(room.painter, along)? {
        Some((from, to)) => room.shift(i, from, to),
        None => Ok(()),
    }
}

/// And there is none.
fn close(room: &mut Room) -> Result<()> {
    if std::mem::take(&mut room.apps.coming) { room.refold() } else { Ok(()) }
}

/// `--fake-drop`: things dragged onto the bar of that screen, by the words OLE's calls would leave, and nothing of the real
/// pointer's. A document is held over the app of a window made here, which comes to the front. Then a made-up program, an
/// empty file made in `dir`: it stays between the first two apps, goes, comes again, is let go after the third; and then again
/// before the first, where it moves. Each step is said on stderr. Then the program ends.
pub fn pretend(screen: &Screen, dir: Option<PathBuf>) {
    let (bar, corner) = (screen.input().0 as isize, screen.rect);
    std::thread::spawn(move || {
        match dir {
            Some(dir) => play(bar, corner, &dir),
            None => eprintln!("nothing to let go: it is made in the folder that --data says"),
        }
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

fn play(bar: isize, corner: RECT, dir: &Path) {
    let wait = fake_windows::pause; // (this thread has a window)
    let started = Instant::now();
    let say = |what: &str| eprintln!("step {:>5} ms: {what}; {} apps on the bar", started.elapsed().as_millis(), hand::places().len());
    let program = dir.join("Made up.exe");
    if std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&program, "")).is_err() {
        return eprintln!("the made-up program can't be made");
    }
    let there = |at: (f32, f32)| (corner.left + at.0 as i32, corner.top + at.1 as i32);
    let glide = |from: (f32, f32), to: (f32, f32), pins: bool| {
        for k in 1..=40 {
            let t = k as f32 / 40.0;
            let t = t * t * (3.0 - 2.0 * t);
            let (x, y) = there((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t));
            leave_word(Word::Drag(bar, Drag::Over { x, y, pins, files: true }));
            wait(12);
        }
        wait(700);
    };
    let leave = || {
        leave_word(Word::Drag(bar, Drag::Leave));
        wait(600);
    };
    let let_go = |at| {
        let (x, y) = there(at);
        leave_word(Word::Drag(bar, Drag::Drop { x, y, things: vec![program.to_string_lossy().into_owned()] }));
        wait(700);
    };
    wait(1200);
    let apps = hand::places();
    let (Some(first), true) = (apps.first().copied(), apps.len() > 3) else { return eprintln!("too few apps on the bar") };
    say("as it was");

    let made = fake_windows::window(1);
    wait(700);
    let Some(last) = hand::places().last().copied() else { return };
    glide(first, last, false);
    say(if made == unsafe { GetForegroundWindow() } { "a document held over the last app brought its window" } else { "its window did NOT come" });
    leave();
    _ = unsafe { DestroyWindow(made) };
    wait(400);

    // Half way between two places as they are now, with one made among them: not over the middle of any app, which may be open.
    // Before the first, beyond its end.
    let before = |n: usize| {
        let apps = hand::places();
        let (a, b, half) = if n == 0 { (apps[0], apps[1], -0.5) } else { (apps[n - 1], apps[n], 0.5) };
        (a.0 + (b.0 - a.0) * half, a.1 + (b.1 - a.1) * half)
    };
    let from = before(3);
    glide(from, before(1), true);
    say("a program is held after the first app");
    leave();
    say("it went");
    glide(before(1), before(3), true);
    let at = before(3);
    say("it is held after the third");
    let_go(at);
    say("it was let go");
    glide(at, before(0), true);
    let at = before(0);
    say("the same one again, before the first");
    let_go(at);
    say("it was let go");
}

#[cfg(test)]
mod tests {
    use super::*;
    use bar::Trial;
    use lumbak_core::settings::{Look, StartMenu, StartSide};

    /// A bar with `many` made-up pins, and what a drag may change.
    struct Table {
        trial: Trial,
        apps: Apps,
        pins: State,
        chosen: Settings,
        drops: Drops,
    }

    impl Table {
        fn new(look: Look, position: Edge, many: usize) -> Result<Table> {
            Table::of(Settings { look, position, ..Settings::default() }, many)
        }

        fn of(chosen: Settings, many: usize) -> Result<Table> {
            let pins = State { pins: (0..many).map(|n| format!(r"C:\Made up\{n}.exe")).collect(), ..State::default() };
            let mut table = Table { trial: Trial::with(chosen.clone())?, apps: Apps::default(), pins, chosen, drops: Drops::default() };
            table.with(|_, room| room.refold())?;
            Ok(table)
        }

        fn with<T>(&mut self, act: impl FnOnce(&mut Drops, &mut Room) -> Result<T>) -> Result<T> {
            let Trial { bar, painter, icons, engine } = &mut self.trial;
            act(&mut self.drops, &mut Room { engine, painter, bars: std::slice::from_mut(bar), icons, apps: &mut self.apps, pins: &mut self.pins, chosen: &mut self.chosen, data: None, trial: true })
        }

        fn drag(&mut self, drag: Drag) -> Result<()> {
            let window = self.trial.bar.screen.input().0 as isize;
            self.with(|drops, room| drops.hear(Word::Drag(window, drag), room))
        }

        /// It is held at that point of the bar. (The first move makes room, which may move the rest.)
        fn hold(&mut self, at: (f32, f32), pins: bool) -> Result<()> {
            let (x, y) = self.point(at);
            (0..4).try_for_each(|_| self.drag(Drag::Over { x, y, pins, files: true }))
        }

        fn point(&self, at: (f32, f32)) -> (i32, i32) {
            let corner = self.trial.bar.screen.rect;
            (corner.left + at.0 as i32, corner.top + at.1 as i32)
        }

        fn apps_at(&self) -> Vec<(f32, f32)> {
            self.trial.bar.places().into_iter().filter(|p| p.0.is_none()).map(|p| (p.1, p.2)).collect()
        }

        /// Before all the apps: the corner of the screen, or over the first one if the Start button is there.
        fn first(&self) -> (f32, f32) {
            if self.trial.bar.start_under((0.0, 0.0), false).is_some() { self.apps_at()[0] } else { (0.0, 0.0) }
        }

        /// Those are open, a window each: the number of its app and [`FIRST`].
        fn open(&mut self, apps: &[usize]) -> Result<()> {
            for n in apps {
                let (app, hwnd) = (self.pins.pins[*n].clone(), FIRST + *n as isize);
                let window = wins::Win { hwnd, title: String::new(), app: app.clone(), minimized: false };
                self.apps.all.push(wins::Button { app, windows: vec![window], recent: hwnd });
            }
            self.with(|_, room| room.refold())
        }

        fn bring(&mut self) -> bool {
            self.with(|drops, room| drops.bring(room)).unwrap();
            self.drops.came
        }

        fn gap(&self) -> Option<usize> {
            self.apps.list.iter().position(|b| b.app == COMING)
        }

        fn names(&self) -> String {
            self.apps.list.iter().map(|b| b.app.rsplit('\\').next().unwrap_or_default().trim_end_matches(".exe")).collect::<Vec<_>>().join(" ")
        }
    }

    const NEW: &str = r"C:\Made up\new.exe";
    /// (The first ones are lent to other apps by the test of `folders`, which may run beside these.)
    const FIRST: isize = 1000;

    /// (Not Windows Vista's, whose windows aren't in the pins' places: it has its own test.)
    fn everywhere(test: impl Fn(Look, Edge, &str) -> Result<()>) {
        for look in [Look::Islands, Look::Base, Look::Windows10, Look::Windows81, Look::Windows7] {
            for edge in [Edge::Bottom, Edge::Top, Edge::Left, Edge::Right] {
                let what = format!("{look:?}, {edge:?}");
                test(look, edge, &what).unwrap_or_else(|e| panic!("{what}: {e}"));
            }
        }
    }

    #[test]
    fn there_is_a_place_under_what_is_dragged_and_it_is_pinned_there() {
        everywhere(|look, edge, what| {
            let mut t = Table::new(look, edge, 5)?;
            let at = t.apps_at()[2];
            t.hold(at, true)?;
            let gap = t.gap().expect(what);
            let along = |p: (f32, f32)| t.trial.bar.along_at(p.0, p.1);
            // (Pills in the middle of the screen grow both ways: it may be as near to two of them.)
            let far: Vec<f32> = t.apps_at().into_iter().map(|p| (along(p) - along(at)).abs()).collect();
            assert!(far.iter().all(|one| far[gap] <= one + 2.0), "{what}: {gap} of {far:?}");
            assert!(t.trial.bar.carrying(), "{what}");
            let mut order: Vec<&str> = vec!["0", "1", "2", "3", "4"];
            order.insert(gap, "new");
            let (x, y) = t.point(at);
            t.drag(Drag::Drop { x, y, things: Vec::new() })?;
            assert_eq!((t.gap(), t.trial.bar.carrying()), (Some(gap), false), "{what}");
            // (While it is seen to, nothing else is taken.)
            t.hold((0.0, 0.0), true)?;
            assert_eq!(t.gap(), Some(gap), "{what}");
            t.with(|drops, room| drops.hear(Word::Are(vec![NEW.into()]), room))?;
            assert_eq!(t.names(), order.join(" "), "{what}");
            assert_eq!(t.pins.pins, t.apps.list.iter().map(|b| b.app.clone()).collect::<Vec<_>>(), "{what}");
            Ok(())
        });
    }

    thread_local! {
        pub static BINNED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    /// Files over the Dock's bin are for it, and no place is made; only if they are let go there do they go to it. What is no file is not for it.
    #[test]
    fn files_let_go_on_the_docks_bin_go_to_it_and_nowhere_else() -> Result<()> {
        for edge in [Edge::Bottom, Edge::Left, Edge::Right] {
            BINNED.set(0);
            let mut t = Table::of(lumbak_core::mac::dress(&Settings { look: Look::Macos, position: edge, ..Settings::default() }, lumbak_core::mac::Strip::Dock), 4)?;
            t.apps.bin = true;
            t.with(|_, room| room.refold())?;
            let (bin, first) = (*t.apps_at().last().unwrap(), t.apps_at()[1]);
            assert!(t.trial.bar.bin_under(bin, false).is_some() && t.trial.bar.bin_under(first, false).is_none());
            let files = || vec![NEW.to_string(), r"C:\Made up\notes.txt".into()];
            // Along the Dock a place opens; over the bin it closes, and the bin is still under it. Too many to be pinned are for it too.
            for pins in [true, false] {
                t.hold(first, pins)?;
                assert_eq!(t.gap().is_some(), pins, "{edge:?}");
                // (With the place, it is a bit further.)
                let now = *t.apps_at().last().unwrap();
                t.hold(now, pins)?;
                assert!(t.gap().is_none() && t.drops.to_bin, "{edge:?}");
            }
            // It went on to an app before it was let go: nothing goes to the bin.
            let (x, y) = t.point(first);
            t.drag(Drag::Bin { x, y, files: files() })?;
            assert_eq!((BINNED.get(), t.drops.to_bin), (0, false), "{edge:?}");
            t.hold(bin, true)?;
            let (x, y) = t.point(bin);
            t.drag(Drag::Bin { x, y, files: files() })?;
            assert_eq!((BINNED.get(), t.drops.to_bin, t.drops.landing), (2, false, false), "{edge:?}");
            assert_eq!(t.pins.pins.len(), 4);
            // An app of Start's is no file.
            (0..3).try_for_each(|_| t.drag(Drag::Over { x, y, pins: true, files: false }))?;
            assert!(!t.drops.to_bin, "{edge:?}");
        }
        Ok(())
    }

    /// With Start's button after the apps, what is let go past them is pinned after the last one, before the button.
    #[test]
    fn with_start_at_the_end_what_is_let_go_past_the_apps_goes_before_it() {
        for look in [Look::Islands, Look::Base] {
            for edge in Edge::ALL {
                let mut t = Table::new(look, edge, 3).unwrap();
                (t.chosen.start_menu, t.chosen.start_side) = (StartMenu::Tile, StartSide::End);
                t.trial.bar.set(&t.chosen).unwrap();
                t.hold((1919.0, 1079.0), true).unwrap();
                assert_eq!(t.gap(), Some(3), "{look:?}, {edge:?}");
                let (last, start) = (t.apps_at()[3], t.trial.bar.point_of(Hit::Start).unwrap());
                assert!(t.trial.bar.along_at(last.0, last.1) < t.trial.bar.along_at(start.0, start.1), "{look:?}, {edge:?}");
            }
        }
    }

    /// The loop's side of a drag of Start's button (`hand.rs`): kept once it is let go, not at Esc, and no click.
    #[test]
    fn where_start_is_let_go_is_kept() {
        let mut t = Table::new(Look::Islands, Edge::Bottom, 4).unwrap();
        t.chosen.start_menu = StartMenu::Tile;
        t.trial.bar.set(&t.chosen).unwrap();
        let ((x, y), h) = (t.trial.bar.point_of(Hit::Start).unwrap(), t.trial.bar.screen.input());
        let mut hear = |e: Event| t.with(|_, room| hand::point(&e, 0, room).map(|heard| (heard, room.chosen.start_side))).unwrap();
        for esc in [true, false] {
            hear(Event::Press(h, x, y));
            hear(Event::Move(h, x + 10.0, y));
            assert_eq!(hear(Event::Move(h, x + 400.0, y)).1, StartSide::Start);
            if esc {
                assert!(hear(Event::Key(h, 0x1B)).0);
            }
            assert_eq!(hear(Event::Click(h, x + 400.0, y)), (true, if esc { StartSide::Start } else { StartSide::End }));
        }
    }

    #[test]
    fn what_is_held_over_an_open_app_waits_for_its_window_and_is_not_pinned() {
        everywhere(|look, edge, what| {
            for pins in [true, false] {
                let mut t = Table::new(look, edge, 5)?;
                t.open(&[2, 3])?;
                let (closed, open) = (t.apps_at()[1], t.apps_at()[2]);
                let waits = |t: &Table| (t.drops.over.as_ref().map(|o| if let On::App(app) = &o.1 { app.clone() } else { String::new() }), t.drops.timer != 0);
                t.hold(open, pins)?;
                assert_eq!((waits(&t), t.gap()), ((Some(t.pins.pins[2].clone()), true), None), "{what}, {pins}");
                assert!(t.bring(), "{what}, {pins}");
                // Its window is there: what is let go on the bar now is for nobody.
                t.hold(open, pins)?;
                assert_eq!((waits(&t).1, t.gap()), (false, None), "{what}, {pins}");
                let (x, y) = t.point(open);
                t.drag(Drag::Drop { x, y, things: Vec::new() })?;
                assert_eq!((t.names().as_str(), t.drops.landing, t.drops.came), ("0 1 2 3 4", false, false), "{what}, {pins}");
                // Over a pin that isn't open nothing waits; and what can be pinned has its place.
                t.hold(closed, pins)?;
                assert_eq!((waits(&t), t.gap().is_some()), ((None, false), pins), "{what}, {pins}");
                t.drag(Drag::Leave)?;
            }
            Ok(())
        });
    }

    /// On Windows Vista's bar the place is among the small icons, and a window's button is for that window.
    #[test]
    fn with_a_button_for_each_window_it_waits_for_the_one_it_is_over() -> Result<()> {
        let mut t = Table::new(Look::WindowsVista, Edge::Bottom, 5)?;
        t.apps.bars = vec![t.trial.bar.screen.input().0 as isize];
        t.open(&[1, 3])?;
        let app = t.pins.pins[1].clone();
        let more = wins::Win { hwnd: FIRST + 50, title: String::new(), app: app.clone(), minimized: false };
        t.apps.all.iter_mut().find(|b| b.app == app).unwrap().windows.push(more);
        t.with(|_, room| room.refold())?;
        // (0, 2 and 4 with no window; then the two of 1, and 3's.)
        let places = t.apps_at();
        assert_eq!(places.len(), 6);
        for (n, window) in [(3, FIRST + 1), (4, FIRST + 50), (5, FIRST + 3)] {
            t.hold(places[n], false)?;
            assert!(matches!(t.drops.over, Some((_, On::Window(on))) if on == window), "{n}");
        }
        assert!(t.bring());
        t.drag(Drag::Leave)?;
        t.hold(places[1], true)?;
        let (x, y) = t.point(places[1]);
        t.drag(Drag::Drop { x, y, things: Vec::new() })?;
        t.with(|drops, room| drops.hear(Word::Are(vec![NEW.into()]), room))?;
        assert_eq!(t.names(), "0 1 new 2 3 4");
        Ok(())
    }

    /// Of an app with several windows, held over it, the previews come; and held over one of those, that window.
    #[test]
    fn what_is_held_over_a_preview_brings_that_window() {
        everywhere(|look, edge, what| {
            let mut t = Table::new(look, edge, 5)?;
            t.open(&[2])?;
            let more = wins::Win { hwnd: FIRST + 50, title: String::new(), app: t.pins.pins[2].clone(), minimized: false };
            let two = t.pins.pins[2].clone();
            t.apps.all.iter_mut().find(|b| b.app == two).unwrap().windows.push(more);
            t.with(|_, room| room.refold())?;
            let app = t.apps_at()[2];
            t.hold(app, false)?;
            let came = t.bring();
            assert_eq!((came, t.trial.bar.peeked().map(|p| p.1.len())), (false, Some(2)), "{what}");
            // On its way there it is over nothing, and they wait for it.
            t.drag(Drag::Leave)?;
            assert!(t.trial.bar.peeked().is_some() && t.drops.timer != 0, "{what}");
            let (w, h) = t.trial.bar.screen.size();
            let (across, down) = ((0..w as i32).step_by(20), (0..h as i32).step_by(20));
            let card = across.flat_map(|x| down.clone().map(move |y| (x as f32, y as f32))).find(|at| t.trial.bar.hit(at.0, at.1) == Some(Hit::Peek(1))).expect(what);
            t.hold(card, false)?;
            assert!(matches!(t.drops.over, Some((_, On::Window(on))) if on == FIRST + 50), "{what}");
            assert!(t.bring() && t.trial.bar.peeked().is_none(), "{what}");
            // Another time it goes, and so do they.
            t.drag(Drag::Leave)?;
            t.hold(app, false)?;
            assert!(!t.bring() && t.trial.bar.peeked().is_some(), "{what}");
            t.drag(Drag::Leave)?;
            assert!(!t.bring() && t.trial.bar.peeked().is_none(), "{what}");
            Ok(())
        });
    }

    #[test]
    fn with_a_place_already_there_an_open_app_doesnt_give_way_to_what_is_over_its_middle() {
        everywhere(|look, edge, what| {
            // (In one go from the last place there is, and from the first.)
            let mut t = Table::new(look, edge, 5)?;
            t.open(&[2])?;
            t.hold((1919.0, 1079.0), true)?;
            let at = t.apps_at()[2];
            t.hold(at, true)?;
            assert_eq!((t.gap(), t.drops.timer != 0), (Some(3), true), "{what}: {}", t.names());
            t.hold(t.first(), true)?;
            let at = t.apps_at()[3];
            t.hold(at, true)?;
            assert_eq!((t.gap(), t.drops.timer != 0), (Some(2), true), "{what}: {}", t.names());
            // Let go there before the window comes, it is pinned beside it.
            let (x, y) = t.point(at);
            t.drag(Drag::Drop { x, y, things: Vec::new() })?;
            assert_eq!((t.drops.landing, t.drops.timer), (true, 0), "{what}");
            Ok(())
        });
    }

    #[test]
    fn over_the_start_button_it_is_pinned_to_start_and_not_to_the_bar() {
        everywhere(|look, edge, what| {
            let mut t = Table::new(look, edge, 4)?;
            // (From among the apps, whose place for it closes under the pointer.)
            t.hold(t.apps_at()[1], true)?;
            let on = if t.trial.bar.start_in_pill() { Hit::Pill } else { Hit::Start };
            let start = t.trial.bar.point_of(on).expect(what);
            t.hold(start, true)?;
            assert_eq!((t.gap(), t.drops.to_start, t.trial.bar.peeked().map(|p| p.0)), (None, true, Some(on)), "{what}");
            t.drag(Drag::Leave)?;
            assert!(!t.drops.to_start && t.trial.bar.peeked().is_none(), "{what}");
            let (bar, (x, y)) = (t.pins.pins.clone(), t.point(t.trial.bar.point_of(on).expect(what)));
            t.drag(Drag::Drop { x, y, things: Vec::new() })?;
            t.with(|drops, room| drops.hear(Word::Are(vec![NEW.into()]), room))?;
            assert!(state::is_on_start(&t.pins, NEW) && t.pins.pins == bar && !t.drops.to_start, "{what}");
            Ok(())
        });
    }

    #[test]
    fn a_window_that_is_in_front_is_not_brought() -> Result<()> {
        let mut t = Table::new(Look::Islands, Edge::Bottom, 3)?;
        t.open(&[1])?;
        t.apps.front = FIRST + 1;
        t.hold(t.apps_at()[1], true)?;
        assert!(!t.bring());
        Ok(())
    }

    #[test]
    fn past_the_ends_it_is_the_first_or_the_last() {
        everywhere(|look, edge, what| {
            let mut t = Table::new(look, edge, 4)?;
            t.hold(t.first(), true)?;
            assert_eq!(t.gap(), Some(0), "{what}");
            t.hold((1919.0, 1079.0), true)?;
            assert_eq!(t.gap(), Some(4), "{what}");
            Ok(())
        });
    }

    #[test]
    fn what_goes_or_is_nothing_leaves_the_bar_as_it_was() -> Result<()> {
        let mut t = Table::new(Look::Islands, Edge::Bottom, 4)?;
        let (at, pins) = (t.apps_at()[1], t.pins.clone());
        let as_it_was = |t: &Table| assert_eq!((t.names().as_str(), &t.pins, t.trial.bar.carrying()), ("0 1 2 3", &pins, false));
        t.hold(at, true)?;
        t.drag(Drag::Leave)?;
        as_it_was(&t);
        let (x, y) = t.point(at);
        t.drag(Drag::Drop { x, y, things: Vec::new() })?;
        t.with(|drops, room| drops.hear(Word::Are(Vec::new()), room))?;
        as_it_was(&t);
        t.hold(at, false)?; // a document: no place for it
        as_it_was(&t);
        Ok(())
    }

    #[test]
    fn on_a_bar_with_rows_the_place_is_in_the_one_that_shows() -> Result<()> {
        let mut t = Table::new(Look::Windows10, Edge::Bottom, 90)?;
        t.hold(t.apps_at()[0], true)?;
        assert_eq!(t.gap(), Some(0));
        Ok(())
    }

    /// The compositor leaves its thread in no apartment of its own, so OLE can have the one it wants and take the window of
    /// a bar; and it is told when the bar goes.
    #[test]
    fn ole_takes_a_window_on_the_compositors_thread() -> Result<()> {
        use windows::Win32::System::Com::{APTTYPE, APTTYPE_MAINSTA, APTTYPE_STA, APTTYPEQUALIFIER, CoGetApartmentType};
        let t = Table::new(Look::Islands, Edge::Bottom, 1)?;
        let first = accept(&t.trial.bar.screen);
        assert!(first.is_some());
        let (mut kind, mut more) = (APTTYPE::default(), APTTYPEQUALIFIER::default());
        unsafe { CoGetApartmentType(&mut kind, &mut more) }.unwrap();
        assert!([APTTYPE_STA, APTTYPE_MAINSTA].contains(&kind), "{kind:?}");
        assert!(accept(&t.trial.bar.screen).is_none(), "one at a time");
        drop(first);
        assert!(accept(&t.trial.bar.screen).is_some());
        Ok(())
    }
}
