//! Start in macOS' look (docs/MACOS.md): all of the screen blurred, with the Dock over it, and on it every app as a big icon with its
//! name, in pages that go sideways: the pins first, as the user has them, and then the rest by name. What is typed is written in the
//! small field at the top, and only what it finds stays, in its order; a click where there is nothing closes it.
//!
//! As with [Windows 8.1's](super::start81), only the layout is its own: what it shows, what is found, the icons, the folders and the
//! order by hand are start.rs's and its children's. Only the pages that are near are painted, and the compositor moves them.
use super::*;

// Its measures, px at 100 %. The field: how far down its middle is, and its size.
const FIELD: (f32, f32, f32) = (52.0, 260.0, 32.0);
/// Where the icons begin, and what there is between the last ones and the Dock, with the dots of the pages in it.
const TOP: f32 = 96.0;
const UNDER: f32 = 44.0;
/// How much of the screen's width the icons have, and how many there are.
const ACROSS: f32 = 0.8;
const COLUMNS: usize = 7;
const ROWS: usize = 5;
/// An icon: how much of its cell's height, and the most it is.
const ICON: (f32, f32) = (0.58, 96.0);
const DOT: (f32, f32) = (7.0, 18.0);
/// How big it all is as it comes, and as it goes: it comes from nearer than the screen.
const NEARER: f32 = 1.12;
const SHADE: Color = Color { A: 104, R: 20, G: 22, B: 32 };
const HOLE: Color = Color { A: 40, ..WHITE };
const LINE: Color = Color { A: 46, ..WHITE };
const FAINT: Color = Color { A: 84, ..WHITE };
/// What is behind a setting's sign.
const PLATE: Color = Color { A: 255, R: 118, G: 122, B: 134 };

/// Something of it that can be clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    /// By its place among what shows.
    Thing(usize),
    /// The dot of a page.
    Page(usize),
    /// Where there is nothing: it closes.
    Out,
}

/// The cells of a page, px of the screen.
#[derive(Clone, Copy)]
struct Cells {
    columns: usize,
    rows: usize,
    cell: (f32, f32),
    /// From one page to the next, and from its side to the first cell.
    wide: f32,
    side: f32,
}

impl Cells {
    fn new((w, h): (f32, f32)) -> Cells {
        let (columns, rows) = if w < h { (ROWS, COLUMNS) } else { (COLUMNS, ROWS) };
        let cell = ((w * ACROSS / columns as f32).floor(), (h / rows as f32).floor());
        Cells { columns, rows, cell, wide: w, side: ((w - cell.0 * columns as f32) / 2.0).floor() }
    }

    fn page(&self) -> usize {
        self.columns * self.rows
    }

    fn pages(&self, things: usize) -> usize {
        things.div_ceil(self.page()).max(1)
    }

    fn place(&self, n: usize, key: Key, r: f32) -> Place {
        let (page, n) = (n / self.page(), n % self.page());
        let (x, y) = (self.side + self.cell.0 * (n % self.columns) as f32, self.cell.1 * (n / self.columns) as f32);
        Place { key, at: Shape { x: self.wide * page as f32 + x, y, w: self.cell.0, h: self.cell.1, r } }
    }

    /// Where an arrow goes: up and down only on the page it is on.
    fn toward(&self, places: &[Place], from: Option<usize>, way: Way) -> Option<usize> {
        toward(places, from, way).filter(|to| matches!(way, Way::Left | Way::Right) || from.is_none_or(|from| from / self.page() == to / self.page()))
    }
}

/// It while it is open.
pub(in crate::bar) struct Pad {
    at: Shape,
    /// The field, the icons' window, and the dots, on the screen.
    head: Shape,
    top: f32,
    cells: Cells,
    field: Field,
    hurry: bool,
    near: Option<(f32, f32)>,
    on: Option<usize>,
    keyed: bool,
    /// What the wheel has turned that isn't a page yet.
    turned: f32,
    page: usize,
    places: Vec<Place>,
    things: Vec<Thing>,
    light: Plate,
    pen: Text,
    line: Surface,
    caret: Plate,
    dots: Vec<Plate>,
    roll: Roll,
    _view: View,
    _still: (Plate, Surface),
    /// Holds all but the glass, and is what grows.
    pub(super) body: Surface,
    glass: Glass,
}

impl Pad {
    fn pages(&self) -> usize {
        self.cells.pages(self.places.len())
    }

    /// Where its pins are, if they show. (start_folder.rs)
    pub(super) fn lane(&self) -> Option<folder::Lane<'_>> {
        self.field.text().is_empty().then_some(folder::Lane { places: &self.places, things: &self.things, roll: &self.roll, corner: (self.at.x, self.at.y + self.top), size: (self.at.w, self.cells.cell.1 * self.cells.rows as f32), aside: true })
    }

    fn pick(&self, x: f32, y: f32) -> Option<Spot> {
        let within = |at: Shape, x: f32, y: f32| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h;
        if within(self.head, x, y) {
            return None;
        }
        // (A dot is small: all that is about it is its own.)
        let round = |dot: &Plate| { let (at, more) = (dot.to(), dot.to().w * 0.7); Shape { x: at.x - more, y: at.y - 2.0 * more, w: at.w + 2.0 * more, h: at.h + 4.0 * more, r: 0.0 } };
        if let Some(n) = self.dots.iter().position(|dot| within(round(dot), x, y)) {
            return Some(Spot::Page(n));
        }
        let (left, down) = (x + self.roll.to(), y - self.top);
        // (Of a cell, what the icon and its name take: about them there is nothing.)
        let on = |at: Shape| Shape { x: at.x + at.w * 0.18, w: at.w * 0.64, ..at };
        Some(self.places.iter().position(|p| p.can_be_chosen() && within(on(p.at), left, down)).map_or(Spot::Out, Spot::Thing))
    }

    /// The light goes under that. Only what the keys chose has it: what the pointer is on is known without.
    fn choose(&mut self, to: Option<usize>, keyed: bool) -> Result<()> {
        let to = to.filter(|i| self.places.get(*i).is_some_and(Place::can_be_chosen));
        let (was, lit) = (std::mem::replace(&mut self.keyed, keyed && to.is_some()), keyed && to.is_some());
        self.on = to;
        if let Some(place) = to.filter(|_| lit).map(|i| self.places[i].at) {
            let at = Shape { x: place.x + place.w * 0.14, w: place.w * 0.72, ..place };
            if was { self.light.go(at)? } else { self.light.put(at)? }
        }
        if was == lit { Ok(()) } else { self.light.fade(if lit { 1.0 } else { 0.0 }) }
    }

    /// The dots say which page shows.
    fn dot(&self) -> Result<()> {
        self.dots.iter().enumerate().try_for_each(|(n, dot)| dot.tint(if n == self.page { WHITE } else { FAINT }))
    }
}

impl Bar {
    /// How big an icon is in a cell so high.
    pub(super) fn pad_icon(&self, high: f32) -> f32 {
        (high * ICON.0).min(self.px(ICON.1)).floor()
    }

    /// It comes: the screen blurs, and the icons come from nearer than it. (`Bar::start`)
    pub(super) fn pad_open(&mut self, engine: &Engine, painter: &Painter, start: &mut Start, begun: Instant) -> Result<()> {
        let (w, h) = self.screen.size();
        let at = Shape { x: 0.0, y: 0.0, w, h, r: 0.0 };
        // (Behind the Dock, which is used with it as ever.)
        let glass = Glass::new(engine, &self.screen, at, SHADE)?.steady().unlined()?.whole()?;
        glass.under(&self.apps)?;
        let dock = self.shapes()[2];
        let (top, foot) = (self.px(TOP), if self.stands() { h - self.px(12.0) } else { dock.y });
        let cells = Cells::new((w, foot - top - self.px(UNDER)));

        let body = Surface::new(painter, 1, 1)?;
        glass.hold(body.visual())?;
        let on = body.visual().Children()?;
        let (fw, fh) = (self.px(FIELD.1), self.px(FIELD.2));
        let head = Shape { x: ((w - fw) / 2.0).round(), y: self.px(FIELD.0) - (fh / 2.0).round(), w: fw, h: fh, r: fh / 2.0 };
        let hole = Plate::new(painter, head, HOLE)?;
        hole.edge(1.0, LINE)?;
        let (side, sign) = (self.px(30.0), Surface::new(painter, self.px(30.0) as u32, fh as u32)?);
        sign.place(head.x + self.px(4.0), head.y)?;
        sign.paint(|dc| {
            let glass = self.glyph.tinted(Color { A: 190, ..WHITE });
            let (gw, gh) = glass.measure("\u{E721}")?;
            glass.draw(dc, "\u{E721}", ((side - gw) / 2.0).round(), ((fh - gh) / 2.0).round(), f32::MAX)
        })?;
        let line = Surface::new(painter, (fw - side - self.px(18.0)) as u32, fh as u32)?;
        line.place(head.x + side + self.px(6.0), head.y)?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: self.px(7.0), w: self.px(1.5).max(1.0), h: self.px(18.0), r: 0.0 }, WHITE)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        on.InsertAtTop(hole.visual())?;
        on.InsertAtTop(sign.visual())?;
        on.InsertAtTop(line.visual())?;

        let view = View::new(painter, w, cells.cell.1 * cells.rows as f32)?;
        view.place(0.0, top)?;
        on.InsertAtTop(view.visual())?;
        let (roll, light) = (view.roll_aside()?, Plate::new(painter, Shape { r: self.px(18.0), ..Shape::default() }, LIGHT)?.hidden()?);
        roll.hold(light.visual())?;
        let mut pad = Pad {
            at, head, top, cells, field: Field::default(), hurry: false, near: None, on: None, keyed: false, turned: 0.0, page: 0, places: Vec::new(), things: Vec::new(), light,
            pen: Text::new(painter, self.px(14.0), 400, WHITE)?, line, caret, dots: Vec::new(), roll, _view: view, _still: (hole, sign), body, glass,
        };
        self.pad_write(&pad)?;
        self.pad_tells(painter, start, &mut pad, false)?;

        let from = (-w * (NEARER - 1.0) / 2.0, -h * (NEARER - 1.0) / 2.0, NEARER);
        if !lumbak_compose::light() {
            pad.body.fly_as(Some(from), (0.0, 0.0, 1.0), Swing::slow(0.05))?;
        }
        pad.glass.appear()?;
        self.pad = Some(pad);
        if start.timing {
            eprintln!("start: open in {:.1} ms", ms(begun.elapsed()));
        }
        self.lay()
    }

    pub(in crate::bar) fn pad_away(&mut self, to: Option<Panel>) -> Result<()> {
        let Some(pad) = self.pad.take_if(|_| to != Some(Panel::Start)) else { return Ok(()) };
        if !lumbak_compose::light() {
            let (w, h) = (pad.at.w, pad.at.h);
            pad.body.fly_as(None, (-w * (NEARER - 1.0) / 2.0, -h * (NEARER - 1.0) / 2.0, NEARER), Swing::slow(0.05))?;
        }
        pad.glass.fade(0.0)?;
        self.bin(pad);
        Ok(())
    }

    pub(super) fn pad_at(&self) -> Option<Shape> {
        self.pad.as_ref().map(|pad| pad.at)
    }

    pub(super) fn pad_text(&self) -> Option<&str> {
        self.pad.as_ref().map(|pad| pad.field.text())
    }

    /// What of it is at that point of the screen's window. (The Dock is over it.)
    pub(in crate::bar) fn hit_pad(&self, x: f32, y: f32) -> Option<Hit> {
        let (pad, dock) = (self.pad.as_ref()?, self.dock_box(self.above()));
        let on_dock = x >= dock.x && x < dock.x + dock.w && y >= dock.y && y < dock.y + dock.h;
        (!on_dock).then(|| Hit::Found(pad.pick(x, y).map(Pick::Pad)))
    }

    fn pad_write(&self, pad: &Pad) -> Result<()> {
        written(&pad.line, &pad.caret, &pad.pen, &pad.field, crate::say("Search", "Buscar"), self.screen.scale)?;
        pad.caret.blink()
    }

    /// What there is to show, each by its key: the pins and the rest of the apps, or what was found. A pin that is found is still that
    /// pin, so it goes to its place among what is found and back.
    fn pad_keys(&self, start: &mut Start, pad: &Pad) -> Vec<Key> {
        let typed = pad.field.text();
        if typed.is_empty() {
            let [pins, _] = start.ahead();
            let pinned = |key: &str| start.pins[pins.clone()].iter().flat_map(|p| folders::inside(&p.0)).any(|p| p.eq_ignore_ascii_case(key));
            let rest = start.index.apps().iter().enumerate().filter(|(_, app)| !pinned(&app.key)).map(|(i, _)| Key::Thing(i));
            return pins.clone().map(Key::Pin).chain(rest).collect();
        }
        let found = start.results(typed, pad.cells.page());
        let shown = start.ahead()[0].clone();
        found.into_iter().map(|i| start.pins[shown.clone()].iter().position(|p| p.0.eq_ignore_ascii_case(&start.entry(i).key)).map_or(Key::Thing(i), Key::Pin)).collect()
    }

    /// It shows what there is to show now: what stays goes to its place, the rest leaves, and what comes, comes.
    fn pad_tells(&mut self, painter: &Painter, start: &mut Start, pad: &mut Pad, seen: bool) -> Result<()> {
        let keys = self.pad_keys(start, pad);
        let r = self.px(18.0);
        pad.places = match &keys[..] {
            [] => {
                let key = if start.knows() { Key::Nothing } else { Key::Reading };
                vec![Place { key, at: Shape { x: 0.0, y: 0.0, w: pad.at.w, h: pad.cells.cell.1, r: 0.0 } }]
            }
            keys => keys.iter().enumerate().map(|(n, key)| pad.cells.place(n, *key, r)).collect(),
        };
        self.start_settle(&pad.places, &mut pad.things)?.into_iter().for_each(|thing| self.bin(thing));
        let pages = pad.pages();
        if pad.dots.len() != if pages > 1 { pages } else { 0 } {
            for old in std::mem::take(&mut pad.dots) {
                old.fade(0.0)?;
                self.bin(old);
            }
            let ((dot, step), all) = ((self.px(DOT.0), self.px(DOT.1)), if pages > 1 { pages } else { 0 });
            let (x, y) = ((pad.at.w - step * all as f32 + step - dot) / 2.0, pad.top + pad.cells.cell.1 * pad.cells.rows as f32 + self.px(8.0));
            for n in 0..all {
                let dot = Plate::new(painter, Shape { x: (x + step * n as f32).round(), y: y.round(), w: dot, h: dot, r: dot / 2.0 }, FAINT)?.hidden()?;
                pad.body.visual().Children()?.InsertAtTop(dot.visual())?;
                dot.fade(1.0)?;
                pad.dots.push(dot);
            }
        }
        let page = pad.page.min(pages - 1);
        self.pad_turn(painter, start, pad, page, seen)
    }

    /// That page shows, and each thing of it, and of those that pass on the way, is there.
    fn pad_turn(&self, painter: &Painter, start: &mut Start, pad: &mut Pad, page: usize, seen: bool) -> Result<()> {
        let (was, wide) = (pad.roll.to(), pad.cells.wide);
        let to = wide * page as f32;
        pad.page = page;
        pad.roll.go(to)?;
        pad.dot()?;
        pad.things.retain(|t| t.at.x + t.at.w > to - 2.0 * wide && t.at.x < to + 3.0 * wide);
        // (Far away, only the last page before it is seen to pass.)
        let (from, until) = (was.min(to).max(to - wide), (was.max(to) + wide).min(to + 2.0 * wide));
        for place in pad.places.iter().filter(|p| p.at.x + p.at.w > from && p.at.x < until) {
            if pad.things.iter().any(|t| t.key == place.key) {
                continue;
            }
            let mut thing = self.thing(painter, start, place, false)?;
            self.dress(painter, start, &mut thing, false)?;
            pad.roll.hold(thing.face.visual())?;
            if place.key == Key::Reading {
                thing.face.enter_after(400, 0.0, 0.0)?; // (most times it has been read by then)
            } else if seen && was == to {
                thing.face.enter(0.0, 0.0)?;
            }
            pad.things.push(thing);
        }
        start.icons.fetch(start.tell[1]);
        Ok(())
    }

    /// The pins are these. (start_item.rs)
    pub(super) fn pad_pinned(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let Some(mut pad) = self.pad.take() else { return Ok(()) };
        pad.choose(None, false)?;
        start.gather(pins, &self.chosen, 0);
        start.follow(&mut pad.things);
        let told = self.pad_tells(painter, start, &mut pad, true);
        self.pad = Some(pad);
        told
    }

    /// The light goes under that one, or out. (start_folder.rs)
    pub(super) fn pad_lights(&mut self, place: Option<usize>) -> Result<()> {
        self.pad.as_mut().map_or(Ok(()), |pad| pad.choose(place, false))
    }

    /// What is in that place, or in the one that is chosen, and its box on the screen. (start_item.rs)
    pub(super) fn pad_place(&self, spot: Option<Spot>) -> Option<(Key, Shape)> {
        let pad = self.pad.as_ref()?;
        let i = match spot { Some(Spot::Thing(i)) => i, Some(_) => return None, None => pad.on? };
        let place = pad.places.get(i)?;
        Some((place.key, Shape { x: pad.at.x + place.at.x - pad.roll.to(), y: pad.at.y + pad.top + place.at.y, ..place.at }))
    }

    pub(super) fn pad_calm(&mut self) {
        if let Some(pad) = &mut self.pad {
            pad.hurry = false;
        }
    }

    /// An icon was read.
    pub(super) fn pad_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        let Some(mut pad) = self.pad.take() else { return Ok(()) };
        let dressed = pad.things.iter_mut().try_for_each(|thing| self.dress(painter, start, thing, true));
        self.pad = Some(pad);
        dressed
    }

    /// What there is to find was read. An Enter that was waiting for it is answered.
    pub(super) fn pad_read(&mut self, painter: &Painter, start: &mut Start, other: Option<bool>) -> Result<Option<Ask>> {
        let Some(mut pad) = self.pad.take() else { return Ok(None) };
        let typed = !pad.field.text().is_empty();
        let mut ask = None;
        if other.is_some_and(|_| typed || !start.only_found()) {
            let kept = if pad.keyed { found::gone_to(&pad.places, pad.on) } else { None };
            // (The apps read again have other numbers: what was called by one is another now.)
            if other == Some(true) && !start.only_found() {
                for old in pad.things.extract_if(.., |t| matches!(t.key, Key::Thing(_))) {
                    old.face.leave()?;
                    self.bin(old);
                }
            }
            self.pad_tells(painter, start, &mut pad, true)?;
            let on = found::again(&pad.places, kept).or_else(|| typed.then_some(0));
            pad.choose(on, true)?;
            if pad.hurry && let Some(on) = pad.on {
                ask = Self::pad_starts(start, &pad, on);
            }
            pad.hurry &= ask.is_none() && start.looking();
        }
        self.pad = Some(pad);
        Ok(ask)
    }

    fn pad_starts(start: &Start, pad: &Pad, i: usize) -> Option<Ask> {
        match pad.places.get(i)?.key {
            key @ Key::Pin(_) => start.starts(key),
            Key::Thing(i) => Some(start.opens(i)),
            _ => None,
        }
    }

    /// What is typed is other: only what it finds is there, from the first page, and the best of it is chosen.
    fn pad_sought(&mut self, painter: &Painter, start: &mut Start, pad: &mut Pad) -> Result<()> {
        pad.hurry = false;
        self.pad_write(pad)?;
        pad.choose(None, false)?;
        pad.page = 0;
        self.pad_tells(painter, start, pad, true)?;
        if pad.field.text().is_empty() { Ok(()) } else { pad.choose(Some(0), true) }
    }

    pub(super) fn pad_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        let Some(mut pad) = self.pad.take() else { return Ok(()) };
        let told = if pad.field.typed(unit) { self.pad_sought(painter, start, &mut pad) } else { Ok(()) };
        self.pad = Some(pad);
        told
    }

    /// A key that isn't text: the arrows go about the icons and from a page to the next, Page Up and Down turn the pages, Enter starts
    /// the one chosen, and Esc empties the field and then closes it.
    pub(super) fn pad_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<Option<Ask>> {
        let Some(mut pad) = self.pad.take() else { return Ok(None) };
        let ask = self.pad_does(painter, start, &mut pad, key);
        self.pad = Some(pad);
        ask
    }

    fn pad_does(&mut self, painter: &Painter, start: &mut Start, pad: &mut Pad, key: usize) -> Result<Option<Ask>> {
        let first = pad.page * pad.cells.page();
        // (From nowhere, any arrow is the first that shows.)
        let step = |way| if pad.keyed { pad.cells.toward(&pad.places, pad.on, way) } else { Some(first) };
        let to = match key {
            0x1B /* Esc */ => {
                if !pad.field.clear() {
                    return Ok(Some(Ask::Close));
                }
                self.pad_sought(painter, start, pad)?;
                None
            }
            0x0D /* Enter */ => {
                let ask = pad.on.and_then(|i| Self::pad_starts(start, pad, i));
                pad.hurry = ask.is_none() && start.looking() && !pad.field.text().is_empty();
                return Ok(ask);
            }
            0x21 /* Page Up */ | 0x22 /* Page Down */ => {
                let page = if key == 0x21 { pad.page.saturating_sub(1) } else { (pad.page + 1).min(pad.pages() - 1) };
                pad.choose(None, false)?;
                return self.pad_turn(painter, start, pad, page, true).map(|()| None);
            }
            0x24 /* Home */ => Some(0),
            0x23 /* End */ => pad.places.len().checked_sub(1),
            0x25 => step(Way::Left),
            0x26 => step(Way::Up),
            0x27 => step(Way::Right),
            0x28 => step(Way::Down),
            _ => None,
        };
        if let Some(to) = to {
            pad.choose(Some(to), true)?;
            let page = to / pad.cells.page();
            if page != pad.page {
                self.pad_turn(painter, start, pad, page, true)?;
            }
        }
        Ok(None)
    }

    /// The wheel turned: a page a notch.
    pub(super) fn pad_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(mut pad) = self.pad.take() else { return Ok(()) };
        // (What a touchpad sends is a little at a time; and the other way begins anew.)
        pad.turned = if pad.turned * notches < 0.0 { notches } else { pad.turned + notches };
        let by = pad.turned.trunc();
        pad.turned -= by;
        let page = (pad.page as f32 - by).clamp(0.0, pad.pages() as f32 - 1.0) as usize;
        let turned = if page == pad.page { Ok(()) } else { pad.choose(None, false).and_then(|()| self.pad_turn(painter, start, &mut pad, page, true)) };
        pad.near = None;
        self.pad = Some(pad);
        turned?;
        self.pad_point(Some(at))
    }

    /// The pointer moved, or left: what it is on is what Enter and the menu's key are for.
    pub(super) fn pad_point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let hit = at.and_then(|(x, y)| self.hit_pad(x, y));
        let Some(pad) = self.pad.as_mut().filter(|pad| pad.near != at) else { return Ok(()) };
        pad.near = at;
        match hit {
            Some(Hit::Found(Some(Pick::Pad(Spot::Thing(i))))) => pad.choose(Some(i), false),
            // (What the keys chose stays, and so does the best that was found.)
            _ if pad.keyed => Ok(()),
            _ => pad.choose((!pad.field.text().is_empty()).then_some(0), true),
        }
    }

    /// A click on that.
    pub(super) fn pad_pick(&mut self, painter: &Painter, start: &mut Start, spot: Spot) -> Result<Option<Ask>> {
        let Some(mut pad) = self.pad.take() else { return Ok(None) };
        let ask = match spot {
            Spot::Thing(i) => Ok(Self::pad_starts(start, &pad, i)),
            Spot::Page(page) => self.pad_turn(painter, start, &mut pad, page, true).map(|()| None),
            Spot::Out => Ok(Some(Ask::Close)),
        };
        self.pad = Some(pad);
        ask
    }

    /// Behind the sign of what is no app: a plate as an app's icon is.
    pub(super) fn pad_plate(&self, dc: &Context, side: f32) -> Result<()> {
        fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: (side * 0.23).round() }, PLATE)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::mac::tests::{NAMES, icon, made};
    use super::super::super::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::mac::Strip;

    const ALL: usize = 60;

    /// It open over a Dock, with sixty apps and the first nine pinned, two of them in a folder.
    fn open() -> Result<(Seen, Start)> {
        let mut t = made(&Settings::default(), Strip::Dock, 1.0, false)?;
        let mut icons = Icons::new();
        for (n, side) in (0..ALL).flat_map(|n| (56..110).chain([32]).map(move |side| (n, side))) {
            icons.have.insert((Seen::app(n + 10), side, true), Some(icon(side, n)));
        }
        let mut start = Start::of_these((0..ALL).map(|n| (Seen::app(n + 10), if n < 9 { NAMES[n].into() } else { format!("{} {n}", NAMES[n % 9]) })), icons);
        let folder = folders::Folder { id: 7, name: "Made up".into(), sign: None, apps: vec![Seen::app(12), Seen::app(13)] };
        let mut pins: Vec<String> = (0..9).map(|n| Seen::app(n + 10)).collect();
        pins.splice(2..4, [folder.key()]);
        start.folding.all = vec![folder];
        t.bar.start(&t.engine, &t.painter, &mut start, &pins)?;
        Ok((t, start))
    }

    fn pad(t: &Seen) -> &Pad {
        t.bar.pad.as_ref().expect("it is open")
    }

    fn middle(t: &Seen, i: usize) -> (f32, f32) {
        let at = t.bar.pad_place(Some(Spot::Thing(i))).expect("it is there").1;
        (at.x + at.w / 2.0, at.y + at.h / 2.0)
    }

    #[test]
    fn the_cells_go_across_and_page_by_page() {
        let cells = Cells::new((1000.0, 500.0));
        let at = |n| { let at = cells.place(n, Key::Pin(n), 0.0).at; (at.x, at.y) };
        assert_eq!((cells.cell, cells.side), ((114.0, 100.0), 101.0));
        assert_eq!([at(0), at(6), at(7), at(34), at(35)], [(101.0, 0.0), (785.0, 0.0), (101.0, 100.0), (785.0, 400.0), (1101.0, 0.0)]);
        assert_eq!([0, 1, 35, 36].map(|n| cells.pages(n)), [1, 1, 1, 2]);
        // Down from the last line there is nothing, though the next page has more; and to the right there is that page.
        let places: Vec<Place> = (0..70).map(|n| cells.place(n, Key::Pin(n), 0.0)).collect();
        assert_eq!([Way::Down, Way::Right].map(|way| cells.toward(&places, Some(34), way)), [None, Some(63)]);
        assert_eq!(Cells::new((500.0, 1000.0)).columns, ROWS, "upright it has more rows");
    }

    #[test]
    fn the_pins_go_first_and_no_app_twice_and_the_wheel_turns_the_page() -> Result<()> {
        let (mut t, mut start) = open()?;
        assert_eq!((pad(&t).places.len(), pad(&t).pages(), pad(&t).dots.len()), (8 + ALL - 9, 2, 2));
        assert!(pad(&t).things.len() == 35, "only the page that shows is painted");
        looked_at(&t, "pad")?;
        t.bar.start_wheel(&t.painter, &mut start, (700.0, 400.0), -0.4)?;
        assert_eq!(pad(&t).page, 0);
        t.bar.start_wheel(&t.painter, &mut start, (700.0, 400.0), -0.7)?;
        assert_eq!((pad(&t).page, pad(&t).roll.to()), (1, 1440.0));
        looked_at(&t, "pad-second")?;
        t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::Page(0)))?;
        assert_eq!(pad(&t).page, 0);
        // By the keys, past the end of the line, too.
        t.bar.start_key(&t.painter, &mut start, 0x23)?;
        assert_eq!((pad(&t).page, pad(&t).on), (1, Some(58)));
        Ok(())
    }

    #[test]
    fn only_what_is_found_stays_and_a_click_beside_it_closes_it() -> Result<()> {
        let (mut t, mut start) = open()?;
        for unit in "maps".encode_utf16() {
            t.bar.start_typed(&t.painter, &mut start, unit)?;
        }
        assert!(pad(&t).places.len() < 10 && pad(&t).on == Some(0) && pad(&t).dots.is_empty());
        assert!(matches!(pad(&t).places[0].key, Key::Pin(_)), "a pin that is found is the same icon, which only goes to its place");
        looked_at(&t, "pad-found")?;
        assert!(matches!(t.bar.start_key(&t.painter, &mut start, 0x0D)?, Some(Ask::Start(_))));
        assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, None);
        assert_eq!(pad(&t).places.len(), 8 + ALL - 9);
        assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, Some(Ask::Close));
        assert_eq!(t.bar.hit(5.0, 400.0), Some(Hit::Found(Some(Pick::Pad(Spot::Out)))));
        assert_eq!(t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::Out))?, Some(Ask::Close));
        let (x, y) = middle(&t, 9);
        assert_eq!(t.bar.hit(x, y), Some(Hit::Found(Some(Pick::Pad(Spot::Thing(9))))));
        // The Dock is over it, and what opened it closes it.
        let dock = t.bar.shapes()[2];
        assert_eq!(t.bar.hit(dock.x + 20.0, dock.y + dock.h / 2.0), Some(Hit::Start));
        t.bar.open(None)?;
        assert!(t.bar.pad.is_none());
        Ok(())
    }

    #[test]
    fn a_folder_opens_over_it_and_a_pin_goes_where_it_is_let_go() -> Result<()> {
        let (mut t, mut start) = open()?;
        let Some(Ask::Keep(_, folder)) = t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::Thing(2)))? else { panic!("it asks for its folder") };
        start.turn(&folder, false);
        let pins = start.buttons();
        t.bar.start_pinned(&t.painter, &mut start, &pins)?;
        assert!(t.bar.start_card());
        looked_at(&t, "pad-folder")?;
        start.shut();
        let pins = start.buttons();
        t.bar.start_pinned(&t.painter, &mut start, &pins)?;
        let (from, to, was) = (middle(&t, 0), middle(&t, 4), start.buttons());
        assert!(t.bar.take_pin(&start, from.0, from.1));
        for part in 1..=8 {
            let k = part as f32 / 8.0;
            t.bar.drag_pin(&t.painter, &mut start, (from.0 + (to.0 + 60.0 - from.0) * k, from.1))?;
        }
        t.bar.drop_pin(&t.painter, &mut start)?.expect("it was dragged");
        assert_eq!(start.buttons().iter().position(|p| *p == was[0]), Some(4));
        Ok(())
    }
}
