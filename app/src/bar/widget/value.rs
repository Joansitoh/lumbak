//! What a widget says in its pill: a value with its ring, its bar, its line or its number.
use super::*;

/// What a value is known by on the pill.
#[derive(Clone, PartialEq)]
pub(in crate::bar) enum Mark {
    Word(Cow<'static, str>),
    Logo(Ai),
    /// What a device is, and how its battery is.
    Device(Kind, Charge),
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::bar) enum Charge {
    Fine,
    Low,
    Charging,
}

/// What a number is of, which says the room it needs.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::bar) enum Of {
    Hundred,
    /// The same, more or less.
    About,
    /// So much a second.
    Second,
    /// It has no end: money, credits.
    Sum,
}

pub(in crate::bar) enum Says {
    /// No number: its mark is all there is.
    Nothing,
    One(String, Of),
    /// What comes and what goes, so much a second each, in the room of one: two small lines, what comes under and to the
    /// left with its arrow before it, and what goes over and to the right with its arrow after it.
    Pack([String; 2]),
}

/// A line of how something has been, oldest first: parts of 1, and none where nobody looked.
pub(in crate::bar) type Been = Vec<Option<f32>>;

/// A value the pill tells.
pub(in crate::bar) struct Value<'a> {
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
    pub(super) fn mold(&self) -> String {
        match &self.says {
            Says::One(text, Of::Sum) => text.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect(),
            Says::One(_, Of::About) => "~".to_string(),
            _ => String::new(),
        }
    }

    /// What its mark and its number are written with.
    pub(super) fn tint(&self) -> Color {
        if matches!(self.mark, Mark::Device(_, Charge::Low)) { LOW } else { WHITE }
    }
}

/// And as it shows.
pub(super) struct Item {
    pub(super) mark: Mark,
    pub(super) mold: String,
    pub(super) look: ValueLook,
    /// Where it is on the pill, whatever width that has on its way.
    pub(super) pin: Pin,
    /// Nothing itself: the mark, the ring and the numbers are on it, and come and go with it.
    pub(super) name: Surface,
    pub(super) tag: Surface,
    /// Each number, where it starts, or with `true` where it ends, and how low.
    pub(super) counts: Vec<(Digits, f32, bool, f32)>,
    pub(super) _ring: Option<Ring>,
    /// Its chart, and what was last painted on it.
    pub(super) chart: Option<(Surface, Vec<Been>, Color)>,
    /// How far from its left the number is, and how wide all of it is; and told the short way, without its mark or,
    /// with a ring, without its number, or without its chart. (What has no short way is as wide in it.)
    pub(super) at: f32,
    pub(super) wide: f32,
    pub(super) slim: f32,
    pub(super) old: bool,
    /// On a bar at a side: its things are one under another (`standing`), and "wide" is how high.
    pub(super) stands: bool,
}

impl Item {
    pub(super) fn is(&self, value: &Value, look: ValueLook) -> bool {
        // (One that had no number to tell has the ring's place empty: with one, it is another.)
        self.mark == value.mark && self.look == look && self.mold == value.mold() && self._ring.is_some() == value.level.is_some() && self.counts.is_empty() == matches!(value.says, Says::Nothing) && self.chart.is_none() == value.chart.is_empty()
    }

    /// Its chart draws these: painted only if they are others, or of another colour.
    pub(super) fn draw(&mut self, been: Vec<Been>, scale: f32, tint: Color) -> Result<()> {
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
    pub(super) fn tell(&self, says: &Says) -> Result<()> {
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

    pub(super) fn width(&self, narrow: bool) -> f32 {
        if narrow { self.slim } else { self.wide }
    }

    /// Told the short way from now on, or whole again. With a ring it is the number that goes (and by a device: how much, of
    /// what?), and with charts the chart;
    /// without, the mark, and the number takes its place.
    pub(super) fn fold(&self, narrow: bool) -> Result<()> {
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

/// What shows a value's number, and its room: always that of the widest it says, so nothing moves when it changes. (Of
/// 100 that is two figures and the sign: a third runs into the air after it.)
pub(in crate::bar) fn count(painter: &Painter, text: &Text, rate: bool) -> Result<(Digits, f32)> {
    if rate { digits(painter, text, Of::Second, "") } else { digits(painter, text, Of::Hundred, "") }
}

/// The same for whatever it counts. An amount has the room of its own figures (`mold`).
pub(super) fn digits(painter: &Painter, text: &Text, of: Of, mold: &str) -> Result<(Digits, f32)> {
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

/// What is painted of a thing: its mark, its numbers, its ring and its chart, as an [`Item`] has them.
type Parts<'a> = (&'a Surface, &'a [(Digits, f32, bool, f32)], &'a Option<Ring>, &'a Option<(Surface, Vec<Been>, Color)>);

impl Bar {
    pub(super) fn item(&self, widget: Widget, painter: &Painter, value: &Value, look: ValueLook) -> Result<Item> {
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
        let pin = self.pinned(painter, (widget, value.old), &name, (&tag, &counts, &ring, &chart), ((wide, h), h))?;
        let item = Item { mark: value.mark.clone(), mold: value.mold(), look, pin, name, tag, counts, _ring: ring, chart, at, wide, slim, old: value.old, stands: false };
        if self.fit.narrow[widget as usize] {
            item.fold(true)?;
        }
        Ok(item)
    }

    /// The parts of one, held by its name; and that by its pin, on the widget's glass. `size`: of the pin; `across`: how far the glass goes across.
    pub(super) fn pinned(&self, painter: &Painter, (widget, old): (Widget, bool), name: &Surface, (tag, counts, ring, chart): Parts, (size, across): ((f32, f32), f32)) -> Result<Pin> {
        name.visual().SetOpacity(seen(old))?;
        let inside = name.visual().Children()?;
        inside.InsertAtTop(tag.visual())?;
        counts.iter().try_for_each(|(count, ..)| inside.InsertAtTop(count.visual()))?;
        if let Some(ring) = ring {
            inside.InsertAtTop(ring.visual())?;
        }
        if let Some((chart, ..)) = chart {
            inside.InsertAtTop(chart.visual())?;
        }
        let pin = Pin::new(painter, size)?;
        pin.visual().Children()?.InsertAtTop(name.visual())?;
        if self.grown(widget) && !self.apart() {
            pin.visual().SetOpacity(0.0)?;
        }
        pin.on(&self.widgets[widget as usize].glass, across)?;
        Ok(pin)
    }
}
