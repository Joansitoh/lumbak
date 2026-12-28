//! The task view (Win+Tab, `win_tab`): every window at once, each on its own monitor, and it stays until something is
//! chosen or it is put away. Where each goes is `lumbak_core::task_view`; what is searched and chosen,
//! `lumbak_core::choose`, as in the switcher this shares its pieces with.
//!
//! What stays travels: a window's live picture starts right over the window and flies to its cell ([`Flight`]), and home
//! again. The real windows stay where they are, under a picture of the desktop made darker.
//!
//! The turn it opens in only makes the pictures and sends them off; titles, icons and the desktops' strip come some ms later,
//! and once all stands still the big pictures they left with are dropped. At rest nothing of ours runs, and closed there is
//! nothing of it.
//!
//! It has the keyboard, as the Start menu has: the input window of the pointer's monitor. The hook only takes Win+Tab.
use super::*;
use lumbak_compose::{Flight, Swing, Wall};
use lumbak_core::task_view::{self as plan, Seat as Place};
use lumbak_platform::desks::{self, Desks};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{GetShellWindow, SetForegroundWindow};

/// How the pictures travel.
const TRAVEL: (f32, f32) = (0.92, 0.055);
/// ms from its opening to the titles, and from these to where all stands still.
const DRESS: u32 = 70;
const REST: u32 = 480;
/// From one of the pictures made for the size it has there to the next. Each takes Windows some ms: all at once they cost the way its frames.
const NEXT: u32 = 12;
/// ms the pictures have to get home; what is behind them starts to clear when they are nearly there.
const HOME: u32 = 340;
const CLEAR: u32 = 130;
/// Where there is no picture of the desktop; and what darkens the one there is.
const FLOOR: Color = Color { A: 255, R: 20, G: 22, B: 30 };
const SHADE: Color = Color { A: 196, R: 6, G: 8, B: 14 };
/// Behind an icon where there should be a picture.
const PLATE: Color = Color { A: 255, R: 40, G: 44, B: 56 };
/// A window's own corners, logical px.
const OWN: f32 = 8.0;
/// An icon beside a title.
const ICON: f32 = 20.0;
/// A desktop's chip: how high, what is at each end of its name, the most its name has, and from one to the next.
const CHIP: f32 = 32.0;
const ENDS: f32 = 16.0;
const NAMED: f32 = 160.0;
const APART: f32 = 8.0;

/// What takes a click.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Window(isize),
    /// Its X.
    Cross(isize),
    Chip(Chip),
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Chip {
    /// To that desktop; to a new one; and the one in use closes.
    Desk(usize),
    New,
    Close,
}

/// One monitor's. (In the order it goes.)
struct Table {
    /// Its bar, by its window; and the monitor's corner on the desktop.
    on: HWND,
    corner: (f32, f32),
    /// What the bar leaves.
    free: Shape,
    mark: Plate,
    cross: Surface,
    strip: Option<Strip>,
    field: Option<Field>,
    none: Option<Surface>,
    /// From the bottom: the floor, the desktop with its shade, the titles, the pictures, and what is over them.
    floor: Plate,
    wall: Option<(Wall, Plate)>,
    words: Surface,
    faces: Surface,
    top: Surface,
    _stage: Surface,
}

struct Strip {
    chips: Vec<(Shape, Chip)>,
    /// Under the one the pointer is on.
    light: Plate,
    line: Surface,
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

/// A window's icon and title and, if Windows has no picture of it, its big icon on a plate. All on one corner, which travels.
struct Label {
    words: Surface,
    plate: Option<(Plate, Surface)>,
    title: String,
    way: Flight,
    _corner: Surface,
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
    /// Dialogs and the like, which have no place in it: they fade where they are.
    loose: Vec<Flight>,
    phase: Phase,
    /// Every picture is, and only the time they take to come is waited for.
    fine: bool,
    /// The window that was in front, if it is one of these.
    front: Option<isize>,
    /// Ours that has the keyboard, and who had it.
    keyboard: Option<(HWND, HWND)>,
    desks: Desks,
    /// Where the pointer was when it came: it chooses nothing until it moves.
    still: Option<(f32, f32)>,
    /// It is on a bar, which hears of it.
    on_bar: bool,
    pressed: Option<Spot>,
}

pub struct TaskView {
    open: Option<Open>,
    /// The next of its phases; 0 with nothing to wait for.
    pub timer: usize,
    /// Nothing is brought nor closed, no key is typed and the keyboard is left alone: it is said on stderr. And only this
    /// program's windows are shown.
    trial: bool,
    timing: bool,
    desks: fn() -> Desks,
}

/// The one live picture, or in the tests something painted: their windows are never shown, and have none.
fn live(window: isize, home: Shape, kit: &Kit) -> Result<Flight> {
    #[cfg(test)]
    return tests::drawn(window, home, kit);
    #[cfg(not(test))]
    Flight::window(kit.engine, &kit.bar.screen, window, home)
}

impl TaskView {
    pub fn new(trial: bool, timing: bool) -> Self {
        TaskView { open: None, timer: 0, trial, timing, desks: if trial { crate::fake_task_view::desks } else { desks::read } }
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
        match &mut self.open {
            Some(open) => {
                (open.phase, open.fine) = (Phase::Dressed, false);
                open.lend(true, room)?;
                open.behind(true)?;
                open.settled(room)?;
            }
            None => {
                let mut windows = windows();
                // (In a trial they are of a thread that sleeps, and it answers late.)
                let started = Instant::now();
                if self.trial {
                    windows.retain(|w| wins::ours(w.hwnd));
                }
                let Some(open) = Open::new(windows, (self.desks)(), self.trial, room)? else { return Ok(()) };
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
                let more = open.finer(room)?;
                self.wait(if more { NEXT } else { REST });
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
        // (Whoever was brought didn't take it, or nobody was.)
        open.give_back();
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

    /// The open windows changed. One that closed leaves it, and the rest close up.
    // ponytail: one that opens meanwhile isn't in it until the next time.
    pub fn heard(&mut self, apps: &[Button], room: &mut Room) -> Result<()> {
        let there = |w: isize| apps.iter().any(|b| b.windows.iter().any(|x| x.hwnd == w));
        let Some(open) = self.open.as_mut().filter(|o| o.phase != Phase::Going) else { return Ok(()) };
        if !open.list.keep(there) {
            return Ok(());
        }
        let (stay, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut open.windows).into_iter().partition(|w| there(w.window));
        open.windows = stay;
        for w in gone {
            w.fade(0.0)?;
            if let Some(bar) = room.bars.first_mut() {
                bar.bin(w);
            }
        }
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
        Ok(())
    }

    /// What a key asks of it, open.
    pub fn ask(&mut self, ask: Ask, room: &mut Room) -> Result<()> {
        let Some(open) = self.open.as_mut().filter(|o| o.phase != Phase::Going) else { return Ok(()) };
        let way = match ask {
            Ask::Next | Ask::Back => {
                open.list.step(if ask == Ask::Next { 1 } else { -1 });
                return open.mark(room);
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
        open.mark(room)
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

    /// A desktop's chip was clicked: Windows' own keys do it. It fades where it is, for these windows are leaving.
    fn desk(&mut self, chip: Chip, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        if chip == Chip::Desk(open.desks.now) {
            return self.close(room);
        }
        let by = if let Chip::Desk(n) = chip { n as i32 - open.desks.now as i32 } else { 0 };
        open.unlock(room)?;
        open.phase = Phase::Going;
        open.windows.iter_mut().try_for_each(|w| w.fade(0.0).map(|_| w.place = None))?;
        open.bare()?;
        open.tables.iter().try_for_each(|t| t.behind(0, 0.0))?;
        // (Nobody gets the keyboard back: a window of this desktop would bring us back to it.)
        if let Some((_, before)) = &mut open.keyboard {
            *before = unsafe { GetShellWindow() };
        }
        match chip {
            _ if self.trial => eprintln!("would ask of the desktops: {chip:?}"),
            Chip::Desk(_) => desks::go(by),
            Chip::New => desks::new(),
            Chip::Close => desks::close(),
        }
        self.wait(HOME);
        Ok(())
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
                open.leave(None, room)?;
                self.wait(HOME);
                return Ok(true);
            }
            Event::Out(h) => {
                open.tables.iter().filter(|t| t.on == h).try_for_each(|t| t.light(None))?;
                return Ok(false);
            }
            _ => {}
        }
        let (Event::Move(h, x, y) | Event::Press(h, x, y) | Event::Click(h, x, y) | Event::Middle(h, x, y) | Event::Menu(h, x, y)) = *e else {
            // (The wheel does nothing here, nor behind it.)
            return Ok(matches!(*e, Event::Wheel(h, ..) | Event::Sideways(h, ..) if open.tables.iter().any(|t| t.on == h)));
        };
        let Some(t) = open.tables.iter().position(|t| t.on == h) else { return Ok(false) };
        if !within(open.tables[t].free, x, y) {
            if matches!(e, Event::Press(..) | Event::Menu(..)) {
                self.close(room)?;
            } else if !std::mem::replace(&mut open.on_bar, true) {
                open.tables[t].light(None)?;
            }
            return Ok(false);
        }
        if std::mem::take(&mut open.on_bar) {
            crate::EVENTS.with_borrow_mut(|all| all.push(Event::Out(h)));
        }
        let spot = open.spot(t, x, y, room);
        match *e {
            Event::Move(..) => {
                if *open.still.get_or_insert((x, y)) == (x, y) {
                    return Ok(true);
                }
                open.still = Some((f32::MIN, f32::MIN));
                open.tables[t].light(if let Spot::Chip(chip) = spot { Some(chip) } else { None })?;
                if let Spot::Window(window) | Spot::Cross(window) = spot
                    && open.list.chosen().is_none_or(|card| card.window != window)
                {
                    open.choose(window);
                    open.mark(room)?;
                }
            }
            Event::Press(..) => open.pressed = Some(spot),
            Event::Click(..) if open.pressed.take() == Some(spot) => match spot {
                Spot::Cross(window) => self.shut(window),
                Spot::Window(window) => {
                    open.choose(window);
                    self.pick(room)?;
                }
                Spot::Chip(chip) => self.desk(chip, room)?,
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

/// A window's icon and title, along the top of its cell.
fn title(words: &Surface, card: &Card, kit: &mut Kit) -> Result<()> {
    let ((w, h), side, x, scale) = (words.size(), kit.px(ICON), kit.px(plan::INSET), kit.bar.screen.scale);
    let (w, h, label) = (w as f32, h as f32, kit.bar.dim.tinted(WHITE));
    // (It ends where the X would be, chosen or not.)
    let (end, left, high) = (switch::close_box(w, h, scale).0 - kit.px(4.0), x + side + kit.px(10.0), label.measure(&card.title)?.1);
    let icon = kit.icons.get(&card.app, side as u32);
    words.paint(|dc| {
        emblem(dc, icon, &card.app, (x, ((h - side) / 2.0).round()), side, &kit.bar.letter)?;
        label.draw(dc, &card.title, left, ((h - high) / 2.0).round(), (end - left).max(0.0))
    })
}

fn big(icon: &Surface, card: &Card, kit: &mut Kit) -> Result<()> {
    let side = icon.size().0;
    let image = kit.icons.get(&card.app, kit.px(BIG) as u32);
    icon.paint(|dc| emblem(dc, image, &card.app, (0.0, 0.0), side as f32, &kit.bar.big))
}

impl Window {
    /// With all there is of it.
    fn fade(&self, opacity: f32) -> Result<()> {
        self.face.as_ref().map_or(Ok(()), |face| face.show(None, opacity, 120))?;
        self.label.as_ref().map_or(Ok(()), |label| label.way.show(None, opacity, 120))
    }

    /// Its icon and title, with the plate if it is to have one, in its cell.
    fn label(&self, card: &Card, place: Place, kit: &mut Kit) -> Result<Label> {
        let (cell, picture) = (place.cell, place.picture);
        let corner = Surface::new(kit.painter, 1, 1)?;
        let way = Flight::carry(kit.painter, corner.visual(), Shape { x: cell.x, y: cell.y, w: 1.0, h: 1.0, r: 0.0 })?;
        let (inside, words) = (corner.visual().Children()?, Surface::new(kit.painter, cell.w as u32, kit.px(plan::NAME) as u32)?);
        title(&words, card, kit)?;
        inside.InsertAtTop(words.visual())?;
        let plate = if self.face.is_none() {
            // It grows the last bit in its place.
            let at = plate_at(place, kit);
            let by = |v: f32| (v * 0.04).round();
            let plate = Plate::new(kit.painter, Shape { x: at.x + by(at.w), y: at.y + by(at.h), w: at.w - 2.0 * by(at.w), h: at.h - 2.0 * by(at.h), r: at.r }, PLATE)?;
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
        way.show(Some(0.0), 1.0, 160)?;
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
            label.way.go(Shape { x: to.cell.x, y: to.cell.y, w: 1.0, h: 1.0, r: 0.0 }, swing)?;
            if label.words.size().0 != to.cell.w as u32 || label.title != card.title {
                let words = Surface::new(kit.painter, to.cell.w as u32, kit.px(plan::NAME) as u32)?;
                title(&words, card, kit)?;
                label.words.visual().Parent()?.Children()?.InsertAtTop(words.visual())?;
                words.cross(&label.words, CROSS)?;
                label.title = card.title.clone();
                kit.bar.bin(std::mem::replace(&mut label.words, words));
            }
            if let Some((plate, icon)) = &label.plate {
                let at = plate_at(to, kit);
                plate.go_as(at, swing)?;
                let (x, y) = middle_of(at, icon);
                icon.slide(x, y)?;
            }
        }
        if was.is_none() { self.fade(1.0) } else { Ok(()) }
    }
}

/// Where a window's plate is on its corner; and an icon in the middle of it.
fn plate_at(place: Place, kit: &Kit) -> Shape {
    let (cell, p) = (place.cell, place.picture);
    Shape { x: p.x - cell.x, y: p.y - cell.y, w: p.w, h: p.h, r: kit.bar.round(PICTURE) }
}

fn middle_of(at: Shape, icon: &Surface) -> (f32, f32) {
    let side = icon.size().0 as f32;
    (at.x + ((at.w - side) / 2.0).round(), at.y + ((at.h - side) / 2.0).round())
}

impl Table {
    fn new(kit: &Kit) -> Result<Table> {
        let (painter, screen) = (kit.painter, &kit.bar.screen);
        let (w, h) = screen.size();
        let all = Shape { x: 0.0, y: 0.0, w, h, r: 0.0 };
        let layer = || Surface::new(painter, 1, 1);
        let (stage, words, faces, top) = (layer()?, layer()?, layer()?, layer()?);
        let floor = Plate::new(painter, all, FLOOR)?.hidden()?;
        let inside = stage.visual().Children()?;
        inside.InsertAtTop(floor.visual())?;
        // (The tests have nothing to do with the desktop there is.)
        let wall = if cfg!(test) { None } else { Wall::new(kit.engine, screen).ok() };
        let wall = wall.map(|wall| Ok::<_, windows::core::Error>((wall, Plate::new(painter, all, SHADE)?.hidden()?))).transpose()?;
        if let Some((wall, shade)) = &wall {
            wall.visual().SetOpacity(0.0)?;
            inside.InsertAtTop(wall.visual())?;
            inside.InsertAtTop(shade.visual())?;
        }
        let mark = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, accent::faint(MARK))?.hidden()?;
        inside.InsertAtTop(mark.visual())?;
        for layer in [&words, &faces, &top] {
            inside.InsertAtTop(layer.visual())?;
        }
        let side = kit.px(switch::CLOSE);
        let (cross, glyph) = (Surface::new(painter, side as u32, side as u32)?, &kit.bar.glyph);
        let (gw, gh) = glyph.measure("\u{E711}")?;
        cross.paint(|dc| glyph.draw(dc, "\u{E711}", ((side - gw) / 2.0).round(), ((side - gh) / 2.0).round(), side.max(gw)))?;
        cross.visual().SetOpacity(0.0)?;
        top.visual().Children()?.InsertAtTop(cross.visual())?;
        screen.under(stage.visual())?;
        let table = Table { on: screen.input(), corner: (screen.rect.left as f32, screen.rect.top as f32), free: kit.bar.leaves(), mark, cross, strip: None, field: None, none: None, floor, wall, words, faces, top, _stage: stage };
        table.behind(0, 1.0)?;
        Ok(table)
    }

    /// What hides the real windows comes, or goes, `wait` ms from now.
    fn behind(&self, wait: u32, opacity: f32) -> Result<()> {
        self.floor.fade_after(wait, opacity)?;
        self.wall.as_ref().map_or(Ok(()), |(wall, shade)| {
            wall.show(None, opacity, wait.into(), 160)?;
            shade.fade_after(wait, opacity)
        })
    }

    /// Where the windows go.
    fn room(&self, typed: bool, scale: f32) -> Cell {
        let (air, top) = (plan::AIR * scale, (plan::STRIP + if typed { switch::FIND } else { 0.0 }) * scale);
        let at = self.free;
        Cell { x: (at.x + air).round(), y: (at.y + top).round(), w: (at.w - 2.0 * air).floor().max(1.0), h: (at.h - top - 0.6 * air).floor().max(1.0) }
    }

    /// The light is under that chip, or under none.
    fn light(&self, on: Option<Chip>) -> Result<()> {
        let Some(strip) = &self.strip else { return Ok(()) };
        match on.and_then(|on| strip.chips.iter().rfind(|(_, chip)| *chip == on)) {
            Some((at, _)) => {
                if strip.light.seen() == 0.0 { strip.light.put(*at)? } else { strip.light.go(*at)? }
                strip.light.show(1.0, 100)
            }
            None => strip.light.show(0.0, 100),
        }
    }

    /// The desktops, on top: the one in use lit, with its X (Windows closes only that one); and a quiet one that makes another. With
    /// only one desktop there is nothing but this.
    fn strip(&self, desks: &Desks, kit: &Kit) -> Result<Strip> {
        let (h, ends, apart, r) = (kit.px(CHIP), kit.px(ENDS), kit.px(APART), kit.bar.round(CHIP / 2.0));
        let (dim, lit, glyph) = (&kit.bar.dim, kit.bar.dim.tinted(WHITE), &kit.bar.glyph);
        let many = desks.names.len();
        let new = format!("+  {}", crate::say("New desktop", "Nuevo escritorio"));
        let shown = if many > 1 { many } else { 0 };
        let most = ((self.free.w - 2.0 * h) / (shown + 1) as f32 - 2.0 * ends - apart - h / shown.max(1) as f32).clamp(1.0, kit.px(NAMED));
        let named = |n: usize| desks.names[n].clone().unwrap_or_else(|| format!("{} {}", crate::say("Desktop", "Escritorio"), n + 1));
        let mut says: Vec<(String, f32, Chip)> = (0..shown).map(|n| (named(n), 0.0, Chip::Desk(n))).collect();
        says.push((new, 0.0, Chip::New));
        let (mut x, mut chips) = (0.0, Vec::new());
        for (what, wide, chip) in &mut says {
            *wide = lit.measure(what)?.0.min(most).ceil();
            let w = *wide + 2.0 * ends + if *chip == Chip::Desk(desks.now) { h - ends } else { 0.0 };
            chips.push((Shape { x, y: 0.0, w, h, r }, *chip));
            x += w + apart;
        }
        let all = x - apart;
        let line = Surface::new(kit.painter, all.ceil() as u32, h as u32)?;
        let high = lit.measure("X")?.1;
        line.paint(|dc| {
            for ((at, chip), (what, wide, _)) in chips.iter().zip(&says) {
                let now = *chip == Chip::Desk(desks.now);
                if now {
                    fill(dc, *at, Color { A: 44, ..WHITE })?;
                    let (gw, gh) = glyph.measure("\u{E711}")?;
                    glyph.tinted(Color { A: 170, ..WHITE }).draw(dc, "\u{E711}", (at.x + at.w - h + (h - gw) / 2.0).round(), ((h - gh) / 2.0).round(), f32::MAX)?;
                }
                (if now { &lit } else { dim }).draw(dc, what, at.x + ends, ((h - high) / 2.0).round(), *wide + 1.0)?;
            }
            Ok(())
        })?;
        let (left, top) = ((self.free.x + (self.free.w - all) / 2.0).round(), (self.free.y + (kit.px(plan::STRIP) - h) / 2.0).round());
        line.place(left, top)?;
        for (at, _) in &mut chips {
            (at.x, at.y) = (at.x + left, at.y + top);
        }
        // Its X is over the chip: looked for from the last.
        if let Some(at) = chips.iter().find(|(_, chip)| *chip == Chip::Desk(desks.now)).map(|c| c.0) {
            chips.push((Shape { x: at.x + at.w - h, w: h, ..at }, Chip::Close));
        }
        let light = Plate::new(kit.painter, chips[0].0, RAISED)?.hidden()?;
        let inside = self.top.visual().Children()?;
        inside.InsertAtBottom(line.visual())?;
        inside.InsertAtBottom(light.visual())?;
        line.enter(0.0, -kit.px(8.0))?;
        Ok(Strip { chips, light, line })
    }

    /// What is typed; and that there is nothing to choose.
    fn find(&mut self, typed: &str, any: bool, kit: &mut Kit) -> Result<()> {
        let (top, inside) = (self.free.y + kit.px(plan::STRIP), self.top.visual().Children()?);
        if typed.is_empty() {
            if let Some(gone) = self.field.take() {
                gone.line.exit(0.0, -kit.px(8.0))?;
                kit.bar.bin(gone);
            }
        } else {
            if self.field.is_none() {
                let x = (self.free.x + (self.free.w - kit.px(FIELD.0)) / 2.0).round();
                let field = Field::new((x, top), crate::accent::faint(255), kit)?;
                inside.InsertAtTop(field.line.visual())?;
                field.line.enter(0.0, -kit.px(8.0))?;
                self.field = Some(field);
            }
            if let Some(field) = &mut self.field {
                field.write(typed, kit.bar.round(FIELD.1 / 2.0), kit)?;
            }
        }
        // (What it says changes with whether something is typed: told anew.)
        if let Some(gone) = self.none.take() {
            gone.leave()?;
            kit.bar.bin(gone);
        }
        if !any {
            let what = if typed.is_empty() { crate::say("No open windows", "No hay ventanas abiertas") } else { crate::say("No window has that name", "Ninguna ventana se llama así") };
            let none = told(what, 2.0 * self.free.x + self.free.w, (self.free.y + self.free.h / 2.0).round(), kit)?;
            inside.InsertAtTop(none.visual())?;
            none.enter(0.0, 0.0)?;
            self.none = Some(none);
        }
        Ok(())
    }
}

impl Open {
    /// Over the windows as they are now, with their pictures on their way. None with no bar to be on.
    fn new(windows: Vec<Win>, desks: Desks, trial: bool, room: &mut Room) -> Result<Option<Open>> {
        let monitors: Vec<isize> = room.bars.iter().map(|b| wins::monitor(b.screen.input().0 as isize)).collect();
        let pointed = wins::monitor_pointed();
        let first = monitors.iter().position(|m| *m == pointed).unwrap_or(0);
        let Some(on) = room.bars.get(first).map(|b| b.screen.input()) else { return Ok(None) };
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
                if let Some(home) = home(w.hwnd, &room.bars[n]) {
                    all.push((n, home, w));
                    cards.push(Card { window: w.hwnd, app: w.app.clone(), title: w.title.clone(), name: String::new() });
                }
            }
        }
        let mut tables = Vec::new();
        for n in 0..room.bars.len() {
            room.bars[n].make_way(room.engine, room.painter)?;
            let on = room.bars[n].screen.input();
            if let Some(kit) = room.on(on) {
                tables.push(Table::new(&kit)?);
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
            let face = if w.minimized { None } else { live(w.hwnd, home, &kit).ok() };
            if let Some(face) = &face {
                // (The front-most came first.)
                tables[n].faces.visual().Children()?.InsertAtBottom(face.visual())?;
            }
            made.push(Window { window: w.hwnd, on: n, home, minimized: w.minimized, place: None, face, fine: false, label: None });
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
        let mut open = Open { list: List::open(Ask::Next, cards, None, false), windows: made, tables, loose, phase: Phase::Coming, fine: false, front, keyboard: (!trial).then_some((on, before)), desks, still: None, on_bar: false, pressed: None };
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
        if let Some((ours, before)) = &mut self.keyboard {
            // (Turned round after another window was brought, it is that one's.)
            let (ours, front) = (*ours, hook::front());
            if front != ours && !front.is_invalid() && !wins::start_in_front() {
                *before = front;
            }
            hook::insist(ours);
        }
    }

    fn has_keys(&self, h: HWND) -> bool {
        self.keyboard.is_some_and(|(ours, _)| ours == h)
    }

    /// The keyboard goes back to who had it, if it is still ours. (Closed meanwhile, to the desktop.)
    fn give_back(&self) {
        if let Some((ours, before)) = self.keyboard {
            unsafe {
                if GetForegroundWindow() == ours {
                    _ = SetForegroundWindow(before).as_bool() || SetForegroundWindow(GetShellWindow()).as_bool();
                }
            }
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
        let typed = !self.list.typed().is_empty();
        for (n, table) in self.tables.iter().enumerate() {
            let Some(mut kit) = room.on(table.on) else { continue };
            let shown: Vec<isize> = self.list.cards().map(|card| card.window).filter(|w| self.windows.iter().any(|x| x.window == *w && x.on == n)).collect();
            let sizes: Vec<(f32, f32)> = shown.iter().filter_map(|w| self.windows.iter().find(|x| x.window == *w)).map(|w| (w.home.w, w.home.h)).collect();
            let scale = kit.bar.screen.scale;
            let places = plan::lay(&sizes, table.room(typed, scale), scale);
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
        for w in &mut self.windows {
            let (table, Some(place), Some(card)) = (&self.tables[w.on], w.place, self.list.card(w.window)) else { continue };
            let Some(mut kit) = room.on(table.on) else { continue };
            let label = w.label(card, place, &mut kit)?;
            table.words.visual().Children()?.InsertAtTop(label.way.visual())?;
            w.label = Some(label);
        }
        let any = self.list.cards().len() > 0;
        for table in &mut self.tables {
            let Some(mut kit) = room.on(table.on) else { continue };
            table.strip = Some(table.strip(&self.desks, &kit)?);
            table.find("", any, &mut kit)?;
        }
        self.mark(room)
    }

    /// The next picture is made for the size it has now, if one isn't yet.
    fn finer(&mut self, room: &mut Room) -> Result<bool> {
        let next = self.windows.iter_mut().find(|w| !w.fine && w.face.is_some() && w.place.is_some());
        self.fine = next.is_none();
        let Some(w) = next else { return Ok(false) };
        w.fine = true;
        if let (Some(face), Some(place), Some(kit)) = (&w.face, w.place, room.on(self.tables[w.on].on)) {
            _ = face.print((place.picture.w, place.picture.h), kit.bar.round(PICTURE), 120); // (its window may have closed this very moment)
        }
        Ok(true)
    }

    /// What shows is other than it was: all in its place, and marked.
    fn settled(&mut self, room: &mut Room) -> Result<()> {
        self.dress(room)?;
        self.lay(room)?;
        let any = self.list.cards().len() > 0;
        for table in &mut self.tables {
            // (They had begun to go, if it is turned round.)
            [table.strip.as_ref().map(|s| &s.line), table.field.as_ref().map(|f| &f.line)].into_iter().flatten().try_for_each(|line| line.fade(1.0))?;
            if let Some(mut kit) = room.on(table.on) {
                table.find(self.list.typed(), any, &mut kit)?;
            }
        }
        (self.still, self.pressed) = (None, None); // (what came under the pointer now was not chosen with it)
        self.mark(room)
    }

    /// The one chosen is marked, on whatever monitor it is.
    fn mark(&mut self, room: &mut Room) -> Result<()> {
        self.dress(room)?;
        let chosen = self.list.chosen().and_then(|card| self.of(card.window)).and_then(|w| Some((w.on, w.place?.cell)));
        for (n, table) in self.tables.iter().enumerate() {
            let (Some(kit), here) = (room.on(table.on), chosen.filter(|c| c.0 == n)) else { continue };
            let Some((_, cell)) = here else {
                table.mark.show(0.0, 100)?;
                table.cross.fade(0.0)?;
                continue;
            };
            let (at, (x, y, _)) = (shape(cell, kit.bar.round(ROUND)), switch::close_box(cell.w, kit.px(plan::NAME), kit.bar.screen.scale));
            if table.mark.seen() == 0.0 {
                table.mark.put(at)?;
                table.cross.put(cell.x + x, cell.y + y)?;
            } else {
                table.mark.go(at)?;
                table.cross.slide(cell.x + x, cell.y + y)?;
            }
            table.mark.show(1.0, 120)?;
            table.cross.fade(1.0)?;
        }
        Ok(())
    }

    /// What is at that point of table `t`.
    fn spot(&self, t: usize, x: f32, y: f32, room: &mut Room) -> Spot {
        let table = &self.tables[t];
        if let Some((_, chip)) = table.strip.as_ref().and_then(|s| s.chips.iter().rfind(|(at, _)| within(*at, x, y))) {
            return Spot::Chip(*chip);
        }
        let over = |w: &&Window| w.on == t && w.place.is_some_and(|p| within(shape(p.cell, 0.0), x, y));
        let (Some(w), Some(kit)) = (self.windows.iter().find(over), room.on(table.on)) else { return Spot::Nothing };
        let cell = w.place.unwrap_or_default().cell;
        let (left, top, side) = switch::close_box(cell.w, kit.px(plan::NAME), kit.bar.screen.scale);
        let cross = Shape { x: cell.x + left, y: cell.y + top, w: side, h: side, r: 0.0 };
        if self.list.chosen().is_some_and(|card| card.window == w.window) && within(cross, x, y) { Spot::Cross(w.window) } else { Spot::Window(w.window) }
    }

    fn behind(&self, on: bool) -> Result<()> {
        self.tables.iter().try_for_each(|t| t.behind(if on { 0 } else { CLEAR }, if on { 1.0 } else { 0.0 }))
    }

    /// Nothing but the pictures is left.
    fn bare(&mut self) -> Result<()> {
        for table in &self.tables {
            table.mark.show(0.0, 90)?;
            table.cross.fade(0.0)?;
            if let Some(strip) = &table.strip {
                strip.light.show(0.0, 90)?;
                strip.line.fade(0.0)?;
            }
            [table.field.as_ref().map(|f| &f.line), table.none.as_ref()].into_iter().flatten().try_for_each(|line| line.fade(0.0))?;
        }
        self.windows.iter().filter_map(|w| w.label.as_ref()).try_for_each(|label| label.way.show(None, 0.0, 100))
    }

    /// Every picture goes back over its window, `to` on top, and then what hides these clears.
    fn leave(&mut self, to: Option<isize>, room: &mut Room) -> Result<()> {
        self.phase = Phase::Going;
        self.unlock(room)?;
        self.bare()?;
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
    use lumbak_compose::{Screen, Shot, Sound, shot, shots};
    use lumbak_core::edge::Edge;
    use lumbak_core::settings::Look;
    use windows::UI::Composition::{ContainerVisual, Visual};
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP};
    use windows::core::{Interface, w};

    /// Where each made-up window is on its monitor and how big, in parts of a hundred of it.
    const PLACES: [(i32, i32, i32, i32); 7] = [(0, 0, 100, 96), (8, 10, 62, 70), (60, 4, 34, 88), (20, 40, 56, 40), (4, 50, 30, 38), (30, 6, 66, 60), (70, 60, 18, 24)];
    const TITLES: [&str; 5] = ["Trip to Lisbon", "Weekly report, with a title that is much too long for the little there is of it", "Notes", "Budget", "Música para el viaje"];

    /// In place of a live picture: a page of one colour with a bar on top and some lines.
    pub fn drawn(window: isize, home: Shape, kit: &Kit) -> Result<Flight> {
        let page = Surface::new(kit.painter, home.w as u32, home.h as u32)?;
        let tint = [(236, 239, 244), (46, 52, 64), (250, 244, 230), (30, 64, 92), (226, 240, 232)][window as usize / 2 % 5];
        let (paper, ink) = (Color { A: 255, R: tint.0, G: tint.1, B: tint.2 }, Color { A: 70, R: 128, G: 128, B: 128 });
        page.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..home }, paper)?;
            fill(dc, Shape { x: 0.0, y: 0.0, h: 34.0, r: 0.0, ..home }, ink)?;
            (0..((home.h - 60.0) / 26.0).max(0.0) as i32).try_for_each(|n| fill(dc, Shape { x: 24.0, y: 54.0 + 26.0 * n as f32, w: home.w * [0.8, 0.62, 0.74, 0.4][n as usize % 4], h: 9.0, r: 4.0 }, ink))
        })?;
        let visual: ContainerVisual = page.visual().cast()?;
        Flight::carry(kit.painter, &visual, home)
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
        Desks { names: vec![None], now: 0 }
    }

    fn three() -> Desks {
        Desks { names: vec![Some("Work".into()), None, Some("Home and everything else that isn't work".into())], now: 1 }
    }

    impl Desk {
        fn new(many: usize, (w, h): (i32, i32), scale: f32, desks: fn() -> Desks, chosen: &Settings) -> Result<Desk> {
            let engine = Engine::new()?;
            let painter = Painter::new(&engine)?;
            painter.recolour(crate::accent::all().map(crate::accent::colour))?;
            let mut screen = Screen::unseen(&engine, w, h, scale)?;
            screen.edge = chosen.edge();
            let bars = vec![Bar::new(&engine, &painter, &Sound::new(&painter)?, screen, 10.0, chosen)?];
            let made = |n: usize| unsafe {
                let (x, y, wide, high) = PLACES[n % PLACES.len()];
                CreateWindowExW(WINDOW_EX_STYLE::default(), w!("STATIC"), None, WS_POPUP, -30_000 + x * w / 100, -30_000 + y * h / 100, wide * w / 100, high * h / 100, None, None, None, None)
            };
            let windows = (0..many).map(|n| Ok(Win { hwnd: made(n)?.0 as isize, title: TITLES[n % 5].into(), app: format!(r"C:\Made up\{}.exe", ["Quill", "Ledger", "Atlas"][n % 3]), minimized: n % 5 == 3 })).collect::<Result<_>>()?;
            let view = TaskView { desks, ..TaskView::new(true, false) };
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
            self.tick()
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
                assert_eq!((label.way.to().x, label.way.to().y), (place.cell.x, place.cell.y), "{what}");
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
        // (A picture at a time is made for its size, and then those before go.)
        let pictures = desk.now().windows.iter().filter(|w| w.face.is_some()).count();
        for n in 0..pictures + 2 {
            assert!(desk.now().phase == Phase::Dressed && desk.now().windows.iter().filter(|w| w.fine).count() == n.min(pictures), "{n}");
            desk.tick()?;
        }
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
        desk.turn()?;
        assert!(!desk.view.shows());
        desk.ask(Ask::Next)?; // (nothing of it: it is going)
        desk.turn()?;
        assert!(desk.view.shows());
        desk.holds("back");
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
        assert!(desk.view.shows() && desk.now().tables[0].none.is_some(), "nothing to go to");
        (0..5).try_for_each(|_| desk.ask(Ask::Erase))?;
        desk.holds("all of them again");
        assert!(desk.now().list.cards().len() == 10 && desk.now().tables[0].none.is_none() && desk.now().tables[0].field.is_none());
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
        assert!(desk.now().tables[0].none.is_some(), "it says that there are none");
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
        desk.click((c.x + c.w - 17.0, c.y + 17.0))?;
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

    #[test]
    fn the_desktops_are_there_when_there_is_more_than_one() -> Result<()> {
        let mut desk = Desk::plain(3)?;
        desk.open()?;
        let chips = |desk: &Desk| desk.now().tables[0].strip.as_ref().expect("made").chips.clone();
        assert_eq!(chips(&desk).iter().map(|c| c.1).collect::<Vec<_>>(), [Chip::New]);
        drop(desk);
        let mut desk = Desk::new(3, (1920, 1080), 1.0, three, &Settings::default())?;
        desk.open()?;
        let all = chips(&desk);
        assert_eq!(all.iter().map(|c| c.1).collect::<Vec<_>>(), [Chip::Desk(0), Chip::Desk(1), Chip::Desk(2), Chip::New, Chip::Close]);
        let (own, cross) = (all[1].0, all[4].0);
        assert!(within(own, cross.x + 1.0, cross.y + 1.0) && cross.x + cross.w <= own.x + own.w, "its X is in it");
        for (at, _) in &all {
            let kit = desk.now();
            assert_eq!(kit.windows.iter().filter(|w| w.place.is_some_and(|p| p.cell.y < at.y + at.h)).count(), 0, "over a window");
        }
        desk.click((all[2].0.x + 5.0, all[2].0.y + 5.0))?;
        assert!(!desk.view.shows());
        Ok(())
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
                for w in &desk.now().windows {
                    let c = w.place.expect("shows").cell;
                    assert!(within(free, c.x, c.y) && within(free, c.x + c.w - 1.0, c.y + c.h - 1.0), "{look:?} {position:?}: {c:?} in {free:?}");
                }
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
        let (mut turn, mut dress) = (f64::MAX, f64::MAX);
        for _ in 0..5 {
            let started = Instant::now();
            desk.turn()?;
            turn = turn.min(started.elapsed().as_secs_f64() * 1e3);
            let started = Instant::now();
            desk.tick()?;
            dress = dress.min(started.elapsed().as_secs_f64() * 1e3);
            desk.tick()?;
            let each = (visuals(&desk) - besides) as f32 / 12.0;
            eprintln!("12 windows: {turn:.1} ms to open, {dress:.1} the titles; {each} visuals each, {besides} besides");
            assert!(each <= 4.0, "{each}");
            desk.turn()?;
            desk.tick()?;
            desk.bars[0].tidy();
        }
        // (The pictures here are painted on the processor, in the turn it opens: they are taken as Windows' would be.)
        assert!(dress < 60.0, "{dress} ms");
        Ok(())
    }

    /// Nothing is said of these: they are for somebody to look at, with a folder in `LUMBAK_SHOTS`.
    fn looked_at(scale: f32, size: (i32, i32)) -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let keep = |desk: &Desk, what: &str| -> Result<()> {
            desk.shot(700)?.keep(&format!("view-{}-{what}", (scale * 100.0) as i32)).expect("written");
            Ok(())
        };
        for many in [0, 1, 2, 5, 12, 30] {
            let mut desk = Desk::new(many, size, scale, if many % 2 == 0 { three } else { one }, &Settings::default())?;
            desk.open()?;
            desk.ask(Ask::Next)?;
            keep(&desk, &many.to_string())?;
            if many == 12 {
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
        looked_at(1.0, (1920, 1080))
    }

    #[test]
    fn and_at_125() -> Result<()> {
        looked_at(1.25, (2560, 1440))
    }

    #[test]
    fn and_at_150() -> Result<()> {
        looked_at(1.5, (1920, 1200))
    }

    #[test]
    fn its_way_in_and_out_can_be_looked_at() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let mut desk = Desk::new(7, (1920, 1080), 1.0, three, &Settings::default())?;
        desk.turn()?;
        for (n, shot) in shots(&desk.painter, &[&desk.bars[0].screen], &[16, 60])?.iter().enumerate() {
            shot.keep(&format!("way-in-{n}")).expect("written");
        }
        desk.tick()?;
        for (n, shot) in shots(&desk.painter, &[&desk.bars[0].screen], &[40, 120, 500])?.iter().enumerate() {
            shot.keep(&format!("way-in-{}", n + 2)).expect("written");
        }
        desk.tick()?;
        desk.ask(Ask::Next)?;
        desk.ask(Ask::Pick)?;
        for (n, shot) in shots(&desk.painter, &[&desk.bars[0].screen], &[30, 100, 200, 330])?.iter().enumerate() {
            shot.keep(&format!("way-out-{n}")).expect("written");
        }
        Ok(())
    }
}
