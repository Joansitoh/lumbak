//! The page that makes something new: a password, a phrase of words or a name for an account (`lumbak_core::vault::make`). What came out is
//! on top, with what it is worth, and under it all that can be chosen of how it is made. It is made again with each choice.
use super::page::{PRESS, key, said};
use super::*;
use lumbak_core::vault::make::{self, BETWEEN, DIGITS, LONG, Name, Recipe, SYMBOLS, Strength, What};
use std::cell::Cell;

/// A row that is chosen in; what is chosen among some; and the track of how long it is, and all that answers for it.
const CHOICE: f32 = 36.0;
const AMONG: f32 = 32.0;
const TRACK: f32 = 6.0;
const KNOB: f32 = 16.0;
const SLIDE: f32 = 26.0;
/// How big what is made is written, or as much smaller as it takes to be in its place; and how high that is, in lines of the biggest.
const MADE: [f32; 4] = [17.0, 15.0, 13.0, 11.0];
const LINES: f32 = 3.0;
/// Capitals, digits and symbols, each told from the small letters, which are white; and what something is worth.
const COLOURS: [Color; 4] = [Color { A: 255, R: 255, G: 214, B: 140 }, WHITE, Color { A: 255, R: 142, G: 200, B: 255 }, Color { A: 255, R: 255, G: 164, B: 148 }];
const WORTH: [Color; 4] = [Color { A: 255, R: 255, G: 112, B: 100 }, Color { A: 255, R: 255, G: 200, B: 92 }, Color { A: 255, R: 124, G: 216, B: 148 }, Color { A: 255, R: 124, G: 216, B: 148 }];

thread_local! {
    /// How the last one was made: for every bar, and what is remembered of it all.
    static RECIPE: Cell<Option<Recipe>> = const { Cell::new(None) };
}

pub fn recipe() -> Recipe {
    RECIPE.get().unwrap_or_default()
}

pub(super) fn remember(recipe: Recipe) {
    RECIPE.set(Some(recipe));
}

/// A password or a phrase from now on, and no name: it is for an entry's password.
pub(super) fn only_secrets() {
    let recipe = recipe();
    if recipe.what == What::Name {
        remember(Recipe { what: What::Password, ..recipe });
    }
}

/// How many of something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count {
    Long,
    Digits,
    Symbols,
    Words,
}

/// A choice of how it is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    What(What),
    Name(Name),
    /// One of the four kinds of characters, there or not; and those taken for another.
    Kind(usize),
    Plain,
    Between(usize),
    Capital,
    Number,
    /// One more or one less; and as long as the track says ([`Desk::slides`]).
    More(Count, bool),
    Long,
}

impl Set {
    pub(super) fn called(self) -> Option<&'static str> {
        let say = crate::say::<&'static str>;
        Some(match self {
            Set::More(Count::Long, true) => say("Longer", "Más larga"),
            Set::More(Count::Long, false) => say("Shorter", "Más corta"),
            Set::More(_, true) => say("One more", "Uno más"),
            Set::More(_, false) => say("One less", "Uno menos"),
            _ => return None,
        })
    }

    /// The same recipe with that chosen.
    pub(super) fn on(self, recipe: Recipe) -> Recipe {
        let mut it = recipe;
        match self {
            Set::What(what) => it.what = what,
            Set::Name(name) => it.name = name,
            // (The last one stays: of nothing there is no password.)
            Set::Kind(n) => {
                it.kinds[n] = !it.kinds[n];
                if it.kinds == [false; 4] {
                    return recipe;
                }
            }
            Set::Plain => it.plain = !it.plain,
            Set::Between(n) => it.between = BETWEEN[n],
            Set::Capital => it.capital = !it.capital,
            Set::Number => it.number = !it.number,
            Set::More(count, more) => {
                let of = match count {
                    Count::Long => &mut it.long,
                    Count::Digits => &mut it.digits,
                    Count::Symbols => &mut it.symbols,
                    Count::Words => &mut it.words,
                };
                *of = if more { of.saturating_add(1) } else { of.saturating_sub(1) };
            }
            Set::Long => {}
        }
        it.sound()
    }
}

impl Desk {
    /// A new one, as it was chosen.
    pub(super) fn makes(&mut self) {
        self.n += 1;
        let recipe = recipe();
        let with = match (recipe.what, recipe.name) {
            (What::Name, Name::Plus) => self.address.text(),
            (What::Name, Name::Any) => self.domain.text(),
            _ => "",
        };
        self.made = recipe.make(with, lumbak_platform::cng::random).map(|made| (made, self.n));
        // (What was copied is the one before.)
        self.copied = self.copied.filter(|copied| copied.tag.is_some());
    }

    pub(super) fn sets(&mut self, set: Set) {
        let (was, now) = (recipe(), set.on(recipe()));
        remember(now);
        if now.what != was.what {
            self.room.set(0.0);
        }
        self.form.on = self.slots().first().copied().unwrap_or(Slot::Search);
        if now != was {
            self.makes();
        }
    }

    /// The track of how long it is was taken there.
    pub(in crate::bar) fn slides(&mut self, part: f32) {
        let (was, wide) = (recipe(), f32::from(LONG.1 - LONG.0));
        let now = Recipe { long: LONG.0 + (part.clamp(0.0, 1.0) * wide).round() as u8, ..was }.sound();
        if now != was {
            remember(now);
            self.makes();
        }
    }

    /// The page is up, and what is made is of the user's own address, or domain.
    pub(super) fn makes_of(&self) -> Option<Slot> {
        match (recipe().what, recipe().name) {
            (What::Name, Name::Plus) => Some(Slot::Address),
            (What::Name, Name::Any) => Some(Slot::Domain),
            _ => None,
        }
    }
}

impl Bar {
    /// What is made, what it is worth, another one and what copies it; and how it is made.
    pub(super) fn vault_make(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let it = recipe();
        let kinds = [(say("Password", "Contraseña"), What::Password), (say("Passphrase", "Frase"), What::Phrase), (say("Username", "Usuario"), What::Name)];
        // (For the password of an entry that is being written, a name is of no use.)
        let writes = desk.edit.is_some();
        let kinds = kinds.map(|(name, what)| (name, Act::Set(Set::What(what)), it.what == what));
        let mut y = self.vault_among(painter, laying, 1, (x, px(IN), w), if writes { &kinds[..2] } else { &kinds })? + px(12.0);

        // (Its place is as high for one letter as for all there may be: the keys under it don't go from under the pointer.)
        let (mut pen, made) = (self.form_pen(painter, MADE[0])?, desk.made.as_ref());
        let mut room = (pen.measure("0")?.1 * LINES).round().max(desk.room.get());
        let (mut letters, mut high) = (Vec::new(), 0.0);
        for size in MADE.into_iter().filter(|_| made.is_some()) {
            pen = self.form_pen(painter, size)?;
            (letters, high) = made.map_or(Ok((Vec::new(), 0.0)), |(made, _)| spread(&pen, made.text(), w, it.what == What::Phrase))?;
            if high <= room {
                break;
            }
        }
        room = room.max(high);
        desk.room.set(room);
        if let Some((_, n)) = made {
            let (inks, top) = (COLOURS.map(|ink| pen.tinted(ink)), ((room - high) / 2.0).round());
            laying.piece(key(Bit::Made(*n)), Shape { x, y, w, h: room, r: 0.0 }, |dc| {
                letters.iter().map(|(c, x, y)| (c, x, y + top)).try_for_each(|(c, x, y)| {
                    let kind = match c { 'A'..='Z' => make::CAPITALS, '0'..='9' => DIGITS, c if c.is_alphabetic() || *c == ' ' => 1, _ => SYMBOLS };
                    inks[kind].draw(dc, c.encode_utf8(&mut [0; 4]), *x, y, f32::MAX)
                })
            })?;
        } else {
            let text = match desk.makes_of() {
                Some(Slot::Address) => say("Write your address, and each site gets one of its own that still reaches you.", "Escribe tu dirección, y cada sitio tendrá una propia que te sigue llegando."),
                Some(_) => say("Write a domain of yours that takes the mail of any name.", "Escribe un dominio tuyo que reciba el correo de cualquier nombre."),
                None => say("Windows gives nothing random now. Try again.", "Windows no da nada al azar ahora. Prueba otra vez."),
            };
            self.form_says(laying, said(text), (x, y, w), text, &self.dim)?;
        }
        y += room + px(10.0);
        if let Some(bits) = it.bits().filter(|_| made.is_some()) {
            y = self.vault_worth(laying, (x, y, w), make::strength(bits))? + px(12.0);
        }
        let half = ((w - px(GAP)) / 2.0).round();
        let copied = desk.copied.filter(|copied| copied.tag.is_none());
        let words = [say("Another one", "Otra"), if writes { say("Use it", "Usarla") } else if copied.is_some() { say("Copied", "Copiada") } else { say("Copy", "Copiar") }];
        let there = made.is_some();
        self.form_button(painter, laying, key(Bit::Button(words[0].into(), false)), (x, y, half), (words[0], false), there.then_some(Spot::Vault(Act::Another)))?;
        let (left, lit) = (x + half + px(GAP), copied.is_none() && there);
        let end = self.form_button(painter, laying, key(Bit::Button(words[1].into(), lit)), (left, y, half), (words[1], lit), there.then_some(Spot::Vault(Act::CopyMade)))?;
        if let Some(copied) = copied {
            let side = px(18.0);
            self.vault_rest(painter, laying, copied, (left + half - side - px(12.0), y + ((end - y - side) / 2.0).round(), side))?;
        }
        let from = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, end + px(IN)))?;

        let y = from + px(8.0);
        let y = match it.what {
            What::Password => self.vault_makes_password(painter, laying, y, it)?,
            What::Phrase => self.vault_makes_phrase(painter, laying, y, it)?,
            What::Name => self.vault_makes_name(painter, laying, y, it)?,
        };
        Ok(self.form_card(painter, laying, key(Bit::Card(1)), (from, y + px(8.0)))? - px(GAP))
    }

    fn vault_makes_password(&self, painter: &Painter, laying: &mut Laying, y: f32, it: Recipe) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let mut y = self.vault_count(laying, y, say("Characters", "Caracteres"), (Count::Long, it.long))?;
        // How long, all along the line.
        let (part, spot) = (f32::from(it.long - LONG.0) / f32::from(LONG.1 - LONG.0), Spot::Vault(Act::Set(Set::Long)));
        let (at, track) = (Shape { x, y, w, h: px(SLIDE), r: 0.0 }, Shape { x: 0.0, y: ((px(SLIDE) - px(TRACK)) / 2.0).round(), w, h: px(TRACK), r: self.form_round(TRACK / 2.0) });
        laying.spots.push((at, spot));
        let knob = Shape { x: ((px(SLIDE) - px(KNOB)) / 2.0 + (w - px(SLIDE)) * part).round(), y: ((px(SLIDE) - px(KNOB)) / 2.0).round(), w: px(KNOB), h: px(KNOB), r: self.form_round(KNOB / 2.0) };
        let filled = Shape { w: knob.x + px(KNOB) / 2.0, ..track };
        let piece = laying.piece(key(Bit::Track), at, |dc| fill(dc, track, Color { A: 36, ..WHITE }))?;
        match &piece.inside {
            // (Held, it goes with the pointer.)
            Inside::Switch(lit, one, _) if self.holds(spot) => lit.put(filled).and_then(|()| one.put(knob))?,
            Inside::Switch(lit, one, _) => lit.go(filled).and_then(|()| one.go(knob))?,
            _ => {
                let (lit, one) = (Plate::new(painter, filled, self.lit(false))?, Plate::new(painter, knob, WHITE)?);
                edge_knob(&one, self.screen.scale)?;
                let over = piece.piece.surface.visual().Children()?;
                over.InsertAtTop(lit.visual())?;
                over.InsertAtTop(one.visual())?;
                piece.inside = Inside::Switch(lit, one, true);
            }
        }
        y += px(SLIDE) + px(8.0);
        let (wide, names) = (((w - 3.0 * px(6.0)) / 4.0).floor(), ["A–Z", "a–z", "0–9", "!@#$"]);
        for (n, name) in names.into_iter().enumerate() {
            let on = it.kinds[n];
            let at = Shape { x: x + (wide + px(6.0)) * n as f32, y, w: wide, h: px(AMONG), r: self.form_round(12.0) };
            laying.spots.push((at, Spot::Vault(Act::Set(Set::Kind(n)))));
            laying.piece(key(Bit::Press(Act::Set(Set::Kind(n)), on)), at, |dc| {
                let own = Shape { x: 0.0, y: 0.0, ..at };
                fill(dc, own, Color { A: if on { 52 } else { 12 }, ..WHITE })?;
                let pen = if on { self.face.tinted(COLOURS[n]) } else { self.dim.clone() };
                let (tw, th) = pen.measure(name)?;
                pen.draw(dc, name, ((at.w - tw) / 2.0).round(), ((at.h - th) / 2.0).round(), at.w)
            })?;
        }
        y += px(AMONG) + px(6.0);
        if it.kinds[DIGITS] {
            y = self.vault_count(laying, y, say("Digits, at least", "Números, al menos"), (Count::Digits, it.digits))?;
        }
        if it.kinds[SYMBOLS] {
            y = self.vault_count(laying, y, say("Symbols, at least", "Símbolos, al menos"), (Count::Symbols, it.symbols))?;
        }
        self.vault_turns(painter, laying, y, say("Leave out 0 O 1 l I", "Sin 0 O 1 l I"), Set::Plain, it.plain)
    }

    fn vault_makes_phrase(&self, painter: &Painter, laying: &mut Laying, y: f32, it: Recipe) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let y = self.vault_count(laying, y, say("Words", "Palabras"), (Count::Words, it.words))? + px(4.0);
        let names = ["-", ".", "_", ",", say("Space", "Espacio")];
        let all: Vec<(&str, Act, bool)> = names.into_iter().enumerate().map(|(n, name)| (name, Act::Set(Set::Between(n)), it.between == BETWEEN[n])).collect();
        let y = self.vault_among(painter, laying, 3, (x, y, w), &all)? + px(6.0);
        let y = self.vault_turns(painter, laying, y, say("Capitals", "Mayúsculas"), Set::Capital, it.capital)?;
        self.vault_turns(painter, laying, y, say("A digit in it", "Con un número"), Set::Number, it.number)
    }

    fn vault_makes_name(&self, painter: &Painter, laying: &mut Laying, y: f32, it: Recipe) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let all = [(say("A word", "Palabra"), Name::Word), (say("Your e-mail", "Tu correo"), Name::Plus), (say("Your domain", "Tu dominio"), Name::Any)];
        let y = self.vault_among(painter, laying, 2, (x, y + px(4.0), w), &all.map(|(name, of)| (name, Act::Set(Set::Name(of)), it.name == of)))? + px(8.0);
        if let Some(slot) = self.quick.vault.makes_of() {
            return Ok(self.vault_line(painter, laying, (x, y + px(2.0), w), slot)? + px(8.0));
        }
        let y = self.vault_turns(painter, laying, y, say("Capitals", "Mayúsculas"), Set::Capital, it.capital)?;
        self.vault_turns(painter, laying, y, say("Digits after it", "Con números detrás"), Set::Number, it.number)
    }

    /// What it is worth to whoever would guess it: four marks, as many lit as it is strong, and in words.
    fn vault_worth(&self, laying: &mut Laying, (x, y, w): (f32, f32, f32), is: Strength) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let text = match is {
            Strength::Weak => say("Weak: make it longer", "Débil: hazla más larga"),
            Strength::Fair => say("Fair: longer is better", "Pasable: mejor más larga"),
            Strength::Strong => say("Strong", "Fuerte"),
            Strength::Great => say("Very strong", "Muy fuerte"),
        };
        let (px, h) = (|v: f32| self.px(v), self.dim.measure(text)?.1);
        laying.piece(key(Bit::Worth(is)), Shape { x, y, w, h, r: 0.0 }, |dc| {
            let (wide, high) = (px(22.0), px(4.0));
            for n in 0..4 {
                let lit = n <= is as usize;
                fill(dc, Shape { x: (wide + px(4.0)) * n as f32, y: ((h - high) / 2.0).round(), w: wide, h: high, r: self.form_round(2.0) }, if lit { WORTH[is as usize] } else { Color { A: 40, ..WHITE } })?;
            }
            let left = (wide + px(4.0)) * 4.0 + px(6.0);
            self.dim.draw(dc, text, left, 0.0, w - left)
        })?;
        Ok(y + h)
    }

    /// How many of something, with what makes it one more or one less, each in its place whatever the number: they are pressed many times.
    fn vault_count(&self, laying: &mut Laying, y: f32, label: &'static str, (count, many): (Count, u8)) -> Result<f32> {
        let (px, (x, w), high) = (|v: f32| self.px(v), self.form_inside(), self.px(CHOICE));
        let (wide, end) = (px(36.0), x + w - px(PRESS - 8.0));
        let lh = self.face.measure(label)?.1;
        self.form_says(laying, said(label), (x, y + ((high - lh) / 2.0).round(), end - px(PRESS) - wide - x), label, &self.face)?;
        self.vault_press(laying, (end, y, high), Act::Set(Set::More(count, true)), PLUS, false)?;
        self.vault_press(laying, (end - px(PRESS) - wide, y, high), Act::Set(Set::More(count, false)), "\u{E738}", false)?;
        let text = many.to_string();
        let (nw, nh) = self.face.measure(&text)?;
        laying.piece(key(Bit::Many(count, many)), Shape { x: end - wide, y: y + ((high - nh) / 2.0).round(), w: wide, h: nh, r: 0.0 }, |dc| self.face.draw(dc, &text, ((wide - nw) / 2.0).round(), 0.0, f32::MAX))?;
        Ok(y + high)
    }

    /// Something that is so or not.
    fn vault_turns(&self, painter: &Painter, laying: &mut Laying, y: f32, label: &'static str, set: Set, on: bool) -> Result<f32> {
        let ((x, w), high) = (self.form_inside(), self.px(CHOICE));
        let lh = self.face.measure(label)?.1;
        self.form_says(laying, said(label), (x, y + ((high - lh) / 2.0).round(), w - self.px(SWITCH.0 + 8.0)), label, &self.face)?;
        self.form_switch(painter, laying, (key(Bit::Turn(set)), Spot::Vault(Act::Set(set))), (x + w - self.px(SWITCH.0), y, high), on)?;
        Ok(y + high)
    }

    /// One of some, side by side, and what glides behind the one that is. `n`: which of these there are.
    pub(super) fn vault_among(&self, painter: &Painter, laying: &mut Laying, n: u8, (x, y, w): (f32, f32, f32), all: &[(&str, Act, bool)]) -> Result<f32> {
        let (high, wide) = (self.px(AMONG), (w / all.len() as f32).floor());
        let place = |n: usize| Shape { x: wide * n as f32, y: 0.0, w: wide, h: high, r: self.form_round(12.0) };
        let chosen = place(all.iter().position(|one| one.2).unwrap_or(0));
        let part = laying.piece(key(Bit::Among(n)), Shape { x, y, w, h: high, r: 0.0 }, |dc| fill(dc, Shape { x: 0.0, y: 0.0, w, h: high, r: self.form_round(12.0) }, RAISED))?;
        if let Inside::Dots(plate) = &part.inside {
            plate.go(chosen)?;
        } else {
            let plate = Plate::new(painter, chosen, Color { A: 46, ..WHITE })?;
            part.piece.surface.visual().Children()?.InsertAtTop(plate.visual())?;
            part.inside = Inside::Dots(plate);
        }
        let pen = self.dim.tinted(WHITE);
        for (at, (name, act, _)) in all.iter().enumerate() {
            let shape = Shape { x: x + wide * at as f32, y, ..place(0) };
            laying.spots.push((shape, Spot::Vault(*act)));
            laying.piece(key(Bit::One(n, at)), shape, |dc| {
                let (tw, th) = pen.measure(name)?;
                pen.draw(dc, name, ((wide - tw.min(wide)) / 2.0).round(), ((high - th) / 2.0).round(), wide)
            })?;
        }
        Ok(y + high)
    }
}

/// Letters, and where each goes.
type Spread = Vec<(char, f32, f32)>;

/// Where each letter goes, in lines of `w`, and how high they are together. `words`: a word isn't parted, if it fits in a line.
// ponytail: a letter at a time, some microseconds each, for each has its colour. What is made has 200 at the most.
fn spread(pen: &Text, text: &str, w: f32, words: bool) -> Result<(Spread, f32)> {
    let (one, space) = (pen.measure("0")?.1, pen.measure("n")?.0 / 2.0);
    let mut letters = Vec::with_capacity(text.len());
    let (mut x, mut y) = (0.0, 0.0);
    for word in text.split_inclusive(|c: char| words && BETWEEN.contains(&c)) {
        let sizes = word.chars().map(|c| Ok((c, if c == ' ' { space } else { pen.measure(c.encode_utf8(&mut [0; 4]))?.0 }))).collect::<Result<Vec<_>>>()?;
        let long: f32 = sizes.iter().map(|size| size.1).sum();
        if words && x > 0.0 && x + long > w {
            (x, y) = (0.0, y + one);
        }
        for (c, wide) in sizes {
            if x > 0.0 && x + wide > w {
                (x, y) = (0.0, y + one);
            }
            letters.push((c, x, y));
            x += wide;
        }
    }
    Ok((letters, y + one))
}
