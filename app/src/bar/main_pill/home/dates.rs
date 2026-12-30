//! The month, for the panel, the clock's own and the Start menu.
use super::*;

/// How a month is laid: from the left of the panel to its name; and whether that and the arrows are under the days, not over them.
#[derive(Clone, Copy)]
pub(in crate::bar) struct Head {
    pub name: f32,
    pub under: bool,
}

/// The month to be shown: today, which one it is, its name, and those of the days from Monday. `big`: in the calendar, with a title, six
/// weeks always, and arrows of its own.
pub(in crate::bar) struct Days<'a> {
    pub today: Date,
    pub shown: (i32, u8),
    pub name: &'a str,
    pub days: [&'a str; 7],
    pub big: bool,
}

impl Bar {
    /// How big the clock's panel is.
    pub(in crate::bar) fn dates_size(&self) -> (f32, f32) {
        self.dates.size
    }

    /// How high the month is, whichever it is: room for six weeks, for its arrows to stay under the pointer.
    pub(in crate::bar) fn month_high(&self) -> f32 {
        self.px(MONTH + DAYS) + self.px(WEEK) * 6.0
    }

    /// The month, as wide as `inner` from `edge` and from `y` down, with weeks so high: earlier, later and the days' names, which stay; its name (a click goes back to
    /// today) and its days, which are another piece for each month.
    pub(in crate::bar) fn month(&self, home: &Home, at: (f32, f32, f32), week: f32, head: Option<Head>, told: &mut Told) -> Result<()> {
        self.month_of(&Days { today: home.today, shown: home.shown, name: home.month, days: home.days, big: false }, at, week, head, told)
    }

    /// How big the box of a day is.
    pub(in crate::bar) fn day_side(&self, (cell, week): (f32, f32), big: bool) -> f32 {
        self.px(if big { 38.0 } else { 32.0 }).min(week - self.px(2.0)).min(cell)
    }

    /// Each day is a way to the calendar, and has a dot under it if it has something, or two.
    pub(in crate::bar) fn month_of(&self, of: &Days, (edge, y, inner): (f32, f32, f32), week: f32, head: Option<Head>, told: &mut Told) -> Result<()> {
        let (scale, soft, accent) = (self.screen.scale, self.soft(), self.accent(false));
        let px = |v: f32| (v * scale).round();
        let (wide, face, dim) = (edge + inner, &self.face, &self.dim);
        let cell = (inner / 7.0).floor();
        let middle = |dc: &Context, text: &Text, s: &str, x: f32, y: f32, h: f32| -> Result<()> {
            let (tw, th) = text.measure(s)?;
            text.draw(dc, s, x + ((cell - tw) / 2.0).round(), y + ((h - th) / 2.0).round(), f32::MAX)
        };
        let (side, name) = (self.day_side((cell, week), of.big), if of.big { &self.title } else { face });
        let inset = |room: f32| ((room - side) / 2.0).round();
        let head = head.unwrap_or(Head { name: if of.big { edge + inset(cell) } else { edge }, under: false });
        let [earlier, later, back] = if of.big { [Does::Earlier, Does::Later, Does::Today].map(Spot::Plan) } else { [Spot::Earlier, Spot::Later, Spot::Today] };
        let arrows = edge + inner - px(72.0);
        // From `y`: its name and the arrows, the days' names, and the first week.
        let (top, names, first) = if head.under { (px(DAYS) + week * 6.0, 0.0, px(DAYS)) } else { (0.0, px(MONTH), px(MONTH + DAYS)) };
        told.show(Key::Frame, (0.0, y + top), (wide, px(MONTH)), String::new(), &mut |dc, spots| {
            spots.push((sign(dc, &self.glyph, scale, arrows, -px(2.0), "\u{E76B}")?, earlier));
            spots.push((sign(dc, &self.glyph, scale, arrows + px(38.0), -px(2.0), "\u{E76C}")?, later));
            Ok(())
        })?;
        told.show(Key::Names, (0.0, y + names), (wide, px(DAYS)), String::new(), &mut |dc, _| {
            of.days.iter().enumerate().try_for_each(|(i, day)| middle(dc, dim, day, edge + cell * i as f32, 0.0, px(DAYS)))
        })?;
        let faint = |pen: &Text, a: u8| pen.tinted(Color { A: a, ..pen.colour() });
        let (ink, light) = (accent::ink(accent, accent::WORDS), self.accent(true));
        let (today, weekend, outside) = (face.tinted(ink), faint(face, 200), if of.big { faint(face, 100) } else { dim.clone() });
        let (year, month) = of.shown;
        let weeks = if of.big { month::six(year, month, First::Monday, of.today).to_vec() } else { month::grid(year, month, First::Monday, of.today) };
        let marks = crate::feeds::plan::marks(weeks[0][0].date);
        told.show(Key::Month(year, month, accent), (0.0, y), (wide, px(MONTH + DAYS) + week * 6.0), format!("{:?} {week} {marks:?}", of.today), &mut |dc, spots| {
            // (Its light has as much at each side of it.)
            let ((long, tall), high, pad) = (name.measure(of.name)?, px(MONTH - 4.0), px(9.0));
            let long = long.ceil();
            spots.push((Shape { x: head.name - pad, y: top, w: (long + 2.0 * pad).min(arrows - head.name), h: high, r: high / 2.0 * soft }, back));
            name.draw(dc, of.name, head.name, top + if of.big { ((high - tall) / 2.0).round() } else { px(6.0) }, arrows - head.name - px(4.0))?;
            for (row, days) in weeks.iter().enumerate() {
                for (i, day) in days.iter().enumerate() {
                    let (x, y) = (edge + cell * i as f32, first + week * row as f32);
                    let own = Shape { x: x + inset(cell), y: y + inset(week), w: side, h: side, r: px(11.0) * soft };
                    if day.today {
                        fill(dc, own, accent)?;
                    }
                    middle(dc, if day.today { &today } else if day.outside { &outside } else if i > 4 { &weekend } else { face }, &day.date.day.to_string(), x, y, week)?;
                    let (many, dot) = (f32::from(marks[row * 7 + i]), px(4.0));
                    let colour = if day.today { ink } else if day.outside || day.date < of.today { Color { A: 110, ..light } } else { light };
                    let (from, down) = (own.x + ((side - many * dot - (many - 1.0) * px(2.0)) / 2.0).round(), px(11.0).min(side / 2.0 - dot - px(2.0)).round());
                    for n in 0..marks[row * 7 + i] {
                        fill(dc, Shape { x: from + f32::from(n) * (dot + px(2.0)), y: y + (week / 2.0).round() + down, w: dot, h: dot, r: dot / 2.0 }, colour)?;
                    }
                    spots.push((own, Spot::Plan(Does::Day(day.date))));
                }
            }
            Ok(())
        })
    }

    /// The month is the clock's and not the main pill's: by itself, or under the quick settings where the clock is joined to them. (A flat bar's clock has a
    /// calendar of its own.)
    pub(in crate::bar) fn month_apart(&self) -> bool {
        self.chosen.calendar_on_clock && !self.flat()
    }
}
