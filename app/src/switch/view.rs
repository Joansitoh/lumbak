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
mod window;
mod table;
mod open;
mod strip;

use window::{Window, big, cross_at, live, small_wall, small_window, title};
use table::{Said, Search, Table, edges, free};
use open::Open;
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
        TaskView { open: None, timer: 0, trial, timing, door: if trial { crate::trial::task_view::DOOR } else { WINDOWS } }
    }

    /// It is there, and not on its way out.
    pub fn shows(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.phase != Phase::Going)
    }

    fn wait(&mut self, ms: u32) {
        super::ring(&mut self.timer, ms);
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
        if !open.tables[t].free.has(x, y) {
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

#[cfg(test)]
mod tests;
