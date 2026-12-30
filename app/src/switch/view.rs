//! The task view (Win+Tab, `win_tab`): every window at once, each on its own monitor, and it stays until something is
//! chosen or it is put away. Where each goes is `lumbak_core::task_view`; what is searched and chosen,
//! `lumbak_core::choose`, as in the switcher this shares its pieces with.
//!
//! What stays travels: a window's live picture starts right over the window and flies to its cell ([`Flight`]), and home
//! again. The real windows stay where they are, under a picture of the desktop, a little darker.
//!
//! On the pointer's monitor there are besides, each on its own glass, what is searched, on top, and the desktops, at the foot (`strip`).
//!
//! The turn it opens in only makes the pictures and sends them off; titles and icons, then the strip and what is in it, come some ms later,
//! and once all stands still the big pictures they left with are dropped. At rest nothing of ours runs, and closed there is
//! nothing of it.
//!
//! It has the keyboard, as the Start menu has: the input window of the pointer's monitor. The hook only takes Win+Tab.
mod strip;

use super::*;
use lumbak_compose::{Flight, Mini, Shade, Swing};
use lumbak_core::edge::Edge;
use lumbak_core::task_view::{self as plan, Errand, Id, Seat as Place, Step};
use lumbak_platform::desks::{self, Desks, Found, Key};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, TryRecvError};
use strip::{Chip, Little, Strip};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL, VK_LBUTTON, VK_MENU, VK_SHIFT};

/// How the pictures travel: seen to be there in some 130 ms. It is asked for many times a day.
const TRAVEL: (f32, f32) = (0.94, 0.036);
/// A window in the hand, after the pointer.
const HELD: (f32, f32) = (1.0, 0.026);
/// How far the pointer goes with the button down before it takes the window, logical px; and how wide the window is then, for a desktop's small screen.
const PULL: f32 = 6.0;
const IN_HAND: f32 = 1.7;
/// ms it has to go into a card, before Windows is asked to take it: hidden, there is no picture of it.
const LANDS: u32 = 190;
/// And the mark, from one to another.
const STEP: (f32, f32) = (0.92, 0.028);
/// ms from its opening to the titles, and from these to where all stands still.
const DRESS: u32 = 60;
const REST: u32 = 380;
/// From one of the pictures made for the size it has there to the next. Each takes Windows some ms: all at once they cost the way its frames.
const NEXT: u32 = 12;
/// ms the pictures have to be seen to arrive before anything of glass comes, which costs a blur at each frame that something passes behind
/// it; and to stand still before any is made for its size.
const LANDED: Duration = Duration::from_millis(if cfg!(test) { 0 } else { 140 });
const FLIES: Duration = Duration::from_millis(if cfg!(test) { 0 } else { 200 });
/// ms the pictures have to get home; what is behind them starts to clear when they are nearly there.
const HOME: u32 = 190;
const CLEAR: u32 = 70;
/// ms between a look and the next at whether Windows has done with the desktops what was asked; the most that is waited for; and how long a
/// desktop just made is seen come before it is gone to.
const ASKING: u32 = 30;
const PATIENCE: Duration = Duration::from_millis(1500);
const SEEN: u32 = 380;
/// Where there is no picture of the desktop; and what darkens the one there is: enough for the windows to stand out, and no more.
const FLOOR: Color = Color { A: 255, R: 30, G: 33, B: 43 };
const SHADE: Color = Color { A: 112, R: 6, G: 8, B: 14 };
/// Behind an icon where there should be a picture.
const PLATE: Color = Color { A: 255, R: 40, G: 44, B: 56 };
/// How much of the accent there is on the one chosen: more than in a panel, for it is on a picture.
const CHOSEN: u8 = 120;
/// In macOS' look, the line around the one chosen, and from its picture to it.
const RING: f32 = 4.0;
const OUT: f32 = 6.0;
const CLEAR_ALL: Color = Color { A: 0, R: 0, G: 0, B: 0 };
/// A window's own corners, logical px.
const OWN: f32 = 8.0;
/// A window's name: its icon, how high what it is on is, and what there is at each end and between the two.
const ICON: f32 = 18.0;
const TAG: f32 = 32.0;
const ENDS: f32 = 12.0;
const BETWEEN: f32 = 8.0;
/// How dark that is at least: it is read over any wallpaper.
const INK: u8 = 214;
/// A window's X: the box it is in, and from that to its picture's corner.
const BADGE: f32 = 28.0;
const IN: f32 = 8.0;
/// The shadow a picture throws, and how dark.
const REACH: f32 = 22.0;
const DARK: f32 = 0.42;
/// What is searched: how big, and from the top of what there is to it, and from it to the windows.
const SEARCH: (f32, f32) = (340.0, 38.0);
const ABOVE: f32 = 20.0;
/// From the windows to the desktops.
const UNDER: f32 = 14.0;
/// A window with no picture is no wider than so many times its height: there is only an icon in it.
const BLANK: f32 = 1.2;
/// What says that there is nothing: how much around its words.
const SAID: (f32, f32) = (36.0, 28.0);

/// What takes a click.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Window(isize),
    /// Its X.
    Cross(isize),
    Chip(Chip),
    /// A glass, where nothing is.
    Glass,
    Nothing,
}

/// One monitor's. (In the order it goes.)
struct Table {
    /// It is as macOS has it: the desktops on top, names only under the pointer, and a line around the window that is there.
    mac: bool,
    /// Its bar, by its window; and the monitor's corner on the desktop.
    on: HWND,
    corner: (f32, f32),
    /// What the bar leaves.
    free: Shape,
    /// Over what is left free of that for the windows, and under it.
    head: f32,
    foot: f32,
    mark: Plate,
    cross: Surface,
    /// What each of its pictures throws.
    shadow: Shade,
    /// From the bottom: the floor, the desktop with its shade, the titles, the pictures, and what is over them.
    floor: Plate,
    wall: Option<Wall>,
    shade: Plate,
    words: Surface,
    faces: Surface,
    _top: Surface,
    _stage: Surface,
}

/// What is typed, on a glass of its own.
struct Search {
    field: Field,
    glass: Glass,
}

/// That there is nothing to choose, on another.
struct Said {
    what: &'static str,
    _page: Surface,
    glass: Glass,
}

struct Window {
    window: isize,
    /// Its table.
    on: usize,
    /// Where it is on its monitor.
    home: Shape,
    minimized: bool,
    /// None: the search leaves it out.
    place: Option<Place>,
    face: Option<Flight>,
    /// Its picture is made for the size it has there.
    fine: bool,
    label: Option<Label>,
}

/// A window's icon and title and, if Windows has no picture of it, its big icon on a plate. All of it counts from the middle of its cell, at the
/// top of its name, and that is what travels: it is always right under its picture, that goes on the same springs.
struct Label {
    words: Surface,
    plate: Option<(Plate, Surface)>,
    title: String,
    way: Flight,
    _corner: Surface,
}

/// A window in the user's hand, on its way to another desktop.
struct Hand {
    window: isize,
    /// Where the pointer has it, in parts of its picture.
    grip: (f32, f32),
    goes: Goes,
}

enum Goes {
    /// Where the pointer goes.
    Held,
    /// Into the card of that desktop, or of a new one; and then there: what will say whether it went.
    Lands(Option<Id>),
    To(Option<Id>, Option<Receiver<bool>>),
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Only the pictures are there; then the rest; then nothing moves.
    Coming,
    Dressed,
    Still,
    Going,
}

struct Open {
    list: List,
    windows: Vec<Window>,
    tables: Vec<Table>,
    /// The pointer's monitor when it came, by its table: it has the rest.
    main: usize,
    strip: Option<Strip>,
    search: Option<Search>,
    none: Option<Said>,
    /// Dialogs and the like, which have no place in it: they fade where they are.
    loose: Vec<Flight>,
    phase: Phase,
    /// Every picture is, and only the time they take to come is waited for.
    fine: bool,
    /// When they were last told to go somewhere.
    sent: Instant,
    /// The window that was in front, if it is one of these.
    front: Option<isize>,
    /// Ours that has the keyboard, and who had it.
    keyboard: Option<(HWND, HWND)>,
    /// The desktops there were when it came. (Then the strip has them.)
    desks: Desks,
    /// What is being done with them: what was typed last for it, and when. And whether one that is new is about to be gone to.
    errand: Option<(Errand, Option<Step>, Instant)>,
    lands: bool,
    /// It leaves to another desktop: it doesn't come back from there.
    gone: bool,
    /// Where the pointer was when it came: it chooses nothing until it moves.
    still: Option<(f32, f32)>,
    /// It is on a bar, which hears of it.
    on_bar: bool,
    /// What the button went down on, and where on the desktop.
    pressed: Option<(Spot, (f32, f32))>,
    hand: Option<Hand>,
}

pub struct TaskView {
    open: Option<Open>,
    /// The next of its phases; 0 with nothing to wait for.
    pub timer: usize,
    /// Nothing is brought nor closed, no key is typed and the keyboard is left alone: it is said on stderr. And only this
    /// program's windows are shown.
    trial: bool,
    timing: bool,
    door: Door,
}

/// What is asked of Windows about the desktops; in a trial and in the tests, of ones made up.
pub struct Door {
    pub desks: fn() -> Desks,
    pub look: fn(&Desks, isize, u32) -> Option<Receiver<Found>>,
    pub press: fn(Key),
    pub carry: fn(isize, Option<Id>) -> Option<Receiver<bool>>,
    pub windows: fn() -> Vec<Win>,
}

const WINDOWS: Door = Door { desks: desks::read, look: desks::look, press: desks::press, carry: desks::carry, windows: || wins::list_windows(&mut HashMap::new()).windows };

// What is live; or in the tests something painted: their windows are never shown and have no pictures, and they have nothing to do with the
// desktop there is.

#[cfg(test)]
use tests::Painted as Wall;
#[cfg(not(test))]
use lumbak_compose::Wall;

fn live(window: isize, home: Shape, kit: &Kit) -> Result<Flight> {
    #[cfg(test)]
    return tests::drawn(window, home, kit);
    #[cfg(not(test))]
    Flight::window(kit.engine, &kit.bar.screen, window, home)
}

fn wall(kit: &Kit) -> Option<Wall> {
    #[cfg(test)]
    return tests::Painted::new(kit.painter, kit.bar.screen.size());
    #[cfg(not(test))]
    Wall::new(kit.engine, &kit.bar.screen).ok()
}

/// The wallpaper in small. (What it gives is to be kept.)
fn small_wall(mini: &Mini, kit: &Kit) -> Result<Option<Surface>> {
    #[cfg(test)]
    return tests::small_wall(mini, kit);
    #[cfg(not(test))]
    {
        _ = mini.wall(&kit.bar.screen); // (with none to be had, the ground stays)
        Ok(None)
    }
}

/// A window in small, in the same way.
fn small_window(mini: &Mini, window: isize, at: Shape, kit: &Kit) -> Result<Option<Surface>> {
    #[cfg(test)]
    return tests::small_window(mini, window, at, kit);
    #[cfg(not(test))]
    {
        _ = mini.window(window, at); // (nor one of a window that has none: its icon stays)
        _ = kit;
        Ok(None)
    }
}

/// A glass of lumbak's that comes to be at `at`.
fn pane(at: Shape, kit: &Kit) -> Result<Glass> {
    let mut glass = Glass::new(kit.engine, &kit.bar.screen, small(at), PANE)?;
    glass.edge = Edge::Bottom;
    glass.look(&kit.bar.screen, kit.bar.look)?;
    glass.appear()?;
    glass.go(at)?;
    Ok(glass)
}

/// Such a one goes, or comes back from where it was going.
fn show(glass: &Glass, on: bool, kit: &Kit) -> Result<()> {
    if on {
        glass.fade(1.0)?;
        glass.look(&kit.bar.screen, kit.bar.look)
    } else {
        glass.fade(0.0)
    }
}

/// An X in a dark circle, `side` px across; not seen yet.
fn badge(side: f32, kit: &Kit) -> Result<Surface> {
    let (cross, sign, line) = (Surface::new(kit.painter, side as u32, side as u32)?, Text::glyphs(kit.painter, (side * 0.4).round(), WHITE)?, kit.px(1.0));
    let (w, h) = sign.measure("\u{E711}")?;
    cross.paint(|dc| {
        fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 }, Color { A: 90, ..WHITE })?;
        fill(dc, Shape { x: line, y: line, w: side - 2.0 * line, h: side - 2.0 * line, r: side / 2.0 - line }, Color { A: 255, ..FLOOR })?;
        sign.draw(dc, "\u{E711}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
    })?;
    cross.visual().SetOpacity(0.0)?;
    Ok(cross)
}

impl TaskView {
    pub fn new(trial: bool, timing: bool) -> Self {
        TaskView { open: None, timer: 0, trial, timing, door: if trial { crate::fake_task_view::DOOR } else { WINDOWS } }
    }

    /// It is there, and not on its way out.
    pub fn shows(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.phase != Phase::Going)
    }

    fn wait(&mut self, ms: u32) {
        unsafe {
            if self.timer != 0 {
                _ = KillTimer(None, self.timer);
            }
            self.timer = if ms == 0 { 0 } else { SetTimer(None, 0, ms, None) };
        }
    }

    /// Win+Tab: it comes, or it goes; and one that is going comes back from where it is.
    pub fn turn(&mut self, windows: impl FnOnce() -> Vec<Win>, room: &mut Room) -> Result<()> {
        if self.shows() {
            return self.close(room);
        }
        if self.open.as_ref().is_some_and(|open| open.gone) {
            self.end(room)?;
        }
        match &mut self.open {
            Some(open) => {
                (open.phase, open.fine) = (Phase::Dressed, false);
                open.lend(true, room)?;
                open.behind(true)?;
                open.besides(true, room)?;
                open.settled(room)?;
            }
            None => {
                let mut windows = windows();
                // (In a trial they are of a thread that sleeps, and it answers late.)
                let started = Instant::now();
                if self.trial {
                    windows.retain(|w| wins::ours(w.hwnd));
                }
                let Some(open) = Open::new(windows, (self.door.desks)(), self.trial, room)? else { return Ok(()) };
                if self.timing {
                    eprintln!("task view {:.1} ms: {} windows, {} of them pictures, on {} monitors", started.elapsed().as_secs_f64() * 1e3, open.windows.len(), open.windows.iter().filter(|w| w.face.is_some()).count(), open.tables.len());
                }
                self.open = Some(open);
            }
        }
        if let Some(open) = self.open.as_mut().filter(|_| !self.trial) {
            open.listen();
        }
        self.wait(if self.open.as_ref().is_some_and(|o| o.phase == Phase::Coming) { DRESS } else { NEXT });
        room.icons.fetch(crate::icons_came);
        Ok(())
    }

    /// Its timer rang.
    pub fn tick(&mut self, room: &mut Room) -> Result<()> {
        self.wait(0);
        let Some(open) = &mut self.open else { return Ok(()) };
        if open.errand.is_some() {
            return self.run(room);
        }
        if let Some(Hand { window, goes: goes @ Goes::Lands(_), .. }) = &mut open.hand {
            let to = if let Goes::Lands(to) = goes { *to } else { None };
            *goes = Goes::To(to, (self.door.carry)(*window, to));
            self.wait(ASKING);
            return Ok(());
        }
        if let Some(Hand { window, goes: Goes::To(to, told), .. }) = &open.hand {
            let went = told.as_ref().map_or(Err(TryRecvError::Disconnected), Receiver::try_recv);
            if went == Err(TryRecvError::Empty) {
                self.wait(ASKING);
                return Ok(());
            }
            let (window, to) = (*window, *to);
            return self.went(window, to, went == Ok(true), room);
        }
        if std::mem::take(&mut open.lands) {
            open.depart(room)?;
            self.wait(HOME);
            return Ok(());
        }
        match open.phase {
            Phase::Coming => {
                let started = Instant::now();
                open.dress(room)?;
                if self.timing {
                    eprintln!("task view's titles {:.1} ms", started.elapsed().as_secs_f64() * 1e3);
                }
                self.wait(NEXT);
            }
            Phase::Dressed if !open.fine => {
                let (started, was) = (Instant::now(), open.strip.is_some());
                let wait = open.finer(&self.door, room)?;
                if self.timing && !was {
                    eprintln!("task view's desktops {:.1} ms", started.elapsed().as_secs_f64() * 1e3);
                }
                self.wait(wait.unwrap_or(REST));
            }
            Phase::Dressed => {
                open.phase = Phase::Still;
                open.windows.iter().filter_map(|w| w.face.as_ref()).for_each(Flight::rest);
                open.loose.clear();
            }
            Phase::Still => {}
            Phase::Going => self.end(room)?,
        }
        Ok(())
    }

    /// The pictures are over their windows: they go too, and nothing is left.
    fn end(&mut self, room: &mut Room) -> Result<()> {
        self.wait(0);
        let Some(open) = self.open.take() else { return Ok(()) };
        // (Whoever was brought didn't take it, or nobody was. But a panel of the bar may have it now, as the Start menu.)
        if !room.bars.iter().any(|bar| bar.opened().is_some()) {
            open.give_back();
        }
        open.lend(false, room)?;
        open.windows.iter().filter_map(|w| w.face.as_ref()).try_for_each(|face| face.show(None, 0.0, 90))?;
        if let Some(bar) = room.bars.first_mut() {
            bar.bin(open);
        }
        Ok(())
    }

    /// Put it away: whoever had the keyboard has it.
    pub fn close(&mut self, room: &mut Room) -> Result<()> {
        let Some(open) = self.open.as_mut().filter(|o| o.phase != Phase::Going) else { return Ok(()) };
        open.leave(None, room)?;
        open.give_back();
        self.wait(HOME);
        Ok(())
    }

    /// The same at once: the monitors are others.
    pub fn cut(&mut self, room: &mut Room) -> Result<()> {
        self.close(room)?;
        self.end(room)
    }

    /// The open windows changed. One that closed leaves it, one that opened comes into it, and the rest make room.
    pub fn heard(&mut self, apps: &[Button], room: &mut Room) -> Result<()> {
        // (While something is done with the desktops they are now of one and now of another.)
        let Some(open) = self.open.as_mut().filter(|o| o.phase != Phase::Going && !o.busy()) else { return Ok(()) };
        let all = apps.iter().flat_map(|b| b.windows.iter().cloned()).filter(|w| !self.trial || wins::ours(w.hwnd)).collect();
        if !open.has(all, room)? {
            return Ok(());
        }
        open.put_down(room)?;
        self.changed(room)
    }

    /// Others show, or in other places.
    fn changed(&mut self, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        open.settled(room)?;
        (open.phase, open.fine) = (Phase::Dressed, false);
        self.wait(NEXT);
        Ok(())
    }

    /// An icon came that wasn't there when it was painted.
    pub fn refresh(&self, room: &mut Room) -> Result<()> {
        let Some(open) = &self.open else { return Ok(()) };
        for w in &open.windows {
            let (Some(label), Some(card), Some(mut kit)) = (&w.label, open.list.card(w.window), room.on(open.tables[w.on].on)) else { continue };
            title(&label.words, card, &mut kit)?;
            if let Some((_, icon)) = &label.plate {
                big(icon, card, &mut kit)?;
            }
        }
        match (&open.strip, room.on(open.tables[open.main].on)) {
            (Some(strip), Some(mut kit)) => strip.refresh(&mut kit),
            _ => Ok(()),
        }
    }

    /// What a key asks of it, open.
    pub fn ask(&mut self, ask: Ask, room: &mut Room) -> Result<()> {
        let Some(open) = self.open.as_mut().filter(|o| o.phase != Phase::Going) else { return Ok(()) };
        if open.busy() && ask != Ask::Cancel {
            return Ok(());
        }
        if open.hand.as_ref().is_some_and(|hand| matches!(hand.goes, Goes::Held)) {
            // Esc puts it back, and nothing else is heard.
            return if ask == Ask::Cancel { self.let_go(None, room) } else { Ok(()) };
        }
        let way = match ask {
            Ask::Next | Ask::Back => {
                open.list.step(if ask == Ask::Next { 1 } else { -1 });
                return open.mark(STEP, room);
            }
            Ask::Type(_) | Ask::Erase => {
                if ask == Ask::Erase && open.list.typed().is_empty() {
                    return Ok(());
                }
                open.list.name(|card| wins::name(&card.app, Some(card.window)));
                open.list.write(if let Ask::Type(c) = ask { Some(c) } else { None });
                return self.changed(room);
            }
            Ask::Pick => return self.pick(room),
            Ask::Cancel | Ask::Lost => return self.close(room),
            Ask::Close => {
                if let Some(window) = open.list.chosen().map(|card| card.window) {
                    self.shut(window);
                }
                return Ok(());
            }
            Ask::Left => (-1, 0),
            Ask::Right => (1, 0),
            Ask::Up => (0, -1),
            Ask::Down => (0, 1),
        };
        // On the desktop, for they go from a monitor to the next. Past the end of its row it goes on with the next.
        match switch::toward(&open.cells(), open.list.at(), way) {
            Some(to) => open.list.choose(to),
            None => open.list.step(way.0 + way.1),
        }
        open.mark(STEP, room)
    }

    /// The window is asked to close, as its own X would. It leaves when Windows says that it went.
    fn shut(&self, window: isize) {
        if self.trial { eprintln!("would close: window {window:#x}") } else { wins::close_window(window) }
    }

    /// It goes, and the window chosen comes to the front.
    fn pick(&mut self, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        let Some(window) = open.list.chosen().map(|card| card.window) else { return Ok(()) };
        // (It first: while Windows switches, what is asked of the compositor waits.)
        open.leave(Some(window), room)?;
        if self.trial {
            eprintln!("would bring: window {window:#x}, number {} in the list", open.list.at());
        } else if open.front == Some(window) {
            open.give_back(); // with whatever dialog of its had it
        } else {
            wins::activate(window);
        }
        self.wait(HOME);
        Ok(())
    }

    /// A desktop's card was clicked, or its X: Windows' own keys do it.
    fn desk(&mut self, chip: Chip, room: &mut Room) -> Result<()> {
        let Some((open, desks)) = self.open.as_mut().and_then(|open| { let desks = open.strip.as_ref()?.desks().clone(); Some((open, desks)) }) else { return Ok(()) };
        let errand = match chip {
            Chip::Desk(n) if n == desks.now => return self.close(room),
            Chip::Desk(n) => {
                if let Some(strip) = &open.strip {
                    strip.go(n)?;
                }
                open.depart(room)?;
                (self.door.press)(Key::Go(n as i32 - desks.now as i32));
                self.wait(HOME);
                return Ok(());
            }
            Chip::New => Errand::New(desks.all.len()),
            Chip::Close(n) => Errand::Close { gone: desks.all[n].id, home: desks.all[desks.now].id },
        };
        open.errand = Some((errand, None, Instant::now()));
        self.run(room)
    }

    /// The button came up with a window in the hand: over that card, or elsewhere. It goes there, or back to its place.
    fn let_go(&mut self, chip: Option<Chip>, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        let into = open.aimed(chip).and_then(|chip| Some((chip, open.strip.as_ref()?.desks().clone())));
        let (Some((chip, desks)), Some(hand)) = (into, &mut open.hand) else {
            open.put_down(room)?;
            return self.changed(room);
        };
        let to = if let Chip::Desk(n) = chip { Some(desks.all[n].id) } else { None };
        let window = hand.window;
        hand.goes = Goes::Lands(to);
        open.drop_into(chip)?;
        if let Some(to) = to {
            open.hands(window, to, room)?;
        }
        unsafe { _ = ReleaseCapture() };
        self.wait(LANDS);
        Ok(())
    }

    /// That window is on that desktop now, or on a new one, and this is as it is without it; or Windows didn't let it go, and it is back in its place.
    fn went(&mut self, window: isize, to: Option<Id>, went: bool, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        let now = (self.door.desks)();
        let to = to.or(now.all.last().map(|desk| desk.id));
        // (Or it is in a card where it isn't.)
        if !went || open.strip.as_ref().is_some_and(|strip| strip.desks().all.len() != now.all.len()) {
            open.turn(now, &self.door, room)?;
        }
        if let Some(to) = to.filter(|_| went) {
            open.hands(window, to, room)?;
            open.forget(window);
        }
        let windows = (self.door.windows)().into_iter().filter(|w| (!self.trial || wins::ours(w.hwnd)) && !(went && w.hwnd == window)).collect();
        open.has(windows, room)?;
        open.put_down(room)?;
        if !self.trial {
            open.listen();
        }
        self.changed(room)
    }

    /// What was asked of the desktops goes on: the next key is typed once Windows has written down what the last one did. Done, or given up,
    /// it shows what there is.
    fn run(&mut self, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        let Some((errand, typed, since)) = &mut open.errand else { return Ok(()) };
        let (now, first) = ((self.door.desks)(), typed.is_none());
        let ids: Vec<Id> = now.all.iter().map(|desk| desk.id).collect();
        let next = plan::next(*errand, &ids, ids[now.now]);
        // (Halfway it is written in two parts that say different things: then it says nothing.)
        let halfway = !first && ids[0] == Id::default();
        if (halfway || next == *typed) && !first && since.elapsed() < PATIENCE {
            self.wait(ASKING);
            return Ok(());
        }
        if let Some(step) = next.filter(|step| !halfway && Some(*step) != *typed) {
            (*typed, *since) = (Some(step), Instant::now());
            (self.door.press)(match step {
                Step::Go(to) => Key::Go(ids.iter().position(|id| *id == to).unwrap_or(now.now) as i32 - now.now as i32),
                Step::New => Key::New,
                Step::Close => Key::Close,
            });
            self.wait(ASKING);
            return Ok(());
        }
        let new = matches!(errand, Errand::New(were) if ids.len() > *were);
        open.errand = None;
        open.turn(now, &self.door, room)?;
        if new {
            // (Its wallpaper comes with it.)
            open.more(room)?;
            open.lands = true;
            self.wait(SEEN);
            return Ok(());
        }
        // (Its windows are beside, or here.)
        let windows = (self.door.windows)().into_iter().filter(|w| !self.trial || wins::ours(w.hwnd)).collect();
        open.has(windows, room)?;
        if !self.trial {
            open.listen();
        }
        self.changed(room)
    }

    /// While it shows, what happens in the windows of its monitors is for it, but on the bars. False: not its business.
    pub fn point(&mut self, e: &Event, room: &mut Room) -> Result<bool> {
        let Some(open) = self.open.as_mut().filter(|o| o.phase != Phase::Going) else { return Ok(false) };
        match *e {
            Event::Key(h, vk) if open.has_keys(h) => {
                let down = |vk: u16| unsafe { GetKeyState(vk.into()) } < 0;
                if let Some(ask) = plan::key(vk as u32, down(VK_CONTROL.0) && !down(VK_MENU.0), down(VK_SHIFT.0), !open.list.typed().is_empty()) {
                    self.ask(ask, room)?;
                }
                return Ok(true);
            }
            Event::Char(h, c) if open.has_keys(h) => {
                if let Some(ask) = char::from_u32(c.into()).and_then(|c| plan::letter(c, !open.list.typed().is_empty())) {
                    self.ask(ask, room)?;
                }
                return Ok(true);
            }
            // Somebody else has it: another window, the lock screen, a UAC prompt. It is theirs.
            Event::Away(h) if open.has_keys(h) => {
                if open.busy() {
                    return Ok(true); // (the desktop that is on its way)
                }
                open.leave(None, room)?;
                self.wait(HOME);
                return Ok(true);
            }
            Event::Out(h) => {
                open.light(h, None, room)?;
                return Ok(false);
            }
            // The pointer is somebody else's before the button came up.
            Event::Lost(_) if matches!(open.hand, Some(Hand { goes: Goes::Held, .. })) => {
                self.let_go(None, room)?;
                return Ok(true);
            }
            _ => {}
        }
        let (Event::Move(h, x, y) | Event::Press(h, x, y) | Event::Click(h, x, y) | Event::Middle(h, x, y) | Event::Menu(h, x, y)) = *e else {
            // (The wheel does nothing here, nor behind it.)
            return Ok(matches!(*e, Event::Wheel(h, ..) | Event::Sideways(h, ..) if open.tables.iter().any(|t| t.on == h)));
        };
        let Some(t) = open.tables.iter().position(|t| t.on == h) else {
            // (The Dock's: what is chosen there is seen.)
            if matches!(e, Event::Press(..) | Event::Menu(..)) && room.bars.iter().any(|bar| bar.is_dock() && bar.screen.input() == h) {
                self.close(room)?;
            }
            return Ok(false);
        };
        let on_desktop = (x + open.tables[t].corner.0, y + open.tables[t].corner.1);
        if open.hand.is_some() {
            // (Wherever the pointer is, also on another monitor. In a trial the clicks are posted: Windows knows of no button down.)
            let up = matches!(e, Event::Move(..)) && !self.trial && unsafe { GetKeyState(VK_LBUTTON.0.into()) } >= 0;
            let held = matches!(open.hand, Some(Hand { goes: Goes::Held, .. }));
            match *e {
                Event::Move(..) if held && !up => open.haul(on_desktop, room)?,
                Event::Move(..) | Event::Click(..) if held => {
                    let chip = open.card_at(on_desktop, room);
                    self.let_go(chip, room)?;
                }
                _ => {}
            }
            return Ok(true);
        }
        if !within(open.tables[t].free, x, y) {
            if matches!(e, Event::Press(..) | Event::Menu(..)) {
                self.close(room)?;
            } else if !std::mem::replace(&mut open.on_bar, true) {
                open.light(h, None, room)?;
            }
            return Ok(false);
        }
        if std::mem::take(&mut open.on_bar) {
            crate::EVENTS.with_borrow_mut(|all| all.push(Event::Out(h)));
        }
        if open.busy() {
            return Ok(true);
        }
        let spot = open.spot(t, x, y, room);
        match *e {
            Event::Move(..) => {
                if *open.still.get_or_insert((x, y)) == (x, y) {
                    return Ok(true);
                }
                open.still = Some((f32::MIN, f32::MIN));
                if let Some((Spot::Window(window), from)) = open.pressed {
                    let far = room.on(h).map_or(0.0, |kit| kit.px(PULL));
                    if (on_desktop.0 - from.0).hypot(on_desktop.1 - from.1) >= far && open.lift(window, from, room)? {
                        // The pointer is ours until the button comes up, wherever it goes.
                        if !self.trial {
                            unsafe { SetCapture(h) };
                        }
                        open.haul(on_desktop, room)?;
                    }
                    return Ok(true);
                }
                open.light(h, if let Spot::Chip(chip) = spot { Some(chip) } else { None }, room)?;
                if let Spot::Window(window) | Spot::Cross(window) = spot
                    && open.list.chosen().is_none_or(|card| card.window != window)
                {
                    open.choose(window);
                    open.mark(STEP, room)?;
                }
            }
            Event::Press(..) => open.pressed = Some((spot, on_desktop)),
            Event::Click(..) if open.pressed.take().is_some_and(|(on, _)| on == spot) => match spot {
                Spot::Cross(window) => self.shut(window),
                Spot::Window(window) => {
                    open.choose(window);
                    self.pick(room)?;
                }
                Spot::Chip(chip) => self.desk(chip, room)?,
                Spot::Glass => {}
                Spot::Nothing => self.close(room)?,
            },
            Event::Middle(..) => {
                if let Spot::Window(window) | Spot::Cross(window) = spot {
                    self.shut(window);
                }
            }
            _ => {}
        }
        Ok(true)
    }
}

fn within(s: Shape, x: f32, y: f32) -> bool {
    x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h
}

/// Where a window is on that bar's monitor.
fn home(window: isize, bar: &Bar) -> Option<Shape> {
    let (at, screen) = (wins::place(window)?, bar.screen.rect);
    // (One that fills its monitor from side to side has no corners.)
    let r = if at.left <= screen.left && at.right >= screen.right { 0.0 } else { (OWN * bar.screen.scale).round() };
    Some(Shape { x: (at.left - screen.left) as f32, y: (at.top - screen.top) as f32, w: (at.right - at.left).max(1) as f32, h: (at.bottom - at.top).max(1) as f32, r })
}

/// A window's icon and title, in the middle under its picture and on something dark of their own.
fn title(words: &Surface, card: &Card, kit: &mut Kit) -> Result<()> {
    let ((w, h), side, tag, [ends, between]) = (words.size(), kit.px(ICON), kit.px(TAG), [ENDS, BETWEEN].map(|v| kit.px(v)));
    let (w, h, label) = (w as f32, h as f32, kit.bar.dim.tinted(WHITE));
    let besides = 2.0 * ends + side + between;
    let most = w - 2.0 * kit.px(plan::INSET) - besides;
    let (wide, high) = label.measure(&card.title)?;
    let wide = wide.min(most).max(0.0);
    let at = Shape { x: ((w - wide - besides) / 2.0).round(), y: ((h - tag) / 2.0).round(), w: wide + besides, h: tag, r: kit.bar.round(TAG / 2.0) };
    let ground = kit.painter.dyed(PANE);
    let icon = kit.icons.get(&card.app, side as u32);
    words.paint(|dc| {
        fill(dc, at, Color { A: ground.A.max(INK), ..ground })?;
        emblem(dc, icon, &card.app, (at.x + ends, at.y + ((tag - side) / 2.0).round()), side, &kit.bar.letter)?;
        label.draw(dc, &card.title, at.x + ends + side + between, at.y + ((tag - high) / 2.0).round(), wide)
    })
}

fn big(icon: &Surface, card: &Card, kit: &mut Kit) -> Result<()> {
    let side = icon.size().0;
    let low = (side as f32) < kit.px(BIG * 0.6);
    let image = kit.icons.get(&card.app, kit.px(BIG) as u32);
    let letter = if low { &kit.bar.letter } else { &kit.bar.big };
    icon.paint(|dc| emblem(dc, image, &card.app, (0.0, 0.0), side as f32, letter))
}

/// Where a window's X is: in the corner of its picture, as its own is; or of its cell, on that corner, if it would cover much of a small one.
fn cross_at(place: Place, kit: &Kit) -> Shape {
    let (side, off, p, cell) = (kit.px(BADGE), kit.px(IN), place.picture, place.cell);
    let (x, y) = if p.w < 4.0 * side || p.h < 2.5 * side { (cell.x + cell.w - (side * 0.7).round(), cell.y - (side * 0.3).round()) } else { (p.x + p.w - side - off, p.y + off) };
    Shape { x, y, w: side, h: side, r: 0.0 }
}

impl Window {
    /// Of that table, with its picture right over it and under those there are; or, one that has just opened (`comes`), over them.
    fn new(w: &Win, on: usize, home: Shape, table: &Table, comes: bool, kit: &Kit) -> Result<Window> {
        let face = if w.minimized { None } else { live(w.hwnd, home, kit).ok() };
        if let Some(face) = &face {
            let faces = table.faces.visual().Children()?;
            if comes {
                faces.InsertAtTop(face.visual())?;
                face.show(Some(0.0), 1.0, 120)?;
            } else {
                faces.InsertAtBottom(face.visual())?;
            }
        }
        Ok(Window { window: w.hwnd, on, home, minimized: w.minimized, place: None, face, fine: false, label: None })
    }

    /// With all there is of it.
    fn fade(&self, opacity: f32) -> Result<()> {
        self.face.as_ref().map_or(Ok(()), |face| face.show(None, opacity, 120))?;
        self.label.as_ref().map_or(Ok(()), |label| label.way.show(None, opacity, 120))
    }

    /// Its name is seen only while it is the one chosen, if there is a picture of it: as macOS has it.
    fn told(&self, chosen: bool) -> Result<()> {
        self.label.as_ref().filter(|label| label.plate.is_none()).map_or(Ok(()), |label| label.way.show(None, if chosen { 1.0 } else { 0.0 }, 120))
    }

    /// What there is of it in the hand: its picture; or, with none, its plate and its name.
    fn flight(&self) -> Option<&Flight> {
        self.face.as_ref().or(self.label.as_ref().map(|label| &label.way))
    }

    /// Its picture goes to `at`.
    fn fly(&self, at: Shape, kit: &Kit, swing: (f32, f32)) -> Result<()> {
        let swing = Swing::like(swing);
        match (&self.face, &self.label, self.place) {
            (Some(face), ..) => face.go(at, swing),
            // (Its name goes with it, as small.)
            (None, Some(label), Some(place)) => {
                let (from, by) = (plate_at(place, kit), at.w / place.picture.w);
                label.way.go(Shape { x: at.x - from.x * by, y: at.y - from.y * by, w: by, h: by, r: 0.0 }, swing)
            }
            _ => Ok(()),
        }
    }

    /// Its icon and title, with the plate if it is to have one, in its cell.
    fn label(&self, card: &Card, place: Place, kit: &mut Kit) -> Result<Label> {
        let (cell, picture) = (place.cell, place.picture);
        let corner = Surface::new(kit.painter, 1, 1)?;
        let way = Flight::carry(kit.painter, corner.visual(), foot(cell, kit))?;
        let (inside, words) = (corner.visual().Children()?, Surface::new(kit.painter, cell.w as u32, kit.px(plan::NAME) as u32)?);
        title(&words, card, kit)?;
        words.place(-(cell.w / 2.0).round(), 0.0)?;
        inside.InsertAtTop(words.visual())?;
        let plate = if self.face.is_none() {
            // It grows the last bit in its place.
            let at = plate_at(place, kit);
            let by = |v: f32| (v * 0.04).round();
            let plate = Plate::new(kit.painter, Shape { x: at.x + by(at.w), y: at.y + by(at.h), w: at.w - 2.0 * by(at.w), h: at.h - 2.0 * by(at.h), r: at.r }, PLATE)?;
            plate.edge(kit.px(1.0), Color { A: 40, ..WHITE })?;
            plate.go_as(at, Swing::like(TRAVEL))?;
            let side = kit.px(BIG).min((picture.w * 0.6).round()).min((picture.h * 0.6).round()).max(1.0);
            let icon = Surface::new(kit.painter, side as u32, side as u32)?;
            big(&icon, card, kit)?;
            let (x, y) = middle_of(at, &icon);
            icon.place(x, y)?;
            inside.InsertAtTop(plate.visual())?;
            inside.InsertAtTop(icon.visual())?;
            Some((plate, icon))
        } else {
            None
        };
        if plate.is_some() || !kit.bar.is_menu() { way.show(Some(0.0), 1.0, 160)? } else { way.show(Some(0.0), 0.0, 1)? }
        Ok(Label { words, plate, title: card.title.clone(), way, _corner: corner })
    }

    /// It goes to `place`, or fades where it is. `dressed`: with a picture made for the size it has there.
    fn send(&mut self, card: Option<&Card>, place: Option<Place>, kit: &mut Kit) -> Result<()> {
        let was = std::mem::replace(&mut self.place, place);
        let (Some(to), Some(card)) = (place, card) else {
            return if was.is_some() { self.fade(0.0) } else { Ok(()) };
        };
        let (swing, p) = (Swing::like(TRAVEL), to.picture);
        if let Some(face) = &self.face {
            let r = kit.bar.round(PICTURE);
            if self.label.is_some() && (face.to().w, face.to().h) != (p.w, p.h) {
                self.fine = false;
            }
            face.go(shape(p, r), swing)?;
        }
        if let Some(label) = &mut self.label {
            label.way.go(foot(to.cell, kit), swing)?;
            if label.words.size().0 != to.cell.w as u32 || label.title != card.title {
                let words = Surface::new(kit.painter, to.cell.w as u32, kit.px(plan::NAME) as u32)?;
                title(&words, card, kit)?;
                words.place(-(to.cell.w / 2.0).round(), 0.0)?;
                label.words.visual().Parent()?.Children()?.InsertAtTop(words.visual())?;
                words.cross(&label.words, CROSS)?;
                label.title = card.title.clone();
                kit.bar.bin(std::mem::replace(&mut label.words, words));
            }
            if let Some((plate, icon)) = &label.plate {
                let at = plate_at(to, kit);
                plate.go_as(at, swing)?;
                let (x, y) = middle_of(at, icon);
                icon.slide_as(x, y, swing)?;
            }
        }
        if was.is_none() { self.fade(1.0) } else { Ok(()) }
    }
}

/// Where a name counts from: the middle of its cell, and its own top.
fn foot(cell: Cell, kit: &Kit) -> Shape {
    Shape { x: cell.x + (cell.w / 2.0).round(), y: cell.y + cell.h - kit.px(plan::NAME), w: 1.0, h: 1.0, r: 0.0 }
}

/// Where a window's plate is from there; and an icon in the middle of it.
fn plate_at(place: Place, kit: &Kit) -> Shape {
    let (from, p) = (foot(place.cell, kit), place.picture);
    Shape { x: p.x - from.x, y: p.y - from.y, w: p.w, h: p.h, r: kit.bar.round(PICTURE) }
}

fn middle_of(at: Shape, icon: &Surface) -> (f32, f32) {
    let side = icon.size().0 as f32;
    (at.x + ((at.w - side) / 2.0).round(), at.y + ((at.h - side) / 2.0).round())
}

impl Table {
    /// With `edges` px over the windows and under them.
    fn new(free: Shape, (head, foot): (f32, f32), kit: &Kit) -> Result<Table> {
        let (painter, screen) = (kit.painter, &kit.bar.screen);
        let (w, h) = screen.size();
        let all = Shape { x: 0.0, y: 0.0, w, h, r: 0.0 };
        let layer = || Surface::new(painter, 1, 1);
        let (stage, words, faces, top) = (layer()?, layer()?, layer()?, layer()?);
        let floor = Plate::new(painter, all, FLOOR)?.hidden()?;
        let inside = stage.visual().Children()?;
        inside.InsertAtTop(floor.visual())?;
        let mac = kit.bar.is_menu();
        let (wall, shade) = (wall(kit), Plate::new(painter, all, if mac { Color { A: 36, ..SHADE } } else { SHADE })?.hidden()?);
        if let Some(wall) = &wall {
            wall.visual().SetOpacity(0.0)?;
            inside.InsertAtTop(wall.visual())?;
            inside.InsertAtTop(shade.visual())?;
        }
        let mark = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, if mac { Tint::Is(CLEAR_ALL) } else { accent::faint(CHOSEN) })?.hidden()?;
        mark.edge_of(painter, kit.px(if mac { RING } else { 1.5 }), if mac { accent::LIVE } else { accent::faint(220) })?;
        inside.InsertAtTop(mark.visual())?;
        for layer in [&words, &faces, &top] {
            inside.InsertAtTop(layer.visual())?;
        }
        let cross = badge(kit.px(BADGE), kit)?;
        top.visual().Children()?.InsertAtTop(cross.visual())?;
        screen.under(stage.visual())?;
        let table = Table { mac, on: screen.input(), corner: (screen.rect.left as f32, screen.rect.top as f32), free, head, foot, mark, cross, shadow: Shade::new(painter, kit.px(REACH), DARK, kit.bar.round(PICTURE))?, floor, wall, shade, words, faces, _top: top, _stage: stage };
        table.behind(0, 1.0)?;
        Ok(table)
    }

    /// What hides the real windows comes, or goes, `wait` ms from now.
    fn behind(&self, wait: u32, opacity: f32) -> Result<()> {
        self.floor.fade_after(wait, opacity)?;
        self.wall.as_ref().map_or(Ok(()), |wall| {
            wall.show(None, opacity, wait.into(), 160)?;
            self.shade.fade_after(wait, opacity)
        })
    }

    /// Where the windows go.
    fn room(&self, scale: f32) -> Cell {
        let (air, at) = (plan::AIR * scale, self.free);
        Cell { x: (at.x + air).round(), y: (at.y + self.head).round(), w: (at.w - 2.0 * air).floor().max(1.0), h: (at.h - self.head - self.foot).floor().max(1.0) }
    }
}

/// What the bars of its monitor leave there: in macOS' look there are two.
fn free(bars: &[Bar], host: usize) -> Shape {
    let (all, bar) = (bars[host].leaves(), &bars[host]);
    bars.iter().filter(|other| other.is_dock() && other.beside_bar(bar)).map(Bar::leaves).fold(all, |a, b| {
        let (x, y) = (a.x.max(b.x), a.y.max(b.y));
        Shape { x, y, w: (a.x + a.w).min(b.x + b.w) - x, h: (a.y + a.h).min(b.y + b.h) - y, r: 0.0 }
    })
}

/// Over the windows of the pointer's monitor and under them, with what else there is there.
fn edges(desks: usize, free: Shape, kit: &Kit) -> (f32, f32) {
    if kit.bar.is_menu() {
        return (strip::plan(desks, free, kit).1.h + kit.px(plan::AIR), kit.px(plan::AIR));
    }
    (kit.px(SEARCH.1) + 2.0 * kit.px(ABOVE), free.y + free.h - strip::plan(desks, free, kit).1.y + kit.px(UNDER))
}

impl Search {
    /// (`top`: over it.)
    fn new(free: Shape, top: f32, kit: &Kit) -> Result<Search> {
        let (w, h) = (kit.px(SEARCH.0).min(free.w - 2.0 * kit.px(ABOVE)), kit.px(SEARCH.1));
        let glass = pane(Shape { x: (free.x + (free.w - w) / 2.0).round(), y: free.y + top, w, h, r: kit.bar.round(SEARCH.1 / 2.0) }, kit)?;
        let field = Field::new((0.0, 0.0), (w, h), crate::say("Type to find a window", "Escribe para buscar una ventana"), accent::LIVE, kit)?;
        glass.hold(field.line.visual())?;
        Ok(Search { field, glass })
    }
}

impl Said {
    /// In the middle of `room`: a sign, `what`, and what can be done about it.
    fn new(sign: &str, what: &'static str, besides: &str, room: Cell, kit: &Kit) -> Result<Said> {
        let (scale, dim) = (kit.bar.screen.scale, &kit.bar.dim);
        let (big, title) = (Text::glyphs(kit.painter, 28.0 * scale, Color { A: 200, ..WHITE })?, Text::new(kit.painter, 16.0 * scale, 600, WHITE)?);
        let ((sw, sh), (tw, th), (bw, bh)) = (big.measure(sign)?, title.measure(what)?, dim.measure(besides)?);
        let (around, [one, two]) = ((kit.px(SAID.0), kit.px(SAID.1)), [14.0, 4.0].map(|v| kit.px(v)));
        let (w, h) = (tw.max(bw) + 2.0 * around.0, sh + one + th + two + bh + 2.0 * around.1);
        let page = Surface::new(kit.painter, w as u32, h as u32)?;
        let middle = |wide: f32| ((w - wide) / 2.0).round();
        page.paint(|dc| {
            big.draw(dc, sign, middle(sw), around.1, f32::MAX)?;
            title.draw(dc, what, middle(tw), around.1 + sh + one, f32::MAX)?;
            dim.draw(dc, besides, middle(bw), around.1 + sh + one + th + two, f32::MAX)
        })?;
        let glass = pane(Shape { x: (room.x + (room.w - w) / 2.0).round(), y: (room.y + (room.h - h) / 2.0).round(), w, h, r: kit.bar.round(24.0) }, kit)?;
        glass.hold(page.visual())?;
        Ok(Said { what, _page: page, glass })
    }
}

impl Open {
    /// Over the windows as they are now, with their pictures on their way. None with no bar to be on.
    fn new(windows: Vec<Win>, desks: Desks, trial: bool, room: &mut Room) -> Result<Option<Open>> {
        // (Not for what is hooked: its monitor has a whole bar.)
        // (Nor for the Dock of macOS' look, which stays as it is under the menu bar's: one for each monitor.)
        let hosts: Vec<usize> = (0..crate::hooks::whole(room.bars)).filter(|n| !room.bars[*n].is_dock()).collect();
        let monitors: Vec<isize> = hosts.iter().map(|n| wins::monitor(room.bars[*n].screen.input().0 as isize)).collect();
        // (And its minimised windows are in the Dock.)
        let windows: Vec<Win> = windows.into_iter().filter(|w| !(w.minimized && room.bars.iter().any(Bar::is_menu))).collect();
        let pointed = wins::monitor_pointed();
        let first = monitors.iter().position(|m| *m == pointed).unwrap_or(0);
        let Some(on) = hosts.get(first).map(|n| room.bars[*n].screen.input()) else { return Ok(None) };
        let front = wins::front(|h| windows.iter().any(|w| w.hwnd == h));
        let before = match wins::start_in_front() {
            true => HWND(windows.first().map_or(0, |w| w.hwnd) as _),
            false => hook::front(),
        };
        // Those of a monitor with no bar stay out of it. In the order they are gone through: the pointer's monitor first.
        let on_monitor: Vec<isize> = windows.iter().map(|w| wins::monitor(w.hwnd)).collect();
        let (mut all, mut cards): (Vec<(usize, Shape, &Win)>, Vec<Card>) = Default::default();
        for n in std::iter::once(first).chain((0..monitors.len()).filter(|n| *n != first)) {
            for (w, _) in windows.iter().zip(&on_monitor).filter(|(_, on)| **on == monitors[n]) {
                if let Some(home) = home(w.hwnd, &room.bars[hosts[n]]) {
                    all.push((n, home, w));
                    cards.push(Card { window: w.hwnd, app: w.app.clone(), title: w.title.clone(), name: String::new() });
                }
            }
        }
        let mut tables = Vec::new();
        for (n, host) in hosts.into_iter().enumerate() {
            let free = free(room.bars, host);
            for bar in room.bars.iter_mut().enumerate().filter(|(k, bar)| *k == host || bar.is_dock()).map(|(_, bar)| bar) {
                bar.make_way(room.engine, room.painter)?;
            }
            let on = room.bars[host].screen.input();
            if let Some(kit) = room.on(on) {
                tables.push(Table::new(free, if n == first { edges(desks.all.len(), free, &kit) } else { (kit.px(plan::AIR), kit.px(plan::AIR)) }, &kit)?);
                // (Asked for now, they are here when the titles come.)
                let sizes = [ICON, BIG].map(|v| kit.px(v) as u32);
                for (.., w) in all.iter().filter(|w| w.0 == n) {
                    sizes.iter().take(1 + w.minimized as usize).for_each(|&size| _ = kit.icons.get(&w.app, size));
                }
            }
        }
        let mut made = Vec::with_capacity(all.len());
        for (n, home, w) in all {
            let Some(kit) = room.on(tables[n].on) else { continue };
            // (The front-most came first.)
            made.push(Window::new(w, n, home, &tables[n], false, &kit)?);
        }
        let mut loose = Vec::new();
        for (window, n) in if trial { Vec::new() } else { wins::loose() }.into_iter().filter_map(|w| Some((w, monitors.iter().position(|m| *m == wins::monitor(w))?))) {
            let Some(kit) = room.on(tables[n].on) else { continue };
            if let Some(face) = home(window, kit.bar).and_then(|at| live(window, at, &kit).ok()) {
                tables[n].faces.visual().Children()?.InsertAtTop(face.visual())?;
                face.show(Some(1.0), 0.0, 140)?;
                loose.push(face);
            }
        }
        let mut open = Open { list: List::open(Ask::Next, cards, None, false), windows: made, tables, main: first, strip: None, search: None, none: None, loose, phase: Phase::Coming, fine: false, sent: Instant::now(), front, keyboard: (!trial).then_some((on, before)), desks, errand: None, lands: false, gone: false, still: None, on_bar: false, pressed: None, hand: None };
        if let Some(front) = front {
            open.choose(front);
        }
        open.lend(true, room)?;
        open.lay(room)?;
        Ok(Some(open))
    }

    fn lend(&self, on: bool, room: &mut Room) -> Result<()> {
        room.bars.iter_mut().filter(|b| self.tables.iter().any(|t| t.on == b.screen.input())).try_for_each(|bar| {
            bar.screen.hides(on);
            bar.lend(on, false)
        })
    }

    /// On its way out the pointer is everybody's again. (But over a bar that is out of the way, whose windows would be hidden with
    /// what is on them.)
    fn unlock(&self, room: &mut Room) -> Result<()> {
        room.bars.iter_mut().filter(|b| self.tables.iter().any(|t| t.on == b.screen.input())).try_for_each(|bar| bar.lend(bar.out(), false))
    }

    /// Ours has the keyboard from now on.
    fn listen(&mut self) {
        if let Some(keyboard) = &mut self.keyboard {
            take_keyboard(keyboard);
        }
    }

    fn has_keys(&self, h: HWND) -> bool {
        self.keyboard.is_some_and(|(ours, _)| ours == h)
    }

    /// The keyboard goes back to who had it, if it is still ours.
    fn give_back(&self) {
        if let Some(keyboard) = self.keyboard {
            give_keyboard(keyboard);
        }
    }

    fn choose(&mut self, window: isize) {
        let n = self.list.cards().position(|card| card.window == window);
        if let Some(n) = n {
            self.list.choose(n);
        }
    }

    fn of(&self, window: isize) -> Option<&Window> {
        self.windows.iter().find(|w| w.window == window)
    }

    /// The cells of those that show, in the list's order, on the desktop.
    fn cells(&self) -> Vec<Cell> {
        let on_desktop = |w: &Window| {
            let ((x, y), cell) = (self.tables[w.on].corner, w.place.unwrap_or_default().cell);
            Cell { x: cell.x + x, y: cell.y + y, ..cell }
        };
        self.list.cards().map(|card| self.of(card.window).map(on_desktop).unwrap_or_default()).collect()
    }

    /// Each of those that show goes to its place, and the others fade.
    fn lay(&mut self, room: &mut Room) -> Result<()> {
        self.sent = Instant::now();
        for (n, table) in self.tables.iter().enumerate() {
            let Some(mut kit) = room.on(table.on) else { continue };
            let shown: Vec<isize> = self.list.cards().map(|card| card.window).filter(|w| self.windows.iter().any(|x| x.window == *w && x.on == n)).collect();
            let sizes: Vec<(f32, f32)> = shown.iter().filter_map(|w| self.windows.iter().find(|x| x.window == *w)).map(|w| (if w.face.is_some() { w.home.w } else { w.home.w.min((w.home.h * BLANK).round()) }, w.home.h)).collect();
            let scale = kit.bar.screen.scale;
            let places = plan::lay(&sizes, table.room(scale), scale);
            for w in self.windows.iter_mut().filter(|w| w.on == n) {
                let place = shown.iter().position(|x| *x == w.window).map(|k| places[k]);
                w.send(self.list.card(w.window), place, &mut kit)?;
            }
        }
        Ok(())
    }

    /// The titles, icons and everything else.
    fn dress(&mut self, room: &mut Room) -> Result<()> {
        if self.phase != Phase::Coming {
            return Ok(());
        }
        self.phase = Phase::Dressed;
        self.names(room)?;
        if !self.list.typed().is_empty() || self.list.cards().len() == 0 {
            self.find(room)?;
        }
        self.mark(STEP, room)
    }

    /// Each that shows and has none yet has its name, and its shadow.
    fn names(&mut self, room: &mut Room) -> Result<()> {
        for w in self.windows.iter_mut().filter(|w| w.label.is_none()) {
            let (table, Some(place), Some(card)) = (&self.tables[w.on], w.place, self.list.card(w.window)) else { continue };
            let Some(mut kit) = room.on(table.on) else { continue };
            let label = w.label(card, place, &mut kit)?;
            table.words.visual().Children()?.InsertAtTop(label.way.visual())?;
            w.label = Some(label);
            if let Some(face) = &w.face {
                face.shade(&table.shadow, 200)?;
            }
        }
        Ok(())
    }

    /// ms until that long has gone by since the pictures were last sent somewhere.
    fn left(&self, long: Duration) -> Option<u32> {
        long.checked_sub(self.sent.elapsed()).filter(|left| !left.is_zero()).map(|left| left.as_millis() as u32 + 1)
    }

    /// What is still to come, one thing at a time: the desktops and their wallpapers, each picture made for the size it has now, and what the desktops have in
    /// small. How many ms from now the next is to be asked for; none, that was all.
    fn finer(&mut self, door: &Door, room: &mut Room) -> Result<Option<u32>> {
        if self.strip.is_none() {
            if let Some(left) = self.left(LANDED) {
                return Ok(Some(left));
            }
            self.find(room)?;
            let on = &self.tables[self.main];
            let monitor = wins::monitor(on.on.0 as isize);
            if let Some(mut kit) = room.on(on.on) {
                let found = (door.look)(&self.desks, monitor, kit.px(plan::PICTURED) as u32);
                self.strip = Some(Strip::new(self.desks.clone(), found, on.free, &mut kit)?);
                self.little(&mut kit)?;
                kit.icons.fetch(crate::icons_came);
            }
            return Ok(Some(NEXT));
        }
        if self.strip.as_ref().is_some_and(Strip::bare) {
            return self.more(room);
        }
        if let Some(left) = self.left(FLIES) {
            return Ok(Some(left));
        }
        if let Some(w) = self.windows.iter_mut().find(|w| !w.fine && w.face.is_some() && w.place.is_some()) {
            w.fine = true;
            if let (Some(face), Some(place), Some(kit)) = (&w.face, w.place, room.on(self.tables[w.on].on)) {
                _ = face.print((place.picture.w, place.picture.h), kit.bar.round(PICTURE), 120); // (its window may have closed this very moment)
            }
            return Ok(Some(NEXT));
        }
        let wait = self.more(room)?;
        self.fine = wait.is_none();
        Ok(wait)
    }

    /// What is still to come into the desktops' cards.
    fn more(&mut self, room: &mut Room) -> Result<Option<u32>> {
        let on = &self.tables[self.main];
        match (&mut self.strip, room.on(on.on)) {
            (Some(strip), Some(mut kit)) => strip.more(on.corner, &mut kit),
            _ => Ok(None),
        }
    }

    /// The card of the desktop in use has the windows there are.
    fn little(&mut self, kit: &mut Kit) -> Result<()> {
        let Some(strip) = &mut self.strip else { return Ok(()) };
        let here = self.windows.iter().filter(|w| w.on == self.main && !w.minimized);
        let all = here.filter_map(|w| Some(Little { window: w.window, app: self.list.card(w.window)?.app.clone(), at: strip.small(w.home) })).collect();
        strip.fill(strip.desks().all[strip.desks().now].id, all, kit)
    }

    /// The desktops are these now.
    fn turn(&mut self, desks: Desks, door: &Door, room: &mut Room) -> Result<()> {
        let on = &mut self.tables[self.main];
        let (Some(strip), Some(mut kit)) = (&mut self.strip, room.on(on.on)) else { return Ok(()) };
        (on.head, on.foot) = edges(desks.all.len(), on.free, &kit);
        // (One more changes nothing in the others.)
        let new = desks.all.len() > strip.desks().all.len();
        let found = if new { None } else { (door.look)(&desks, wins::monitor(on.on.0 as isize), kit.px(plan::PICTURED) as u32) };
        strip.turn(desks, found, on.free, &mut kit)
    }

    /// Those are the windows there are. Whether there were others.
    fn has(&mut self, all: Vec<Win>, room: &mut Room) -> Result<bool> {
        let there = |w: isize| all.iter().any(|x| x.hwnd == w);
        let mut other = self.list.keep(there);
        let (stay, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.windows).into_iter().partition(|w| there(w.window));
        self.windows = stay;
        for w in gone {
            w.fade(0.0)?;
            if let Some(bar) = room.bars.first_mut() {
                bar.bin(w);
            }
        }
        for w in all.iter().filter(|w| self.of(w.hwnd).is_none()).collect::<Vec<_>>() {
            let monitor = wins::monitor(w.hwnd);
            let Some(n) = self.tables.iter().position(|t| wins::monitor(t.on.0 as isize) == monitor) else { continue };
            let Some(kit) = room.on(self.tables[n].on) else { continue };
            let Some(home) = home(w.hwnd, kit.bar) else { continue };
            self.windows.push(Window::new(w, n, home, &self.tables[n], true, &kit)?);
            self.list.add([Card { window: w.hwnd, app: w.app.clone(), title: w.title.clone(), name: String::new() }]);
            other = true;
        }
        if other {
            if let Some(mut kit) = room.on(self.tables[self.main].on) {
                self.little(&mut kit)?;
            }
            room.icons.fetch(crate::icons_came);
        }
        Ok(other)
    }

    /// Something is being done with the desktops: until it is done nothing else is.
    fn busy(&self) -> bool {
        self.errand.is_some() || self.lands || self.hand.as_ref().is_some_and(|hand| !matches!(hand.goes, Goes::Held))
    }

    // ---- A window in the hand

    /// The user takes that window, by that point of the desktop: over all there is, with no name. False if it is on its way somewhere.
    fn lift(&mut self, window: isize, from: (f32, f32), room: &mut Room) -> Result<bool> {
        self.dress(room)?;
        self.pressed = None;
        let Some(w) = self.of(window) else { return Ok(false) };
        let (table, Some(place), Some(flight)) = (&self.tables[w.on], w.place, w.flight()) else { return Ok(false) };
        let Some(kit) = room.on(table.on) else { return Ok(false) };
        let (p, at) = (place.picture, (from.0 - table.corner.0, from.1 - table.corner.1));
        let grip = (((at.0 - p.x) / p.w).clamp(0.0, 1.0), ((at.1 - p.y) / p.h).clamp(0.0, 1.0));
        flight.visual().Parent()?.Children()?.Remove(flight.visual())?;
        kit.bar.screen.over(flight.visual())?;
        if let (Some(_), Some(label)) = (&w.face, &w.label) {
            label.way.show(None, 0.0, 120)?;
        }
        table.mark.show(0.0, 100)?;
        table.cross.fade(0.0)?;
        self.hand = Some(Hand { window, grip, goes: Goes::Held });
        Ok(true)
    }

    /// What is in the hand is under the pointer: small, and over a desktop's card as small as it would be there.
    fn haul(&mut self, (x, y): (f32, f32), room: &mut Room) -> Result<()> {
        let chip = self.aimed(self.card_at((x, y), room));
        if let (Some(strip), Some(kit)) = (&mut self.strip, room.on(self.tables[self.main].on)) {
            strip.aim(chip, &kit)?;
        }
        let Some((w, grip)) = self.hand.as_ref().and_then(|hand| Some((self.of(hand.window)?, hand.grip))) else { return Ok(()) };
        let (table, Some(place), Some(strip)) = (&self.tables[w.on], w.place, &self.strip) else { return Ok(()) };
        let Some(kit) = room.on(table.on) else { return Ok(()) };
        let p = place.picture;
        let wide = match chip {
            Some(chip) => strip.inside(chip, w.home).w,
            None => (strip.picture().w * IN_HAND).min(p.w),
        };
        let (wide, high) = (wide, p.h * wide / p.w);
        w.fly(Shape { x: x - table.corner.0 - grip.0 * wide, y: y - table.corner.1 - grip.1 * high, w: wide, h: high, r: 0.0 }, &kit, HELD)
    }

    /// The card at that point of the desktop.
    fn card_at(&self, (x, y): (f32, f32), room: &mut Room) -> Option<Chip> {
        let table = &self.tables[self.main];
        let kit = room.on(table.on)?;
        self.strip.as_ref()?.spot(x - table.corner.0, y - table.corner.1, &kit)?
    }

    /// The same if a window can go there: not to the desktop it is on.
    fn aimed(&self, chip: Option<Chip>) -> Option<Chip> {
        let now = self.strip.as_ref()?.desks().now;
        match chip? {
            Chip::Desk(n) | Chip::Close(n) => (n != now).then_some(Chip::Desk(n)),
            Chip::New => Some(Chip::New),
        }
    }

    /// What was in the hand goes to its place in that card, and into it.
    fn drop_into(&self, chip: Chip) -> Result<()> {
        let Some(w) = self.hand.as_ref().and_then(|hand| self.of(hand.window)) else { return Ok(()) };
        let (Some(strip), Some(flight)) = (&self.strip, w.flight()) else { return Ok(()) };
        let ((x, y), main) = (self.tables[w.on].corner, self.tables[self.main].corner);
        let at = strip.inside(chip, w.home);
        flight.show(None, 0.0, LANDS.into())?;
        if w.face.is_none() {
            return Ok(()); // (a minimised one has no place there)
        }
        flight.go(Shape { x: at.x + main.0 - x, y: at.y + main.1 - y, ..at }, Swing::like(TRAVEL))
    }

    /// That window is of another desktop now: nothing goes back to it here, or one would be taken there.
    fn forget(&mut self, window: isize) {
        if let Some((_, before)) = self.keyboard.as_mut().filter(|(_, before)| before.0 as isize == window) {
            *before = unsafe { GetShellWindow() };
        }
        self.front = self.front.filter(|front| *front != window);
    }

    /// That window is in that desktop's card.
    fn hands(&mut self, window: isize, to: Id, room: &mut Room) -> Result<()> {
        let app = self.list.card(window).map(|card| card.app.clone());
        let Some(w) = self.windows.iter().find(|w| w.window == window && w.on == self.main && !w.minimized) else { return Ok(()) };
        if let (Some(strip), Some(app), Some(mut kit)) = (&mut self.strip, app, room.on(self.tables[self.main].on)) {
            let at = strip.small(w.home);
            strip.take(to, Little { window, app, at }, &mut kit)?;
        }
        Ok(())
    }

    /// Nothing is in the hand: what was is among the others again, wherever it is now.
    fn put_down(&mut self, room: &mut Room) -> Result<()> {
        let Some(hand) = self.hand.take() else { return Ok(()) };
        unsafe { _ = ReleaseCapture() };
        if let (Some(strip), Some(kit)) = (&mut self.strip, room.on(self.tables[self.main].on)) {
            strip.aim(None, &kit)?;
        }
        let Some(w) = self.of(hand.window) else { return Ok(()) };
        let (table, Some(flight)) = (&self.tables[w.on], w.flight()) else { return Ok(()) };
        flight.visual().Parent()?.Children()?.Remove(flight.visual())?;
        let layer = if w.face.is_some() { &table.faces } else { &table.words };
        layer.visual().Children()?.InsertAtTop(flight.visual())?;
        flight.show(None, 1.0, 160)?;
        w.label.as_ref().map_or(Ok(()), |label| label.way.show(None, 1.0, 160))
    }

    /// The light is under that desktop's card, or under none, if it is that monitor that has them.
    fn light(&mut self, on: HWND, chip: Option<Chip>, room: &mut Room) -> Result<()> {
        match (&mut self.strip, room.on(on)) {
            (Some(strip), Some(kit)) if self.tables[self.main].on == on => strip.light(chip, &kit),
            _ => Ok(()),
        }
    }

    /// It fades where it is, for these windows are of a desktop that is left.
    fn depart(&mut self, room: &mut Room) -> Result<()> {
        self.put_down(room)?;
        self.unlock(room)?;
        (self.phase, self.gone) = (Phase::Going, true);
        self.windows.iter_mut().try_for_each(|w| w.fade(0.0).map(|_| w.place = None))?;
        self.bare(room)?;
        self.tables.iter().try_for_each(|t| t.behind(CLEAR, 0.0))?;
        // (Nobody gets the keyboard back: a window of this desktop would bring us back to it.)
        if let Some((_, before)) = &mut self.keyboard {
            *before = unsafe { GetShellWindow() };
        }
        Ok(())
    }

    /// What is typed; and that there is nothing to choose.
    fn find(&mut self, room: &mut Room) -> Result<()> {
        let (typed, any, on) = (self.list.typed(), self.list.cards().len() > 0, &self.tables[self.main]);
        let Some(kit) = room.on(on.on) else { return Ok(()) };
        if any && !on.mac || !typed.is_empty() {
            if self.search.is_none() {
                self.search = Some(Search::new(on.free, if on.mac { on.head - kit.px(plan::AIR - 8.0) } else { kit.px(ABOVE) }, &kit)?);
            }
            if let Some(search) = &mut self.search {
                search.field.write(typed, 0.0, &kit)?;
            }
        } else if let Some(gone) = self.search.take() {
            gone.glass.fade(0.0)?;
            kit.bar.bin(gone);
        }
        let says = match (any, typed.is_empty()) {
            (true, _) => None,
            (_, true) => Some(("\u{E7C4}", crate::say("No open windows", "No hay ventanas abiertas"), crate::say("What you open on this desktop will be here.", "Aquí estará lo que abras en este escritorio."))),
            _ => Some(("\u{E721}", crate::say("No window has that name", "Ninguna ventana se llama así"), crate::say("Titles and apps are looked through.", "Se busca en los títulos y en las aplicaciones."))),
        };
        // (What it says changes with whether something is typed: told anew.)
        if self.none.as_ref().map(|none| none.what) != says.map(|says| says.1) {
            if let Some(gone) = self.none.take() {
                gone.glass.fade(0.0)?;
                kit.bar.bin(gone);
            }
            if let Some((sign, what, besides)) = says {
                self.none = Some(Said::new(sign, what, besides, on.room(kit.bar.screen.scale), &kit)?);
            }
        }
        Ok(())
    }

    /// What shows is other than it was: all in its place, and marked.
    fn settled(&mut self, room: &mut Room) -> Result<()> {
        self.dress(room)?;
        self.lay(room)?;
        self.names(room)?;
        self.find(room)?;
        (self.still, self.pressed) = (None, None); // (what came under the pointer now was not chosen with it)
        self.mark(TRAVEL, room)
    }

    /// The one chosen is marked, on whatever monitor it is. The mark goes to it on those springs: the windows' own, if these move too.
    fn mark(&mut self, swing: (f32, f32), room: &mut Room) -> Result<()> {
        self.dress(room)?;
        let chosen = self.list.chosen().and_then(|card| self.of(card.window)).and_then(|w| Some((w.on, w.place?)));
        for (n, table) in self.tables.iter().enumerate() {
            let (Some(kit), here) = (room.on(table.on), chosen.filter(|c| c.0 == n)) else { continue };
            let Some((_, place)) = here else {
                table.mark.show(0.0, 100)?;
                table.cross.fade(0.0)?;
                continue;
            };
            let around = |p: Cell, by: f32| Shape { x: p.x - by, y: p.y - by, w: p.w + 2.0 * by, h: p.h + 2.0 * by, r: kit.bar.round(PICTURE) + by };
            let (at, cross) = (if table.mac { around(place.picture, kit.px(OUT)) } else { shape(place.cell, kit.bar.round(ROUND)) }, cross_at(place, &kit));
            if table.mark.seen() == 0.0 {
                table.mark.put(at)?;
                table.cross.put(cross.x, cross.y)?;
            } else {
                table.mark.go_as(at, Swing::like(swing))?;
                table.cross.slide_as(cross.x, cross.y, Swing::like(swing))?;
            }
            table.mark.show(1.0, 120)?;
            table.cross.fade(if table.mac { 0.0 } else { 1.0 })?;
        }
        let chosen = self.list.chosen().map(|card| card.window);
        self.windows.iter().filter(|w| self.tables[w.on].mac && w.place.is_some()).try_for_each(|w| w.told(chosen == Some(w.window)))
    }

    /// What is at that point of table `t`.
    fn spot(&self, t: usize, x: f32, y: f32, room: &mut Room) -> Spot {
        let Some(kit) = room.on(self.tables[t].on) else { return Spot::Nothing };
        if t == self.main {
            if let Some(chip) = self.strip.as_ref().and_then(|strip| strip.spot(x, y, &kit)) {
                return chip.map_or(Spot::Glass, Spot::Chip);
            }
            if [self.search.as_ref().map(|s| &s.glass), self.none.as_ref().map(|n| &n.glass)].into_iter().flatten().any(|glass| within(glass.to(), x, y)) {
                return Spot::Glass;
            }
        }
        // (The X first: it may be over the edge of its cell.)
        let marked = self.list.chosen().and_then(|card| self.of(card.window)).filter(|w| w.on == t && !self.tables[t].mac);
        if let Some((w, place)) = marked.and_then(|w| Some((w, w.place?)))
            && within(cross_at(place, &kit), x, y)
        {
            return Spot::Cross(w.window);
        }
        let over = |w: &&Window| w.on == t && w.place.is_some_and(|p| within(shape(p.cell, 0.0), x, y));
        self.windows.iter().find(over).map_or(Spot::Nothing, |w| Spot::Window(w.window))
    }

    fn behind(&self, on: bool) -> Result<()> {
        self.tables.iter().try_for_each(|t| t.behind(if on { 0 } else { CLEAR }, if on { 1.0 } else { 0.0 }))
    }

    /// What there is besides the windows goes, or is back.
    fn besides(&self, on: bool, room: &mut Room) -> Result<()> {
        let Some(kit) = room.on(self.tables[self.main].on) else { return Ok(()) };
        self.strip.as_ref().map_or(Ok(()), |strip| strip.show(on, &kit))?;
        [self.search.as_ref().map(|s| &s.glass), self.none.as_ref().map(|n| &n.glass)].into_iter().flatten().try_for_each(|glass| show(glass, on, &kit))
    }

    /// Nothing but the pictures is left.
    fn bare(&mut self, room: &mut Room) -> Result<()> {
        for table in &self.tables {
            table.mark.show(0.0, 90)?;
            table.cross.fade(0.0)?;
        }
        self.besides(false, room)?;
        self.windows.iter().filter_map(|w| w.label.as_ref()).try_for_each(|label| label.way.show(None, 0.0, 100))
    }

    /// Every picture goes back over its window, `to` on top, and then what hides these clears.
    fn leave(&mut self, to: Option<isize>, room: &mut Room) -> Result<()> {
        self.put_down(room)?;
        (self.phase, self.errand, self.lands) = (Phase::Going, None, false);
        self.unlock(room)?;
        self.bare(room)?;
        for w in &mut self.windows {
            let was = w.place.take();
            let Some(face) = &w.face else {
                // One with no picture that is gone to grows a little on its way out; Windows brings it.
                if let Some((plate, place)) = w.label.as_ref().and_then(|l| Some((&l.plate.as_ref()?.0, was?))).filter(|_| to == Some(w.window)) {
                    let (at, by) = (plate.to(), (place.picture.w * 0.03).round());
                    plate.go_as(Shape { x: at.x - by, y: at.y - by, w: at.w + 2.0 * by, h: at.h + 2.0 * by, r: at.r }, Swing::like(TRAVEL))?;
                }
                continue;
            };
            // (It may have been moved meanwhile.)
            let table = &self.tables[w.on];
            if let Some(bar) = room.bars.iter().find(|b| b.screen.input() == table.on) {
                w.home = home(w.window, bar).filter(|_| !w.minimized).unwrap_or(w.home);
            }
            if to == Some(w.window) {
                let faces = table.faces.visual().Children()?;
                faces.Remove(face.visual())?;
                faces.InsertAtTop(face.visual())?;
            }
            face.whole(90)?;
            w.fine = false;
            face.go(w.home, Swing::like(TRAVEL))?;
            if was.is_none() {
                face.show(None, 1.0, 120)?;
            }
        }
        self.behind(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_task_view::{DOOR, made, put};
    use lumbak_compose::{Screen, Shot, Sound, ball, shaded, shot, shots};
    use lumbak_core::settings::Look;
    use lumbak_platform::desks::Far;
    use std::cell::{Cell as Slot, RefCell};
    use std::sync::mpsc::channel;
    use windows::UI::Composition::{ContainerVisual, Visual};
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP};
    use windows::core::{Interface, w};

    /// Where each made-up window is on its monitor and how big, in parts of a hundred of it.
    const PLACES: [(i32, i32, i32, i32); 7] = [(0, 0, 100, 96), (8, 10, 62, 70), (60, 4, 34, 88), (20, 40, 56, 40), (4, 50, 30, 38), (30, 6, 66, 60), (70, 60, 18, 24)];
    const TITLES: [&str; 5] = ["Trip to Lisbon", "Weekly report, with a title that is much too long for the little there is of it", "Notes", "Budget", "Música para el viaje"];

    thread_local! {
        /// The wallpaper there is: none at all, one of colours, a white one.
        static PAPER: Slot<usize> = const { Slot::new(0) };
        /// How big the monitor is, and the windows there are said to be once something was done with the desktops.
        static SIZE: Slot<(i32, i32)> = const { Slot::new((0, 0)) };
        static THERE: RefCell<Vec<Win>> = const { RefCell::new(Vec::new()) };
        /// How long painting the pages took, which nobody does but here.
        static PAINTING: Slot<Duration> = const { Slot::new(Duration::ZERO) };
    }

    /// In place of a window's live picture: a page of one colour with a bar on top and some lines, so many times its size.
    fn page(dc: &Context, window: isize, at: Shape, by: f32) -> Result<()> {
        let tint = [(236, 239, 244), (46, 52, 64), (250, 244, 230), (30, 64, 92), (226, 240, 232)][window as usize / 2 % 5];
        let (paper, ink) = (Color { A: 255, R: tint.0, G: tint.1, B: tint.2 }, Color { A: 70, R: 128, G: 128, B: 128 });
        fill(dc, at, paper)?;
        fill(dc, Shape { h: 34.0 * by, ..at }, ink)?;
        (0..((at.h / by - 60.0) / 26.0).max(0.0) as i32).try_for_each(|n| fill(dc, Shape { x: at.x + 24.0 * by, y: at.y + (54.0 + 26.0 * n as f32) * by, w: at.w * [0.8, 0.62, 0.74, 0.4][n as usize % 4], h: 9.0 * by, r: 4.0 * by }, ink))
    }

    pub fn drawn(window: isize, home: Shape, kit: &Kit) -> Result<Flight> {
        let started = Instant::now();
        let surface = Surface::new(kit.painter, home.w as u32, home.h as u32)?;
        surface.paint(|dc| page(dc, window, Shape { x: 0.0, y: 0.0, ..home }, 1.0))?;
        PAINTING.set(PAINTING.get() + started.elapsed());
        // (Over the shadow, as Windows' own are. On a visual of its own, for the surface takes its with it.)
        let comp = surface.visual().Compositor()?;
        let (holder, shown) = (comp.CreateContainerVisual()?, comp.CreateSpriteVisual()?);
        shown.SetBrush(&surface.visual().Brush()?)?;
        shown.SetSize(surface.visual().Size()?)?;
        holder.Children()?.InsertAtTop(&shown)?;
        Flight::carry(kit.painter, &holder, home)
    }

    pub fn small_window(mini: &Mini, window: isize, at: Shape, kit: &Kit) -> Result<Option<Surface>> {
        let surface = Surface::new(kit.painter, at.w as u32, at.h as u32)?;
        surface.paint(|dc| page(dc, window, Shape { x: 0.0, y: 0.0, ..at }, 0.09))?;
        surface.place(at.x, at.y)?;
        mini.hold(surface.visual())?;
        surface.enter(0.0, 0.0)?;
        Ok(Some(surface))
    }

    /// The desktop's wallpaper.
    fn paper(dc: &Context, (w, h): (f32, f32), which: usize) -> Result<()> {
        let all = Shape { x: 0.0, y: 0.0, w, h, r: 0.0 };
        let of = |rgb: u32| Color { A: 255, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 };
        if which == 2 {
            return fill(dc, all, WHITE);
        }
        shaded(dc, all, &[(0.0, of(0x1B2A6B)), (0.55, of(0x7A3E9D)), (1.0, of(0xF08A5D))])?;
        ball(dc, Shape { x: w * 0.58, y: h * 0.12, w: h * 0.7, h: h * 0.7, r: h * 0.35 }, (0.3, 0.3), &[(0.0, of(0xFFD37A)), (1.0, of(0xE8505B))])?;
        ball(dc, Shape { x: w * 0.06, y: h * 0.5, w: h * 0.8, h: h * 0.8, r: h * 0.4 }, (0.3, 0.3), &[(0.0, of(0x5CC8E8)), (1.0, of(0x2456A8))])
    }

    pub struct Painted(Surface);

    impl Painted {
        pub fn new(painter: &Painter, (w, h): (f32, f32)) -> Option<Self> {
            let which = Some(PAPER.get()).filter(|n| *n > 0)?;
            let surface = Surface::new(painter, w as u32, h as u32).ok()?;
            surface.paint(|dc| paper(dc, (w, h), which)).ok()?;
            Some(Painted(surface))
        }

        pub fn visual(&self) -> &windows::UI::Composition::SpriteVisual {
            self.0.visual()
        }

        pub fn show(&self, _: Option<f32>, opacity: f32, wait: i64, _: i64) -> Result<()> {
            self.0.fade_after(wait as u32, opacity)
        }
    }

    pub fn small_wall(mini: &Mini, kit: &Kit) -> Result<Option<Surface>> {
        let size = mini.visual().Size()?;
        let Some(wall) = Painted::new(kit.painter, (size.X, size.Y)) else { return Ok(None) };
        mini.ground(wall.visual())?;
        wall.0.enter(0.0, 0.0)?;
        Ok(Some(wall.0))
    }

    /// What there is on the desktops not in use: a window more on each, and those with a wallpaper of their own have it green.
    fn look(desks: &Desks, _: isize, px: u32) -> Option<Receiver<Found>> {
        let ((tell, told), (w, h)) = (channel(), SIZE.get());
        let far = |desk: usize, n: usize| {
            let (x, y, wide, high) = PLACES[(desk + n + 1) % PLACES.len()];
            let (left, top) = (-30_000 + x * w / 100, -30_000 + y * h / 100);
            Far { desk: desks.all[desk].id, window: (2 * n + desk) as isize, app: r"C:\Made up\Quill.exe".into(), at: RECT { left, top, right: left + wide * w / 100, bottom: top + high * h / 100 } }
        };
        let others = (0..desks.all.len()).filter(|n| *n != desks.now);
        tell.send(Found::Windows(others.clone().flat_map(|desk| (0..desk + 1).map(move |n| far(desk, n))).collect())).ok()?;
        for n in others.filter(|n| !desks.as_now(*n)) {
            let bgra = (0..px * px).flat_map(|n| [90, 60 + (n / px * 120 / px) as u8, 40, 255]).collect();
            tell.send(Found::Wall(desks.all[n].id, Icon { w: px, h: px, bgra })).ok()?;
        }
        Some(told)
    }

    struct Desk {
        engine: Engine,
        painter: Painter,
        bars: Vec<Bar>,
        icons: Icons,
        view: TaskView,
        windows: Vec<Win>,
    }

    fn one() -> Desks {
        made(&[None], 0)
    }

    fn three() -> Desks {
        let mut desks = made(&[Some("Work"), None, Some("Home and everything else that isn't work")], 1);
        desks.all[2].wall = Some("another".into());
        desks
    }

    impl Desk {
        fn new(many: usize, (w, h): (i32, i32), scale: f32, desks: fn() -> Desks, chosen: &Settings) -> Result<Desk> {
            let engine = Engine::new()?;
            let painter = Painter::new(&engine)?;
            painter.recolour(crate::accent::all().map(crate::accent::colour))?;
            // (In macOS' look they are two, with the menu bar first.)
            let bar = |chosen: &Settings| {
                let mut screen = Screen::unseen(&engine, w, h, scale)?;
                screen.edge = chosen.edge();
                Bar::new(&engine, &painter, &Sound::new(&painter)?, screen, 10.0, chosen)
            };
            let bars = lumbak_core::mac::worn(chosen).iter().map(bar).collect::<Result<Vec<_>>>()?;
            let made = |n: usize| unsafe {
                let (x, y, wide, high) = PLACES[n % PLACES.len()];
                CreateWindowExW(WINDOW_EX_STYLE::default(), w!("STATIC"), None, WS_POPUP, -30_000 + x * w / 100, -30_000 + y * h / 100, wide * w / 100, high * h / 100, None, None, None, None)
            };
            let windows = (0..many).map(|n| Ok(Win { hwnd: made(n)?.0 as isize, title: TITLES[n % 5].into(), app: format!(r"C:\Made up\{}.exe", ["Quill", "Ledger", "Atlas"][n % 3]), minimized: n % 5 == 3 })).collect::<Result<_>>()?;
            put(desks());
            SIZE.set((w, h));
            let door = Door { look, windows: || THERE.with_borrow(Vec::clone), ..DOOR };
            let view = TaskView { door, ..TaskView::new(true, false) };
            Ok(Desk { engine, painter, bars, icons: Icons::new(), view, windows })
        }

        fn plain(many: usize) -> Result<Desk> {
            Desk::new(many, (1920, 1080), 1.0, one, &Settings::default())
        }

        fn with<T>(&mut self, act: impl FnOnce(&mut TaskView, &mut Room) -> Result<T>) -> Result<T> {
            act(&mut self.view, &mut Room { engine: &self.engine, painter: &self.painter, bars: &mut self.bars, icons: &mut self.icons })
        }

        fn turn(&mut self) -> Result<()> {
            let windows = self.windows.clone();
            self.with(|view, room| view.turn(|| windows, room))
        }

        fn tick(&mut self) -> Result<()> {
            self.with(|view, room| view.tick(room))
        }

        /// It opens, and all of it comes.
        fn open(&mut self) -> Result<()> {
            self.turn()?;
            self.rest()
        }

        /// Until there is nothing more to wait for.
        fn rest(&mut self) -> Result<()> {
            (0..400).try_for_each(|_| if self.view.timer == 0 { Ok(()) } else { self.tick() })?;
            assert_eq!(self.view.timer, 0, "it never rests");
            Ok(())
        }

        /// Where each desktop's card is, and then that of a new one; and the X of the one under the pointer.
        fn cards(&mut self) -> (Vec<Shape>, Option<Shape>) {
            self.with(|view, room| {
                let open = view.open.as_ref().expect("open");
                let kit = room.on(open.tables[0].on).expect("its bar");
                Ok(open.strip.as_ref().expect("made").cards(&kit))
            })
            .expect("no error of its own")
        }

        fn over(&mut self, (x, y): (f32, f32)) -> Result<()> {
            let on = self.bars[0].screen.input();
            (0..2).try_for_each(|n| self.event(Event::Move(on, x + n as f32, y)).map(|_| ()))
        }

        fn marked(&self) -> Shape {
            let strip = self.now().strip.as_ref().expect("made");
            let (at, mark) = (strip.at(), strip.mark());
            Shape { x: mark.x + at.x, y: mark.y + at.y, r: 0.0, ..mark }
        }

        fn ask(&mut self, ask: Ask) -> Result<()> {
            self.with(|view, room| view.ask(ask, room))
        }

        fn event(&mut self, e: Event) -> Result<bool> {
            self.with(|view, room| view.point(&e, room))
        }

        fn click(&mut self, (x, y): (f32, f32)) -> Result<bool> {
            let on = self.bars[0].screen.input();
            Ok(self.event(Event::Press(on, x, y))? | self.event(Event::Click(on, x, y))?)
        }

        fn now(&self) -> &Open {
            self.view.open.as_ref().expect("it is open")
        }

        fn at(&self) -> usize {
            self.now().list.at()
        }

        /// Every window that shows has a place, and its picture and its title go to it; one alone is marked.
        fn holds(&self, what: &str) {
            let open = self.now();
            for w in &open.windows {
                let shows = open.list.cards().any(|card| card.window == w.window);
                assert_eq!(w.place.is_some(), shows, "{what}");
                let (Some(place), Some(label)) = (w.place, &w.label) else { continue };
                assert_eq!((label.way.to().x, label.way.to().y), (place.cell.x + (place.cell.w / 2.0).round(), place.cell.y + place.cell.h - plan::NAME), "{what}");
                assert_eq!(w.face.is_none(), label.plate.is_some(), "{what}: a picture or an icon");
                if let Some(face) = &w.face {
                    assert_eq!((face.to().x, face.to().w), (place.picture.x, place.picture.w), "{what}");
                }
            }
            let marked = open.tables.iter().filter(|t| t.mark.seen() > 0.0).count();
            assert_eq!(marked, open.list.chosen().is_some() as usize, "{what}");
        }

        fn shot(&self, ms: u64) -> Result<Shot> {
            shot(&self.bars[0].screen, ms)
        }
    }

    impl Drop for Desk {
        fn drop(&mut self) {
            self.windows.iter().for_each(|w| unsafe { _ = DestroyWindow(HWND(w.hwnd as _)) });
        }
    }

    fn count(visual: &Visual) -> usize {
        1 + visual.cast::<ContainerVisual>().and_then(|v| v.Children()).map_or(0, |all| all.into_iter().map(|v| count(&v)).sum())
    }

    #[test]
    fn it_stays_until_it_is_told_to_go_and_leaves_nothing() -> Result<()> {
        let mut desk = Desk::plain(6)?;
        desk.turn()?;
        assert!(desk.now().phase == Phase::Coming && desk.now().windows.iter().all(|w| w.label.is_none()), "only the pictures");
        assert!(desk.view.timer != 0);
        desk.tick()?;
        desk.holds("dressed");
        assert!(desk.now().strip.is_none() && desk.now().search.is_none());
        // (The desktops, then a picture at a time is made for its size, then what is in the cards; and then those before go.)
        (0..2).try_for_each(|_| desk.tick())?;
        let pictures = desk.now().windows.iter().filter(|w| w.face.is_some()).count();
        for n in 0..pictures {
            assert!(desk.now().strip.is_some() && desk.now().phase == Phase::Dressed && desk.now().windows.iter().filter(|w| w.fine).count() == n, "{n}");
            desk.tick()?;
        }
        desk.rest()?;
        assert!(desk.now().phase == Phase::Still && desk.view.timer == 0, "at rest nothing waits");
        desk.turn()?;
        assert!(!desk.view.shows() && desk.now().phase == Phase::Going);
        desk.tick()?;
        assert!(desk.view.open.is_none() && desk.view.timer == 0);
        desk.bars[0].tidy();
        Ok(())
    }

    #[test]
    fn what_is_asked_before_the_titles_come_brings_them() -> Result<()> {
        for ask in [Ask::Next, Ask::Type('t'), Ask::Down] {
            let mut desk = Desk::plain(6)?;
            desk.turn()?;
            desk.ask(ask)?;
            assert!(desk.now().phase == Phase::Dressed);
            desk.holds(&format!("{ask:?}"));
        }
        Ok(())
    }

    #[test]
    fn turned_round_on_its_way_out_it_comes_back() -> Result<()> {
        let mut desk = Desk::plain(7)?;
        desk.open()?;
        let was = desk.now().strip.as_ref().map(Strip::at);
        desk.turn()?;
        assert!(!desk.view.shows());
        desk.ask(Ask::Next)?; // (nothing of it: it is going)
        desk.turn()?;
        assert!(desk.view.shows());
        desk.holds("back");
        assert_eq!(desk.now().strip.as_ref().map(Strip::at), was);
        desk.turn()?;
        desk.tick()?;
        assert!(desk.view.open.is_none());
        Ok(())
    }

    #[test]
    fn the_keys_go_about_it_and_the_search_leaves_what_it_finds() -> Result<()> {
        let mut desk = Desk::plain(10)?;
        desk.open()?;
        for n in 1..12 {
            desk.ask(Ask::Next)?;
            assert_eq!(desk.at(), n % 10);
        }
        for ask in [Ask::Down, Ask::Up, Ask::Left, Ask::Right, Ask::Back] {
            desk.ask(ask)?;
            desk.holds(&format!("{ask:?}"));
        }
        for (letter, left) in [('t', 8), ('r', 2), ('z', 0)] {
            desk.ask(Ask::Type(letter))?;
            desk.holds(&format!("with a {letter}"));
            assert_eq!(desk.now().list.cards().len(), left, "{letter}");
        }
        desk.ask(Ask::Pick)?;
        assert!(desk.view.shows() && desk.now().none.is_some(), "nothing to go to");
        (0..5).try_for_each(|_| desk.ask(Ask::Erase))?;
        desk.holds("all of them again");
        assert!(desk.now().list.cards().len() == 10 && desk.now().none.is_none() && desk.now().search.is_some());
        Ok(())
    }

    #[test]
    fn the_rest_close_up_when_one_closes() -> Result<()> {
        let mut desk = Desk::plain(4)?;
        desk.open()?;
        for left in (0..4).rev() {
            let gone = desk.windows.remove(0);
            unsafe { DestroyWindow(HWND(gone.hwnd as _))? };
            let there: Vec<Button> = desk.windows.iter().map(|w| Button { app: w.app.clone(), windows: vec![w.clone()], recent: w.hwnd }).collect();
            desk.with(|view, room| view.heard(&there, room))?;
            assert_eq!(desk.now().windows.len(), left);
            desk.holds(&format!("{left} left"));
        }
        assert!(desk.now().none.is_some() && desk.now().search.is_none(), "it says that there are none");
        Ok(())
    }

    #[test]
    fn the_pointer_marks_goes_and_puts_it_away() -> Result<()> {
        let mut desk = Desk::plain(5)?;
        desk.open()?;
        let on = desk.bars[0].screen.input();
        let cell = |desk: &Desk, n: usize| desk.now().windows[n].place.expect("shows").cell;
        let middle = |c: Cell| (c.x + c.w / 2.0, c.y + c.h / 2.0);
        let (x, y) = middle(cell(&desk, 2));
        desk.event(Event::Move(on, x, y))?;
        let was = desk.at();
        assert_ne!(was, 2, "it hasn't moved yet");
        desk.event(Event::Move(on, x + 1.0, y))?;
        assert_eq!(desk.at(), 2);
        // Its X closes it, and only the one marked has it.
        let c = cell(&desk, 2);
        let p = desk.now().windows[2].place.expect("shows").picture;
        assert!(c.w > p.w);
        desk.click((p.x + p.w - 20.0, p.y + 20.0))?;
        assert!(desk.view.shows(), "on its X");
        // Over the bar it is the bar's; and coming back the bar hears that it left.
        assert!(!desk.event(Event::Move(on, 960.0, 1070.0))?);
        assert!(desk.event(Event::Move(on, x, y))?);
        assert!(crate::EVENTS.take().iter().any(|e| matches!(e, Event::Out(h) if *h == on)));
        desk.click(middle(cell(&desk, 1)))?;
        assert!(!desk.view.shows(), "gone to it");
        drop(desk);
        for (at, passes) in [((8.0, 500.0), false), ((960.0, 1070.0), true)] {
            let mut desk = Desk::plain(5)?;
            desk.open()?;
            assert_eq!(desk.click(at)?, !passes);
            assert!(!desk.view.shows(), "{at:?}");
        }
        Ok(())
    }

    fn middle(s: Shape) -> (f32, f32) {
        (s.x + s.w / 2.0, s.y + s.h / 2.0)
    }

    /// The desktops are there with one only, that one marked; and what one is on does nothing to it but what it says.
    #[test]
    fn the_desktops_are_there_with_one_only() -> Result<()> {
        let mut desk = Desk::plain(3)?;
        desk.open()?;
        let (cards, _) = desk.cards();
        assert_eq!((cards.len(), desk.marked()), (2, cards[0]));
        desk.over(middle(cards[0]))?;
        assert_eq!(desk.cards().1, None, "the only one can't be closed");
        assert!(desk.now().windows.iter().all(|w| w.place.is_some_and(|p| p.cell.y + p.cell.h < cards[0].y)), "over a window");
        // Between the glass's edge and a card, and where one types: nothing.
        for at in [(cards[0].x - 4.0, cards[0].y + 9.0), (960.0, 40.0)] {
            desk.click(at)?;
            assert!(desk.view.shows(), "{at:?}");
        }
        desk.click(middle(cards[0]))?;
        assert!(!desk.view.shows() && !desk.now().gone, "to where one is");
        Ok(())
    }

    #[test]
    fn a_desktop_is_gone_to_and_it_opens_anew_there() -> Result<()> {
        let mut desk = Desk::new(3, (1920, 1080), 1.0, three, &Settings::default())?;
        desk.open()?;
        let (cards, _) = desk.cards();
        assert_eq!((cards.len(), desk.marked()), (4, cards[1]));
        desk.click(middle(cards[2]))?;
        assert!(!desk.view.shows() && desk.now().gone && desk.marked() == cards[2]);
        assert_eq!((DOOR.desks)().now, 2);
        // Asked for before it is gone it doesn't turn round: it was of another desktop.
        desk.open()?;
        assert!(desk.view.shows() && !desk.now().gone);
        let (cards, _) = desk.cards();
        assert_eq!(desk.marked(), cards[2]);
        Ok(())
    }

    #[test]
    fn a_new_desktop_is_seen_come_and_then_gone_to() -> Result<()> {
        let mut desk = Desk::plain(3)?;
        desk.open()?;
        let (cards, _) = desk.cards();
        desk.click(middle(cards[1]))?;
        assert!(desk.view.shows() && desk.now().busy());
        desk.ask(Ask::Next)?; // (nothing of it)
        desk.tick()?;
        let (cards, _) = desk.cards();
        assert!(cards.len() == 3 && desk.now().lands && desk.view.shows());
        assert_eq!((desk.marked(), (DOOR.desks)().now), (cards[1], 1));
        desk.tick()?;
        assert!(!desk.view.shows() && desk.now().gone);
        desk.tick()?;
        assert!(desk.view.open.is_none());
        Ok(())
    }

    /// A window is taken by its picture to another desktop's card, or to that of a new one, and one stays where one was. Anywhere else, on the
    /// desktop in use or with Esc, it goes back to its place.
    #[test]
    fn a_window_is_dragged_to_another_desktop() -> Result<()> {
        for (card, many) in [(0, 3), (2, 3), (3, 4), (1, 3)] {
            let mut desk = Desk::new(4, (1920, 1080), 1.0, three, &Settings::default())?;
            desk.open()?;
            let (on, home) = (desk.bars[0].screen.input(), (DOOR.desks)().all[1].id);
            let (taken, from) = desk.now().windows.iter().find(|w| w.face.is_some()).map(|w| (w.window, shape(w.place.unwrap().picture, 0.0))).unwrap();
            let left: Vec<Win> = desk.windows.iter().filter(|w| card == 1 || w.hwnd != taken).cloned().collect();
            THERE.set(left.clone());
            let ((x, y), to) = (middle(from), middle(desk.cards().0[card]));
            desk.event(Event::Press(on, x, y))?;
            desk.event(Event::Move(on, x + 2.0, y))?;
            assert!(desk.now().hand.is_none(), "not yet");
            desk.event(Event::Move(on, x + 40.0, y + 40.0))?;
            assert!(desk.now().hand.is_some());
            desk.event(Event::Move(on, to.0, to.1))?;
            let small = desk.now().of(taken).unwrap().face.as_ref().unwrap().to();
            assert!(within(small, to.0, to.1) && small.w < from.w, "under the pointer: {small:?}");
            desk.event(Event::Click(on, to.0, to.1))?;
            desk.rest()?;
            let desks = (DOOR.desks)();
            assert!(desk.view.shows() && desk.now().hand.is_none() && !desk.now().busy(), "{card}");
            assert_eq!((desks.all.len(), desks.all[desks.now].id, desk.now().windows.len()), (many, home, left.len()), "{card}");
            assert!(desk.now().strip.as_ref().unwrap().has(card, taken), "{card}");
            desk.holds("after a window was dragged");
        }
        Ok(())
    }

    #[test]
    fn esc_puts_back_what_is_in_the_hand() -> Result<()> {
        let mut desk = Desk::plain(3)?;
        desk.open()?;
        let on = desk.bars[0].screen.input();
        for w in 0..3 {
            let (window, from) = (desk.now().windows[w].window, desk.now().windows[w].place.unwrap().picture);
            let (x, y) = middle(shape(from, 0.0));
            desk.over((x, y))?;
            desk.event(Event::Press(on, x, y))?;
            desk.event(Event::Move(on, x + 90.0, y + 90.0))?;
            assert_eq!(desk.now().hand.as_ref().map(|hand| hand.window), Some(window));
            desk.ask(Ask::Cancel)?;
            assert!(desk.view.shows() && desk.now().hand.is_none());
            // (Nor is it a click when the button comes up.)
            desk.event(Event::Click(on, x, y))?;
            assert!(desk.view.shows());
            desk.rest()?;
        }
        Ok(())
    }

    /// Any of them closes from its card, and one stays where one was, looking at what there is there now.
    #[test]
    fn a_desktop_closes_from_its_card() -> Result<()> {
        for (n, ends) in [(0, 0), (1, 0), (2, 1)] {
            let mut desk = Desk::new(3, (1920, 1080), 1.0, three, &Settings::default())?;
            desk.open()?;
            let home = (DOOR.desks)().all[1].id;
            let (cards, _) = desk.cards();
            desk.over(middle(cards[n]))?;
            let cross = desk.cards().1.expect("it has its X");
            assert!(within(cards[n], cross.x, cross.y) && within(cards[n], cross.x + cross.w, cross.y + cross.h));
            // (Its windows came here: one more there is.)
            let kept: Vec<Win> = desk.windows[..2].to_vec();
            THERE.set(kept);
            desk.click(middle(cross))?;
            for _ in 0..8 {
                if !desk.now().busy() {
                    break;
                }
                desk.tick()?;
            }
            let desks = (DOOR.desks)();
            assert!(desk.view.shows() && !desk.now().busy() && desks.all.len() == 2 && desks.now == ends, "{n}: {desks:?}");
            assert!(n == 1 || desks.all[desks.now].id == home, "{n}");
            desk.rest()?;
            let (cards, cross) = desk.cards();
            assert_eq!((cards.len(), desk.marked(), cross), (3, cards[ends], None), "{n}");
            assert_eq!(desk.now().windows.len(), 2);
            desk.holds("after a desktop closed");
        }
        Ok(())
    }

    /// One that opens meanwhile comes into it, and what was chosen still is.
    #[test]
    fn one_that_opens_has_its_place() -> Result<()> {
        let mut desk = Desk::plain(5)?;
        let late = desk.windows.pop().expect("five");
        desk.open()?;
        desk.ask(Ask::Next)?;
        let chosen = desk.now().list.chosen().map(|card| card.window);
        desk.windows.push(late);
        let there: Vec<Button> = desk.windows.iter().map(|w| Button { app: w.app.clone(), windows: vec![w.clone()], recent: w.hwnd }).collect();
        desk.with(|view, room| view.heard(&there, room))?;
        assert!(desk.now().windows.len() == 5 && desk.now().windows.iter().all(|w| w.label.is_some()));
        assert_eq!(desk.now().list.chosen().map(|card| card.window), chosen);
        desk.holds("one more");
        desk.rest()
    }

    /// However many there are and wherever the bar is, everything fits beside it.
    #[test]
    fn it_fits_wherever_the_bar_is() -> Result<()> {
        for look in [Look::Islands, Look::Windows10] {
            for position in [Edge::Bottom, Edge::Top, Edge::Left, Edge::Right] {
                let mut desk = Desk::new(12, (1920, 1080), 1.25, three, &Settings { look, position, ..Settings::default() })?;
                desk.open()?;
                let free = desk.now().tables[0].free;
                assert!(free.w * free.h > 1920.0 * 1080.0 * 0.85, "{look:?} {position:?}: {free:?}");
                let (cards, _) = desk.cards();
                for w in &desk.now().windows {
                    let c = w.place.expect("shows").cell;
                    assert!(within(free, c.x, c.y) && within(free, c.x + c.w - 1.0, c.y + c.h - 1.0), "{look:?} {position:?}: {c:?} in {free:?}");
                    assert!(c.y + c.h < cards[0].y && c.y > free.y + 58.0 * 1.25, "{look:?} {position:?}: {c:?} is over the desktops or under what is typed");
                }
                assert!(cards.iter().all(|c| within(free, c.x, c.y) && within(free, c.x + c.w, c.y + c.h)));
            }
        }
        Ok(())
    }

    /// Few visuals for each window, and no time of the loop's. (Its live pictures can't be counted here: Windows adds two
    /// visuals to each, and what it takes to make them is only seen with `--timing`.)
    #[test]
    fn it_opens_in_no_time() -> Result<()> {
        let visuals = |desk: &Desk| count(&desk.now().tables[0]._stage.visual().cast::<Visual>().expect("one"));
        let mut none = Desk::plain(0)?;
        none.open()?;
        let besides = visuals(&none);
        drop(none);
        let mut desk = Desk::plain(12)?;
        let (mut turn, mut dress, mut strip) = (f64::MAX, f64::MAX, f64::MAX);
        for _ in 0..5 {
            let started = Instant::now();
            PAINTING.set(Duration::ZERO);
            desk.turn()?;
            turn = turn.min((started.elapsed() - PAINTING.get()).as_secs_f64() * 1e3);
            let started = Instant::now();
            desk.tick()?;
            dress = dress.min(started.elapsed().as_secs_f64() * 1e3);
            let started = Instant::now();
            desk.tick()?;
            strip = strip.min(started.elapsed().as_secs_f64() * 1e3);
            // (Less the page painted in each, that is in place of Windows' own.)
            let pages = desk.windows.iter().filter(|w| !w.minimized).count();
            let each = (visuals(&desk) - besides - pages) as f32 / 12.0;
            eprintln!("12 windows: {turn:.1} ms to open (without Windows' pictures), {dress:.1} the titles, {strip:.1} the desktops; {each} visuals each, {besides} besides");
            assert!(each <= 4.0, "{each}");
            desk.turn()?;
            desk.tick()?;
            desk.bars[0].tidy();
        }
        assert!(turn < 60.0 && dress < 60.0 && strip < 60.0, "{turn}, {dress} and {strip} ms");
        Ok(())
    }

    /// Nothing is said of these: they are for somebody to look at, with a folder in `LUMBAK_SHOTS`.
    fn looks() -> bool {
        std::env::var_os("LUMBAK_SHOTS").is_some()
    }

    fn many(scale: f32, size: (i32, i32), paper: usize) -> Result<()> {
        PAPER.set(paper);
        for many in if looks() { &[0, 1, 2, 5, 12, 30][..] } else { &[] } {
            let mut desk = Desk::new(*many, size, scale, if many % 2 == 0 { three } else { one }, &Settings::default())?;
            desk.open()?;
            desk.ask(Ask::Next)?;
            let keep = |desk: &Desk, what: &str| -> Result<()> {
                desk.shot(700)?.keep(&format!("view-{}-{what}", (scale * 100.0) as i32)).expect("written");
                Ok(())
            };
            keep(&desk, &many.to_string())?;
            if *many == 12 {
                "tri".chars().try_for_each(|letter| desk.ask(Ask::Type(letter)))?;
                keep(&desk, "typed")?;
                desk.ask(Ask::Type('q'))?;
                keep(&desk, "none")?;
            }
        }
        Ok(())
    }

    #[test]
    fn it_can_be_looked_at() -> Result<()> {
        many(1.0, (1920, 1080), 1)
    }

    #[test]
    fn and_at_125() -> Result<()> {
        many(1.25, (2560, 1440), 2)
    }

    #[test]
    fn and_at_150() -> Result<()> {
        many(1.5, (1920, 1200), 1)
    }

    /// Of every look, with the bar at each edge, and on monitors of other shapes; with the pointer on a desktop.
    #[test]
    fn and_in_other_ways() -> Result<()> {
        let settings = |look, position, liquid| Settings { look, position, islands_glass: if liquid { lumbak_core::settings::Glass::Liquid } else { lumbak_core::settings::Glass::default() }, ..Settings::default() };
        let all = [
            ("liquid", (1920, 1080), settings(Look::Islands, Edge::Bottom, true), 1),
            ("top", (1920, 1080), settings(Look::Islands, Edge::Top, false), 1),
            ("left", (1920, 1080), settings(Look::Islands, Edge::Left, false), 2),
            ("windows10", (1920, 1080), settings(Look::Windows10, Edge::Bottom, false), 1),
            ("windows7", (1920, 1080), settings(Look::Windows7, Edge::Bottom, false), 1),
            ("vista", (1920, 1080), settings(Look::WindowsVista, Edge::Bottom, false), 1),
            ("macos", (1920, 1080), settings(Look::Macos, Edge::Bottom, false), 1),
            ("upright", (1080, 1920), settings(Look::Islands, Edge::Bottom, false), 1),
            ("small", (1366, 768), settings(Look::Islands, Edge::Bottom, false), 0),
            ("wide", (3440, 1440), settings(Look::Islands, Edge::Bottom, false), 1),
        ];
        for (name, size, chosen, paper) in all.iter().filter(|_| looks()) {
            PAPER.set(*paper);
            let mut desk = Desk::new(8, *size, 1.0, three, chosen)?;
            desk.open()?;
            let (cards, _) = desk.cards();
            desk.over(middle(cards[0]))?;
            desk.shot(700)?.keep(&format!("other-{name}")).expect("written");
        }
        Ok(())
    }

    /// In macOS' look each window is there once though there are two bars, beside both; its name is seen only on the one chosen, and the minimised ones are left out.
    #[test]
    fn as_macos_has_it() -> Result<()> {
        for position in [Edge::Bottom, Edge::Left] {
            let mut desk = Desk::new(8, (1920, 1080), 1.0, three, &Settings { look: Look::Macos, position, ..Settings::default() })?;
            desk.open()?;
            let open = desk.now();
            assert_eq!((open.tables.len(), open.windows.len(), open.list.cards().len()), (1, 7, 7));
            let (free, (cards, _)) = (open.tables[0].free, desk.cards());
            assert!(free.w * free.h < 1920.0 * 1080.0 * 0.95 && cards[0].y < 200.0, "{free:?}");
            for w in &desk.now().windows {
                let c = w.place.expect("shows").cell;
                assert!(within(free, c.x, c.y) && within(free, c.x + c.w - 1.0, c.y + c.h - 1.0) && c.y > cards[0].y + cards[0].h, "{position:?}: {c:?} in {free:?}");
            }
            desk.ask(Ask::Next)?;
            desk.ask(Ask::Type('t'))?;
            assert!(desk.now().search.is_some());
        }
        Ok(())
    }

    /// The way in, out, and what is done with the desktops, moment by moment.
    #[test]
    fn its_ways_can_be_looked_at() -> Result<()> {
        if !looks() {
            return Ok(());
        }
        PAPER.set(1);
        let mut desk = Desk::new(7, (1920, 1080), 1.0, three, &Settings::default())?;
        let take = |desk: &Desk, what: &str, at: &[u64]| -> Result<()> {
            for (n, shot) in shots(&desk.painter, &[&desk.bars[0].screen], at)?.iter().enumerate() {
                shot.keep(&format!("way-{what}-{n}")).expect("written");
            }
            Ok(())
        };
        desk.turn()?;
        take(&desk, "in-a", &[16, 60])?;
        desk.tick()?;
        desk.tick()?;
        take(&desk, "in-b", &[40, 120, 500])?;
        desk.rest()?;
        desk.ask(Ask::Type('r'))?;
        take(&desk, "typing", &[60, 160, 500])?;
        desk.ask(Ask::Erase)?;
        desk.rest()?;
        let (cards, _) = desk.cards();
        desk.click(middle(cards[3]))?;
        desk.tick()?;
        take(&desk, "new", &[40, 120, 350])?;
        desk.tick()?;
        take(&desk, "gone", &[40, 120, 250])?;
        put(three());
        desk.open()?;
        let (cards, _) = desk.cards();
        desk.over(middle(cards[0]))?;
        let cross = desk.cards().1.expect("its X");
        THERE.set(desk.windows.clone());
        desk.click(middle(cross))?;
        desk.shot(600)?;
        while desk.now().busy() {
            desk.tick()?;
        }
        take(&desk, "close", &[40, 120, 500])?;
        desk.rest()?;
        desk.ask(Ask::Next)?;
        desk.ask(Ask::Pick)?;
        take(&desk, "out", &[30, 100, 200, 330])
    }
}
