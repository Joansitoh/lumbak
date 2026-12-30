//! The list: the boxes over it, a row for each message, and the keys that go with them.
use super::*;

impl Bar {
    /// Beside the lists, from `x`: each mailbox, by its mark and its name while there is room for them, to see only what came to it.
    // ponytail: some seven fit by their marks alone. A page of them if anyone has more.
    pub(super) fn mail_owners(&self, laying: &mut Laying, x: f32, told: &Told) -> Result<()> {
        if told.boxes.len() < 2 {
            return Ok(());
        }
        let (px, high, soft) = (|v: f32| self.px(v), self.px(CHIP), self.soft());
        let (y, side, end) = (px(EDGE) + px(HEAD) + px(AIR), px(OWNER), px(WIDE) - px(EDGE));
        let mut wide = Vec::new();
        for one in &told.boxes {
            wide.push(px(7.0) + side + px(5.0) + self.dim.measure(&one.short)?.0.ceil() + px(10.0));
        }
        let from = x + px(6.0);
        let named = from + wide.iter().sum::<f32>() + px(5.0) * (wide.len() - 1) as f32 <= end;
        // (Against the end: they are another kind of choice than the two before them.)
        let step = |w: f32| w + px(5.0);
        let all = wide.iter().map(|w| step(if named { *w } else { high })).sum::<f32>() - px(5.0);
        let mut x = (end - all).max(from);
        for (n, one) in told.boxes.iter().enumerate() {
            let at = Shape { x, y, w: if named { wide[n] } else { high }, h: high, r: high / 2.0 * soft };
            if at.x + at.w > end {
                break;
            }
            let on = self.quick.mail.only.as_ref() == Some(&one.address);
            laying.spots.push((at, Spot::Mail(Act::Only(n))));
            laying.piece(Key::Mail(Bit::Only(one.address.clone(), on, named)), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, if on { self.accent(false) } else { RAISED })?;
                let left = if named { px(7.0) } else { ((high - side) / 2.0).round() };
                self.mail_mark(dc, (one.mark, &one.address), Shape { x: left, y: ((high - side) / 2.0).round(), w: side, h: side, r: side / 2.0 }, on)?;
                if named {
                    let pen = self.dim.tinted(if on { accent::ink(self.accent(false), accent::WORDS) } else { WHITE });
                    pen.draw(dc, &one.short, left + side + px(5.0), ((high - pen.measure(&one.short)?.1) / 2.0).round(), f32::MAX)?;
                }
                Ok(())
            })?;
            x += step(at.w);
        }
        Ok(())
    }

    /// A mailbox's mark: its provider's, or its letter if nobody knows it. `on`: over the accent, which may be of its colours.
    fn mail_mark(&self, dc: &Context, (mark, address): (&str, &str), at: Shape, on: bool) -> Result<()> {
        match marks::of(mark).filter(|_| mark != marks::ANY) {
            Some(of) => {
                if on {
                    let out = self.px(2.0);
                    fill(dc, Shape { x: at.x - out, y: at.y - out, w: at.w + 2.0 * out, h: at.h + 2.0 * out, r: at.r + out }, WHITE)?;
                }
                lumbak_compose::mark(dc, of, (at.x, at.y), at.w)
            }
            None => self.form_circle(dc, at, (&letter(address), hue(address, "", HUES.len())), &self.quick.style.little),
        }
    }

    /// Who a message is from and its subject go `into` its page from its row in the list, which is `y` px down, or back to it: those of
    /// the page are what is seen of them meanwhile.
    pub(super) fn mail_travels(&self, stand: &Stand, (row, y): (&Part, f32), page: &[Part], into: bool) -> Result<()> {
        let (places, swing) = (self.mail_places(row.at)?, Swing::alone());
        let all = stand.visual().Children()?;
        for p in page {
            let n = match p.key {
                Key::Mail(Bit::Round(_)) => 0,
                Key::Mail(Bit::From(_)) => 1,
                Key::Mail(Bit::About(_, true)) => 2,
                _ => continue,
            };
            let (x, up, less) = (row.at.x + places[n].x, -(y + places[n].y), LESS[n]);
            // (It is over all that comes and goes.)
            all.Remove(p.piece.surface.visual())?;
            all.InsertAtTop(p.piece.surface.visual())?;
            if into {
                p.piece.put(x, up)?;
                p.piece.size(less, 1.0, swing)?;
                p.piece.go(p.at.x, -p.at.y, swing)?;
            } else {
                p.piece.size(1.0, less, swing)?;
                p.piece.go(x, up, swing)?;
                p.piece.surface.fade_after(THERE, 0.0)?;
            }
        }
        let Inside::Row(words, _) = &row.inside else { return Ok(()) };
        if into {
            return row.piece.surface.visual().Children()?.RemoveAll();
        }
        words.visual().SetOpacity(0.0)?;
        words.fade_after(THERE, 1.0)
    }

    /// Where in a message's row its circle, who it is from and its subject are.
    pub(super) fn mail_places(&self, row: Shape) -> Result<[Shape; 3]> {
        let px = |v: f32| self.px(v);
        let (left, side, nh, sh) = (px(WORDS), px(ROUND), self.face.measure("0")?.1, self.dim.measure("0")?.1);
        let (top, w) = (((row.h - nh - sh) / 2.0).round(), row.w - left - px(10.0));
        Ok([Shape { x: px(14.0), y: ((row.h - side) / 2.0).round(), w: side, h: side, r: side / 2.0 }, Shape { x: left, y: top, w, h: nh, r: 0.0 }, Shape { x: left, y: top + nh, w, h: sh, r: 0.0 }])
    }

    /// The messages, a card for each day.
    pub(super) fn mail_list(&self, painter: &Painter, laying: &mut Laying, told: &Told) -> Result<f32> {
        let (px, (x, w), (left, inner)) = (|v: f32| self.px(v), self.form_room(), self.form_inside());
        let mut y = 0.0;
        let failed: Vec<&Shown> = told.boxes.iter().filter(|one| one.fails).collect();
        let warns = match &failed[..] {
            [] => None,
            [one] => Some(crate::say(format!("{} can't be read", one.address), format!("No se puede leer {}", one.address))),
            some => Some(crate::say(format!("{} mailboxes can't be read", some.len()), format!("No se pueden leer {} buzones", some.len()))),
        };
        if let Some(text) = &warns {
            y = self.mail_goes(laying, y, (WARNS, text), Act::Boxes)? + px(GAP);
        }
        if let Some(fail) = told.refused {
            let text = match fail {
                Fail::Unexpected => crate::say("Its server wouldn't do that. Do it in the mailbox's own page.", "Su servidor no ha querido hacerlo. Hazlo desde la página de tu correo."),
                fail => why(fail),
            };
            y = self.mail_warns(laying, (left, y, inner), text)? + px(GAP);
        }
        if told.messages.is_empty() {
            let text = if told.busy && !told.boxes.iter().all(|one| one.read) {
                crate::say("Reading…", "Leyendo…")
            } else if self.quick.mail.which() == Which::Unread {
                crate::say("You have read them all.", "Los has leído todos.")
            } else if told.boxes.iter().any(|one| one.read) {
                crate::say("There are no messages.", "No hay mensajes.")
            } else {
                return Ok(y); // (why is said over it)
            };
            let end = self.mail_says(laying, (left, y + px(IN), inner), text, &self.dim)? + px(IN);
            return Ok(self.mail_card(painter, laying, "", (y, end))? - px(GAP));
        }
        let mut n = 0;
        for of_day in told.messages.chunk_by(|a, b| a.day == b.day) {
            let (from, day) = (y, &of_day[0].day);
            laying.piece(Key::Mail(Bit::Day(day.clone())), Shape { x: left, y: y + px(10.0), w: inner, h: px(OVER - 4.0), r: 0.0 }, |dc| self.dim.draw(dc, day, 0.0, 0.0, inner))?;
            y += px(DAY);
            for m in of_day {
                let at = Shape { x: x + px(4.0), y, w: w - px(8.0), h: px(MESSAGE) - px(2.0), r: self.form_round(CORNER - 4.0) };
                laying.spots.push((at, Spot::Mail(Act::Message(n))));
                let [circle, from, about] = self.mail_places(at)?;
                let time = self.dim.measure(&m.time)?;
                let part = laying.piece(Key::Mail(Bit::Message(m.key.clone())), at, |dc| {
                    if m.unread {
                        let dot = px(6.0);
                        fill(dc, Shape { x: px(4.0), y: ((at.h - dot) / 2.0).round(), w: dot, h: dot, r: dot / 2.0 }, self.accent(false))?;
                    }
                    self.dim.draw(dc, &m.time, at.w - px(10.0) - time.0, from.y + ((from.h - time.1) / 2.0).round(), f32::MAX)
                })?;
                if part.new {
                    // (By themselves: they are what goes to the message's page.)
                    let words = Surface::new(painter, at.w as u32, at.h as u32)?;
                    words.paint(|dc| {
                        let (name, subject) = if m.unread { (self.face.clone(), self.dim.tinted(Color { A: 225, ..WHITE })) } else { (self.face.tinted(Color { A: 190, ..WHITE }), self.dim.clone()) };
                        self.form_circle(dc, circle, (&m.letter, m.hue), &self.face)?;
                        name.draw(dc, &m.from, from.x, from.y, from.w - time.0 - px(10.0))?;
                        // (Whose it is, at the corner of who it is from and by its name under the time.)
                        let mut room = about.w;
                        if let Some((mark, short)) = &m.owner {
                            let side = px(BESIDE);
                            let corner = Shape { x: circle.x + circle.w - side + px(4.0), y: circle.y + circle.h - side + px(3.0), w: side, h: side, r: side / 2.0 };
                            let round = px(1.5);
                            fill(dc, Shape { x: corner.x - round, y: corner.y - round, w: side + 2.0 * round, h: side + 2.0 * round, r: side / 2.0 + round }, WHITE)?;
                            self.mail_mark(dc, (mark, &m.to), corner, false)?;
                            let pen = self.dim.tinted(Color { A: 130, ..WHITE });
                            let w = pen.measure(short)?.0.min(about.w * 0.4);
                            pen.draw(dc, short, about.x + about.w - w, about.y, w)?;
                            room -= w + px(10.0);
                        }
                        subject.draw(dc, &m.subject, about.x, about.y, room)
                    })?;
                    part.piece.surface.visual().Children()?.InsertAtTop(words.visual())?;
                    part.inside = Inside::Row(words, true);
                }
                (y, n) = (y + px(MESSAGE), n + 1);
            }
            y = self.mail_card(painter, laying, day, (from, y + px(2.0)))?;
        }
        y -= px(GAP);
        if told.more > 0 {
            let more = told.more;
            y = self.mail_says(laying, (left, y + px(12.0), inner), &crate::say(format!("And {more} more unread, on its page"), format!("Y {more} más sin leer, en su página")), &self.dim)?;
        }
        Ok(y)
    }

    /// What there is to do with the open message, over it: read or not, kept or thrown away; its mailbox on the web, and the messages at its sides.
    pub(super) fn mail_keys(&self, laying: &mut Laying) -> Result<()> {
        let (px, desk) = (|v: f32| self.px(v), &self.quick.mail);
        let (y, h, r, end) = (px(EDGE) + px(HEAD) + px(AIR), px(CHIP), self.form_round(CHIP / 2.0), px(WIDE) - px(EDGE));
        let key = |laying: &mut Laying, x: f32, bit: Bit, sign: &str, act: Option<Act>| -> Result<()> {
            let (at, ink) = (Shape { x, y, w: px(STEP), h, r }, Color { A: if act.is_some() { 255 } else { 70 }, ..WHITE });
            laying.spots.extend(act.map(|act| (at, Spot::Mail(act))));
            laying.piece(Key::Mail(bit), at, |dc| {
                let (w, high) = self.quick.style.mark.measure(sign)?;
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                self.quick.style.mark.tinted(ink).draw(dc, sign, ((at.w - w) / 2.0).round(), ((h - high) / 2.0).round(), f32::MAX)
            })?;
            Ok(())
        };
        let Some(open) = &desk.open else { return Ok(()) };
        let seen = if open.m.unread { (OPENED, Change::Seen(true)) } else { (ENVELOPE, Change::Seen(false)) };
        for (n, (sign, what)) in [seen, (BOX, Change::Archive), (BIN, Change::Bin)].into_iter().enumerate() {
            key(laying, px(EDGE + n as f32 * (STEP + 6.0)), Bit::Does(sign), sign, Some(Act::Change(what)))?;
        }
        if let Some(of) = open.m.web {
            let (text, mark) = (of.name.to_string(), &self.quick.style.mark);
            let ((w, high), (mw, mh)) = (self.face.measure(&text)?, mark.measure(AWAY)?);
            let w = w + mw + px(32.0);
            let at = Shape { x: end - px(2.0 * STEP + 12.0) - w, y, w, h, r };
            laying.spots.push((at, Spot::Mail(Act::Web)));
            laying.piece(Key::Mail(Bit::Web(text.clone())), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                self.face.draw(dc, &text, px(12.0), ((h - high) / 2.0).round(), f32::MAX)?;
                mark.draw(dc, AWAY, at.w - px(12.0) - mw, ((h - mh) / 2.0).round(), f32::MAX)
            })?;
        }
        // (Each in its place, and seen, also with no other there: a gap would look like a mistake.)
        for (next, sign, x) in [(false, "\u{E70E}", end - px(2.0 * STEP + 6.0)), (true, "\u{E70D}", end - px(STEP))] {
            let there = desk.beside(next).is_some();
            key(laying, x, Bit::Step(next, there), sign, there.then_some(Act::Step(next)))?;
        }
        Ok(())
    }
}
