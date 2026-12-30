use super::*;
use crate::trial::task_view::{DOOR, made, put};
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
        assert!(small.has(to.0, to.1) && small.w < from.w, "under the pointer: {small:?}");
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
        assert!(cards[n].has(cross.x, cross.y) && cards[n].has(cross.x + cross.w, cross.y + cross.h));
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
                assert!(free.has(c.x, c.y) && free.has(c.x + c.w - 1.0, c.y + c.h - 1.0), "{look:?} {position:?}: {c:?} in {free:?}");
                assert!(c.y + c.h < cards[0].y && c.y > free.y + 58.0 * 1.25, "{look:?} {position:?}: {c:?} is over the desktops or under what is typed");
            }
            assert!(cards.iter().all(|c| free.has(c.x, c.y) && free.has(c.x + c.w, c.y + c.h)));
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
            assert!(free.has(c.x, c.y) && free.has(c.x + c.w - 1.0, c.y + c.h - 1.0) && c.y > cards[0].y + cards[0].h, "{position:?}: {c:?} in {free:?}");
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
