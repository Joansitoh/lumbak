//! What is dragged along the bar, the loop's side: the pointer is told here first, and what a drag
//! changes is given to every bar and written down. What it looks like is `bar/row/arrange.rs`.
use crate::*;
use bar::Dropped;
use lumbak_core::folders as folding;
use lumbak_core::settings::Part;
use std::io;
use std::path::Path;

const ESC: usize = 0x1B;

/// What a drag may change, and what for.
pub struct Room<'a> {
    pub engine: &'a Engine,
    pub painter: &'a Painter,
    pub bars: &'a mut [Bar],
    pub icons: &'a mut Icons,
    pub apps: &'a mut Apps,
    pub pins: &'a mut State,
    pub chosen: &'a mut Settings,
    /// Where it is written down. None in a trial with no folder of its own.
    pub data: Option<&'a Path>,
    pub trial: bool,
}

impl Room<'_> {
    fn save(&self, what: &str, save: impl FnOnce(&Path) -> io::Result<()>) {
        if let Some(dir) = self.data
            && let Err(e) = std::fs::create_dir_all(dir).and_then(|_| save(dir))
        {
            eprintln!("lumbak: {what} weren't saved: {e}");
        }
    }

    /// The pins or the folders are others: every bar shows them so. (Windows isn't asked for its windows again.)
    pub fn refold(&mut self) -> Result<()> {
        self.apps.refold(self.pins);
        self.show()
    }

    /// Every bar shows the apps as they are now.
    pub fn show(&mut self) -> Result<()> {
        for (i, bar) in self.bars.iter_mut().enumerate() {
            bar.show(self.painter, self.icons, self.apps.on(i), self.apps.front)?;
        }
        self.icons.fetch(icons_came);
        Ok(())
    }

    /// The app in the hand on bar `i` has passed others there, from its place `from` to `to`: on every bar.
    pub fn shift(&mut self, i: usize, from: usize, to: usize) -> Result<()> {
        self.apps.shift(i, from, to);
        let order = folding::unfold(self.apps.list.iter().map(|b| &b.app));
        state::order_pins(self.pins, &order);
        self.apps.share(self.pins);
        self.show()
    }

    /// The pins are written down.
    pub fn save_pins(&self) {
        self.save("the pins", |dir| self.pins.save(dir));
    }

    /// The button came up on bar `i`. False if nothing was being dragged.
    fn drop(&mut self, i: usize) -> Result<bool> {
        let held = self.bars[i].held_part();
        let dropped = match self.bars[i].let_go()? {
            Some(Dropped::Part(order, cuts)) => {
                let (order, cuts) = lumbak_core::mac::dropped(self.chosen, order, cuts);
                Some(Dropped::Part(order, cuts))
            }
            other => other,
        };
        self.bars[i].zones(self.painter)?;
        match dropped {
            None => return Ok(false),
            Some(Dropped::Nothing) => {}
            // (What came from another program, and went without a word: the pointer is here with no button down.)
            Some(Dropped::App) if std::mem::take(&mut self.apps.coming) => self.refold()?,
            Some(Dropped::App) => self.save_pins(),
            // (An app let go on the Dock's bin is off the Dock, as in macOS.)
            Some(Dropped::Into(app, onto)) if lumbak_core::offers::is_bin(&onto) && self.apps.bin => {
                state::unpin(self.pins, &app);
                self.refold()?;
                self.save_pins();
                wins_changed();
            }
            Some(Dropped::Into(app, onto)) => {
                let bar: Vec<String> = self.apps.list.iter().map(|b| b.app.clone()).collect();
                folding::put(self.pins, &app, &onto, &bar);
                self.refold()?;
                self.save_pins();
                wins_changed(); // (a folder that was open holds others now: see `folders::check`)
            }
            Some(Dropped::Hook(to, before)) => {
                self.chosen.hook(to.part, Some(to), before);
                self.save("the settings", |dir| self.chosen.save(dir));
                // (The hint of where they can go isn't for whoever has done it.)
                let learnt = crate::bar::HOOKS_LEARNT.get() + 1;
                if learnt <= crate::bar::HOOKS_ENOUGH {
                    crate::bar::HOOKS_LEARNT.set(learnt);
                    self.pins.hooks_learnt = learnt;
                    self.save_pins();
                }
                for bar in self.bars.iter_mut() {
                    bar.set(self.chosen)?;
                }
            }
            Some(Dropped::Part(order, cuts)) if (order, cuts) != (self.chosen.order, self.chosen.cuts()) || held.is_some_and(|part| self.chosen.hooked(part).is_some()) => {
                if let Some(part) = held {
                    self.chosen.hook(part, None, None);
                }
                self.chosen.set_order(order, cuts);
                self.save("the settings", |dir| self.chosen.save(dir));
                for bar in self.bars.iter_mut() {
                    bar.set(self.chosen)?;
                }
            }
            Some(Dropped::Start(side)) if side != self.chosen.start_side => {
                self.chosen.start_side = side;
                self.save("the settings", |dir| self.chosen.save(dir));
                for bar in self.bars.iter_mut() {
                    bar.set(self.chosen)?;
                }
            }
            Some(Dropped::Part(..) | Dropped::Start(_)) => {}
        }
        unsafe { _ = ReleaseCapture() };
        Ok(true)
    }

    /// That hooked part, which bar `i` has, was pulled off its edge, and is in the hand on the bar it is of. (It is that one that is seen while it is by its edge.)
    fn unhook(&mut self, i: usize, part: Part, at: (f32, f32)) -> Result<bool> {
        let Some(j) = self.bars.iter().position(|bar| !bar.is_tab() && bar.beside_bar(&self.bars[i])) else { return Ok(false) };
        let from = self.bars[i].tab_at(part);
        self.bars[j].told_near(self.bars[i].spots_of());
        if !self.bars[j].takes(self.painter, part, from, at)? {
            return Ok(false);
        }
        self.bars[i].is_given()?;
        self.bars[j].screen.keep_over();
        unsafe { _ = SetCapture(self.bars[j].screen.input()) };
        if !self.trial {
            self.bars[j].hears_esc(pull::Esc::take());
        }
        Ok(true)
    }
}

/// Something happened on bar `i`. True: it was a drag's, and nobody else is to hear of it.
pub fn point(e: &Event, i: usize, room: &mut Room) -> Result<bool> {
    if folders::point(e, i, room)? {
        return Ok(true);
    }
    match *e {
        Event::Press(_, x, y) => room.bars[i].grasp(x, y),
        // (In a trial the clicks are posted: Windows knows of no button down.)
        Event::Move(..) if unsafe { GetKeyState(0x01 /* the left button */) } >= 0 && !room.trial => _ = room.drop(i)?,
        Event::Move(h, x, y) => {
            // (What is hooked by itself isn't dragged along its edge, but off it: where it goes is chosen as for any that leaves the bar.)
            if room.bars[i].is_tab() {
                return room.bars[i].pulled((x, y)).map_or(Ok(false), |part| room.unhook(i, part, (x, y)));
            }
            let before = room.bars[i].carrying();
            let passed = room.bars[i].haul_to(room.painter, (x, y))?;
            if room.bars[i].carrying() && !before {
                // The pointer is ours until the button comes up, wherever it goes.
                unsafe { _ = SetCapture(h) };
                if room.bars[i].returns() && !room.trial {
                    room.bars[i].hears_esc(pull::Esc::take());
                }
                if room.bars[i].peeked().is_some() {
                    room.bars[i].peek(room.engine, room.painter, None, &[])?;
                }
            }
            if let Some((from, to)) = passed {
                room.shift(i, from, to)?;
            }
            room.bars[i].zones(room.painter)?;
        }
        Event::Click(_, x, y) => {
            if !room.drop(i)? {
                return Ok(false);
            }
            room.bars[i].press(None)?;
            if room.bars[i].beneath(x, y).is_none() {
                // Windows doesn't say that the pointer left while it was ours.
                room.bars[i].point(None)?;
            }
            return Ok(true);
        }
        // A pill goes back at Esc, and Start's tile; and if something takes the pointer from us, for we won't hear the button come up.
        Event::Key(_, ESC) if room.bars[i].returns() => {
            room.bars[i].hand_back()?;
            return Ok(true);
        }
        Event::Lost(_) if room.bars[i].returns() && !room.trial => {
            room.bars[i].hand_back()?;
            room.bars[i].let_go()?;
            room.bars[i].point(None)?;
            return Ok(true);
        }
        Event::Out(_) | Event::Menu(..) => return Ok(room.bars[i].carrying()),
        _ => {}
    }
    Ok(false)
}

/// Esc, asked of Windows while what goes back at it is in the hand: told as if the bar it is on had heard it.
pub fn escape(bars: &[Bar]) {
    if let Some(bar) = bars.iter().find(|bar| bar.returns()) {
        EVENTS.with_borrow_mut(|events| events.push(Event::Key(bar.screen.input(), ESC)));
    }
}

/// Where things are on the first bar, for `pretend`: its parts and its apps (see `Bar::places`), and in its
/// menu the item that locks it.
#[derive(Clone)]
struct Places {
    things: Vec<(Option<Part>, f32, f32)>,
    item: Option<(f32, f32)>,
    /// Of what opens a panel (`PANELS`), where it is clicked.
    panels: [Option<(f32, f32)>; PANELS.len()],
}

impl Places {
    fn part(&self, part: Part) -> Option<(f32, f32)> {
        self.things.iter().find(|t| t.0 == Some(part)).map(|t| (t.1, t.2))
    }

    fn apps(&self) -> Vec<(f32, f32)> {
        self.things.iter().filter(|t| t.0.is_none()).map(|t| (t.1, t.2)).collect()
    }
}

const PANELS: [(Hit, &str); 7] = [(Hit::Pill, "pill"), (Hit::System, "quick"), (Hit::Clock, "clock"), (Hit::Widget(Widget::Load), "load"), (Hit::Widget(Widget::Devices), "devices"), (Hit::Widget(Widget::Ai), "ai"), (Hit::Start, "start")];

static PLACES: Mutex<Places> = Mutex::new(Places { things: Vec::new(), item: None, panels: [None; PANELS.len()] });

/// `pretend` asked where things are.
pub fn tell(bar: &Bar) {
    let item = bar.acts().into_iter().find(|a| a.0 == Act::Lock).map(|(_, s)| (s.x + s.w / 2.0, s.y + s.h / 2.0));
    *PLACES.lock().unwrap() = Places { things: bar.places(), item, panels: PANELS.map(|(on, _)| bar.point_of(on)) };
}

/// Where the first bar's apps are now, for a trial's thread.
pub fn places() -> Vec<(f32, f32)> {
    post(WM_PLACES);
    std::thread::sleep(Duration::from_millis(60));
    PLACES.lock().unwrap().apps()
}

/// Things dragged along `bar` (each step is said on stderr, with the order after it and how much was painted), by
/// messages to its own window and nothing of the real pointer's: apps, one that isn't pinned among the pins; a press that hardly
/// moves, of an app and of a pill; two pills dragged, one more put back by Esc halfway; and one that stays where it is with the bar
/// locked from its menu, which is unlocked after.
pub fn pretend(bar: HWND) {
    let bar = bar.0 as isize;
    lumbak_core::aside::spawn(move || {
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let send = move |message, what: usize, (x, y): (f32, f32)| {
            let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
            unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), at) };
        };
        let places = || {
            post(WM_PLACES);
            wait(60);
            PLACES.lock().unwrap().clone()
        };
        // As a hand does it: slow, fast, slow. The button stays down.
        let drag = |from: (f32, f32), to: (f32, f32)| {
            send(WM_LBUTTONDOWN, 1, from);
            wait(80);
            for k in 1..=40 {
                let t = k as f32 / 40.0;
                let t = t * t * (3.0 - 2.0 * t);
                send(WM_MOUSEMOVE, 1, (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t));
                wait(12);
            }
            wait(500);
        };
        let painted = || PAINTS.load(Relaxed);
        let say = |what: &str, before: u32| {
            let after = painted() - before;
            eprintln!("step {what}: painted {after}; {:?}", places().things.iter().filter_map(|t| t.0).collect::<Vec<_>>());
        };
        let menu = |pause| {
            send(WM_RBUTTONUP, 0, places().part(Part::Clock).unwrap_or_default());
            wait(pause);
            if let Some(at) = places().item {
                send(WM_LBUTTONDOWN, 1, at);
                send(WM_LBUTTONUP, 0, at);
            }
            wait(900);
        };
        wait(3500); // the load's pill has come

        for (what, from, to) in [("the first app goes to the third place", 0, 2), ("the last one goes among the pins", usize::MAX, 1)] {
            let (apps, before) = (places().apps(), painted());
            let (Some(&a), Some(&b)) = (apps.get(from.min(apps.len().saturating_sub(1))), apps.get(to)) else { continue };
            drag(a, b);
            send(WM_LBUTTONUP, 0, b);
            wait(700);
            say(what, before);
        }
        for (x, y) in [places().apps().first().copied(), places().part(Part::Load)].into_iter().flatten() {
            let before = painted();
            send(WM_LBUTTONDOWN, 1, (x, y));
            send(WM_MOUSEMOVE, 1, (x + 3.0, y));
            send(WM_LBUTTONUP, 0, (x + 3.0, y));
            wait(900);
            say("a press that hardly moves", before);
        }
        send(WM_KEYDOWN, ESC, (0.0, 0.0)); // (that was a click on the load's pill)
        wait(700);
        let far = |part: Part, over: Part, up: bool| {
            let (now, before) = (places(), painted());
            let (Some(a), Some(b)) = (now.part(part), now.part(over)) else { return };
            drag(a, b);
            if up {
                send(WM_LBUTTONUP, 0, b);
                wait(800);
                say(&format!("{part:?} dragged over {over:?}"), before);
            } else {
                send(WM_KEYDOWN, ESC, (0.0, 0.0));
                wait(500);
                send(WM_LBUTTONUP, 0, b);
                wait(800);
                say(&format!("{part:?} over {over:?}, and Esc"), before);
            }
        };
        far(Part::Clock, Part::Load, true);
        far(Part::Status, Part::Load, true);
        far(Part::Pill, Part::Status, false);
        menu(700);
        far(Part::Clock, Part::Status, true);
        menu(700);
        say("locked, and unlocked, from the menu", painted());
    });
}

/// `--fake-panels`: each panel of the first bar is opened by a click and shut by Esc, twice; and then six clicks fast, with no time to
/// get there. The second time on, made-up notifications come and go meanwhile. After it, the Start menu in some of its ready-made
/// arrangements, and what is typed in its search. When each went goes to stderr (`pace`, as `fake_switch` says it), to be set beside the
/// frames the screen had.
pub fn pace(bar: HWND, times: usize) {
    let bar = bar.0 as isize;
    lumbak_core::aside::spawn(move || {
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f64() * 1e3 % 1e8);
        let send = |message, what: usize, (x, y): (f32, f32)| {
            let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
            unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), at) };
        };
        let click = |at| {
            send(WM_LBUTTONDOWN, 1, at);
            send(WM_LBUTTONUP, 0, at);
        };
        let shut = || send(WM_KEYDOWN, ESC, (0.0, 0.0));
        // (What the program does as it starts is not of this.)
        wait(4000);
        // (`0`: from one to the next with no rest, and never shut, for as long as the trial lasts; the pointer goes there first.)
        for n in (0..PANELS.len() - 1).cycle().take_while(|_| times == 0) {
            post(WM_PLACES);
            wait(30);
            let Some(at) = PLACES.lock().unwrap().panels[n] else { continue };
            (0..4).for_each(|k| send(WM_MOUSEMOVE, 0, (at.0 - 6.0 + 2.0 * k as f32, at.1)));
            click(at);
            wait(20 + (now() as u64 * 37) % 260);
        }
        let notes = Arc::new(AtomicBool::new(false));
        if times > 1 {
            let on = notes.clone();
            lumbak_core::aside::spawn(move || {
                for n in 0u32.. {
                    std::thread::sleep(Duration::from_millis(700));
                    if on.load(Relaxed) {
                        let all: Vec<_> = (0..n % 4).map(|k| crate::trial::pill::note(1000 + n / 4 * 4 + k, "", "Made-up app", "Somebody made up", "A made-up message, long enough to need a second line on the card it is on", Extra::default())).collect();
                        crate::trial::pill::hold(&all);
                    }
                }
            });
        }
        for (round, n, (_, name)) in (0..times).flat_map(|r| PANELS.iter().enumerate().map(move |(n, p)| (r, n, p))) {
            notes.store(round > 0, Relaxed);
            let name = &if round > 0 { format!("{name}+n") } else { name.to_string() };
            let find = || {
                post(WM_PLACES);
                wait(60);
                PLACES.lock().unwrap().panels[n]
            };
            for _ in 0..2 {
                let Some(at) = find() else { continue };
                let from = now();
                click(at);
                wait(650);
                eprintln!("pace {name}-open {from:.1} {:.1}", now());
                let from = now();
                shut();
                wait(550);
                eprintln!("pace {name}-away {from:.1} {:.1}", now());
            }
            let Some(at) = find() else { continue };
            let from = now();
            for _ in 0..3 {
                click(at);
                wait(130);
                shut();
                wait(130);
            }
            wait(400);
            eprintln!("pace {name}-fast {from:.1} {:.1}", now());
        }
        notes.store(false, Relaxed);
        crate::trial::pill::hold(&[]);
        wait(1500);
        // (0 is the menu with no blocks.)
        for style in [0, 1, 3, 9, 17, 19, 20] {
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_PLAY_STYLE, WPARAM(style), LPARAM(0)) };
            wait(400);
            post(WM_PLACES);
            wait(60);
            let Some(at) = PLACES.lock().unwrap().panels[PANELS.len() - 1] else { continue };
            let from = now();
            click(at);
            wait(700);
            eprintln!("pace style{style}-open {from:.1} {:.1}", now());
            let from = now();
            for unit in "edit".encode_utf16() {
                send(WM_CHAR, unit.into(), (0.0, 0.0));
                wait(110);
            }
            wait(400);
            for _ in 0..4 {
                send(WM_KEYDOWN, 0x08, (0.0, 0.0));
                send(WM_CHAR, 0x08, (0.0, 0.0));
                wait(110);
            }
            wait(300);
            eprintln!("pace style{style}-type {from:.1} {:.1}", now());
            let from = now();
            shut();
            wait(300);
            shut();
            wait(400);
            eprintln!("pace style{style}-away {from:.1} {:.1}", now());
        }
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a bar with only its monitor's windows the places are not those of all the apps.
    #[test]
    fn an_app_dragged_on_one_bar_goes_past_the_same_ones_on_all() {
        let named = |names: &str| names.chars().map(|c| wins::Button { app: c.to_string(), windows: Vec::new(), recent: 0 }).collect::<Vec<_>>();
        let order = |from, to| {
            let mut apps = Apps { list: named("axyb"), each: vec![named("xy"), named("ab")], ..Apps::default() };
            apps.shift(1, from, to);
            apps.list.iter().map(|b| b.app.as_str()).collect::<String>()
        };
        assert_eq!([order(0, 1), order(1, 0)], ["xyba", "baxy"]);
    }

    /// The Dock ends in the recycle bin, once: with one pinned among the apps, or without.
    #[test]
    fn the_bin_is_the_last_of_the_dock_and_only_one() {
        let bin = lumbak_platform::bin::KEY;
        let named = |app: &str| wins::Button { app: app.into(), windows: Vec::new(), recent: 0 };
        for list in [vec![named("a"), named("b")], vec![named("a"), named(bin), named("b")]] {
            let mut apps = Apps { list, bin: true, ..Apps::default() };
            apps.share(&State::default());
            apps.share(&State::default());
            assert_eq!(apps.list.iter().map(|b| b.app.as_str()).collect::<Vec<_>>(), ["a", "b", bin]);
        }
    }

    /// What opens on a bar has the keyboard while it is open: the app that had it keeps its mark, and a click brings it.
    #[test]
    fn the_app_in_front_stays_so_while_something_of_the_bars_is_open() {
        let window = wins::Win { hwnd: 7, app: "a".into(), title: String::new(), minimized: false };
        let app = wins::Button { app: "a".into(), windows: vec![window], recent: 7 };
        let mut apps = Apps { bars: vec![100], ..Apps::default() };
        apps.fronted(7);
        assert!(matches!(apps.click(&app), Click::Away(7)));
        apps.fronted(100);
        assert_eq!(apps.front, 7);
        assert!(matches!(apps.click(&app), Click::Bring(7)));
        apps.fronted(8);
        assert_eq!(apps.front, 8);
    }
}
