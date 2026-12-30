//! The timers, and what the big blocks have: the dial, the week and what is to be done.
use super::*;

impl Bar {
    /// The timers there are to start, or the one that runs, in the same way.
    pub(super) fn timers(&self, home: &Home, (edge, y, inner): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let soft = self.soft();
        let (face, dim, title, glyph, wide) = (&self.face, &self.dim, &self.title, &self.glyph, edge + inner);
        let sign = |dc: &Context, x: f32, y: f32, what: &str| sign(dc, glyph, scale, x, y, what);
        // A timer: three to start with, or the one that runs.
        match &home.timer {
            None => told.show(Key::Chips, (0.0, y), (wide, px(ROW)), String::new(), &mut |dc, spots| {
                let mut x = edge;
                let focus = crate::say("Focus 25 min", "Concentración 25 min");
                for (text, spot) in [("5 min", Spot::Timer(5, false)), ("15 min", Spot::Timer(15, false)), (focus, Spot::Timer(25, true))] {
                    // (In a narrow block, as many as there is room for.)
                    if x + face.measure(text)?.0 + px(26.0) > edge + inner {
                        break;
                    }
                    let at = chip(dc, face, scale, soft, x, px(2.0), text)?;
                    x += at.w + px(8.0);
                    spots.push((at, spot));
                }
                Ok(())
            })?,
            Some((left, kind, paused)) => {
                // Every figure has the room of a 0, so that what follows the time stays still.
                let (lw, lh) = title.measure(&left.replace(|c: char| c.is_ascii_digit(), "0"))?;
                told.show(Key::Running, (0.0, y), (wide, px(ROW)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, edge + inner - px(34.0), px(2.0), "\u{E711}")?, Spot::End));
                    Ok(())
                })?;
                let (kw, kh) = dim.measure(kind)?;
                told.show(Key::Doing(kind.to_string()), (edge + lw + px(10.0), y + ((px(ROW) - kh) / 2.0).round() + px(2.0)), (kw.ceil() + 2.0, kh.ceil()), String::new(), &mut |dc, _| dim.draw(dc, kind, 0.0, 0.0, f32::MAX))?;
                told.show(Key::Pause(*paused), (edge + inner - px(72.0), y + px(2.0)), (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, 0.0, 0.0, if *paused { "\u{E768}" } else { "\u{E769}" })?, Spot::Pause));
                    Ok(())
                })?;
                told.show(Key::Left, (edge, y + ((px(ROW) - lh) / 2.0).round()), (lw + px(2.0), lh), left.clone(), &mut |dc, _| title.draw(dc, left, 0.0, 0.0, f32::MAX))?;
            }
        }
        Ok(())
    }

    /// A timer with room for its ring: what is left of it is how full that is, with the time and what starts or stops it inside; and beside
    /// it, if there is room, two more to start, or what it is.
    pub(in crate::bar) fn dial(&self, painter: &Painter, home: &Home, (wide, room): (f32, f32), told: &mut Told) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let soft = self.soft();
        let (face, dim, title, glyph, accent) = (&self.face, &self.dim, &self.title, &self.glyph, self.accent(false));
        let sign = |dc: &Context, x: f32, y: f32, what: &str| sign(dc, glyph, scale, x, y, what);
        let side = room.min(wide).min(px(DIAL.1));
        let beside = wide - side - px(16.0);
        let more = beside >= px(76.0);
        let (x, y) = (if more { 0.0 } else { ((wide - side) / 2.0).round() }, ((room - side) / 2.0).round());
        told.show(Key::Dial(accent), (x, y), (side, side), String::new(), &mut |_, _| Ok(()))?;
        let left = home.timer.as_ref().map_or("25:00", |t| &t.0);
        let (lw, lh) = title.measure(&left.replace(|c: char| c.is_ascii_digit(), "0"))?;
        let mid = y + (side / 2.0).round();
        told.show(Key::Left, (x + ((side - lw) / 2.0).round(), mid - lh + px(4.0)), (lw + px(2.0), lh), left.to_string(), &mut |dc, _| title.draw(dc, left, 0.0, 0.0, f32::MAX))?;
        let (under, right) = ((x + ((side - px(34.0)) / 2.0).round(), mid + px(6.0)), x + side + px(16.0));
        match &home.timer {
            None => {
                told.show(Key::Go, under, (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, 0.0, 0.0, "\u{E768}")?, Spot::Timer(25, true)));
                    Ok(())
                })?;
                if more {
                    told.show(Key::Chips, (right, mid - px(36.0)), (beside, px(72.0)), String::new(), &mut |dc, spots| {
                        for (n, (text, minutes)) in [("5 min", 5), ("15 min", 15)].into_iter().enumerate() {
                            spots.push((chip(dc, face, scale, soft, 0.0, px(40.0) * n as f32, text)?, Spot::Timer(minutes, false)));
                        }
                        Ok(())
                    })?;
                }
            }
            Some((_, kind, paused)) => {
                told.show(Key::Pause(*paused), under, (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, 0.0, 0.0, if *paused { "\u{E768}" } else { "\u{E769}" })?, Spot::Pause));
                    Ok(())
                })?;
                let kh = dim.measure(kind)?.1;
                if more {
                    told.show(Key::Doing(kind.to_string()), (right, mid - kh - px(4.0)), (beside, kh.ceil()), String::new(), &mut |dc, _| dim.draw(dc, kind, 0.0, 0.0, beside))?;
                }
                // (Beside it, under what it is; or in the corner the ring leaves.)
                let at = if more { (right - px(8.0), mid) } else { (wide - px(34.0), 0.0) };
                told.show(Key::Running, at, (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, 0.0, 0.0, "\u{E711}")?, Spot::End));
                    Ok(())
                })?;
            }
        }
        for part in told.parts.iter_mut().filter(|p| matches!(p.key, Key::Dial(_))) {
            let ring = match &part.ring {
                Some(ring) => ring,
                None => {
                    let level = Level::new(painter)?;
                    let ring = Ring::new(painter, &level, side, THICK * scale, self.lit(false), crate::bar::widget::REST.into())?;
                    part.piece.surface.visual().Children()?.InsertAtTop(ring.visual())?;
                    part.ring.insert((level, ring))
                }
            };
            ring.0.go(home.part)?;
        }
        Ok(())
    }

    /// This week, each day under its initial and today marked, as high as `high` from `y` down.
    pub(super) fn week(&self, home: &Home, (y, wide, high): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let (accent, cell) = (self.accent(false), (wide / 7.0).floor());
        let today = home.today;
        told.show(Key::Week(accent), (0.0, y), (wide, high), format!("{today:?}"), &mut |dc, _| {
            let weeks = month::grid(today.year, today.month, First::Monday, today);
            let Some(days) = weeks.iter().find(|week| week.iter().any(|day| day.today)) else { return Ok(()) };
            let ((_, dh), (_, nh)) = (self.dim.measure("0")?, self.face.measure("0")?);
            let top = ((high - dh - nh) / 2.0).round();
            for (i, (day, name)) in days.iter().zip(home.days).enumerate() {
                let ink = accent::ink(accent, accent::WORDS);
                let (dim, face) = if day.today { (self.dim.tinted(ink), self.face.tinted(ink)) } else { (self.dim.clone(), self.face.clone()) };
                if day.today {
                    let w = cell.min(self.px(48.0));
                    fill(dc, Shape { x: cell * i as f32 + ((cell - w) / 2.0).round(), y: 0.0, w, h: high, r: if self.flat() { 0.0 } else { self.px(14.0) } }, accent)?;
                }
                for (text, what, y) in [(&dim, name, top), (&face, &*day.date.day.to_string(), top + dh)] {
                    text.draw(dc, what, cell * i as f32 + ((cell - text.measure(what)?.0) / 2.0).round(), y, f32::MAX)?;
                }
            }
            Ok(())
        })
    }

    /// The box to write what there is to do in, and under it all there is; how high they are.
    pub(in crate::bar) fn todo(&self, home: &Home, wide: f32, told: &mut Told) -> Result<f32> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (round, high) = (if self.flat() { 0.0 } else { px(PART / 2.0) }, px(PART));
        told.show(Key::Write, (0.0, 0.0), (wide, high), String::new(), &mut |dc, spots| {
            let at = Shape { x: 0.0, y: 0.0, w: wide, h: high, r: round };
            fill(dc, at, RAISED)?;
            spots.extend([(at, Spot::Answer(TODO)), (Shape { x: wide - high, w: high, ..at }, Spot::Send(TODO))]);
            Ok(())
        })?;
        let mut y = high + px(8.0);
        for thing in home.todo {
            self.to_do(thing, (0.0, y), wide, told)?;
            y += px(DO);
        }
        Ok(y)
    }

    /// One of the things there are to do, there.
    pub(in crate::bar) fn to_do(&self, thing: &Thing, at: (f32, f32), wide: f32, told: &mut Told) -> Result<()> {
        let (px, high) = (|v: f32| self.px(v), self.px(DO));
        told.show(Key::Do(thing.id, thing.done), at, (wide, high), thing.text.clone(), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, w: wide, h: high, r: if self.flat() { 0.0 } else { px(12.0) } }, Spot::Did(thing.id)));
            self.ticked(dc, (&thing.text, thing.done), high, wide - px(36.0 + 34.0))?;
            spots.push((sign(dc, &self.glyph.tinted(self.dim.colour()), self.screen.scale, wide - px(34.0), px(1.0), "\u{E711}")?, Spot::Undo(thing.id)));
            Ok(())
        })
    }

    /// The round tick of something, and what it says in so much room: crossed out once it is done.
    pub(in crate::bar) fn ticked(&self, dc: &Context, (text, done): (&str, bool), high: f32, room: f32) -> Result<()> {
        let (px, (mark, words)) = (|v: f32| self.px(v), if done { (self.glyph.tinted(self.accent(true)), &self.dim) } else { (self.glyph.clone(), &self.face) });
        sign(dc, &mark, self.screen.scale, 0.0, ((high - px(32.0)) / 2.0).round(), if done { "\u{E930}" } else { "\u{EA3A}" })?;
        let (x, (w, h)) = (px(36.0), words.measure(text)?);
        let y = ((high - h) / 2.0).round();
        words.draw(dc, text, x, y, room)?;
        if done { fill(dc, Shape { x, y: y + (h * 0.55).round(), w: w.min(room), h: px(1.0), r: 0.0 }, words.colour()) } else { Ok(()) }
    }
}
