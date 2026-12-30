//! The calendar: the month with the box to write a thing in, and beside it the day that is chosen, with what there is of it (`daily.rs`) and, at
//! its foot, what there is to do. Where there is no room for the two halves, one goes under the other. What there is, and what a click
//! does, is `crate::plan`'s; what a line says of when, `lumbak_core::agenda`'s; and the month is `Bar::month_of`'s, as every other.
//!
//! It is as high whatever the month, the day and what is on it: nothing goes from under the pointer.
use super::daily::{BOX, NAME, ROUND_IT, Things, What, named};
use super::notes::{Rolls, SHIFT, Written, held};
use super::*;
use crate::bar::main_pill::home::{self, DAYS, DO, Days, Key, MONTH, Told, spots_of};
use crate::bar::start::letter;
use crate::feeds::plan::{self, Does};
use crate::{desk, pad};
use lumbak_core::agenda::LONG;
use lumbak_core::field::Way;
use lumbak_core::month;
use lumbak_core::todo::Thing;
use windows::core::w;

/// How wide the panel is with both halves; and the first of them, and between the two.
pub(in crate::bar::quick) const OPEN: f32 = 780.0;
const HALF: f32 = 400.0;
const BETWEEN: f32 = 20.0;
/// In the month's card: from its sides to what it has, a week at the most and at the least, and from the last to the box, and that.
const IN: f32 = 14.0;
const WEEKS: (f32, f32) = (44.0, 26.0);
const OVER_BOX: f32 = 10.0;
/// The day: how much there is on it, under its name, and from its top to its card. The least its card has beside the
/// things to do, and all of it where it is under the month.
const MUCH: f32 = 20.0;
const TOP: f32 = 56.0;
const LEAST: f32 = 128.0;
const UNDER_IT: f32 = 172.0;
/// What there is to do: what is said over it, and the most of it there is.
const LEFT: f32 = 32.0;
const FEW: usize = 3;
pub struct Board {
    pub(super) stand: Stand,
    halves: bool,
    long: f32,
    week: f32,
    /// Under the chosen day.
    chosen: Plate,
    write: Written,
    _month: Plate,
    things: Things,
    todo: Plate,
    parts: Vec<home::Part>,
    /// The things to do that show, by their ids: one that is done stays where it was.
    few: Vec<u32>,
    /// Part of a notch of the wheel.
    rolled: f32,
    told: bool,
}

impl Board {
    /// The pointer is on that.
    pub fn near(&self, spot: Option<Spot>) -> Result<()> {
        self.things.near(spot)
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

    /// What is typed is the calendar's: there, or in a panel that shows a day.
    pub(super) fn planned(&self) -> bool {
        self.planning() || self.daily()
    }

    /// The month's card is so wide.
    fn half(&self, halves: bool) -> f32 {
        if halves { self.px(HALF) } else { self.px(WIDE) - 2.0 * self.px(EDGE) }
    }

    /// What it is laid on, in the room there is.
    pub(super) fn agenda_board(&self, painter: &Painter) -> Result<Box<Board>> {
        let (px, halves, soft) = (|v: f32| self.px(v), self.halves(), self.soft());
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
        let things = Things::new(day, list, px((self.rounded() - LIP).max(0.0)) * soft);
        Ok(Box::new(Board { stand, halves, long, week, chosen, write, _month: month, things, todo, parts: Vec::new(), few: Vec::new(), rolled: 0.0, told: false }))
    }

    /// It says how it is, if that is what is open.
    pub(super) fn tell_agenda(&mut self, painter: &Painter, body: &mut Body) -> Result<()> {
        let Content::Agenda(board) = &mut body.content else { return Ok(()) };
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (soft, was) = (self.soft(), board.told);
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
        let writes = self.lay_box(&mut board.write, at, &mut told)?;

        // The day that is chosen, and how much there is.
        let (x, top, wide) = (board.things.list.at.x - px(LIP), board.things.list.at.y - px(LIP) - px(TOP), board.things.list.at.w + 2.0 * px(LIP));
        let (name, much) = named(day, items.len(), shown);
        let nh = self.title.measure(&name)?.1;
        told.show(Key::Plan(What::Day(name.clone())), (x + px(LIP), top), (wide - px(LIP), px(NAME)), String::new(), &mut |dc, _| self.title.draw(dc, &name, 0.0, ((px(NAME) - nh) / 2.0).round(), wide - px(LIP)))?;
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
        spots.push(writes);
        spots.extend(self.lay_things(&mut board.things, (day, &items), card, was)?);
        (board.parts, board.told) = (parts, true);
        (body.spots, body.long) = (spots, if board.halves { board.long } else if few > 0 { below.y + below.h } else { card.y + card.h });
        _ = painter;
        Ok(())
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
        if self.day_does(does) {
            return false;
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
        matches!(self.hit(x, y), Some(Hit::Quick(Spot::Plan(Does::Write), _) | Hit::Home(Spot::Plan(Does::Write))))
    }

    /// The button went down on what is written, so far across the screen.
    pub(super) fn box_pressed(&mut self, painter: &Painter, x: f32) -> Result<()> {
        let along = self.day_across(x).or_else(|| match &self.quick.body {
            Some(Body { content: Content::Agenda(board), .. }) => Some(self.notes_at((x, 0.0)).0 - board.write.at().x - self.px(36.0)),
            _ => None,
        });
        if let Some(along) = along {
            plan::with(|plan| plan.field.point(letter(&self.face, &plan.field, along).unwrap_or(0), held(SHIFT)));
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
        let (y, list, card) = (y + roll.to(), &board.things.list, board.things.card.to());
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
mod tests;
