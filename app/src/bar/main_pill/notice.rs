//! A notification that has just come, on a card: the pill's own glass grows into it and closes in again when it goes. (In
//! our look Base, whose pills are on one sheet, the card is a glass of its own that comes out of the pill, as the panels do,
//! and the pill goes on saying what it said.) On it: who sends it and how many more wait, what it says, its buttons and the
//! box to answer in, and what puts it away, with a ring around that empties as its time runs out. One that brings a code to
//! sign in with shows that instead, big, and copies it.
//!
//! In the looks of Windows it is what each of them had: a glass of its own in the corner over the bar's end that comes from the
//! side (10), at the top (8.1), or a white balloon over the signs (7 and Vista): `Toast`.
//!
//! Which one shows, and for how long, is `lumbak_core::pill`'s; the pieces are the panel's (`home::Pieces`), and the box is
//! `reply.rs`'. From one notification to the next the card stays, and what is on it goes through what was.
mod ways;

use crate::bar::main_pill::home::{self, Key, Pieces, RAISED, Told};
use crate::bar::main_pill::reply::{self, Answer};
use crate::bar::looks::skin::Kind;
use crate::bar::*;
use lumbak_compose::{Level, Ring, leave_in, stay};
use lumbak_core::pill::Notification;
use lumbak_core::toast::{Extra, Tone};
use std::time::Instant;

/// How wide it is, and from its sides to what is on it.
const WIDE: f32 = 352.0;
const EDGE: f32 = 14.0;
/// The sender's icon and how round it is, and from it to the words.
const SENDER: f32 = 44.0;
const CURVE: f32 = 11.0;
const BESIDE: f32 = 12.0;
/// Who sends it, in small letters. And how much closer than their boxes the lines are, which have air of their own.
const LITTLE: f32 = 11.5;
const CLOSER: f32 = 1.0;
/// What puts it away: the ring around it, how thick that is, and from the words to it.
const CROSS: f32 = 28.0;
const THICK: f32 = 2.0;
const SIGN: f32 = 9.0;
/// On the card of macOS' look, which has no ring: the cross in its corner, seen while the pointer is on the card, and how far in.
const CORNER: (f32, f32) = (20.0, 5.0);
const UNDER_CROSS: Color = Color { A: 255, R: 92, G: 95, B: 106 };
const AWAY: f32 = 10.0;
/// The buttons: from the words to them, how high each is, from one row to the next, and between two.
const UNDER: f32 = 10.0;
const HIGH: f32 = 32.0;
const STEP: f32 = 38.0;
const GAP: f32 = 8.0;
/// The digits of a code: the plate of each (as wide as they fit, up to this), between two, in the middle of them, and how
/// big they are. How long after one the next fills. The sender's icon under them, and from it to the words.
const DIGIT: (f32, f32) = (36.0, 46.0);
const TIGHT: f32 = 5.0;
const HALVES: f32 = 12.0;
const BIG: f32 = 24.0;
const NEXT: u32 = 65;
const SMALL: f32 = 32.0;
const NEAR: f32 = 10.0;
/// Between a card and the line of the pill that says the same: when that line comes, under what has gone there, and when that
/// goes. In ms.
const COMES: u32 = 260;
const GOES: u32 = 370;
/// Past the side of the screen, for its shadow.
const SHADE: f32 = 24.0;
/// Of those that take a call and turn it down. (And of a code that is copied, the first.)
const GOOD: Color = Color { A: 255, R: 24, G: 134, B: 75 };
const BAD: Color = Color { A: 255, R: 205, G: 47, B: 47 };

/// The card of a flat look (docs/WINDOWS10.md, docs/WINDOWS81.md and docs/WINDOWS7.md).
struct Toast {
    kind: Kind,
    wide: f32,
    /// From the sides of the screen to it.
    air: f32,
    /// At the top of the screen, and not over the bar.
    top: bool,
    /// Its title's, and the rest's.
    title: Color,
    ink: Color,
    /// Its tail, if it has one: how high.
    tail: f32,
}

const TOAST10: Toast = Toast { kind: Kind::Side, wide: 364.0, air: 12.0, top: false, title: WHITE, ink: WHITE, tail: 0.0 };
const TOAST81: Toast = Toast { kind: Kind::Note, wide: 390.0, air: 20.0, top: true, title: WHITE, ink: WHITE, tail: 0.0 };
const BALLOON: Toast = Toast { kind: Kind::Name, wide: 320.0, air: 12.0, top: false, title: Color { A: 255, R: 0, G: 0x33, B: 0x99 }, ink: Color { A: 255, R: 0x22, G: 0x22, B: 0x22 }, tail: 18.0 };

/// The tick of a code that has been copied, and from it to the word.
const CHECK: &str = "\u{E73E}";
const SLIT: f32 = 6.0;

fn copy_words() -> (&'static str, &'static str) {
    (crate::say("Copy", "Copiar"), crate::say("Copied", "Copiado"))
}

/// What there is to show.
pub struct Notice<'a> {
    pub note: &'a Notification,
    /// Its app's name.
    pub name: &'a str,
    pub extra: Option<&'a Extra>,
    /// How many wait for it, and when it goes by itself (none: it stays).
    pub more: usize,
    pub until: Option<Instant>,
}

/// What there is to read on the card besides its text: who sends it, its title, how many more wait, and what a Mac's has at the end of the title.
struct Words<'a> {
    name: &'a str,
    title: &'a str,
    more: String,
    end: String,
}

impl<'a> Words<'a> {
    /// (`mac`: as a Mac's.)
    fn of(n: &Notice<'a>, mac: bool) -> Self {
        // (One without a title goes by its sender's name, which isn't said twice.)
        let (name, title) = if n.note.title.trim().is_empty() { ("", n.name) } else { (n.name, &n.note.title[..]) };
        let more = match n.more {
            0 => String::new(),
            many => crate::say(format!("{many} more"), format!("{many} más")),
        };
        // (A Mac's says whose it is by the icon alone; and at the end of the title when it came, or how many wait.)
        let (name, end) = if mac { ("", if more.is_empty() { crate::say("now", "ahora").to_string() } else { more.clone() }) } else { (name, String::new()) };
        let more = if end.is_empty() { more } else { String::new() };
        Words { name, title, more, end }
    }
}

/// The sender's icon.
fn paint_sender(dc: &Context, icon: Option<&Icon>, glyph: &Text, at: Shape, raised: Color) -> Result<()> {
    match icon {
        Some(p) => lumbak_compose::cover(dc, &p.bgra, (p.w, p.h), at),
        // Whoever sent it has no picture anywhere: a bell, as Windows puts its own.
        None => {
            fill(dc, at, raised)?;
            let (w, h) = glyph.measure("\u{EA8F}")?;
            glyph.draw(dc, "\u{EA8F}", ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
        }
    }
}

pub(in crate::bar) struct Card {
    pieces: Pieces,
    /// What a click on it can land on, from its corner.
    spots: home::Spots,
    /// In our look Base, its own glass. (Else it is the pill's.)
    glass: Option<Glass>,
    /// How much of its time is left, and when that was last told to end.
    level: Level,
    ring: Ring,
    /// The small letters, the cross, and the digits of a code.
    small: Text,
    cross: Text,
    big: Text,
    until: Option<Option<Instant>>,
    /// The code it brings and the last one copied from it; and, once it is that one, its digits on their green plates.
    code: Option<String>,
    copied: Option<String>,
    green: Vec<Surface>,
    /// A balloon's tail.
    tail: Option<Surface>,
    /// What is on it: this, with so many more and what it carries; and whether its sender's icon was there.
    said: Option<(Notification, usize, Extra, bool)>,
    /// The cross of macOS' look, in the ring's place, and whether the pointer is on the card, which is when it is seen.
    mark: Option<Surface>,
    over: bool,
}

/// They are the same thing, which is now another way: one takes the place of the other where it is.
fn same(was: &Key, is: &Key) -> bool {
    matches!((was, is), (Key::Note(was, _), Key::Note(is, _)) | (Key::Copy(was, _), Key::Copy(is, _)) if was == is)
}

impl Card {
    pub(in crate::bar) fn answer(&mut self, id: u32) -> Option<&mut Answer> {
        self.pieces.answer(id)
    }

    /// What is there of the notification `was` is of this one now, painted or not.
    pub(in crate::bar) fn renamed(&mut self, was: u32, is: u32) {
        let spots = self.pieces.parts.iter_mut().flat_map(|part| {
            if let Key::Note(id, _) = &mut part.key
                && *id == was
            {
                *id = is;
            }
            if part.key == Key::Cross {
                part.says = is.to_string();
            }
            &mut part.spots
        });
        for (_, spot) in spots.chain(&mut self.spots) {
            match spot {
                Spot::Note(id) | Spot::Dismiss(id) | Spot::Act(id, _) | Spot::Answer(id) | Spot::Send(id) if *id == was => *id = is,
                _ => {}
            }
        }
    }

    /// It is about that one now: how much is left of its time, and which code it brings. False if it said just the same.
    fn is_about(&mut self, n: &Notice, said: (Notification, usize, Extra, bool), code: Option<String>, copied: bool) -> Result<bool> {
        if self.until != Some(n.until) {
            self.until = Some(n.until);
            match n.until {
                Some(at) => self.level.drain(at.saturating_duration_since(Instant::now()))?,
                None => self.level.go(1.0)?,
            }
        }
        if self.said.as_ref() == Some(&said) {
            return Ok(false);
        }
        self.said = Some(said);
        if !copied || code != self.code {
            self.green.drain(..).try_for_each(|green| green.leave())?;
        }
        self.code = code;
        Ok(true)
    }

    /// The digit `n` of the code, in the middle of its plate.
    fn digit(&self, dc: &Context, n: usize, at: Shape) -> Result<()> {
        let what = self.code.as_deref().and_then(|code| code.get(n..n + 1)).unwrap_or_default();
        let (w, h) = self.big.measure(what)?;
        self.big.draw(dc, what, at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), f32::MAX)
    }

    /// The code has been copied: its digits turn green, one after another, over those there are.
    fn turns_green(&mut self, painter: &Painter, digits: &[Shape], body: &home::Part) -> Result<()> {
        for (n, at) in digits.iter().enumerate() {
            let green = Surface::new(painter, at.w as u32, at.h as u32)?;
            green.paint(|dc| {
                let at = Shape { x: 0.0, y: 0.0, ..*at };
                fill(dc, at, GOOD)?;
                self.digit(dc, n, at)
            })?;
            green.place(at.x, at.y)?;
            body.piece.surface.visual().Children()?.InsertAtTop(green.visual())?;
            green.enter_after(NEXT * n as u32, 0.0, 0.0)?;
            self.green.push(green);
        }
        Ok(())
    }
}

impl Bar {
    /// A notification that comes now has a card on this bar. With anything of the bar's open, or a pill in the hand, the pill tells of it as it can,
    /// and over a full-screen app only if the options say so.
    fn notices(&self) -> bool {
        self.has_here(Part::Pill) && self.open.is_none() && self.held_part().is_none() && (!self.taken() || self.chosen.notices_full_screen)
    }

    fn toast(&self) -> Option<&'static Toast> {
        Some(match self.skin()? {
            skin if skin.aero() => &BALLOON,
            skin if skin.look == lumbak_core::settings::Look::Windows81 => &TOAST81,
            _ => &TOAST10,
        })
    }

    /// How wide a card is.
    fn notice_wide(&self) -> f32 {
        self.px(self.toast().map_or(WIDE, |t| t.wide))
    }

    /// Where that one of a flat look is.
    fn toast_at(&self, toast: &Toast, (w, h): (f32, f32)) -> Shape {
        let (air, r) = (self.px(toast.air), self.curve(toast.kind));
        let at = if toast.top {
            let ((long, _), high, edge) = (self.screen.size(), self.px(self.high()), self.screen.edge);
            let (side, over) = (if edge == Edge::Right { high } else { 0.0 }, if edge == Edge::Top { high } else { 0.0 });
            Shape { x: long - side - w, y: over + air, w, h, r }
        } else {
            self.on_foot(self.ten_foot() - self.px(toast.tail).max(air), f32::MAX, (w, h), air)
        };
        Shape { r, ..at }
    }

    /// The same box past the side of the screen it is by: where it comes from and goes to. (A balloon stays where it is.)
    fn past_side(&self, toast: &Toast, at: Shape) -> Shape {
        let (long, _) = self.screen.size();
        match at.x + at.w / 2.0 > long / 2.0 {
            _ if toast.tail > 0.0 => at,
            true => Shape { x: long + self.px(SHADE), ..at },
            false => Shape { x: -at.w - self.px(SHADE), ..at },
        }
    }

    /// The balloon's tail, down to the sign it is about, if the bar is under it.
    fn tail(&self, painter: &Painter, toast: &Toast, at: Shape) -> Result<Option<Surface>> {
        if toast.tail == 0.0 || self.out() || self.screen.edge != Edge::Bottom {
            return Ok(None);
        }
        let side = self.px(toast.tail);
        let tail = Surface::new(painter, side as u32, side as u32 + 1)?;
        // (Its line, and inside what the balloon is of at its foot, over the balloon's own line.)
        tail.paint(|dc| {
            logo(dc, "M0 0H24V24z", (0.0, 0.0), side, Color { A: 255, R: 0x76, G: 0x76, B: 0x76 })?;
            logo(dc, "M1.9 0H22.6V21.2z", (0.0, 0.0), side, Color { A: 255, R: 0xE4, G: 0xE5, B: 0xF0 })
        })?;
        let x = (self.middle(Hit::Notes) - side).clamp(at.x + side, at.x + at.w - 2.0 * side);
        tail.place(x.round(), at.y + at.h - self.px(1.0))?;
        self.screen.over(tail.visual())?;
        tail.enter_after(0, 0.0, 0.0)?;
        Ok(Some(tail))
    }

    /// Have the icon of that sender before anything of it comes: a card that is there would change it under one's eyes.
    pub fn know(&self, sender: &str, icons: &mut Icons) {
        for side in [SENDER, SMALL, FACE.0] {
            icons.get(sender, self.px(side) as u32);
        }
    }

    /// Its card is there.
    pub fn noticed(&self) -> bool {
        self.notice.is_some()
    }

    /// Whether `notified` is told as it has to be: something of the bar's may have opened or closed since.
    pub fn told(&self, notified: bool) -> bool {
        self.noticed() == (notified && self.notices())
    }

    /// The pointer is on the card (or on the bar that came for that), or it is being answered, or its menu is open.
    pub fn on_notice(&self) -> bool {
        self.noticed() && (self.answering() || self.menu_shown() || self.visited() || !self.unmoved() && self.pointer.is_some_and(|(x, y)| self.hit_notice(x, y).is_some()))
    }

    /// The notification whose card is there, if having read it is enough for it to go. (A call stays until it is answered.)
    pub(in crate::bar) fn read_through(&self) -> Option<u32> {
        let (note, ..) = self.notice.as_ref()?.said.as_ref()?;
        (!note.call).then_some(note.id)
    }

    /// The glass of the card, if it isn't the pill's.
    pub(in crate::bar) fn notice_glass(&self) -> Option<&Glass> {
        self.notice.as_ref()?.glass.as_ref()
    }

    /// What was on a card that is on its way out fades: something else comes in its glass.
    pub(in crate::bar) fn fade_parted(&self) -> Result<()> {
        self.gone.iter().filter_map(|gone| gone.downcast_ref::<Card>()).try_for_each(|card| leave(card.pieces.stand.visual()))
    }

    /// The middle of the card, or of the pill: for a trial's pointer.
    pub fn pill_middle(&self) -> (f32, f32) {
        let at = self.notice_at().unwrap_or(self.shapes()[Part::Pill as usize]);
        (at.x + at.w / 2.0, at.y + at.h / 2.0)
    }

    pub(in crate::bar) fn notice_size(&self) -> Option<(f32, f32)> {
        self.notice.as_ref().map(|card| card.pieces.size)
    }

    /// Where the card is.
    pub(in crate::bar) fn notice_at(&self) -> Option<Shape> {
        let size = self.notice_size()?;
        if let Some(toast) = self.toast() {
            return Some(self.toast_at(toast, size));
        }
        let row = self.shapes();
        let pill = row[Part::Pill as usize];
        if !self.apart() {
            return Some(pill);
        }
        if self.away.alone {
            return self.lone(&row);
        }
        let (from, long) = self.run(pill);
        Some(Shape { r: self.corner(self.px(28.0)), ..self.beside(row[2], self.above(), if self.is_menu() { f32::MAX } else { from + long / 2.0 }, size, self.above()) })
    }

    /// Where a card on one bar comes from, and goes back to from `at`: the pill that says it; or, in the corner of macOS' look, the side of
    /// the screen, as it is.
    fn notice_from(&self, at: Option<Shape>) -> Shape {
        if !self.is_menu() {
            return self.shapes()[Part::Pill as usize];
        }
        let foot = self.ground();
        let at = at.unwrap_or(Shape { x: 0.0, y: foot.y + foot.h + self.above(), w: self.notice_wide(), h: self.px(SENDER + 2.0 * EDGE), r: self.corner(self.px(28.0)) });
        Shape { x: self.screen.size().0 + self.px(SHADE), ..at }
    }

    pub(in crate::bar) fn lay_notice(&self) -> Result<()> {
        let glass = self.notice.as_ref().and_then(|card| card.glass.as_ref());
        glass.zip(self.notice_at()).map_or(Ok(()), |(glass, at)| glass.go(at))
    }

    /// What of the card is at that point of the screen.
    pub(in crate::bar) fn hit_notice(&self, x: f32, y: f32) -> Option<Hit> {
        let (card, at) = (self.notice.as_ref()?, self.notice_at()?);
        let (x, y) = (x - at.x, y - at.y);
        home::spot_at(&card.spots, x, y).filter(|_| x >= 0.0 && y >= 0.0 && x < at.w && y < at.h).map(|(spot, _)| Hit::Home(spot))
    }

    /// The pointer is on that: the light goes under it. (Not all over the card, which the ring already tells of.)
    pub(in crate::bar) fn point_notice(&mut self, on: Option<Hit>) -> Result<()> {
        let Some(card) = &mut self.notice else { return Ok(()) };
        let over = matches!(on, Some(Hit::Home(Spot::Note(_) | Spot::Dismiss(_) | Spot::Act(..) | Spot::Answer(_) | Spot::Send(_) | Spot::Copy(_))));
        if let Some(mark) = card.mark.as_ref().filter(|_| card.over != over) {
            card.over = over;
            mark.fade(if over { 1.0 } else { 0.0 })?;
        }
        let spot = match on {
            Some(Hit::Home(spot)) if !matches!(spot, Spot::Note(_)) => Some(spot),
            _ => None,
        };
        card.pieces.point(&card.spots, spot)
    }

    /// The code to copy from that notification's card, if it brings one.
    pub fn code(&self, id: u32) -> Option<String> {
        self.notice.as_ref().filter(|card| card.said.as_ref().is_some_and(|said| said.0.id == id))?.code.clone()
    }

    /// It is in the clipboard: its card says so when it is told again.
    pub fn copied(&mut self, id: u32) {
        let code = self.code(id);
        if let (Some(card), Some(_)) = (&mut self.notice, &code) {
            (card.copied, card.said) = (code, None);
        }
    }

    /// The plates of a code of `many` digits, from the left and from `edge` down, in `room` px.
    fn plates(&self, many: usize, room: f32) -> Vec<Shape> {
        let (edge, gap, middle) = (self.px(EDGE), self.px(TIGHT), self.px(HALVES));
        let halves = if many >= 6 && many.is_multiple_of(2) { middle - gap } else { 0.0 };
        let w = ((room - halves + gap) / many as f32 - gap).floor().min(self.px(DIGIT.0));
        let at = |n: usize| edge + n as f32 * (w + gap) + if n * 2 >= many { halves } else { 0.0 };
        (0..many).map(|n| Shape { x: at(n), y: edge, w, h: self.px(DIGIT.1), r: if self.flat() { 0.0 } else { self.corner(w / 2.0) } }).collect()
    }

    /// How wide what copies a code is: as much as once it has, so that the key doesn't jump.
    fn copy_wide(&self) -> Result<f32> {
        let (copy, done) = copy_words();
        Ok((self.glyph.measure(CHECK)?.0 + self.px(SLIT) + self.face.measure(done)?.0.max(self.face.measure(copy)?.0) + 2.0 * self.px(EDGE)).round())
    }

    /// What copies the code, or says that it has been.
    fn copy_key(&self, told: &mut Told, (id, copied): (u32, bool), at: (f32, f32), key: f32, face: &Text) -> Result<()> {
        let px = |v: f32| self.px(v);
        let round = if self.toast().is_some() { 0.0 } else { self.corner(px(HIGH / 2.0)) };
        let (copy, done) = copy_words();
        told.show(Key::Copy(id, copied), at, (key, px(HIGH)), String::new(), &mut |dc, spots| {
            let at = Shape { x: 0.0, y: 0.0, w: key, h: px(HIGH), r: round };
            let accent = self.accent(false);
            let (ground, ink, says) = if copied { (GOOD, WHITE, done) } else { (accent, accent::ink(accent, accent::WORDS), copy) };
            fill(dc, at, ground)?;
            let (words, sign) = (face.tinted(ink), self.glyph.tinted(ink));
            let ((w, h), (sw, sh)) = (words.measure(says)?, sign.measure(CHECK)?);
            let before = if copied { sw + px(SLIT) } else { 0.0 };
            let x = ((key - w - before) / 2.0).round();
            if copied {
                sign.draw(dc, CHECK, x, ((at.h - sh) / 2.0).round(), f32::MAX)?;
            }
            words.draw(dc, says, x + before, ((at.h - h) / 2.0).round(), f32::MAX)?;
            spots.push((at, Spot::Copy(id)));
            Ok(())
        })
    }

    /// The pill grows into the card of that notification; or, if one is there, what is on it changes; or, with none, it
    /// closes in again. To be told each time anything of it is another.
    pub fn notice(&mut self, painter: &Painter, notice: Option<&Notice>, icons: &mut Icons) -> Result<()> {
        let Some(n) = notice.filter(|_| self.notices()) else { return self.notice_away() };
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        // (Of a call no number is a code.)
        let code = n.note.code.clone().filter(|_| !n.note.call);
        let icon = icons.get(&n.note.sender, px(if code.is_some() { SMALL } else { SENDER }) as u32);
        let said = (n.note.clone(), n.more, n.extra.cloned().unwrap_or_default(), icon.is_some());
        let opening = self.notice.is_none();
        // (The pill says it already: that line becomes the card.)
        let alone = opening && self.out() && self.taken();
        let from = if opening && !alone { self.said_line(n.note.id)? } else { None };
        let mut card = match self.notice.take() {
            Some(card) => card,
            None => self.new_card(painter)?,
        };
        let copied = code.is_some() && code == card.copied;
        if !card.is_about(n, said, code.clone(), copied)? {
            self.notice = Some(card);
            return Ok(());
        }

        let none = Extra::default();
        let (id, extra) = (n.note.id, n.extra.unwrap_or(&none));
        let mac = self.is_menu();
        let (edge, wide, cross) = (px(EDGE), self.notice_wide(), px(if mac { CORNER.0 } else { CROSS }));
        // (What it takes from the words.)
        let aside = if mac { 0.0 } else { cross + px(AWAY) };
        let toast = self.toast();
        let round = |whole: f32| if toast.is_some() { 0.0 } else { self.corner(whole) };
        let (side, beside) = if code.is_some() { (px(SMALL), px(NEAR)) } else { (px(SENDER), px(BESIDE)) };
        let left = edge + side + beside;
        let key = if code.is_some() { self.copy_wide()? } else { 0.0 };
        let room = wide - left - edge - if code.is_some() { key + px(NEAR) } else { aside };
        let Words { name, title, more, end } = Words::of(n, mac && code.is_none());
        let text = n.note.text.trim();
        // (On a white balloon, dark.)
        let ink = toast.map_or(WHITE, |t| t.ink);
        let (face, dim, plain) = (&toast.map_or(self.face.clone(), |t| self.face.tinted(t.title)), &toast.map_or(self.dim.clone(), |t| self.dim.tinted(Color { A: 200, ..t.ink })), self.dim.tinted(ink));
        let (glyph, raised) = (self.glyph.tinted(ink), Color { A: RAISED.A, ..ink });
        let small = &card.small;
        let line = |text: &Text| -> Result<f32> { Ok(text.measure("0")?.1 - px(CLOSER)) };
        let (nh, th) = (if name.is_empty() && more.is_empty() { 0.0 } else { line(small)? }, line(face)?);
        let sh = if text.is_empty() || code.is_some() { 0.0 } else { dim.high(text, room, 2)? };
        // The words are beside the icon, in its middle or as much under it as they need.
        let words = nh + th + sh;
        let block = if code.is_some() { px(DIGIT.1) } else { words.max(side) };
        let foot = edge + block + px(UNDER);
        let top = if code.is_some() { foot + ((px(HIGH) - words) / 2.0).round() } else { edge + ((block - words) / 2.0).round() };
        let rows = reply::Rows { high: px(HIGH), step: px(STEP), gap: px(GAP), round: round(px(HIGH / 2.0)), loose: false };
        // (With a code there is one row, which isn't its own: those are in the panel, as all it says.)
        let many = if code.is_some() { 1 } else { reply::rows(extra) };
        let high = if many == 0 { edge + block + edge } else { foot + px(STEP) * many as f32 - px(STEP - HIGH) + edge };
        let digits = self.plates(code.as_ref().map_or(0, String::len), wide - 2.0 * edge - aside);

        let mut told = Told { stand: &card.pieces.stand, old: std::mem::take(&mut card.pieces.parts), parts: Vec::new() };
        // (A code is a card of another kind, as if it had more rows than any. And rows elsewhere are other rows.)
        let kind = if code.is_some() { usize::MAX } else { many * (foot as usize + 1) };
        told.show(Key::Note(id, kind), (0.0, 0.0), (wide, high), reply::says(extra), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, w: wide, h: high, r: 0.0 }, Spot::Note(id)));
            for (n, at) in digits.iter().enumerate() {
                fill(dc, *at, raised)?;
                card.digit(dc, n, *at)?;
            }
            if code.is_some() {
                return Ok(());
            }
            let parts = reply::parts(id, extra, (left, foot), wide - left - edge, &rows, &plain)?;
            for (at, spot) in &parts {
                let tone = if let Spot::Act(_, n) = spot { extra.buttons.get(*n).map(|b| b.tone) } else { None };
                match tone {
                    Some(Tone::Good) => fill(dc, *at, GOOD)?,
                    Some(Tone::Bad) => fill(dc, *at, BAD)?,
                    _ => {}
                }
            }
            reply::paint(dc, extra, &parts, &plain, raised, None)?;
            spots.extend(parts);
            Ok(())
        })?;
        told.show(Key::Face(n.note.sender.clone()), (edge, if code.is_some() { foot } else { edge }), (side, side), format!("{side} {}", icon.is_some()), &mut |dc, _| {
            paint_sender(dc, icon, &glyph, Shape { x: 0.0, y: 0.0, w: side, h: side, r: round((side * CURVE / SENDER).round()) }, raised)
        })?;
        let (tw, tall) = face.measure(title)?;
        let ends = small.measure(&end)?;
        if !end.is_empty() {
            told.show(Key::Sender(end.clone(), n.more), (wide - edge - ends.0.ceil(), top + nh + ((tall - ends.1) / 2.0).round()), (ends.0.ceil(), ends.1.ceil()), String::new(), &mut |dc, _| small.draw(dc, &end, 0.0, 0.0, f32::MAX))?;
        }
        let room = if end.is_empty() { room } else { room - ends.0.ceil() - px(NEAR) };
        told.show(Key::Named(title.into()), (left, top + nh), (tw.min(room).ceil().max(1.0), tall.ceil()), room.to_string(), &mut |dc, _| face.draw(dc, title, 0.0, 0.0, room))?;
        if sh > 0.0 {
            let one = sh < 1.5 * dim.measure("0")?.1;
            told.show(Key::Said(text.into(), one), (left, top + nh + th), (room, sh.ceil()), String::new(), &mut |dc, _| dim.write(dc, text, (0.0, 0.0), room, 2))?;
        }
        if nh > 0.0 {
            // (However long the name is, how many wait is seen.)
            let dot = if name.is_empty() || more.is_empty() { "" } else { " · " };
            let (rest, tall) = (format!("{dot}{more}"), small.measure("0")?.1);
            let (w, long) = (small.measure(&rest)?.0, small.measure(name)?.0);
            let first = if rest.is_empty() { room } else { long.min(room - w) };
            told.show(Key::Sender(name.into(), n.more), (left, top), (room, tall), String::new(), &mut |dc, _| {
                small.draw(dc, name, 0.0, 0.0, first)?;
                small.draw(dc, &rest, first, 0.0, f32::MAX)
            })?;
        }
        let corner = (px(CORNER.1), px(CORNER.1));
        told.show(Key::Cross, if mac { corner } else { (wide - edge - cross, edge + ((block - cross) / 2.0).round()) }, (cross, cross), id.to_string(), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, w: cross, h: cross, r: round(cross / 2.0) }, Spot::Dismiss(id)));
            if mac {
                return Ok(()); // (what is seen of it is `Card::mark`)
            }
            let what = "\u{E711}";
            let glyph = &card.cross;
            let (w, h) = glyph.measure(what)?;
            glyph.draw(dc, what, ((cross - w) / 2.0).round(), ((cross - h) / 2.0).round(), f32::MAX)
        })?;
        if code.is_some() {
            self.copy_key(&mut told, (id, copied), (wide - edge - key, foot), key, face)?;
        }
        let Told { old, mut parts, .. } = told;
        if let (true, true, Some(body)) = (copied, card.green.is_empty(), parts.iter().find(|p| matches!(p.key, Key::Note(..)))) {
            card.turns_green(painter, &digits, body)?;
        }
        for part in &mut parts {
            // (Windows' own had no ring around it.)
            if part.new && part.key == Key::Cross && toast.is_none() {
                let on = part.piece.surface.visual().Children()?;
                match &card.mark {
                    Some(mark) => on.InsertAtTop(mark.visual())?,
                    None => on.InsertAtTop(card.ring.visual())?,
                }
            }
            // Over the words, once painted, the box to answer in.
            if let (None, Some(reply), Some((at, _))) = (&part.answer, &extra.reply, part.spots.iter().find(|s| matches!(s.1, Spot::Answer(_)))) {
                part.answer = Some(Answer::new(painter, &part.piece.surface, *at, &reply.hint, (&plain, &glyph), scale, None)?);
            }
        }
        card.spots = home::spots_of(&parts);
        card.pieces.relight(&parts, &card.spots, lumbak_compose::Swing::alone())?;
        card.pieces.size = (wide, high);
        self.notice = Some(card);

        if let Some(from) = from {
            return self.grows_from_line(from, parts, high);
        }
        if opening {
            return self.opens_whole(painter, parts, high, alone);
        }
        self.changes(old, parts, high)?;
        self.keep_draft(painter, |there| there == id)
    }

    /// With nothing on it, as big as the pill: it grows from there.
    fn new_card(&self, painter: &Painter) -> Result<Card> {
        let pieces = Pieces::of(painter, self.notice_wide())?;
        let toast = self.toast();
        let glass = match &self.base {
            _ if let (Some(toast), Some(f)) = (toast, &self.flat) => Some(f.dye().glass(&f.ground, &self.screen, self.ground(), toast.kind)?),
            Some(b) => {
                let glass = b.ground.another_new(&self.screen, self.notice_from(None), TINT)?;
                glass.look(&self.screen, self.look)?;
                glass.appear()?;
                Some(glass)
            }
            None => None,
        };
        pieces.stand.on(glass.as_ref().unwrap_or(&self.pill))?;
        let level = Level::new(painter)?;
        let ring = Ring::new(painter, &level, self.px(CROSS), self.px(THICK), Color { A: 225, ..WHITE }.into(), Color { A: 40, ..WHITE }.into())?;
        let ink = toast.map_or(WHITE, |t| t.ink);
        let (small, cross) = (Text::new(painter, self.px(LITTLE), 400, Color { A: 150, ..ink })?, Text::glyphs(painter, self.px(SIGN), ink)?);
        let big = Text::new(painter, self.px(BIG), 600, ink)?;
        pieces.lit_by(Color { A: 22, ..ink })?;
        let mark = if self.is_menu() {
            let side = self.px(CORNER.0);
            let mark = Surface::new(painter, side as u32, side as u32)?;
            mark.paint(|dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 }, UNDER_CROSS)?;
                let (w, h) = cross.measure("\u{E711}")?;
                cross.draw(dc, "\u{E711}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
            })?;
            mark.visual().SetOpacity(0.0)?;
            Some(mark)
        } else {
            None
        };
        Ok(Card { pieces, spots: Vec::new(), glass, level, ring, small, cross, big, until: None, code: None, copied: None, green: Vec::new(), tail: None, said: None, mark, over: false })
    }

    /// The pill says that notification in its line, or is about to: where the picture, the title and the text are there, on a card's
    /// stand (from its left, and up from its foot).
    fn said_line(&self, id: u32) -> Result<Option<[(f32, f32); 3]>> {
        let Some(Face::Notification(n)) = self.said.as_ref().filter(|_| self.is_row()) else { return Ok(None) };
        if n.id != id {
            return Ok(None);
        }
        let (h, side, edge) = (self.px(self.high()), self.px(FACE.0), self.px(FACE.1));
        let left = ((self.px(WIDE) - self.pill_long()) / 2.0).round();
        let up = h - ((h - side) / 2.0).round();
        let (words, (title, text)) = (left + edge + side + self.px(FACE.2), self.line_tops(&n.title, &n.text)?);
        Ok(Some([(left + edge, up), (words, h - title), (words, h - text)]))
    }
}

#[cfg(test)]
mod tests;
