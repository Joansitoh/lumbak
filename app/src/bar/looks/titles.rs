//! What only Windows Vista's bar has (docs/VISTA.md): a button for each window, with a small icon and its title, and one for all
//! of an app's when there is no room; the small icons beside Start; and the list of the windows that are in one button.
//!
//! Which button has which windows is told to the loop ([`split`]), for its clicks, menus and pictures go by what is there. The
//! frames are plates on the bar, as Windows 7's are; a title is painted once, on what goes about with its icon, and again only
//! when it says something else or has another room.
use crate::bar::looks::flat::Flat;
use crate::bar::*;
use lumbak_compose::{Coat, DOWN, logo, shaded};
use lumbak_core::flat::{Measures, Row as Places};
use std::cell::RefCell;
use windows::Win32::Foundation::HWND;

const fn ink(a: u8, rgb: u32) -> Color {
    Color { A: a, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 }
}

const CLEAR: Color = ink(0, 0);
/// How long a frame takes to come or go, and one that is pressed, ms; and a title to be another.
const LIT: i64 = 250;
const FAST: i64 = 100;
const TURN: u32 = 200;

/// Around a button: a line of light and a dark one in it; brighter around the one in front.
const RIM: Coat = Coat { ramp: &[(0.0, CLEAR), (1.0, CLEAR)], to: DOWN, line: ink(58, 0xFFFFFF), inner: ink(205, 0x060A0E), page: None };
const RIM_FRONT: Coat = Coat { ramp: &[(0.0, CLEAR), (1.0, CLEAR)], to: DOWN, line: ink(150, 0xE4EBF0), inner: ink(255, 0), page: None };
/// What is in it: light glass over the bar's, with nothing from half way down; darker than the bar, in front; and pressed.
const GLASS: Coat = Coat { ramp: &[(0.0, ink(132, 0xFFFFFF)), (0.2, ink(96, 0xFFFFFF)), (0.48, ink(48, 0xFFFFFF)), (0.481, ink(2, 0xFFFFFF)), (0.8, ink(6, 0xFFFFFF)), (1.0, ink(40, 0xFFFFFF))], to: DOWN, line: ink(44, 0xFFFFFF), inner: CLEAR, page: None };
const FRONT: Coat = Coat { ramp: &[(0.0, ink(244, 0x2C2F33)), (0.12, ink(238, 0x43474D)), (0.48, ink(238, 0x2D333B)), (0.481, ink(244, 0x0A111D)), (1.0, ink(240, 0x0C1521))], to: DOWN, line: ink(110, 0), inner: CLEAR, page: None };
const PRESSED: Coat = Coat { ramp: &[(0.0, ink(200, 0x05080C)), (0.48, ink(150, 0x0A0F16)), (1.0, ink(130, 0x05080C))], to: DOWN, line: ink(160, 0), inner: CLEAR, page: None };
/// The light at the foot of the one under the pointer.
pub(in crate::bar) const BLUE: Color = ink(255, 0x1E8FE0);

/// From the bar's top to a button, and how high that is; how round, and what is in its two lines.
const TOP: f32 = 1.0;
const HIGH: f32 = 28.0;
const ROUND: f32 = 3.0;
const INSIDE: f32 = 2.0;
/// From a button's left to its icon, from that to the title, and from the title to the button's end; and what the sign that there are
/// several takes of it.
const ICON_AT: f32 = 10.0;
const AFTER: f32 = 4.0;
const END: f32 = 8.0;
const MANY: f32 = 11.0;

thread_local! {
    /// How much room the apps have on each bar with titles, by its window, px, and its scale.
    static ROOM: RefCell<Vec<(isize, f32, f32)>> = const { RefCell::new(Vec::new()) };
}

/// The apps of that bar have so much room. Another than it was, its windows may go together, or apart again.
pub(in crate::bar) fn room(bar: HWND, room: f32, scale: f32) {
    let now = (bar.0 as isize, room, scale);
    let was = ROOM.with_borrow_mut(|all| match all.iter_mut().find(|r| r.0 == now.0) {
        Some(it) => std::mem::replace(it, now),
        None => {
            all.push(now);
            now
        }
    });
    if was != now {
        crate::wins_changed();
    }
}

/// A bar begins on that window: what is known is of another it had.
pub(in crate::bar) fn forget(bar: HWND) {
    ROOM.with_borrow_mut(|all| all.retain(|r| r.0 != bar.0 as isize));
}

/// What there is on that bar, if each window has its button there: the pins with no window first, small icons, and then the windows,
/// each by itself or all of an app's in one. A folder is one of the first, and its apps' windows are with the rest.
pub fn split(bar: isize, apps: &[Button]) -> Option<Vec<Button>> {
    let (_, room, scale) = ROOM.with_borrow(|all| all.iter().find(|r| r.0 == bar).copied())?;
    let mut quick = Vec::new();
    let mut open: Vec<Button> = Vec::new();
    for app in apps {
        if folding::is(&app.app) {
            quick.push(Button { windows: Vec::new(), ..app.clone() });
            for w in &app.windows {
                match open.iter_mut().find(|b| wins::same_key(&b.app, &w.app)) {
                    Some(b) => b.windows.push(w.clone()),
                    None => open.push(Button { app: w.app.clone(), windows: vec![w.clone()], recent: w.hwnd }),
                }
            }
        } else if app.windows.is_empty() {
            quick.push(app.clone());
        } else {
            open.push(app.clone());
        }
    }
    let many: Vec<usize> = open.iter().map(|b| b.windows.len()).collect();
    let one = lumbak_core::titles::together(&many, Measures::VISTA.fits(room, quick.len(), scale));
    for (b, one) in open.into_iter().zip(one) {
        if one {
            quick.push(b);
        } else {
            quick.extend(b.windows.iter().map(|w| Button { app: b.app.clone(), windows: vec![w.clone()], recent: w.hwnd }));
        }
    }
    Some(quick)
}

/// What is written on a button, and in how much room.
pub(in crate::bar) struct Title {
    says: (String, usize, u32),
    on: Surface,
}

/// The bar's own small icons, on the ground: the desktop, and all the windows to go to one.
pub(in crate::bar) fn own_icons(painter: &Painter, ground: &Glass, row: &Places, high: f32, scale: f32) -> Result<[Surface; 2]> {
    let side = (16.0 * scale).round();
    let wide = (row.own.w / 2.0).round();
    let made = |n: usize, draw: fn(&Context, f32) -> Result<()>| -> Result<Surface> {
        let on = Surface::new(painter, side as u32, side as u32)?;
        on.paint(|dc| draw(dc, side / 16.0))?;
        on.place(row.own.x + wide * n as f32 + ((wide - side) / 2.0).floor(), ((high - side) / 2.0).floor())?;
        ground.hold(on.visual())?;
        Ok(on)
    };
    Ok([made(0, desk)?, made(1, windows_in_a_row)?])
}

/// A screen with nothing on it.
fn desk(dc: &Context, k: f32) -> Result<()> {
    let at = |x: f32, y: f32, w: f32, h: f32, r: f32| Shape { x: x * k, y: y * k, w: w * k, h: h * k, r: r * k };
    fill(dc, at(0.0, 1.0, 16.0, 12.0, 1.5), ink(255, 0xE8EEF2))?;
    shaded(dc, at(1.0, 2.0, 14.0, 10.0, 0.5), &[(0.0, ink(255, 0x8FD0F2)), (0.5, ink(255, 0x3C93CF)), (0.51, ink(255, 0x1F6FAE)), (1.0, ink(255, 0x4FB2A6))])?;
    fill(dc, at(6.0, 13.0, 4.0, 1.5, 0.0), ink(255, 0xB9C4CC))?;
    fill(dc, at(4.0, 14.0, 8.0, 1.5, 0.7), ink(255, 0xE8EEF2))
}

/// Three windows one before another, seen from the side.
fn windows_in_a_row(dc: &Context, k: f32) -> Result<()> {
    for (n, tint) in [(0.0, 0x2C73B4), (1.0, 0x4F9AD8), (2.0, 0x9CD2F5)] {
        let path = |x: f32, y: f32, grown: f32| {
            let (l, t, r, b) = (x - grown, y - grown, x + 7.0 + grown, y + 8.5 + grown);
            format!("M{l} {t}L{r} {}V{}L{l} {b}z", t + 1.6, b + 1.6)
        };
        // (In a square of 16 of ours, and of 24 of the drawings'.)
        logo(dc, &path(n * 4.0, n * 2.2, 0.0), (0.0, 0.0), 24.0 * k, ink(255, 0xF2F7FA))?;
        logo(dc, &path(n * 4.0 + 0.9, n * 2.2 + 1.2, -0.3).replace("7.6", "6.6"), (0.0, 0.0), 24.0 * k, ink(255, tint))?;
    }
    Ok(())
}

impl Bar {
    /// Each window has a button here, with its title.
    pub fn titled(&self) -> bool {
        self.skin().is_some_and(|s| s.titled())
    }

    /// Several windows are in the button in that place, and a click on it asks which.
    pub fn together(&self, n: usize) -> bool {
        self.titled() && self.shown.get(n).is_some_and(|app| app.1.count > 1)
    }

    /// A window's button, on a bar at the bottom, from the left of its place.
    fn titled_box(&self) -> Shape {
        let wide = self.flat.as_ref().map_or(0.0, |f| f.rows.lane.button);
        let (top, h) = (self.px(TOP), self.px(HIGH));
        Shape { x: 0.0, y: if self.screen.hangs() { self.px(self.high()) - top - h } else { top }, w: wide, h, r: self.px(ROUND) }
    }

    /// And what is in its lines, which are of 1 px at any scale.
    pub(in crate::bar) fn titled_inner(&self) -> Shape {
        let at = self.titled_box();
        Shape { x: INSIDE, y: at.y + INSIDE, w: at.w - 2.0 * INSIDE, h: at.h - 2.0 * INSIDE, r: (at.r - INSIDE).max(0.0) }
    }

    /// Where how far an app is goes under its icon, or that it asks: the inside of the button, from the left of that.
    pub(in crate::bar) fn titled_line(&self, n: usize) -> Shape {
        match self.shown.get(n) {
            Some(app) if app.1.count > 0 => self.titled_inner(),
            _ => Shape { x: 0.0, y: self.px(3.0), w: self.px(self.tile_wide()), h: self.px(self.high() - 6.0), r: self.px(2.0) },
        }
    }

    /// The plates of an app that has just come: the lines around, its glass, those of the one in front, and a pressed one.
    pub(in crate::bar) fn new_button(&self, painter: &Painter, f: &Flat, n: usize) -> Result<Vec<Plate>> {
        let (left, top) = self.tile_to(n);
        let on = |at: Shape| Shape { x: left + at.x, y: top + at.y, ..at };
        let (rim, within) = (on(self.titled_box()), on(self.titled_inner()));
        [(rim, &RIM), (within, &GLASS), (rim, &RIM_FRONT), (within, &FRONT), (within, &PRESSED)]
            .into_iter()
            .map(|(at, coat)| {
                let plate = Plate::new(painter, at, CLEAR)?.coated(coat)?.hidden()?;
                f.rows.hold_mark(&plate)?;
                Ok(plate)
            })
            .collect()
    }

    /// The button of app `n` is as its windows ask, and its icon stands in it. One without windows is an icon alone.
    pub(in crate::bar) fn titled_frame(&self, f: &Flat, n: usize, marks: Marks) -> Result<()> {
        let Some([rim, glass, rim_front, front, pressed]) = self.marks.get(n).map(Vec::as_slice) else { return Ok(()) };
        let (open, down, left) = (marks.count > 0, f.lit == (Some(Hit::App(n)), true), self.tile_at(n));
        let (whole, within) = (self.titled_box(), self.titled_inner());
        for (plate, at) in [(rim, whole), (glass, within), (rim_front, whole), (front, within), (pressed, within)] {
            plate.go(Shape { x: left + at.x, w: at.w, ..plate.to() })?;
        }
        let shows = |on: bool| if on { 1.0 } else { 0.0 };
        let front_is = open && marks.front.is_some();
        rim.show(shows(open), LIT)?;
        glass.show(shows(open && !front_is), LIT)?;
        rim_front.show(shows(front_is), LIT)?;
        front.show(shows(front_is), LIT)?;
        pressed.show(shows(open && down), FAST)?;
        let lead = if open { self.px(ICON_AT) - self.icon_at("").0 } else { 0.0 };
        self.tiles.get(n).map_or(Ok(()), |tile| tile.lean(lead))
    }

    /// What the button there says, all of it. None: it isn't one of a window.
    pub(in crate::bar) fn whole_title(&self, on: Hit) -> Option<String> {
        let Hit::App(n) = on else { return None };
        self.worn.get(n).filter(|_| self.titled())?.title.as_ref().map(|title| title.says.0.clone())
    }

    /// A window's title in a box of its own, away from the bar beside its picture, which is there; the glass, and the words.
    pub(in crate::bar) fn said_over(&self, engine: &Engine, painter: &Painter, title: &str, picture: Shape) -> Result<(Glass, Surface)> {
        let face = match &self.flat {
            Some(f) => f.word.tinted(self.ink(Kind::Name)),
            None => self.face.clone(),
        };
        let (gap, (wide, high)) = (self.px(3.0), face.measure(title)?);
        let (w, h) = (wide.min(self.px(280.0)) + self.px(22.0), self.px(self.skin().map_or(26.0, |s| s.name)));
        let most = (self.screen.size().0 - w - self.px(8.0)).max(0.0);
        let y = if self.screen.hangs() { picture.y + picture.h + gap } else { picture.y - gap - h };
        let at = Shape { x: (picture.x + ((picture.w - w) / 2.0).round()).clamp(self.px(8.0).min(most), most), y, w, h, r: self.curve(Kind::Name) };
        let glass = self.pane(engine, at, TINT, Kind::Name)?;
        glass.appear()?;
        let word = Surface::new(painter, w as u32, h as u32)?;
        word.paint(|dc| face.draw(dc, title, self.px(11.0), ((h - high) / 2.0).round(), w - self.px(22.0)))?;
        glass.hold(word.visual())?;
        Ok((glass, word))
    }

    /// The apps of the bar, in their order, are these: each button has its window's title, or how many there are and whose.
    pub(in crate::bar) fn entitle(&mut self, painter: &Painter, apps: &[Button]) -> Result<()> {
        let Some(f) = self.flat.as_ref().filter(|f| f.skin.titled()) else { return Ok(()) };
        let (px, high) = (|v: f32| (v * self.screen.scale).round(), self.px(self.high()));
        let at = self.icon_at("").0 + self.px(self.icon() + AFTER);
        let wide = (f.rows.lane.button - px(ICON_AT + self.icon() + AFTER + END)).max(1.0) as u32;
        let bold = Text::named(painter, "Segoe UI", px(12.0), 700, WHITE)?;
        let mut gone = Vec::new();
        for (worn, app) in self.worn.iter_mut().zip(apps) {
            let says = app.windows.first().map(|w| match app.windows.len() {
                1 if !w.title.is_empty() => (w.title.clone(), 1, wide),
                many => (wins::name(&app.app, Some(w.hwnd)), many, wide),
            });
            if worn.title.as_ref().map(|t| &t.says) == says.as_ref() {
                continue;
            }
            let old = worn.title.take();
            if let Some(says) = says {
                let on = Surface::new(painter, says.2, high as u32)?;
                on.paint(|dc| {
                    let (mut x, mut room) = (0.0, says.2 as f32);
                    let middle = |h: f32| ((high - h) / 2.0).round();
                    if says.1 > 1 {
                        let count = says.1.to_string();
                        let (w, h) = bold.measure(&count)?;
                        bold.draw(dc, &count, 0.0, middle(h), f32::MAX)?;
                        x = w + px(4.0);
                        room -= px(MANY) + x;
                        // (A small arrow down, at the end.)
                        logo(dc, "M0 0H24L12 13z", (says.2 as f32 - px(7.0), (high / 2.0).round() - px(1.0)), px(7.0), WHITE)?;
                    }
                    f.word.draw(dc, &says.0, x, middle(f.word.measure(&says.0)?.1), room)
                })?;
                on.place(at, 0.0)?;
                worn.tile.Children()?.InsertAtTop(on.visual())?;
                match &old {
                    Some(old) => on.cross(&old.on, TURN)?,
                    None => on.enter(0.0, 0.0)?,
                }
                worn.title = Some(Title { says, on });
            } else if let Some(old) = &old {
                old.on.leave()?;
            }
            gone.extend(old);
        }
        if !gone.is_empty() {
            self.bin(gone);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{SIZE, Seen, looked_at};
    use super::*;
    use lumbak_core::settings::Look;
    use lumbak_platform::wins::Win;

    /// So many windows of each app, and those without any are pins; as the loop has them, all together.
    fn windows(trial: &mut Seen, many: &[usize], front: isize) -> Result<()> {
        let mut hwnd = 0;
        let mut apps = Vec::new();
        for (n, many) in many.iter().enumerate() {
            let mut app = Button { app: Seen::app(n % 5), windows: Vec::new(), recent: 0 };
            for _ in 0..*many {
                hwnd += 1;
                app.windows.push(Win { hwnd, title: format!("Window {hwnd}, a made-up one"), app: app.app.clone(), minimized: false });
            }
            apps.push(app);
        }
        let apps = split(trial.bar.screen.input().0 as isize, &apps).unwrap_or(apps);
        trial.bar.show(&trial.painter, &mut trial.icons, &apps, front)
    }

    #[test]
    fn how_the_bar_looks() -> Result<()> {
        for (scale, name) in [(1.0, "100"), (1.25, "125"), (1.5, "150")] {
            let mut trial = Seen::new(Look::WindowsVista, false, scale)?;
            looked_at(&trial, &format!("vista-bar-{name}"))?;
            if scale == 1.0 {
                trial.point(Hit::App(1), 20.0)?;
                looked_at(&trial, "vista-bar-hot")?;
                trial.point(Hit::App(2), 0.0)?;
                looked_at(&trial, "vista-bar-hot-front")?;
                trial.point(Hit::Start, 0.0)?;
                looked_at(&trial, "vista-bar-hot-orb")?;
                trial.bar.point(None)?;
                windows(&mut trial, &[1, 1, 1, 2, 3], 4)?;
                looked_at(&trial, "vista-bar-many")?;
                windows(&mut trial, &[1, 2, 1, 3, 4], 4)?;
                looked_at(&trial, "vista-bar-together")?;
            }
        }
        let trial = Seen::new(Look::WindowsVista, true, 1.0)?;
        looked_at(&trial, "vista-bar-top")
    }

    /// With Windows' transparency off it is the same bar, and what is behind makes no difference.
    #[test]
    fn with_no_glass_it_is_solid() -> Result<()> {
        let mut trial = Seen::new(Look::WindowsVista, false, 1.0)?;
        crate::accent::no_glass();
        trial.bar.recolour()?;
        let seen = trial.seen("vista-bar-solid")?;
        let row: Vec<_> = (500..840).map(|x| seen.at(x, SIZE.1 - 1)).collect();
        assert!(row.iter().all(|px| *px == row[0]), "{row:?}");
        Ok(())
    }

    #[test]
    fn all_is_found_where_it_is_seen() -> Result<()> {
        for (hangs, scale) in [(false, 1.0), (true, 1.25), (false, 1.5)] {
            let trial = Seen::new(Look::WindowsVista, hangs, scale)?;
            let y = if hangs { 15.0 * scale } else { SIZE.1 as f32 - 15.0 * scale };
            for on in [Hit::Start, Hit::Desktop, Hit::Switch, Hit::App(0), Hit::App(1), Hit::App(2), Hit::Arrow, Hit::Tray(0), Hit::Sign(1), Hit::Clock] {
                let x = trial.bar.middle(on);
                assert!(trial.bar.hit(x, y) == Some(on), "{x} at {scale}");
            }
        }
        Ok(())
    }

    /// Each window has its button, and an app's go in one only while there is no room.
    #[test]
    fn windows_go_together_and_apart_again() -> Result<()> {
        let mut trial = Seen::new(Look::WindowsVista, false, 1.0)?;
        for (many, buttons, together) in [([0, 1, 1, 0, 0], 5, 0), ([1, 1, 1, 2, 2], 7, 0), ([1, 2, 1, 3, 4], 8, 1), ([1, 1, 1, 2, 2], 7, 0)] {
            windows(&mut trial, &many, 1)?;
            windows(&mut trial, &many, 1)?;
            assert_eq!((trial.bar.shown.len(), (0..trial.bar.shown.len()).filter(|n| trial.bar.together(*n)).count()), (buttons, together), "{many:?}");
        }
        Ok(())
    }

    /// Over a window's button is what it says, and then its picture with that over it; over one of several, only whose they are.
    #[test]
    fn a_picture_has_its_title_over_it() -> Result<()> {
        let mut trial = Seen::new(Look::WindowsVista, false, 1.0)?;
        let peek = |trial: &mut Seen, on: usize, windows: &[(isize, &str)]| trial.bar.peek(&trial.engine, &trial.painter, Some((Hit::App(on), "Made up")), windows);
        peek(&mut trial, 5, &[])?;
        trial.seen("vista-name")?;
        assert!(trial.bar.peek.as_ref().is_some_and(|p| p.name.starts_with("A letter with a title") && p.said.is_none()));
        peek(&mut trial, 5, &[(6, "A letter with a title that has no room in its button - Notes")])?;
        trial.seen("vista-picture")?;
        let Some((at, said)) = trial.bar.peek.as_ref().and_then(|p| Some((p.at, p.said.as_ref()?.0.to()))) else { panic!("no title") };
        assert!(said.y + said.h < at.y && at.y + at.h < trial.bar.ground().y && said.x >= 0.0);
        // (Its cross is on it.)
        assert!(trial.bar.controls_of(6).iter().any(|c| c.0 == Control::Close));
        windows(&mut trial, &[0, 1, 1, 4, 5], 1)?;
        windows(&mut trial, &[0, 1, 1, 4, 5], 1)?;
        let of_many = (0..trial.bar.shown.len()).find(|n| trial.bar.together(*n)).expect("some go together");
        peek(&mut trial, of_many, &[(4, "One"), (5, "Another")])?;
        assert!(trial.bar.peek.as_ref().is_some_and(|p| p.windows.is_empty()));
        Ok(())
    }

    /// The windows of one button are chosen in a list over it, from its left.
    #[test]
    fn a_list_of_windows_stands_on_their_button() -> Result<()> {
        use crate::bar::apps::menu::{About, Act, Of};
        let mut trial = Seen::new(Look::WindowsVista, false, 1.0)?;
        let app = Button { app: Seen::app(3), windows: ["Notes", "A letter with a long title - Notes", "Report"].iter().enumerate().map(|(n, title)| Win { hwnd: n as isize + 4, title: title.to_string(), app: Seen::app(3), minimized: false }).collect(), recent: 4 };
        let (x, y) = (trial.bar.middle(Hit::App(3)), SIZE.1 as f32 - 15.0);
        trial.bar.menu(&trial.engine, &trial.painter, (x, y), Some(&About { on: Hit::App(3), name: "", of: Of::Windows(&app) }))?;
        let acts = trial.bar.acts();
        assert_eq!(acts.iter().map(|a| a.0).collect::<Vec<_>>(), [4, 5, 6].map(Act::Window));
        let at = trial.bar.menu.as_ref().map(|m| m.at).expect("shows");
        assert_eq!(Some(at.x), trial.bar.span(Hit::App(3)).map(|s| s.x));
        trial.bar.point_menu(Some((acts[1].1.x + 20.0, acts[1].1.y + 8.0)))?;
        trial.seen("vista-list")?;
        // What a right click brings is a plain sheet, over a window's button too.
        trial.bar.menu(&trial.engine, &trial.painter, (x, y), Some(&About { on: Hit::App(3), name: "Notes", of: Of::App(&app, true) }))?;
        trial.seen("vista-menu")?;
        Ok(())
    }
}
