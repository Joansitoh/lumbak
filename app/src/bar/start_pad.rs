//! Start in macOS' look (docs/MACOS.md): a panel in the middle of the screen, over the Dock, with every app as a big icon with its name.
//! At its top one types what to look for; under that the apps are in groups, each with a row of them and the way to the rest: the pins
//! first, as the user has them, the most used, those in no folder of the Start menu, each of its folders, and Windows' own tools. The
//! button at its corner has them all by name instead.
//!
//! The magnifier of the menu bar opens it as a search alone ([`Bar::seeks`]): a capsule high in the middle of the screen with only the field,
//! that grows downward with a row for each thing found.
//!
//! As with [Windows 8.1's](super::start81), only the layout is its own: what it shows, what is found, the icons, the folders and the
//! order by hand are start.rs's and its children's. Only what is near is painted, and the compositor moves it.
use lumbak_core::line_up::LineUp;
use super::*;
use std::collections::HashMap;

// Its measures, px at 100 %.
const WIDE: f32 = 590.0;
const HIGH: f32 = 654.0;
const ROUND: f32 = 28.0;
/// From its sides to what it has, how high its head is, and the least there is around it.
const SIDE: f32 = 19.0;
const HEAD: f32 = 52.0;
const AROUND: f32 = 14.0;
/// Its sign, and the button at the other end.
const SIGN: f32 = 24.0;
const EVERY: f32 = 20.0;
const COLUMNS: usize = 5;
const CELL: f32 = 102.0;
/// An icon: how much of its cell's height, and the most it is.
const ICON: (f32, f32) = (0.58, 96.0);
/// The name of a group, over its icons, which begin a little before its foot; and the air under them.
const NAMED: f32 = 34.0;
const INTO: f32 = 6.0;
const UNDER: f32 = 20.0;
/// How many of a group show till the rest is asked for, a row but for the longest; and how many of the Start menu's are a group.
const FEW: usize = COLUMNS;
const MANY: usize = 2 * COLUMNS;
const GROUP: usize = 3;
/// So many of the most used there are.
pub(super) const USED: usize = 2 * COLUMNS;
/// As a search alone: how wide, how high the capsule is and a row under it, how many of those are seen, and how far down the screen it is.
const SEEK: (f32, f32) = (640.0, 58.0);
const FOUND: f32 = 44.0;
const SEEN: f32 = 8.0;
const DOWN: f32 = 0.2;
/// How big it all is as it comes, and as it goes.
const SMALLER: f32 = 0.92;
const TINT: Color = Color { A: 150, R: 30, G: 33, B: 42 };
const LINE: Color = Color { A: 40, ..WHITE };
const DIM: Color = Color { A: 190, ..WHITE };
/// What is behind a setting's sign.
const PLATE: Color = Color { A: 255, R: 118, G: 122, B: 134 };

/// Something of it that can be clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    /// By its place among what shows.
    Thing(usize),
    /// The rest of the group whose name is in that place, or only its first ones again.
    More(usize),
    /// All of them by name, or the groups again.
    Every,
}

/// A group of them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Shelf {
    Pins,
    Used,
    /// Those in no other.
    Rest,
    /// A folder of the Start menu, by the first in it.
    Folder(usize),
    Tools,
}

/// What it is made of, px of the screen.
#[derive(Clone, Copy)]
struct Cut {
    wide: f32,
    columns: usize,
    side: f32,
    cell: (f32, f32),
    named: f32,
    into: f32,
    under: f32,
    round: f32,
}

impl Cut {
    fn rows(&self, all: impl Iterator<Item = Key>, top: f32, places: &mut Vec<Place>) -> f32 {
        let from = places.len();
        places.extend(all.enumerate().map(|(n, key)| Place { key, at: Shape { x: self.side + self.cell.0 * (n % self.columns) as f32, y: top + self.cell.1 * (n / self.columns) as f32, w: self.cell.0, h: self.cell.1, r: self.round } }));
        top + self.cell.1 * (places.len() - from).div_ceil(self.columns) as f32
    }

    /// Those groups one under another, whole if they are among the `open`; and how long all that is.
    fn lay(&self, shelves: &[(Shelf, Vec<Key>)], open: &[Shelf]) -> (Vec<Place>, f32) {
        let (mut places, mut y) = (Vec::new(), 0.0);
        for (shelf, keys) in shelves {
            let (few, whole) = (if *shelf == Shelf::Rest { MANY } else { FEW }, open.contains(shelf));
            let more = (keys.len() > few).then_some(!whole);
            places.push(Place { key: Key::Shelf(*shelf, more), at: Shape { x: self.side, y, w: self.wide - 2.0 * self.side, h: self.named, r: 0.0 } });
            y = self.rows(keys.iter().take(if whole { usize::MAX } else { few }).copied(), y + self.named - self.into, &mut places) + self.under;
        }
        (places, y)
    }
}

/// Whether that app is a tool of Windows' own, by its key: a program in its folder, or one Windows calls so.
fn is_tool(key: &str, windows: &str) -> bool {
    let key = key.to_lowercase();
    key.starts_with(windows) || key.rsplit('\\').next().is_some_and(|id| id.starts_with("microsoft.windows") || id.contains("_cw5n1h2txyewy!"))
}

/// The apps, each by its place, key and folder, in the groups there are of them: a folder with few is none.
fn grouped<'a>(apps: impl Iterator<Item = (usize, &'a str, &'a str)> + Clone, windows: &str) -> Vec<(Shelf, Vec<Key>)> {
    let own = |key: &str| is_tool(key, windows);
    let mut many: HashMap<&str, (usize, usize)> = HashMap::new();
    for (i, key, folder) in apps.clone() {
        if !folder.is_empty() && !own(key) {
            many.entry(folder).or_insert((i, 0)).1 += 1;
        }
    }
    let shelf = |key: &str, folder: &str| match many.get(folder) {
        _ if own(key) => Shelf::Tools,
        Some((first, all)) if *all >= GROUP => Shelf::Folder(*first),
        _ => Shelf::Rest,
    };
    let mut all: Vec<(Shelf, Vec<Key>)> = vec![(Shelf::Rest, Vec::new())];
    for (i, key, folder) in apps {
        let of = shelf(key, folder);
        match all.iter_mut().find(|one| one.0 == of) {
            Some(one) => one.1.push(Key::Thing(i)),
            None => all.push((of, vec![Key::Thing(i)])),
        }
    }
    all.retain(|one| !one.1.is_empty());
    all.line_up_by_key(|(shelf, keys)| match shelf {
        Shelf::Folder(_) => (1, usize::MAX - keys.len()),
        Shelf::Tools => (2, 0),
        _ => (0, 0),
    });
    all
}

/// It while it is open.
pub(in crate::bar) struct Pad {
    at: Shape,
    head: f32,
    cut: Cut,
    /// How much of the strip shows, and how long it is.
    shown: f32,
    long: f32,
    field: Field,
    /// It is a search alone.
    seek: bool,
    hurry: bool,
    near: Option<(f32, f32)>,
    on: Option<usize>,
    keyed: bool,
    /// The groups that are whole; or all the apps are by name, with none.
    open: Vec<Shelf>,
    every: bool,
    places: Vec<Place>,
    things: Vec<Thing>,
    light: Plate,
    pen: Text,
    line: Surface,
    caret: Plate,
    button: Surface,
    roll: Roll,
    view: View,
    rule: Plate,
    _sign: Surface,
    /// Holds all but the glass, and is what grows.
    pub(super) body: Surface,
    glass: Glass,
}

impl Pad {
    /// Where its pins are, if they show. (start_folder.rs)
    pub(super) fn lane(&self) -> Option<folder::Lane<'_>> {
        (self.field.text().is_empty() && !self.every && !self.seek).then_some(folder::Lane { places: &self.places, things: &self.things, roll: &self.roll, corner: (self.at.x, self.at.y + self.head), size: (self.at.w, self.shown), aside: false })
    }

    fn pick(&self, x: f32, y: f32) -> Option<Spot> {
        let within = |at: Shape, x: f32, y: f32| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h;
        let (x, y) = (x - self.at.x, y - self.at.y);
        if y < self.head {
            return (!self.seek && x >= self.at.w - self.head).then_some(Spot::Every);
        }
        let down = y - self.head + self.roll.to();
        // (Of a group's name, the end that says there is more.)
        self.places.iter().enumerate().find_map(|(i, p)| match p.key {
            Key::Shelf(_, Some(_)) if within(p.at, x, down) && x > p.at.x + 0.7 * p.at.w => Some(Spot::More(i)),
            _ if p.can_be_chosen() && within(p.at, x, down) => Some(Spot::Thing(i)),
            _ => None,
        })
    }

    /// The light goes under that. Only what the keys chose has it: what the pointer is on is known without.
    fn choose(&mut self, to: Option<usize>, keyed: bool) -> Result<()> {
        let to = to.filter(|i| self.places.get(*i).is_some_and(Place::can_be_chosen));
        let (was, lit) = (std::mem::replace(&mut self.keyed, keyed && to.is_some()), keyed && to.is_some());
        self.on = to;
        if let Some(place) = to.filter(|_| lit).map(|i| self.places[i].at) {
            let air = if self.seek { 0.0 } else { place.w * 0.04 };
            let at = Shape { x: place.x + air, w: place.w - 2.0 * air, ..place };
            if was { self.light.go(at)? } else { self.light.put(at)? }
        }
        if was == lit { Ok(()) } else { self.light.fade(if lit { 1.0 } else { 0.0 }) }
    }

    /// How far down it can be.
    fn within(&self, down: f32) -> f32 {
        down.min(self.long - self.shown).max(0.0).round()
    }
}

impl Bar {
    /// How big an icon is in a cell so high.
    pub(super) fn pad_icon(&self, high: f32) -> f32 {
        (high * ICON.0).min(self.px(ICON.1)).floor()
    }

    /// The next time it opens it is a search alone.
    pub fn seeks(&mut self) {
        self.mac.iter_mut().for_each(|mac| mac.seek = true);
    }

    /// Whether that is what is open.
    pub fn seeking(&self) -> bool {
        self.pad.as_ref().is_some_and(|pad| pad.seek)
    }

    /// It comes, from a little smaller. (`Bar::start`)
    pub(super) fn pad_open(&mut self, engine: &Engine, painter: &Painter, start: &mut Start, begun: Instant) -> Result<()> {
        let ((w, h), dock) = (self.screen.size(), self.shapes()[2]);
        let seek = self.mac.as_mut().is_some_and(|mac| std::mem::take(&mut mac.seek));
        let px = |v: f32| self.px(v);
        // (In the middle of what the menu bar and the Dock leave.)
        let (top, foot) = (px(super::super::mac::high(lumbak_core::mac::Strip::Menu) + AROUND), if self.stands() { h } else { dock.y } - px(AROUND));
        let (wide, high) = (px(WIDE).min(w - 2.0 * px(AROUND)), px(HIGH).min(foot - top));
        let mut at = Shape { x: ((w - wide) / 2.0).round(), y: (top + (foot - top - high) / 2.0).round(), w: wide, h: high, r: self.round(ROUND) };
        let (mut head, mut shown) = (px(HEAD), high - px(HEAD));
        if seek {
            (head, shown) = (px(SEEK.1), px(SEEN * FOUND + 16.0).min(foot - (h * DOWN).round() - px(SEEK.1)));
            let wide = px(SEEK.0).min(w - 2.0 * px(AROUND));
            at = Shape { x: ((w - wide) / 2.0).round(), y: (h * DOWN).round(), w: wide, h: head, r: self.round(SEEK.1 / 2.0) };
        }
        let wide = at.w;
        let glass = Glass::new(engine, &self.screen, at, TINT)?;
        glass.under(&self.apps)?;
        let side = px(if seek { 10.0 } else { SIDE });
        let (columns, cell, under, round) = if seek { (1, FOUND, 8.0, 12.0) } else { (COLUMNS, CELL, UNDER, 18.0) };
        let cut = Cut { wide, columns, side, cell: (((wide - 2.0 * side) / columns as f32).floor(), px(cell)), named: px(NAMED), into: px(INTO), under: px(under), round: self.round(round) };
        let side = px(SIDE);

        let body = Surface::new(painter, 1, 1)?;
        glass.hold(body.visual())?;
        let on = body.visual().Children()?;
        let rule = Plate::new(painter, Shape { x: side, y: head - 1.0, w: wide - 2.0 * side, h: 1.0, r: 0.0 }, LINE)?;
        if seek {
            rule.visual().SetOpacity(0.0)?; // (till there is something under it)
        }
        let what = if seek { "\u{E721}" } else { "\u{E71D}" };
        let (sign, big) = (Surface::new(painter, px(SIGN + 4.0) as u32, head as u32)?, Text::glyphs(painter, px(SIGN), DIM)?);
        sign.place(side - px(2.0), 0.0)?;
        sign.paint(|dc| {
            let (gw, gh) = big.measure(what)?;
            big.draw(dc, what, ((px(SIGN + 4.0) - gw) / 2.0).round(), ((head - gh) / 2.0).round(), f32::MAX)
        })?;
        let left = side + px(SIGN + 14.0);
        let line = Surface::new(painter, (wide - left - head) as u32, head as u32)?;
        line.place(left, 0.0)?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: px(13.0), w: px(2.0).max(1.0), h: head - 2.0 * px(13.0), r: 0.0 }, WHITE)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        let button = Surface::new(painter, head as u32, head as u32)?;
        button.place(wide - side - (px(EVERY) + head) / 2.0, 0.0)?;
        on.InsertAtTop(rule.visual())?;
        for one in [&sign, &line, &button].into_iter().take(if seek { 2 } else { 3 }) {
            on.InsertAtTop(one.visual())?;
        }

        // (Its last row goes into the round of its foot, not under it.)
        let view = View::new(painter, wide, shown)?;
        view.place(0.0, head)?;
        on.InsertAtTop(view.visual())?;
        let (roll, light) = (view.roll()?, Plate::new(painter, Shape { r: cut.round, ..Shape::default() }, LIGHT)?.hidden()?);
        roll.hold(light.visual())?;
        let mut pad = Pad {
            at, head, cut, shown, long: 0.0, field: Field::default(), seek, hurry: false, near: None, on: None, keyed: false, open: Vec::new(), every: false, places: Vec::new(), things: Vec::new(), light,
            pen: Text::new(painter, px(22.0), 400, WHITE)?, line, caret, button, roll, view, rule, _sign: sign, body, glass,
        };
        self.pad_write(&pad)?;
        self.pad_button(&pad)?;
        self.pad_tells(painter, start, &mut pad, false)?;

        if !lumbak_compose::light() {
            pad.glass.put(Self::pad_small(at))?;
            pad.glass.go_as(at, Swing::slow(0.045))?;
            pad.body.fly_as(Some((0.0, 0.0, SMALLER)), (0.0, 0.0, 1.0), Swing::slow(0.045))?;
        }
        pad.glass.appear()?;
        self.pad = Some(pad);
        if start.timing {
            eprintln!("start: open in {:.1} ms", ms(begun.elapsed()));
        }
        self.lay()
    }

    /// As it comes and goes: smaller, in the same middle.
    fn pad_small(at: Shape) -> Shape {
        let less = (1.0 - SMALLER) / 2.0;
        Shape { x: at.x + at.w * less, y: at.y + at.h * less, w: at.w * SMALLER, h: at.h * SMALLER, r: at.r }
    }

    pub(in crate::bar) fn pad_away(&mut self, to: Option<Panel>) -> Result<()> {
        let Some(pad) = self.pad.take_if(|_| to != Some(Panel::Start)) else { return Ok(()) };
        if !lumbak_compose::light() {
            pad.glass.go_as(Self::pad_small(pad.at), Swing::slow(0.045))?;
            pad.body.fly_as(None, (0.0, 0.0, SMALLER), Swing::slow(0.045))?;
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

    /// What of it is at that point of the screen's window. (An icon that has grown in the Dock may be over it.)
    pub(in crate::bar) fn hit_pad(&self, x: f32, y: f32) -> Option<Hit> {
        let (pad, dock) = (self.pad.as_ref()?, self.dock_box(self.above()));
        let within = |at: Shape| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h;
        (within(pad.at) && !within(dock)).then(|| Hit::Found(pad.pick(x, y).map(Pick::Pad)))
    }

    fn pad_write(&self, pad: &Pad) -> Result<()> {
        written(&pad.line, &pad.caret, &pad.pen, &pad.field, if pad.seek { crate::say("Search", "Buscar") } else { crate::say("Applications", "Aplicaciones") }, self.screen.scale)?;
        pad.caret.blink()
    }

    /// The button at its corner: three dots in a ring, that is full while they are all by name.
    fn pad_button(&self, pad: &Pad) -> Result<()> {
        let (all, side, dot) = (pad.head, self.px(EVERY), self.px(2.4).max(2.0));
        pad.button.paint(|dc| {
            let at = Shape { x: ((all - side) / 2.0).round(), y: ((all - side) / 2.0).round(), w: side, h: side, r: side / 2.0 };
            if pad.every { fill(dc, at, DIM)? } else { lumbak_compose::ring(dc, at, DIM, self.px(1.6))? }
            let ink = if pad.every { Color { A: 255, ..TINT } } else { DIM };
            (-1..=1).try_for_each(|n| fill(dc, Shape { x: at.x + (side - dot) / 2.0 + n as f32 * self.px(4.6), y: at.y + (side - dot) / 2.0, w: dot, h: dot, r: dot / 2.0 }, ink))
        })
    }

    /// The name of a group, with a line over it but for the first; and at its end, that there is more or that there is less.
    pub(super) fn pad_shelf(&self, painter: &Painter, start: &Start, place: &Place, (shelf, more): (Shelf, Option<bool>)) -> Result<Thing> {
        let say = crate::say::<&str>;
        let (at, bold) = (place.at, Text::new(painter, self.px(13.0), 600, WHITE)?);
        let name = match shelf {
            Shelf::Pins => say("Suggestions", "Sugerencias"),
            Shelf::Used => say("Most used", "Más usadas"),
            Shelf::Rest => say("Other apps", "Otras apps"),
            Shelf::Folder(i) => &start.entry(i).folder,
            Shelf::Tools => say("Utilities", "Utilidades"),
        };
        let face = Surface::new(painter, at.w as u32, at.h as u32)?;
        face.place(at.x, at.y)?;
        face.paint(|dc| {
            if at.y > 0.0 {
                fill(dc, Shape { x: 0.0, y: 0.0, w: at.w, h: 1.0, r: 0.0 }, LINE)?;
            }
            let ends = more.map(|more| if more { say("Show more", "Mostrar más") } else { say("Show less", "Mostrar menos") });
            let (wide, high) = bold.measure(ends.unwrap_or("A"))?;
            let y = (self.px(19.0) - high / 2.0).round();
            if let Some(ends) = ends {
                bold.tinted(Color { A: 170, ..WHITE }).draw(dc, ends, (at.w - wide).floor(), y, f32::MAX)?;
            }
            bold.draw(dc, name, 0.0, y, at.w - wide - self.px(16.0))
        })?;
        Ok(Thing::new(place.key, at, face))
    }

    /// What there is to show and where: the groups, all by name, or what was found. A pin that is found is still that pin, so it goes to
    /// its place among what is found and back.
    fn pad_laid(&self, start: &mut Start, pad: &Pad) -> (Vec<Place>, f32) {
        let typed = pad.field.text();
        let air = self.px(8.0);
        let flat = |keys: Vec<Key>| {
            let mut places = Vec::new();
            let long = pad.cut.rows(keys.into_iter(), air, &mut places) + pad.cut.under;
            (places, long)
        };
        if !typed.is_empty() {
            let found = start.results(typed, 6 * COLUMNS);
            if pad.seek {
                return flat(found.into_iter().map(Key::Thing).collect());
            }
            let shown = start.ahead()[0].clone();
            return flat(found.into_iter().map(|i| start.pins[shown.clone()].iter().position(|p| p.0.eq_ignore_ascii_case(&start.entry(i).key)).map_or(Key::Thing(i), Key::Pin)).collect());
        }
        if pad.seek {
            return (Vec::new(), 0.0);
        }
        if pad.every {
            return flat((0..start.index.apps().len()).map(Key::Thing).collect());
        }
        let mut shelves: Vec<(Shelf, Vec<Key>)> = [Shelf::Pins, Shelf::Used].into_iter().zip(start.ahead()).map(|(shelf, all)| (shelf, all.map(Key::Pin).collect())).collect();
        shelves.retain(|one| !one.1.is_empty());
        let windows = std::env::var("SystemRoot").unwrap_or_default().to_lowercase();
        shelves.extend(grouped(start.index.apps().iter().enumerate().map(|(i, app)| (i, &*app.key, &*app.folder)), &format!("{windows}\\")));
        pad.cut.lay(&shelves, &pad.open)
    }

    /// It shows what there is to show now: what stays goes to its place, the rest leaves, and what comes, comes.
    fn pad_tells(&mut self, painter: &Painter, start: &mut Start, pad: &mut Pad, seen: bool) -> Result<()> {
        (pad.places, pad.long) = self.pad_laid(start, pad);
        if pad.places.is_empty() && !(pad.seek && pad.field.text().is_empty()) {
            let key = if start.knows() { Key::Nothing } else { Key::Reading };
            pad.places = vec![Place { key, at: Shape { x: 0.0, y: self.px(8.0), w: pad.at.w, h: pad.cut.cell.1, r: 0.0 } }];
        }
        // (The first name has no line over it, and another may be the first now.)
        let other = |t: &Thing| matches!(t.key, Key::Shelf(..)) && pad.places.iter().any(|p| p.key == t.key && (p.at.y > 0.0) != (t.at.y > 0.0));
        for old in pad.things.extract_if(.., |t| other(t)) {
            old.face.leave()?;
            self.bin(old);
        }
        self.start_settle(&pad.places, &mut pad.things)?.into_iter().for_each(|thing| self.bin(thing));
        if pad.seek {
            self.seek_grows(pad)?;
        }
        pad.view.fades(&pad.roll, pad.long, pad.shown, self.px(SOFT))?;
        self.pad_roll(painter, start, pad, pad.roll.to(), seen)
    }

    /// A search alone is as high as what it found asks for, and with nothing typed it is its field.
    fn seek_grows(&self, pad: &mut Pad) -> Result<()> {
        let rows = pad.places.last().map_or(0.0, |last| (last.at.y + last.at.h + pad.cut.under).min(pad.shown));
        let was = std::mem::replace(&mut pad.at.h, pad.head + rows);
        if was == pad.at.h {
            return Ok(());
        }
        if (was > pad.head) != (rows > 0.0) {
            pad.rule.fade(if rows > 0.0 { 1.0 } else { 0.0 })?;
        }
        pad.glass.go_as(pad.at, Swing::slow(0.045))
    }

    /// So much of it is over the top, and each thing of what shows, and of what passes on the way, is there.
    fn pad_roll(&self, painter: &Painter, start: &mut Start, pad: &mut Pad, down: f32, seen: bool) -> Result<()> {
        let (was, to, high) = (pad.roll.to(), pad.within(down), pad.shown);
        pad.roll.go(to)?;
        pad.things.retain(|t| t.at.y + t.at.h > to - 2.0 * high && t.at.y < to + 3.0 * high);
        // (Far away, only the last of it is seen to pass.)
        let (from, until) = (was.min(to).max(to - high), (was.max(to) + high).min(to + 2.0 * high));
        for place in pad.places.iter().filter(|p| p.at.y + p.at.h > from && p.at.y < until) {
            if pad.things.iter().any(|t| t.key == place.key) {
                continue;
            }
            let mut thing = self.thing(painter, start, place, pad.seek)?;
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
        start.gather(pins, &self.chosen, USED);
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
        Some((place.key, Shape { x: pad.at.x + place.at.x, y: pad.at.y + pad.head + place.at.y - pad.roll.to(), ..place.at }))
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

    /// What is typed is other: only what it finds is there, from the top, and the best of it is chosen.
    fn pad_sought(&mut self, painter: &Painter, start: &mut Start, pad: &mut Pad) -> Result<()> {
        pad.hurry = false;
        self.pad_write(pad)?;
        pad.choose(None, false)?;
        pad.roll.put(0.0)?;
        self.pad_tells(painter, start, pad, true)?;
        if pad.field.text().is_empty() { Ok(()) } else { pad.choose(Some(0), true) }
    }

    pub(super) fn pad_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        let Some(mut pad) = self.pad.take() else { return Ok(()) };
        let told = if pad.field.typed(unit) { self.pad_sought(painter, start, &mut pad) } else { Ok(()) };
        self.pad = Some(pad);
        told
    }

    /// A key that isn't text: the arrows go about the icons, Page Up and Down roll it, Enter starts the one chosen, and Esc empties the
    /// field and then closes it.
    pub(super) fn pad_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<Option<Ask>> {
        let Some(mut pad) = self.pad.take() else { return Ok(None) };
        let ask = self.pad_does(painter, start, &mut pad, key);
        self.pad = Some(pad);
        ask
    }

    fn pad_does(&mut self, painter: &Painter, start: &mut Start, pad: &mut Pad, key: usize) -> Result<Option<Ask>> {
        // (From nowhere, any arrow is the first there is.)
        let step = |way| if pad.keyed { toward(&pad.places, pad.on, way) } else { toward(&pad.places, None, Way::Down) };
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
                let by = if key == 0x21 { -pad.shown } else { pad.shown };
                pad.choose(None, false)?;
                return self.pad_roll(painter, start, pad, pad.roll.to() + 0.8 * by, true).map(|()| None);
            }
            0x24 /* Home */ => toward(&pad.places, None, Way::Down),
            0x23 /* End */ => pad.places.iter().rposition(Place::can_be_chosen),
            0x25 => step(Way::Left),
            0x26 => step(Way::Up),
            0x27 => step(Way::Right),
            0x28 => step(Way::Down),
            _ => None,
        };
        if let Some(to) = to {
            pad.choose(Some(to), true)?;
            // (With the name of its group over it.)
            let (at, over) = (pad.places[to].at, pad.cut.named);
            let down = pad.roll.to().clamp((at.y + at.h + pad.cut.under - pad.shown).max(0.0), (at.y - over).max(0.0));
            self.pad_roll(painter, start, pad, down, true)?;
        }
        Ok(None)
    }

    pub(super) fn pad_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(mut pad) = self.pad.take() else { return Ok(()) };
        let to = pad.roll.to() - notches * pad.cut.cell.1;
        let rolled = self.pad_roll(painter, start, &mut pad, to, true);
        pad.near = None;
        self.pad = Some(pad);
        rolled?;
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
            Spot::More(i) => self.pad_more(painter, start, &mut pad, i).map(|()| None),
            Spot::Every => self.pad_every(painter, start, &mut pad).map(|()| None),
        };
        self.pad = Some(pad);
        ask
    }

    /// That group shows whole, or no more than its first ones. Its name stays where it is, and so what was clicked.
    fn pad_more(&mut self, painter: &Painter, start: &mut Start, pad: &mut Pad, i: usize) -> Result<()> {
        let Some(Key::Shelf(shelf, _)) = pad.places.get(i).map(|p| p.key) else { return Ok(()) };
        match pad.open.iter().position(|one| *one == shelf) {
            Some(n) => _ = pad.open.remove(n),
            None => pad.open.push(shelf),
        }
        pad.choose(None, false)?;
        self.pad_tells(painter, start, pad, true)
    }

    /// All the apps by name, or the groups again. (With something typed, that is seen once it is not.)
    fn pad_every(&mut self, painter: &Painter, start: &mut Start, pad: &mut Pad) -> Result<()> {
        pad.every ^= true;
        self.pad_button(pad)?;
        pad.choose(None, false)?;
        pad.roll.put(0.0)?;
        self.pad_tells(painter, start, pad, true)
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
        for (n, side) in (0..ALL).flat_map(|n| (16..64).map(move |side| (n, side))) {
            icons.have.extend([true, false].map(|worn| ((Seen::app(n + 10), side, worn), Some(icon(side, n)))));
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
    fn a_group_shows_its_first_ones_till_the_rest_is_asked_for() {
        let cut = Cut { wide: 590.0, columns: COLUMNS, side: 20.0, cell: (110.0, 100.0), named: 34.0, into: 4.0, under: 20.0, round: 0.0 };
        let some = |n: usize| (0..n).map(Key::Thing).collect::<Vec<_>>();
        let shelves = [(Shelf::Pins, some(7)), (Shelf::Rest, some(12)), (Shelf::Tools, some(3))];
        let tops = |open: &[Shelf]| {
            let (places, long) = cut.lay(&shelves, open);
            let heads: Vec<_> = places.iter().filter_map(|p| if let Key::Shelf(_, more) = p.key { Some((p.at.y, more)) } else { None }).collect();
            (places.len() - heads.len(), heads, long)
        };
        assert_eq!(tops(&[]), (5 + 10 + 3, vec![(0.0, Some(true)), (150.0, Some(true)), (400.0, None)], 550.0));
        assert_eq!(tops(&[Shelf::Pins]), (7 + 10 + 3, vec![(0.0, Some(false)), (250.0, Some(true)), (500.0, None)], 650.0));
    }

    #[test]
    fn each_app_is_in_one_group() {
        let apps = [("a.exe", "Tools of A"), (r"c:\windows\system32\b.exe", ""), ("c.exe", "Tools of A"), ("d.exe", "Alone"), (r"shell:AppsFolder\Microsoft.WindowsMade_up!App", ""), ("e.exe", "Tools of A"), ("f.exe", "")];
        let all = grouped(apps.iter().enumerate().map(|(i, one)| (i, one.0, one.1)), r"c:\windows\");
        let of = |all: &[usize]| all.iter().map(|i| Key::Thing(*i)).collect::<Vec<_>>();
        assert_eq!(all, [(Shelf::Rest, of(&[3, 6])), (Shelf::Folder(0), of(&[0, 2, 5])), (Shelf::Tools, of(&[1, 4]))]);
    }

    #[test]
    fn it_is_in_the_middle_with_the_pins_first_and_what_is_clicked_stays() -> Result<()> {
        let (mut t, mut start) = open()?;
        let at = pad(&t).at;
        let dock = t.bar.shapes()[2];
        assert!((at.x + at.w / 2.0 - 720.0).abs() <= 1.0 && at.y > 30.0 && at.y + at.h < dock.y, "{at:?}");
        assert!(matches!((pad(&t).places[0].key, pad(&t).places[1].key), (Key::Shelf(Shelf::Pins, Some(true)), Key::Pin(0))));
        looked_at(&t, "pad")?;
        // The rest of the pins come under the first, and the words that ask for them are where they were.
        let more = Hit::Found(Some(Pick::Pad(Spot::More(0))));
        let there = (at.x + at.w - 40.0, at.y + pad(&t).head + 18.0);
        assert_eq!(t.bar.hit(there.0, there.1), Some(more));
        let before = pad(&t).places.len();
        t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::More(0)))?;
        assert_eq!((pad(&t).places.len(), t.bar.hit(there.0, there.1)), (before + 3, Some(more)));
        looked_at(&t, "pad-more")?;
        t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::More(0)))?;
        assert_eq!(pad(&t).places.len(), before);
        // It rolls no further than it goes; and only what is near is painted.
        t.bar.start_wheel(&t.painter, &mut start, (700.0, 400.0), 1.0)?;
        assert_eq!(pad(&t).roll.to(), 0.0);
        // All by name.
        t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::Every))?;
        assert!(pad(&t).places.len() == ALL && pad(&t).things.len() < ALL);
        looked_at(&t, "pad-every")?;
        t.bar.start_key(&t.painter, &mut start, 0x23)?;
        let pad = pad(&t);
        assert_eq!((pad.on, pad.roll.to()), (Some(ALL - 1), pad.long - pad.shown));
        Ok(())
    }

    #[test]
    fn only_what_is_found_stays_and_the_dock_closes_it() -> Result<()> {
        let (mut t, mut start) = open()?;
        let before = pad(&t).places.len();
        for unit in "maps".encode_utf16() {
            t.bar.start_typed(&t.painter, &mut start, unit)?;
        }
        assert!(pad(&t).places.len() < 10 && pad(&t).on == Some(0));
        assert!(matches!(pad(&t).places[0].key, Key::Pin(_)), "a pin that is found is the same icon, which only goes to its place");
        looked_at(&t, "pad-found")?;
        assert!(matches!(t.bar.start_key(&t.painter, &mut start, 0x0D)?, Some(Ask::Start(_))));
        assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, None);
        assert_eq!(pad(&t).places.len(), before);
        assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, Some(Ask::Close));
        let (x, y) = middle(&t, 9);
        assert_eq!(t.bar.hit(x, y), Some(Hit::Found(Some(Pick::Pad(Spot::Thing(9))))));
        // Beside it there is nothing of it; and what opened it closes it.
        assert_eq!(t.bar.hit(5.0, 400.0), None);
        let dock = t.bar.shapes()[2];
        assert_eq!(t.bar.hit(dock.x + 20.0, dock.y + dock.h / 2.0), Some(Hit::Start));
        t.bar.open(None)?;
        assert!(t.bar.pad.is_none());
        Ok(())
    }

    /// From the magnifier: a field alone, that grows with what is found and is itself again without it.
    #[test]
    fn a_search_alone_is_as_high_as_what_it_finds() -> Result<()> {
        let (mut t, mut start) = open()?;
        t.bar.open(None)?;
        t.bar.seeks();
        t.bar.start(&t.engine, &t.painter, &mut start, &[])?;
        let at = pad(&t).at;
        assert!(t.bar.seeking() && pad(&t).places.is_empty() && at.h == pad(&t).head);
        assert_eq!(t.bar.hit(at.x + at.w - 10.0, at.y + 20.0), Some(Hit::Found(None)));
        looked_at(&t, "seek")?;
        for unit in "ma".encode_utf16() {
            t.bar.start_typed(&t.painter, &mut start, unit)?;
        }
        let high = pad(&t).at.h;
        assert!(high > at.h && pad(&t).on == Some(0) && pad(&t).places.iter().all(|p| matches!(p.key, Key::Thing(_))));
        looked_at(&t, "seek-found")?;
        assert!(matches!(t.bar.start_key(&t.painter, &mut start, 0x0D)?, Some(Ask::Start(_))));
        for unit in "zzz".encode_utf16() {
            t.bar.start_typed(&t.painter, &mut start, unit)?;
        }
        assert!(pad(&t).at.h > at.h && pad(&t).at.h < high);
        looked_at(&t, "seek-none")?;
        assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, None);
        assert_eq!(pad(&t).at, at);
        assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, Some(Ask::Close));
        // The next one is the apps' again.
        t.bar.open(None)?;
        t.bar.start(&t.engine, &t.painter, &mut start, &[])?;
        assert!(!t.bar.seeking());
        Ok(())
    }

    #[test]
    fn a_folder_opens_over_it_and_a_pin_goes_where_it_is_let_go() -> Result<()> {
        let (mut t, mut start) = open()?;
        let Some(Ask::Keep(_, folder)) = t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::Thing(3)))? else { panic!("it asks for its folder") };
        start.turn(&folder, false);
        let pins = start.buttons();
        t.bar.start_pinned(&t.painter, &mut start, &pins)?;
        assert!(t.bar.start_card());
        looked_at(&t, "pad-folder")?;
        start.shut();
        let pins = start.buttons();
        t.bar.start_pinned(&t.painter, &mut start, &pins)?;
        let (from, to, was) = (middle(&t, 1), middle(&t, 5), start.buttons());
        assert!(t.bar.take_pin(&start, from.0, from.1));
        for part in 1..=8 {
            let k = part as f32 / 8.0;
            t.bar.drag_pin(&t.painter, &mut start, (from.0 + (to.0 + 40.0 - from.0) * k, from.1))?;
        }
        t.bar.drop_pin(&t.painter, &mut start)?.expect("it was dragged");
        assert_eq!(start.buttons().iter().position(|p| *p == was[0]), Some(4));
        Ok(())
    }
}
