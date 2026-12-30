//! How an entry that is being written is laid ([`Edit`]): each thing of its page turns into a line where it stands, and back once it is saved. And the foot
//! of the page meanwhile, where what saves it and what lets it be are always seen, with what there is to say of it over them.
use super::edit::{Busy, Edit, Put};
use super::page::{FACE, FOOT, PRESS, TITLE, called, glyph_of, hint, key, said, shown, why};
use super::*;
use crate::bar::accent;
use crate::bar::quick::subview::form::{self, PRESSED, WRITES};
use crate::bar::start::{SELECTED, written};
use lumbak_core::page::{self as paper, Row};
use lumbak_core::vault::Sort as In;
use lumbak_core::vault::draft::{CODE, Clash, NAME, NOTES, PASSWORD as PASS, Sort as Is, USER};
use std::hash::BuildHasher;

/// From a box's side to what is written in it, which so stays where it was on the entry's page; and from one box to what is said over the next.
pub(super) const PAD: f32 = 10.0;
const NEXT: f32 = 10.0;
/// How much smaller the rest is written than the name.
pub(super) const SMALLER: f32 = 13.0 / TITLE;
/// The most rows of the notes that show at once: the others roll inside.
const ROWS: usize = 12;
const EYE: [&str; 2] = ["\u{E7B3}", "\u{ED1A}"];
const LESS: &str = "\u{E711}";

/// What of the entry's page a line comes from, and turns back into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Twin {
    None,
    Name,
    Of(Field),
    Site(usize),
}

impl Twin {
    pub(super) fn of(key: &Key) -> Twin {
        match key {
            Key::Vault(Bit::Name(_)) => Twin::Name,
            Key::Vault(Bit::Value(_, field, _)) => Twin::Of(*field),
            Key::Vault(Bit::Notes(_)) => Twin::Of(Field::Notes),
            Key::Vault(Bit::Code(..)) => Twin::Of(Field::Code),
            Key::Vault(Bit::Site(_, n)) => Twin::Site(*n),
            Key::Vault(Bit::Write(_, twin)) => *twin,
            _ => Twin::None,
        }
    }
}

/// The row the caret is in.
pub(super) fn row_of(rows: &[Row], caret: usize) -> usize {
    rows.iter().rposition(|row| row.from <= caret).unwrap_or(0)
}

/// What is said over the keys at the foot, and whether it is something wrong.
pub(super) struct Tells(pub String, pub bool);

impl Desk {
    /// What there is to say, of what is being written or of what was just asked for.
    pub(super) fn tells(&self) -> Option<Tells> {
        let say = crate::say::<&'static str>;
        let Some(edit) = self.edit.as_ref().filter(|_| self.page == Page::Item) else {
            let Some(Noted::Not(fail)) = self.notice.as_ref().map(|notice| notice.what) else { return None };
            return Some(Tells(why(fail, self.page, false).into(), true));
        };
        if edit.leaves.is_some() {
            let text = if edit.at.is_some() { say("Leave without saving? What you changed will be lost.", "¿Salir sin guardar? Se perderá lo que has cambiado.") } else { say("Leave without saving? What you wrote will be lost.", "¿Salir sin guardar? Se perderá lo que has escrito.") };
            return Some(Tells(text.into(), false));
        }
        let text = match edit.fail {
            Some(Fail::Conflict) if edit.clashes.is_empty() => say("This was changed somewhere else too, so nothing was saved yet. Both changes are together here: look at them and save.", "Esto se ha cambiado también en otro sitio, así que aún no se ha guardado nada. Aquí están juntos los dos cambios: míralos y guarda."),
            Some(Fail::Conflict) => say("This was changed somewhere else too, so nothing was saved yet. Under each field is what Bitwarden has now. Save to keep yours.", "Esto se ha cambiado también en otro sitio, así que aún no se ha guardado nada. Debajo de cada campo está lo que hay ahora en Bitwarden. Guarda para quedarte con lo tuyo."),
            Some(Fail::Gone) => say("This isn't in your vault any more. You can save what you wrote as a new one.", "Esto ya no está en tu bóveda. Puedes guardar lo que has escrito como una entrada nueva."),
            Some(Fail::Again) => say("This one asks for the master password again.", "Esta pide otra vez la contraseña maestra."),
            Some(Fail::Offline) => say("Bitwarden doesn't answer, so nothing was saved. What you wrote stays here: try again.", "Bitwarden no responde, así que no se ha guardado nada. Lo que has escrito sigue aquí: vuelve a probar."),
            Some(Fail::Wait) => say("Bitwarden asks to wait a minute, and nothing was saved. What you wrote stays here.", "Bitwarden pide esperar un minuto y no se ha guardado nada. Lo que has escrito sigue aquí."),
            Some(fail) => why(fail, self.page, false),
            None if self.locks_soon => return Some(Tells(say("Your vault is about to lock, and what isn't saved goes with it.", "Tu bóveda está a punto de cerrarse, y lo que no esté guardado se irá con ella.").into(), true)),
            None => return None,
        };
        Some(Tells(text.into(), edit.fail != Some(Fail::Again)))
    }
}

impl Bar {
    /// How much is over the keys of the foot, before anything is laid: the panel makes room for it.
    pub(super) fn vault_grown(&mut self) -> Result<()> {
        let (desk, scale) = (&self.quick.vault, self.screen.scale);
        let mut high = 0.0;
        if let Some(Tells(text, _)) = desk.tells() {
            high = self.dim.high(&text, self.form_inside().1 - self.px(26.0), 8)?.max(self.px(18.0)) / scale + 10.0;
        }
        if desk.asks_master() {
            high += WRITES + 8.0;
        }
        self.quick.vault.grown = high.ceil();
        Ok(())
    }

    /// Those words, over the keys at `y`.
    fn vault_says(&self, painter: &Painter, laying: &mut Laying, (x, y, w): (f32, f32, f32)) -> Result<()> {
        let (desk, px) = (&self.quick.vault, |v: f32| self.px(v));
        let at = (x, y - px(desk.grown), w);
        if let Some(Tells(text, wrong)) = desk.tells() {
            if wrong { self.form_warns(laying, said(&text), at, &text)? } else { self.form_says(laying, said(&text), at, &text, &self.dim.tinted(Color { A: 235, ..WHITE }))? };
        }
        if desk.asks_master() {
            self.vault_line(painter, laying, (x, y - px(WRITES + 8.0), w), Slot::Master)?;
        }
        Ok(())
    }

    /// The foot while an entry is written, in the column of its page.
    pub(super) fn vault_edit_foot(&self, painter: &Painter, laying: &mut Laying, y: f32) -> Result<()> {
        let (desk, say, px) = (&self.quick.vault, crate::say::<&'static str>, |v: f32| self.px(v));
        let Some(edit) = &desk.edit else { return Ok(()) };
        let (x, w) = self.form_room();
        let x = x + self.vault_page_at();
        let (half, y) = (((w - px(GAP)) / 2.0).round(), y - px(PRESSED - FOOT));
        self.vault_says(painter, laying, (x + px(4.0), y, w - px(8.0)))?;
        let works = edit.busy != Busy::No;
        let keys = match (edit.leaves, edit.fail) {
            (Some((_, stays)), _) => [(say("Don't save", "No guardar"), !stays, Some(Act::Drop)), (say("Keep writing", "Seguir escribiendo"), stays, Some(Act::Keep))],
            _ if works => [(say("Cancel", "Cancelar"), false, None), (say("Saving…", "Guardando…"), false, None)],
            (_, Some(Fail::Gone)) => [(say("Cancel", "Cancelar"), false, Some(Act::Back)), (say("Save as new", "Guardar como nueva"), true, Some(Act::AsNew))],
            (_, Some(Fail::SignIn)) => [(say("Cancel", "Cancelar"), false, Some(Act::Back)), (say("Sign in", "Iniciar sesión"), true, Some(Act::Open(edit.vault)))],
            _ => [(say("Cancel", "Cancelar"), false, Some(Act::Back)), (say("Save", "Guardar"), true, Some(Act::Save))],
        };
        for (n, (text, lit, act)) in keys.into_iter().enumerate() {
            self.form_button(painter, laying, key(Bit::Button(text.into(), lit)), (x + (half + px(GAP)) * n as f32, y, half), (text, lit), act.map(Spot::Vault))?;
        }
        Ok(())
    }

    /// And of any other page, what just became of something: and what undoes it, for a while. False: there is nothing.
    pub(super) fn vault_noted(&self, painter: &Painter, laying: &mut Laying, (x, y, w): (f32, f32, f32)) -> Result<bool> {
        let desk = &self.quick.vault;
        self.vault_says(painter, laying, (x + self.px(4.0), y, self.form_room().1 - self.px(8.0)))?;
        let Some((text, notice)) = desk.notice.as_ref().and_then(|notice| Some((notice.what.says()?, notice))) else { return Ok(false) };
        let (tw, th) = self.face.measure(text)?;
        let high = self.px(32.0);
        laying.piece(key(Bit::Note(notice.n)), Shape { x, y: y + ((high - th) / 2.0).round(), w: tw.min(w).ceil() + 1.0, h: th, r: 0.0 }, |dc| self.face.draw(dc, text, 0.0, 0.0, w))?;
        if notice.undo.is_some() {
            let (undo, gap) = (crate::say("Undo", "Deshacer"), self.px(10.0));
            let at = Shape { x: x + tw.ceil() + gap, y: y + self.px(2.0), w: self.face.measure(undo)?.0.ceil() + 2.0 * gap, h: self.px(28.0), r: self.form_round(12.0) };
            laying.spots.push((at, Spot::Vault(Act::Undo)));
            laying.piece(key(Bit::Button(undo.into(), false)), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                self.face.draw(dc, undo, gap, ((at.h - th) / 2.0).round(), f32::MAX)
            })?;
        }
        Ok(true)
    }

    /// How much of what is seen at `at` is over the head of the page, where it isn't seen: a line that is half rolled away.
    pub(super) fn cut_above(&self, at: Shape) -> f32 {
        let panel = self.panel_at(Panel::Quick).y;
        let whole = |body: &Body| body.parts().iter().find(|p| matches!(p.key, Key::Vault(Bit::Write(slot, _)) if self.quick.vault.edit.as_ref().and_then(|edit| edit.part_of(slot)) == Some(NOTES))).map(|p| p.at.h);
        let bodies = [self.quick.body.as_ref(), self.quick.sides[wide::LAST].as_ref()];
        let high = bodies.into_iter().flatten().find_map(whole).unwrap_or(at.h);
        if at.y - panel <= self.under_head() + 1.0 { (high - at.h).max(0.0) } else { 0.0 }
    }

    fn notes_room(&self) -> f32 {
        self.form_inside().1
    }

    pub(super) fn notes_rows(&self, line: &Line) -> Vec<Row> {
        paper::cut(line.text(), self.notes_room(), &mut |text| self.face.measure(text).map_or(0.0, |size| size.0))
    }

    /// Which letter of the notes is there, from their box's corner and `x` from what is written.
    pub(super) fn letter_at(&self, edit: &Edit, line: &Line, x: f32, y: f32) -> Result<usize> {
        let (rows, high) = (self.notes_rows(line), self.face.measure("0")?.1);
        let n = edit.top.get() + ((y - self.px(PAD)) / high).max(0.0) as usize;
        let Some(row) = rows.get(n.min(rows.len().saturating_sub(1))) else { return Ok(0) };
        let text = Line::of(line.text()[row.from..row.to].trim_end_matches('\n'), 0, false);
        Ok(row.from + crate::bar::start::letter(&self.face, &text, x)?)
    }

    /// A line of the form, with room at its end for so many keys. Where it ends.
    fn edit_line(&self, painter: &Painter, laying: &mut Laying, (slot, twin): (Slot, Twin), (x, y, w): (f32, f32, f32), hint: &str, keys: f32) -> Result<f32> {
        let desk = &self.quick.vault;
        let Some((edit, field)) = desk.edit.as_ref().and_then(|edit| Some((edit, edit.line(slot)?))) else { return Ok(y) };
        let (px, part) = (|v: f32| self.px(v), edit.part_of(slot));
        let title = if part == Some(NAME) { Some(self.form_pen(painter, TITLE)?) } else { None };
        let pen = title.as_ref().unwrap_or(&self.face);
        let (room, one) = (w - px(PRESS) * keys, pen.measure("0")?.1);
        let rows = if part == Some(NOTES) { self.notes_rows(field) } else { Vec::new() };
        let shows = rows.len().clamp(3, ROWS);
        let high = if rows.is_empty() { px(WRITES) } else { one * shows as f32 + 2.0 * px(PAD) };
        let (at, open) = (Shape { x: x - px(PAD), y, w: w + 2.0 * px(PAD), h: high, r: self.form_round(12.0) }, desk.form.on == slot && edit.busy == Busy::No && edit.leaves.is_none());
        let own = Shape { x: 0.0, y: 0.0, ..at };
        laying.spots.push((at, Spot::Vault(Act::Slot(slot))));
        let new = laying.piece(key(Bit::Write(slot, twin)), Shape { w: 1.0, h: 1.0, ..at }, |_| Ok(()))?;
        new.at = at;
        if new.new {
            let base = Plate::new(painter, own, RAISED)?;
            let lit = Plate::new(painter, own, Color { A: 14, ..WHITE })?.hidden()?;
            lit.edge_of(painter, px(1.5), self.lit(false))?;
            // (The caret goes a hair over each side of it.)
            let words = Surface::new(painter, room as u32, high as u32)?;
            words.place(px(PAD), 0.0)?;
            let caret = Plate::new(painter, Shape { x: 0.0, y: ((px(WRITES) - px(18.0)) / 2.0).round(), w: px(2.0), h: px(18.0), r: px(1.0) }, self.lit(false))?.hidden()?;
            words.visual().Children()?.InsertAtTop(caret.visual())?;
            let inside = new.piece.surface.visual().Children()?;
            inside.InsertAtTop(base.visual())?;
            inside.InsertAtTop(lit.visual())?;
            inside.InsertAtTop(words.visual())?;
            new.inside = Inside::Line(form::Line::on(base, lit, words, caret));
        }
        let Inside::Line(line) = &mut new.inside else { return Ok(y + high) };
        let masked = (edit.hides(slot) && edit.shown != Some(slot)).then(|| field.masked());
        let seen = masked.as_ref().unwrap_or(field);
        // (What a piece keeps of what it says is never what it says.)
        let now = (SEED.hash_one((seen.text(), room as u32, high as u32)).to_string(), seen.caret(), seen.selection());
        let other = line.says(now);
        if other {
            line.grows(own, room)?;
            if rows.is_empty() {
                written(&line.words, &line.caret, pen, seen, hint, self.screen.scale)?;
                field.rolled.set(seen.rolled.get());
            } else {
                self.notes_written(line, field, &rows, (&edit.top, shows), hint)?;
            }
        }
        line.opens(open, other)?;
        Ok(y + high)
    }

    /// The notes, as many rows as show, with the caret's among them.
    fn notes_written(&self, line: &form::Line, field: &Line, rows: &[Row], (top, shows): (&Cell<usize>, usize), hint: &str) -> Result<()> {
        let (text, px, high, pad) = (field.text(), |v: f32| self.px(v), self.face.measure("0")?.1, self.px(PAD));
        let row = row_of(rows, field.caret());
        top.set(top.get().min(row).max((row + 1).saturating_sub(shows)).min(rows.len().saturating_sub(shows)));
        let (first, some) = (top.get(), field.selection());
        let wide = |from: usize, to: usize| if from >= to { Ok(0.0) } else { self.face.measure(&text[from..to]).map(|size| size.0) };
        line.words.paint(|dc| {
            if text.is_empty() {
                return self.face.tinted(Color { A: 140, ..self.face.colour() }).draw(dc, hint, 0.0, pad, f32::MAX);
            }
            for (n, row) in rows.iter().enumerate().skip(first).take(shows) {
                let y = pad + high * (n - first) as f32;
                let (from, to) = (some.start.clamp(row.from, row.to), some.end.clamp(row.from, row.to));
                if from < to {
                    let left = wide(row.from, from)?;
                    fill(dc, Shape { x: left, y, w: wide(row.from, to)? - left, h: high, r: px(4.0) }, Color { A: SELECTED, ..accent::now() })?;
                }
                self.face.draw(dc, text[row.from..row.to].trim_end_matches('\n'), 0.0, y, f32::MAX)?;
            }
            Ok(())
        })?;
        let x = rows.get(row).map_or(Ok(0.0), |row| wide(row.from, field.caret()))?;
        line.caret.go(Shape { x, y: pad + high * (row - first) as f32 + ((high - px(18.0)) / 2.0).round(), ..line.caret.to() })
    }

    /// What a line is, over it. `twin`: that of the entry's page, which is there already.
    fn edit_label(&self, laying: &mut Laying, (slot, twin): (Slot, Twin), (x, y, w): (f32, f32, f32), text: &str) -> Result<f32> {
        let desk = &self.quick.vault;
        let bit = match (twin, desk.edit.as_ref().and_then(|edit| edit.at)) {
            (Twin::Of(field), Some(at)) => Bit::Label(at.tag.wrapping_add(desk.epoch), field, false),
            _ => Bit::Call(slot),
        };
        let high = self.dim.measure("0")?.1;
        laying.piece(key(bit), Shape { x, y, w, h: high, r: 0.0 }, |dc| self.dim.draw(dc, text, 0.0, 0.0, w))?;
        Ok(y + high + self.px(5.0))
    }

    /// What there is to say under a line: that it can't be like that, and what it is elsewhere, with what takes it.
    fn edit_under(&self, laying: &mut Laying, slot: Option<Slot>, clash: Clash, (x, mut y, w): (f32, f32, f32)) -> Result<f32> {
        let (desk, say, px) = (&self.quick.vault, crate::say::<&'static str>, |v: f32| self.px(v));
        let Some(edit) = &desk.edit else { return Ok(y) };
        if let Some((_, text)) = edit.wrong.filter(|(of, _)| Some(*of) == slot) {
            y = self.form_warns(laying, said(text), (x, y + px(6.0), w), text)?;
        }
        let Some(n) = edit.clashes.iter().position(|one| *one == clash) else { return Ok(y) };
        let hidden = slot.is_some_and(|slot| edit.hides(slot) && edit.shown != Some(slot));
        let (take, was) = (say("Use that one", "Usar ese"), edit.draft.was());
        let what = Secret::new(match clash {
            Clash::Sites => say("The websites changed in Bitwarden too", "En Bitwarden también han cambiado los sitios").into(),
            Clash::Fields => say("These changed in Bitwarden too", "En Bitwarden también han cambiado estos").into(),
            Clash::Line(_) if hidden => say("In Bitwarden it's now another one", "En Bitwarden ahora es otra").into(),
            Clash::Line(part) if was.text(part).is_empty() => say("In Bitwarden it's now empty", "En Bitwarden ahora está vacío").into(),
            Clash::Line(part) => [say("In Bitwarden now: ", "Ahora en Bitwarden: "), was.text(part)].concat(),
        });
        let (pen, (tw, th)) = (self.dim.tinted(Color { A: 235, ..WHITE }), self.face.measure(take)?);
        let at = Shape { x: x + w - tw.ceil() - px(20.0), y: y + px(6.0), w: tw.ceil() + px(20.0), h: px(28.0), r: self.form_round(12.0) };
        let room = at.x - x - px(8.0);
        let high = pen.high(what.text(), room, 6)?;
        laying.piece(key(Bit::Theirs(edit.time, n, hidden)), Shape { x, y: at.y + ((at.h - high) / 2.0).round().max(0.0), w: room, h: high, r: 0.0 }, |dc| pen.write(dc, what.text(), (0.0, 0.0), room, 6))?;
        laying.spots.push((at, Spot::Vault(Act::Put(Put::Theirs(n)))));
        laying.piece(key(Bit::Press(Act::Put(Put::Theirs(n)), false)), at, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
            self.face.draw(dc, take, px(10.0), ((at.h - th) / 2.0).round(), f32::MAX)
        })?;
        Ok(at.y + high.max(at.h))
    }

    /// Something that is so or not, all along the card.
    fn edit_turn(&self, painter: &Painter, laying: &mut Laying, (x, y, w): (f32, f32, f32), text: Option<&'static str>, put: Put, on: bool) -> Result<f32> {
        let (high, act) = (self.px(WRITES), Act::Put(put));
        if let Some(text) = text {
            let lh = self.face.measure(text)?.1;
            self.form_says(laying, said(text), (x, y + ((high - lh) / 2.0).round(), w - self.px(SWITCH.0 + 8.0)), text, &self.face)?;
        }
        self.form_switch(painter, laying, (key(Bit::Press(act, false)), Spot::Vault(act)), (x + w - self.px(SWITCH.0), y, high), on)?;
        Ok(y + high)
    }

    /// What was made for a new login, for who wants it.
    fn edit_offer(&self, painter: &Painter, laying: &mut Laying, made: &Secret, (x, y, w): (f32, f32, f32)) -> Result<f32> {
        let (say, px) = (crate::say::<&'static str>, |v: f32| self.px(v));
        let (use_it, wide) = (say("Use it", "Usarla"), px(74.0));
        let (label, (_, lh), (_, vh)) = (say("One made for you", "Una hecha para ti"), self.dim.measure("0")?, self.face.measure("0")?);
        let room = w - wide - px(8.0);
        laying.piece(key(Bit::Offer), Shape { x, y: y + ((px(PRESSED) - lh - vh) / 2.0).round(), w: room, h: lh + vh, r: 0.0 }, |dc| {
            self.dim.draw(dc, label, 0.0, 0.0, room)?;
            self.face.draw(dc, made.text(), 0.0, lh, room)
        })?;
        self.form_button(painter, laying, key(Bit::Button(use_it.into(), false)), (x + w - wide + px(PAD), y, wide), (use_it, false), Some(Spot::Vault(Act::Put(Put::Offer))))
    }

    /// The lines of its kind.
    fn edit_lines(&self, painter: &Painter, laying: &mut Laying, edit: &Edit, entry: Option<&Item>, mut y: f32) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let draft = &edit.draft;
        for (n, line) in draft.lines().iter().enumerate().filter(|(_, line)| ![NAME, NOTES].contains(&line.part)) {
            let slot = Slot::Part(n);
            let field = match line.part {
                PASS => Some(Field::Password),
                CODE => Some(Field::Code),
                USER => Some(Field::User),
                "cardholderName" => Some(Field::User),
                _ => entry.and_then(|entry| entry.extras.iter().position(|extra| extra.0 == line.shown)).map(Field::Extra),
            };
            let there = entry.is_some_and(|entry| match field { Some(Field::User) => !entry.user.is_empty(), Some(Field::Password) => entry.password, Some(Field::Code) => entry.code, _ => true });
            let twin = field.filter(|_| there).map_or(Twin::None, Twin::Of);
            let name = match (field, entry) {
                (Some(field @ (Field::User | Field::Password | Field::Code)), Some(entry)) if there && field != Field::Code => called(field, entry),
                _ => shown(line.shown),
            };
            y = self.edit_label(laying, (slot, if field == Some(Field::Code) { Twin::None } else { twin }), (x, y, w), name)?;
            let keys = [line.hidden, line.part == PASS].iter().filter(|key| **key).count() as f32;
            let ask = if line.part == CODE { say("Its key, or an otpauth:// address", "Su clave, o una dirección otpauth://") } else { "" };
            let end = self.edit_line(painter, laying, (slot, twin), (x, y, w), ask, keys)?;
            let mut right = x + w - px(PRESS - 6.0);
            if line.part == PASS {
                self.vault_press(laying, (right, y, end - y), Act::Put(Put::Make), "\u{E8B1}", false)?;
                right -= px(PRESS);
            }
            if line.hidden {
                let on = edit.shown == Some(slot);
                self.vault_press(laying, (right, y, end - y), Act::Shows(slot), EYE[usize::from(on)], on)?;
            }
            y = self.edit_under(laying, Some(slot), Clash::Line(line.part), (x, end, w))? + px(NEXT);
            if let Some(made) = edit.offer.as_ref().filter(|_| line.part == PASS && edit.offers()) {
                y = self.edit_offer(painter, laying, made, (x, y, w))? + px(NEXT + 4.0);
            }
        }
        Ok(y)
    }

    /// Where a login is used.
    fn edit_sites(&self, painter: &Painter, laying: &mut Laying, edit: &Edit, entry: Option<&Item>, mut y: f32) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        for (n, id) in edit.sites.iter().enumerate() {
            let slot = Slot::Site(*id);
            let name = say("Website", "Sitio web");
            y = self.edit_label(laying, (slot, Twin::None), (x, y, w), name)?;
            let end = self.edit_line(painter, laying, (slot, if entry.is_some_and(|entry| n < entry.sites.len().min(6)) { Twin::Site(n) } else { Twin::None }), (x, y, w), "example.com", 1.0)?;
            self.vault_press(laying, (x + w - px(PRESS - 6.0), y, end - y), Act::Put(Put::NoSite(*id)), LESS, false)?;
            y = self.edit_under(laying, Some(slot), Clash::Line(""), (x, end, w))? + px(NEXT);
        }
        let text = say("Add a website", "Añadir un sitio web");
        let end = self.form_button(painter, laying, key(Bit::Button(text.into(), false)), (x - px(PAD), y, w + 2.0 * px(PAD)), (text, false), Some(Spot::Vault(Act::Put(Put::Site))))?;
        y = self.edit_under(laying, Some(Slot::Press(Put::Site)), Clash::Sites, (x, end, w))? + px(NEXT);
        Ok(y)
    }

    /// The user's own fields, each with what it is called, and what adds one.
    fn edit_owns(&self, painter: &Painter, laying: &mut Laying, edit: &Edit, entry: Option<&Item>, mut y: f32) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let (draft, inside) = (&edit.draft, w - px(PRESS - 4.0));
        for (id, own) in edit.owns.iter().zip(&draft.fields) {
            if own.sort == Is::Stays {
                continue;
            }
            let (named, slot) = (Slot::Named(*id), Slot::Own(*id));
            let twin = entry.and_then(|entry| entry.extras.iter().rposition(|extra| extra.0 == own.name.text())).map_or(Twin::None, |n| Twin::Of(Field::Extra(n)));
            // (Yes or no is told beside its name.)
            let flag = own.sort == Is::Flag;
            let end = self.edit_line(painter, laying, (named, Twin::None), (x, y, inside - if flag { px(SWITCH.0 + 18.0) } else { 0.0 }), say("What it is called", "Cómo se llama"), 0.0)?;
            if flag {
                self.edit_turn(painter, laying, (x, y, inside - px(2.0)), None, Put::Flag(*id), own.value.text() == "true")?;
            }
            self.vault_press(laying, (x + w - px(PRESS - 10.0), y, end - y), Act::Put(Put::NoOwn(*id)), LESS, false)?;
            y = self.edit_under(laying, Some(named), Clash::Line(""), (x, end, w))? + px(4.0);
            if flag {
                y += px(NEXT);
                continue;
            }
            let hides = own.sort == Is::Hidden;
            let end = self.edit_line(painter, laying, (slot, twin), (x, y, w), say("What it says", "Qué dice"), if hides { 1.0 } else { 0.0 })?;
            if hides {
                let on = edit.shown == Some(slot);
                self.vault_press(laying, (x + w - px(PRESS - 6.0), y, end - y), Act::Shows(slot), EYE[usize::from(on)], on)?;
            }
            y = self.edit_under(laying, Some(slot), Clash::Line(""), (x, end, w))? + px(NEXT + 4.0);
        }
        let text = say("Add a field", "Añadir un campo");
        y = self.form_says(laying, said(text), (x, y, w), text, &self.dim)? + px(6.0);
        let (all, third) = ([(say("Text", "Texto"), Is::Text), (say("Hidden", "Oculto"), Is::Hidden), (say("Yes or no", "Sí o no"), Is::Flag)], ((w + 2.0 * px(PAD) - 2.0 * px(GAP)) / 3.0).floor());
        let mut end = y;
        for (n, (text, sort)) in all.into_iter().enumerate() {
            end = self.form_button(painter, laying, key(Bit::Button(text.into(), false)), (x - px(PAD) + (third + px(GAP)) * n as f32, y, third), (text, false), Some(Spot::Vault(Act::Put(Put::Own(sort)))))?;
        }
        self.edit_under(laying, None, Clash::Fields, (x, end, w))
    }

    /// The folder it is in.
    fn edit_place(&self, laying: &mut Laying, edit: &Edit, y: f32) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let (draft, desk) = (&edit.draft, &self.quick.vault);
        let place = draft.folder.as_ref().and_then(|id| desk.held(edit.vault)?.places().iter().find(|place| place.sort == In::Folder && place.id.as_ref() == Some(id)));
        let name = place.map_or(say("No folder", "Sin carpeta"), |place| &place.name);
        let at = Shape { x, y, w, h: px(WRITES), r: 0.0 };
        laying.spots.push((Shape { x: x - px(PAD), w: w + 2.0 * px(PAD), ..at }, Spot::Vault(Act::Put(Put::Folder))));
        laying.piece(key(Bit::Place(SEED.hash_one((edit.vault, name)), false)), at, |dc| {
            let (label, mark) = (say("Folder", "Carpeta"), &self.quick.style.mark);
            let ((lw, lh), (nw, _), (iw, ih)) = (self.face.measure(label)?, self.dim.measure(name)?, mark.measure(INTO)?);
            let (y, room) = (((at.h - lh) / 2.0).round(), w - lw - iw - px(20.0));
            self.face.draw(dc, label, 0.0, y, f32::MAX)?;
            self.dim.draw(dc, name, w - iw - px(8.0) - nw.min(room), y, room)?;
            mark.draw(dc, INTO, w - iw, ((at.h - ih) / 2.0).round(), f32::MAX)
        })?;
        Ok(y + at.h)
    }

    /// Every field of the entry, each in its box, and what is chosen of it. How long it is, and where what has the keyboard is.
    pub(super) fn vault_edit(&self, painter: &Painter, laying: &mut Laying) -> Result<(f32, Option<(f32, f32)>)> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let Some(edit) = &desk.edit else { return Ok((0.0, None)) };
        let (draft, entry) = (&edit.draft, edit.at.and_then(|at| desk.entry(at)));
        // Its circle, as it was, and its name beside it.
        let (side, beside) = (px(FACE), px(FACE + 12.0));
        let (circle, tag) = (Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 }, edit.at.map_or(u64::MAX, |at| at.tag));
        laying.piece(key(Bit::Round(tag)), Shape { x, y: px(IN), ..circle }, |dc| match entry {
            Some(entry) => self.vault_face(painter, dc, circle, entry),
            None => self.vault_face(painter, dc, circle, &Item { kind: draft.kind(), ..Item::default() }),
        })?;
        let top = px(IN) + ((side - px(WRITES)) / 2.0).round();
        let end = self.edit_line(painter, laying, (Slot::Part(0), Twin::Name), (x + beside, top, w - beside - px(4.0)), say("Name", "Nombre"), 0.0)?;
        let end = self.edit_under(laying, Some(Slot::Part(0)), Clash::Line(NAME), (x + beside, end, w - beside))?;
        let mut from = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, end.max(px(IN) + side) + px(IN)))?;

        // What each kind has, and where a login is used.
        let mut y = self.edit_lines(painter, laying, edit, entry, from + px(12.0))?;
        if draft.kind() == Of::Login {
            y = self.edit_sites(painter, laying, edit, entry, y)?;
        }
        if draft.lines().len() > 2 {
            from = self.form_card(painter, laying, key(Bit::Card(1)), (from, y + px(6.0)))?;
        }

        // The notes, in as many rows as they take.
        if let Some(slot) = edit.part(NOTES) {
            y = self.edit_label(laying, (slot, if entry.is_some_and(|entry| entry.notes) { Twin::Of(Field::Notes) } else { Twin::None }), (x, from + px(12.0), w), say("Notes", "Notas"))?;
            let end = self.edit_line(painter, laying, (slot, Twin::Of(Field::Notes)), (x, y, w), "", 0.0)?;
            y = self.edit_under(laying, Some(slot), Clash::Line(NOTES), (x, end, w))?;
            from = self.form_card(painter, laying, key(Bit::Card(2)), (from, y + px(IN)))?;
        }

        // The user's own, with what each is called.
        y = self.edit_owns(painter, laying, edit, entry, from + px(12.0))?;
        // (What isn't changed here is all the same in what is saved, and it is said.)
        for text in self.vault_stays(entry, draft.fields.iter().filter(|own| own.sort == Is::Stays).count()) {
            y = self.form_says(laying, said(&text), (x, y + px(10.0), w), &text, &self.dim)?;
        }
        from = self.form_card(painter, laying, key(Bit::Card(3)), (from, y + px(IN)))?;

        // Where it is kept, and how it is told from the rest.
        y = self.edit_place(laying, edit, from + px(4.0))?;
        y = self.edit_turn(painter, laying, (x, y, w), Some(say("Favourite", "Favorita")), Put::Favourite, draft.favourite)?;
        y = self.edit_turn(painter, laying, (x, y, w), Some(say("Ask for the master password again", "Pedir otra vez la contraseña maestra")), Put::Again, draft.again)?;
        let long = self.form_card(painter, laying, key(Bit::Card(4)), (from, y + px(4.0)))? - px(GAP);
        let on = match desk.form.on {
            Slot::Press(put) => Act::Put(put),
            slot => Act::Slot(slot),
        };
        let at = laying.spots.iter().find(|(_, spot)| *spot == Spot::Vault(on)).map(|(at, _)| *at);
        if let (Some(at), Act::Put(_)) = (at, on) {
            self.vault_ring(painter, laying, at)?;
        }
        Ok((long, at.map(|at| (at.y, at.y + at.h))))
    }

    /// Around what the keyboard is at, where nothing is written.
    pub(super) fn vault_ring(&self, painter: &Painter, laying: &mut Laying, at: Shape) -> Result<()> {
        let by = self.px(3.0);
        let own = Shape { x: 0.0, y: 0.0, w: at.w + 2.0 * by, h: at.h + 2.0 * by, r: at.r.max(self.form_round(10.0)) + if self.flat() { 0.0 } else { by } };
        let part = laying.piece(key(Bit::Ring), Shape { x: at.x - by, y: at.y - by, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
        if let Inside::Dots(plate) = &part.inside {
            return plate.go(own);
        }
        let plate = Plate::new(painter, own, Color { A: 0, ..WHITE })?;
        plate.edge_of(painter, self.px(2.0), self.lit(false))?;
        part.piece.surface.visual().Children()?.InsertAtTop(plate.visual())?;
        part.inside = Inside::Dots(plate);
        Ok(())
    }

    /// Of an entry just turned into lines, or back: each goes from where its twin was, and that one gives its place at once. (Its words are the same ones at the
    /// same place: it is seen as one thing that grows a box.)
    pub(super) fn vault_turns_into(&self, there: &[Part], old: &[Part]) -> Result<()> {
        // From the piece's corner to its words.
        let inset = |p: &Part| -> Result<(f32, f32)> {
            Ok(match &p.key {
                Key::Vault(Bit::Write(Slot::Part(_), Twin::Of(Field::Notes))) => (self.px(PAD), self.px(PAD)),
                Key::Vault(Bit::Write(..)) => (self.px(PAD), ((p.at.h - self.face.measure("0")?.1) / 2.0).round()),
                Key::Vault(Bit::Site(..)) => (0.0, self.dim.measure("0")?.1),
                _ => (0.0, 0.0),
            })
        };
        for p in there.iter().filter(|p| p.new) {
            let twin = Twin::of(&p.key);
            let Some(was) = old.iter().find(|p| twin != Twin::None && Twin::of(&p.key) == twin) else { continue };
            let (from, to) = (inset(was)?, inset(p)?);
            p.piece.put(was.at.x + from.0 - to.0, -(was.at.y + from.1 - to.1))?;
            p.piece.go(p.at.x, -p.at.y, Swing::alone())?;
            if let Inside::Line(line) = &p.inside {
                line.comes()?;
            }
            match &was.inside {
                Inside::Line(line) => leave_in(line.words.visual(), 1)?,
                _ => leave_in(was.piece.surface.visual(), 1)?,
            }
        }
        Ok(())
    }

    /// What a line of the form is called, for its menu.
    pub(super) fn vault_slot_name(&self, slot: Slot) -> Option<Secret> {
        let Some(edit) = &self.quick.vault.edit else { return Some(Secret::new(hint(slot).1.into())) };
        let text = match slot {
            Slot::Part(n) => shown(edit.draft.lines().get(n)?.shown),
            Slot::Site(_) => crate::say("Website", "Sitio web"),
            Slot::Named(id) | Slot::Own(id) => edit.own(id).map(|own| own.name.text()).filter(|name| !name.is_empty()).unwrap_or(crate::say("Field", "Campo")),
            Slot::Press(_) => return None,
            _ => hint(slot).1,
        };
        Some(Secret::new(text.into()))
    }
}

/// The sign of a kind.
pub(super) fn sign_of(kind: Of) -> &'static str {
    glyph_of(kind).unwrap_or("\u{E774}")
}
