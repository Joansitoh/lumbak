//! Things the user puts in order by hand in a page: a card with a row for each place, its name at the left as in any other row, and at
//! the right the things in it, close together as on the bar. One is taken by any point of it and goes where it is let go; a click on it
//! takes it off, or puts one that isn't there.
//!
//! What it shows is always what there is: as the one in the hand comes over another place that is chosen at once ([`Said`]), and the
//! board is told anew. So nothing here knows of an order that isn't so yet, and the bar behind the window changes with it.
//!
//! A cell is painted once and moved by the compositor: told again, those with a key there was go to their new place on a spring, and
//! only the ones that come, leave or look otherwise are painted or fade. While one is in the hand no place gets shorter, or
//! what is under the pointer would change by itself.
use super::*;
use crate::bar::{Drawn, drawer::Pens};

/// The name of the board, over its card.
const TITLE: f32 = 34.0;
const PAD: f32 = 18.0;
/// What the things are drawn on, at the right: how wide when full, and what is over it and under it in its row.
const WIDE: f32 = 314.0;
const OVER: f32 = 7.0;
/// Between one tile and the next.
const GAP: f32 = 6.0;
/// How far the pointer goes with the button down for it to be a drag.
const FAR: f32 = 5.0;
const LIT: Color = Color { A: 40, ..WHITE };
const LINE: Color = Color { A: 20, ..WHITE };

/// How the things of a place look.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Form {
    /// A picture in a square, as on the bar.
    Icon,
    /// As the panel's wide tiles, with the name beside it; and as the small ones.
    Wide,
    Small,
}

impl Form {
    /// How many to a row; how high the box is; how high all of it, with what is to the next; and what is around them all.
    fn sizes(self) -> (usize, f32, f32, f32) {
        match self {
            Form::Icon => (8, 38.0, 38.0, 5.0),
            Form::Wide => (2, 40.0, 40.0 + GAP, 8.0),
            Form::Small => (4, 36.0, 36.0 + 22.0, 8.0),
        }
    }
}

/// A place: its name, and what is said of it (with no name it goes on from the one before); and whether what is in it is of those that
/// aren't put anywhere.
pub(super) struct Zone {
    pub name: &'static str,
    pub about: &'static str,
    pub form: Form,
    pub off: bool,
}

pub(super) struct Thing {
    pub key: String,
    pub face: Drawn,
    pub name: String,
    pub tip: String,
    pub zone: usize,
    /// The places it can go to.
    pub goes: Vec<usize>,
    /// It stays where it is, as Windows has it.
    pub fixed: bool,
}

/// Where one goes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Put {
    /// Where new ones go.
    Add,
    Off,
    /// In that place, with so many of the others before it.
    At(usize, usize),
}

/// What is being done on the boards, which no setting says.
#[derive(Default)]
pub(in crate::bar::sheet) struct Busy {
    /// The one in the hand: of which board; and how many rows each of its places had.
    pub held: Option<(usize, String)>,
    pub least: Vec<usize>,
}

/// What the hand has, from when the button goes down.
pub(super) struct Grip {
    pub board: usize,
    pub key: String,
    /// Where in the window, and from the thing's corner.
    pub from: (f32, f32),
    pub by: (f32, f32),
    /// Where it was.
    pub was: Put,
}

/// How a cell is painted: another only if this is another.
#[derive(Clone, PartialEq, Debug)]
struct Look {
    form: Form,
    name: String,
    off: bool,
    size: (f32, f32),
}

struct Cell {
    thing: Thing,
    look: Look,
    at: Shape,
}

struct Span {
    /// How far down a drop is in it, and not in the next.
    end: f32,
    /// Where its first cell is, and from one to the next.
    first: (f32, f32),
    step: (f32, f32),
    per: usize,
    rows: usize,
    off: bool,
}

/// A board laid out, from its own corner.
pub(super) struct Laid {
    at: (f32, f32),
    size: (f32, f32),
    /// Its sign and its name.
    head: (String, String),
    /// Each with where its row starts, and how much room it has.
    labels: Vec<(f32, f32, String, String)>,
    /// What is between two of them, and what the things of each are on.
    plates: Vec<(Shape, Color)>,
    spans: Vec<Span>,
    cells: Vec<Cell>,
}

/// The square, or the tile, of a cell `w` wide, from the cell's corner.
fn box_of(form: Form, w: f32, px: impl Fn(f32) -> f32) -> Shape {
    Shape { x: 0.0, y: 0.0, w: if form == Form::Icon { w } else { w - px(GAP) }, h: px(form.sizes().1), r: px(10.0) }
}

impl Plan<'_> {
    /// The `n`th board of the page, from `y` down. Where it ends.
    pub(super) fn board(&mut self, n: usize, (x, y, w): (f32, f32, f32), head: (&str, &str), zones: &[Zone], things: Vec<Thing>) -> Result<f32> {
        let scale = self.scale;
        let px = move |v: f32| (v * scale).round();
        let none = Busy::default();
        let busy = self.doing.map_or(&none, |doing| &doing.board);
        let held = busy.held.as_ref().filter(|held| held.0 == n).map(|held| &held.1[..]);
        let (pad, wide, mut down) = (px(PAD), px(WIDE), px(TITLE));
        let (mut labels, mut spans, mut cells, mut plates) = (Vec::new(), Vec::new(), Vec::new(), Vec::<(Shape, Color)>::new());
        let mut things: Vec<Option<Thing>> = things.into_iter().map(Some).collect();
        for (z, zone) in zones.iter().enumerate() {
            let own: Vec<Thing> = things.iter_mut().filter_map(|one| one.take_if(|one| one.zone == z)).collect();
            let (per, _, tall, around) = zone.form.sizes();
            let around = px(around);
            // (A tile's cell has what is to the next one in it: the last ends at the edge all the same.)
            let past = if zone.form == Form::Icon { 0.0 } else { px(GAP) };
            let step = (((wide - 2.0 * around + past) / per as f32).floor(), px(tall));
            // (An empty one is there to be seen, unless what goes on from it has something.)
            let goes_on = zones.get(z + 1).is_some_and(|next| next.name.is_empty()) && things.iter().flatten().any(|one| one.zone == z + 1);
            let least = held.and_then(|_| busy.least.get(z)).copied().unwrap_or(0).max((held.is_some() || !zone.name.is_empty() && !goes_on) as usize);
            let rows = own.len().div_ceil(per).max(least);
            // (Icons take no more room than they need, as the bar's.)
            let across = if zone.form == Form::Icon && rows == 1 { step.0 * own.len().max(1) as f32 + 2.0 * around } else { wide };
            let high = step.1 * rows as f32;
            let named = !zone.name.is_empty();
            let left = w - pad - across;
            if named {
                if z > 0 { plates.push((Shape { x: pad, y: down, w: w - 2.0 * pad, h: 1.0, r: 0.0 }, LINE)) }
                let about = if own.is_empty() && !zone.off && !goes_on { crate::say("Drag one here.", "Arrastra uno aquí.") } else { zone.about };
                labels.push((down, left - pad - px(14.0), zone.name.to_string(), about.to_string()));
                self.name(zone.name, zone.about, y + down, y + down + px(ROW));
                plates.push((Shape { x: left, y: down + px(OVER), w: across, h: high + 2.0 * around, r: px(14.0) }, RAISED));
            } else if let Some((on, _)) = plates.last_mut() {
                on.h += high;
            }
            let first = (left + around, if named { down + px(OVER) + around } else { down });
            for (i, thing) in own.into_iter().enumerate() {
                let at = Shape { x: first.0 + step.0 * (i % per) as f32, y: first.1 + step.1 * (i / per) as f32, w: step.0, h: step.1, r: 0.0 };
                let on = box_of(zone.form, at.w, px);
                let seen = Shape { x: x + at.x, y: y + at.y, ..on };
                if !thing.fixed && (zone.off || zones.iter().zip(0..).any(|(to, z)| to.off && thing.goes.contains(&z))) {
                    self.spots.push((seen, Act::Put(n, thing.key.clone(), if zone.off { Put::Add } else { Put::Off })));
                }
                // (An icon has no name by it: that comes first.)
                let tip = if zone.form != Form::Icon || thing.tip.starts_with(&thing.name) { thing.tip.clone() } else { format!("{}  ·  {}", thing.name, thing.tip).trim_end_matches("  ·  ").to_string() };
                self.tips.push((seen, tip));
                self.name(&thing.name, &thing.tip, y + at.y, y + at.y + at.h);
                let look = Look { form: zone.form, name: thing.name.clone(), off: zone.off, size: (at.w, at.h) };
                cells.push(Cell { thing, look, at });
            }
            down = first.1 + high;
            // (One with no name goes on where this one ends.)
            if zones.get(z + 1).is_none_or(|next| !next.name.is_empty()) { down += around + px(OVER) }
            spans.push(Span { end: down, first, step, per, rows, off: zone.off });
        }
        self.boards.push(Laid { at: (x, y), size: (w, down), head: (head.0.into(), head.1.into()), labels, plates, spans, cells });
        Ok(y + down)
    }
}

/// A cell as it shows.
struct There {
    cell: Cell,
    body: Surface,
}

struct Label {
    at: f32,
    says: (f32, String, String),
    body: Surface,
}

/// A board as it shows.
pub(super) struct Board {
    /// Its name, which holds the rest.
    head: Surface,
    said: (String, String),
    ground: Plate,
    plates: Vec<Plate>,
    labels: Vec<Label>,
    there: Vec<There>,
    spans: Vec<Span>,
    /// Where the one in the hand was last put.
    hand: std::cell::Cell<(f32, f32)>,
    at: (f32, f32),
    size: (f32, f32),
    scale: f32,
    // To write with: names, what is said of them, and signs.
    face: Text,
    dim: Text,
    glyph: Text,
}

impl Board {
    pub fn new(painter: &Painter, laid: Laid, scale: f32, under: &Surface) -> Result<Board> {
        let px = |v: f32| (v * scale).round();
        let head = Surface::new(painter, laid.size.0 as u32, px(TITLE) as u32)?;
        head.place(laid.at.0, laid.at.1)?;
        under.visual().Children()?.InsertAtBottom(head.visual())?;
        let ground = Plate::new(painter, Self::card(laid.size, scale), RAISED)?;
        head.visual().hold(ground.visual())?;
        let plates = laid.plates.iter().map(|(at, tint)| Plate::new(painter, *at, *tint)).collect::<Result<Vec<_>>>()?;
        plates.iter().try_for_each(|plate| head.visual().hold(plate.visual()))?;
        let mut board = Board {
            head, ground, plates, scale,
            said: Default::default(),
            labels: Vec::new(),
            there: Vec::new(),
            spans: Vec::new(),
            hand: Default::default(),
            at: laid.at,
            size: laid.size,
            face: Text::new(painter, px(13.0), 600, WHITE)?,
            dim: Text::new(painter, px(11.5), 400, Color { A: 168, ..WHITE })?,
            glyph: Text::glyphs(painter, px(GLYPH), WHITE)?,
        };
        board.tell(painter, laid, None)?;
        // (There from the first, as the rest of the page.)
        board.labels.iter().map(|label| &label.body).chain(board.there.iter().map(|one| &one.body)).try_for_each(|body| lumbak_compose::stay(body.visual()))?;
        Ok(board)
    }

    fn card((w, h): (f32, f32), scale: f32) -> Shape {
        let top = (TITLE * scale).round();
        Shape { x: 0.0, y: top, w, h: h - top, r: (16.0 * scale).round() }
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// It is as laid out from now on; `held` is in the hand, and stays there. What leaves.
    pub fn tell(&mut self, painter: &Painter, laid: Laid, held: Option<&str>) -> Result<Vec<Box<dyn Any>>> {
        let Laid { at, size, head, labels, plates, spans, cells } = laid;
        let mut gone = Vec::<Box<dyn Any>>::new();
        if self.said != head {
            let mid = self.px(11.0);
            self.head.paint(|dc| {
                self.glyph.draw(dc, &head.0, self.px(4.0), mid - (self.glyph.measure(&head.0)?.1 / 2.0).round(), size.0)?;
                self.face.draw(dc, &head.1, self.px(32.0), mid - (self.face.measure(&head.1)?.1 / 2.0).round(), size.0)
            })?;
            self.said = head;
        }
        if self.at != at {
            self.head.slide(at.0, at.1)?;
        }
        if self.size != size {
            self.ground.go(Self::card(size, self.scale))?;
        }
        (self.at, self.size, self.spans) = (at, size, spans);
        for (plate, (at, _)) in self.plates.iter().zip(plates) {
            if plate.to() != at { plate.go(at)? }
        }
        // The names of the places, one for one.
        let mut old = std::mem::take(&mut self.labels).into_iter();
        for (at, room, name, about) in labels {
            let (says, was) = ((room, name, about), old.next());
            let label = match was {
                Some(was) if was.says == says => Label { at, ..was },
                was => {
                    let body = self.label(painter, &says)?;
                    self.head.visual().hold(body.visual())?;
                    body.place(self.px(PAD), was.as_ref().map_or(at, |was| was.at))?;
                    if let Some(was) = was {
                        body.cross(&was.body, 220)?;
                        gone.push(Box::new(was));
                    }
                    Label { at, says, body }
                }
            };
            label.body.slide(self.px(PAD), at)?;
            self.labels.push(label);
        }
        gone.extend(old.map(|old| Box::new(old) as Box<dyn Any>));
        // The things, by their keys.
        let mut old: Vec<Option<There>> = std::mem::take(&mut self.there).into_iter().map(Some).collect();
        for cell in cells {
            let was = old.iter_mut().find(|one| one.as_ref().is_some_and(|one| one.cell.thing.key == cell.thing.key)).and_then(Option::take);
            let (at, mine) = (cell.at, held == Some(&cell.thing.key));
            let one = match was {
                Some(was) if was.cell.look == cell.look && was.cell.thing.face.same(&cell.thing.face) => There { cell, ..was },
                was => {
                    let body = self.paint(painter, &cell)?;
                    self.head.visual().hold(body.visual())?;
                    match was {
                        // It is as big as the place it goes to, and comes from where the other is.
                        Some(was) => {
                            let hand = self.hand.get();
                            if mine { body.put(hand.0, hand.1)? } else { body.place(was.cell.at.x, was.cell.at.y)? }
                            body.cross(&was.body, 160)?;
                            if !mine {
                                was.body.slide(at.x, at.y)?;
                            }
                            gone.push(Box::new(was));
                        }
                        None => {
                            body.place(at.x, at.y)?;
                            body.pop()?;
                        }
                    }
                    There { cell, body }
                }
            };
            if !mine {
                one.body.slide(at.x, at.y)?;
            }
            self.there.push(one);
        }
        for old in old.into_iter().flatten() {
            old.body.shrink()?;
            gone.push(Box::new(old));
        }
        // (Over all the others, whatever has come meanwhile.)
        held.map_or(Ok(()), |held| self.raise(held))?;
        Ok(gone)
    }

    fn label(&self, painter: &Painter, (room, name, about): &(f32, String, String)) -> Result<Surface> {
        let (w, h) = (room.max(1.0), self.px(ROW));
        let body = Surface::new(painter, w as u32, h as u32)?;
        body.paint(|dc| {
            let top = |text: &Text, what: &str, mid: f32| Ok::<_, windows::core::Error>((h / 2.0 + self.px(mid) - text.measure(what)?.1 / 2.0).round());
            self.face.draw(dc, name, 0.0, top(&self.face, name, if about.is_empty() { 0.0 } else { -9.0 })?, w)?;
            self.dim.draw(dc, about, 0.0, top(&self.dim, about, 10.0)?, w)
        })?;
        Ok(body)
    }

    fn paint(&self, painter: &Painter, cell: &Cell) -> Result<Surface> {
        let (w, h) = cell.look.size;
        let px = |v: f32| self.px(v);
        let (form, body) = (cell.look.form, Surface::new(painter, w as u32, h as u32)?);
        let on = box_of(form, w, px);
        let pens = Pens::of(painter, if cell.look.off { self.glyph.tinted(Color { A: 170, ..WHITE }) } else { self.glyph.clone() }, self.scale);
        body.paint(|dc| {
            if form != Form::Icon { fill(dc, on, LIT)? }
            if form == Form::Wide {
                pens.draw(dc, &cell.thing.face, Shape { x: px(4.0), w: px(32.0), ..on })?;
                let (from, high) = (px(40.0), self.face.measure(&cell.look.name)?.1);
                return self.face.draw(dc, &cell.look.name, from, ((on.h - high) / 2.0).round(), on.w - from - px(8.0));
            }
            pens.draw(dc, &cell.thing.face, on)?;
            if form == Form::Icon { return Ok(()) }
            let wide = self.dim.measure(&cell.look.name)?.0;
            self.dim.draw(dc, &cell.look.name, ((on.w - wide.min(on.w)) / 2.0).round(), on.h + px(3.0), on.w)
        })?;
        Ok(body)
    }

    fn raise(&self, key: &str) -> Result<()> {
        let Some(one) = self.there.iter().find(|one| one.cell.thing.key == key) else { return Ok(()) };
        let all = self.head.visual().Children()?;
        all.Remove(one.body.visual())?;
        all.InsertAtTop(one.body.visual())
    }

    /// The thing at that point of the page, if it can be taken: its key, how far that is from its corner, and its place.
    pub fn grip(&self, (x, y): (f32, f32)) -> Option<(String, (f32, f32), Put)> {
        let (x, y) = (x - self.at.0, y - self.at.1);
        let one = self.there.iter().find(|one| !one.cell.thing.fixed && one.cell.at.has(x, y))?;
        let at = one.cell.at;
        Some((one.cell.thing.key.clone(), (x - at.x, y - at.y), self.place(&one.cell.thing.key)?))
    }

    /// Where that one is now.
    pub fn place(&self, key: &str) -> Option<Put> {
        let zone = self.there.iter().find(|one| one.cell.thing.key == key)?.cell.thing.zone;
        if self.spans[zone].off { return Some(Put::Off) }
        Some(Put::At(zone, self.among(zone).position(|one| one == key)?))
    }

    /// The keys of what can be moved in that place, in order.
    pub fn among(&self, zone: usize) -> impl Iterator<Item = &str> {
        self.there.iter().filter(move |one| one.cell.thing.zone == zone && !one.cell.thing.fixed).map(|one| &one.cell.thing.key[..])
    }

    pub fn rows(&self) -> Vec<usize> {
        self.spans.iter().map(|span| span.rows).collect()
    }

    /// That one is under the hand, whose point of the page is `x`, `y`, taken `by` that far from its corner. Where it would go from
    /// there. (None: nowhere else than it is.)
    pub fn follow(&self, key: &str, (x, y): (f32, f32), by: (f32, f32)) -> Result<Option<Put>> {
        let Some(one) = self.there.iter().find(|one| one.cell.thing.key == key) else { return Ok(None) };
        let (x, y) = (x - self.at.0, y - self.at.1);
        // (It may be smaller than where it was taken.)
        let (left, top) = (x - by.0.min(one.cell.at.w * 0.7), y - by.1.min(one.cell.at.h * 0.7));
        self.hand.set((left, top));
        one.body.put(left, top)?;
        let zone = self.spans.iter().position(|span| y < span.end).unwrap_or(self.spans.len() - 1);
        if !one.cell.thing.goes.contains(&zone) { return Ok(None) }
        let span = &self.spans[zone];
        let to = if span.off { Put::Off } else {
            let many = self.among(zone).filter(|one| *one != key).count();
            // By the middle of the cells: how far it was taken from its corner says nothing of where the hand is.
            let far = |n: &usize| {
                let mid = |first: f32, step: f32, at: usize| first + step * (at as f32 + 0.5);
                (mid(span.first.0, span.step.0, n % span.per) - x).hypot(mid(span.first.1, span.step.1, n / span.per) - y)
            };
            Put::At(zone, (0..=many).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0))
        };
        Ok(Some(to).filter(|to| self.place(key) != Some(*to)))
    }

    /// The middle of what a thing is taken by, in the page. For who tries it.
    #[cfg(test)]
    pub fn middle(&self, key: &str) -> (f32, f32) {
        let at = self.there.iter().find(|one| one.cell.thing.key == key).unwrap_or_else(|| panic!("no {key}")).cell.at;
        (self.at.0 + at.x + at.w / 2.0, self.at.1 + at.y + at.h / 2.0)
    }
}

impl Sheet {
    /// What was in the hand is no longer, for all is another.
    pub(super) fn drop_grip(&mut self) {
        (self.grip, self.doing.board.held) = (None, None);
    }

    /// That point of the window, in the page.
    fn in_page(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x - self.body.px(SIDE), y - self.body.px(HEAD) + self.body.page.roll.to())
    }

    /// What of a board is there to be taken.
    pub(super) fn grips(&self, at: (f32, f32)) -> Option<Grip> {
        if at.0 < self.body.px(SIDE) || at.1 < self.body.px(HEAD) { return None }
        self.body.page.leaf.boards.iter().enumerate().find_map(|(board, one)| one.grip(self.in_page(at)).map(|(key, by, was)| Grip { board, key, from: at, by, was }))
    }

    /// The hand has gone there with it. The first time, it has to go far enough.
    pub(super) fn carry(&mut self, painter: &Painter, chosen: &Settings, at: (f32, f32)) -> Result<Said> {
        self.pointer = Some(at);
        let Some(grip) = &self.grip else { return Ok(Said::Nothing) };
        if self.held != Some(Held::Cell) {
            if (at.0 - grip.from.0).hypot(at.1 - grip.from.1) < self.body.px(FAR) { return Ok(Said::Nothing) }
            (self.held, self.hot) = (Some(Held::Cell), None);
            self.doing.board.held = Some((grip.board, grip.key.clone()));
            self.doing.board.least = self.body.page.leaf.boards[grip.board].rows();
            self.tell(painter, chosen)?;
        }
        let (Some(grip), page) = (&self.grip, self.in_page(at)) else { return Ok(Said::Nothing) };
        let to = self.body.page.leaf.boards.get(grip.board).map_or(Ok(None), |board| board.follow(&grip.key, page, grip.by))?;
        Ok(to.map_or(Said::Nothing, |to| self.put(chosen, grip.board, &grip.key, to, false)))
    }

    /// It is let go: where it is, or where it was (`back`).
    pub(super) fn lay_down(&mut self, painter: &Painter, chosen: &Settings, back: bool) -> Result<Said> {
        let Some(grip) = self.grip.take() else { return Ok(Said::Nothing) };
        let now = self.body.page.leaf.boards.get(grip.board).and_then(|board| board.place(&grip.key));
        let said = now.map_or(Said::Nothing, |now| self.put(chosen, grip.board, &grip.key, if back { grip.was } else { now }, true));
        self.doing.board.held = None;
        self.tell(painter, chosen)?;
        Ok(said)
    }

    /// What the loop is told for it to be there.
    pub(super) fn put(&self, chosen: &Settings, board: usize, key: &str, to: Put, last: bool) -> Said {
        let Some(there) = self.body.page.leaf.boards.get(board) else { return Said::Nothing };
        let order = |zone, at| {
            let mut all: Vec<String> = there.among(zone).filter(|one| *one != key).map(str::to_string).collect();
            all.insert(usize::min(at, all.len()), key.to_string());
            all
        };
        if board == 0 { pages::tray::to_tray(key, to, order, last) } else { Said::Chosen(pages::tray::to_panel(chosen, key, to, order), last) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::signs::{self, Goes, Here};
    use lumbak_core::drawer::{self, Group};

    fn one(id: &str, group: Group) -> Here {
        Here { id: id.into(), name: id.into(), icon: Drawn::Glyph('\u{E767}'), group, fixed: false }
    }

    /// A tray with two programs on the bar, one behind the arrow and the system's two signs.
    fn tray() -> Vec<Here> {
        let sign = |name: &str| format!("{}{name}", drawer::SIGN);
        vec![one("a", Group::Bar), one("b", Group::Bar), one(&sign("network"), Group::Bar), one(&sign("sound"), Group::Bar), one("c", Group::Drawer)]
    }

    struct Hand {
        sheet: Option<Sheet>,
        painter: Painter,
        chosen: Settings,
    }

    impl Hand {
        fn new(chosen: Settings) -> Result<Hand> {
            signs::have(tray());
            let engine = Engine::new()?;
            let painter = Painter::new(&engine)?;
            accent::tell(&painter, &chosen, true)?;
            let mut sheet = None;
            Sheet::open(&mut sheet, &engine, &painter, &chosen, RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, Sheet::TRAY)?;
            Ok(Hand { sheet, painter, chosen })
        }

        fn sheet(&mut self) -> &mut Sheet { self.sheet.as_mut().unwrap() }

        /// Where that thing of a board is in the window.
        fn at(&mut self, board: usize, key: &str) -> (f32, f32) {
            let body = &self.sheet().body;
            let (x, y) = body.page.leaf.boards[board].middle(key);
            (x + body.px(SIDE), y + body.px(HEAD) - body.page.roll.to())
        }

        fn hear(&mut self, e: fn(HWND, f32, f32) -> Event, (x, y): (f32, f32)) -> Result<Said> {
            let Hand { sheet, painter, chosen } = self;
            let sheet = sheet.as_mut().unwrap();
            sheet.hear(&e(sheet.hwnd(), x, y), painter, chosen)
        }

        /// What the loop does with what was said.
        fn done(&mut self, said: Said) -> Result<Option<bool>> {
            let last = match said {
                Said::Tray(id, to, last) => {
                    let mut state = lumbak_core::state::State::default();
                    let all = signs::here();
                    for one in &all { drawer::put(&mut state, &one.id, one.group, None) }
                    signs::goes(&mut state, &id, &to, None);
                    let lists = [(&state.tray_shown, Group::Bar), (&state.tray_hidden, Group::Drawer), (&state.tray_gone, Group::Hidden)];
                    signs::have(lists.into_iter().flat_map(|(list, group)| list.iter().map(move |id| one(id, group))).collect());
                    Some(last)
                }
                Said::Chosen(now, last) => {
                    self.chosen = now;
                    Some(last)
                }
                _ => None,
            };
            let Hand { sheet, painter, chosen } = self;
            sheet.as_mut().unwrap().tell(painter, chosen)?;
            Ok(last)
        }

        fn order(&mut self, board: usize, zone: usize) -> Vec<String> {
            self.sheet().body.page.leaf.boards[board].among(zone).map(|key| key.replace(drawer::SIGN, "")).collect()
        }

        /// From one to the other, a step at a time as a hand goes; and still held.
        fn drag(&mut self, board: usize, key: &str, to: &str) -> Result<()> {
            // (Where the other is before it makes room.)
            let (from, to) = (self.at(board, key), self.at(board, to));
            self.hear(Event::Press, from)?;
            for step in 1..=20 {
                let part = step as f32 / 20.0;
                let said = self.hear(Event::Move, (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part))?;
                assert_ne!(self.done(said)?, Some(true), "nothing is written down with it in the hand");
            }
            Ok(())
        }

        fn let_go(&mut self) -> Result<()> {
            let at = self.sheet().pointer.unwrap();
            let said = self.hear(Event::Click, at)?;
            assert_eq!(self.done(said)?, Some(true));
            Ok(())
        }
    }

    #[test]
    fn what_is_on_the_tray_is_put_in_order_by_hand() -> Result<()> {
        let mut t = Hand::new(Settings::default())?;
        let sound = format!("{}sound", drawer::SIGN);
        t.drag(0, &sound, "a")?;
        t.let_go()?;
        assert_eq!(t.order(0, 0), ["sound", "a", "b", "network"]);
        // Behind the arrow, where one of the system's doesn't go.
        t.drag(0, "a", "c")?;
        t.let_go()?;
        assert_eq!((t.order(0, 0), t.order(0, 1)), (vec!["sound".into(), "b".into(), "network".into()], vec!["c".to_string(), "a".into()]));
        t.drag(0, &sound, "c")?;
        t.let_go()?;
        assert!(t.order(0, 0).contains(&"sound".into()) && t.order(0, 1) == ["c", "a"]);
        Ok(())
    }

    #[test]
    fn esc_has_it_back_where_it_was() -> Result<()> {
        let mut t = Hand::new(Settings::default())?;
        t.drag(0, "b", &format!("{}sound", drawer::SIGN))?;
        assert_eq!(t.order(0, 0), ["a", "network", "sound", "b"]);
        let Hand { sheet, painter, chosen } = &mut t;
        let sheet = sheet.as_mut().unwrap();
        let said = sheet.hear(&Event::Key(sheet.hwnd(), ESC), painter, chosen)?;
        assert_eq!(t.done(said)?, Some(true));
        assert_eq!(t.order(0, 0), ["a", "b", "network", "sound"]);
        Ok(())
    }

    #[test]
    fn a_click_takes_one_off_and_another_puts_it() -> Result<()> {
        let mut t = Hand::new(Settings::default())?;
        for (key, to, has) in [("a", Put::Off, false), ("a", Put::Add, true), ("lumbak:mail", Put::Add, true)] {
            let sheet = t.sheet();
            let body = &sheet.body;
            let (at, _) = body.page.leaf.spots.iter().find(|(_, act)| *act == Act::Put(0, key.into(), to)).unwrap_or_else(|| panic!("{key}: {to:?}"));
            let at = (at.x + at.w / 2.0 + body.px(SIDE), at.y + at.h / 2.0 + body.px(HEAD));
            t.hear(Event::Press, at)?;
            let said = t.hear(Event::Click, at)?;
            assert_eq!(t.done(said)?, Some(true), "{key}");
            assert_eq!(t.order(0, 0).contains(&key.to_string()), has, "{key}");
        }
        Ok(())
    }

    /// The panel is opened from the system's signs: the last of them isn't taken off.
    #[test]
    fn the_last_of_the_systems_signs_stays() -> Result<()> {
        let mut t = Hand::new(Settings::default())?;
        let [network, sound] = ["network", "sound"].map(|name| format!("{}{name}", drawer::SIGN));
        let off = |t: &mut Hand, key: &str| t.sheet().body.page.leaf.spots.iter().any(|(_, act)| *act == Act::Put(0, key.into(), Put::Off));
        assert!(off(&mut t, &network) && off(&mut t, &sound));
        t.done(Said::Tray(sound, Goes::Off, true))?;
        assert!(!off(&mut t, &network));
        Ok(())
    }

    #[test]
    fn a_tile_of_the_panel_goes_from_one_kind_to_the_other() -> Result<()> {
        let mut t = Hand::new(Settings::default())?;
        t.sheet().body.roll(260.0)?;
        t.drag(1, "dark", "network")?;
        t.let_go()?;
        assert_eq!(t.order(1, 0)[..2], ["dark", "network"]);
        assert!(!t.order(1, 1).contains(&"dark".into()));
        Ok(())
    }

    /// What one is called comes a while after the pointer, and goes along with it to the next at once; and with the page rolled there is
    /// no light nor word on what goes by.
    #[test]
    fn its_name_goes_from_one_to_the_next_and_a_roll_puts_it_out() -> Result<()> {
        let mut t = Hand::new(Settings::default())?;
        let (a, b) = (t.at(0, "a"), t.at(0, "b"));
        t.hear(Event::Move, a)?;
        assert!(!t.sheet().hint.is_seen());
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(t.sheet().hint.is_seen());
        t.hear(Event::Move, b)?;
        assert!(t.sheet().hint.is_seen() && t.sheet().hot.is_some());
        let Hand { sheet, painter, chosen } = &mut t;
        let sheet = sheet.as_mut().unwrap();
        sheet.hear(&Event::Wheel(sheet.hwnd(), b.0, b.1, -1.0), painter, chosen)?;
        assert!(!sheet.hint.is_seen() && sheet.hot.is_none());
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): one in the hand, and the whole page.
    #[test]
    fn a_board_can_be_seen() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
        crate::lang::choose(Language::Es);
        let mut t = Hand::new(Settings::default())?;
        t.drag(0, "b", "c")?;
        lumbak_compose::shot_of(&t.sheet().window, 700)?.keep("board-held").map_err(windows::core::Error::from)?;
        t.let_go()?;
        lumbak_compose::shot_of(&t.sheet().window, 700)?.keep("board-all").map_err(windows::core::Error::from)?;
        t.sheet().body.roll(300.0)?;
        lumbak_compose::shot_of(&t.sheet().window, 700)?.keep("board-panel").map_err(windows::core::Error::from)?;
        t.sheet().body.roll(4000.0)?;
        lumbak_compose::shot_of(&t.sheet().window, 700)?.keep("board-end").map_err(windows::core::Error::from)?;
        Ok(())
    }
}
