//! The window switcher: what comes up while Alt is held after Alt+Tab, on a glass of its own in the middle of the
//! monitor the pointer is on or, docked (`alt_tab_docked`), out of the bar there as one more of its islands. What the
//! keys ask is decided in `lumbak_core::switch`, on the hook's thread, and which windows there are to choose in
//! `lumbak_core::choose`; here it is done and shown.
//!
//! It never takes the keyboard: the window in front keeps it until another is brought. Each window is a piece of
//! its own ([`Seat`]), painted when it comes and again only if its place has another size. When the search leaves some
//! out they fade, and the rest go to their new places on springs, as the mark on the one chosen does ([`Plate`]).
//! The name under the icons and the picture beside the list are made anew, for they say something else.
//!
//! One of its looks is of another make, windows stacked in depth with no panel around them: `carousel`.
//!
//! Put away, nothing of it is left but the order the windows were used in.
//!
//! The task view (Win+Tab) and the charms (Win+C) are other things, but made of the same ones: `view`, `charms`.
mod pieces;
mod open;
mod carousel;
pub mod charms;
pub mod view;

use pieces::{Face, Field, lit, shape, small, told};
pub use pieces::emblem;
use open::{Held, Open, View, close_box};
use crate::accent;
use crate::bar::{Bar, COMES, GOES, Icons, WHITE};
use crate::{Event, trial::switch as fake_switch};
use carousel::Carousel;
use lumbak_compose::{Coat, Context, DOWN, Engine, Glass, Painter, Piece, Plate, Result, Shape, Stand, Surface, Swing, Text, Thumb, Tint, fill, leave, picture};
use lumbak_core::choose::{self, Card, List};
use lumbak_core::mac;
use lumbak_core::settings::{AltTab, AltTabBehind, Look, Settings};
use lumbak_core::switch::{self, Ask, Cell, Hint, How, Lay, Takes, Used, Ways};
use lumbak_platform::icons::Icon;
use lumbak_platform::keys as hook;
use lumbak_platform::wins::{self, Button, Win};
use std::time::{Duration, Instant};
use windows::UI::Color;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetForegroundWindow, GetShellWindow, KillTimer, SetForegroundWindow, SetTimer};

/// Alt held this long shows it. A quick Alt+Tab is over before and draws nothing: half a fade that turns around is
/// a flash. (v1 waited 90 ms.)
const SHOW: u32 = 30;
/// How often it looks, while it shows, whether Alt is still down: the lock screen, a UAC prompt or a
/// hook that was late may keep its release from us, and none of them tells.
const LOOK: u32 = 150;
/// So long after the window chosen was brought, the keyboard goes back to who had it if that one didn't take it.
const BACK: u32 = 300;
/// The most of the monitor it takes, across and down.
const MOST: (f32, f32) = (0.82, 0.8);
/// Darker than a pill's glass: there is a lot to read on it.
const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
/// How much of the accent there is under the one chosen.
const MARK: u8 = 96;
/// Under the chosen icon in macOS' look, whose switcher has nothing of the accent.
const PLAIN: Color = Color { A: 52, ..WHITE };
/// Over the screen behind it, if it is to be darker: as when a window is looked at from the previews.
const DIM: Color = Color { A: 120, R: 0, G: 0, B: 0 };
/// Under what is typed, and under a key's name.
const RAISED: Color = Color { A: 24, ..WHITE };
/// In Windows Vista's band: under the one chosen, and what is written there.
const CHOSEN: Coat = Coat { ramp: &[(0.0, Color { A: 150, R: 0xD8, G: 0xF4, B: 0xFF }), (0.3, Color { A: 110, R: 0x6C, G: 0xC8, B: 0xF0 }), (1.0, Color { A: 215, R: 0x28, G: 0xB4, B: 0xF0 })], to: DOWN, line: Color { A: 220, R: 0x10, G: 0x4A, B: 0x6C }, inner: Color { A: 235, R: 0xE4, G: 0xFA, B: 0xFF }, page: None };
const INK: Color = Color { A: 255, R: 12, G: 16, B: 20 };
const TITLE: f32 = 16.0;
/// A cell's corners; the glass's run along with them.
const ROUND: f32 = 16.0;
/// The corners of Windows Vista's band.
const BAND: f32 = 5.0;
/// A picture's corners.
const PICTURE: f32 = 9.0;
/// An icon where there should be a picture.
const BIG: f32 = 64.0;
/// What is typed: how wide and how high, and where the letters start.
const FIELD: (f32, f32) = (300.0, 32.0);
const LETTERS: f32 = 36.0;
/// The line of keys: how high, what is around a key's name and after it, and from one to the next.
const KEY: f32 = 22.0;
const PAD: f32 = 7.0;
const APART: f32 = 18.0;
/// How the mark steps from one window to the next: quick, for it is used all day long.
const STEP: (f32, f32) = (0.92, 0.028);
/// The rest closing in, as `Surface::slide` goes.
const CLOSES: (f32, f32) = (0.92, 0.038);
/// One thing takes another's place in this long, ms.
const CROSS: u32 = 200;
/// How many of the names or pictures that gave way are kept while they fade. (Tab held down brings thirty a second:
/// the fifth before has hardly come in when it is let go.)
const FADING: usize = 4;
/// For so long after it is let go of the monitor is drawn anew at each frame, ms: past the end of its fading, by a good few.
const CLEARS: i64 = 340;

/// What it is made with and on.
pub struct Room<'a> {
    pub engine: &'a Engine,
    pub painter: &'a Painter,
    pub bars: &'a mut [Bar],
    pub icons: &'a mut Icons,
}

impl Room<'_> {
    /// The same on one bar's monitor: the one with that window.
    fn on(&mut self, on: HWND) -> Option<Kit<'_>> {
        let bar = self.bars.iter_mut().find(|b| b.screen.input() == on)?;
        Some(Kit { engine: self.engine, painter: self.painter, bar, icons: self.icons, pictures: Duration::ZERO })
    }
}

/// The keyboard is for ours from now on: the first is our window, the second who had it.
fn take_keyboard((ours, before): &mut (HWND, HWND)) {
    // (Turned round after another window was brought, it is that one's.)
    let front = hook::front();
    if front != *ours && !front.is_invalid() && !wins::start_in_front() {
        *before = front;
    }
    hook::insist(*ours);
}

/// It goes back to who had it, if it is still ours. (Closed meanwhile, to the desktop.)
fn give_keyboard((ours, before): (HWND, HWND)) {
    unsafe {
        if GetForegroundWindow() == ours {
            _ = SetForegroundWindow(before).as_bool() || SetForegroundWindow(GetShellWindow()).as_bool();
        }
    }
}

struct Kit<'a> {
    engine: &'a Engine,
    painter: &'a Painter,
    bar: &'a mut Bar,
    icons: &'a mut Icons,
    /// How long the pictures have taken.
    pictures: Duration,
}

impl Kit<'_> {
    fn px(&self, v: f32) -> f32 {
        (v * self.bar.screen.scale).round()
    }

    /// The window's live picture in that box, or its icon in the middle of it.
    fn face(&mut self, card: &Card, at: Shape) -> Result<Face> {
        let started = Instant::now();
        let live = Thumb::new(self.engine, &self.bar.screen, card.window, at);
        self.pictures += started.elapsed();
        if let Ok(live) = live {
            return Ok(Face::Live(Box::new(live)));
        }
        let big = self.px(BIG);
        let side = big.min(at.w).min(at.h);
        let surface = Surface::new(self.painter, side as u32, side as u32)?;
        let icon = self.icons.get(&card.app, big as u32);
        surface.paint(|dc| emblem(dc, icon, &card.app, (0.0, 0.0), side, &self.bar.big))?;
        surface.place(at.x + (at.w - side) / 2.0, at.y + (at.h - side) / 2.0)?;
        Ok(Face::Painted(surface))
    }
}

/// The bar on whose monitor it comes up, of these (each one's monitor, and whether it is out of the way), and whether it
/// comes out of it: only if that is wanted (`docked`) and the bar is there to be seen, where the pointer is. A monitor
/// with no bar has it in the middle of the first one's.
fn comes_up(docked: bool, p: POINT, bars: impl Iterator<Item = (RECT, bool)>) -> Option<(usize, bool)> {
    let mut first = None;
    for (n, (r, out)) in bars.enumerate() {
        if p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom {
            return Some((n, docked && !out));
        }
        first = Some((0, false));
    }
    first
}

/// A timer set for `ms` from now, in place of what it had; 0, none.
fn ring(timer: &mut usize, ms: u32) {
    unsafe {
        if *timer != 0 {
            _ = KillTimer(None, *timer);
        }
        *timer = if ms == 0 { 0 } else { SetTimer(None, 0, ms, None) };
    }
}

pub struct Switcher {
    used: Used,
    open: Option<Open>,
    /// The timer that waits to show it and then looks at Alt; 0 with nothing open.
    pub timer: usize,
    /// Nothing is brought to the front: it is said on stderr.
    trial: bool,
    /// Say on stderr how long it takes to be ready.
    timing: bool,
}

/// What the options change before it opens: the keys that are its own (`real`: this copy may take them), and the icons
/// it needs at hand.
pub fn wants(real: bool, chosen: &Settings) -> (Takes, AltTab, u32) {
    let chosen = &*mac::keyed(chosen);
    (if real { Takes::new(chosen) } else { Takes::default() }, chosen.alt_tab, switch::icon(chosen.alt_tab, chosen.alt_tab_size, chosen.look == Look::Macos) as u32)
}

impl Switcher {
    pub fn new(trial: bool, timing: bool) -> Self {
        Switcher { used: Used::default(), open: None, timer: 0, trial, timing }
    }

    /// The open windows changed, or the one in front. One that closed while it shows leaves it, and the rest close up.
    pub fn heard(&mut self, apps: &[Button], room: &mut Room) -> Result<()> {
        let there = |w: isize| apps.iter().any(|b| b.windows.iter().any(|x| x.hwnd == w));
        self.used.front(wins::front(there), there);
        // (Made-up windows are in no list of Windows'.)
        let Some(open) = self.open.as_mut().filter(|_| !(self.trial && fake_switch::on())) else { return Ok(()) };
        if !open.list.keep(there) {
            return Ok(());
        }
        if open.list.is_over() {
            return self.close(room);
        }
        open.changed(room)?;
        self.turns();
        Ok(())
    }

    /// Another is chosen, or others show.
    fn moved(&mut self, room: &mut Room) -> Result<()> {
        if let Some(open) = &mut self.open {
            open.moved(room)?;
        }
        self.turns();
        Ok(())
    }

    /// The carousel wants to be told when it is halfway, and as it opens.
    fn turns(&mut self) {
        if let Some(ms) = self.carousel().and_then(|c| c.wants()) {
            self.wait(ms);
        }
    }

    fn carousel(&mut self) -> Option<&mut Carousel> {
        self.open.as_mut()?.view.as_mut()?.carousel.as_mut()
    }

    /// Have at hand the icons that the switcher shows of these apps, so that none comes late. (Read once each, off
    /// the loop: `Icons::fetch`.)
    pub fn prepare(&self, chosen: &Settings, apps: &[Button], bars: &[Bar], icons: &mut Icons) {
        let chosen = &*mac::keyed(chosen);
        let icon = switch::icon(chosen.alt_tab, chosen.alt_tab_size, chosen.look == Look::Macos);
        let sizes: &[f32] = match chosen.alt_tab {
            AltTab::Windows => return,
            AltTab::Icons => &[icon],
            _ => &[icon, BIG],
        };
        for app in apps.iter().filter(|b| !b.windows.is_empty()) {
            for bar in bars {
                for size in sizes {
                    _ = icons.get(&app.app, (size * bar.screen.scale).round() as u32);
                }
            }
        }
    }

    /// An icon came that wasn't there when it was painted.
    pub fn refresh(&self, room: &mut Room) -> Result<()> {
        let Some((open, view)) = self.open.as_ref().and_then(|o| Some((o, o.view.as_ref()?))) else { return Ok(()) };
        let Some(mut kit) = room.on(view.on) else { return Ok(()) };
        if let Some(carousel) = &view.carousel {
            carousel.refresh(open, &mut kit)?;
        }
        for seat in &view.held.seats {
            if let Some(card) = open.list.cards().find(|c| c.window == seat.window) {
                open.paint(&seat.words, card, &seat.title, seat.cell, &mut kit)?;
            }
        }
        Ok(())
    }

    /// What the keys ask. `windows` is called if it opens: those there are now.
    pub fn ask(&mut self, ask: Ask, chosen: &Settings, windows: impl FnOnce() -> Vec<Win>, room: &mut Room) -> Result<()> {
        if self.open.is_some() {
            self.answer(ask, room)?;
        } else if matches!(ask, Ask::Next | Ask::Back) {
            match fake_switch::now().filter(|_| self.trial) {
                Some((chosen, windows)) => {
                    let front = windows.first().map(|w| w.hwnd);
                    self.start(ask, &chosen, windows, front);
                }
                None => {
                    let windows = windows();
                    let front = wins::front(|h| windows.iter().any(|w| w.hwnd == h));
                    self.start(ask, chosen, windows, front);
                }
            }
        } // (anything else: it closed meanwhile)
        if self.trial {
            fake_switch::report(self.open.as_ref().map(|o| &o.list));
        }
        Ok(())
    }

    /// The same, with it open.
    fn answer(&mut self, ask: Ask, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        let way = match ask {
            Ask::Next | Ask::Back => {
                open.list.step(if ask == Ask::Next { 1 } else { -1 });
                return self.moved(room);
            }
            Ask::Type(_) | Ask::Erase => {
                open.name();
                open.list.write(if let Ask::Type(c) = ask { Some(c) } else { None });
                open.changed(room)?;
                self.turns();
                return Ok(());
            }
            Ask::Pick => return self.pick(room),
            Ask::Cancel => return self.away(room),
            // The window chosen is asked to close, as its own X would. It leaves when Windows says that it went; one that
            // asks first whether to save stays, with its question.
            Ask::Close => {
                match open.list.chosen().map(|card| card.window) {
                    Some(window) if self.trial => eprintln!("would close: window {window:#x}"),
                    Some(window) => wins::close_window(window),
                    None => {}
                }
                return Ok(());
            }
            // Alt is up and nobody heard it. With the same window in front it was a choice that the hook missed;
            // otherwise somebody else came (a prompt, the lock screen) and took it.
            Ask::Lost if unsafe { GetForegroundWindow() } == open.front => return self.pick(room),
            Ask::Lost => return self.away(room),
            Ask::Left => (-1, 0),
            Ask::Right => (1, 0),
            Ask::Up => (0, -1),
            Ask::Down => (0, 1),
        };
        // Past the end of its row it goes on with the next.
        match open.view.as_ref().and_then(|v| switch::toward(&v.lay.cells, open.list.at(), way)) {
            Some(to) => open.list.choose(to),
            None => open.list.step(way.0 + way.1),
        }
        self.moved(room)
    }

    /// Alt+Tab: the windows as they are now, those the options have in it, the one before this chosen. Nothing shows
    /// yet. `front` is the one of them in front.
    fn start(&mut self, ask: Ask, chosen: &Settings, mut windows: Vec<Win>, front: Option<isize>) {
        let chosen = &*mac::keyed(chosen);
        self.used.sort(&mut windows, front, |w| w.hwnd);
        let app = windows.iter().find(|w| Some(w.hwnd) == front).map(|w| w.app.clone());
        let pointed = if chosen.alt_tab_here { wins::monitor_pointed() } else { 0 };
        let monitor = |w: &Win| if chosen.alt_tab_here { wins::monitor(w.hwnd) } else { 0 };
        let left = windows.into_iter().filter(|w| choose::takes(chosen, w.minimized, monitor(w), pointed));
        let cards = left.map(|w| Card { window: w.hwnd, app: w.app, title: w.title, name: String::new() }).collect();
        let list = List::open(ask, cards, front.zip(app.as_deref()), chosen.alt_tab_apps);
        if list.is_over() {
            hook::switcher_closed();
            return hook::give_back();
        }
        let how = How { style: chosen.alt_tab, size: chosen.alt_tab_size, keys: chosen.alt_tab_keys, typed: false, band: chosen.look == Look::WindowsVista && chosen.alt_tab == AltTab::Pictures, mac: chosen.look == Look::Macos && matches!(chosen.alt_tab, AltTab::Icons | AltTab::Pictures) };
        let dim = chosen.alt_tab_behind == AltTabBehind::Dim;
        self.open = Some(Open { list, how, takes: Takes::new(chosen), apps: chosen.alt_tab_apps, dim, docked: chosen.alt_tab_docked, here: front, front: unsafe { GetForegroundWindow() }, view: None });
        self.wait(SHOW);
    }

    fn wait(&mut self, ms: u32) {
        ring(&mut self.timer, ms);
    }

    /// Its timer rang: it shows, or it looks whether Alt is still down.
    pub fn tick(&mut self, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else {
            self.wait(0);
            hook::give_back();
            return Ok(());
        };
        if !self.trial && !hook::alt_down() {
            hook::switcher_closed();
            return self.answer(Ask::Lost, room);
        }
        if open.view.is_none() {
            let started = Instant::now();
            open.show(room, self.timing.then_some(started))?;
        } else {
            open.heard(room)?;
        }
        self.wait(LOOK);
        self.turns();
        Ok(())
    }

    /// Put it away without the keys having asked: they are told.
    pub fn close(&mut self, room: &mut Room) -> Result<()> {
        if self.open.is_some() {
            hook::switcher_closed();
        }
        self.away(room)
    }

    /// It goes, and nothing else changes: whoever had the keyboard has it. (What the keys asked they know:
    /// told again, late, they would forget the Alt+Tab that came right after it.)
    fn away(&mut self, room: &mut Room) -> Result<()> {
        hook::give_back();
        self.fold(None, room)
    }

    /// The panel goes, shrinking and fading; docked, back into the bar. The carousel goes a little into the window that is
    /// gone to, `to`.
    fn fold(&mut self, to: Option<isize>, room: &mut Room) -> Result<()> {
        self.wait(0);
        let Some(Open { view: Some(view), docked, .. }) = self.open.take() else { return Ok(()) };
        if let Some(bar) = room.bars.iter_mut().find(|b| b.screen.input() == view.on) {
            if docked {
                leave(view.held.stand.visual())?;
            }
            if let Some(carousel) = &view.carousel {
                let r = bar.screen.rect;
                let middle = to.and_then(wins::place).map(|p| ((p.left + p.right) as f32 / 2.0 - r.left as f32, (p.top + p.bottom) as f32 / 2.0 - r.top as f32));
                carousel.leave(docked, middle, bar)?;
            } else {
                if docked && bar.flat() { view.glass.go(bar.dock_from(view.at))? } else { view.glass.go_as(if docked { bar.dock_from(view.at) } else { small(view.at) }, Swing::like(GOES))? }
            }
            view.glass.fade(0.0)?;
            view.dim.as_ref().map_or(Ok(()), |dim| dim.fade(0.0))?;
            // As the last of it goes, Windows gives the screen back to the app under it, and some graphics cards show one of the
            // frames before that for an instant: the switcher, blinking. So a few more are drawn with nothing of it, by a plate over
            // all that nobody can see.
            // (No recording of the screen has it: that is of what is drawn, not of what the card shows.)
            let r = bar.screen.rect;
            let clears = Plate::new(room.painter, Shape { x: 0.0, y: 0.0, w: (r.right - r.left) as f32, h: (r.bottom - r.top) as f32, r: 0.0 }, Color { A: 1, R: 0, G: 0, B: 0 })?;
            bar.screen.over(clears.visual())?;
            clears.show(0.0, CLEARS)?;
            bar.lend(false, false)?;
            bar.bin((view, clears));
        }
        Ok(())
    }

    /// The window chosen comes to the front, and it goes. (It first: while Windows switches, what is asked of
    /// the compositor waits.)
    fn pick(&mut self, room: &mut Room) -> Result<()> {
        // The one that is in front already stays as it is, with whatever dialog of its has the keyboard. (And nothing
        // was found: nothing changes.)
        let to = self.open.as_ref().and_then(|o| Some((o.list.chosen()?.window, o.list.at(), o.here))).filter(|t| Some(t.0) != t.2);
        let into = self.open.as_ref().and_then(|o| Some(o.list.chosen()?.window));
        self.fold(into, room)?;
        match to {
            Some((window, place, _)) if self.trial => eprintln!("would bring: window {window:#x}, number {place} in the list"),
            Some((window, ..)) => {
                // (The right to bring it is ours while the keyboard is: it isn't given back first.)
                wins::activate(window);
                if hook::catching() {
                    self.wait(BACK);
                }
            }
            None => hook::give_back(),
        }
        Ok(())
    }

    /// While it shows, the pointer on its monitor is for it: over a window it chooses it, a click goes there, and
    /// one anywhere else puts it away. False: not its business.
    pub fn point(&mut self, e: &Event, room: &mut Room) -> Result<bool> {
        let Some(open) = &mut self.open else { return Ok(false) };
        let Some(view) = &mut open.view else { return Ok(false) };
        let on = view.on;
        let (style, crosses, scale) = (open.how.style, open.how.crosses(), room.on(on).map_or(1.0, |kit| kit.px(1.0)));
        let at = open.list.at();
        let card = |v: &View, x: f32, y: f32| if let Some(carousel) = &v.carousel { carousel.hit(at, x, y) } else { v.lay.cells.iter().position(|c| x >= v.at.x + c.x && x < v.at.x + c.x + c.w && y >= v.at.y + c.y && y < v.at.y + c.y + c.h) };
        let on_cross = |v: &View, n: usize, x: f32, y: f32| match &v.carousel {
            Some(carousel) => n == at && carousel.on_cross(n, x, y, scale),
            None => n == at && crosses && v.lay.cells.get(n).is_some_and(|c| {
                let ((bx, by, side), cx, cy) = (close_box(style, *c, scale), x - v.at.x - c.x, y - v.at.y - c.y);
                cx >= bx && cx < bx + side && cy >= by && cy < by + side
            }),
        };
        match *e {
            Event::Move(h, x, y) if h == on => {
                // (Windows tells of the pointer when a window comes under it, moved or not.)
                if *view.still.get_or_insert((x, y)) == (x, y) {
                    return Ok(true);
                }
                view.still = Some((f32::MIN, f32::MIN));
                // (Not in the carousel: the one chosen would leave, another come under the pointer, and so on to the end.)
                if let Some(n) = card(view, x, y).filter(|_| view.carousel.is_none()) {
                    open.list.choose(n);
                    open.moved(room)?;
                }
            }
            Event::Press(h, x, y) if h == on => view.pressed = Some(card(view, x, y)),
            Event::Click(h, x, y) if h == on => {
                let up = card(view, x, y);
                match view.pressed.take() {
                    // On its X the window is asked to close, as Delete does, and the switcher stays.
                    Some(Some(n)) if up == Some(n) && on_cross(view, n, x, y) => match open.list.cards().nth(n).map(|card| card.window) {
                        Some(window) if self.trial => eprintln!("would close: window {window:#x}"),
                        Some(window) => wins::close_window(window),
                        None => {}
                    },
                    Some(Some(n)) if up == Some(n) => {
                        open.list.choose(n);
                        open.moved(room)?;
                        hook::switcher_closed();
                        self.pick(room)?;
                    }
                    Some(None) if up.is_none() => self.close(room)?,
                    _ => {}
                }
            }
            Event::Wheel(h, _, _, notches) if h == on => {
                open.list.step(if notches > 0.0 { -1 } else { 1 });
                self.moved(room)?;
            }
            Event::Out(h) | Event::Menu(h, ..) if h == on => {}
            _ => return Ok(false),
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
    const RIGHT: RECT = RECT { left: 1920, top: 0, right: 3840, bottom: 1080 };

    fn at(docked: bool, x: i32, bars: &[(RECT, bool)]) -> Option<(usize, bool)> {
        comes_up(docked, POINT { x, y: 500 }, bars.iter().copied())
    }

    #[test]
    fn docked_it_comes_out_of_the_pointers_bar() {
        assert_eq!(at(true, 2000, &[(LEFT, false), (RIGHT, false)]), Some((1, true)));
    }

    #[test]
    fn a_bar_out_of_the_way_leaves_it_in_the_middle() {
        assert_eq!(at(true, 2000, &[(LEFT, false), (RIGHT, true)]), Some((1, false)));
    }

    #[test]
    fn a_monitor_with_no_bar_has_it_in_the_middle_of_the_first() {
        assert_eq!(at(true, 2000, &[(LEFT, false)]), Some((0, false)));
    }

    #[test]
    fn not_wanted_it_is_never_docked() {
        assert_eq!(at(false, 100, &[(LEFT, false)]), Some((0, false)));
    }

    #[test]
    fn with_no_bar_at_all_there_is_nowhere() {
        assert_eq!(at(true, 100, &[]), None);
    }

    /// macOS': the icons, with a plain mark, over its Dock and out of it; and the pictures.
    #[test]
    fn what_macos_has_can_be_looked_at() -> Result<()> {
        use crate::bar::seen::Seen;
        for (docked, alt_tab) in [(false, AltTab::Icons), (true, AltTab::Icons), (false, AltTab::Pictures)] {
            let chosen = Settings { look: Look::Macos, alt_tab, alt_tab_docked: docked, ..Settings::default() };
            let Seen { bar, painter, mut icons, engine, .. } = Seen::with(lumbak_core::mac::dress(&chosen, lumbak_core::mac::Strip::Dock), 1.0)?;
            let mut bars = [bar];
            let cards = (1..=6).map(|n| Card { window: n, app: Seen::app(n as usize % 5), title: format!("Made-up app {n}"), name: String::new() }).collect();
            let how = How { style: chosen.alt_tab, size: chosen.alt_tab_size, mac: true, ..How::default() };
            let mut open = Open { list: List::open(Ask::Next, cards, Some((1, "")), false), how, takes: Takes::new(&chosen), apps: true, dim: false, docked, here: None, front: HWND::default(), view: None };
            open.show(&mut Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons }, None)?;
            assert!(open.view.is_some(), "it shows");
            lumbak_compose::shot(&bars[0].screen, 900)?.keep(if docked { "mac-switch-docked" } else if alt_tab == AltTab::Icons { "mac-switch" } else { "mac-switch-pictures" }).expect("written");
        }
        Ok(())
    }

    /// Windows Vista's: glass with the title of the one chosen over all the pictures.
    #[test]
    fn a_band_of_pictures_can_be_looked_at() -> Result<()> {
        use crate::bar::seen::Seen;
        let windows = |many: isize| (1..=many).map(|n| Win { hwnd: n, title: format!("Window {n} of a made-up app"), app: Seen::app(n as usize % 5), minimized: false }).collect::<Vec<_>>();
        for (docked, many) in [(false, 5), (true, 3), (false, 12)] {
            let chosen = Settings { look: Look::WindowsVista, alt_tab: AltTab::Pictures, alt_tab_docked: docked, ..Settings::default() };
            let trial = Seen::with(chosen.clone(), 1.0)?;
            let Seen { bar, painter, mut icons, engine, .. } = trial;
            let mut bars = [bar];
            let how = How { style: chosen.alt_tab, size: chosen.alt_tab_size, keys: true, typed: false, band: true, mac: false };
            let list = List::open(Ask::Next, windows(many).into_iter().map(|w| Card { window: w.hwnd, app: w.app, title: w.title, name: String::new() }).collect(), Some((1, "")), false);
            let mut open = Open { list, how, takes: Takes::new(&chosen), apps: false, dim: false, docked, here: None, front: HWND::default(), view: None };
            open.show(&mut Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons }, None)?;
            let view = open.view.as_ref().expect("it shows");
            assert!(view.lay.told.is_some_and(|t| view.lay.cells.iter().all(|c| c.y >= t.y + t.h)));
            lumbak_compose::shot(&bars[0].screen, 900)?.keep(&format!("vista-band-{many}")).expect("written");
        }
        Ok(())
    }
}
