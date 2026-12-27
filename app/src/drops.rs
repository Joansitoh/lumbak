//! What is dragged onto a bar from any other program, the loop's side: a program, a shortcut or an app of Start's is
//! pinned where it is let go. While it is over a bar there is a place for it among the apps ([`state::COMING`]), which
//! goes along as an app in the hand does (`hand.rs`, `bar/arrange.rs`): an empty one. And anything at all, held over an
//! open app, brings its window, to be let go there.
//!
//! OLE's calls (`lumbak_platform::drops`) come with the other program waiting: they leave a word, and the loop does the rest.
use super::*;
use hand::Room;
use lumbak_core::state::COMING;
use lumbak_platform::drops::{Accepts, Drag, accept as hear_of, keys, refuse};
use std::path::Path;

/// How long something is held over an open app before its window comes, ms.
const HELD: u32 = 500;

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
    /// The open app it is over, on the bar with that window; the timer that waits to bring its window (0: none); and whether
    /// that came: from then on what is dragged is for the window, and the bar takes none of it while it stays there.
    over: Option<(isize, String)>,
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
            Drag::Over { x, y, pins } => {
                let at = here(x, y);
                if room.bars[i].peeked().is_some() {
                    room.bars[i].peek(room.engine, room.painter, None, &[])?;
                }
                // (Over the middle of an open app the others don't start to move: that one would go from under it.)
                if pins && (room.apps.coming || room.bars[i].held_over(at, true).is_none()) {
                    make_room(room, i, at)?;
                }
                self.hold(room.bars[i].held_over(at, pins).map(|app| (window, app)));
                room.bars[i].point(Some(at))
            }
            Drag::Leave => {
                self.hold(None);
                room.bars[i].let_go()?;
                close(room)?;
                room.bars[i].point(None)
            }
            // (Let go before Windows had heard that it couldn't be.)
            Drag::Drop { .. } if self.came => self.hear(Word::Drag(window, Drag::Leave), room),
            Drag::Drop { x, y, things } => {
                self.hold(None);
                make_room(room, i, here(x, y))?;
                room.bars[i].let_go()?;
                self.landing = true;
                let known: Vec<String> = room.apps.all.iter().map(|b| b.app.clone()).collect();
                std::thread::spawn(move || leave_word(Word::Are(keys(&things, &known))));
                room.bars[i].point(None)
            }
        }
    }

    /// It is over that app now, or over none.
    fn hold(&mut self, over: Option<(isize, String)>) {
        if over == self.over {
            return;
        }
        if self.timer != 0 {
            unsafe { _ = KillTimer(None, self.timer) };
        }
        self.timer = if over.is_some() { unsafe { SetTimer(None, 0, HELD, None) } } else { 0 };
        self.over = over;
        if std::mem::take(&mut self.came) {
            refuse(false);
        }
    }

    /// It has been held over that app long enough: the window of it that was used last comes to the front, if none is there.
    // ponytail: with several windows Windows' own taskbar opens their previews, to choose. When somebody misses that.
    pub fn bring(&mut self, room: &mut Room) {
        unsafe { _ = KillTimer(None, std::mem::take(&mut self.timer)) };
        let Some((window, app)) = &self.over else { return };
        let Some(i) = room.bars.iter().position(|b| b.screen.input().0 as isize == *window) else { return };
        let Some(button) = room.apps.on(i).iter().find(|b| b.app == *app) else { return };
        let (recent, front) = (button.recent, room.apps.front);
        // (Windows' Start would have to be closed with a key that ends the drag too: what comes from it is for the bar.)
        if recent == 0 || button.windows.iter().any(|w| w.hwnd == front && !w.minimized) || wins::start_in_front() {
            return;
        }
        if room.trial && !wins::ours(recent) {
            eprintln!("would bring a window");
        } else {
            room.apps.go(app, Click::Bring(recent));
        }
        self.came = true;
        refuse(true);
    }

    /// What was let go is those apps: they are pinned in the place there is for them.
    fn land(&mut self, apps: &[String], room: &mut Room) -> Result<()> {
        self.landing = false;
        if apps.is_empty() {
            return close(room);
        }
        let order = state::land(room.pins, apps, &folding::unfold(room.apps.list.iter().map(|b| &b.app)));
        for app in apps {
            lumbak_core::sections::send(room.pins, app, room.apps.coming_to, &order);
        }
        room.apps.coming = false;
        room.apps.reorder(&order, room.pins, room.chosen);
        room.show()?;
        room.save_pins();
        wins_changed(); // (one may have come out of a folder that is open: see `folders::check`)
        Ok(())
    }
}

/// There is a place on every bar for what is at that point of bar `i`, the nearest one to it there.
fn make_room(room: &mut Room, i: usize, (x, y): (f32, f32)) -> Result<()> {
    let along = room.bars[i].along_at(x, y);
    if !room.apps.coming {
        let (near, last) = (room.bars[i].place_at((x, y)), room.bars[i].last_in_sight());
        room.apps.coming_to = room.bars[i].section_on(along);
        room.apps.coming = true;
        room.apps.refold(room.pins, room.chosen);
        // It comes last, and goes at once to where it is; on a flat bar with more rows of apps, in the one that shows.
        let from = room.apps.on(i).iter().position(|b| b.app == COMING).unwrap_or(0);
        let to = [Some(from), near, last].into_iter().flatten().min().unwrap_or(from);
        room.shift(i, from, to)?;
    }
    if !room.bars[i].carrying() {
        room.bars[i].take(COMING.into(), along);
    }
    room.cross(i, along)?;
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
            leave_word(Word::Drag(bar, Drag::Over { x, y, pins }));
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
    use lumbak_core::settings::Look;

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
            let chosen = Settings { look, position, ..Settings::default() };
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
            (0..4).try_for_each(|_| self.drag(Drag::Over { x, y, pins }))
        }

        fn point(&self, at: (f32, f32)) -> (i32, i32) {
            let corner = self.trial.bar.screen.rect;
            (corner.left + at.0 as i32, corner.top + at.1 as i32)
        }

        fn apps_at(&self) -> Vec<(f32, f32)> {
            self.trial.bar.places().into_iter().filter(|p| p.0.is_none()).map(|p| (p.1, p.2)).collect()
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
            _ = self.with(|drops, room| {
                drops.bring(room);
                Ok(())
            });
            self.drops.came
        }

        fn gap(&self) -> Option<usize> {
            self.apps.list.iter().position(|b| b.app == COMING)
        }

        fn names(&self) -> String {
            self.apps.list.iter().map(|b| b.app.rsplit('\\').next().unwrap_or_default().trim_end_matches(".exe")).collect::<Vec<_>>().join(" ")
        }
    }

    /// With the apps in sections: 0 at the left, 1 to 3 in the middle and 4 at the right.
    fn parted(look: Look, edge: Edge) -> Result<Table> {
        let mut t = Table::new(look, edge, 5)?;
        (t.pins.pins_left, t.pins.pins_right) = (vec![t.pins.pins[0].clone()], vec![t.pins.pins[4].clone()]);
        let chosen = t.chosen.clone();
        t.trial.bar.set(&chosen)?;
        t.with(|_, room| room.refold())?;
        Ok(t)
    }

    /// How many of the bar's apps are in each section.
    fn shares(t: &Table) -> [usize; 3] {
        let mut many = [0; 3];
        t.apps.list.iter().filter(|b| b.app != COMING).for_each(|b| many[lumbak_core::sections::of(&t.pins, &b.app) as usize] += 1);
        many
    }

    #[test]
    fn what_is_let_go_on_a_section_is_pinned_there() {
        for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Bottom), (Look::Islands, Edge::Left)] {
            for (over, names, many) in [(0, ["new 0 1 2 3 4", "0 new 1 2 3 4"], [2, 3, 1]), (2, ["0 1 new 2 3 4", "0 1 2 new 3 4"], [1, 4, 1]), (4, ["0 1 2 3 new 4", "0 1 2 3 4 new"], [1, 3, 2])] {
                let what = format!("{look:?} {edge:?} {over}");
                let mut t = parted(look, edge).unwrap();
                let at = t.apps_at()[over];
                t.hold(at, true).unwrap();
                let (x, y) = t.point(at);
                t.drag(Drag::Drop { x, y, things: Vec::new() }).unwrap();
                t.with(|drops, room| drops.hear(Word::Are(vec![NEW.into()]), room)).unwrap();
                assert!(names.contains(&t.names().as_str()), "{what}: {}", t.names());
                assert_eq!(shares(&t), many, "{what}");
                assert_eq!(t.pins.pins, t.apps.list.iter().map(|b| b.app.clone()).collect::<Vec<_>>(), "{what}");
            }
        }
    }

    /// An app in the hand goes along the bar: from its section to the next as it gets nearer to that one, also to one that
    /// is empty, and back; and one that isn't pinned stays in the middle.
    #[test]
    fn an_app_in_the_hand_goes_from_section_to_section() {
        for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Bottom), (Look::Islands, Edge::Left), (Look::Base, Edge::Top)] {
            let what = format!("{look:?} {edge:?}");
            let mut t = parted(look, edge).unwrap();
            t.trial.bar.arrange(&t.trial.painter).unwrap();
            let end = t.trial.bar.screen.long() - 1.0;
            let haul = |t: &mut Table, x: f32| {
                t.with(|_, room| {
                    for _ in 0..4 {
                        room.cross(0, x)?;
                        if let Some((from, to)) = room.bars[0].haul(room.painter, x)? {
                            room.shift(0, from, to)?;
                        }
                    }
                    Ok(())
                })
                .unwrap()
            };
            let grasp = |t: &mut Table, n: usize| {
                let (x, y) = t.apps_at()[n];
                t.trial.bar.grasp(x, y);
                t.trial.bar.along_at(x, y)
            };
            // The last one at the left leaves it empty, goes to the other end, and comes back to where there is nobody.
            let from = grasp(&mut t, 0);
            haul(&mut t, from + 9.0);
            for (x, names, many) in [(end, "1 2 3 4 0", [0, 3, 2]), (0.0, "0 1 2 3 4", [1, 3, 1]), (end, "1 2 3 4 0", [0, 3, 2])] {
                haul(&mut t, x);
                assert_eq!((t.names().as_str(), shares(&t)), (names, many), "{what} at {x}");
                assert!(t.trial.bar.carrying(), "{what}");
                t.trial.agrees_in_hand();
            }
            assert!(matches!(t.trial.bar.let_go().unwrap(), Some(bar::Dropped::App)), "{what}");
            // (Loose, what is under the pointer are its pills.)
            t.trial.bar.open(None).unwrap();
            t.trial.agrees();
            t.trial.bar.arrange(&t.trial.painter).unwrap();
            // One that is only open.
            t.apps.all.push(wins::Button { app: NEW.into(), windows: vec![wins::Win { hwnd: FIRST, title: String::new(), app: NEW.into(), minimized: false }], recent: FIRST });
            t.with(|_, room| room.refold()).unwrap();
            let n = t.apps.list.iter().position(|b| b.app == NEW).unwrap();
            let from = grasp(&mut t, n);
            haul(&mut t, from - 9.0);
            haul(&mut t, 0.0);
            assert_eq!(t.names(), "new 1 2 3 4 0", "{what}");
        }
    }

    const NEW: &str = r"C:\Made up\new.exe";
    /// (The first ones are lent to other apps by the test of `folders`, which may run beside these.)
    const FIRST: isize = 1000;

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

    #[test]
    fn what_is_held_over_an_open_app_waits_for_its_window_and_is_not_pinned() {
        everywhere(|look, edge, what| {
            for pins in [true, false] {
                let mut t = Table::new(look, edge, 5)?;
                t.open(&[2, 3])?;
                let (closed, open) = (t.apps_at()[1], t.apps_at()[2]);
                let waits = |t: &Table| (t.drops.over.as_ref().map(|o| o.1.clone()), t.drops.timer != 0);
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
            t.hold((0.0, 0.0), true)?;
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
            t.hold((0.0, 0.0), true)?;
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
        t.hold((0.0, 1079.0), true)?;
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
