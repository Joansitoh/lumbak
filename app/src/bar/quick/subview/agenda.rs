//! The calendar: the month with the box to write a thing in, and beside it the day that is chosen, with what there is of it and, at its foot,
//! what there is to do. Where there is no room for the two halves, one goes under the other. What there is, and what a click
//! does, is `crate::plan`'s; what a line says of when, `lumbak_core::agenda`'s; and the month is `Bar::month_of`'s, as every other.
//!
//! It is as high whatever the month, the day and what is on it: nothing goes from under the pointer.
use super::notes::{Rolls, SHIFT, Written, held};
use super::*;
use crate::bar::home::{self, DAYS, DO, Days, Key, MONTH, Told, spots_of};
use crate::bar::start::letter;
use crate::plan::{self, Does, Item};
use crate::{desk, pad};
use lumbak_core::agenda::LONG;
use lumbak_core::field::Way;
use lumbak_core::month;
use lumbak_core::todo::Thing;
use std::cell::Cell;
use windows::core::w;

/// How wide the panel is with both halves; and the first of them, and between the two.
pub(in crate::bar::quick) const OPEN: f32 = 780.0;
const HALF: f32 = 400.0;
const BETWEEN: f32 = 20.0;
/// In the month's card: from its sides to what it has, a week at the most and at the least, and from the last to the box, and that.
const IN: f32 = 14.0;
const WEEKS: (f32, f32) = (44.0, 26.0);
const OVER_BOX: f32 = 10.0;
const BOX: f32 = 36.0;
/// How much the chosen day's plate is past the box of today, which is over it.
const ROUND_IT: f32 = 3.0;
/// The day: its name, how much there is under it, and from its top to its card. One of its things. The least its card has beside the
/// things to do, and all of it where it is under the month.
const NAME: f32 = 30.0;
const MUCH: f32 = 20.0;
const TOP: f32 = 56.0;
const ROW: f32 = 36.0;
const LEAST: f32 = 128.0;
const UNDER_IT: f32 = 172.0;
/// What there is to do: what is said over it, and the most of it there is.
const LEFT: f32 = 32.0;
const FEW: usize = 3;
const BELL: &str = "\u{EA8F}";
const CROSS: &str = "\u{E711}";

/// What a piece of it is.
#[derive(PartialEq)]
pub enum What {
    Plus,
    /// What was understood of when; and whether it will be reminded of.
    Chip,
    Bell(bool),
    Day(String),
    Much(String),
    /// A thing, or a note, done or not; and when it is.
    Row(u32, bool, bool),
    When(u32, bool),
    None,
    /// How many are left to do.
    Left(String),
}

pub struct Board {
    pub(super) stand: Stand,
    halves: bool,
    long: f32,
    week: f32,
    /// Under the chosen day.
    chosen: Plate,
    write: Written,
    _month: Plate,
    day: Plate,
    todo: Plate,
    list: Rolls,
    parts: Vec<home::Part>,
    rows: Vec<home::Part>,
    /// The things to do that show, by their ids: one that is done stays where it was.
    few: Vec<u32>,
    /// The day its rows are of.
    of: Option<month::Date>,
    /// The one the pointer is on.
    near: Cell<Option<u32>>,
    /// Part of a notch of the wheel.
    rolled: f32,
    told: bool,
}

impl Board {
    /// The pointer is on that: a thing's cross takes the place of its time.
    pub fn near(&self, spot: Option<Spot>) -> Result<()> {
        let near = match spot {
            Some(Spot::Plan(Does::Done(id) | Does::Drop(id))) => Some(id),
            _ => None,
        };
        let was = self.near.replace(near);
        if was == near {
            return Ok(());
        }
        for part in &self.rows {
            match part.key {
                Key::Tools(id) if [was, near].contains(&Some(id)) => part.piece.surface.fade(if near == Some(id) { 1.0 } else { 0.0 })?,
                Key::Plan(What::When(id, false)) if [was, near].contains(&Some(id)) => part.piece.surface.fade(if near == Some(id) { 0.0 } else { 1.0 })?,
                _ => {}
            }
        }
        Ok(())
    }
}

impl Bar {
    /// Whether there is room for the two halves.
    pub(super) fn halves(&self) -> bool {
        !self.stands() && self.screen.size().0 >= self.px(OPEN) + 2.0 * self.px(EDGE)
    }

    /// Whether it is what is open.
    pub(super) fn planning(&self) -> bool {
        self.viewing() && self.quick.view == Some(Tile::Agenda)
    }

    /// The month's card is so wide.
    fn half(&self, halves: bool) -> f32 {
        if halves { self.px(HALF) } else { self.px(WIDE) - 2.0 * self.px(EDGE) }
    }

    /// What it is laid on, in the room there is.
    pub(super) fn agenda_board(&self, painter: &Painter) -> Result<Box<Board>> {
        let (px, halves, soft) = (|v: f32| self.px(v), self.halves(), if self.flat() { 0.0 } else { 1.0 });
        let around = 2.0 * px(IN) + px(MONTH) + px(DAYS) + px(OVER_BOX) + px(BOX);
        let room = if halves { self.view_room() } else { f32::MAX };
        let week = ((room - around) / 6.0).floor().clamp(px(WEEKS.1), px(if halves { WEEKS.0 } else { 38.0 }));
        let (long, half) = (around + week * 6.0, self.half(halves));
        let (stand, round) = (Stand::new(painter, self.px(self.quick_wide()))?, px(self.rounded()) * soft);
        let card = |at: Shape| -> Result<Plate> {
            let card = Plate::new(painter, at, self.raised())?;
            stand.visual().Children()?.InsertAtTop(card.visual())?;
            Ok(card)
        };
        let month = card(Shape { x: px(EDGE), y: 0.0, w: half, h: long, r: round })?;
        self.light_in(&month)?;
        let nothing = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: round };
        // (Stands out twice as much as the card it is on.)
        let (raised, day, todo) = (self.raised(), card(nothing)?, card(nothing)?.hidden()?);
        let chosen = Plate::new(painter, nothing, Color { A: raised.A.saturating_mul(2), ..raised })?.hidden()?;
        stand.visual().Children()?.InsertAtTop(chosen.visual())?;
        let write = Written::new(painter, &stand, px(BOX), self.screen.scale, self.raised())?;
        // (As high as the day's card can be: what doesn't show is cut.)
        let (x, y, w) = if halves { (px(EDGE) + half + px(BETWEEN), px(IN + TOP), self.px(OPEN) - 2.0 * px(EDGE) - half - px(BETWEEN)) } else { (px(EDGE), long + px(IN) + px(TOP), half) };
        let list = Rolls::new(painter, &stand, Shape { x: x + px(LIP), y: y + px(LIP), w: w - 2.0 * px(LIP), h: if halves { long - y } else { px(UNDER_IT) } - 2.0 * px(LIP), r: 0.0 })?;
        Ok(Box::new(Board { stand, halves, long, week, chosen, write, _month: month, day, todo, list, parts: Vec::new(), rows: Vec::new(), few: Vec::new(), of: None, near: Cell::new(None), rolled: 0.0, told: false }))
    }

    /// It says how it is, if that is what is open.
    pub(super) fn tell_agenda(&mut self, painter: &Painter, body: &mut Body) -> Result<()> {
        let Content::Agenda(board) = &mut body.content else { return Ok(()) };
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (soft, was) = (if self.flat() { 0.0 } else { 1.0 }, board.told);
        let mut told = Told { stand: &board.stand, old: std::mem::take(&mut board.parts), parts: Vec::new() };
        let (day, shown, items) = plan::with(|plan| (plan.day, plan.shown, plan.of(plan.day)));

        // The month, and the plate under the day that is chosen.
        let (x, inner) = (px(EDGE) + px(IN), self.half(board.halves) - 2.0 * px(IN));
        let first = month::six(shown.0, shown.1, month::First::Monday, day)[0][0].date;
        let names: [String; 7] = std::array::from_fn(|n| plan::named(month::date(month::days(first) + n as i64), w!("ddd")).trim_end_matches('.').to_string());
        let name = mail::begun(&plan::named(month::Date { year: shown.0, month: shown.1, day: 1 }, w!("MMMM yyyy")));
        self.month_of(&Days { today: plan::now().0, shown, name: &name, days: names.each_ref().map(|name| &name[..]), big: true }, (x, px(IN), inner), board.week, None, &mut told)?;
        let n = month::days(day) - month::days(first);
        if (0..42).contains(&n) {
            let cell = (inner / 7.0).floor();
            let side = (self.day_side((cell, board.week), true) + 2.0 * px(ROUND_IT)).min(board.week).min(cell);
            let (across, down) = ((n % 7) as f32, (n / 7) as f32);
            let at = Shape { x: x + cell * across + ((cell - side) / 2.0).round(), y: px(IN + MONTH + DAYS) + board.week * down + ((board.week - side) / 2.0).round(), w: side, h: side, r: px(13.0) * soft };
            if was && board.chosen.seen() > 0.0 { board.chosen.go(at)? } else { board.chosen.put(at)? }
        }
        board.chosen.fade(if (0..42).contains(&n) { 1.0 } else { 0.0 })?;

        // The box, and at its end what was understood and the bell.
        let at = Shape { x, y: board.long - px(IN) - px(BOX), w: inner, h: px(BOX), r: px(BOX / 2.0) * soft };
        let pale = self.glyph.tinted(PALE);
        let key = |dc: &Context, glyph: &Text, what: &str| home::sign(dc, glyph, scale, 0.0, px(2.0), what);
        told.show(home::Key::Plan(What::Plus), (at.x + px(2.0), at.y), (px(34.0), at.h), String::new(), &mut |dc, spots| {
            spots.push((key(dc, &pale, "\u{E710}")?, Spot::Plan(Does::Add)));
            Ok(())
        })?;
        let (read, bell) = plan::with(|plan| plan.read());
        let mut end = at.x + at.w - px(4.0);
        if let Some(on) = bell {
            end -= px(34.0);
            let sign = if on { self.glyph.tinted(self.accent(true)) } else { pale.clone() };
            told.show(Key::Plan(What::Bell(on)), (end, at.y), (px(34.0), at.h), String::new(), &mut |dc, spots| {
                // (Crossed out, one that is off.)
                spots.push((key(dc, &sign, if on { BELL } else { "\u{E7ED}" })?, Spot::Plan(Does::Bell)));
                Ok(())
            })?;
        }
        if read.day.is_some() || read.minute.is_some() {
            let word = plan::when(read.day, read.minute);
            let (w, h) = self.dim.measure(&word)?;
            let (wide, high) = (w.ceil() + px(20.0), px(24.0));
            end -= wide + px(if bell.is_some() { 2.0 } else { 6.0 });
            told.show(Key::Plan(What::Chip), (end, at.y + ((at.h - high) / 2.0).round()), (wide, high), word.clone(), &mut |dc, _| {
                fill(dc, Shape { x: 0.0, y: 0.0, w: wide, h: high, r: high / 2.0 * soft }, Color { A: 70, ..self.accent(false) })?;
                self.dim.tinted(WHITE).draw(dc, &word, px(10.0), ((high - h) / 2.0).round(), f32::MAX)
            })?;
        }
        let hint = crate::say("Dentist tomorrow 15:00", "Dentista mañana 15:00");
        plan::with(|plan| self.lay_field(&mut board.write, &plan.field, (at, px(36.0), at.x + at.w - end + px(8.0)), (true, true), hint))?;

        // The day that is chosen, and how much there is.
        let (x, top, wide) = (board.list.at.x - px(LIP), board.list.at.y - px(LIP) - px(TOP), board.list.at.w + 2.0 * px(LIP));
        let name = mail::begun(&plan::named(day, w!("dddd d")));
        let (nh, many) = (self.title.measure(&name)?.1, items.len());
        told.show(Key::Plan(What::Day(name.clone())), (x + px(LIP), top), (wide - px(LIP), px(NAME)), String::new(), &mut |dc, _| self.title.draw(dc, &name, 0.0, ((px(NAME) - nh) / 2.0).round(), wide - px(LIP)))?;
        let many = match many {
            0 => None,
            1 => Some(crate::say("1 thing", "1 cosa").to_string()),
            n => Some(crate::say(format!("{n} things"), format!("{n} cosas"))),
        };
        let near = plan::near(day).map_or_else(|| if many.is_none() || (day.year, day.month) != shown { mail::begun(&plan::named(day, w!("MMMM"))) } else { String::new() }, Into::into);
        let much = [Some(near).filter(|near| !near.is_empty()), many].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        told.show(Key::Plan(What::Much(much.clone())), (x + px(LIP), top + px(NAME)), (wide - px(LIP), px(MUCH)), String::new(), &mut |dc, _| self.dim.draw(dc, &much, 0.0, 0.0, wide - px(LIP)))?;
        let card_top = top + px(TOP);

        // What there is to do, at the foot: as much as leaves the day its room.
        let todo = plan::with(|plan| plan.todo.clone());
        let framed = |n: usize| if n == 0 { 0.0 } else { px(LEFT) + px(DO) * n as f32 + 2.0 * px(LIP) };
        let room = if board.halves { board.long - card_top - px(LEAST) - px(IN) } else { f32::MAX };
        let few = (0..=FEW.min(todo.len())).rev().find(|n| framed(*n) <= room).unwrap_or(0);
        board.few.retain(|id| todo.iter().any(|t| t.id == *id));
        for done in [false, true] {
            let more = todo.iter().filter(|t| t.done == done && !board.few.contains(&t.id)).map(|t| t.id).collect::<Vec<_>>();
            board.few.extend(more);
            board.few.truncate(few);
        }
        let high = if board.halves { board.long - card_top - if few > 0 { framed(few) + px(IN) } else { 0.0 } } else { px(UNDER_IT) };
        let card = Shape { x, y: card_top, w: wide, h: high, r: px(self.rounded()) * soft };
        let below = Shape { y: card_top + high + px(IN), h: framed(few), ..card };
        if was { board.day.go(card)? } else { board.day.put(card)? }
        if few > 0 {
            if was && board.todo.seen() > 0.0 { board.todo.go(below)? } else { board.todo.put(below)? }
            let left = todo.iter().filter(|t| !t.done).count();
            let word = if left == 0 { crate::say("All done", "Todo hecho").to_string() } else { crate::say(format!("{left} left"), format!("Faltan {left}")) };
            let (w, h) = self.dim.measure(&word)?;
            told.show(Key::Plan(What::Left(word.clone())), (x, below.y + px(LIP)), (wide, px(LEFT)), String::new(), &mut |dc, _| {
                let y = ((px(LEFT) - h) / 2.0).round();
                self.dim.draw(dc, crate::say("To do", "Tareas"), px(IN), y, f32::MAX)?;
                self.dim.draw(dc, &word, wide - px(IN) - w, y, f32::MAX)
            })?;
            let shown: Vec<&Thing> = board.few.iter().filter_map(|id| todo.iter().find(|t| t.id == *id)).collect();
            for (n, thing) in shown.into_iter().enumerate() {
                self.to_do(thing, (x + px(LIP), below.y + px(LIP) + px(LEFT) + px(DO) * n as f32), wide - 2.0 * px(LIP), &mut told)?;
            }
        }
        board.todo.fade(if few > 0 { 1.0 } else { 0.0 })?;
        let Told { old, parts, .. } = told;
        let way = home::turned(&old, shown, px(40.0));
        self.come(&parts, old, way, was)?;
        let mut spots = spots_of(&parts);
        spots.push((Shape { x: at.x + px(36.0), w: end - at.x - px(40.0), r: 0.0, ..at }, Spot::Plan(Does::Write)));

        // Its things, which roll in their card.
        let (inside, room) = (board.list.at.w, high - 2.0 * px(LIP));
        let another = board.of.replace(day) != Some(day);
        let mut told = Told { stand: &board.list.stand, old: std::mem::take(&mut board.rows), parts: Vec::new() };
        board.list.long = px(ROW) * items.len() as f32;
        board.list.view.cut((board.list.at.h - room).max(0.0), if was { 160 } else { 0 })?;
        let mut to = if another { 0.0 } else { board.list.roll.to() };
        if let Some(n) = plan::with(|plan| plan.fresh.take()).and_then(|id| items.iter().position(|t| !t.note && t.id == id)) {
            let y = px(ROW) * n as f32;
            to = to.min(y).max(y + px(ROW) - room);
        }
        let to = rolled(to, 0.0, board.list.long, room);
        if was { board.list.roll.go(to)? } else { board.list.roll.put(to)? }
        board.list.view.fades(&board.list.roll, board.list.long, room, px(super::SOFT))?;
        for (n, item) in items.iter().enumerate() {
            let at = Shape { x: 0.0, y: px(ROW) * n as f32, w: inside, h: px(ROW), r: px((self.rounded() - LIP).max(0.0)) * soft };
            if board.list.near(at.y, at.h) {
                self.lay_thing(item, at, &mut told)?;
            }
        }
        if items.is_empty() {
            let word = crate::say("Nothing this day", "Nada este día");
            told.show(Key::Plan(What::None), (0.0, 0.0), (inside, room), String::new(), &mut |dc, _| {
                let sign = self.title.measure("0")?.1 + px(14.0);
                let ((w, h), (gw, gh)) = (self.dim.measure(word)?, self.glyph.measure("\u{E787}")?);
                let y = ((room - sign - h) / 2.0).round();
                pale.draw(dc, "\u{E787}", ((inside - gw) / 2.0).round(), y + ((sign - gh) / 2.0).round(), f32::MAX)?;
                self.dim.draw(dc, word, ((inside - w) / 2.0).round(), y + sign, inside)
            })?;
        }
        let Told { old, parts: rows, .. } = told;
        self.come(&rows, old, 0.0, was)?;
        spots.extend(spots_of(&rows).into_iter().filter_map(|(at, spot)| board.list.shows(at, room).map(|at| (at, spot))));
        (board.parts, board.rows, board.told) = (parts, rows, true);
        (body.spots, body.long) = (spots, if board.halves { board.long } else if few > 0 { below.y + below.h } else { card.y + card.h });
        _ = painter;
        Ok(())
    }

    /// Those go to their places and the new ones come in, or are there from the first; and those that are no more go.
    fn come(&mut self, parts: &[home::Part], old: Vec<home::Part>, way: f32, shows: bool) -> Result<()> {
        if shows {
            home::comes(parts, &old, 0.0, (Swing::alone(), 0.0, way), |v| self.px(v))?;
        } else {
            parts.iter().try_for_each(|p| p.piece.put(p.x, -p.y))?;
        }
        // (A cross is seen only under the pointer.)
        parts.iter().filter(|p| p.new && matches!(p.key, Key::Tools(_))).try_for_each(|p| p.piece.surface.visual().SetOpacity(0.0))?;
        for p in old {
            home::goes(&p, false, false, way, |v| self.px(v))?;
            self.bin(p);
        }
        Ok(())
    }

    /// One of the things of the day: its tick, what it says, and at its end its bell and its time, or its cross.
    fn lay_thing(&self, item: &Item, at: Shape, told: &mut Told) -> Result<()> {
        let (px, mark) = (|v: f32| self.px(v), &self.quick.style.mark);
        let time = item.minute.map(plan::time).unwrap_or_default();
        let ((w, h), (bw, bh)) = (self.dim.measure(&time)?, mark.measure(BELL)?);
        let rings = item.remind && !item.done;
        let bell = if rings { bw.ceil() + if time.is_empty() { 0.0 } else { px(6.0) } } else { 0.0 };
        // (There is always room for its cross.)
        let wide = (if time.is_empty() { 0.0 } else { w.ceil() } + bell + px(12.0)).max(px(36.0));
        let does = if item.note { Does::Note(item.id) } else { Does::Done(item.id) };
        told.show(Key::Plan(What::Row(item.id, item.note, item.done)), (at.x, at.y), (at.w, at.h), format!("{}\n{wide}", item.text), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, ..at }, Spot::Plan(does)));
            let room = at.w - px(36.0) - wide - px(8.0);
            if !item.note {
                return self.ticked(dc, (&item.text, item.done), at.h, room);
            }
            home::sign(dc, &self.glyph.tinted(self.accent(true)), self.screen.scale, 0.0, ((at.h - px(32.0)) / 2.0).round(), "\u{E70B}")?;
            self.face.draw(dc, &item.text, px(36.0), ((at.h - self.face.measure(&item.text)?.1) / 2.0).round(), room)
        })?;
        told.show(Key::Plan(What::When(item.id, item.note)), (at.w - wide, at.y), (wide, at.h), format!("{time} {rings}"), &mut |dc, _| {
            let (end, mid) = (wide - px(12.0), |h: f32| ((at.h - h) / 2.0).round());
            if !time.is_empty() {
                self.dim.draw(dc, &time, end - w, mid(h), f32::MAX)?;
            }
            if rings { mark.draw(dc, BELL, end - if time.is_empty() { 0.0 } else { w.ceil() } - bell, mid(bh), f32::MAX) } else { Ok(()) }
        })?;
        if item.note {
            return Ok(());
        }
        let y = ((at.h - px(32.0)) / 2.0).round();
        told.show(Key::Tools(item.id), (at.w - px(34.0) - px(2.0), at.y + y), (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
            spots.push((home::sign(dc, &self.glyph.tinted(self.dim.colour()), self.screen.scale, 0.0, 0.0, CROSS)?, Spot::Plan(Does::Drop(item.id))));
            Ok(())
        })
    }

    // ---- What is done to it

    /// It is told again, if it shows.
    pub fn plan_again(&mut self, painter: &Painter) -> Result<()> {
        if self.planning() { self.notes_again(painter) } else { Ok(()) }
    }

    /// A click on something of it, or on a day of any month. True: a subview is to open for it.
    pub fn plan_does(&mut self, does: Does) -> bool {
        if let Does::Note(id) = does {
            desk::with(|desk| desk.does(desk::Does::Open(id)));
            self.quick_view(Tile::Notes);
            return true;
        }
        let opens = !self.planning();
        if opens {
            self.quick_view(Tile::Agenda);
        }
        plan::with(|plan| plan.does(does));
        opens
    }

    /// Whether that point is on what is written.
    pub(super) fn on_box(&self, (x, y): (f32, f32)) -> bool {
        self.planning() && matches!(self.hit(x, y), Some(Hit::Quick(Spot::Plan(Does::Write), _)))
    }

    /// The button went down on what is written, so far across the screen.
    pub(super) fn box_pressed(&mut self, painter: &Painter, x: f32) -> Result<()> {
        let (x, _) = self.notes_at((x, 0.0));
        if let Some(Body { content: Content::Agenda(board), .. }) = &self.quick.body {
            let line = board.write.at().x + self.px(36.0);
            plan::with(|plan| plan.field.point(letter(&self.face, &plan.field, x - line).unwrap_or(0), held(SHIFT)));
        }
        self.notes_again(painter)
    }

    /// The arrows are the caret's while something is written, and the chosen day's while nothing is.
    pub(super) fn plan_pressed(&mut self, painter: &Painter, key: usize, words: bool, keeps: bool) -> Result<()> {
        plan::with(|plan| {
            let way = match key {
                0x23 => Way::End,
                0x24 => Way::Home,
                0x25 => Way::Left,
                0x27 => Way::Right,
                _ => Way::End,
            };
            match key {
                0x23..=0x25 | 0x27 if !plan.field.text().is_empty() => _ = plan.field.go(way, words, keeps),
                0x2E => {
                    plan.field.delete(words);
                    plan.wrote();
                }
                0x24 => plan.does(Does::Today),
                0x25 => plan.step(-1),
                0x27 => plan.step(1),
                0x26 if plan.field.text().is_empty() => plan.step(-7),
                0x28 if plan.field.text().is_empty() => plan.step(7),
                _ => {}
            }
        });
        self.notes_again(painter)
    }

    pub(super) fn plan_typed(&mut self, painter: &Painter, unit: u16) -> Result<()> {
        plan::with(|plan| {
            match unit {
                0x0D => plan.does(Does::Add),
                // Ctrl+V, Ctrl+C and Ctrl+X.
                0x16 => pad::paste(LONG, "Pasted from nobody's clipboard"),
                0x03 | 0x18 => {
                    let picked = plan.field.picked().to_string();
                    if !picked.is_empty() {
                        pad::copy(picked);
                        if unit == 0x18 {
                            plan.field.cut();
                        }
                    }
                }
                _ => _ = plan.field.typed(unit),
            }
            plan.wrote();
        });
        self.notes_again(painter)
    }

    pub(super) fn plan_said(&mut self, painter: &Painter, said: &pad::Said) -> Result<()> {
        if let pad::Said::Pasted(text) = said {
            plan::with(|plan| plan.field.paste(text));
        }
        self.notes_again(painter)
    }

    /// The wheel turned over it: the day's things roll, or the month turns. False: neither, and all of it may.
    pub(super) fn plan_rolls(&mut self, painter: &Painter, at: (f32, f32), notches: f32) -> Result<bool> {
        let ((x, y), by) = (self.notes_at(at), -notches * self.px(NOTCH));
        let Some(Body { content: Content::Agenda(board), roll, .. }) = &mut self.quick.body else { return Ok(false) };
        let (y, list, card) = (y + roll.to(), &board.list, board.day.to());
        let room = card.h - 2.0 * (card.y - list.at.y).abs();
        if x >= card.x && y >= card.y && y < card.y + card.h && list.long > room {
            list.roll.go(rolled(list.roll.to(), by, list.long, room))?;
        } else if board.halves && x < card.x {
            board.rolled += notches;
            if board.rolled.abs() >= 1.0 {
                let does = if std::mem::take(&mut board.rolled) < 0.0 { Does::Later } else { Does::Earlier };
                plan::with(|plan| plan.does(does));
            }
        } else {
            return Ok(false);
        }
        self.notes_again(painter)?;
        // (Another thing is under the pointer, which hasn't moved.)
        self.quick.point(None)?;
        self.point(Some(at))?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{chosen, open, tell};
    use super::*;
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::month::Date;
    use lumbak_core::settings::{Look, Settings};
    use lumbak_core::todo::Todo;

    fn after(days: i64) -> Date {
        month::date(month::days(plan::now().0) + days)
    }

    /// Some made-up things: a day with many, tomorrow; and one of them a note's.
    fn made_up() {
        crate::lang::choose(lumbak_core::settings::Language::En);
        desk::begin(None);
        plan::begin(None);
        desk::with(|desk| {
            let id = desk.notes.add(lumbak_core::notes::FIRST, 1).unwrap();
            desk.notes.write(id, "Trip to the coast\nPack", 1);
            desk.notes.remind(id, Some(desk::now() + 24 * 3600));
        });
        plan::with(|plan| {
            let lines = ["Dentist tomorrow 9:30", "Pick up the parcel tomorrow", "Dinner with Maya at the new place by the harbour, if they still have a table tomorrow 20:00", "Call the bank tomorrow 12:15", "Water the plants tomorrow"];
            for line in lines {
                plan.field.paste(line);
                plan.does(Does::Add);
            }
            for days in [-9, -2, 0, 4, 4, 11, 19] {
                plan.does(Does::Day(after(days)));
                plan.field.paste("Gym");
                plan.does(Does::Add);
            }
            let first = plan.of(after(1))[0].id;
            plan.does(Does::Done(first));
            plan.does(Does::Today);
            let mut todo = Todo::default();
            ["Renew the passport", "Buy a lamp", "Read the contract", "Fix the bike", "Order coffee"].iter().for_each(|text| _ = todo.add(text));
            todo.turn(todo.things[1].id);
            plan.todo = todo.things;
        });
    }

    fn opened(look: Look, position: Edge, scale: f32, size: (i32, i32)) -> Result<Seen> {
        let mut t = open(chosen(look, position), scale, size)?;
        t.painter.recolour(crate::accent::follow(lumbak_core::accent::Accent::Own, true))?;
        made_up();
        t.bar.quick_view(Tile::Agenda);
        tell(&mut t, 0)?;
        t.bar.quick_is_sound("the calendar");
        assert!(t.bar.noting() && t.bar.planning());
        Ok(t)
    }

    fn does(t: &mut Seen, does: Does) -> Result<()> {
        assert!(t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Plan(does)), "no {does:?}");
        assert!(!t.bar.plan_does(does));
        t.bar.plan_again(&t.painter)?;
        t.bar.quick_is_sound(&format!("{does:?}"));
        Ok(())
    }

    fn typed(t: &mut Seen, text: &str) -> Result<()> {
        text.encode_utf16().try_for_each(|unit| t.bar.notes_typed(&t.painter, unit))
    }

    fn says(day: Date) -> Vec<String> {
        plan::with(|plan| plan.of(day).into_iter().map(|t| t.text).collect())
    }

    #[test]
    fn two_halves_where_there_is_room_and_one_over_the_other_where_there_is_not() -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.5), (Edge::Left, 1.0)] {
                let mut t = opened(look, position, scale, (1600, 1000))?;
                let name = format!("agenda-{look:?}-{position:?}-{}", scale * 100.0);
                let halves = position != Edge::Left;
                assert_eq!(t.bar.quick.size.0, t.bar.px(if halves { OPEN } else { WIDE }));
                looked_at(&t, &format!("{name}-today"))?;
                let high = t.bar.quick.size.1;
                // Tomorrow, which is busy; one with nothing; and while something is written.
                t.bar.plan_pressed(&t.painter, 0x27, false, false)?;
                looked_at(&t, &format!("{name}-busy"))?;
                typed(&mut t, "Dentist friday 20:00")?;
                looked_at(&t, &format!("{name}-written"))?;
                plan::with(|plan| plan.field.clear());
                t.bar.plan_pressed(&t.painter, 0x27, false, false)?;
                looked_at(&t, &format!("{name}-empty"))?;
                assert_eq!(t.bar.quick.size.1, high, "the panel stays as high whatever the day");
            }
        }
        Ok(())
    }

    #[test]
    fn in_a_low_screen_in_a_flat_look_and_with_the_clock() -> Result<()> {
        for (name, look, size) in [("low", Look::Islands, (1366, 440)), ("flat", Look::Windows10, (1366, 768)), ("joined", Look::Islands, (1366, 768))] {
            made_up();
            let mut t = open(Settings { clock_in_status: name == "joined", calendar_on_clock: true, ..chosen(look, Edge::Bottom) }, 1.0, size)?;
            t.bar.quick_view(Tile::Agenda);
            plan::with(|plan| plan.step(1));
            tell(&mut t, 0)?;
            t.bar.quick_is_sound(name);
            looked_at(&t, &format!("agenda-{name}"))?;
        }
        Ok(())
    }

    #[test]
    fn a_thing_is_written_done_and_removed() -> Result<()> {
        let mut t = opened(Look::Islands, Edge::Bottom, 1.0, (1600, 1000))?;
        typed(&mut t, "Haircut tomorrow 10:00")?;
        assert!(plan::with(|plan| plan.read().1) == Some(true));
        does(&mut t, Does::Bell)?;
        looked_at(&t, "agenda-quiet")?;
        // While there is something in the box, the arrows are its caret's.
        t.bar.plan_pressed(&t.painter, 0x24, false, false)?;
        assert!(plan::with(|plan| plan.field.caret() == 0 && plan.day == after(0)));
        typed(&mut t, "\r")?;
        assert!(plan::with(|plan| plan.day == after(1) && plan.field.text().is_empty()));
        let id = plan::with(|plan| plan.of(after(1)).iter().find(|t| t.text == "Haircut").map(|t| (t.id, t.remind))).unwrap();
        assert!(!id.1);
        does(&mut t, Does::Done(id.0))?;
        // Its cross is where its time was, only under the pointer.
        t.bar.quick.point(Some(Spot::Plan(Does::Done(id.0))))?;
        looked_at(&t, "agenda-cross")?;
        does(&mut t, Does::Drop(id.0))?;
        assert!(!says(after(1)).contains(&"Haircut".to_string()));
        // With nothing in the box the arrows go from day to day, and to today.
        t.bar.plan_pressed(&t.painter, 0x28, false, false)?;
        assert!(plan::with(|plan| plan.day == after(8)));
        t.bar.plan_pressed(&t.painter, 0x24, false, false)?;
        assert!(plan::with(|plan| plan.day == after(0)));
        // Another month, whose days are others; Esc leaves the subview.
        does(&mut t, Does::Later)?;
        looked_at(&t, "agenda-later")?;
        assert!(!t.bar.notes_back(&t.painter)?);
        Ok(())
    }

    /// One that was done stays where it was clicked, and the panel as it is.
    #[test]
    fn what_there_is_to_do_stays_in_its_place() -> Result<()> {
        let mut t = opened(Look::Islands, Edge::Bottom, 1.0, (1600, 1000))?;
        let place = |t: &Seen| t.bar.quick.spots.iter().filter_map(|(at, spot)| if let Spot::Did(id) = spot { Some((*id, at.y)) } else { None }).collect::<Vec<_>>();
        let was = place(&t);
        assert_eq!(was.len(), FEW);
        plan::with(|plan| plan.todo.iter_mut().filter(|t| t.id == was[0].0).for_each(|t| t.done = true));
        t.bar.plan_again(&t.painter)?;
        assert_eq!(place(&t), was);
        assert!(matches!(t.bar.meant(Hit::Quick(Spot::Did(was[0].0), 0.0)), Hit::Home(Spot::Did(_))));
        Ok(())
    }

    /// From a day of any month, with its tile nowhere; and from a note's reminder, the note.
    #[test]
    fn a_day_of_any_month_opens_it() -> Result<()> {
        let mut t = open(chosen(Look::Islands, Edge::Bottom), 1.0, (1600, 1000))?;
        made_up();
        assert!(!t.bar.chosen.quick_small.contains(&Tile::Agenda) && t.bar.plan_does(Does::Day(after(1))));
        tell(&mut t, 0)?;
        assert!(t.bar.planning() && plan::with(|plan| plan.day == after(1)));
        let note = plan::with(|plan| plan.of(after(1)).iter().find(|t| t.note).map(|t| t.id)).unwrap();
        assert!(t.bar.plan_does(Does::Note(note)));
        tell(&mut t, 0)?;
        assert!(!t.bar.planning() && desk::with(|desk| desk.open == note));
        // The next time it opens on today.
        t.bar.quick_view(Tile::Agenda);
        assert!(plan::with(|plan| plan.day == after(0)));
        Ok(())
    }
}
