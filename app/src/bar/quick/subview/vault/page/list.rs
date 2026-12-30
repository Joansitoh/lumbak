//! The list of what there is: its rows, how each looks, and how one goes to its page.
use super::*;

impl Bar {
    /// The circle and the name of an entry go from its row, whose top is at `y`, to its page; or back from there, and then the row's own take
    /// their place. Turned round half way they go on from where they are: `homing` are those that were still going back.
    pub(super) fn vault_travels(&self, stand: &Stand, (row, y): (&Part, f32), (page, homing): (&[Part], &[Part]), into: bool) -> Result<()> {
        let (places, swing) = (self.vault_places(row.at)?, Swing::alone());
        let all = stand.visual().Children()?;
        for p in page {
            let n = match p.key {
                Key::Vault(Bit::Round(_)) => 0,
                Key::Vault(Bit::Name(_)) => 1,
                _ => continue,
            };
            let (x, up, less) = (row.at.x + places[n].x, -(y + places[n].y), LESS[n]);
            // (It is over all that comes and goes.)
            all.Remove(p.piece.surface.visual())?;
            all.InsertAtTop(p.piece.surface.visual())?;
            if into {
                // (One that was going to where its row was before a search is no way to it from where it is.)
                let here = |was: &&Part| was.key == p.key && (was.piece.to().0 - x).abs() < 1.0 && (was.piece.to().1 - up).abs() < 1.0;
                match homing.iter().find(here) {
                    Some(was) => p.piece.takes(&was.piece, 1.0, swing)?,
                    None => p.piece.put(x, up).and_then(|()| p.piece.size(less, 1.0, swing))?,
                }
                p.piece.go(p.at.x, -p.at.y, swing)?;
            } else {
                p.piece.size(p.piece.sized(), less, swing)?;
                p.piece.go(x, up, swing)?;
                // (Once the row's own is there under it: with both half seen at once it would blink.)
                p.piece.surface.fade_after(LANDS + COMES, 0.0)?;
            }
        }
        let Inside::Entry(words, ..) = &row.inside else { return Ok(()) };
        if into {
            // (By a fade of nothing: over the one that brought them, a value that is set may be lost.)
            return leave_in(words.visual(), 1);
        }
        words.visual().SetOpacity(0.0)?;
        words.fade_after(LANDS, 1.0)
    }

    /// Where in an entry's row its circle, its name and its user are.
    fn vault_places(&self, row: Shape) -> Result<[Shape; 3]> {
        let px = |v: f32| self.px(v);
        let (left, side, nh, uh) = (px(WORDS), px(CIRCLE), self.face.measure("0")?.1, self.dim.measure("0")?.1);
        let (top, w) = (((row.h - nh - uh) / 2.0).round(), row.w - left - px(12.0));
        Ok([Shape { x: px(12.0), y: ((row.h - side) / 2.0).round(), w: side, h: side, r: side / 2.0 }, Shape { x: left, y: top, w, h: nh, r: 0.0 }, Shape { x: left, y: top + nh, w, h: uh, r: 0.0 }])
    }

    /// What of the vaults there is to say or to do before anything else: those locked, and those that want something.
    fn vault_news(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, desk, (x, w)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        let mut y = 0.0;
        for one in desk.mine() {
            let name = &one.name;
            if one.held.is_none() {
                let text = crate::say(format!("{name} is locked"), format!("{name} está cerrado"));
                y = self.form_goes(laying, key(Bit::Goes(text.clone())), y, (LOCK, &text), Spot::Vault(Act::Open(one.id)))? + px(GAP);
                continue;
            }
            if let Stage::Open { sign_in: true, .. } = one.stage {
                let text = crate::say(format!("Sign in to {name} again"), format!("Inicia sesión otra vez en {name}"));
                y = self.form_goes(laying, key(Bit::Goes(text.clone())), y, (WARNS, &text), Spot::Vault(Act::Open(one.id)))? + px(GAP);
            }
            if let Some(fail @ (Fail::Wait | Fail::Changed | Fail::Broken | Fail::Hello)) = one.fail {
                let text = why(fail, Page::List, false);
                let end = self.form_warns(laying, said(text), (x, y + px(12.0), w), text)?;
                y = self.form_card(painter, laying, key(Bit::Card(one.id)), (y, end + px(12.0)))?;
            }
        }
        if let Some(id) = desk.offers {
            let (text, from, half) = (crate::say("Open it with Windows Hello next time?", "¿Abrirla con Windows Hello la próxima vez?"), y, ((w - px(GAP)) / 2.0).round());
            y = self.form_says(laying, said(text), (x, y + px(IN), w), text, &self.face)? + px(12.0);
            let words = [crate::say("Yes", "Sí"), crate::say("Not now", "Ahora no")];
            self.form_button(painter, laying, key(Bit::Button(words[0].into(), true)), (x, y, half), (words[0], true), Some(Spot::Vault(Act::UseHello(id, true))))?;
            y = self.form_button(painter, laying, key(Bit::Button(words[1].into(), false)), (x + half + px(GAP), y, half), (words[1], false), Some(Spot::Vault(Act::UseHello(id, false))))?;
            y = self.form_card(painter, laying, key(Bit::Card(0)), (from, y + px(IN)))?;
        }
        Ok(y)
    }

    /// The entries, those of each group in a card: how long all of it is, and how far down it is to go from `begins`. Only what is near `trail`,
    /// where it has been or is going, is laid.
    pub(super) fn vault_list(&self, painter: &Painter, laying: &mut Laying, trail: Span, begins: f32, room: f32) -> Result<(f32, f32)> {
        let (px, desk, (x, w), (left, inner)) = (|v: f32| self.px(v), &self.quick.vault, self.form_room(), self.form_inside());
        let mut y = self.vault_news(painter, laying)?;
        if desk.found.is_empty() {
            let text = match desk.index.is_empty() {
                _ if desk.over() == 0.0 => return Ok((y - px(GAP), begins)),
                true => crate::say("There is nothing in it.", "No hay nada en ella."),
                false if desk.query.text().trim().is_empty() => crate::say("There is nothing here.", "Aquí no hay nada."),
                false => crate::say("Nothing is found.", "No se encuentra nada."),
            };
            let end = self.form_says(laying, said(text), (left, y + px(IN), inner), text, &self.dim)? + px(IN);
            let mut end = self.form_card(painter, laying, key(Bit::Under(Group::Found)), (y, end))?;
            // (What isn't there can be made, called as it was searched for.)
            let query = desk.query.text().trim();
            if !query.is_empty() && desk.only != Only::Trash {
                let text = crate::say(format!("New “{query}”"), format!("Crear «{query}»"));
                end = self.form_goes(laying, key(Bit::Goes(text.clone())), end, (PLUS, &text), Spot::Vault(Act::New))? + px(GAP);
            }
            return Ok((self.vault_bin(laying, end)? - px(GAP), begins));
        }
        // Where each one goes.
        let (mut places, mut groups) = (Vec::with_capacity(desk.found.len()), Vec::new());
        for group in desk.found.chunk_by(|a, b| a.0 == b.0) {
            let from = y;
            y += px(if group[0].0 == Group::Found { 4.0 } else { NAMED });
            for _ in group {
                places.push(y);
                y += px(ENTRY);
            }
            y += px(2.0);
            groups.push((group[0].0, from, y));
            y += px(GAP);
        }
        let long = self.vault_bin(laying, y)? - px(GAP);
        // (The chosen one is seen: whole, and with what is over it if it is the first.)
        let one = places[desk.chosen.min(places.len() - 1)];
        let to = if !desk.seeks { begins } else if desk.chosen == 0 { 0.0 } else { begins.min(one).max(one + px(ENTRY) - room) };
        let near = Span { from: trail.from.min(to) - room, to: trail.to.max(to) + 2.0 * room };
        let is_near = |from: f32, to: f32| to > near.from && from < near.to;
        let behind = Shape { x: 0.0, y: one, w: w - px(8.0), h: px(ENTRY) - px(2.0), r: self.form_round(CORNER - 4.0) };
        let part = laying.piece(key(Bit::Chosen), Shape { x: x + px(4.0), y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
        if let Inside::Dots(plate) = &part.inside {
            plate.go(behind)?;
        } else {
            let plate = Plate::new(painter, behind, Color { A: 26, ..WHITE })?;
            part.piece.surface.visual().Children()?.InsertAtTop(plate.visual())?;
            part.inside = Inside::Dots(plate);
        }
        for (group, from, end) in groups {
            if !is_near(from, end) {
                continue;
            }
            let name = match group {
                Group::Lately => crate::say("Used lately", "Usadas hace poco"),
                Group::Favourite => crate::say("Favourites", "Favoritas"),
                Group::All => crate::say("All", "Todas"),
                Group::Found => "",
            };
            if !name.is_empty() {
                laying.piece(key(Bit::Over(group)), Shape { x: left, y: from + px(10.0), w: inner, h: px(OVER - 4.0), r: 0.0 }, |dc| self.dim.draw(dc, name, 0.0, 0.0, inner))?;
            }
            // (Its card is cut where nobody sees it: a plate for thousands would be too high for the graphics.)
            let (from, end) = (from.max(near.from - px(300.0)), end.min(near.to + px(300.0)));
            self.form_card(painter, laying, key(Bit::Under(group)), (from, end))?;
            if let (true, Some(Part { inside: Inside::Dots(plate), .. })) = (desk.rolls, laying.parts.last()) {
                plate.put(plate.to())?;
            }
        }
        let many = desk.told.iter().filter(|one| one.held.is_some()).count() > 1;
        for (n, y) in places.into_iter().enumerate() {
            if y >= near.to {
                break;
            }
            let at = desk.found[n].1;
            if let Some(entry) = desk.entry(at).filter(|_| is_near(y, y + px(ENTRY))) {
                let shape = Shape { x: x + px(4.0), y, w: w - px(8.0), h: px(ENTRY) - px(2.0), r: self.form_round(CORNER - 4.0) };
                laying.spots.push((shape, Spot::Vault(Act::Row(n))));
                self.vault_row(painter, laying, shape, (at, entry), many)?;
            }
        }
        Ok((long, to))
    }

    /// An entry: its circle, its name and its user; and once something of it is copied, what, and how long it stays.
    fn vault_row(&self, painter: &Painter, laying: &mut Laying, shape: Shape, (at, entry): (At, &Item), many: bool) -> Result<()> {
        let [circle, name, user] = self.vault_places(shape)?;
        let copied = self.quick.vault.copied.filter(|copied| copied.tag == Some(at.tag));
        let (why, found) = self.vault_why(at, entry);
        let part = laying.piece(key(Bit::Row(at.tag, many, why)), Shape { w: 1.0, h: 1.0, ..shape }, |_| Ok(()))?;
        // (Nothing is painted on the piece itself, but where its words are goes by how big the row is.)
        part.at = shape;
        if part.new {
            let words = Surface::new(painter, shape.w as u32, shape.h as u32)?;
            words.paint(|dc| {
                self.vault_circle(dc, circle, entry, (&self.face, &self.glyph))?;
                if many {
                    self.vault_mark(dc, circle, at.vault)?;
                }
                self.face.draw(dc, &entry.name, name.x, name.y, name.w)
            })?;
            let own = Surface::new(painter, user.w as u32, user.h.ceil() as u32)?;
            own.paint(|dc| self.dim.draw(dc, found.text(), 0.0, 0.0, user.w))?;
            own.place(user.x, user.y)?;
            let inside = part.piece.surface.visual().Children()?;
            inside.InsertAtTop(words.visual())?;
            inside.InsertAtTop(own.visual())?;
            part.inside = Inside::Entry(words, own, true);
        }
        if let Inside::Entry(_, own, shows) = &mut part.inside
            && *shows == copied.is_some()
        {
            *shows = copied.is_none();
            own.fade(if copied.is_some() { 0.0 } else { 1.0 })?;
        }
        let Some(copied) = copied else { return Ok(()) };
        let (text, pen) = (was_copied(copied.field), self.dim.tinted(WHITE));
        laying.piece(key(Bit::Copied(copied.n)), Shape { x: shape.x + user.x, y: shape.y + user.y, w: user.w - self.px(DIAL + 8.0), h: user.h.ceil(), r: 0.0 }, |dc| pen.draw(dc, text, 0.0, 0.0, f32::MAX))?;
        let side = self.px(DIAL);
        self.vault_rest(painter, laying, copied, (shape.x + shape.w - self.px(14.0) - side, shape.y + ((shape.h - side) / 2.0).round(), side))
    }

    /// What is said under an entry's name, and which of what it has that is: its user, or where it is used; and of one that was found by something else, that: so that it
    /// is seen why it is there.
    pub(super) fn vault_why(&self, at: At, entry: &Item) -> (u8, Secret) {
        let own = if entry.kind == Of::Unread { crate::say("Can't be read here", "No se puede leer aquí") } else if entry.user.is_empty() { entry.sites.first().map_or("", |site| find::host(site)) } else { &entry.user };
        let desk = &self.quick.vault;
        let query: String = lumbak_core::search::folded(desk.query.text().trim()).collect();
        let has = |text: &str, word: &str| lumbak_core::search::folded(text).collect::<String>().contains(word);
        let left = query.split_whitespace().find(|word| !has(&entry.name, word) && !has(own, word));
        let other = left.filter(|_| entry.kind != Of::Unread).and_then(|word| {
            let places = desk.held(at.vault).map_or(&[][..], |held| held.places());
            let sites = entry.sites.iter().map(|site| find::host(site));
            let all = sites.chain(entry.places.iter().filter_map(|n| places.get(*n)).map(|place| &place.name[..])).chain(entry.extras.iter().map(|extra| own_name(&extra.0, entry)));
            all.enumerate().find(|(_, text)| has(text, word))
        });
        match other {
            Some((n, text)) => (n as u8 + 1, Secret::new(if own.is_empty() { text.to_owned() } else { [own, "  ·  ", text].concat() })),
            None => (0, Secret::new(own.to_owned())),
        }
    }

    /// How long what was copied stays there, from when it was. (Nothing for what isn't taken away.)
    pub(in crate::bar::quick::subview::vault) fn vault_rest(&self, painter: &Painter, laying: &mut Laying, copied: Copied, (x, y, side): (f32, f32, f32)) -> Result<()> {
        if !copied.hides {
            return Ok(());
        }
        let left = copied.until.saturating_duration_since(Instant::now());
        self.vault_dial(painter, laying, key(Bit::Rest(copied.n)), (x, y, side), (left.as_secs_f32() / COPIED as f32, left), self.lit(false))
    }

    /// A ring with so much of it left, that empties in that time by itself.
    pub(super) fn vault_dial(&self, painter: &Painter, laying: &mut Laying, key: Key, (x, y, side): (f32, f32, f32), (share, left): (f32, Duration), tint: Tint) -> Result<()> {
        let part = laying.piece(key, Shape { x, y, w: side, h: side, r: 0.0 }, |_| Ok(()))?;
        if part.new {
            let level = Level::new(painter)?;
            let ring = Ring::new(painter, &level, side, self.px(THICK), tint, Color { A: 40, ..WHITE }.into())?;
            level.put(share)?;
            level.drain_from(share, left)?;
            part.piece.surface.visual().Children()?.InsertAtTop(ring.visual())?;
            part.inside = Inside::Ring { _left: Some(level), _ring: ring };
        }
        Ok(())
    }

    /// The letter of an entry in a circle of its own colour, or the sign of what it is.
    fn vault_circle(&self, dc: &Context, at: Shape, entry: &Item, (pen, glyph): (&Text, &Text)) -> Result<()> {
        let hue = hue("", &entry.name, HUES.len());
        match glyph_of(entry.kind) {
            Some(sign) => self.form_circle(dc, at, (sign, hue), glyph),
            None => self.form_circle(dc, at, (&letter(&entry.name), hue), pen),
        }
    }

    /// The same, as big as it is on the entry's own page.
    pub(in crate::bar::quick::subview::vault) fn vault_face(&self, painter: &Painter, dc: &Context, at: Shape, entry: &Item) -> Result<()> {
        let glyph = if self.flat() { Text::plain_glyphs(painter, self.px(20.0), WHITE)? } else { Text::glyphs(painter, self.px(20.0), WHITE)? };
        // (A new one has no letter yet.)
        if entry.name.is_empty() {
            return self.form_circle(dc, at, (super::fields::sign_of(entry.kind), 1), &glyph);
        }
        self.vault_circle(dc, at, entry, (&self.form_pen(painter, 13.0 / LESS[0])?, &glyph))
    }

    /// Whose it is, small, on its circle: the letter of its manager.
    fn vault_mark(&self, dc: &Context, circle: Shape, vault: u32) -> Result<()> {
        let Some(one) = self.quick.vault.vault(vault) else { return Ok(()) };
        let (letter, side) = (letter(&one.name), self.px(MARK));
        let at = Shape { x: circle.x + circle.w - side + self.px(3.0), y: circle.y + circle.h - side + self.px(2.0), w: side, h: side, r: self.form_round(5.0) };
        fill(dc, at, WHITE)?;
        let pen = self.quick.style.little.tinted(Color { A: 255, R: 24, G: 24, B: 24 });
        let (w, h) = pen.measure(&letter)?;
        pen.draw(dc, &letter, at.x + ((side - w) / 2.0).round(), at.y + ((side - h) / 2.0).round(), f32::MAX)
    }
}
