//! What the widgets of the bar share: a pill that tells some values, each with its mark and a number in a room of
//! its own (and, if asked, a ring that fills); the panel it grows into, lines one under another, in pages when the
//! screen is too low for them; and how all of it comes and goes. The marks are painted once: a new number moves figures already painted (`Digits`), and the ring is the
//! compositor's. What each widget says, and what of its panel is only its own, is in its file (`load`, `plans`, `devices`).
use super::*;
use lumbak_compose::{Level, Piece, Pin, Ring, Stand, Swing, fill_but, line};
use lumbak_core::ai::Ai;
use lumbak_core::devices::Kind;
use lumbak_core::load::RATES;
use lumbak_core::settings::{ValueLook, Widget};
use std::borrow::Cow;

pub(super) mod notes;
mod standing;
pub mod talk;
pub mod lumbi;

/// The ring and how thick its line is, from it to the mark, and from the mark to the number.
const RING: f32 = 15.0;
const THICK: f32 = 2.5;
const BESIDE: f32 = 7.0;
const AFTER: f32 = 5.0;
/// A logo; and with a ring, the logo in the middle of it.
const LOGO: f32 = 15.0;
const RINGED: (f32, f32) = (23.0, 12.0);
/// What the network moves, two lines in the height of one: their letters, from one line to the other, how far the upper one
/// is to the right, and from a number to its arrow.
const SMALL: f32 = 10.5;
const LINE: f32 = 13.0;
const ASIDE: f32 = 12.0;
const BY: f32 = 3.0;
/// The small line of how a value has been, after its number: how wide, as high as the figures or as the two small lines,
/// how thick, and from the number to it.
const SPARK: (f32, f32, f32) = (28.0, 13.0, 26.0);
const FINE: f32 = 1.25;
const TO: f32 = 7.0;
/// Between two values: more with rings or charts, or one would seem the end of the value before.
const BETWEEN: [f32; 3] = [12.0, 18.0, 18.0];
/// What of a ring isn't filled.
pub(super) const REST: Color = Color { A: 46, ..WHITE };

/// The panel: its head, a value's line and the most there is between two; and in a line, where its bar starts.
pub(super) const WIDE: f32 = 340.0;
pub(super) const EDGE: f32 = 18.0;
pub(super) const HEAD: f32 = 34.0;
pub(super) const ROW: f32 = 60.0;
pub(super) const BREAK: f32 = 18.0;
pub(super) const CHART: f32 = 104.0;
/// And at least, where the screen is too low for all of them.
// ponytail: past that the load's panel runs off the screen: from the eleventh row at 1080 px and 150 %. Pages, as the AI's
// has, if it shows.
const CLOSE: f32 = 2.0;
/// A bar, from it to its words, and what of it isn't filled.
const FULL: f32 = 6.0;
const UNDER: f32 = 8.0;
/// The mark across it: how wide, how far out of the bar, and how far the bar is from it.
const MARK: (f32, f32, f32) = (2.0, 3.0, 2.0);
/// The mark, when what the bar says will end too soon.
pub(super) const AMBER: Color = Color { A: 255, R: 255, G: 190, B: 70 };
/// A battery that is running out.
pub(super) const LOW: Color = menu::ENDS;
/// The head's button, as the quick settings' (a glyph in a box): how big, and from the panel's top right corner.
const BUTTON: (f32, f32) = (34.0, 32.0);
const CORNER: f32 = 11.0;
pub(super) const FAINT: Color = Color { A: 28, ..WHITE };
/// How much is seen of a number that isn't of now.
const OLD: f32 = 0.45;

/// What a value is known by on the pill.
#[derive(Clone, PartialEq)]
pub(super) enum Mark {
    Word(Cow<'static, str>),
    Logo(Ai),
    /// What a device is, and how its battery is.
    Device(Kind, Charge),
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Charge {
    Fine,
    Low,
    Charging,
}

/// What a number is of, which says the room it needs.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Of {
    Hundred,
    /// The same, more or less.
    About,
    /// So much a second.
    Second,
    /// It has no end: money, credits.
    Sum,
}

pub(super) enum Says {
    /// No number: its mark is all there is.
    Nothing,
    One(String, Of),
    /// What comes and what goes, so much a second each, in the room of one: two small lines, what comes under and to the
    /// left with its arrow before it, and what goes over and to the right with its arrow after it.
    Pack([String; 2]),
}

/// A line of how something has been, oldest first: parts of 1, and none where nobody looked.
pub(super) type Been = Vec<Option<f32>>;

/// A value the pill tells.
pub(super) struct Value<'a> {
    pub mark: Mark,
    pub says: Says,
    /// How far its ring is filled, if it has one.
    pub level: Option<&'a Level>,
    /// What its small chart draws, each line over the last one; none, and it has no chart.
    pub chart: Vec<Been>,
    /// It isn't of now.
    pub old: bool,
}

impl Value<'_> {
    /// Of an amount, how it is written with every figure the same: another one takes other room, and is another item.
    fn mold(&self) -> String {
        match &self.says {
            Says::One(text, Of::Sum) => text.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect(),
            Says::One(_, Of::About) => "~".to_string(),
            _ => String::new(),
        }
    }

    /// What its mark and its number are written with.
    fn tint(&self) -> Color {
        if matches!(self.mark, Mark::Device(_, Charge::Low)) { LOW } else { WHITE }
    }
}

/// And as it shows.
struct Item {
    mark: Mark,
    mold: String,
    look: ValueLook,
    /// Where it is on the pill, whatever width that has on its way.
    pin: Pin,
    /// Nothing itself: the mark, the ring and the numbers are on it, and come and go with it.
    name: Surface,
    tag: Surface,
    /// Each number, where it starts, or with `true` where it ends, and how low.
    counts: Vec<(Digits, f32, bool, f32)>,
    _ring: Option<Ring>,
    /// Its chart, and what was last painted on it.
    chart: Option<(Surface, Vec<Been>, Color)>,
    /// How far from its left the number is, and how wide all of it is; and told the short way, without its mark or,
    /// with a ring, without its number, or without its chart. (What has no short way is as wide in it.)
    at: f32,
    wide: f32,
    slim: f32,
    old: bool,
    /// On a bar at a side: its things are one under another (`standing`), and "wide" is how high.
    stands: bool,
}

impl Item {
    fn is(&self, value: &Value, look: ValueLook) -> bool {
        // (One that had no number to tell has the ring's place empty: with one, it is another.)
        self.mark == value.mark && self.look == look && self.mold == value.mold() && self._ring.is_some() == value.level.is_some() && self.counts.is_empty() == matches!(value.says, Says::Nothing) && self.chart.is_none() == value.chart.is_empty()
    }

    /// Its chart draws these: painted only if they are others, or of another colour.
    fn draw(&mut self, been: Vec<Been>, scale: f32, tint: Color) -> Result<()> {
        let Some((surface, was, of)) = self.chart.as_mut().filter(|(_, was, of)| (was, *of) != (&been, tint)) else { return Ok(()) };
        let ((w, h), air) = (surface.size(), scale.round());
        // Two, each beside its own number: over one another, at this size, neither would be read.
        let each = (h as f32 / been.len() as f32).floor();
        surface.paint(|dc| {
            been.iter().enumerate().try_for_each(|(n, parts)| {
                // (Inside the room for the line's thickness.)
                let at = Shape { x: air, y: h as f32 - each * (n + 1) as f32 + air, w: w as f32 - 2.0 * air, h: each - 2.0 * air, r: 0.0 };
                line(dc, parts.iter().copied(), at, FINE * scale, tint)
            })
        })?;
        (*was, *of) = (been, tint);
        Ok(())
    }

    /// Its numbers are these: figures already painted, moved.
    fn tell(&self, says: &Says) -> Result<()> {
        if self.stands {
            return self.tell_standing(says);
        }
        let texts = match says {
            Says::One(text, _) => std::slice::from_ref(text),
            Says::Pack(both) => &both[..],
            Says::Nothing => &[],
        };
        self.counts.iter().zip(texts).try_for_each(|((count, x, ends, y), text)| {
            count.show(text)?;
            if *ends { count.place(x - count.wide(text), *y) } else { Ok(()) }
        })
    }

    fn width(&self, narrow: bool) -> f32 {
        if narrow { self.slim } else { self.wide }
    }

    /// Told the short way from now on, or whole again. With a ring it is the number that goes (and by a device: how much, of
    /// what?), and with charts the chart;
    /// without, the mark, and the number takes its place.
    fn fold(&self, narrow: bool) -> Result<()> {
        if self.slim == self.wide {
            return Ok(());
        }
        if self.look == ValueLook::Rings || matches!(self.mark, Mark::Device(..)) {
            return self.counts.iter().try_for_each(|count| if narrow { leave(count.0.visual()) } else { arrive(count.0.visual()) });
        }
        if let Some((chart, ..)) = &self.chart {
            return chart.fade(if narrow { 0.0 } else { 1.0 });
        }
        self.tag.fade(if narrow { 0.0 } else { 1.0 })?;
        let to = if narrow { -self.at } else { 0.0 };
        if self.stands { self.name.slide(0.0, to) } else { self.name.glide(to) }
    }
}

/// A line of the panel.
pub(super) struct Row {
    /// What it is about: one with the same is the same line.
    key: String,
    pub piece: Piece,
    /// How high it is and the most there is over it, px.
    tall: f32,
    air: f32,
    /// It hasn't been in its place yet.
    pub new: bool,
    old: bool,
    pub has: Has,
    /// How hot what it tells is, if it says so: what holds the number, the number, and whether it is too hot.
    pub heat: Option<(Surface, Digits, bool)>,
}

/// What a line has besides what was painted when it was made.
pub(super) enum Has {
    Command(Box<lumbi::Entry>),
    Mascot(Box<lumbi::Mascot>),
    Turns(Box<lumbi::rows::Turns>),
    Step(Box<lumbi::steps::Step>),
    Talk(Box<lumbi::chat::Talk>),
    Said(Box<lumbi::chat::Said>),
    Folds(Box<lumbi::chat::Folds>),
    Tools(Box<lumbi::chat::Tools>),
    Nothing,
    /// A value of 100: its number, and beside it a bar as full as that with words under it, as they were painted.
    Full(Digits, Surface, Option<Filled>),
    /// The load's: its number, the highest there was, and beside them the last minutes.
    Line(Digits, Digits, Surface),
    /// The foot of a panel with pages: the light over its buttons, and which has it.
    Foot(Plate, Option<bool>),
}

/// What a bar was last painted with: the words under it, how full it is of 100, and where its mark is, if it has one, and
/// whether that says that it will end too soon.
type Filled = (String, u32, Option<(u32, bool)>, Color);

/// The button in the head of the panel that is open: its sign, with the light over it.
pub(super) struct Button {
    of: Widget,
    piece: Piece,
    sign: Surface,
    light: Plate,
    lit: bool,
    spins: bool,
}

/// Which button that is, and its sign: Task Manager, asking again, Windows' settings of the devices, or the call's app.
pub(super) fn button_of(widget: Widget) -> (Hit, &'static str) {
    match widget {
        Widget::Load => (Hit::Tasks, "\u{E9D9}"),
        Widget::Ai => (Hit::Again, "\u{E72C}"),
        Widget::Devices => (Hit::Bluetooth, "\u{E713}"),
        Widget::Talk => (Hit::Talk(talk::Key::Open), "\u{E8A7}"),
        Widget::Lumbi | Widget::Notes => (Hit::Widget(widget), ""), // (its panel has none: `head_button`)
    }
}

impl Row {
    pub fn new(key: &str, piece: Piece, (tall, air): (f32, f32), has: Has) -> Row {
        Row { key: key.to_string(), piece, tall, air, new: true, old: false, has, heat: None }
    }

    /// There is that much over it at most, px.
    pub fn over(&mut self, air: f32) {
        self.air = air;
    }

    /// It takes so many px, however high what was painted is.
    pub fn takes(&mut self, tall: f32) {
        self.tall = tall;
    }

    /// Its number is of now, or isn't.
    pub fn age(&mut self, old: bool) -> Result<()> {
        let turns = std::mem::replace(&mut self.old, old) != old && !self.new;
        if turns { self.piece.surface.fade(seen(old)) } else { Ok(()) }
    }
}

fn seen(old: bool) -> f32 {
    if old { OLD } else { 1.0 }
}

/// The panel's lines while they are told again: those there were, and those there are, from the top.
pub(super) struct Board {
    was: Vec<Row>,
    is: Vec<Row>,
}

impl Board {
    /// The line that was about that.
    pub fn take(&mut self, key: &str) -> Option<Row> {
        self.was.iter().position(|row| row.key == key).map(|n| self.was.swap_remove(n))
    }

    pub fn push(&mut self, row: Row) {
        self.is.push(row);
    }
}

/// The lines of a widget's panel that are in a block of the Start menu: what stands there, and how high they are in all.
pub(super) struct Lines {
    pub stand: Stand,
    pub(super) rows: Vec<Row>,
    pub high: f32,
}

impl Lines {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Lines { stand: Stand::new(painter, wide)?, rows: Vec::new(), high: 0.0 })
    }
}

/// A widget on this bar.
pub(super) struct Shown {
    pub glass: Glass,
    items: Vec<Item>,
    /// From one to the next.
    between: f32,
    /// The pill has something to tell; else it waits out of sight.
    shows: bool,
    /// How wide what it tells is, whole and the short way, if it isn't in `items` (`talk`).
    own: Option<(f32, f32)>,
    pub stand: Stand,
    /// The panel's, while it is open.
    rows: Vec<Row>,
    pub size: (f32, f32),
}

impl Shown {
    pub fn new(painter: &Painter, scale: f32, glass: Glass) -> Result<Self> {
        Ok(Shown { glass, items: Vec::new(), between: 0.0, shows: false, own: None, stand: Stand::new(painter, (WIDE * scale).round())?, rows: Vec::new(), size: (1.0, 1.0) })
    }
}

impl Shown {
    fn wide(&self, narrow: bool) -> f32 {
        self.items.iter().map(|item| item.width(narrow) + self.between).sum::<f32>() - self.between
    }

    /// For tests: of each line of the panel, whether it says how hot it is, and that it is too much.
    #[cfg(test)]
    pub fn hot(&self) -> Vec<Option<bool>> {
        self.rows.iter().map(|row| row.heat.as_ref().map(|heat| heat.2)).collect()
    }

    /// How wide the first of what the pill says is.
    pub fn first(&self) -> Option<f32> {
        self.items.first().map(|item| item.wide)
    }

    /// How wide what the pill says is, whole and told the short way: nothing, out of sight.
    pub fn widths(&self) -> (f32, f32) {
        if self.shows { self.own.unwrap_or_else(|| (self.wide(false), self.wide(true))) } else { (0.0, 0.0) }
    }
}

/// What shows a value's number, and its room: always that of the widest it says, so nothing moves when it changes. (Of
/// 100 that is two figures and the sign: a third runs into the air after it.)
pub(super) fn count(painter: &Painter, text: &Text, rate: bool) -> Result<(Digits, f32)> {
    if rate { digits(painter, text, Of::Second, "") } else { digits(painter, text, Of::Hundred, "") }
}

/// The same for whatever it counts. An amount has the room of its own figures (`mold`).
fn digits(painter: &Painter, text: &Text, of: Of, mold: &str) -> Result<(Digits, f32)> {
    let (letters, places, widest): (_, _, &[&str]) = match of {
        Of::Second => ("0123456789. KMGB/s", 8, &RATES),
        Of::Hundred => ("0123456789%–", 4, &["00%"]),
        Of::About => ("0123456789%~", 5, &["~00%"]),
        // (With the spaces and the letters of "1,2 mil M $" and "$1.2B".)
        Of::Sum => ("0123456789.,-$¥ KMBTmil", 13, &[mold]),
    };
    let count = Digits::new(painter, text, letters, places)?;
    let room = widest.iter().map(|w| count.wide(w)).fold(0.0, f32::max);
    Ok((count, room))
}

/// The ring of `of`, on every bar, goes to that part of 1. (Each thing that has had a ring has its level in `levels`.)
pub fn go<T: PartialEq>(levels: &mut Vec<(T, Level)>, painter: &Painter, of: T, part: f32) -> Result<()> {
    let n = match levels.iter().position(|l| l.0 == of) {
        Some(n) => n,
        None => {
            levels.push((of, Level::new(painter)?));
            levels.len() - 1
        }
    };
    levels[n].1.go(part)
}

impl Bar {
    pub(super) fn grown(&self, widget: Widget) -> bool {
        self.framed.is_some() || self.open == Some(Panel::Widget(widget))
    }

    /// How big the pill is, or its panel. Of no width: out of sight.
    pub(super) fn widget_size(&self, widget: Widget) -> (f32, f32) {
        let shown = &self.widgets[widget as usize];
        match (shown.shows, self.grown(widget)) {
            _ if self.is_gone(widget.part()) => (0.0, self.px(self.high())),
            (false, _) => (0.0, self.px(self.high())),
            // (At a side the panel is out of the row: `beside_row`.)
            (_, true) if !self.stands() && !self.apart() => shown.size,
            _ => (self.widget_wide(widget) + 2.0 * self.ends(), self.px(self.high())),
        }
    }

    /// How wide what the pill says is: nothing, out of sight.
    pub(super) fn widget_wide(&self, widget: Widget) -> f32 {
        let (whole, narrow) = self.widgets[widget as usize].widths();
        let out = if widget == Widget::Talk { self.time_out().map_or(0.0, |(_, long)| long) } else { 0.0 };
        out + if self.fit.narrow[widget as usize] { narrow } else { whole }
    }

    /// That part of the bar is on it now: a widget may have nothing to tell.
    pub(super) fn has(&self, part: Part) -> bool {
        Widget::ALL.iter().all(|(widget, _)| widget.part() != part || self.widgets[*widget as usize].shows) && !(part == Part::Clock && self.joined()) && !self.is_gone(part)
    }

    /// The middle of the pill, or of where it was if it is open, in the screen's window.
    pub fn widget_foot(&self, widget: Widget) -> (f32, f32) {
        let at = self.in_row()[widget.part() as usize];
        let (from, long) = self.run(at);
        self.pair((from + long / 2.0, self.row_in(at) + self.px(self.high() / 2.0)))
    }

    /// The pill goes out of sight until it is given something to tell.
    fn idle(&mut self, widget: Widget) -> Result<()> {
        if !std::mem::take(&mut self.widgets[widget as usize].shows) {
            return Ok(());
        }
        if self.grown(widget) { self.open(None) } else { self.lay() }
    }

    /// The pill tells these, in this order; none, and it goes. Nothing is painted but the charts, if there are other
    /// steps in them: figures go to the ones to show.
    /// Other values than before, or told in another way, come in and leave while the pill takes its width.
    pub(super) fn tell_pill(&mut self, widget: Widget, painter: &Painter, look: ValueLook, values: Vec<Value>) -> Result<()> {
        if values.is_empty() {
            return self.idle(widget);
        }
        let shown = &mut self.widgets[widget as usize];
        let first = !std::mem::replace(&mut shown.shows, true);
        if first || shown.items.len() != values.len() || !shown.items.iter().zip(&values).all(|(item, value)| item.is(value, look)) {
            self.line_up(widget, painter, &values, look, first)?;
        }
        // (Nobody sees a bar that is out of the way: its charts wait for the next step after it is back.)
        let (sees, scale, tint) = (!self.out(), self.screen.scale, self.accent(true));
        for (item, value) in self.widgets[widget as usize].items.iter_mut().zip(values) {
            item.tell(&value.says)?;
            if sees {
                item.draw(value.chart, scale, tint)?;
            }
            if std::mem::replace(&mut item.old, value.old) != value.old {
                item.name.fade(seen(value.old))?;
            }
        }
        Ok(())
    }

    /// `first`: it was out of sight, and nothing is seen to move in it.
    fn line_up(&mut self, widget: Widget, painter: &Painter, values: &[Value], look: ValueLook, first: bool) -> Result<()> {
        let (was, between) = (self.widget_wide(widget), self.px((if self.stands() { standing::BETWEEN } else { BETWEEN })[look as usize]));
        let mut old = std::mem::take(&mut self.widgets[widget as usize].items);
        let (mut items, mut come_in) = (Vec::new(), Vec::new());
        for value in values {
            let (item, new) = match old.iter().position(|i| i.is(value, look)) {
                Some(i) => (old.swap_remove(i), false),
                None => (self.item(widget, painter, value, look)?, true),
            };
            come_in.push(new);
            items.push(item);
        }
        let shown = &mut self.widgets[widget as usize];
        (shown.items, shown.between) = (items, between);
        // (Which may be told the short way from now on, for the row to fit.)
        self.lay()?;
        self.spread(widget, |n| first || come_in[n])?;
        let (shown, grows, way) = (&self.widgets[widget as usize], self.widget_wide(widget) > was, self.px(6.0));
        for (item, _) in shown.items.iter().zip(come_in).filter(|(_, new)| *new && !first) {
            // (Where the pill grows, once there is room.)
            come(&item.name, item.old, if grows { 110 } else { 40 }, way)?;
        }
        for item in old {
            item.name.exit(0.0, way)?;
            self.bin(item);
        }
        Ok(())
    }

    /// The values go to their places on the pill, as wide as each is told now; those that `are_there` are put.
    pub(super) fn spread(&self, widget: Widget, are_there: impl Fn(usize) -> bool) -> Result<()> {
        let (shown, narrow) = (&self.widgets[widget as usize], self.fit.narrow[widget as usize]);
        // (In the hand, off the row, it has room for the first alone: the others are past its end.)
        let alone = shown.items.first().filter(|_| self.is_free(widget.part())).map(|first| first.wide);
        let (swing, mut x) = (shown.glass.swing(), -alone.unwrap_or(shown.wide(narrow)) / 2.0);
        for (n, item) in shown.items.iter().enumerate() {
            if are_there(n) { item.pin.put(x)? } else { item.pin.go(x, swing)? }
            x += item.width(narrow) + shown.between + alone.map_or(0.0, |_| self.ends());
        }
        Ok(())
    }

    /// The pill, which is on its way to that width, tells its values the short way or whole, as `fit` says now.
    pub(super) fn narrow(&mut self, widget: Widget) -> Result<()> {
        match widget {
            Widget::Talk => return self.fold_talk(),
            Widget::Notes => return self.fold_notes(),
            _ => {}
        }
        self.widgets[widget as usize].items.iter().try_for_each(|item| item.fold(self.fit.narrow[widget as usize]))?;
        self.spread(widget, |_| false)
    }

    fn item(&self, widget: Widget, painter: &Painter, value: &Value, look: ValueLook) -> Result<Item> {
        if self.stands() {
            return self.standing_item(widget, painter, value, look);
        }
        let h = self.px(self.high());
        let face = self.flat.as_ref().map_or(&self.face, |f| &f.word);
        // Its mark painted, its numbers, its ring; where the first number starts, and how wide it is whole and the short way.
        let (tag, counts, ring, at, wide, slim) = match (&value.says, &value.mark) {
            (Says::Pack(_), _) => {
                let small = if self.flat() { Text::named(painter, "Segoe UI", self.px(SMALL), 600, WHITE)? } else { Text::new(painter, SMALL * self.screen.scale, 600, WHITE)? };
                let arrow = small.tinted(Color { A: 168, ..WHITE });
                let ((under, room), (over, _)) = (digits(painter, &small, Of::Second, "")?, digits(painter, &small, Of::Second, "")?);
                let (arrow_w, by, step, high) = (arrow.measure("↓")?.0.max(arrow.measure("↑")?.0), self.px(BY), self.px(LINE), under.high());
                let at = arrow_w + by;
                let wide = at + room + self.px(ASIDE);
                let top = ((h - step - high) / 2.0).round();
                let tag = Surface::new(painter, wide as u32, h as u32)?;
                tag.paint(|dc| {
                    arrow.draw(dc, "↓", 0.0, top + step, f32::MAX)?;
                    arrow.draw(dc, "↑", wide - arrow_w, top, f32::MAX)
                })?;
                under.place(at, top + step)?;
                (tag, vec![(under, at, false, top + step), (over, wide - at, true, top)], None, at, wide, wide)
            }
            (says, mark) => {
                let (ring_w, ringed) = (self.px(if matches!(mark, Mark::Logo(_)) { RINGED.0 } else { RING }), value.level.is_some());
                // Where the mark is painted, and where it ends.
                let (mark_w, start) = match mark {
                    Mark::Word(word) => (self.dim.measure(word)?.0, if ringed { ring_w + self.px(BESIDE) } else { 0.0 }),
                    Mark::Logo(_) if ringed => (self.px(RINGED.1), (ring_w - self.px(RINGED.1)) / 2.0),
                    Mark::Logo(_) => (self.px(LOGO), 0.0),
                    Mark::Device(kind, charge) => (self.device_wide(painter, *kind, *charge)?, 0.0),
                };
                let ends = if matches!(mark, Mark::Logo(_)) && ringed { ring_w } else { start + mark_w };
                let of = if let Says::One(_, of) = says { Some(*of) } else { None };
                let (count, at) = (of.map(|of| digits(painter, &face.tinted(value.tint()), of, &value.mold())).transpose()?, ends + self.px(AFTER));
                let (room, wide) = count.as_ref().map_or((0.0, ends), |(_, room)| (*room, at + room));
                // (An arrow is all that tells one rate from the other: it stays. So does a number with no ring among those
                // that have one.)
                let slim = match look {
                    _ if matches!(of, Some(Of::Second)) => wide,
                    _ if matches!(mark, Mark::Device(..)) => ends,
                    ValueLook::Rings if ringed => ends,
                    ValueLook::Rings | ValueLook::Charts => wide,
                    ValueLook::Numbers => room,
                };
                let tag = Surface::new(painter, ends as u32, h as u32)?;
                tag.paint(|dc| match mark {
                    Mark::Word(word) => self.dim.draw(dc, word, start, ((h - self.dim.measure(word)?.1) / 2.0).round(), f32::MAX),
                    Mark::Logo(ai) => plans::brand(dc, *ai, (start.round(), ((h - mark_w) / 2.0).round()), mark_w, 1.0),
                    Mark::Device(kind, charge) => self.draw_device(painter, dc, (*kind, *charge), (0.0, h / 2.0), value.tint()),
                })?;
                let counts = count.map(|(count, _)| {
                    let y = (h - count.high()) / 2.0;
                    count.place(at, y).map(|()| (count, at, false, y))
                }).transpose()?;
                let ring = value.level.map(|level| Ring::new(painter, level, ring_w, THICK * self.screen.scale, self.lit(true), REST.into())).transpose()?;
                if let Some(ring) = &ring {
                    ring.place(0.0, (h - ring_w) / 2.0)?;
                }
                (tag, counts.into_iter().collect(), ring, at, wide, slim)
            }
        };
        // With a chart, that is after all of it, and is what goes in the short way.
        let (chart, wide, slim) = if value.chart.is_empty() { (None, wide, slim) } else {
            let (w, high) = (self.px(SPARK.0), self.px(if matches!(value.says, Says::Pack(_)) { SPARK.2 } else { SPARK.1 }));
            let chart = Surface::new(painter, w as u32, high as u32)?;
            chart.place(wide + self.px(TO), (h - high) / 2.0)?;
            (Some((chart, Vec::new(), WHITE)), wide + self.px(TO) + w, wide)
        };
        let name = Surface::new(painter, 1, 1)?;
        name.visual().SetOpacity(seen(value.old))?;
        let inside = name.visual().Children()?;
        inside.InsertAtTop(tag.visual())?;
        counts.iter().try_for_each(|(count, ..)| inside.InsertAtTop(count.visual()))?;
        if let Some(ring) = &ring {
            inside.InsertAtTop(ring.visual())?;
        }
        if let Some((chart, ..)) = &chart {
            inside.InsertAtTop(chart.visual())?;
        }
        let pin = Pin::new(painter, (wide, h))?;
        pin.visual().Children()?.InsertAtTop(name.visual())?;
        if self.grown(widget) && !self.apart() {
            pin.visual().SetOpacity(0.0)?;
        }
        pin.on(&self.widgets[widget as usize].glass, h)?;
        let item = Item { mark: value.mark.clone(), mold: value.mold(), look, pin, name, tag, counts, _ring: ring, chart, at, wide, slim, old: value.old, stands: false };
        if self.fit.narrow[widget as usize] {
            item.fold(true)?;
        }
        Ok(item)
    }

    // ---- The panel

    /// The pills grow into their panels (told before: `end_lines`), or go back.
    pub(super) fn turn_widgets(&mut self, to: Option<Panel>) -> Result<()> {
        let apart = self.apart();
        for (widget, _) in Widget::ALL {
            let is = to == Some(Panel::Widget(widget));
            if self.grown(widget) == is {
                continue;
            }
            match widget {
                Widget::Talk if !apart => self.turn_talk(is)?,
                Widget::Notes if !apart => self.turn_notes(is)?,
                _ => {}
            }
            let stand = self.stand_of(widget).visual().clone();
            let shown = &mut self.widgets[widget as usize];
            let turn = |visual| if is { leave(visual) } else { arrive(visual) };
            // (On one bar the panel is another glass: the pill goes on telling.)
            if !apart {
                shown.items.iter().try_for_each(|item| turn(item.pin.visual()))?;
            }
            if is {
                arrive(&stand)?;
                continue;
            }
            leave(&stand)?;
            // Nobody sees it any more: once faded it goes.
            let rows = std::mem::take(&mut shown.rows);
            rows.iter().try_for_each(|row| row.piece.surface.leave())?;
            self.bin(rows);
            // (The panel that opens in its place has its own by now.)
            if self.button.as_ref().is_some_and(|button| button.of == widget) {
                self.button_away()?;
            }
        }
        Ok(())
    }

    /// What its panel stands on.
    pub(super) fn stand_of(&self, widget: Widget) -> &Stand {
        if widget == Widget::Notes { &self.news.pieces.stand } else { &self.widgets[widget as usize].stand }
    }

    /// What the panel's last line has.
    pub(super) fn foot_of(&mut self, widget: Widget) -> Option<&mut Has> {
        if self.widget_viewed() == Some(widget) {
            return self.lines_foot();
        }
        self.widgets[widget as usize].rows.last_mut().map(|row| &mut row.has)
    }

    /// How wide a line is.
    pub(super) fn inner(&self) -> f32 {
        self.framed.unwrap_or(self.px(WIDE) - 2.0 * self.px(EDGE))
    }

    /// What `tell` does to the lines of that widget's panel it does to these, in a block that is `wide`: they are the panel's
    /// meanwhile. (The two are never seen at once.) They count from the block's top: `end_lines`.
    pub(super) fn in_block(&mut self, widget: Widget, lines: &mut Lines, wide: f32, tell: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let swap = |bar: &mut Self, lines: &mut Lines| {
            let shown = &mut bar.widgets[widget as usize];
            std::mem::swap(&mut shown.stand, &mut lines.stand);
            std::mem::swap(&mut shown.rows, &mut lines.rows);
            std::mem::swap(&mut shown.size.1, &mut lines.high);
        };
        swap(self, lines);
        self.framed = Some(wide);
        let told = tell(self);
        self.framed = None;
        swap(self, lines);
        told
    }

    /// The panel is told again: `end_lines` takes it back.
    pub(super) fn begin_lines(&mut self, widget: Widget) -> Board {
        Board { was: std::mem::take(&mut self.widgets[widget as usize].rows), is: Vec::new() }
    }

    /// A line that is only words: `draw` writes them, and other words are another line (`key`). It takes `tall` px, and is
    /// `high` ones.
    pub(super) fn words(&self, widget: Widget, key: &str, (tall, high, air): (f32, f32, f32), draw: impl FnOnce(&Context) -> Result<()>) -> Result<Row> {
        let piece = self.widgets[widget as usize].stand.piece(self.inner() as u32, high as u32)?;
        piece.surface.paint(draw)?;
        Ok(Row::new(key, piece, (tall, air), Has::Nothing))
    }

    /// A line for a value of 100: what it is, and under that its number; beside them, its bar (`fill_up`).
    pub(super) fn full(&self, widget: Widget, painter: &Painter, key: &str, title: &str, air: f32) -> Result<Row> {
        let (left, high, room) = (self.px(CHART), self.px(ROW), self.px(2.0));
        let piece = self.widgets[widget as usize].stand.piece(self.inner() as u32, high as u32)?;
        piece.surface.paint(|dc| self.dim.draw(dc, title, 0.0, 0.0, left - self.px(8.0)))?;
        let now = count(painter, &self.title, false)?.0;
        now.place(0.0, ((high - now.high()) / 2.0).round())?;
        let bar = Surface::new(painter, (self.inner() - left + 2.0 * room) as u32, (high + 2.0 * room) as u32)?;
        bar.place(left - room, -room)?;
        let inside = piece.surface.visual().Children()?;
        inside.InsertAtTop(now.visual())?;
        inside.InsertAtTop(bar.visual())?;
        Ok(Row::new(key, piece, (high, air), Has::Full(now, bar, None)))
    }

    /// Its number is this one, and its bar as full, with a mark at that part of it, if any, which may be a warning; under
    /// that, `words` (which may be two lines). It is painted only if it is another.
    pub(super) fn fill_up(&self, row: &mut Row, part: Option<u32>, mark: Option<(u32, bool)>, words: &str) -> Result<()> {
        let Has::Full(now, bar, painted) = &mut row.has else { return Ok(()) };
        now.show(&part.map_or(String::new(), |part| format!("{part}%")))?;
        let tint = self.accent(true);
        let Some(part) = part.filter(|part| painted.as_ref().is_none_or(|p| (&*p.0, p.1, p.2, p.3) != (words, *part, mark, tint))) else { return Ok(()) };
        let (air, high, under) = (self.px(2.0), self.px(FULL), self.px(UNDER));
        let (w, top) = (self.inner() - self.px(CHART), air + ((self.px(ROW) - high - under - self.dim.measure(words)?.1) / 2.0).round());
        let all = Shape { x: air, y: top, w, h: high, r: high / 2.0 };
        let (wide, out, away) = (self.px(MARK.0), self.px(MARK.1).min(air + top), self.px(MARK.2));
        let mark_x = |at: u32| (air + (w * at as f32 / 100.0 - wide / 2.0).clamp(0.0, w - wide)).round();
        // (With no mark there is nothing the bar keeps from: that is after its end.)
        let gap = mark.map_or((f32::MAX, f32::MAX), |(at, _)| (mark_x(at) - away, mark_x(at) + wide + away));
        bar.paint(|dc| {
            fill_but(dc, all, gap, FAINT)?;
            if part > 0 {
                fill_but(dc, Shape { w: (w * part as f32 / 100.0).max(high), ..all }, gap, tint)?;
            }
            if let Some((at, warns)) = mark {
                fill(dc, Shape { x: mark_x(at), y: top - out, w: wide, h: high + 2.0 * out, r: self.round(wide / 2.0) }, if warns { AMBER } else { WHITE })?;
            }
            self.dim.draw(dc, words, air, top + high + under, w)
        })?;
        *painted = Some((words.to_string(), part, mark, tint));
        Ok(())
    }

    /// The panel has these lines now, as far from one another as the screen has room for: the new ones come in, the others
    /// go to their places, and what is no more leaves. How high it is. Before it opens, and while it is open.
    pub(super) fn end_lines(&mut self, widget: Widget, board: Board) -> Result<f32> {
        let framed = self.framed.is_some();
        let (Board { was, is: mut rows }, open, edge) = (board, self.grown(widget), if framed { 0.0 } else { self.px(EDGE) });
        let room = if framed { f32::MAX } else { self.tallest() };
        let gaps = rows.iter().filter(|row| row.air > 0.0).count().max(1) as f32;
        let between = ((room - 2.0 * edge - rows.iter().map(|row| row.tall).sum::<f32>()) / gaps).floor().max(self.px(CLOSE));
        let mut y = edge;
        let places: Vec<f32> = rows.iter().map(|row| {
            let at = y + row.air.min(between);
            y = at + row.tall;
            at
        }).collect();
        let high = y + edge;
        let size = (self.px(WIDE), high);
        if std::mem::replace(&mut self.widgets[widget as usize].size, size).1 != high && open && !framed {
            self.lay()?;
        }
        if !framed {
            self.widgets[widget as usize].stand.tall(high, open.then_some(self.glass_of(Panel::Widget(widget)).swing()))?;
        }
        for (row, y) in rows.iter_mut().zip(places) {
            // (What stands in a block hangs from its top, however high it is.)
            self.set_piece(widget, &row.piece, (edge, if framed { -y } else { high - y }), row.new)?;
            if std::mem::take(&mut row.new) {
                if open { come(&row.piece.surface, row.old, 140, self.edgeward(self.px(10.0)))? } else { row.piece.surface.visual().SetOpacity(seen(row.old))? }
            }
        }
        self.widgets[widget as usize].rows = rows;
        for row in was {
            row.piece.surface.leave()?;
            self.bin(row);
        }
        Ok(high)
    }

    /// Where what is said at the end of a panel's head ends: before its button.
    pub(super) fn head_end(&self) -> f32 {
        // (A block's has none.)
        if let Some(wide) = self.framed {
            return wide;
        }
        self.px(WIDE - CORNER) - self.px(BUTTON.0) - self.px(4.0) - self.px(EDGE)
    }

    /// The panel, so high, has its button in its head.
    pub(super) fn set_button(&mut self, painter: &Painter, of: Widget, high: f32) -> Result<()> {
        if self.framed.is_some() {
            return Ok(());
        }
        let made = self.button.as_ref().is_none_or(|button| button.of != of);
        if made {
            self.button_away()?;
            let (w, h) = (self.px(BUTTON.0), self.px(BUTTON.1));
            let piece = self.widgets[of as usize].stand.piece(w as u32, h as u32)?;
            let sign = Surface::new(painter, w as u32, h as u32)?;
            sign.paint(|dc| home::sign(dc, &self.glyph, self.screen.scale, 0.0, 0.0, button_of(of).1).map(drop))?;
            let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w, h, r: self.round(BUTTON.1 / 2.0) }, Color { A: 22, ..WHITE })?.hidden()?;
            let inside = piece.surface.visual().Children()?;
            inside.InsertAtTop(sign.visual())?;
            inside.InsertAtTop(light.visual())?;
            self.button = Some(Button { of, piece, sign, light, lit: false, spins: false });
        }
        let at = (self.px(WIDE - CORNER) - self.px(BUTTON.0), high - self.px(CORNER));
        match &self.button {
            // (A new one is there at once: it has no place to come from.)
            Some(button) => self.set_piece(of, &button.piece, at, made),
            None => Ok(()),
        }
    }

    /// The button of the panel that is open: whose it is, and where, in the screen's window.
    pub fn head_button(&self) -> Option<(Widget, Shape)> {
        let widget = Widget::OFFERED.into_iter().chain([Widget::Lumbi]).find(|widget| self.grown(*widget))?;
        let (at, w, h) = (self.panel_at(Panel::Widget(widget)), self.px(BUTTON.0), self.px(BUTTON.1));
        Some((widget, Shape { x: at.x + at.w - self.px(CORNER) - w, y: at.y + self.px(CORNER), w, h, r: h / 2.0 }))
    }

    /// The pointer is on it, or not: the light over it.
    pub(super) fn point_button(&mut self, on: Option<Hit>) -> Result<()> {
        let Some(button) = &mut self.button else { return Ok(()) };
        let on = on == Some(button_of(button.of).0);
        if std::mem::replace(&mut button.lit, on) == on { Ok(()) } else { button.light.fade(if on { 1.0 } else { 0.0 }) }
    }

    /// What it asks for is being done, and its sign turns; or not any more.
    pub fn spin_button(&mut self, of: Widget, on: bool) -> Result<()> {
        self.spin_head(of, on)?;
        match &mut self.button {
            Some(button) if button.of == of && button.spins != on => {
                button.spins = on;
                button.sign.spin(on)
            }
            _ => Ok(()),
        }
    }

    /// It was clicked, and there is nothing to do: one turn says that it was heard.
    pub fn nod_button(&self) -> Result<()> {
        self.nod_head()?;
        self.button.as_ref().filter(|button| !button.spins).map_or(Ok(()), |button| button.sign.round())
    }

    /// The panel goes: its button with it, and the button's name, which has nothing under it now.
    fn button_away(&mut self) -> Result<()> {
        let Some(button) = self.button.take() else { return Ok(()) };
        button.piece.surface.leave()?;
        if let Some(name) = self.peek.take_if(|p| p.on == button_of(button.of).0) {
            name.glass.fade(0.0)?;
            self.bin(name);
        }
        self.bin(button);
        Ok(())
    }

    /// A piece of the panel goes there with the glass, or is there at once.
    pub(super) fn set_piece(&self, widget: Widget, piece: &Piece, (x, up): (f32, f32), new: bool) -> Result<()> {
        match self.framed {
            _ if new || !self.grown(widget) => piece.put(x, up),
            Some(_) => piece.go(x, up, Swing::alone()),
            None => piece.go(x, up, self.glass_of(Panel::Widget(widget)).swing()),
        }
    }
}

/// It comes in `wait` ms from now, travelling the last `way` px; an old one only appears, as far as it is seen.
fn come(what: &Surface, old: bool, wait: u32, way: f32) -> Result<()> {
    if !old {
        return what.enter_after(wait, 0.0, way);
    }
    what.visual().SetOpacity(0.0)?;
    what.fade_after(wait, OLD)
}

#[cfg(test)]
mod switching {
    use super::*;

    /// From one panel to another each has its own button, in its place, from the start; and shut, none.
    #[test]
    fn each_panel_has_its_own_button() -> Result<()> {
        let widgets = vec![Widget::Load, Widget::Devices, Widget::Ai];
        for look in [lumbak_core::settings::Look::Islands, lumbak_core::settings::Look::Base] {
            let mut t = seen::Seen::with(lumbak_core::settings::Settings { look, widgets: widgets.clone(), ..Default::default() }, 1.0)?;
            let history = crate::load::Loads::made_up(|_| {}).history;
            for widget in [Widget::Load, Widget::Devices, Widget::Load, Widget::Devices, Widget::Devices] {
                if widget == Widget::Load { t.bar.history(&t.painter, &history)? } else { t.bar.batteries(&t.painter, &[])? }
                t.bar.open(Some(Panel::Widget(widget)))?;
                assert!(t.bar.button.as_ref().is_some_and(|button| button.of == widget), "{widget:?}");
                seen::looked_at(&t, &format!("switch-{look:?}-{widget:?}"))?;
            }
            t.bar.open(None)?;
            assert!(t.bar.button.is_none());
        }
        Ok(())
    }
}
