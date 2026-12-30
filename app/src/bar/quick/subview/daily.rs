//! One day of the calendar: the box to write a thing in, and what there is of it, with its ticks, times and crosses. The calendar of the quick
//! settings has it beside its month (`agenda.rs`); and in the panel with a month, the main pill's or the clock's, it takes the place of
//! what is over that ([`Daily`]): the month stays where it is, and so does what opened it, which puts it away.
use super::notes::{Rolls, Written};
use super::*;
use crate::bar::main_pill::home::{self, DAYS, Key, MONTH, Part, Spots, Told, spots_of};
use crate::feeds::plan::{self, Does, Item};
use lumbak_core::month::{self, Date};
use std::cell::Cell;
use windows::core::w;

pub(super) const BOX: f32 = 36.0;
/// One of its things.
const ROW: f32 = 36.0;
/// How much the chosen day's plate is past the box of today, which is over it.
pub(super) const ROUND_IT: f32 = 3.0;
pub(super) const NAME: f32 = 30.0;
const BELL: &str = "\u{EA8F}";
const CROSS: &str = "\u{E711}";
/// In a panel: from its top to the day's name, from that to its things, from those to the box, and under it.
const AIR: [f32; 4] = [14.0, 8.0, 8.0, 14.0];
/// The least it is given of one; and where the panel's middle is what stays, for it not to grow if it has that much already.
const LEAST: (f32, f32) = (236.0, 132.0);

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

/// What there is on the day, which rolls in its card.
pub(super) struct Things {
    pub card: Plate,
    pub list: Rolls,
    rows: Vec<Part>,
    /// How round one of them is.
    round: f32,
    /// The day they are of.
    of: Option<Date>,
    /// The one the pointer is on.
    near: Cell<Option<u32>>,
}

impl Things {
    pub fn new(card: Plate, list: Rolls, round: f32) -> Things {
        Things { card, list, rows: Vec::new(), round, of: None, near: Cell::new(None) }
    }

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

/// The day in a panel, on the one piece that has it there (`Key::Daily`).
pub(in crate::bar) struct Daily {
    stand: Stand,
    write: Written,
    things: Things,
    parts: Vec<Part>,
    told: bool,
}

impl Daily {
    pub fn near(&self, spot: Option<Spot>) -> Result<()> {
        self.things.near(spot)
    }
}

/// How the day is in a panel: how high its place is, and whether that is under the month and not over it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::bar) struct Place {
    pub panel: Panel,
    pub high: f32,
    pub under: bool,
    /// Beside a bar at a side, how much higher the panel is for it, and how much of that goes up: the month stays where it is.
    pub grown: (f32, f32),
}

/// Where the panel that is open would have it, and where it has it.
#[derive(Default)]
pub(in crate::bar) struct Days {
    pub can: Option<Place>,
    pub open: Option<Place>,
    /// The month it was told with and the day it says; and the month it is to have, for that day is of another now.
    shown: (i32, u8),
    day: Option<Date>,
    turns: Option<(i32, u8)>,
    /// What shows it is a cross now.
    turned: bool,
}

/// The day by its name, and how much there is on it, with the month `shown`.
pub(super) fn named(day: Date, many: usize, shown: (i32, u8)) -> (String, String) {
    let many = match many {
        0 => None,
        1 => Some(crate::say("1 thing", "1 cosa").to_string()),
        n => Some(crate::say(format!("{n} things"), format!("{n} cosas"))),
    };
    let near = plan::near(day).map_or_else(|| if many.is_none() || (day.year, day.month) != shown { mail::begun(&plan::named(day, w!("MMMM"))) } else { String::new() }, Into::into);
    (mail::begun(&plan::named(day, w!("dddd d"))), [Some(near).filter(|near| !near.is_empty()), many].into_iter().flatten().collect::<Vec<_>>().join(" · "))
}

impl Bar {
    /// The box, there: what is written, and at its end what was understood of when and the bell. Where a click writes.
    pub(super) fn lay_box(&self, write: &mut Written, at: Shape, told: &mut Told) -> Result<(Shape, Spot)> {
        let (scale, soft) = (self.screen.scale, self.soft());
        let px = move |v: f32| (v * scale).round();
        let pale = self.glyph.tinted(PALE);
        let key = |dc: &Context, glyph: &Text, what: &str| home::sign(dc, glyph, scale, 0.0, px(2.0), what);
        told.show(Key::Plan(What::Plus), (at.x + px(2.0), at.y), (px(34.0), at.h), String::new(), &mut |dc, spots| {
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
        plan::with(|plan| self.lay_field(write, &plan.field, (at, px(36.0), at.x + at.w - end + px(8.0)), (true, true), hint))?;
        Ok((Shape { x: at.x + px(36.0), w: end - at.x - px(40.0), r: 0.0, ..at }, Spot::Plan(Does::Write)))
    }

    /// What there is on that day, in that card; `was`: it shows already.
    pub(super) fn lay_things(&mut self, things: &mut Things, (day, items): (Date, &[Item]), card: Shape, was: bool) -> Result<Spots> {
        let px = |v: f32| self.px(v);
        if was { things.card.go(card)? } else { things.card.put(card)? }
        let (inside, room) = (things.list.at.w, card.h - 2.0 * px(LIP));
        let another = things.of.replace(day) != Some(day);
        let mut told = Told { stand: &things.list.stand, old: std::mem::take(&mut things.rows), parts: Vec::new() };
        things.list.long = px(ROW) * items.len() as f32;
        things.list.view.cut((things.list.at.h - room).max(0.0), if was { 160 } else { 0 })?;
        let mut to = if another { 0.0 } else { things.list.roll.to() };
        if let Some(n) = plan::with(|plan| plan.fresh.take()).and_then(|id| items.iter().position(|t| !t.note && t.id == id)) {
            let y = px(ROW) * n as f32;
            to = to.min(y).max(y + px(ROW) - room);
        }
        let to = rolled(to, 0.0, things.list.long, room);
        if was { things.list.roll.go(to)? } else { things.list.roll.put(to)? }
        things.list.view.fades(&things.list.roll, things.list.long, room, px(SOFT))?;
        for (n, item) in items.iter().enumerate() {
            let at = Shape { x: 0.0, y: px(ROW) * n as f32, w: inside, h: px(ROW), r: things.round };
            if things.list.near(at.y, at.h) {
                self.lay_thing(item, at, &mut told)?;
            }
        }
        if items.is_empty() {
            let word = crate::say("Nothing this day", "Nada este día");
            told.show(Key::Plan(What::None), (0.0, 0.0), (inside, room), format!("{room}"), &mut |dc, _| {
                let sign = self.title.measure("0")?.1 + px(14.0);
                let ((w, h), (gw, gh)) = (self.dim.measure(word)?, self.glyph.measure("\u{E787}")?);
                // (With no room for its sign over it, the word alone.)
                let sign = if sign + h > room { 0.0 } else { sign };
                let y = ((room - sign - h) / 2.0).round();
                if sign > 0.0 {
                    self.glyph.tinted(PALE).draw(dc, "\u{E787}", ((inside - gw) / 2.0).round(), y + ((sign - gh) / 2.0).round(), f32::MAX)?;
                }
                self.dim.draw(dc, word, ((inside - w) / 2.0).round(), y + sign, inside)
            })?;
        }
        let Told { old, parts: rows, .. } = told;
        self.come(&rows, old, 0.0, was)?;
        let spots = spots_of(&rows).into_iter().filter_map(|(at, spot)| things.list.shows(at, room).map(|at| (at, spot))).collect();
        things.rows = rows;
        Ok(spots)
    }

    /// Those go to their places and the new ones come in, or are there from the first; and those that are no more go.
    pub(super) fn come(&mut self, parts: &[Part], old: Vec<Part>, way: f32, shows: bool) -> Result<()> {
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
        let (px, mark) = (|v: f32| self.px(v), self.quick.style.mark.tinted(self.dim.colour()));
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

    // ---- In a panel with a month

    /// Whether the day is what a panel shows with its month.
    pub(in crate::bar) fn daily(&self) -> bool {
        self.days.open.is_some_and(|place| self.open == Some(place.panel))
    }

    /// Where the day goes in that panel, whose month starts `y` px from its top, with `foot` px from that down: over it, in the place of all
    /// there is, or under it in one that hangs and has little there. None: there is no room.
    pub(in crate::bar) fn day_place(&self, panel: Panel, y: f32, foot: f32) -> Option<Place> {
        let (most, stands) = (if panel == Panel::Home { self.home_tall() } else { self.tallest() }, self.stands());
        let least = self.px(if panel == Panel::Home && stands { LEAST.1 } else { LEAST.0 });
        // (Beside a bar at a side it grows to where there is more room.)
        let had = self.stretched(panel).0;
        let (up, room) = if stands { self.growth(panel, (self.px(home::WIDE), y + foot - had)) } else { (!self.screen.hangs(), most) };
        let under = !up && y < least;
        let high = if under { least } else { y.max(least) };
        let more = if under { high } else { high - y };
        let grown = if stands { (more, if under { 0.0 } else { more }) } else { (0.0, 0.0) };
        (y + foot + more <= most && (!stands || had + more <= room)).then_some(Place { panel, high, under, grown })
    }

    /// The panel is being told, and shows the day there (none: it doesn't). One that opens begins without it.
    pub(in crate::bar) fn day_in(&mut self, panel: Panel) -> Option<Place> {
        self.days.can = None;
        if self.open != Some(panel) {
            self.days.open = None;
        }
        self.days.open.filter(|place| place.panel == panel)
    }

    /// The month of that panel has just been told, `y` px from its top: beside its arrows, what shows the day and puts it away; and with the
    /// day, the plate on the one that is chosen, and its place. `foot`: from the month to the panel's end. `under`: its name is under its days. Where the day
    /// is, or would be (`day_is`).
    pub(in crate::bar) fn day_beside(&self, panel: Panel, home: &home::Home, (edge, y, inner): (f32, f32, f32), foot: f32, under: bool, told: &mut Told) -> Result<Option<Place>> {
        let (open, tall) = (self.days.open, self.month_high());
        let can = open.or_else(|| self.day_place(panel, y, tall + foot));
        if can.is_none() {
            return Ok(None);
        }
        let (scale, week) = (self.screen.scale, self.px(home::WEEK));
        let px = move |v: f32| (v * scale).round();
        let top = y + if under { px(DAYS) + week * 6.0 } else { 0.0 };
        told.show(Key::Unfold, (edge + inner - px(110.0), top - px(2.0)), (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
            spots.push((home::sign(dc, &self.glyph, scale, 0.0, 0.0, "\u{E710}")?, Spot::Daily));
            Ok(())
        })?;
        let Some(place) = open else { return Ok(can) };
        let day = plan::with(|plan| plan.day);
        let weeks = month::grid(home.shown.0, home.shown.1, month::First::Monday, home.today);
        let n = month::days(day) - month::days(weeks[0][0].date);
        if (0..7 * weeks.len() as i64).contains(&n) {
            let cell = (inner / 7.0).floor();
            let side = (self.day_side((cell, week), false) + 2.0 * px(ROUND_IT)).min(week).min(cell);
            let (across, down) = ((n % 7) as f32, (n / 7) as f32);
            let first = y + px(DAYS) + if under { 0.0 } else { px(MONTH) };
            let at = (edge + cell * across + ((cell - side) / 2.0).round(), first + week * down + ((week - side) / 2.0).round());
            told.show(Key::Chosen, at, (side, side), String::new(), &mut |dc, _| {
                fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: px(13.0) * self.soft() }, Color { A: 2 * home::RAISED.A, ..WHITE })
            })?;
        }
        // (It shows nothing itself: the day stands on it.)
        told.show(Key::Daily, (0.0, if place.under { y + tall } else { 0.0 }), (1.0, 1.0), String::new(), &mut |_, _| Ok(()))?;
        Ok(can)
    }

    /// The panel has been told so.
    pub(in crate::bar) fn day_is(&mut self, can: Option<Place>, home: &home::Home) {
        (self.days.can, self.days.shown) = (can, home.shown);
    }

    /// The day in those parts of the panel, if it is there, is told; and what shows it says what it does now: it turns to a cross.
    pub(in crate::bar) fn day_told(&mut self, painter: &Painter, parts: &mut [Part]) -> Result<()> {
        if let Some(key) = parts.iter().find(|p| p.key == Key::Unfold) {
            let was = self.days.turned && !key.new;
            self.days.turned = self.days.open.is_some();
            if was != self.days.turned {
                key.piece.surface.turn(if self.days.turned { 45.0 } else { 0.0 })?;
            }
        }
        let (Some(place), Some(part)) = (self.days.open, parts.iter_mut().find(|p| p.key == Key::Daily)) else { return Ok(()) };
        let mut daily = match part.daily.take() {
            Some(daily) => daily,
            None => {
                let daily = self.day_on(painter, place)?;
                part.piece.surface.visual().Children()?.InsertAtTop(daily.stand.visual())?;
                Box::new(daily)
            }
        };
        let spots = self.lay_day(&mut daily, place);
        part.daily = Some(daily);
        part.spots = spots?;
        Ok(())
    }

    /// Its things' card in such a place, and its box, from the top of that.
    fn day_shapes(&self, place: Place) -> [Shape; 2] {
        let (px, (wide, edge), soft) = (|v: f32| self.px(v), self.home_wide(), self.soft());
        let line = Shape { x: edge, y: place.high - px(AIR[3]) - px(BOX), w: wide - 2.0 * edge, h: px(BOX), r: px(BOX / 2.0) * soft };
        let top = px(AIR[0]) + px(NAME) + px(AIR[1]);
        [Shape { y: top, h: line.y - px(AIR[2]) - top, r: self.card_round(), ..line }, line]
    }

    fn day_on(&self, painter: &Painter, place: Place) -> Result<Daily> {
        let (px, [card, _]) = (|v: f32| self.px(v), self.day_shapes(place));
        let stand = Stand::new(painter, self.home_wide().0)?;
        stand.visual().SetOpacity(1.0)?;
        let ground = Plate::new(painter, card, home::RAISED)?;
        stand.visual().Children()?.InsertAtTop(ground.visual())?;
        let write = Written::new(painter, &stand, px(BOX), self.screen.scale, home::RAISED)?;
        let list = Rolls::new(painter, &stand, Shape { x: card.x + px(LIP), y: card.y + px(LIP), w: card.w - 2.0 * px(LIP), h: card.h - 2.0 * px(LIP), r: 0.0 })?;
        Ok(Daily { stand, write, things: Things::new(ground, list, (card.r - px(LIP)).max(0.0)), parts: Vec::new(), told: false })
    }

    /// It says how it is; what a click can land on, from its top.
    fn lay_day(&mut self, daily: &mut Daily, place: Place) -> Result<Spots> {
        let (scale, was, (wide, edge)) = (self.screen.scale, daily.told, self.home_wide());
        let (px, [card, line]) = (move |v: f32| (v * scale).round(), self.day_shapes(place));
        let (day, items) = plan::with(|plan| (plan.day, plan.of(plan.day)));
        self.days.day = Some(day);
        let mut told = Told { stand: &daily.stand, old: std::mem::take(&mut daily.parts), parts: Vec::new() };
        let (name, much) = named(day, items.len(), self.days.shown);
        let (top, (w, h), (mw, mh)) = (px(AIR[0]), self.title.measure(&name)?, self.dim.measure(&much)?);
        let mid = |high: f32| ((px(NAME) - high) / 2.0).round();
        told.show(Key::Plan(What::Day(name.clone())), (edge, top), (w.ceil() + 1.0, px(NAME)), String::new(), &mut |dc, _| self.title.draw(dc, &name, 0.0, mid(h), f32::MAX))?;
        told.show(Key::Plan(What::Much(much.clone())), (wide - edge - mw.ceil() - px(2.0), top), (mw.ceil() + 1.0, px(NAME)), String::new(), &mut |dc, _| self.dim.draw(dc, &much, 0.0, mid(mh), f32::MAX))?;
        let writes = self.lay_box(&mut daily.write, line, &mut told)?;
        let Told { old, parts, .. } = told;
        self.come(&parts, old, 0.0, was)?;
        // (Under all of it, what answers nothing: a click beside something of it isn't one on the panel.)
        let mut spots = vec![(Shape { x: 0.0, y: 0.0, w: wide, h: place.high, r: 0.0 }, Spot::Ground)];
        spots.extend(spots_of(&parts));
        spots.push(writes);
        daily.parts = parts;
        spots.extend(self.lay_things(&mut daily.things, (day, &items), card, was)?);
        daily.told = true;
        Ok(spots)
    }

    // ---- What is done to it

    /// The button beside the month's arrows: today, or the first of the month that shows; and again, it goes.
    pub fn turn_day(&mut self) {
        let (today, (year, month)) = (plan::now().0, self.days.shown);
        let day = if self.daily() { plan::with(|plan| plan.day) } else if (today.year, today.month) == (year, month) { today } else { Date { year, month, day: 1 } };
        self.day_does(Does::Day(day));
    }

    /// A click on a day of the month of a panel with room for it, or on something of the day it shows. False: it isn't there.
    pub(super) fn day_does(&mut self, does: Does) -> bool {
        let Some(place) = self.days.can.filter(|place| self.open == Some(place.panel) && self.start.is_none() && !self.centered(place.panel)) else { return false };
        match does {
            // The one that shows already goes.
            Does::Day(day) if self.daily() && plan::with(|plan| plan.day) == day => self.days.open = None,
            // (Its month stays, of another too: the day would go from under the pointer.)
            Does::Day(_) => {
                plan::with(|plan| plan.does(does));
                self.days.open = Some(place);
            }
            Does::Note(_) => return false,
            _ if !self.daily() => return false,
            _ => {
                plan::with(|plan| plan.does(does));
                self.day_anew();
            }
        }
        self.untold = true;
        true
    }

    /// Something of it is another now: the panel is told at the end of the loop's turn (`Bar::untold`), with the month of the day that is chosen.
    pub(super) fn day_anew(&mut self) {
        let (day, shown) = plan::with(|plan| (plan.day, plan.shown));
        if self.days.day != Some(day) {
            self.days.turns = Some(shown);
        }
        self.untold = true;
    }

    /// The month the panel is to show, if the day chosen is of another now.
    pub fn day_turns(&mut self) -> Option<(i32, u8)> {
        self.days.turns.take()
    }

    /// Esc, or the mouse's back button. False: it wasn't there.
    pub(super) fn day_back(&mut self) -> bool {
        let was = self.daily();
        if was {
            (self.days.open, self.untold) = (None, true);
        }
        was
    }

    /// The day as it is in the panel, and where the piece it is on is on the screen.
    fn day_there(&self) -> Option<(&Daily, (f32, f32))> {
        let place = self.days.open.filter(|_| self.daily())?;
        let (at, part) = (self.panel_at(place.panel), self.pieces(place.panel).parts.iter().find(|p| p.key == Key::Daily)?);
        Some((part.daily.as_ref()?, (at.x + part.x, at.y + part.y)))
    }

    /// How far across what is written a point so far across the screen is.
    pub(super) fn day_across(&self, x: f32) -> Option<f32> {
        self.day_there().map(|(daily, from)| x - from.0 - daily.write.at().x - self.px(36.0))
    }

    /// The wheel turned there: its things roll. False: it is elsewhere.
    pub(super) fn day_rolls(&mut self, painter: &Painter, at: (f32, f32), notches: f32) -> Result<bool> {
        let by = -notches * self.px(NOTCH);
        let (Some((daily, from)), Some(place)) = (self.day_there(), self.days.open) else { return Ok(false) };
        if !(0.0..self.home_wide().0).contains(&(at.0 - from.0)) || !(0.0..place.high).contains(&(at.1 - from.1)) {
            return Ok(false);
        }
        let list = &daily.things.list;
        list.roll.go(rolled(list.roll.to(), by, list.long, list.at.h))?;
        let mut parts = std::mem::take(&mut self.pieces_mut(place.panel).parts);
        let told = self.day_told(painter, &mut parts);
        self.spots = spots_of(&parts);
        self.pieces_mut(place.panel).parts = parts;
        told?;
        // (Another thing is under the pointer, which hasn't moved.)
        self.point(None)?;
        self.point(Some(at))?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::pill::Track;
    use lumbak_core::edge::Edge;
    use lumbak_core::settings::{Look, News, Settings};
    use lumbak_core::toast::Extra;
    use std::time::SystemTime;

    fn after(days: i64) -> Date {
        month::date(month::days(plan::now().0) + days)
    }

    struct Trial {
        t: Seen,
        panel: Panel,
        shown: (i32, u8),
        /// Whether there is a song and a notification.
        busy: bool,
    }

    impl Trial {
        fn new(chosen: Settings, (size, scale): ((i32, i32), f32), panel: Panel, busy: bool) -> Result<Trial> {
            crate::lang::choose(lumbak_core::settings::Language::En);
            crate::feeds::desk::begin(None);
            plan::begin(None);
            for line in ["Dentist tomorrow 9:30", "Pick up the parcel tomorrow", "Dinner with Maya at the new place by the harbour, if they still have a table tomorrow 20:00", "Water the plants tomorrow", "Call the bank tomorrow 12:15"] {
                plan::with(|plan| {
                    plan.field.paste(line);
                    plan.does(Does::Add);
                });
            }
            let today = plan::now().0;
            let mut trial = Trial { t: Seen::on(chosen, scale, size)?, panel, shown: (today.year, today.month), busy };
            trial.tell()?;
            trial.t.bar.open(Some(panel))?;
            trial.tell()?;
            Ok(trial)
        }

        /// As the loop does.
        fn tell(&mut self) -> Result<()> {
            if let Some(shown) = self.t.bar.day_turns() {
                self.shown = shown;
            }
            let (extra, track) = (Extra::default(), Track { app: "a".into(), title: "A song".into(), artist: "Somebody".into(), playing: true });
            let notes: [home::Noted; 1] = [(1, "b", "Ana", "See you at six", &extra, "b", SystemTime::now())];
            let title = plan::named(Date { year: self.shown.0, month: self.shown.1, day: 1 }, w!("MMMM yyyy"));
            let home = home::Home { among: None, greeting: "Good evening", date: "Wednesday, December 30", time: "20:15", today: plan::now().0, shown: self.shown, month: &title, days: ["M", "T", "W", "T", "F", "S", "S"], track: self.busy.then_some(&track), cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: if self.busy { &notes } else { &[] }, quiet: Some(false), off: None, volume: None };
            let t = &mut self.t;
            if self.panel == Panel::Home { t.bar.head(&t.painter, &home, &mut t.icons) } else { t.bar.aside(&t.painter, self.panel, &home, &mut t.icons) }
        }

        fn at(&self, spot: Spot) -> Option<Shape> {
            self.t.bar.home_spot(spot)
        }

        /// A click there: it lands on that, and the panel is told.
        fn click(&mut self, spot: Spot) -> Result<()> {
            let at = self.at(spot).unwrap_or_else(|| panic!("no {spot:?}"));
            assert!(self.t.bar.beneath(at.x + at.w / 2.0, at.y + at.h / 2.0) == Some(Hit::Home(spot)), "{spot:?}");
            match spot {
                Spot::Daily => self.t.bar.turn_day(),
                Spot::Plan(does) => assert!(!self.t.bar.plan_does(does), "it is the panel's"),
                _ => panic!(),
            }
            self.look()
        }

        fn look(&mut self) -> Result<()> {
            assert_eq!(self.t.bar.untold(), Some(self.panel));
            self.tell()?;
            // All of it on the screen, and nothing past the panel.
            let (panel, (w, h)) = (self.t.bar.panel_at(self.panel), self.t.bar.screen.size());
            assert!(panel.x >= 0.0 && panel.y >= 0.0 && panel.x + panel.w <= w && panel.y + panel.h <= h, "{panel:?}");
            for (at, spot) in &self.t.bar.spots {
                assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= panel.w + 0.5 && at.y + at.h <= panel.h + 0.5, "{spot:?} {at:?} {panel:?}");
            }
            Ok(())
        }

        fn typed(&mut self, text: &str) -> Result<()> {
            text.encode_utf16().try_for_each(|unit| {
                self.t.bar.notes_typed(&self.t.painter, unit)?;
                self.look()
            })
        }
    }

    fn chosen(look: Look, position: Edge, panel: Panel) -> Settings {
        Settings { look, position, calendar_on_clock: panel == Panel::Month, notifications: if panel == Panel::Month { News::Clock } else { News::Pill }, ..Settings::default() }
    }

    /// At any edge what opens it, and the days, stay where they are on the screen as it comes and goes; and all is as it was after.
    #[test]
    fn the_month_stays_where_it_is_as_the_day_comes_and_goes() -> Result<()> {
        for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            for (panel, busy) in [(Panel::Home, false), (Panel::Home, true), (Panel::Month, false), (Panel::Month, true)] {
                let name = format!("daily-{look:?}-{position:?}-{panel:?}-{busy}");
                let mut trial = Trial::new(chosen(look, position, panel), ((1600, 1000), 1.0), panel, busy)?;
                let day = Spot::Plan(Does::Day(after(0)));
                let there = |trial: &Trial| [Spot::Daily, Spot::Later, day].map(|spot| trial.at(spot));
                let (was, spots) = (there(&trial), trial.t.bar.spots.clone());
                assert!(was[0].is_some(), "{name}");
                looked_at(&trial.t, &format!("{name}-0"))?;
                trial.click(day)?;
                assert!(trial.t.bar.daily() && trial.at(Spot::Plan(Does::Write)).is_some(), "{name}");
                assert_eq!(there(&trial), was, "{name}");
                looked_at(&trial.t, &format!("{name}-1"))?;
                // Another day only says something else; that one again, and it goes.
                let next = Spot::Plan(Does::Day(after(1)));
                trial.click(next)?;
                assert_eq!(there(&trial), was, "{name}");
                looked_at(&trial.t, &format!("{name}-2"))?;
                trial.click(next)?;
                assert!(!trial.t.bar.daily());
                assert_eq!((there(&trial), &trial.t.bar.spots), (was, &spots), "{name}");
                // And so does the button.
                trial.click(Spot::Daily)?;
                assert!(trial.t.bar.daily() && plan::with(|plan| plan.day) == after(0));
                assert_eq!(there(&trial), was, "{name}");
                trial.click(Spot::Daily)?;
                assert_eq!((trial.t.bar.daily(), &trial.t.bar.spots), (false, &spots), "{name}");
                looked_at(&trial.t, &format!("{name}-3"))?;
            }
        }
        Ok(())
    }

    #[test]
    fn a_thing_is_written_there_and_its_day_shows() -> Result<()> {
        let mut trial = Trial::new(chosen(Look::Islands, Edge::Bottom, Panel::Home), ((1600, 1000), 1.0), Panel::Home, false)?;
        trial.click(Spot::Daily)?;
        assert!(trial.t.bar.noting());
        trial.typed("Haircut tomorrow 10:00")?;
        looked_at(&trial.t, "daily-written")?;
        assert!(trial.at(Spot::Plan(Does::Bell)).is_some());
        plan::with(|plan| plan.field.clear());
        let far = after(40);
        trial.typed(&format!("Haircut {}/{}/{} 10:00\r", far.day, far.month, far.year))?;
        // (Its month is the one that shows now.)
        assert_eq!((plan::with(|plan| plan.day), trial.shown), (far, (far.year, far.month)));
        assert!(trial.at(Spot::Plan(Does::Day(far))).is_some());
        let id = plan::with(|plan| plan.of(far)[0].id);
        looked_at(&trial.t, "daily-added")?;
        trial.click(Spot::Plan(Does::Done(id)))?;
        assert!(plan::with(|plan| plan.of(far)[0].done));
        trial.click(Spot::Plan(Does::Drop(id)))?;
        assert!(plan::with(|plan| plan.of(far).is_empty()));
        // The arrows go from day to day, Esc puts it away and leaves the panel, and what is typed then is no more for it.
        trial.t.bar.notes_key(&trial.t.painter, 0x25)?;
        trial.look()?;
        assert_eq!(plan::with(|plan| plan.day), after(39));
        assert!(trial.t.bar.notes_back(&trial.t.painter)?);
        trial.look()?;
        assert!(!trial.t.bar.noting() && !trial.t.bar.notes_back(&trial.t.painter)?);
        // With the panel it goes, and isn't there the next time.
        trial.click(Spot::Daily)?;
        trial.t.bar.open(None)?;
        assert!(!trial.t.bar.noting());
        trial.tell()?;
        trial.t.bar.open(Some(Panel::Home))?;
        assert!(!trial.t.bar.daily());
        Ok(())
    }

    /// Its things roll under the wheel, and the pointer's light is on what is under it then.
    #[test]
    fn what_there_is_rolls() -> Result<()> {
        let mut trial = Trial::new(chosen(Look::Islands, Edge::Bottom, Panel::Home), ((1600, 1000), 1.0), Panel::Home, false)?;
        trial.click(Spot::Plan(Does::Day(after(1))))?;
        let first = plan::with(|plan| plan.of(after(1))[0].id);
        let at = trial.at(Spot::Plan(Does::Done(first))).unwrap();
        let on = (at.x + 60.0, at.y + at.h / 2.0);
        trial.t.bar.point(Some(on))?;
        assert!(trial.t.bar.notes_rolls(&trial.t.painter, on, -2.0)?);
        assert!(trial.at(Spot::Plan(Does::Done(first))).is_none());
        assert!(matches!(trial.t.bar.home.lights(), Some(Spot::Plan(Does::Done(id))) if id != first));
        looked_at(&trial.t, "daily-rolled")?;
        let later = trial.at(Spot::Later).unwrap();
        assert!(!trial.t.bar.notes_rolls(&trial.t.painter, (later.x + 4.0, later.y + 4.0), -1.0)?);
        Ok(())
    }

    /// On a low screen it is there if it fits; where it doesn't, a day opens the calendar of the quick settings as before.
    #[test]
    fn on_a_low_screen_it_fits_or_is_not_there() -> Result<()> {
        for (size, scale) in [((1366, 768), 1.0), ((1366, 768), 1.25), ((1920, 1080), 1.5), ((1280, 600), 1.0), ((1280, 460), 1.0)] {
            for (position, panel) in Edge::ALL.into_iter().flat_map(|edge| [(edge, Panel::Home), (edge, Panel::Month)]) {
                let mut trial = Trial::new(chosen(Look::Islands, position, panel), (size, scale), panel, true)?;
                if trial.at(Spot::Daily).is_some() {
                    trial.click(Spot::Daily)?;
                    looked_at(&trial.t, &format!("daily-low-{}-{scale}-{position:?}-{panel:?}", size.1))?;
                } else {
                    assert!(size.1 < 768 || scale > 1.0, "{size:?} {scale} {position:?} {panel:?}");
                    assert!(trial.t.bar.plan_does(Does::Day(after(0))), "the quick settings' is to open");
                }
            }
        }
        Ok(())
    }
}
