//! One of them, whole: its fields, its code, and what they do.
use super::*;

impl Bar {
    /// An entry: what it is called, and each thing it has with what is done with it.
    pub(super) fn vault_item(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let Some((open, entry, held)) = desk.open.and_then(|open| Some((open, desk.entry(open.at)?, desk.held(open.at.vault)?))) else { return Ok(0.0) };
        let (tag, id, at) = (open.at.tag, open.at.tag.wrapping_add(desk.epoch), open.at.entry);
        let (face, side, beside) = (self.form_pen(painter, TITLE)?, px(FACE), px(FACE + 12.0));
        let circle = Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 };
        laying.piece(key(Bit::Round(tag)), Shape { x, y: px(IN), ..circle }, |dc| self.vault_face(painter, dc, circle, entry))?;
        let several = desk.mine().count() > 1;
        let what = match entry.kind {
            _ if several => desk.vault(open.at.vault).map_or("", |one| &one.name),
            Of::Login => "",
            Of::Card => say("Card", "Tarjeta"),
            Of::Identity => say("Identity", "Identidad"),
            Of::Note => say("Note", "Nota"),
            Of::Key => say("SSH key", "Clave SSH"),
            Of::Unread => say("Can't be read here", "No se puede leer aquí"),
        };
        let ((_, nh), (_, wh)) = (face.measure("0")?, self.dim.measure("0")?);
        let top = px(IN) + ((side - nh - if what.is_empty() { 0.0 } else { wh }) / 2.0).round();
        let writes = entry.fixed.is_none();
        let room = w - beside - if writes { px(PRESS) } else { 0.0 };
        laying.piece(key(Bit::Name(tag)), Shape { x: x + beside, y: top, w: room, h: nh, r: 0.0 }, |dc| face.draw(dc, &entry.name, 0.0, 0.0, room))?;
        if writes {
            self.vault_press(laying, (x + w - px(PRESS - 8.0), px(IN), side), Act::Edit, super::order::PENCIL, false)?;
        }
        if !what.is_empty() {
            self.form_says(laying, said(what), (x + beside, top + nh, w - beside), what, &self.dim)?;
        }
        let from = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, px(IN) + side + px(IN)))?;
        if entry.kind == Of::Unread {
            return Ok(from - px(GAP));
        }
        let mut y = from + px(6.0);
        let user = Secret::new(entry.user.clone());
        if !entry.user.is_empty() {
            y = self.vault_field(painter, laying, y, (id, Field::User, entry), Some(&user), false)?;
        }
        if desk.barred() {
            y = self.vault_sites(laying, y, id, entry)?;
            let text = say("This one asks for the master password again.", "Esta pide otra vez la contraseña maestra.");
            y = self.form_says(laying, said(text), (x, y + px(8.0), w), text, &self.dim)? + px(10.0);
            y = self.vault_asks(painter, laying, y, &[Slot::Master], (say("Continue", "Continuar"), say("Opening…", "Abriendo…")))?;
            return Ok(self.form_card(painter, laying, key(Bit::Card(1)), (from, y + px(IN)))? - px(GAP));
        }
        // (Opened only to be shown, and gone at the end of this line's turn.)
        let shown = |field: Field| desk.shown.filter(|shown| shown.field == field).and_then(|_| held.open(at, field));
        if entry.password {
            y = self.vault_field(painter, laying, y, (id, Field::Password, entry), shown(Field::Password).as_ref(), true)?;
        }
        if entry.code
            && let Some(secret) = held.open(at, Field::Code)
        {
            y = self.vault_code(painter, laying, y, (id, entry), &secret)?;
        }
        y = self.vault_sites(laying, y, id, entry)?;
        for (n, (_, hides)) in entry.extras.iter().enumerate() {
            let field = Field::Extra(n);
            // ponytail: the entry doesn't tell a yes or no from a text, so one that says just that is shown as the other. Its kind in `Entry::extras` if it ever matters.
            let value = if *hides { shown(field) } else { held.open(at, field).map(|value| match value.text() {
                "true" => Secret::new(say("Yes", "Sí").into()),
                "false" => Secret::new(say("No", "No").into()),
                "" => Secret::new("\u{2013}".into()),
                _ => value,
            }) };
            y = self.vault_field(painter, laying, y, (id, field, entry), value.as_ref(), *hides)?;
        }
        if entry.passkey {
            let text = say("It has a passkey, which only your browser can use.", "Tiene una clave de acceso, que solo puede usar tu navegador.");
            y = self.form_says(laying, said(text), (x, y + px(8.0), w), text, &self.dim)? + px(8.0);
        }
        if entry.files > 0 {
            let text = say("It has files, which you can open in Bitwarden.", "Tiene archivos, que puedes abrir en Bitwarden.");
            y = self.form_says(laying, said(text), (x, y + px(8.0), w), text, &self.dim)? + px(8.0);
        }
        if y > from + px(6.0) {
            y = self.form_card(painter, laying, key(Bit::Card(1)), (from, y + px(6.0)))?;
        } else {
            y = from;
        }
        if entry.notes
            && let Some(notes) = held.open(at, Field::Notes)
        {
            let (from, pen) = (y, self.dim.tinted(Color { A: 235, ..WHITE }));
            y = self.vault_label(painter, laying, (y + px(6.0), px(FIELD) - px(10.0)), (id, Field::Notes, entry), false)?;
            let high = pen.high(notes.text(), w, LINES)?;
            laying.piece(key(Bit::Notes(id)), Shape { x, y, w, h: high, r: 0.0 }, |dc| pen.write(dc, notes.text(), (0.0, 0.0), w, LINES))?;
            y = self.form_card(painter, laying, key(Bit::Card(2)), (from, y + high + px(IN)))?;
        }
        Ok(self.vault_fixed(painter, laying, y, (open.at, entry))? - px(GAP))
    }

    /// Where it is used, each with the key that opens it, if it is a web page.
    fn vault_sites(&self, laying: &mut Laying, mut y: f32, id: u64, entry: &Item) -> Result<f32> {
        let (x, w) = self.form_inside();
        for (n, site) in entry.sites.iter().enumerate().filter(|(_, site)| !site.is_empty()).take(6) {
            let (room, label) = (w - self.px(PRESS), crate::say("Website", "Sitio web"));
            let [lh, vh] = [&self.dim, &self.face].map(|pen| pen.measure("0").map_or(0.0, |size| size.1));
            let top = ((self.px(FIELD) - lh - vh) / 2.0).round();
            laying.piece(key(Bit::Site(id, n)), Shape { x, y: y + top, w: room, h: lh + vh, r: 0.0 }, |dc| {
                self.dim.draw(dc, label, 0.0, 0.0, room)?;
                self.face.draw(dc, find::host(site), 0.0, lh, room)
            })?;
            if find::page(site).is_some() {
                self.vault_press(laying, (x + w - self.px(PRESS - 8.0), y, self.px(FIELD)), Act::Site(n), AWAY, false)?;
            }
            y += self.px(FIELD);
        }
        Ok(y)
    }

    /// A key with only its sign, in the middle of something so `high`.
    pub(in crate::bar::quick::subview::vault) fn vault_press(&self, laying: &mut Laying, (x, y, high): (f32, f32, f32), act: Act, sign: &str, on: bool) -> Result<()> {
        let at = Shape { x, y: y + ((high - self.px(PRESS)) / 2.0).round(), w: self.px(PRESS), h: self.px(PRESS), r: self.form_round(PRESS / 2.0) };
        laying.spots.push((at, Spot::Vault(act)));
        let pen = if sign == AWAY || sign == PLUS { self.quick.style.mark.tinted(WHITE) } else { self.glyph.clone() };
        laying.piece(key(Bit::Press(act, on)), at, |dc| {
            let (w, h) = pen.measure(sign)?;
            pen.draw(dc, sign, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
        }).map(drop)
    }

    /// What a thing of an entry is called, over it, and the keys at its end: what copies it, or that it was; and what shows it, if it `hides`.
    /// Where what it is goes.
    fn vault_label(&self, painter: &Painter, laying: &mut Laying, (y, high): (f32, f32), (id, field, entry): (u64, Field, &Item), hides: bool) -> Result<f32> {
        let (px, desk, (x, w)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        let copied = desk.copied.filter(|copied| copied.field == field && copied.tag.is_some());
        let ((_, lh), (_, vh)) = (self.dim.measure("0")?, self.face.measure("0")?);
        let (top, room) = (y + ((px(FIELD) - lh - vh) / 2.0).round(), w - px(PRESS) * if hides { 2.0 } else { 1.0 });
        let text = if copied.is_some() { was_copied(field) } else { called(field, entry) };
        laying.piece(key(Bit::Label(id, field, copied.is_some())), Shape { x, y: top, w: room, h: lh, r: 0.0 }, |dc| self.dim.draw(dc, text, 0.0, 0.0, room))?;
        let end = x + w - px(PRESS - 8.0);
        if let Some(copied) = copied {
            let at = Shape { x: end, y: y + ((high - px(PRESS)) / 2.0).round(), w: px(PRESS), h: px(PRESS), r: self.form_round(PRESS / 2.0) };
            laying.spots.push((at, Spot::Vault(Act::Copy(field))));
            laying.piece(key(Bit::Tick(copied.n)), at, |dc| {
                let mark = self.quick.style.mark.tinted(WHITE);
                let (w, h) = mark.measure(TICK)?;
                mark.draw(dc, TICK, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
            })?;
            let side = px(DIAL + 4.0);
            self.vault_rest(painter, laying, copied, (at.x + ((at.w - side) / 2.0).round(), at.y + ((at.h - side) / 2.0).round(), side))?;
        } else {
            self.vault_press(laying, (end, y, high), Act::Copy(field), COPY, false)?;
        }
        if hides {
            let on = desk.shown.is_some_and(|shown| shown.field == field);
            self.vault_press(laying, (end - px(PRESS), y, high), Act::Eye(field), if on { "\u{ED1A}" } else { "\u{E7B3}" }, on)?;
        }
        Ok(top + lh)
    }

    /// One thing of an entry. `value`: what it is, to be painted and nothing else; none, dots in its place.
    fn vault_field(&self, painter: &Painter, laying: &mut Laying, y: f32, what: (u64, Field, &Item), value: Option<&Secret>, hides: bool) -> Result<f32> {
        let ((x, w), (id, field, _)) = (self.form_inside(), what);
        let room = w - self.px(PRESS) * if hides { 2.0 } else { 1.0 };
        let one = self.face.measure("0")?.1;
        let high = value.map_or(Ok(one), |value| self.face.high(value.text(), room, 8))?.max(one);
        let top = self.vault_label(painter, laying, (y, self.px(FIELD)), what, hides)?;
        // (Which time it is shown, and never what: a key of a piece stays as long as the piece.)
        let time = match (value, self.quick.vault.shown) {
            (None, _) => 0,
            (Some(_), Some(shown)) if hides => shown.n,
            // (By what it says now: it can be changed while it is seen.)
            (Some(value), _) => SEED.hash_one(value.text()) as u32 | 1 << 31,
        };
        laying.piece(key(Bit::Value(id, field, time)), Shape { x, y: top, w: room, h: high, r: 0.0 }, |dc| match value {
            Some(value) => self.face.write(dc, value.text(), (0.0, 0.0), room, 8),
            None => self.face.draw(dc, DOTS, 0.0, 0.0, room),
        })?;
        Ok(y + self.px(FIELD) + high - one)
    }

    /// Its code, big, with what is left of it; and in its last seconds the one after beside it, which comes to its place at its turn.
    fn vault_code(&self, painter: &Painter, laying: &mut Laying, y: f32, (id, entry): (u64, &Item), secret: &Secret) -> Result<f32> {
        let (px, desk, (x, _)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        let moment = desk.now();
        let Some((now, left, each)) = digits(secret, moment.as_secs()) else { return Ok(y) };
        let top = self.vault_label(painter, laying, (y, px(CODED)), (id, Field::Code, entry), false)?;
        let (step, late) = (moment.as_secs() / each.max(1), left <= LAST);
        let pen = self.form_pen(painter, DIGITS)?;
        let code = |laying: &mut Laying, digits: &Secret, step: u64, x: f32, after: bool| -> Result<f32> {
            let text = Secret::new(grouped(digits.text()));
            let (w, h) = pen.measure(text.text())?;
            let own = if after { AFTER } else { 1.0 };
            let part = laying.piece(key(Bit::Code(id, step)), Shape { x, y: top + ((h - h * own) * 0.8).round(), w: w.ceil() + 2.0, h, r: 0.0 }, |dc| pen.draw(dc, text.text(), 0.0, 0.0, f32::MAX))?;
            let was = if let Inside::Next(was) = part.inside { Some(was) } else { None };
            if was != Some(after) {
                if was.is_some() || after {
                    part.piece.size(if was == Some(true) { AFTER } else { own }, own, Swing::alone())?;
                }
                part.inside = Inside::Next(after);
            }
            Ok(x + w + px(14.0))
        };
        let side = px(DIAL);
        let next = code(laying, &now, step, x + side + px(10.0), false)?;
        if late && let Some((after, ..)) = digits(secret, moment.as_secs() + left) {
            code(laying, &after, step + 1, next, true)?;
        }
        let left = Duration::from_secs(moment.as_secs() + left).saturating_sub(moment);
        let high = pen.measure("0")?.1;
        let tint = if late { LATE.into() } else { self.lit(false) };
        self.vault_dial(painter, laying, key(Bit::Dial(step, late)), (x, top + ((high - side) / 2.0).round(), side), (left.as_secs_f32() / each as f32, left), tint)?;
        Ok(y + px(CODED) + px(4.0))
    }

    /// Every vault, with how it is, whether Windows Hello opens it, and what takes it from this PC; and at the end, another one.
    pub(super) fn vault_all(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let mut y = 0.0;
        for one in desk.mine() {
            let from = y;
            let state = match one.stage {
                _ if one.held.is_none() => say("Locked", "Cerrada").into(),
                Stage::Open { as_of, .. } => brought(as_of, one.fail == Some(Fail::Offline)),
                _ => say("Updating…", "Actualizando…").into(),
            };
            let (side, left) = (px(CIRCLE), px(CIRCLE + 12.0));
            let ((_, nh), (_, sh)) = (self.face.measure("0")?, self.dim.measure("0")?);
            laying.piece(key(Bit::Vault(one.id, state.clone())), Shape { x, y: y + px(12.0), w, h: side.max(nh + sh), r: 0.0 }, |dc| {
                self.form_circle(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 }, (&letter(&one.name), hue("", &one.name, HUES.len())), &self.face)?;
                let top = ((side - nh - sh) / 2.0).round();
                self.face.draw(dc, &one.name, left, top.max(0.0), w - left)?;
                self.dim.draw(dc, &state, left, top.max(0.0) + nh, w - left)
            })?;
            y += px(12.0) + side + px(10.0);
            if let Some(on) = one.hello {
                let (text, high) = (say("Open with Windows Hello", "Abrir con Windows Hello"), px(36.0));
                let th = self.face.measure(text)?.1;
                laying.piece(key(Bit::Label(one.id.into(), Field::Password, false)), Shape { x, y: y + ((high - th) / 2.0).round(), w: w - px(SWITCH.0 + 8.0), h: th, r: 0.0 }, |dc| self.face.draw(dc, text, 0.0, 0.0, f32::MAX))?;
                self.form_switch(painter, laying, (key(Bit::Switch(one.id)), Spot::Vault(Act::UseHello(one.id, !on))), (x + w - px(SWITCH.0), y, high), on)?;
                y += high + px(8.0);
            }
            if one.fail == Some(Fail::Hello) {
                let text = why(Fail::Hello, desk.page, false);
                y = self.form_warns(laying, said(text), (x, y, w), text)? + px(10.0);
            }
            let armed = desk.armed == Some(one.id);
            let text = if armed { say("Press again to forget it", "Pulsa otra vez para olvidarla") } else { say("Forget it on this PC", "Olvidarla en este PC") };
            let at = Shape { x, y, w, h: px(super::super::form::PRESSED), r: self.form_round(12.0) };
            laying.spots.push((at, Spot::Vault(Act::Forget(one.id))));
            laying.piece(key(Bit::Press(Act::Forget(one.id), armed)), at, |dc| {
                let (tw, th) = self.face.measure(text)?;
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, if armed { RED } else { RAISED })?;
                self.face.draw(dc, text, ((w - tw) / 2.0).round(), ((at.h - th) / 2.0).round(), f32::MAX)
            })?;
            y = self.form_card(painter, laying, key(Bit::Card(one.id)), (from, y + at.h + px(IN)))?;
        }
        let text = say("Connect another one", "Conectar otro");
        self.form_goes(laying, key(Bit::Goes(text.into())), y, (PLUS, text), Spot::Vault(Act::Add))
    }
}
