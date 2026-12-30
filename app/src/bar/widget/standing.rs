//! A widget's pill at a side of the screen: its values one under another, each with its ring (if it was asked for), its
//! mark and its number in lines, all in the middle of a pill as narrow as an app's tile. The rest is the same: what is
//! painted once, the figures that move, and the short way of telling it when the row has to fit.
use super::*;

/// Between two values, in each look: with rings or charts, more than from those to their own number.
pub(super) const BETWEEN: [f32; 3] = [9.0, 14.0, 14.0];
/// From the ring to the mark, and how much closer than their boxes two lines are.
const UNDER: f32 = 2.0;
const CLOSER: f32 = 4.0;

/// A rate without its "/s", which has no room and which its arrow says.
fn short(says: &str) -> &str {
    says.strip_suffix("/s").unwrap_or(says)
}

/// And with its arrow beside it, and no room for a space: "1.2M".
fn least(says: &str) -> String {
    says.strip_suffix("B/s").unwrap_or(says).replace(' ', "")
}

impl Item {
    /// `Item::tell`, in lines: each number in the middle of its own, whatever its figures.
    pub(super) fn tell_standing(&self, says: &Says) -> Result<()> {
        let tell = |(count, _, _, y): &(Digits, f32, bool, f32), text: &str| {
            count.show(text)?;
            count.place(((self.name.size().0 as f32 - count.wide(text)) / 2.0).round(), *y)
        };
        match says {
            Says::One(text, _) => self.counts.iter().try_for_each(|count| tell(count, short(text))),
            Says::Nothing => Ok(()),
            // (What goes over what comes, as lying.)
            Says::Pack([down, up]) => self.counts.iter().zip([("↑", up), ("↓", down)]).try_for_each(|(count, (arrow, text))| tell(count, &format!("{arrow}{}", least(text)))),
        }
    }
}

impl Bar {
    /// How long that widget's pill would be on a bar that runs the other way, near enough: what it tells there is not made here.
    pub(in crate::bar) fn turned_long(&self, widget: Widget) -> f32 {
        let (stands, items) = (!self.stands(), &self.widgets[widget as usize].items);
        let Some(first) = items.first() else { return 0.0 };
        let size = |text: &Text, of: &str| text.measure(of).unwrap_or_default();
        let (closer, figures) = (self.px(CLOSER), size(&self.face, "00%"));
        let long = |item: &Item| {
            let (pack, chart, ring) = (item.counts.len() == 2, item.chart.is_some(), item._ring.is_some());
            let word = if let Mark::Word(word) = &item.mark { size(&self.dim, word) } else { (self.px(LOGO), self.px(LOGO)) };
            if stands {
                let told = if pack { 2.0 * self.px(LINE) } else { word.1 + figures.1 - closer };
                told + if ring { self.px(RING) + self.px(UNDER) } else { 0.0 } + if chart { self.px(SPARK.1) + closer } else { 0.0 }
            } else {
                let told = if pack { size(&self.dim, "999 MB/s").0 + 2.0 * self.px(BY) } else { word.0 + self.px(AFTER) + figures.0 };
                told + if ring { self.px(RING) + self.px(BESIDE) } else { 0.0 } + if chart { self.px(TO) + self.px(SPARK.0) } else { 0.0 }
            }
        };
        let between = if stands { BETWEEN } else { super::BETWEEN }[first.look as usize];
        items.iter().map(long).sum::<f32>() + self.px(between) * (items.len() - 1) as f32 + 2.0 * self.px(crate::bar::row::standing::air(stands))
    }

    /// `Bar::item`, in lines.
    pub(super) fn standing_item(&self, widget: Widget, painter: &Painter, value: &Value, look: ValueLook) -> Result<Item> {
        let (across, closer, scale) = (self.px(self.high()), self.px(CLOSER), self.screen.scale);
        let centred = |w: f32| ((across - w) / 2.0).round().max(0.0);
        let face = self.flat.as_ref().map_or(&self.face, |f| &f.word);
        let small = self.pens.as_ref().map_or(face, |pens| &pens.small);
        let sheet = |high: f32| Surface::new(painter, across as u32, high as u32);
        // As in `Bar::item`, with "wide" for how high.
        let (tag, counts, ring, at, wide, slim) = match (&value.says, &value.mark) {
            (Says::Pack(_), _) => {
                // (The arrows go with the figures: with a place of their own there would be no air at the sides.)
                let line = || Digits::new(painter, small, "0123456789. KMG↓↑", 6);
                let (over, under, step) = (line()?, line()?, self.px(LINE));
                let wide = step + under.high();
                (sheet(1.0)?, vec![(over, 0.0, false, 0.0), (under, 0.0, false, step)], None, 0.0, wide, wide)
            }
            (says, mark) => {
                let (ring_w, ringed) = (self.px(if matches!(mark, Mark::Logo(_)) { RINGED.0 } else { RING }), value.level.is_some());
                // How big the mark is, where it starts, and where the number does: a word's box has air of its own.
                let ((mark_w, mark_h), start, ends, at) = match mark {
                    Mark::Word(word) => {
                        let (size, start) = (self.dim.measure(word)?, if ringed { ring_w + self.px(UNDER) } else { 0.0 });
                        (size, start, start + size.1, start + size.1 - closer)
                    }
                    Mark::Logo(_) => {
                        let (side, all) = if ringed { (self.px(RINGED.1), ring_w) } else { (self.px(LOGO), self.px(LOGO)) };
                        ((side, side), ((all - side) / 2.0).round(), all, all)
                    }
                    Mark::Device(kind, charge) => ((self.device_wide(painter, *kind, *charge)?, self.px(LOGO)), 0.0, self.px(LOGO), self.px(LOGO)),
                };
                let of = if let Says::One(_, of) = says { Some(*of) } else { None };
                let mold = value.mold();
                // ponytail: past "123 mil $" an amount is cut at both ends of its pill; a second line, if anyone has that much.
                let pen = match of {
                    None | Some(Of::Hundred) => face,
                    Some(Of::Sum) if face.measure(&mold)?.0 <= across - 2.0 * closer => face,
                    _ => small,
                };
                let count = of.map(|of| digits(painter, &pen.tinted(value.tint()), of, &mold)).transpose()?.map(|(count, _)| count);
                let high = count.as_ref().map_or(0.0, Digits::high);
                // (With no number it ends a little under its mark: what is after it is as far as from one that has it.)
                let wide = if count.is_some() { at + high } else { ends + closer };
                let slim = match look {
                    _ if matches!(of, Some(Of::Second)) => wide,
                    _ if matches!(mark, Mark::Device(..)) => ends + closer,
                    ValueLook::Rings if ringed => ends,
                    ValueLook::Rings | ValueLook::Charts => wide,
                    ValueLook::Numbers => high,
                };
                let tag = sheet(ends)?;
                tag.paint(|dc| match mark {
                    Mark::Word(word) => self.dim.draw(dc, word, centred(mark_w), start, across),
                    Mark::Logo(ai) => plans::brand(dc, *ai, (centred(mark_w), start), mark_h, 1.0),
                    Mark::Device(kind, charge) => self.draw_device(painter, dc, (*kind, *charge), (centred(mark_w), ends / 2.0), value.tint()),
                })?;
                let ring = value.level.map(|level| Ring::new(painter, level, ring_w, THICK * scale, self.lit(true), REST.into())).transpose()?;
                if let Some(ring) = &ring {
                    ring.place(centred(ring_w), 0.0)?;
                }
                (tag, count.map(|count| (count, 0.0, false, at)).into_iter().collect(), ring, at, wide, slim)
            }
        };
        // The chart is as big as lying, under it all.
        let (chart, wide, slim) = if value.chart.is_empty() { (None, wide, slim) } else {
            let (w, high) = (self.px(SPARK.0), self.px(if matches!(value.says, Says::Pack(_)) { SPARK.2 } else { SPARK.1 }));
            let chart = Surface::new(painter, w as u32, high as u32)?;
            chart.place(centred(w), wide)?;
            (Some((chart, Vec::new(), WHITE)), wide + high + closer, wide)
        };
        // (As wide as the pill: `tell_standing` goes by it.)
        let name = sheet(1.0)?;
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
        let pin = Pin::new(painter, (across, wide))?;
        pin.visual().Children()?.InsertAtTop(name.visual())?;
        if self.grown(widget) && !self.apart() {
            pin.visual().SetOpacity(0.0)?;
        }
        pin.on(&self.widgets[widget as usize].glass, across)?;
        // (Its air at the top and the foot of its box goes over what is before and after it.)
        let item = Item { mark: value.mark.clone(), mold: value.mold(), look, pin, name, tag, counts, _ring: ring, chart, at, wide: wide - closer, slim: slim - closer, old: value.old, stands: true };
        if self.fit.narrow[widget as usize] {
            item.fold(true)?;
        }
        Ok(item)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::row::fit::tests::Trial;
    use super::*;
    use lumbak_core::settings::Settings;

    /// Down and up, the widest there are, with air at both sides of the pill; and in the short way the charts go, and
    /// nothing else moves.
    #[test]
    fn what_the_network_moves_fits_across_the_pill() -> Result<()> {
        for look in [ValueLook::Numbers, ValueLook::Rings, ValueLook::Charts] {
            let t = Trial::with(Settings { position: Edge::Left, load_look: look, devices_kinds: vec![lumbak_core::devices::Kind::Gamepad], ..Settings::default() })?;
            let both = t.bar.widgets[Widget::Load as usize].items.iter().find(|item| item.counts.len() == 2).unwrap();
            assert!(both.counts[0].0.wide("↓000M") <= t.bar.high() - 4.0);
            // (And a controller's battery, which Windows only knows more or less.)
            let about = &t.bar.widgets[Widget::Devices as usize].items[0].counts[0].0;
            assert!(about.wide("~100%") <= t.bar.high() - 4.0);
            assert_eq!((both.chart.is_some(), both.slim < both.wide), (look == ValueLook::Charts, look == ValueLook::Charts));
        }
        Ok(())
    }

    #[test]
    fn a_rate_is_told_without_its_second() {
        assert_eq!([short("1.2 MB/s"), short("40%"), short("–")], ["1.2 MB", "40%", "–"]);
        assert_eq!(least("999 KB/s"), "999K");
    }
}
