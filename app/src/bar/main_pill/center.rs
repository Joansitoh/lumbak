//! The clock's panel where it is the notification center of macOS (docs/MACOS.md): there is no panel to be seen, but a column in the corner
//! where each notification is a card of glass, and under them are the widgets: squares as wide as half of the column, two in a row, and
//! some as wide as all of it. At its foot is what chooses which of those there are, in their own places, and what clears the notifications.
//!
//! What is on a notification's card, the stacks and how all that comes, goes and makes room are home.rs's and stacks.rs's; here is only
//! where it goes. A glass is a piece under the card it is of ([`Key::Pane`]) and goes where that goes. The widgets' are of one colour and
//! blur nothing, as that system's: it is also what lets it all open at once.
use crate::bar::main_pill::home::{self, DO, Home, Key, MANY, PART, Part, Told};
use crate::bar::*;
use lumbak_compose::{Level, Ring, Swing, hand};
use lumbak_core::mac::Card;
use lumbak_core::month::{self, First};
use lumbak_core::ai::Ai;
use std::borrow::Cow;
use windows::Win32::System::SystemInformation::GetLocalTime;

/// A widget's side, and from one to the next, down and across; how round they are; and from their sides to what they have.
const SIDE: f32 = 164.0;
const APART: f32 = 16.0;
const CURVE: f32 = 26.0;
const PAD: f32 = 16.0;
/// How wide it is with so many of them in a row. With two, always, but while they are chosen on a screen too low for that.
const fn wide(across: usize) -> f32 {
    SIDE * across as f32 + APART * (across - 1) as f32
}
const ACROSS: [usize; 3] = [2, 3, 4];
/// From a notification to the next, how round they are, and the height of the words at the foot.
const GAP: f32 = 10.0;
pub(in crate::bar) const ROUND: f32 = 22.0;
const WORD: f32 = 30.0;
/// So many of the notifications are there before any widget, of the things to do, and of what there is on the day.
const FIRST: usize = 3;
const MOST: usize = 4;
const LINES: usize = 2;
/// A notification's glass, and a widget's.
const PANE: Color = Color { A: 158, R: 34, G: 36, B: 44 };
const SOLID: Color = Color { A: 255, R: 30, G: 30, B: 32 };
/// The day's name and today, whatever the accent.
const RED: Color = Color { A: 255, R: 255, G: 69, B: 58 };
/// The clock's face, and what is on it.
const FACE: Color = Color { A: 255, R: 244, G: 244, B: 247 };
const INK: Color = Color { A: 255, R: 20, G: 20, B: 22 };
/// A ring and its line, and from it to its words.
const RING: f32 = 44.0;
const THICK: f32 = 5.0;
/// Over a card that isn't there, while they are chosen; and what says so at its corner.
const VEIL: Color = Color { A: 150, R: 12, G: 14, B: 20 };
const MARK: f32 = 22.0;
/// What the glasses that are of no notification are called by: no id of Windows' is so high.
const OWN: u32 = u32::MAX - 16;

/// The glass of a card, and where it goes on its piece.
pub(in crate::bar) struct Pane {
    pub glass: Glass,
    to: Shape,
}

/// What a ring of a card is of.
#[derive(Clone, PartialEq, Debug)]
pub(in crate::bar) enum On {
    Word(Cow<'static, str>),
    Sign(&'static str),
    Brand(Ai),
}

/// One of them, and how much of it is full. (None: it isn't known.)
#[derive(Clone, PartialEq, Debug)]
pub(in crate::bar) struct Gauge {
    pub on: On,
    pub part: Option<f32>,
    pub low: bool,
}

/// What the cards with rings say.
#[derive(Default)]
pub(in crate::bar) struct Gauges {
    told: [Vec<Gauge>; 3],
    /// They say something else than what is painted.
    due: bool,
}

impl Gauges {
    fn place(card: Card) -> usize {
        match card {
            Card::Load => 0,
            Card::Ai => 1,
            _ => 2,
        }
    }

    pub fn tell(&mut self, card: Card, mut says: Vec<Gauge>) {
        says.truncate(4);
        let told = &mut self.told[Self::place(card)];
        if *told != says {
            *told = says;
            self.due = true;
        }
    }
}

/// How many squares wide that one is.
fn long(card: Card) -> usize {
    if card == Card::Todo { 2 } else { 1 }
}

/// Those cards in rows of so many squares, each with the square it begins at: in their order, but one that fits in a row before goes there.
fn rows(cards: &[Card], across: usize) -> Vec<Vec<(Card, usize)>> {
    let mut rows: Vec<Vec<(Card, usize)>> = Vec::new();
    for &card in cards {
        let end = |row: &Vec<(Card, usize)>| row.last().map_or(0, |last| last.1 + long(last.0));
        match rows.iter_mut().find(|row| end(row) + long(card) <= across) {
            Some(row) => row.push((card, end(row))),
            None => rows.push(vec![(card, 0)]),
        }
    }
    rows
}

impl Bar {
    /// Whether that panel is the notification center.
    pub(in crate::bar) fn centered(&self, panel: Panel) -> bool {
        self.is_menu() && panel == Panel::Month
    }

    /// Which cards there are is being chosen, or not any more.
    pub fn choose_cards(&mut self) {
        self.choosing ^= true;
    }

    /// A card with rings of that widget is on the screen, for who reads what it says.
    pub(in crate::bar) fn ringed(&self, of: Widget) -> bool {
        let card = match of {
            Widget::Load => Card::Load,
            Widget::Ai => Card::Ai,
            Widget::Devices => Card::Devices,
            _ => return false,
        };
        self.open.is_some_and(|panel| self.centered(panel)) && (self.choosing || self.chosen.center_cards.contains(&card))
    }

    /// Its rings say something else, once: the panel is to be told again.
    pub fn gauges_due(&mut self) -> bool {
        std::mem::take(&mut self.gauges.due) && [Widget::Load, Widget::Ai, Widget::Devices].into_iter().any(|of| self.ringed(of))
    }

    /// The glass under what is there next: a widget's, or one that what is behind is seen through.
    pub(in crate::bar) fn backed(&self, painter: &Painter, id: u32, at: Shape, told: &mut Told) -> Result<()> {
        self.back(painter, id, (at, false), told)
    }

    fn back(&self, painter: &Painter, id: u32, (at, solid): (Shape, bool), told: &mut Told) -> Result<()> {
        told.show(Key::Pane(id), (at.x, at.y), (1.0, 1.0), String::new(), &mut |_, _| Ok(()))?;
        let Some(part) = told.parts.last_mut() else { return Ok(()) };
        let to = Shape { x: 0.0, y: 0.0, ..at };
        match &mut part.pane {
            Some(pane) => pane.to = to,
            none => *none = Some(Pane { glass: Glass::pane(painter, part.piece.surface.visual(), self.screen.scale, to, if solid { SOLID } else { PANE }, !solid)?, to }),
        }
        Ok(())
    }

    /// They are as big as they were last told: on that swing, or at once.
    pub(in crate::bar) fn panes(&self, parts: &[Part], swing: Option<Swing>) -> Result<()> {
        parts.iter().filter_map(|p| p.pane.as_ref()).filter(|pane| pane.glass.to() != pane.to).try_for_each(|pane| match swing {
            Some(swing) => pane.glass.go_as(pane.to, swing),
            None => pane.glass.put(pane.to),
        })
    }

    /// At the foot, from there: the word in the middle, and beside it what clears the notifications, if there are any to clear.
    fn center_foot(&self, painter: &Painter, (wide, y): (f32, f32), clears: bool, told: &mut Told) -> Result<()> {
        let choosing = self.choosing;
        let what = if choosing { crate::say("Done", "Listo") } else { crate::say("Edit widgets", "Editar widgets") };
        let (px, (w, h), high) = (|v: f32| self.px(v), self.face.measure(what)?, self.px(WORD));
        let long = w.ceil() + px(32.0);
        let at = Shape { x: ((wide - long) / 2.0).round(), y, w: long, h: high, r: self.round(WORD / 2.0) };
        self.backed(painter, OWN + 1, at, told)?;
        told.show(Key::Choose(choosing), (at.x, y), (long, high), format!("{long}"), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, ..at }, Spot::Cards));
            self.face.draw(dc, what, ((long - w) / 2.0).round(), ((high - h) / 2.0).round(), f32::MAX)
        })?;
        if !clears {
            return Ok(());
        }
        let at = Shape { x: at.x + long + px(8.0), w: high, ..at };
        self.backed(painter, OWN, at, told)?;
        told.show(Key::Clear, (at.x, y), (high, high), String::new(), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, ..at }, Spot::Clear));
            let cross = Text::glyphs(painter, px(11.0), WHITE)?;
            let (w, h) = cross.measure("\u{E711}")?;
            cross.draw(dc, "\u{E711}", ((high - w) / 2.0).round(), ((high - h) / 2.0).round(), f32::MAX)
        })
    }

    /// The day, and what there is on it.
    fn day_card(&self, painter: &Painter, home: &Home, side: f32, told: &mut Told) -> Result<()> {
        let px = |v: f32| self.px(v);
        let day = crate::feeds::plan::named(home.today, windows::core::w!("dddd")).to_uppercase();
        let left: Vec<(Option<String>, String)> = crate::feeds::plan::with(|plan| plan.of(home.today)).into_iter().filter(|thing| !thing.done).map(|thing| (thing.minute.map(crate::feeds::plan::time), thing.text)).collect();
        let accent = self.accent(true);
        told.show(Key::Of(Card::Day), (0.0, 0.0), (side, side), format!("{day}{}{left:?}{accent:?}", home.today.day), &mut |dc, spots| {
            let pad = px(PAD);
            spots.push((Shape { x: -pad, y: -pad, w: side + 2.0 * pad, h: side + 2.0 * pad, r: self.round(CURVE) }, Spot::Plan(crate::feeds::plan::Does::Day(home.today))));
            Text::new(painter, px(11.0), 700, RED)?.draw(dc, &day, 0.0, 0.0, side)?;
            Text::new(painter, px(38.0), 400, WHITE)?.draw(dc, &home.today.day.to_string(), 0.0, px(10.0), side)?;
            let (name, small) = (Text::new(painter, px(12.0), 600, WHITE)?, Text::new(painter, px(11.0), 400, Color { A: 200, ..accent })?);
            if left.is_empty() {
                let high = self.dim.measure("0")?.1.ceil();
                return self.dim.write(dc, crate::say("Nothing for today", "Nada para hoy"), (0.0, side - 2.0 * high), side, 2);
            }
            // (Each on a plate of its colour. The last says how many more there are, if there are.)
            let ((_, nh), (_, sh), gap) = (name.measure("0")?, small.measure("0")?, px(3.0));
            let more = left.len().saturating_sub(LINES);
            let foot = if more > 0 { sh } else { 0.0 };
            let few = left.len().min(LINES);
            let timed = |n: usize| left[n].0.is_some() && more == 0;
            let high = |n: usize| nh + px(6.0) + if timed(n) { sh } else { 0.0 };
            let mut y = side - foot - (0..few).map(|n| high(n) + gap).sum::<f32>() + if more > 0 { 0.0 } else { gap };
            for (n, (when, what)) in left.iter().take(few).enumerate() {
                let at = Shape { x: 0.0, y, w: side, h: high(n), r: px(5.0) };
                fill(dc, at, Color { A: 46, ..accent })?;
                fill(dc, Shape { x: px(3.0), y: y + px(3.0), w: px(3.0), h: at.h - px(6.0), r: px(1.5) }, accent)?;
                name.draw(dc, what, px(10.0), y + px(3.0), side - px(14.0))?;
                if let Some(when) = when.as_ref().filter(|_| timed(n)) {
                    small.draw(dc, when, px(10.0), y + px(3.0) + nh, side - px(14.0))?;
                }
                y += at.h + gap;
            }
            if more > 0 { small.tinted(self.dim.colour()).draw(dc, &crate::say("{} more", "{} más").replace("{}", &more.to_string()), px(10.0), side - sh, side) } else { Ok(()) }
        })
    }

    /// This month, whatever month the calendar shows: each day leads to it.
    fn month_card(&self, painter: &Painter, home: &Home, side: f32, told: &mut Told) -> Result<()> {
        let (px, today) = (|v: f32| self.px(v), home.today);
        let name = crate::feeds::plan::named(today, windows::core::w!("MMMM")).to_uppercase();
        told.show(Key::Of(Card::Month), (0.0, 0.0), (side, side), format!("{today:?}{name}{:?}", home.days), &mut |dc, spots| {
            let weeks = month::grid(today.year, today.month, First::Monday, today);
            let (cell, top) = (side / 7.0, px(20.0));
            let row = (side - top) / (weeks.len() + 1) as f32;
            let mark = cell.min(row).floor();
            Text::new(painter, px(11.0), 700, RED)?.draw(dc, &name, px(2.0), 0.0, side)?;
            let (pen, bold) = (Text::new(painter, px(10.5), 500, WHITE)?, Text::new(painter, px(10.5), 700, WHITE)?);
            let middle = |text: &Text, what: &str, i: usize, n: usize| -> Result<()> {
                let (w, h) = text.measure(what)?;
                text.draw(dc, what, (cell * i as f32 + (cell - w) / 2.0).round(), (top + row * n as f32 + (row - h) / 2.0).round(), f32::MAX)
            };
            let faint = pen.tinted(Color { A: 130, ..WHITE });
            for (i, day) in home.days.iter().enumerate() {
                middle(if i > 4 { &faint } else { &pen }, day, i, 0)?;
            }
            for (n, week) in weeks.iter().enumerate() {
                for (i, day) in week.iter().enumerate().filter(|day| !day.1.outside) {
                    let (x, y) = (cell * i as f32, top + row * (n + 1) as f32);
                    let own = Shape { x: (x + (cell - mark) / 2.0).round(), y: (y + (row - mark) / 2.0).round(), w: mark, h: mark, r: mark / 2.0 };
                    if day.today {
                        fill(dc, own, RED)?;
                    }
                    middle(if day.today { &bold } else if i > 4 { &faint } else { &pen }, &day.date.day.to_string(), i, n + 1)?;
                    spots.push((own, Spot::Plan(crate::feeds::plan::Does::Day(day.date))));
                }
            }
            Ok(())
        })
    }

    /// The time, with hands. (The minute is painted as it comes.)
    // ponytail: no second hand. It would be something that moves for as long as the panel is open.
    fn clock_card(&self, painter: &Painter, side: f32, told: &mut Told) -> Result<()> {
        let now = unsafe { GetLocalTime() };
        let (hour, minute) = if cfg!(test) { (10.0, 9.0) } else { (f32::from(now.wHour % 12), f32::from(now.wMinute)) };
        told.show(Key::Of(Card::Clock), (0.0, 0.0), (side, side), format!("{hour}:{minute}"), &mut |dc, _| {
            let (r, k) = (side / 2.0, side / 132.0);
            let at = |turn: f32, far: f32| { let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos(); (r + sin * far, r - cos * far) };
            fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r }, FACE)?;
            let pen = Text::new(painter, 15.0 * k, 500, INK)?;
            for n in 1..=12_u8 {
                let (what, (x, y)) = (n.to_string(), at(f32::from(n) / 12.0, r - 14.0 * k));
                let (w, h) = pen.measure(&what)?;
                pen.draw(dc, &what, x - w / 2.0, y - h / 2.0, f32::MAX)?;
            }
            let hands = [((hour + minute / 60.0) / 12.0, 32.0), (minute / 60.0, 52.0)];
            for (turn, far) in hands {
                hand(dc, (r, r), at(turn, 12.0 * k), 2.5 * k, INK)?;
                hand(dc, at(turn, 12.0 * k), at(turn, far * k), 5.0 * k, INK)?;
            }
            fill(dc, Shape { x: r - 4.0 * k, y: r - 4.0 * k, w: 8.0 * k, h: 8.0 * k, r: 4.0 * k }, INK)?;
            fill(dc, Shape { x: r - 1.5 * k, y: r - 1.5 * k, w: 3.0 * k, h: 3.0 * k, r: 1.5 * k }, FACE)
        })
    }

    /// Up to four rings, with what each is of inside and how full it is under it.
    fn rings_card(&self, painter: &Painter, card: Card, side: f32, told: &mut Told) -> Result<()> {
        let (px, all) = (|v: f32| self.px(v), &self.gauges.told[Gauges::place(card)]);
        let (name, none) = match card {
            Card::Ai if self.chosen.ai_providers.is_empty() => (crate::say("AI usage", "Uso de IA"), crate::say("No providers", "Sin proveedores")),
            Card::Ai => (crate::say("AI usage", "Uso de IA"), crate::say("Reading…", "Leyendo…")),
            Card::Devices => (crate::say("Peripherals", "Periféricos"), crate::say("No peripherals", "No hay periféricos")),
            _ => (crate::say("System load", "Carga del sistema"), crate::say("Reading…", "Leyendo…")),
        };
        told.show(Key::Of(card), (0.0, 0.0), (side, side), format!("{name}{none}{}", all.is_empty()), &mut |dc, _| {
            if !all.is_empty() {
                return Ok(());
            }
            self.face.draw(dc, name, 0.0, 0.0, side)?;
            let high = self.dim.measure("0")?.1.ceil();
            self.dim.write(dc, none, (0.0, side - 2.0 * high), side, 2)
        })?;
        let (ring, half) = (px(RING), (side / 2.0).floor());
        let rows = all.len().div_ceil(2);
        for (n, gauge) in all.iter().enumerate() {
            // (One alone is in the middle, as is the last of three.)
            let alone = n + 1 == all.len() && n % 2 == 0;
            let (x, y) = (if alone { (half / 2.0).round() } else { half * (n % 2) as f32 }, half * (n / 2) as f32 + if rows == 1 { (half / 2.0).round() } else { 0.0 });
            let (part, inside) = (gauge.part, (half - ring) / 2.0);
            told.show(Key::Gauge(card, n, gauge.low), (x, y), (half, half), format!("{:?}{part:?}", gauge.on), &mut |dc, _| {
                let (mid, half_ring) = (half / 2.0, ring / 2.0);
                let write = |pen: &Text, what: &str, y: f32| -> Result<()> { let (w, h) = pen.measure(what)?; pen.draw(dc, what, (mid - w / 2.0).round(), (y - h / 2.0).round(), f32::MAX) };
                match &gauge.on {
                    On::Word(what) => write(&Text::new(painter, px(10.5), 700, WHITE)?, what, half_ring)?,
                    On::Sign(what) => write(&self.glyph, what, half_ring)?,
                    On::Brand(ai) => { let wide = px(18.0); plans::brand(dc, *ai, ((mid - wide / 2.0).round(), (half_ring - wide / 2.0).round()), wide, 1.0)? }
                }
                let says = part.map_or("–".to_string(), |part| format!("{:.0}%", part * 100.0));
                write(&Text::new(painter, px(11.0), 600, WHITE)?, &says, ring + px(9.0))
            })?;
            let Some(part_of) = told.parts.last_mut() else { continue };
            if part_of.ring.is_none() {
                let level = Level::new(painter)?;
                let tint = if gauge.low { crate::bar::widget::LOW.into() } else { self.lit(true) };
                let line = Ring::new(painter, &level, ring, THICK * self.screen.scale, tint, crate::bar::widget::REST.into())?;
                line.place(inside.round(), 0.0)?;
                part_of.piece.surface.visual().Children()?.InsertAtTop(line.visual())?;
                part_of.ring = Some((level, line));
            }
            if let Some((level, _)) = &part_of.ring {
                level.go(part.unwrap_or(0.0))?;
            }
        }
        Ok(())
    }

    /// Over a card while they are chosen: whether it is there, and a click anywhere on it changes that.
    fn veil(&self, card: Card, at: Shape, told: &mut Told) -> Result<()> {
        let on = self.chosen.center_cards.contains(&card);
        // (Its rings may come later: it is over them.)
        let rings = told.parts.iter().filter(|part| matches!(part.key, Key::Gauge(of, ..) if of == card)).count();
        told.show(Key::Veil(card, on, rings), (at.x, at.y), (at.w, at.h), String::new(), &mut |dc, spots| {
            let whole = Shape { x: 0.0, y: 0.0, ..at };
            spots.push((whole, Spot::Card(card)));
            if !on {
                fill(dc, whole, VEIL)?;
            }
            let (side, line, y) = (self.px(MARK), self.px(2.0), self.px(6.0));
            let x = at.w - y - side;
            fill(dc, Shape { x, y, w: side, h: side, r: side / 2.0 }, Color { A: 235, ..WHITE })?;
            let (long, ink) = (self.px(10.0), Color { A: 255, R: 30, G: 33, B: 42 });
            let mark = |w: f32, h: f32| Shape { x: x + ((side - w) / 2.0).round(), y: y + ((side - h) / 2.0).round(), w, h, r: 0.0 };
            fill(dc, mark(long, line), ink)?;
            if on { Ok(()) } else { fill(dc, mark(line, long), ink) }
        })
    }

    /// `Bar::aside`, of the clock's panel here.
    pub(in crate::bar) fn center(&mut self, painter: &Painter, home: &Home, icons: &mut Icons) -> Result<()> {
        let (panel, scale) = (Panel::Month, self.screen.scale);
        let px = move |v: f32| (v * scale).round();
        self.choosing &= self.open == Some(panel);
        self.joint.aside = false;
        let (gap, apart, pad, choosing) = (px(GAP), px(APART), px(PAD), self.choosing);
        let todo = &home.todo[..home.todo.len().min(if choosing { LINES } else { MOST })];
        let side = px(SIDE);
        let high_of = |row: &[(Card, usize)]| match row[..] {
            [(Card::Todo, _)] if !choosing => (2.0 * pad + px(PART) + if todo.is_empty() { 0.0 } else { px(8.0) + px(DO) * todo.len() as f32 }).round(),
            _ => side,
        };
        let all = |rows: &[Vec<(Card, usize)>]| rows.iter().map(|row| high_of(row) + apart).sum::<f32>() + px(WORD);
        // (To be chosen all of them have to be there: on a low screen, in more columns.)
        let room = self.tallest();
        let every = Card::ALL.map(|card| card.0);
        let across = if choosing { ACROSS.into_iter().find(|across| all(&rows(&every, *across)) <= room).unwrap_or(4) } else { 2 };
        let wide = px(wide(across));
        self.dates.stand.widen(wide, None)?;
        let mut piles = if choosing { Vec::new() } else { self.piles(panel, home, MANY) };
        let highs: Vec<f32> = piles.iter().map(|p| self.pile_high(p) + gap).collect();
        let one = self.one_whole(&piles, home, wide)?;
        let after = if piles.is_empty() { 0.0 } else { apart - gap };
        // On a low screen the last cards give way to the first notifications.
        let mut rows = rows(if choosing { &every } else { &self.chosen.center_cards }, across);
        let first = after + one + highs.iter().take(FIRST).sum::<f32>();
        while !rows.is_empty() && first + all(&rows) > room {
            rows.pop();
        }
        let mut left = room - after - one - all(&rows);
        let some = highs.iter().take_while(|high| { left -= **high; left >= 0.0 }).count();
        piles.truncate(some);
        let grown = self.pieces(panel).grown;
        self.give_room(panel, home, &mut piles, (wide, after + highs[..some].iter().sum::<f32>() + all(&rows)), gap)?;

        let old = home::kept(std::mem::take(&mut self.dates.parts), self.open != Some(panel));
        let mut told = Told { stand: &self.dates.stand, old, parts: Vec::new() };
        let mut y = 0.0;
        if !piles.is_empty() {
            y = self.show_piles((painter, panel), home, &piles, icons, ((0.0, y, wide), gap), &mut told)? + after;
        }
        for row in &rows {
            let h = high_of(row);
            for &(card, from) in row {
                let w = if long(card) > 1 { 2.0 * side + apart } else { side };
                let at = Shape { x: (side + apart) * from as f32, y, w, h, r: self.round(CURVE) };
                self.back(painter, OWN + 2 + card as u32, (at, true), &mut told)?;
                let (from, inner) = (told.parts.len(), side - 2.0 * pad);
                match card {
                    Card::Day => self.day_card(painter, home, inner, &mut told)?,
                    Card::Month => self.month_card(painter, home, inner, &mut told)?,
                    Card::Clock => self.clock_card(painter, inner, &mut told)?,
                    Card::Timer => self.dial(painter, home, (inner, inner), &mut told)?,
                    Card::Load | Card::Devices | Card::Ai => self.rings_card(painter, card, inner, &mut told)?,
                    Card::Todo => _ = self.todo(&Home { todo, ..home.clone() }, w - 2.0 * pad, &mut told)?,
                }
                for part in &mut told.parts[from..] {
                    (part.x, part.y) = (part.x + at.x + pad, part.y + at.y + pad);
                }
                if choosing {
                    self.veil(card, at, &mut told)?;
                }
            }
            y += h + apart;
        }
        self.center_foot(painter, (wide, y), piles.iter().any(|p| !p.is_off()), &mut told)?;

        let Told { old, parts, .. } = told;
        self.aside_is(painter, (panel, home), (old, parts), (piles, grown), (wide, y + px(WORD)))
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::looks::mac::tests::made;
    use crate::bar::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::mac::Strip;
    use lumbak_core::month::Date;
    use lumbak_core::settings::{Look, Settings};
    use lumbak_core::toast::Extra;
    use std::time::SystemTime;

    #[test]
    fn they_are_in_their_order_with_no_room_left_between_them() {
        assert_eq!(rows(&Card::FIRST, 2), [vec![(Card::Day, 0), (Card::Month, 1)], vec![(Card::Clock, 0), (Card::Timer, 1)], vec![(Card::Todo, 0)]]);
        assert_eq!(rows(&[Card::Timer, Card::Todo, Card::Day], 2), [vec![(Card::Timer, 0), (Card::Day, 1)], vec![(Card::Todo, 0)]]);
        assert_eq!(rows(&[Card::Timer, Card::Todo], 3), [[(Card::Timer, 0), (Card::Todo, 1)]]);
        assert!(rows(&[], 2).is_empty());
    }

    #[test]
    fn each_thing_is_a_card_and_they_come_and_go_by_themselves() -> Result<()> {
        let extra = Extra::default();
        let now = SystemTime::now();
        let (first, other) = ((Seen::app(11), "Letters"), (Seen::app(13), "Photos"));
        let long = "Shall we meet at five, by the door? I will be late if it rains, so do not wait for me outside: go in and order something.";
        let all = [(&first, "Somebody", long), (&other, "Three new pictures", "From the made-up album"), (&first, "Nobody", "The tickets are here"), (&first, "Somebody", "Good morning")];
        let notes: Vec<home::Noted> = all.iter().zip(1..).map(|(((app, who), title, text), id)| (id, &app[..], *title, *text, &extra, *who, now)).collect();
        let todo = [("Water the plants", false), ("Post the letter", true)].iter().enumerate().map(|(n, (text, done))| lumbak_core::todo::Thing { id: n as u32 + 1, text: (*text).into(), done: *done }).collect::<Vec<_>>();
        let day = Home { among: None, greeting: "", date: "Wednesday, 30 December", time: "12:34", today: Date { year: 2026, month: 12, day: 30 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 1.0, todo: &todo, notes: &notes, quiet: Some(false), off: None, volume: None };
        let mut t = made(&Settings::default(), Strip::Menu, 1.0, false)?;
        let tell = |t: &mut Seen, day: &Home| t.bar.aside(&t.painter, Panel::Month, day, &mut t.icons);
        tell(&mut t, &day)?;
        t.bar.open(Some(Panel::Month))?;
        looked_at(&t, "center")?;
        let glasses = |t: &Seen| t.bar.dates.parts.iter().filter(|p| p.pane.is_some()).count();
        // Two stacks, the five widgets, and the two at the foot.
        assert_eq!(glasses(&t), 9);
        let edit = t.bar.home_spot(Spot::Cards).expect("it is at the foot");
        let screen = t.bar.screen.size();
        assert!(edit.y + edit.h < screen.1 && edit.x > screen.0 - 360.0);
        // One of them opens, as far as there is room, and each has its glass.
        t.bar.unfold_app(1);
        tell(&mut t, &day)?;
        looked_at(&t, "center-stack")?;
        assert_eq!(glasses(&t), 10);
        // Which there are is chosen where they are.
        t.bar.choose_cards();
        tell(&mut t, &day)?;
        looked_at(&t, "center-edit")?;
        // What they say comes when it is read, and each of its rings is there.
        let gauge = |on, part: f32| Gauge { on, part: Some(part), low: part < 0.1 };
        assert!(!t.bar.gauges_due() && t.bar.widgets_seen()[..3] == [true; 3]);
        t.bar.gauges.tell(Card::Load, vec![gauge(On::Word("CPU".into()), 0.12), gauge(On::Word("RAM".into()), 0.48), gauge(On::Word("GPU".into()), 0.3), gauge(On::Word("C:".into()), 0.71)]);
        t.bar.gauges.tell(Card::Devices, vec![gauge(On::Sign("\u{E962}"), 0.08), gauge(On::Sign("\u{E765}"), 0.9), gauge(On::Sign("\u{E7F6}"), 0.6)]);
        assert!(t.bar.gauges_due() && !t.bar.gauges_due());
        tell(&mut t, &day)?;
        looked_at(&t, "center-rings")?;
        assert_eq!(t.bar.dates.parts.iter().filter(|p| matches!(p.key, Key::Gauge(..))).count(), 7);
        assert!(Card::ALL.iter().all(|(card, _)| t.bar.home_spot(Spot::Card(*card)).is_some()) && t.bar.home_spot(Spot::Note(1)).is_none());
        t.bar.set(&Settings { look: Look::Macos, center_cards: vec![Card::Day, Card::Load, Card::Devices, Card::Clock], ..Settings::default() })?;
        tell(&mut t, &day)?;
        looked_at(&t, "center-chosen")?;
        t.bar.choose_cards();
        tell(&mut t, &Home { notes: &[], ..day.clone() })?;
        looked_at(&t, "center-few")?;
        assert_eq!(glasses(&t), 5);
        Ok(())
    }
}
