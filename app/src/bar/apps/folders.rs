//! A folder among the apps (`lumbak_core::folders`), whose face is a picture as any app's (`own_icons`); and open, a glass
//! that grows out of its place with its name and all its apps, their names under them, and goes back into it. An app is
//! taken out by dragging it onto the bar, where it goes on as any app in the hand (`arrange.rs`). What is over one of them
//! when the pointer rests there is what is over an app of the bar ([`Bar::peek`]).
//!
//! The name at its head is a field from a click on it until Enter, Esc or a press elsewhere.
//!
//! Everything is painted when it comes, once, and the name as it is typed; the rest is the compositor's. Closed, a folder
//! is its face and nothing else.
//!
//! On a flat bar it stands over its place as the drawer does over its arrow, made as each Windows made that: Windows 10's and
//! 8.1's a sheet of the bar's colour, Windows 7's a jump list, with its name in blue. What says there that an app is open is
//! what says it on that bar.
use crate::bar::looks::skin::Under;
use crate::bar::start::{SELECT_ALL, written};
use crate::bar::*;
use lumbak_core::calls::Badge;
use lumbak_core::field::Field;
use lumbak_core::folders::{self, HOLD};
use lumbak_core::settings::Part;

/// The plate of its face, as high as an app's icon ends; and with small icons.
const PLATE: f32 = 24.0;
const PLATE_SMALL: f32 = 18.0;
/// (In the islands: on a higher bar, as much further as its middle is.)
const TOP: f32 = 4.0;
const TOP_STANDING: f32 = 8.0;
const FACED: Color = Color { A: 40, ..WHITE };
/// What an app takes of an open one: its icon, its name, and the mark that says it is open.
const BOX: (f32, f32) = (84.0, 80.0);
pub(in crate::bar) const PICTURE: f32 = 32.0;
const PICTURE_TOP: f32 = 12.0;
const NAME_TOP: f32 = 50.0;
const DOT: (f32, f32, f32) = (5.0, 3.0, 71.0);
/// The head over them, with its name; from its ends to that; the caret in it; the name itself, and how much is seen of the
/// plate under it with the pointer there, of what there is while it is written.
const HEAD: f32 = 30.0;
const PAD: f32 = 12.0;
const CARET: (f32, f32) = (2.0, 16.0);
const NAMED: Color = Color { A: 220, ..WHITE };
const UNNAMED: Color = Color { A: 140, ..WHITE };
const POINTED: f32 = 0.5;
/// How long the name takes to be another, ms.
const TURN: u32 = 160;
/// Around them all; and in Windows 7's, whose sheet is inside a frame.
const EDGE: f32 = 8.0;
const EDGE_7: f32 = 11.0;
const ROUND: f32 = 14.0;
/// Between it and the sides of the screen.
const AIR: f32 = 8.0;
/// As dark as the menu: there to be read.
const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
const LIGHT: Color = Color { A: 30, ..WHITE };
/// What shows under an app that another is held over: how wide and how high, and its colour.
const RING: (f32, f32) = (38.0, 32.0);
const RINGED: Color = Color { A: 70, ..WHITE };
/// On a flat bar, an open app's mark in a folder: Windows 10's line, from the ends of its box; the plate behind its icon in the others,
/// so much bigger, whose lines and colour in Windows 7's are of what is chosen there; and of one that asks for the user there.
const LINE_AIR: f32 = 6.0;
const PLATED: f32 = 5.0;
const CHOSEN_7: [Color; 2] = [Color { A: 255, R: 0xD3, G: 0xE5, B: 0xFC }, Color { A: 255, R: 0x7D, G: 0xA2, B: 0xCE }];
const ASKING_7: Color = Color { A: 255, R: 0xFB, G: 0xD0, B: 0x82 };
/// The plate under an app in the hand, how far the pointer goes before it is there, and how near the bar it is on it.
const HAND: f32 = 46.0;
const HELD: Color = Color { A: 214, R: 34, G: 38, B: 48 };
const FAR: f32 = 6.0;
const NEAR: f32 = 5.0;
/// How long one let go takes back to its place, in ms.
const BACK: u32 = 240;

/// What a bar has of folders besides their faces.
#[derive(Default)]
pub(in crate::bar) struct Folding {
    open: Option<Open>,
    /// The last that was opened, by its key.
    last: String,
    /// Under the app that the one in the hand is held over.
    ring: Option<Plate>,
    held: Option<Held>,
}

struct Cell {
    app: String,
    name: String,
    face: Surface,
    mark: Plate,
    /// One of its windows asks for the user.
    asks: std::cell::Cell<bool>,
    /// Its icon is still being read.
    waits: bool,
    /// What it says on its button, at its icon's corner (`calls.rs`).
    badge: Option<(Badge, Surface)>,
    /// On a flat bar, its icon for the band over its windows' pictures.
    small: Option<Icon>,
}

/// The head of an open one.
struct Head {
    lit: Plate,
    line: Surface,
    caret: Plate,
    name: String,
    /// The name as it is being written.
    field: Option<Field>,
    pointed: bool,
}

impl Head {
    fn light(&self) -> Result<()> {
        self.lit.show(if self.field.is_some() { 1.0 } else if self.pointed { POINTED } else { 0.0 }, TURN.into())
    }
}

struct Open {
    /// The folder, by its key.
    folder: String,
    head: Head,
    at: Shape,
    /// Where it came out of.
    from: Shape,
    lit: Option<usize>,
    light: Plate,
    cells: Vec<Cell>,
    /// In Windows 7's, under its name.
    _rule: Option<Plate>,
    glass: Glass,
}

/// What the button went down on in an open folder, until it comes up.
struct Held {
    cell: usize,
    start: (f32, f32),
    /// From the icon's middle to the pointer.
    grab: (f32, f32),
    hold: Hold,
}

enum Hold {
    /// It may still be a click.
    Down,
    Drag(Surface),
    /// The folder has gone from under it: the button that has still to come up does nothing.
    Spent,
}

/// What a move with the button down came to.
pub enum Pulled {
    /// No app of an open folder is dragged.
    Not,
    Goes,
    /// That one is over the bar's apps: it is the bar's from here on.
    Out(String),
}

impl Bar {
    /// An app's icon in the middle of a square of `side` with its corner at `at`, as big as it was read: no bigger than the
    /// square, but for a glow, which hangs out of it. Or, with none, the app's initial on a plate.
    pub(in crate::bar) fn app_icon(&self, dc: &Context, icon: Option<&Icon>, app: &str, at: (f32, f32), side: f32) -> Result<()> {
        if let Some(p) = icon {
            let (w, h) = (p.w as f32, p.h as f32);
            return picture(dc, &p.bgra, (p.w, p.h), (at.0 + ((side - w) / 2.0).round(), at.1 + ((side - h) / 2.0).round()), (w, h));
        }
        if folding::is(app) {
            // (Its picture is still being read.)
            return fill(dc, Shape { x: at.0, y: at.1, w: side, h: side, r: self.round(7.0) }, FACED);
        }
        fill(dc, Shape { x: at.0, y: at.1, w: side, h: side, r: self.round(7.0) }, Color { A: 60, ..WHITE })?;
        let name = app.rsplit(['\\', '/', '!']).next().unwrap_or(app);
        let initial = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().to_string();
        let (w, th) = self.letter.measure(&initial)?;
        self.letter.draw(dc, &initial, at.0 + (side - w) / 2.0, at.1 + (side - th) / 2.0, f32::MAX)
    }

    fn plated(&self) -> f32 {
        if self.titled() { PLATE_SMALL } else { PLATE }
    }

    /// Where the plate of a folder's face is in its tile: as far from the marks as an app's icon.
    fn plate(&self) -> (f32, f32) {
        let plate = self.px(self.plated());
        let along = ((self.px(self.tile_wide()) - plate) / 2.0).round();
        let at = self.stood(Shape { x: along, y: self.px(if self.stands() { TOP_STANDING } else { TOP + (self.high() - HEIGHT) / 2.0 }), w: plate, h: plate, r: 0.0 });
        (at.x, at.y)
    }

    /// The place of the button in `n`, as a drop on the pill: an open folder comes out of it.
    fn folder_box(&self, n: usize) -> Shape {
        let (apps, side) = (self.shapes()[Part::Apps as usize], self.px(self.plated()));
        let across = self.pair((apps.x, apps.y)).1 + self.pair(self.plate()).1;
        let (x, y) = self.pair(((self.middle(Hit::App(n)) - side / 2.0).round(), across));
        Shape { x, y, w: side, h: side, r: self.round(7.0) }
    }

    /// The folder in place `n` opens over it, in place of any panel; `apps` are all there are.
    pub fn folder_open(&mut self, engine: &Engine, painter: &Painter, icons: &mut Icons, n: usize, apps: &[Button]) -> Result<()> {
        self.folder_away()?;
        self.bring(n);
        let Some(folder) = self.shown.get(n).map(|s| s.0.clone()) else { return Ok(()) };
        self.folding.last.clone_from(&folder);
        self.open(Some(Panel::Folder))?;
        let held: Vec<&str> = folders::inside(&folder).collect();
        // ponytail: no roll. Past some sixty apps it is higher than the screen.
        let (columns, rows) = folders::grid(held.len());
        let ((cw, ch), edge) = ((self.px(BOX.0), self.px(BOX.1)), self.folder_edge());
        let head = self.px(HEAD);
        let (w, h) = (cw * columns as f32 + 2.0 * edge, head + ch * rows as f32 + 2.0 * edge);
        // (Where the tray's drawer stands, over its arrow.)
        let (r, air) = if self.flat() { (self.curve(Kind::Drawer), self.above()) } else { (edge + self.px(ROUND), self.px(AIR)) };
        let at = Shape { r, ..self.on_foot(self.floor(), self.middle(Hit::App(n)), (w, h), air) };
        // (A flat one comes up a little over its place, not out of it.)
        let from = if self.flat() { self.low(at, flat::UP_LITTLE) } else { self.folder_box(n) };

        let glass = match &self.flat {
            Some(f) if self.aero() => f.dye().jump(&f.ground, &self.screen, from)?,
            _ => self.pane(engine, from, PANE, Kind::Drawer)?,
        };
        glass.appear()?;
        let light = self.folder_light(painter, Shape { x: 0.0, y: 0.0, w: cw, h: ch, r: 0.0 })?;
        light.visual().SetOpacity(0.0)?;
        glass.hold(light.visual())?;
        // (It all hangs from the glass's top left corner: as it grows it rides with it.)
        let lit = self.folder_light(painter, Shape { x: edge, y: edge, w: w - 2.0 * edge, h: head - self.px(2.0), r: 0.0 })?.hidden()?;
        glass.hold(lit.visual())?;
        let rule = self.aero().then(|| Plate::new(painter, Shape { x: edge, y: edge + head - 1.0, w: w - 2.0 * edge, h: 1.0, r: 0.0 }, menu::menu7::RULE)).transpose()?;
        if let Some(rule) = &rule {
            glass.hold(rule.visual())?;
        }
        let (line, caret) = self.head_line(painter, &glass, w - 2.0 * edge)?;
        let head_of = Head { lit, line, caret, name: own_icons::name_of(&folder), field: None, pointed: false };
        self.head_says(&head_of)?;
        head_of.line.enter(0.0, self.px(6.0))?;
        let mut cells = Vec::new();
        for (i, app) in held.into_iter().enumerate() {
            let (x, y) = (edge + cw * (i % columns) as f32, edge + head + ch * (i / columns) as f32);
            // (Over the light, and under the icon.)
            let mark = self.cell_mark(painter, (x, y))?;
            glass.hold(mark.visual())?;
            let face = Surface::new(painter, cw as u32, ch as u32)?;
            face.place(x, y)?;
            glass.hold(face.visual())?;
            let mut cell = Cell { app: app.to_string(), name: wins::name(app, None), face, mark, asks: Default::default(), waits: true, badge: None, small: None };
            self.paint_cell(icons, &mut cell)?;
            cell.face.enter(0.0, self.px(6.0))?;
            cells.push(cell);
        }
        glass.go(at)?;
        self.folding.open = Some(Open { folder, head: head_of, at, from, lit: None, light, cells, _rule: rule, glass });
        self.folder_marks(apps)?;
        self.folder_badges(painter, apps)?;
        self.lay()
    }

    /// What is around all of it.
    fn folder_edge(&self) -> f32 {
        self.px(if self.aero() { EDGE_7 } else { EDGE })
    }

    /// How round the light under one of its apps is.
    fn folder_round(&self) -> f32 {
        if self.aero() { self.px(flyout::ROUND) } else { self.round(ROUND) }
    }

    /// The light under what the pointer is on in it.
    fn folder_light(&self, painter: &Painter, at: Shape) -> Result<Plate> {
        let light = Plate::new(painter, Shape { r: self.folder_round(), ..at }, LIGHT)?;
        if self.aero() { light.coated(&flyout::HOT) } else { Ok(light) }
    }

    /// What says that the app whose box has that corner is open, out of sight: a dot under its name; or as that bar's own.
    fn cell_mark(&self, painter: &Painter, (x, y): (f32, f32)) -> Result<Plate> {
        let (cw, ch) = (self.px(BOX.0), self.px(BOX.1));
        let at = match self.skin().map(|s| s.under) {
            None => {
                let dot = (self.px(DOT.0), self.px(DOT.1));
                Shape { x: x + ((cw - dot.0) / 2.0).round(), y: y + self.px(DOT.2), w: dot.0, h: dot.1, r: dot.1 / 2.0 }
            }
            Some(Under::Line) => {
                let (air, tall) = (self.px(LINE_AIR), self.px(lumbak_core::flat::TALL));
                Shape { x: x + air, y: y + ch - tall, w: cw - 2.0 * air, h: tall, r: 0.0 }
            }
            Some(_) => {
                let (icon, out, side) = (self.folder_icon(), self.px(PLATED), self.px(PICTURE + 2.0 * PLATED));
                Shape { x: x + icon.0 - out, y: y + icon.1 - out, w: side, h: side, r: self.folder_round() }
            }
        };
        let mark = Plate::new(painter, at, self.cell_colour(false))?.hidden()?;
        match self.skin().map(|s| s.under) {
            Some(Under::Sheets) => mark.edge(self.px(1.0), marks81::OPEN[0])?,
            Some(Under::Frames | Under::Titles) => mark.edge(self.px(1.0), CHOSEN_7[1])?,
            _ => {}
        }
        Ok(mark)
    }

    /// Its colour, by whether one of the app's windows asks for the user.
    fn cell_colour(&self, asks: bool) -> Color {
        match self.skin().map(|s| s.under) {
            None => marks::colour(asks),
            Some(Under::Frames | Under::Titles) => if asks { ASKING_7 } else { CHOSEN_7[0] },
            Some(_) if asks => calls::ORANGE,
            Some(Under::Line) => self.accent(true),
            Some(Under::Sheets) => marks81::OPEN[1],
        }
    }

    /// The button on the bar of the one that is open, or on its way to be.
    pub(in crate::bar) fn folder_hit(&self) -> Option<Hit> {
        self.shown.iter().position(|s| s.0 == self.folding.last).map(Hit::App)
    }

    /// The small icon of app `n` of it, on a flat bar.
    pub(in crate::bar) fn folder_small(&self, n: usize) -> Option<&Icon> {
        self.folding.open.as_ref()?.cells.get(n)?.small.as_ref()
    }

    // ---- Its name

    /// A line for the name in a head `wide` px wide, in its place on `glass`, and the caret on it.
    fn head_line(&self, painter: &Painter, glass: &Glass, wide: f32) -> Result<(Surface, Plate)> {
        let (head, pad, size) = (self.px(HEAD), self.px(PAD), (self.px(CARET.0), self.px(CARET.1)));
        let line = Surface::new(painter, (wide - 2.0 * pad) as u32, head as u32)?;
        line.place(self.folder_edge() + pad, self.folder_edge())?;
        glass.hold(line.visual())?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: ((head - size.1) / 2.0).round(), w: size.0, h: size.1, r: self.px(1.0) }, self.lit(false))?;
        caret.visual().SetOpacity(0.0)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        Ok((line, caret))
    }

    /// The name there is on the head's line, or as far as it is written; with none, what it is.
    fn head_says(&self, head: &Head) -> Result<()> {
        // (On Windows 7's, as the name over a jump list.)
        let (named, unnamed) = if self.aero() { (menu::menu7::BLUE, flyout::GREY) } else { (NAMED, UNNAMED) };
        let (hint, pen) = (crate::say("Folder", "Carpeta"), self.dim.tinted(named));
        if let Some(field) = &head.field {
            written(&head.line, &head.caret, &pen, field, hint, self.screen.scale)?;
            return head.caret.blink();
        }
        let (what, pen) = if head.name.is_empty() { (hint, pen.tinted(unnamed)) } else { (&head.name[..], pen) };
        let ((_, th), (w, h)) = (pen.measure(what)?, head.line.size());
        head.line.paint(|dc| pen.draw(dc, what, 0.0, ((h as f32 - th) / 2.0).round(), w as f32))
    }

    /// It is another kind of line from now on, a field or a name: that one comes through the one there was.
    fn head_turns(&mut self, painter: &Painter) -> Result<()> {
        let Some(mut open) = self.folding.open.take() else { return Ok(()) };
        let new = self.head_line(painter, &open.glass, open.at.w - 2.0 * self.folder_edge())?;
        let old = (std::mem::replace(&mut open.head.line, new.0), std::mem::replace(&mut open.head.caret, new.1));
        self.head_says(&open.head)?;
        old.1.fade(0.0)?;
        open.head.line.cross(&old.0, TURN)?;
        open.head.light()?;
        self.bin(old);
        self.folding.open = Some(open);
        Ok(())
    }

    /// The open folder's name is being written, on the bar or in the Start menu.
    pub fn naming(&self) -> bool {
        self.folding.open.as_ref().is_some_and(|open| open.head.field.is_some()) || self.naming_start()
    }

    /// It is from now on, with all there was selected.
    pub fn name_folder(&mut self, painter: &Painter) -> Result<()> {
        let Some(open) = self.folding.open.as_mut().filter(|open| open.head.field.is_none()) else { return Ok(()) };
        let mut field = Field::long(folders::NAME);
        field.paste(&open.head.name);
        field.typed(SELECT_ALL);
        open.head.field = Some(field);
        self.head_turns(painter)
    }

    /// Something was typed in it, or pasted.
    pub fn name_typed(&mut self, units: impl Iterator<Item = u16>) -> Result<()> {
        if self.naming_start() {
            return self.start_name_typed(units);
        }
        let Some(open) = &mut self.folding.open else { return Ok(()) };
        let Some(field) = &mut open.head.field else { return Ok(()) };
        let mut other = false;
        for unit in units {
            other |= field.typed(unit);
        }
        match &self.folding.open {
            Some(open) if other => self.head_says(&open.head),
            _ => Ok(()),
        }
    }

    /// It is written, and to be kept or as it was. The folder, by its key, and its name, if that is another.
    pub fn name_done(&mut self, painter: &Painter, keep: bool) -> Result<Option<(String, String)>> {
        let Some(open) = &mut self.folding.open else { return Ok(None) };
        let Some(field) = open.head.field.take() else { return Ok(None) };
        let name = Some(folders::named(field.text())).filter(|name| keep && *name != open.head.name);
        if let Some(name) = &name {
            open.head.name.clone_from(name);
        }
        let said = name.map(|name| (open.folder.clone(), name));
        self.head_turns(painter)?;
        Ok(said)
    }

    /// An app of an open folder: its icon (nothing in its place while that is being read) and its name.
    fn paint_cell(&self, icons: &mut Icons, cell: &mut Cell) -> Result<()> {
        let (wide, side) = (self.px(BOX.0), self.px(PICTURE));
        let icon = icons.dressed(&cell.app, side as u32).map(|p| Icon { w: p.w, h: p.h, bgra: p.bgra.clone() });
        let there = icon.is_some() || !icons.waits(&cell.app, side as u32, true);
        cell.waits = !there;
        if self.flat() {
            let small = self.px(SMALL) as u32;
            cell.small = icons.copy(&cell.app, small);
            cell.waits |= icons.waits(&cell.app, small, false);
        }
        let (tw, room) = (self.dim.measure(&cell.name)?.0, wide - self.px(12.0));
        let black = self.aero().then(|| self.dim.tinted(flyout::BLACK));
        let pen = black.as_ref().unwrap_or(&self.dim);
        cell.face.paint(|dc| {
            if there {
                self.app_icon(dc, icon.as_ref(), &cell.app, (((wide - side) / 2.0).round(), self.px(PICTURE_TOP)), side)?;
            }
            pen.draw(dc, &cell.name, ((wide - tw.min(room)) / 2.0).round(), self.px(NAME_TOP), room)
        })
    }

    /// Icons came: the apps of an open folder that waited for theirs have it.
    pub(in crate::bar) fn folder_icons(&mut self, icons: &mut Icons) -> Result<()> {
        let Some(mut open) = self.folding.open.take() else { return Ok(()) };
        let painted = open.cells.iter_mut().filter(|cell| cell.waits).try_for_each(|cell| self.paint_cell(icons, cell));
        self.folding.open = Some(open);
        painted
    }

    /// Which apps of the open folder have a window, of `apps`, and which of those ask for the user.
    pub fn folder_marks(&self, apps: &[Button]) -> Result<()> {
        let Some(open) = &self.folding.open else { return Ok(()) };
        let asking = lumbak_platform::calls::asking();
        for cell in &open.cells {
            let windows = apps.iter().find(|b| wins::same_key(&b.app, &cell.app)).map_or(&[][..], |b| &b.windows);
            let asks = windows.iter().any(|w| asking.contains(&w.hwnd));
            if cell.asks.replace(asks) != asks {
                cell.mark.tint(self.cell_colour(asks))?;
            }
            cell.mark.show(if windows.is_empty() { 0.0 } else if asks || self.flat() { 1.0 } else { 0.6 }, 160)?;
        }
        Ok(())
    }

    /// The corner of an app's icon in its cell.
    pub(in crate::bar) fn folder_icon(&self) -> (f32, f32) {
        (((self.px(BOX.0) - self.px(PICTURE)) / 2.0).round(), self.px(PICTURE_TOP))
    }

    /// What app `n` of the open folder says.
    pub(in crate::bar) fn folder_says(&self, n: usize) -> Option<&Badge> {
        self.folding.open.as_ref()?.cells.get(n)?.badge.as_ref().map(|b| &b.0)
    }

    /// App `n` of the open folder says that, painted and with its place; what it said, if that was another, is on its way out.
    pub(in crate::bar) fn folder_badge(&mut self, n: usize, now: Option<Badge>, made: Option<(Surface, (f32, f32))>) -> Result<Option<Surface>> {
        let Some(cell) = self.folding.open.as_mut().and_then(|open| open.cells.get_mut(n)) else { return Ok(None) };
        let old = cell.badge.take().map(|b| b.1);
        if let Some(old) = &old {
            old.shrink()?;
        }
        if let (Some(now), Some((new, at))) = (now, made) {
            new.place(at.0, at.1)?;
            cell.face.visual().Children()?.InsertAtTop(new.visual())?;
            new.pop()?;
            cell.badge = Some((now, new));
        }
        Ok(old)
    }

    /// The open folder, if there is one, goes back into its place, and what was dragged with it.
    pub(in crate::bar) fn folder_away(&mut self) -> Result<()> {
        if self.folding.open.is_some() && self.peek.as_ref().is_some_and(|p| matches!(p.on, Hit::Inside(_))) {
            self.peek_away()?;
        }
        let Some(open) = self.folding.open.take() else { return Ok(()) };
        if let Some(held) = &mut self.folding.held
            && let Hold::Drag(hand) = std::mem::replace(&mut held.hold, Hold::Spent)
        {
            hand.leave()?;
            self.bin(hand);
        }
        let to = match self.shown.iter().position(|s| s.0 == open.folder) {
            _ if self.flat() => self.low(open.at, flat::UP_LITTLE),
            Some(n) => self.folder_box(n),
            None => open.from,
        };
        open.cells.iter().try_for_each(|cell| cell.face.leave().and_then(|()| cell.mark.show(0.0, 80)))?;
        open.head.line.leave()?;
        open.glass.go(to)?;
        open.glass.fade(0.0)?;
        self.bin(open);
        Ok(())
    }

    /// The folder that is open, by its key.
    pub fn folded(&self) -> Option<&str> {
        self.folding.open.as_ref().map(|open| &open.folder[..])
    }

    /// The app in that place of the open folder.
    pub fn folder_app(&self, n: usize) -> Option<&str> {
        self.folding.open.as_ref()?.cells.get(n).map(|cell| &cell.app[..])
    }

    /// Where the open folder is, for the pointer.
    pub(in crate::bar) fn folder_at(&self) -> Option<Shape> {
        self.folding.open.as_ref().map(|open| open.at)
    }

    /// The box of app `n` of the open folder, in the screen's window.
    pub(in crate::bar) fn folder_cell(&self, n: usize) -> Option<Shape> {
        let open = self.folding.open.as_ref()?;
        let (columns, (w, h)) = (folders::grid(open.cells.len()).0, (self.px(BOX.0), self.px(BOX.1)));
        let edge = self.folder_edge();
        Some(Shape { x: open.at.x + edge + w * (n % columns) as f32, y: open.at.y + edge + self.px(HEAD) + h * (n / columns) as f32, w, h, r: self.folder_round() })
    }

    /// The middle of its icon.
    fn folder_picture(&self, n: usize) -> Option<(f32, f32)> {
        self.folder_cell(n).map(|s| (s.x + s.w / 2.0, s.y + self.px(PICTURE_TOP + PICTURE / 2.0)))
    }

    /// What of the open folder is at that point: an app, or nothing in particular.
    pub(in crate::bar) fn hit_folder(&self, x: f32, y: f32) -> Option<Hit> {
        let open = self.folding.open.as_ref()?;
        let (at, edge, head) = (open.at, self.folder_edge(), self.px(HEAD));
        if x < at.x || x >= at.x + at.w || y < at.y || y >= at.y + at.h {
            return None;
        }
        let (x, y) = (x - at.x - edge, y - at.y - edge);
        if y >= 0.0 && y < head && x >= 0.0 && x < at.w - 2.0 * edge {
            return Some(Hit::Head);
        }
        let cell = folders::cell_at(x, y - head, (self.px(BOX.0), self.px(BOX.1)), open.cells.len());
        Some(cell.map_or(Hit::Folder, Hit::Inside))
    }

    /// The pointer is on that: the light goes under it, or out.
    pub(in crate::bar) fn point_folder(&mut self, hit: Option<Hit>) -> Result<()> {
        // (On what is over one of its apps, that one stays lit.)
        let hit = match (hit, &self.peek) {
            (Some(Hit::Peek(_)), Some(p)) => Some(p.on),
            _ => hit,
        };
        if let Some(head) = self.folding.open.as_mut().map(|open| &mut open.head)
            && std::mem::replace(&mut head.pointed, hit == Some(Hit::Head)) != (hit == Some(Hit::Head))
        {
            head.light()?;
        }
        let lit = if let Some(Hit::Inside(n)) = hit { Some(n) } else { None };
        let place = lit.and_then(|n| self.folder_cell(n));
        let Some(open) = self.folding.open.as_mut().filter(|open| open.lit != lit) else { return Ok(()) };
        if let Some(cell) = place {
            let to = Shape { x: cell.x - open.at.x, y: cell.y - open.at.y, ..cell };
            if open.lit.is_some() { open.light.go(to)? } else { open.light.put(to)? } // (it was out: it appears there)
        }
        if lit.is_some() != open.lit.is_some() {
            open.light.fade(if lit.is_some() { 1.0 } else { 0.0 })?;
        }
        open.lit = lit;
        Ok(())
    }

    // ---- An app of the open folder, dragged

    /// The button went down there. True if it was on an app of the open folder, which may be the start of a drag.
    pub fn folder_down(&mut self, x: f32, y: f32) -> bool {
        self.folding.held = None;
        let Some(Hit::Inside(cell)) = self.hit(x, y) else { return false };
        let Some((mx, my)) = self.folder_picture(cell) else { return false };
        self.folding.held = Some(Held { cell, start: (x, y), grab: (x - mx, y - my), hold: Hold::Down });
        true
    }

    /// The pointer moved. The app is taken once it has gone some way, and goes along at once: a copy of it on a plate.
    pub fn folder_move(&mut self, painter: &Painter, icons: &mut Icons, x: f32, y: f32) -> Result<Pulled> {
        let (half, near) = (self.px(HAND) / 2.0, self.px(NEAR));
        // (A flat bar is one from end to end.)
        let apps = if self.flat() { self.ground() } else { self.shapes()[Part::Apps as usize] };
        let Some(held) = &self.folding.held else { return Ok(Pulled::Not) };
        let (cell, to) = (held.cell, (x - held.grab.0 - half, y - held.grab.1 - half));
        match &held.hold {
            Hold::Spent => Ok(Pulled::Goes),
            Hold::Down if (x - held.start.0).hypot(y - held.start.1) < self.px(FAR) => Ok(Pulled::Not),
            Hold::Down => {
                let Some(app) = self.folder_app(cell) else { return Ok(Pulled::Not) };
                let (hand, side) = (Surface::new(painter, 2 * half as u32, 2 * half as u32)?, self.px(PICTURE));
                let corner = (half - side / 2.0).round();
                hand.paint(|dc| {
                    // (Windows' own bars drag the icon alone.)
                    if !self.flat() {
                        fill(dc, Shape { x: 0.0, y: 0.0, w: 2.0 * half, h: 2.0 * half, r: self.round(ROUND) }, HELD)?;
                    }
                    self.app_icon(dc, icons.dressed(app, side as u32), app, (corner, corner), side)
                })?;
                hand.place(to.0, to.1)?;
                self.screen.over(hand.visual())?;
                hand.enter(0.0, 0.0)?;
                if let Some(cell) = self.folding.open.as_ref().and_then(|open| open.cells.get(cell)) {
                    cell.face.fade(0.0)?;
                }
                self.point_folder(None)?;
                self.peek_away()?;
                if let Some(held) = &mut self.folding.held {
                    held.hold = Hold::Drag(hand);
                }
                Ok(Pulled::Goes)
            }
            Hold::Drag(_) if x >= apps.x - near && x < apps.x + apps.w + near && y >= apps.y - near && y < apps.y + apps.h + near => {
                let app = self.folder_app(cell).map(str::to_string);
                if let Some(Held { hold: Hold::Drag(hand), .. }) = self.folding.held.take() {
                    hand.leave()?; // (the bar's own tile of it comes in its place)
                    self.bin(hand);
                }
                Ok(app.map_or(Pulled::Goes, Pulled::Out))
            }
            Hold::Drag(hand) => hand.place(to.0, to.1).map(|()| Pulled::Goes),
        }
    }

    /// An app of the open folder is in the hand.
    pub fn folder_pulls(&self) -> bool {
        matches!(self.folding.held, Some(Held { hold: Hold::Drag(_), .. }))
    }

    /// The button came up. False: nothing was dragged, so it is a click. Let go anywhere but on the bar, the app goes back to
    /// its place in the folder.
    pub fn folder_up(&mut self) -> Result<bool> {
        let Some(held) = self.folding.held.take() else { return Ok(false) };
        let hand = match held.hold {
            Hold::Down => return Ok(false),
            Hold::Spent => return Ok(true),
            Hold::Drag(hand) => hand,
        };
        let half = hand.size().0 as f32 / 2.0;
        match (self.folder_picture(held.cell), self.folding.open.as_ref().and_then(|open| open.cells.get(held.cell))) {
            (Some((x, y)), Some(cell)) => {
                hand.slide(x - half, y - half)?;
                hand.fade_after(BACK, 0.0)?; // with the app under it, whole again
                cell.face.fade_after(BACK / 2, 1.0)?;
            }
            _ => hand.leave()?,
        }
        self.bin(hand);
        Ok(true)
    }

    // ---- An app of the bar held over another

    /// That the one in the hand is over the one in place `k` shows once it has been long enough. The compositor
    /// waits, so there is no timer.
    pub(in crate::bar) fn ring(&mut self, painter: &Painter, k: usize) -> Result<()> {
        self.ring_off()?;
        if let Some(f) = &self.flat {
            // All of its button, as whatever is lit there; among the marks, for its row may be another than the first.
            let ((x, y), (w, h)) = (self.tile_to(k), self.pair((self.px(self.button()), self.px(self.high()))));
            let ring = Plate::new(painter, Shape { x, y, w, h, r: if self.aero() { self.px(flyout::ROUND) } else { 0.0 } }, RINGED)?;
            let ring = if self.aero() { ring.coated(&aero::HOT)? } else { ring };
            ring.visual().SetOpacity(0.0)?;
            f.rows.hold_mark(&ring)?;
            ring.fade_after(HOLD.as_millis() as u32, 1.0)?;
            self.folding.ring = Some(ring);
            return Ok(());
        }
        let (w, h) = (self.px(RING.0), self.px(RING.1));
        let x = self.tile_at(k) + ((self.px(self.slot()) - w) / 2.0).round();
        let at = self.stood(Shape { x, y: ((self.px(self.high()) - h) / 2.0).round(), w, h, r: self.round(12.0) });
        let ring = Plate::new(painter, at, RINGED)?;
        ring.visual().SetOpacity(0.0)?;
        // Under the icons, over the light.
        self.light.visual().Parent()?.Children()?.InsertAbove(ring.visual(), self.light.visual())?;
        ring.fade_after(HOLD.as_millis() as u32, 1.0)?;
        self.folding.ring = Some(ring);
        Ok(())
    }

    pub(in crate::bar) fn ring_off(&mut self) -> Result<()> {
        if let Some(ring) = self.folding.ring.take() {
            ring.fade(0.0)?;
            self.bin(ring);
        }
        Ok(())
    }

    /// For a trial: the buttons on the bar and the apps of the open folder, by their keys, each with its middle.
    pub fn folder_places(&self) -> [Vec<(String, (f32, f32))>; 2] {
        let bar = (0..self.shown.len()).map(|n| (self.shown[n].0.clone(), self.tile(n)));
        let cells = self.folding.open.iter().flat_map(|open| &open.cells).enumerate();
        [bar.collect(), cells.filter_map(|(n, cell)| Some((cell.app.clone(), self.folder_picture(n)?))).collect()]
    }
}

/// `at` had no room beside an open folder (`over`) away from the bar: it goes to the right of it or, with none there
/// either, to the left, by the `cell` it is about and no nearer the bar than the folder is. On a screen with room for
/// neither it is on the folder, whole.
pub(in crate::bar) fn aside(at: Shape, over: Shape, cell: Shape, gap: f32, (width, high): (f32, f32), edge: f32) -> Shape {
    let (right, left) = (over.x + over.w + gap, over.x - gap - at.w);
    let x = if right + at.w <= width - edge { right } else if left >= edge { left } else { at.x };
    let by = (cell.y + (cell.h - at.h) / 2.0).round();
    let y = if at.y < over.y { by.min(over.y + over.h - at.h).max(edge) } else { by.max(over.y).min(high - edge - at.h) };
    Shape { x, y, ..at }
}

#[cfg(test)]
mod tests {
    use super::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::folders::Folder;
    use lumbak_core::settings::{Look, Settings};
    use lumbak_platform::wins::Win;

    /// A bar of that look with a pin, the folder of three apps in its second place (one of them open, and one of its windows
    /// in front), and an app that is open; and every app by itself.
    fn folded(look: Look, hangs: bool, scale: f32) -> Result<(Seen, Vec<Button>)> {
        let mut t = Seen::new(look, hangs, scale)?;
        own_icons::follow(&Settings { look, ..Settings::default() }, true, &mut Icons::new());
        let folder = Folder { id: 7, name: "Made up".into(), sign: None, apps: [1, 2, 3].map(Seen::app).into() };
        let button = |app: String, windows: &[(usize, isize)]| Button { app, recent: 0, windows: windows.iter().map(|(n, hwnd)| Win { hwnd: *hwnd, title: String::new(), app: Seen::app(*n), minimized: false }).collect() };
        let all: Vec<Button> = [&[][..], &[(1, 11), (1, 12)], &[(2, 13)], &[], &[(4, 14)]].into_iter().enumerate().map(|(n, w)| button(Seen::app(n), w)).collect();
        own_icons::seat(&all, std::slice::from_ref(&folder));
        let bar = [all[0].clone(), button(folder.key(), &[(1, 11), (1, 12), (2, 13)]), all[4].clone()];
        let bar = super::titles::split(t.bar.screen.input().0 as isize, &bar).unwrap_or(bar.into());
        t.bar.show(&t.painter, &mut t.icons, &bar, 13)?;
        Ok((t, all))
    }

    const FLAT: [(Look, &str); 4] = [(Look::Windows10, "10"), (Look::Windows81, "81"), (Look::Windows7, "7"), (Look::WindowsVista, "vista")];

    #[test]
    fn on_a_flat_bar_it_stands_over_its_place_and_its_apps_answer() -> Result<()> {
        for ((look, name), (scale, hangs)) in FLAT.into_iter().flat_map(|look| [(1.0, false), (1.5, true)].map(|how| (look, how))) {
            let (mut t, all) = folded(look, hangs, scale)?;
            looked_at(&t, &format!("folder-{name}-{hangs}-shut"))?;
            t.bar.folder_open(&t.engine, &t.painter, &mut t.icons, 1, &all)?;
            let (Some(at), ground) = (t.bar.folder_at(), t.bar.ground()) else { panic!("it did not open") };
            assert!(if hangs { at.y >= ground.y + ground.h } else { at.y + at.h <= ground.y }, "{name}: {at:?}");
            // (Its button is lit, and is where a second click closes it.)
            assert!(t.bar.flat.as_ref().is_some_and(|f| f.from == Some(Hit::App(1))));
            let middle = (t.bar.middle(Hit::App(1)), ground.y + ground.h / 2.0);
            assert!(t.bar.hit(middle.0, middle.1) == Some(Hit::App(1)));
            for n in 0..3 {
                let (x, y) = t.bar.folder_picture(n).unwrap();
                assert!(t.bar.hit(x, y) == Some(Hit::Inside(n)), "{name} {n}");
            }
            let on = t.bar.folder_picture(2).unwrap();
            t.bar.point(Some(on))?;
            looked_at(&t, &format!("folder-{name}-{hangs}-open"))?;
            t.bar.name_folder(&t.painter)?;
            t.bar.peek(&t.engine, &t.painter, Some((Hit::Inside(0), "An app")), &[(11, "A window"), (12, "Another")])?;
            looked_at(&t, &format!("folder-{name}-{hangs}-named"))?;
            t.bar.open(None)?;
            assert!(t.bar.folder_at().is_none());
        }
        Ok(())
    }

    /// Held over another, an app goes in with it; beside it, it only has another place. And one is dragged out of a folder.
    #[test]
    fn on_a_flat_bar_apps_go_in_and_come_out() -> Result<()> {
        for (look, name) in FLAT {
            let (mut t, all) = folded(look, false, 1.0)?;
            // (On Vista's, what is after the folder is a window's button, which goes in none.)
            let (from, held) = if look == Look::WindowsVista { (0, 0) } else { (2, 4) };
            let (from, to, y) = (t.bar.middle(Hit::App(from)), t.bar.middle(Hit::App(1)), t.bar.ground().y + 20.0);
            t.bar.grasp(from, y);
            t.bar.haul(&t.painter, from + 12.0 * (to - from).signum())?;
            t.bar.haul(&t.painter, to)?;
            std::thread::sleep(HOLD);
            looked_at(&t, &format!("folder-{name}-over"))?;
            let into = t.bar.let_go()?;
            assert!(matches!(into, Some(arrange::Dropped::Into(app, onto)) if app == Seen::app(held) && folders::is(&onto)), "{name}");

            t.bar.folder_open(&t.engine, &t.painter, &mut t.icons, 1, &all)?;
            let (x, up) = t.bar.folder_picture(0).unwrap();
            assert!(t.bar.folder_down(x, up));
            assert!(matches!(t.bar.folder_move(&t.painter, &mut t.icons, x + 30.0, up)?, Pulled::Goes));
            looked_at(&t, &format!("folder-{name}-out"))?;
            // (Over any of the bar, far from the apps too.)
            assert!(matches!(t.bar.folder_move(&t.painter, &mut t.icons, 600.0, y)?, Pulled::Out(app) if app == Seen::app(1)), "{name}");
        }
        Ok(())
    }

    /// It is marked as an app with as many windows is there; on ours, with one mark.
    #[test]
    fn its_windows_are_told_as_the_look_tells_an_apps() -> Result<()> {
        for (look, count) in [(Look::Islands, 1), (Look::Windows10, 3), (Look::Windows81, 3), (Look::Windows7, 3)] {
            let (t, _) = folded(look, false, 1.0)?;
            assert_eq!((t.bar.shown[1].1.count, t.bar.shown[1].1.front.is_some()), (count, true), "{look:?}");
        }
        Ok(())
    }

    const SCREEN: (f32, f32) = (1000.0, 600.0);

    fn at(x: f32, y: f32, w: f32, h: f32) -> Shape {
        Shape { x, y, w, h, r: 0.0 }
    }

    #[test]
    fn with_no_room_over_the_folder_it_goes_to_its_side_by_the_app() {
        let (folder, cell) = (at(100.0, 150.0, 300.0, 400.0), at(100.0, 300.0, 80.0, 80.0));
        assert_eq!(aside(at(100.0, -80.0, 400.0, 200.0), folder, cell, 10.0, SCREEN, 8.0), at(410.0, 240.0, 400.0, 200.0));
        // No lower than the folder's foot: under that is the bar.
        assert_eq!(aside(at(100.0, -80.0, 400.0, 200.0), folder, at(100.0, 470.0, 80.0, 80.0), 10.0, SCREEN, 8.0).y, 350.0);
    }

    #[test]
    fn nor_at_its_right_to_the_left_and_whole_on_the_screen_with_no_room_at_all() {
        let cell = at(600.0, 300.0, 80.0, 80.0);
        assert_eq!(aside(at(500.0, -80.0, 400.0, 200.0), at(600.0, 150.0, 300.0, 400.0), cell, 10.0, SCREEN, 8.0).x, 190.0);
        assert_eq!(aside(at(8.0, -80.0, 984.0, 200.0), at(100.0, 150.0, 800.0, 400.0), cell, 10.0, SCREEN, 8.0), at(8.0, 240.0, 984.0, 200.0));
    }

    #[test]
    fn under_a_bar_at_the_top_no_higher_than_the_folder() {
        let folder = at(100.0, 50.0, 300.0, 400.0);
        assert_eq!(aside(at(100.0, 460.0, 400.0, 200.0), folder, at(100.0, 60.0, 80.0, 80.0), 10.0, SCREEN, 8.0).y, 50.0);
    }
}
