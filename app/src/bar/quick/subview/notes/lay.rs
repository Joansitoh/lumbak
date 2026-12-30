//! The notebooks, the list and the paper, each laid on the board.
use super::*;

/// A sign and a word in a round box, or only the sign.
struct Chip {
    pub(super) what: What,
    pub(super) does: Does,
    sign: &'static str,
    pub(super) word: String,
}

impl Bar {
    /// The notebooks: down the side, or one after another over the list.
    pub(super) fn lay_books(&self, board: &mut Board, desk: &Desk, old: &mut Vec<Thing>, spots: &mut Spots) -> Result<()> {
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let (inner, wide, shows) = (board.places.inner, board.places.wide, board.places.wide || !desk.reading);
        let own = std::iter::once((FIRST, crate::say("Notes", "Notas"))).chain(desk.notes.books.iter().map(|b| (b.id, &*b.name)));
        // (Many in a low panel are nearer each other.)
        let (all, more) = (desk.notes.books.len() + 1, desk.notes.books.len() + 1 < BOOKS);
        let step = px(BOOK + SLIT).min((inner.h / (all + usize::from(more)) as f32).floor());
        let (mut x, mut y, mut chosen) = (inner.x, 0.0, None);
        let mut place = |w: f32| {
            if wide {
                let at = Shape { x: inner.x, y, w: px(BOOKSHELF), h: step - px(SLIT), r: px(12.0) * soft };
                y += step;
                return at;
            }
            if x > inner.x && x + w > inner.x + inner.w {
                (x, y) = (inner.x, y + px(TAB + SLIT));
            }
            let at = Shape { x, y, w: w.min(inner.w), h: px(TAB), r: px(TAB / 2.0) * soft };
            x += at.w + px(SLIT);
            at
        };
        for (n, (id, name)) in own.enumerate() {
            let (count, open) = (desk.notes.count(id), desk.book == id && desk.search.text().is_empty());
            let empties = open && count == 0 && id != FIRST;
            let count = count.to_string();
            let sign = self.glyph.tinted(COLOURS[n % COLOURS.len()]);
            let ((gw, gh), (cw, ch)) = (sign.measure(SHELF)?, self.dim.measure(if empties { "00" } else { &count })?);
            let (nw, nh) = self.face.measure(name)?;
            let at = place(px(12.0) + gw + px(8.0) + nw.min(px(150.0)).ceil() + px(8.0) + cw + px(12.0));
            let i = board.thing(0, What::Book(id), (at.w, at.h), format!("{name}\n{count}\n{empties}\n{n}"), old, |dc| {
                let mid = |h: f32| ((at.h - h) / 2.0).round();
                sign.draw(dc, SHELF, px(12.0), mid(gh), f32::MAX)?;
                let from = px(12.0) + gw + px(if wide { 10.0 } else { 8.0 });
                self.face.draw(dc, name, from, mid(nh), at.w - from - px(8.0) - cw - px(12.0))?;
                if empties {
                    let (w, h) = self.quick.style.mark.measure(CROSSED)?;
                    return self.quick.style.mark.draw(dc, CROSSED, at.w - px(14.0) - w, mid(h), f32::MAX);
                }
                self.dim.draw(dc, &count, at.w - px(12.0) - cw, mid(ch), f32::MAX)
            })?;
            board.goes(i, at.x, at.y, (0.0, px(6.0)))?;
            if open {
                chosen = Some(at);
            }
            if shows {
                spots.push((at, Spot::Desk(Does::Book(id))));
                if empties {
                    let w = px(34.0).min(at.h);
                    spots.push((Shape { x: at.x + at.w - w, w, r: w / 2.0 * soft, ..at }, Spot::Desk(Does::DropBook(id))));
                }
            }
        }
        if let Some(at) = chosen {
            if board.told && board.book_lit.seen() > 0.0 { board.book_lit.go(at)? } else { board.book_lit.put(at)? }
        }
        board.book_lit.fade(if chosen.is_some() { 1.0 } else { 0.0 })?;
        // A new one: its name is written in the same place.
        let naming = desk.on == On::Name;
        let word = crate::say("New notebook", "Nuevo cuaderno");
        let mut write = Shape { x: 0.0, y: 0.0, w: 0.0, h: px(TAB), r: 0.0 };
        if naming {
            write = place(px(190.0));
            if shows {
                spots.push((write, Spot::Desk(Does::Name)));
            }
        } else if more {
            let ((gw, gh), (w, h)) = (self.glyph.measure("\u{E710}")?, self.dim.measure(word)?);
            let bare = !wide;
            let at = place(if bare { px(40.0) } else { px(12.0) + gw + px(10.0) + w });
            let i = board.thing(0, What::New, (at.w, at.h), format!("{word}{bare}"), old, |dc| {
                let mid = |h: f32| ((at.h - h) / 2.0).round();
                let sign = self.glyph.tinted(PALE);
                sign.draw(dc, "\u{E710}", if bare { ((at.w - gw) / 2.0).round() } else { px(12.0) }, mid(gh), f32::MAX)?;
                if bare { Ok(()) } else { self.dim.draw(dc, word, px(12.0) + gw + px(10.0), mid(h), at.w - px(22.0) - gw) }
            })?;
            board.goes(i, at.x, at.y, (0.0, px(6.0)))?;
            if shows {
                spots.push((at, Spot::Desk(Does::NewBook)));
            }
        }
        let shelf = if wide { 0.0 } else { y + px(TAB) + px(10.0) };
        board.places.shelf = shelf;
        self.lay_field(&mut board.name, &desk.name, (write, px(14.0), px(12.0)), (naming, naming), crate::say("Its name", "Su nombre"))
    }

    /// A box to write in, there, its words so far from its sides; `seen`, and with the keyboard.
    pub(in crate::bar::quick::subview) fn lay_field(&self, w: &mut Written, field: &Field, (at, aside, end): (Shape, f32, f32), (seen, on): (bool, bool), hint: &str) -> Result<()> {
        let was = w.ground.seen() > 0.0;
        if seen {
            if was { w.ground.go(at)? } else { w.ground.put(at)? }
            let line = (at.w - aside - end).max(1.0) as u32;
            if w.line.size() != (line, at.h as u32) {
                w.line.resize(line, at.h as u32)?;
                w.says = None;
            }
            let (x, y) = (at.x + aside, at.y);
            if was { w.line.slide(x, y)? } else { w.line.place(x, y)? }
            let some = field.selection();
            let says = Some((format!("{}\n{hint}", field.text()), field.caret(), if some.start == field.caret() { some.end } else { some.start }, on));
            if w.says != says {
                written(&w.line, &w.caret, &self.face, field, hint, self.screen.scale)?;
                w.caret.show(if on { 1.0 } else { 0.0 }, 1)?;
                if on {
                    w.caret.blink()?;
                }
                w.says = says;
            }
        } else {
            w.says = None;
        }
        w.ground.fade(if !seen { 0.0 } else if on { 1.0 } else { 0.75 })?;
        w.line.fade(if seen { 1.0 } else { 0.0 })
    }

    /// The search, the button of a new one, and those of the notebook or that have what is searched.
    pub(super) fn lay_list(&self, painter: &Painter, board: &mut Board, desk: &Desk, old: &mut Vec<Thing>, spots: &mut Spots) -> Result<()> {
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let (column, top, shows) = (board.places.list, board.places.shelf, board.places.wide || !desk.reading);
        let high = px(FIND);
        let find = Shape { x: column.x, y: top, w: column.w - high - px(8.0), h: high, r: high / 2.0 * soft };
        let add = Shape { x: column.x + column.w - high, w: high, ..find };
        self.lay_field(&mut board.search, &desk.search, (find, px(38.0), px(12.0)), (true, desk.on == On::Search && shows), crate::say("Search every note", "Buscar en las notas"))?;
        let glass = self.glyph.tinted(PALE);
        let i = board.thing(0, What::Glass, (px(34.0), high), String::new(), old, |dc| sign(dc, &glass, self.screen.scale, 0.0, ((high - px(32.0)) / 2.0).round(), "\u{E721}").map(drop))?;
        board.goes(i, find.x + px(4.0), find.y, (0.0, 0.0))?;
        let accent = self.accent(false);
        let ink = self.glyph.tinted(accent::ink(accent, accent::WORDS));
        if board.told { board.add_lit.go(add)? } else { board.add_lit.put(add)? }
        let i = board.thing(0, What::Add, (high, high), format!("{accent:?}"), old, |dc| {
            let (w, h) = ink.measure("\u{E710}")?;
            ink.draw(dc, "\u{E710}", ((high - w) / 2.0).round(), ((high - h) / 2.0).round(), f32::MAX)
        })?;
        board.goes(i, add.x, add.y, (0.0, 0.0))?;
        if shows {
            spots.extend([(find, Spot::Desk(Does::Search)), (add, Spot::Desk(Does::Add))]);
        }

        let (searched, step, inside, bold) = (desk.search.text(), px(NOTE + SLIT), column.w, board.bold.tinted(WHITE));
        let list = desk.notes.list(desk.book, searched);
        let gone = if desk.gone { px(GONE) } else { 0.0 };
        let from = top + high + px(10.0);
        if board.list.at.y != from {
            board.list.view.place(column.x, from)?;
            (board.list.at.x, board.list.at.y) = (column.x, from);
        }
        let room = (column.h - from - gone).max(0.0);
        board.list.long = step * list.len() as f32 - px(SLIT);
        // (Its view is as high as it can be: what doesn't show is cut.)
        board.list.view.cut(board.list.at.h - room, if board.told { 160 } else { 0 })?;
        let open = list.iter().position(|n| n.id == desk.open);
        let ((_, bh), (_, dh), right) = (bold.measure("0")?, self.dim.measure("0")?, inside - px(14.0));
        // The one that is open is seen, when it is another or has gone elsewhere.
        let mut to = rolled(board.list.roll.to(), 0.0, board.list.long, room);
        if let Some(y) = open.map(|n| n as f32 * step).filter(|y| board.note_lit.to().y != *y || !board.told) {
            to = rolled(to.min(y).max(y + px(NOTE) - room), 0.0, board.list.long, room);
        }
        if board.told { board.list.roll.go(to)? } else { board.list.roll.put(to)? }
        board.list.view.fades(&board.list.roll, board.list.long, room, px(super::SOFT))?;
        if let Some(n) = open {
            let at = Shape { x: 0.0, y: n as f32 * step, w: inside, h: px(NOTE), r: px(14.0) * soft };
            if board.told && board.note_lit.seen() > 0.0 { board.note_lit.go(at)? } else { board.note_lit.put(at)? }
        }
        board.note_lit.fade(if open.is_some() { 1.0 } else { 0.0 })?;
        for (n, note) in list.iter().enumerate() {
            let at = Shape { x: 0.0, y: n as f32 * step, w: inside, h: px(NOTE), r: px(14.0) * soft };
            if !board.list.near(at.y, at.h) {
                continue;
            }
            let (done, all) = page::done(&note.text);
            let title = if note.title().is_empty() { crate::say("New note", "Nota nueva") } else { note.title() };
            let when = moment(note.changed);
            // (Each thing it says is on its own, over nothing: with a line under it or none, the title goes up or to the middle.)
            let new = board.thing(0, What::Note(note.id), (1.0, 1.0), String::new(), old, |_| Ok(()))?;
            let Thing { piece, bits: [head, line, count], ring, new: now, .. } = &mut board.things[new];
            let (on, now, side) = (&piece.surface, *now, px(14.0));
            let under = if note.line().is_empty() && all == 0 { 0.0 } else { dh + px(4.0) };
            let y = ((at.h - bh - under) / 2.0).round();
            let below = y + bh.round() + px(4.0);
            Bit::tell(head, painter, on, Some((format!("{title}\n{when}"), Shape { x: 0.0, y, w: at.w, h: bh.ceil(), r: 0.0 })), now, |dc| {
                let (ww, wh) = self.dim.measure(&when)?;
                self.dim.draw(dc, &when, right - ww, ((bh - wh) / 2.0).round(), f32::MAX)?;
                bold.draw(dc, title, side, 0.0, right - ww - px(8.0) - side)
            })?;
            // How much of what there is to do is done.
            let (part, before) = (format!("{done}/{all}"), px(RING + 5.0));
            let long = if all > 0 { (before + self.dim.measure(&part)?.0).ceil() } else { 0.0 };
            let place = Shape { x: right - long, y: below, w: long, h: dh.ceil(), r: 0.0 };
            Bit::tell(count, painter, on, (all > 0).then_some((part.clone(), place)), now, |dc| self.dim.draw(dc, &part, before, 0.0, f32::MAX))?;
            if let Some(count) = count.as_ref().filter(|_| all > 0) {
                let (level, _) = match ring {
                    Some(ring) => ring,
                    none => {
                        let level = Level::new(painter)?;
                        let ring = Ring::new(painter, &level, px(RING), 2.5 * self.screen.scale, self.lit(true), Color { A: 40, ..WHITE }.into())?;
                        ring.place(0.0, ((dh - px(RING)) / 2.0).round())?;
                        count.surface.visual().Children()?.InsertAtTop(ring.visual())?;
                        none.insert((level, ring))
                    }
                };
                level.go(done as f32 / all as f32)?;
            }
            let room = right - side - if all > 0 { long + px(8.0) } else { 0.0 };
            let line_at = Shape { x: side, y: below, w: room, h: dh.ceil(), r: 0.0 };
            Bit::tell(line, painter, on, (!note.line().is_empty()).then(|| (note.line().to_string(), line_at)), now, |dc| self.dim.draw(dc, note.line(), 0.0, 0.0, room))?;
            board.goes(new, at.x, at.y, (0.0, px(8.0)))?;
            if shows && let Some(at) = board.list.shows(at, room) {
                spots.push((at, Spot::Desk(Does::Open(note.id))));
            }
        }
        if list.is_empty() {
            let word = crate::say("Nothing found", "No hay resultados");
            let i = board.thing(0, What::None, (inside, px(LISTED)), word.into(), old, |dc| self.dim.draw(dc, word, px(14.0), px(8.0), inside - px(28.0)))?;
            board.goes(i, 0.0, 0.0, (0.0, 0.0))?;
        }
        if desk.gone {
            let (word, undo) = (crate::say("Note deleted", "Nota eliminada"), crate::say("Undo", "Deshacer"));
            let ((ww, wh), (uw, _)) = (self.dim.measure(word)?, self.face.measure(undo)?);
            let y = column.h - px(CHIP);
            let i = board.thing(0, What::Gone, (ww.ceil(), px(CHIP)), word.into(), old, |dc| self.dim.draw(dc, word, 0.0, ((px(CHIP) - wh) / 2.0).round(), f32::MAX))?;
            board.goes(i, column.x + px(14.0), y, (0.0, px(10.0)))?;
            let at = Shape { x: column.x + column.w - uw - px(26.0), y, w: uw + px(26.0), h: px(CHIP), r: px(CHIP / 2.0) * soft };
            let i = board.thing(0, What::Undo, (at.w, at.h), undo.into(), old, |dc| chip(dc, &self.face, self.screen.scale, soft, 0.0, 0.0, undo).map(drop))?;
            board.goes(i, at.x, at.y, (0.0, px(10.0)))?;
            if shows {
                spots.push((at, Spot::Desk(Does::Undelete)));
            }
        }
        Ok(())
    }

    /// The foot of the note: what can be done with it, and whether it is saved.
    pub(super) fn lay_paper(&self, board: &mut Board, desk: &Desk, old: &mut Vec<Thing>, spots: &mut Spots) -> Result<()> {
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let (paper, shows) = (board.places.paper, board.places.wide || desk.reading);
        let (high, y) = (px(CHIP), paper.h - px(FOOT) + ((px(FOOT) - px(CHIP)) / 2.0).round());
        let chip = |what, does, sign, word: &str| Chip { what, does, sign, word: word.into() };
        let reminds = desk.reminds();
        let mut left = [
            chip(What::Check, Does::Check, "\u{E9D5}", crate::say("Checklist", "Lista")),
            chip(What::Remind, Does::Remind, "\u{EA8F}", &reminds.map_or_else(|| crate::say("Remind me", "Recordar").into(), moment)),
        ];
        let right = [chip(What::Copy, Does::Copy, "\u{E8C8}", ""), chip(What::Delete, Does::Delete, "\u{E74D}", "")];
        let word = match desk.word {
            Word::Nothing => "",
            Word::Saving => crate::say("Saving…", "Guardando…"),
            Word::Saved => crate::say("Saved", "Guardado"),
            Word::Failed => crate::say("Not saved", "Sin guardar"),
            Word::Copied => crate::say("Copied", "Copiado"),
        };
        let wide = |c: &Chip| -> Result<f32> {
            let sign = if c.sign.is_empty() { 0.0 } else { self.glyph.measure(c.sign)?.0 };
            Ok(match (c.sign.is_empty(), c.word.is_empty()) {
                (_, true) => px(34.0),
                (true, _) => self.face.measure(&c.word)?.0 + px(24.0),
                _ => px(12.0) + sign + px(7.0) + self.face.measure(&c.word)?.0.ceil() + px(14.0),
            })
        };
        // Where all of it doesn't fit, only the signs say it (but for when it reminds).
        let word_wide = [crate::say("Saving…", "Guardando…"), crate::say("Not saved", "Sin guardar")].iter().map(|w| self.dim.measure(w).map_or(0.0, |m| m.0)).fold(0.0, f32::max);
        let needs = left.iter().map(&wide).sum::<Result<f32>>()? + px(6.0) * left.len() as f32 + px(34.0) * right.len() as f32 + word_wide + px(10.0);
        if needs > paper.w - px(20.0) {
            left.iter_mut().filter(|c| c.what == What::Check || reminds.is_none()).for_each(|c| c.word.clear());
        }
        let mut x = paper.x + px(10.0);
        let mut puts = |c: &Chip, (x, y): (f32, f32), from: (f32, f32), board: &mut Board| -> Result<f32> {
            let at = Shape { x, y, w: wide(c)?, h: high, r: high / 2.0 * soft };
            let boxed = !c.word.is_empty();
            let i = board.thing(1, c.what, (at.w, at.h), format!("{}{}", c.sign, c.word), old, |dc| {
                if boxed {
                    fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                }
                let mid = |h: f32| ((at.h - h) / 2.0).round();
                let (gw, gh) = if c.sign.is_empty() { (0.0, 0.0) } else { self.glyph.measure(c.sign)? };
                let side = if boxed { px(12.0) } else { ((at.w - gw) / 2.0).round() };
                if !c.sign.is_empty() {
                    self.glyph.draw(dc, c.sign, side, mid(gh), f32::MAX)?;
                }
                if !boxed { return Ok(()) }
                let (_, wh) = self.face.measure(&c.word)?;
                self.face.draw(dc, &c.word, side + if gw > 0.0 { gw + px(7.0) } else { 0.0 }, mid(wh), f32::MAX)
            })?;
            board.goes(i, at.x, at.y, from)?;
            if shows {
                spots.push((at, Spot::Desk(c.does)));
            }
            Ok(at.w)
        };
        for c in &left {
            x += puts(c, (x, y), (0.0, 0.0), board)? + px(6.0);
        }
        // The times come out of what asks for them, over it: that stays where it is, for the next click to put them away.
        if desk.asks {
            let times = When::ALL.into_iter().enumerate().filter(|(_, when)| Desk::at(*when).is_some()).map(|(n, when)| chip(What::When(n), Does::At(when), "", offered(when)));
            // (With one set, the last is to have none.)
            let never = reminds.map(|_| chip(What::Never, Does::Never, "\u{E7ED}", ""));
            let mut x = paper.x + px(10.0);
            for c in times.chain(never) {
                x += puts(&c, (x, y - px(TIMES)), (0.0, px(10.0)), board)? + px(6.0);
            }
        }
        let mut end = paper.x + paper.w - px(8.0);
        for c in right.iter().rev() {
            end -= px(34.0);
            puts(c, (end, y), (0.0, 0.0), board)?;
        }
        if !word.is_empty() {
            let (w, h) = self.dim.measure(word)?;
            let pen = if desk.word == Word::Failed { self.dim.tinted(Color { A: 255, R: 255, G: 153, B: 164 }) } else { self.dim.tinted(PALE) };
            // (Another word takes the place of the one there is.)
            if board.told && let Some(n) = old.iter().position(|t| t.what == What::Word && t.says != word) {
                let was = old.swap_remove(n);
                let faint = Thing { what: What::None, ..was };
                old.push(faint);
            }
            let i = board.thing(1, What::Word, (w.ceil(), high), word.into(), old, |dc| pen.draw(dc, word, 0.0, ((high - h) / 2.0).round(), f32::MAX))?;
            board.goes(i, end - px(8.0) - w.ceil(), y, (0.0, 0.0))?;
        }
        Ok(())
    }

    /// What the note says, and its caret.
    pub(super) fn lay_text(&mut self, board: &mut Board, desk: &Desk, spots: &mut Spots) -> Result<()> {
        let scale = board.scale;
        let px = move |v: f32| (v * scale).round();
        let times = if desk.asks { px(TIMES) } else { 0.0 };
        let (room, shows) = (Shape { h: board.text.at.h - times, ..board.text.at }, board.places.wide || desk.reading);
        board.text.view.cut(times, if board.told { 160 } else { 0 })?;
        let mut wide = board.measures();
        let text = desk.page.text();
        // (The caret at the end of a full row has its room.)
        board.rows.again(text, room.w - px(4.0), room.w - px(4.0) - px(AFTER_BOX), &mut wide);
        let mut y = 0.0;
        let was = board.tops.len();
        board.tops.clear();
        let titled = board.rows.all.iter().skip(1).position(|row| row.first).map_or(board.rows.all.len(), |n| n + 1);
        for n in 0..board.rows.all.len() {
            board.tops.push(y);
            y += px(if n < titled { TITLE } else { LINE });
        }
        board.text.long = y;
        // (Its number changes too when what was written joins a file: it is another if it says so, which is no harm.)
        let another = std::mem::replace(&mut board.of, desk.open) != desk.open;
        // The caret, and as far as it shows.
        let (caret, on) = (desk.page.caret(), desk.on == On::Page && shows);
        let n = page::row_of(&board.rows.all, caret);
        let row = board.rows.all[n].clone();
        let (tall, x) = (if n < titled { px(TITLE) } else { px(LINE) }, board.indent(&row) + wide(n < titled, &text[row.from..caret]));
        let high = if n < titled { px(24.0) } else { px(17.0) };
        let at = Shape { x, y: board.tops[n] + ((tall - high) / 2.0).round(), w: px(2.0).max(1.0), h: high, r: px(1.0) };
        let mut to = board.text.roll.to();
        if another || (caret != board.was && on) {
            to = to.min(board.tops[n]).max(board.tops[n] + tall - room.h);
        }
        let to = if another { rolled(0.0, 0.0, y, room.h) } else { rolled(to, 0.0, y, room.h) };
        let first = !board.told || another;
        if first { board.text.roll.put(to)? } else { board.text.roll.go(to)? }
        if board.caret.to() != at {
            if first { board.caret.put(at)? } else { board.caret.go(at)? }
        }
        if on && (first || caret != board.was || board.caret.seen() == 0.0) {
            board.caret.show(1.0, 1)?;
            board.caret.blink()?;
        } else if !on {
            board.caret.show(0.0, 1)?;
        }
        board.was = caret;

        // Its rows: each the one that said the same, in its place or as far from the end; or else the one that was there.
        let (some, mut old) = (desk.page.selection(), std::mem::take(&mut board.lines));
        if another {
            for line in old.drain(..) {
                line.piece.surface.leave()?;
                self.bin(line);
            }
        }
        let (accent, count) = (self.accent(false), board.rows.all.len());
        let mut rows: Vec<(usize, String, f32)> = Vec::new();
        for (n, row) in board.rows.all.iter().enumerate() {
            let high = px(if n < titled { TITLE } else { LINE });
            if board.text.near(board.tops[n], high) {
                let sign = if row.first { row.check } else { None };
                rows.push((n, format!("{}{:?}{:?}{}", n < titled, row.check, sign, &text[row.from..row.to]), high));
            }
        }
        let shift = count as isize - was as isize;
        let mut found: Vec<Option<Line>> = rows.iter().map(|_| None).collect();
        for pass in 0..3 {
            for (slot, (n, says, high)) in found.iter_mut().zip(&rows) {
                let there = |line: &Line| match pass {
                    0 => line.n == *n && line.says == *says,
                    1 => line.n as isize + shift == *n as isize && line.says == *says,
                    _ => line.n == *n && line.high == *high,
                };
                if slot.is_none() && let Some(i) = old.iter().position(there) {
                    *slot = Some(old.swap_remove(i));
                }
            }
        }
        for (slot, (n, says, high)) in found.into_iter().zip(rows) {
            let row = board.rows.all[n].clone();
            let (title, from) = (n < titled, board.indent(&row));
            let words = &text[row.from..row.to];
            let lit = (some.start < row.to.max(row.from + 1) && some.end > row.from && !some.is_empty()).then(|| {
                let mut far = |at: usize| from + wide(title, &text[row.from..at.clamp(row.from, row.to)]);
                // (A line's end that is selected too is seen as such.)
                let ends = some.end > row.to && (text[row.to..].starts_with('\n') || row.to == row.from);
                (far(some.start), far(some.end) + if ends { px(6.0) } else { 0.0 })
            });
            let new = slot.is_none();
            let mut line = match slot {
                Some(line) => line,
                None => Line { n, says: String::new(), lit: None, high, piece: board.text.stand.piece(room.w as u32, high as u32)? },
            };
            if new || line.says != says || line.lit != lit {
                let done = row.check == Some(true);
                let pen = if title { board.title.tinted(WHITE) } else { board.body.tinted(if done { PALE } else { WHITE }) };
                line.piece.surface.paint(|dc| {
                    let h = pen.measure(if words.is_empty() { " " } else { words })?.1;
                    let y = ((high - h) / 2.0).round();
                    if let Some((a, b)) = lit {
                        fill(dc, Shape { x: a, y: px(1.0), w: b - a, h: high - px(2.0), r: px(4.0) }, Color { A: 110, ..accent })?;
                    }
                    if row.first && let Some(done) = row.check {
                        let sign = self.glyph.tinted(if done { accent } else { PALE });
                        let sign_of = if done { TICKED } else { BOXED };
                        sign.draw(dc, sign_of, px(1.0), ((high - sign.measure(sign_of)?.1) / 2.0).round(), f32::MAX)?;
                    }
                    if text.is_empty() {
                        let hint = crate::say("Title", "Título");
                        return pen.tinted(Color { A: 90, ..WHITE }).draw(dc, hint, 0.0, y, room.w);
                    }
                    if words.is_empty() { return Ok(()) }
                    pen.draw(dc, words, from, y, f32::MAX)?;
                    if done {
                        let w = pen.measure(words.trim_end())?.0;
                        fill(dc, Shape { x: from, y: (high / 2.0).round(), w, h: px(1.0).max(1.0), r: 0.0 }, PALE)?;
                    }
                    Ok(())
                })?;
            }
            (line.n, line.says, line.lit) = (n, says, lit);
            if new {
                line.piece.put(0.0, -board.tops[n])?;
                // (What is being written is there at once.)
                if board.told && !(on && desk.page.caret() >= row.from && desk.page.caret() <= row.to) {
                    line.piece.surface.enter(0.0, if another { px(8.0) } else { 0.0 })?;
                }
            } else {
                line.piece.go(0.0, -board.tops[n], Swing::alone())?;
            }
            board.lines.push(line);
        }
        for line in old {
            line.piece.surface.leave()?;
            self.bin(line);
        }
        if shows {
            // (All of the paper over its foot.)
            let paper = board.places.paper;
            spots.push((Shape { h: paper.h - px(FOOT) - times, r: 0.0, ..paper }, Spot::Desk(Does::Text)));
        }
        Ok(())
    }
}
