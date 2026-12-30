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
        if card.until != Some(n.until) {
            card.until = Some(n.until);
            match n.until {
                Some(at) => card.level.drain(at.saturating_duration_since(Instant::now()))?,
                None => card.level.go(1.0)?,
            }
        }
        if card.said.as_ref() == Some(&said) {
            self.notice = Some(card);
            return Ok(());
        }
        card.said = Some(said);
        let copied = code.is_some() && code == card.copied;
        if !copied || code != card.code {
            card.green.drain(..).try_for_each(|green| green.leave())?;
        }
        card.code = code.clone();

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
        // What copies a code is as wide as it is once it has: the key doesn't jump.
        let (copy, done) = (crate::say("Copy", "Copiar"), crate::say("Copied", "Copiado"));
        let (check, slit) = ("\u{E73E}", px(6.0));
        let key = match code {
            Some(_) => (self.glyph.measure(check)?.0 + slit + self.face.measure(done)?.0.max(self.face.measure(copy)?.0) + 2.0 * px(EDGE)).round(),
            None => 0.0,
        };
        let room = wide - left - edge - if code.is_some() { key + px(NEAR) } else { aside };
        // (One without a title goes by its sender's name, which isn't said twice.)
        let (name, title) = if n.note.title.trim().is_empty() { ("", n.name) } else { (n.name, &n.note.title[..]) };
        let text = n.note.text.trim();
        let more = match n.more {
            0 => String::new(),
            many => crate::say(format!("{many} more"), format!("{many} más")),
        };
        // (A Mac's says whose it is by the icon alone; and at the end of the title when it came, or how many wait.)
        let (name, end) = if mac && code.is_none() { ("", if more.is_empty() { crate::say("now", "ahora").to_string() } else { more.clone() }) } else { (name, String::new()) };
        let more = if end.is_empty() { more } else { String::new() };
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
        let digit = |dc: &Context, n: usize, at: Shape| -> Result<()> {
            let what = code.as_deref().and_then(|code| code.get(n..n + 1)).unwrap_or_default();
            let (w, h) = card.big.measure(what)?;
            card.big.draw(dc, what, at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), f32::MAX)
        };

        let mut told = Told { stand: &card.pieces.stand, old: std::mem::take(&mut card.pieces.parts), parts: Vec::new() };
        // (A code is a card of another kind, as if it had more rows than any. And rows elsewhere are other rows.)
        let kind = if code.is_some() { usize::MAX } else { many * (foot as usize + 1) };
        told.show(Key::Note(id, kind), (0.0, 0.0), (wide, high), reply::says(extra), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, w: wide, h: high, r: 0.0 }, Spot::Note(id)));
            for (n, at) in digits.iter().enumerate() {
                fill(dc, *at, raised)?;
                digit(dc, n, *at)?;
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
            let at = Shape { x: 0.0, y: 0.0, w: side, h: side, r: round((side * CURVE / SENDER).round()) };
            match icon {
                Some(p) => lumbak_compose::cover(dc, &p.bgra, (p.w, p.h), at),
                // Whoever sent it has no picture anywhere: a bell, as Windows puts its own.
                None => {
                    fill(dc, at, raised)?;
                    let (w, h) = glyph.measure("\u{EA8F}")?;
                    glyph.draw(dc, "\u{EA8F}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
                }
            }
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
            told.show(Key::Copy(id, copied), (wide - edge - key, foot), (key, px(HIGH)), String::new(), &mut |dc, spots| {
                let at = Shape { x: 0.0, y: 0.0, w: key, h: px(HIGH), r: round(px(HIGH / 2.0)) };
                let accent = self.accent(false);
                let (ground, ink, says) = if copied { (GOOD, WHITE, done) } else { (accent, accent::ink(accent, accent::WORDS), copy) };
                fill(dc, at, ground)?;
                let (words, sign) = (face.tinted(ink), self.glyph.tinted(ink));
                let ((w, h), (sw, sh)) = (words.measure(says)?, sign.measure(check)?);
                let before = if copied { sw + slit } else { 0.0 };
                let x = ((key - w - before) / 2.0).round();
                if copied {
                    sign.draw(dc, check, x, ((at.h - sh) / 2.0).round(), f32::MAX)?;
                }
                words.draw(dc, says, x + before, ((at.h - h) / 2.0).round(), f32::MAX)?;
                spots.push((at, Spot::Copy(id)));
                Ok(())
            })?;
        }
        let Told { old, mut parts, .. } = told;
        if let (true, true, Some(body)) = (copied, card.green.is_empty(), parts.iter().find(|p| matches!(p.key, Key::Note(..)))) {
            for (n, at) in digits.iter().enumerate() {
                let green = Surface::new(painter, at.w as u32, at.h as u32)?;
                green.paint(|dc| {
                    let at = Shape { x: 0.0, y: 0.0, ..*at };
                    fill(dc, at, GOOD)?;
                    digit(dc, n, at)
                })?;
                green.place(at.x, at.y)?;
                body.piece.surface.visual().Children()?.InsertAtTop(green.visual())?;
                green.enter_after(NEXT * n as u32, 0.0, 0.0)?;
                card.green.push(green);
            }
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

        let low = px(self.high());
        if let (Some([face, title, text]), Some(card)) = (from, &mut self.notice) {
            // (One that was still on its way into that line gives it up.)
            self.gone.retain(|gone| !gone.is::<Card>());
            card.pieces.stand.tall(low, None)?;
            for part in &parts {
                match part.key {
                    Key::Face(_) => part.piece.put(face.0, face.1)?,
                    Key::Named(_) => part.piece.put(title.0, title.1)?,
                    Key::Said(..) => part.piece.put(text.0, text.1)?,
                    _ => part.piece.put(part.x, high - part.y)?,
                }
            }
            card.pieces.parts = parts;
            stay(card.pieces.stand.visual())?;
            leave_in(self.faces[0].visual(), 40)?;
            self.screen.keep_over();
            self.lay()?;
            let (swing, small) = (self.pill.swing(), px(FACE.0));
            let Some(card) = &self.notice else { return Ok(()) };
            card.pieces.stand.tall(high, Some(swing))?;
            for home::Part { key, piece, x, y, .. } in &card.pieces.parts {
                match key {
                    Key::Face(_) => piece.size(small / piece.surface.size().0 as f32, 1.0, swing).and(piece.go(*x, high - y, swing))?,
                    Key::Named(_) | Key::Said(_, true) => piece.go(*x, high - y, swing)?,
                    // (The line had only some of it.)
                    Key::Said(_, false) => piece.surface.enter_after(0, 0.0, 0.0).and(piece.go(*x, high - y, swing))?,
                    _ => piece.surface.enter_after(150, 0.0, px(10.0))?,
                }
            }
            return self.stage();
        }
        if opening {
            for part in &parts {
                part.piece.put(part.x, high - part.y)?;
            }
            if let Some(card) = &mut self.notice {
                card.pieces.stand.tall(high, None)?;
                card.pieces.parts = parts;
                // (By itself it comes from where it isn't seen: whole.)
                if alone { stay(card.pieces.stand.visual())? } else { arrive(card.pieces.stand.visual())? }
            }
            if alone {
                self.fade_parted()?;
                self.come_alone()?;
            }
            if !self.apart() {
                leave(self.faces[0].visual())?;
            }
            if let Some(toast) = toast {
                self.toast_comes(painter, toast)?;
            }
            self.screen.keep_over();
            self.lay()?;
            return self.stage();
        }
        self.lay()?;
        let Some(card) = &mut self.notice else { return Ok(()) };
        let swing = card.glass.as_ref().unwrap_or(&self.pill).swing();
        card.pieces.stand.tall(high, Some(swing))?;
        let by = px(10.0);
        for part in &parts {
            if part.new {
                part.piece.put(part.x, high - part.y)?;
                // (The same one, which carries something it wasn't known to: in its place.)
                match old.iter().find(|o| same(&o.key, &part.key)) {
                    Some(last) => {
                        last.piece.go(last.x, high - last.y, swing)?;
                        part.piece.surface.cross(&last.piece.surface, 180)?;
                    }
                    None => part.piece.surface.enter_after(150, 0.0, by)?,
                }
            } else {
                part.piece.go(part.x, high - part.y, swing)?;
            }
        }
        for part in old.iter().filter(|o| !parts.iter().any(|p| same(&o.key, &p.key))) {
            part.piece.surface.exit(0.0, -by)?;
        }
        card.pieces.parts = parts;
        old.into_iter().for_each(|part| self.bin(part));
        self.keep_draft(painter, |there| there == id)
    }

    /// The one that has just been made is on its way: `lay` brings it.
    fn toast_comes(&mut self, painter: &Painter, toast: &Toast) -> Result<()> {
        let Some(at) = self.notice_at() else { return Ok(()) };
        let tail = self.tail(painter, toast, at)?;
        let from = self.past_side(toast, at);
        let Some(card) = &mut self.notice else { return Ok(()) };
        card.tail = tail;
        card.glass.as_ref().map_or(Ok(()), |glass| glass.be(from).and_then(|()| glass.appear()))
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

    /// The card closes into the pill, and what that says comes back.
    pub(in crate::bar) fn notice_away(&mut self) -> Result<()> {
        let Some(mut card) = self.notice.take() else { return Ok(()) };
        if self.draft.take().is_some() {
            self.start_caret(true)?;
        }
        if let (Some(toast), Some(glass)) = (self.toast(), &card.glass) {
            glass.go(self.past_side(toast, glass.to()))?;
            glass.fade(0.0)?;
            card.tail.as_ref().map_or(Ok(()), Surface::leave)?;
            self.away.alone = false;
            self.bin(card);
            return self.lay();
        }
        // By itself, it goes back past the edge as it is.
        if std::mem::take(&mut self.away.alone) && self.out() {
            match &card.glass {
                Some(glass) => glass.go(self.past(glass.to()))?,
                None => self.part_alone(card.pieces.size),
            }
            self.bin(card);
            return self.lay();
        }
        // The pill says the same in a line: what is in both goes from one to the other, and only the rest goes away.
        let id = card.said.as_ref().map(|said| said.0.id);
        if let Some([face, title, text]) = id.map_or(Ok(None), |id| self.said_line(id))? {
            self.lay()?;
            let (swing, small) = (self.pill.swing(), self.px(FACE.0));
            card.pieces.stand.tall(self.px(self.high()), Some(swing))?;
            card.pieces.point(&[], None)?;
            for home::Part { key, piece, .. } in &card.pieces.parts {
                match key {
                    Key::Face(_) => piece.size(1.0, small / piece.surface.size().0 as f32, swing).and(piece.go(face.0, face.1, swing))?,
                    Key::Named(_) => piece.go(title.0, title.1, swing)?,
                    Key::Said(_, one) => {
                        piece.go(text.0, text.1, swing)?;
                        piece.surface.fade_after(if *one { GOES } else { 0 }, 0.0)?;
                        continue;
                    }
                    _ => {
                        piece.surface.leave()?;
                        continue;
                    }
                }
                piece.surface.fade_after(GOES, 0.0)?;
            }
            self.faces[0].fade_after(COMES, 1.0)?;
            self.bin(card);
            return self.stage();
        }
        // Or it says something else, and its sender's is the newest icon of the pile there: that goes into it.
        card.pieces.point(&[], None)?;
        let face = card.pieces.parts.iter().find_map(|part| if let Key::Face(sender) = &part.key { Some((part, self.newest_at(sender)?)) } else { None });
        if let (Some((home::Part { piece, .. }, (x, up))), true) = (face, self.is_row()) {
            arrive(self.faces[0].visual())?;
            self.lay()?;
            let (swing, icon) = (self.pill.swing(), self.px(widget::notes::ICON));
            card.pieces.stand.tall(self.px(self.high()), Some(swing))?;
            for part in &card.pieces.parts {
                if !matches!(part.key, Key::Face(_)) {
                    part.piece.surface.leave()?;
                }
            }
            piece.size(1.0, icon / piece.surface.size().0 as f32, swing).and(piece.go(self.px(WIDE) / 2.0 + x, up, swing))?;
            piece.surface.fade_after(GOES, 0.0)?;
            self.stage()?;
            self.newest_after(COMES)?;
            self.bin(card);
            return Ok(());
        }
        leave(card.pieces.stand.visual())?;
        match &card.glass {
            Some(glass) => {
                glass.go(self.notice_from(Some(glass.to())))?;
                glass.fade(0.0)?;
            }
            None => arrive(self.faces[0].visual())?,
        }
        self.bin(card);
        self.lay()?;
        self.stage()
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{SIZE, Seen, looked_at};
    use super::*;
    use lumbak_core::pill::{Greeting, Track};
    use lumbak_core::settings::{Look, Settings};
    use lumbak_core::toast::{Button, Go, Reply};
    use std::time::Duration;

    const LONG: &str = "Somebody has written something long enough to need more than one line of a card, and then some more of it, so that it is seen how it ends when it takes more than two";

    fn seen(look: Look, position: Edge, scale: f32) -> Result<Seen> {
        let mut seen = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
        seen.bar.say(&Face::Media(Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(1), playing: true }), &mut seen.icons, None)?;
        Ok(seen)
    }

    fn note(id: u32, title: &str, text: &str) -> Notification {
        Notification { id, title: title.into(), text: text.into(), sender: Seen::app(id as usize % 4), call: false, code: lumbak_core::code::of(title, text) }
    }

    fn carries(buttons: &[(&str, Tone)], reply: bool) -> Extra {
        let go = || Go::App("made up".into());
        let buttons = buttons.iter().map(|(label, tone)| Button { label: label.to_string(), go: go(), tone: *tone }).collect();
        Extra { buttons, reply: reply.then(|| Reply { input: "box".into(), hint: "Type a reply".into(), go: go() }), ..Extra::default() }
    }

    fn comes(t: &mut Seen, note: &Notification, extra: Option<&Extra>, more: usize) -> Result<()> {
        t.bar.notice(&t.painter, Some(&Notice { note, name: "Made-up mail", extra, more, until: Some(Instant::now() + Duration::from_secs(6)) }), &mut t.icons)
    }

    fn goes(t: &mut Seen) -> Result<()> {
        t.bar.notice(&t.painter, None, &mut t.icons)
    }

    /// In the looks of older Windows it comes as theirs did: whole on the screen on every edge, clear of the bar, what is on it
    /// answers where it is, and nothing is left of it after.
    #[test]
    fn older_windows_have_their_own() -> Result<()> {
        for look in [Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
            for (edge, scale) in Edge::ALL.into_iter().zip([1.0, 1.25, 1.5, 1.0]) {
                let mut t = seen(look, edge, scale)?;
                let shut = t.bar.shapes();
                let carries = carries(&[("Mark as read", Tone::Plain), ("Later", Tone::Plain)], true);
                comes(&mut t, &note(1, "Somebody", LONG), Some(&carries), 0)?;
                let at = t.bar.notice_at().unwrap();
                assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32, "{look:?} {edge:?} {at:?}");
                assert!(t.bar.shapes() == shut, "{look:?} {edge:?}: the bar moved");
                for spot in [Spot::Dismiss(1), Spot::Act(1, 1), Spot::Send(1), Spot::Answer(1), Spot::Note(1)] {
                    let Some(&(s, _)) = t.bar.notice.as_ref().unwrap().spots.iter().find(|s| s.1 == spot) else {
                        assert!(spot == Spot::Note(1), "{look:?} {edge:?} {spot:?}");
                        continue;
                    };
                    assert!(t.bar.beneath(at.x + s.x + 3.0 * scale, at.y + s.y + s.h / 2.0) == Some(Hit::Home(spot)), "{look:?} {edge:?} {spot:?}");
                }
                looked_at(&t, &format!("notice-{look:?}-{edge:?}"))?;
                // Another in its place, and a call, and none.
                comes(&mut t, &note(2, "Somebody else", "Short"), None, 1)?;
                looked_at(&t, &format!("notice-{look:?}-{edge:?}-short"))?;
                goes(&mut t)?;
                assert!(t.bar.notice_at().is_none() && t.bar.shapes() == shut && t.bar.beneath(at.x + at.w / 2.0, at.y + at.h / 2.0) != Some(Hit::Home(Spot::Note(1))), "{look:?} {edge:?}");
            }
        }
        Ok(())
    }

    /// On every edge, in both looks and at any scale it is whole on the screen, its foot stays in the row's line (or it
    /// stands over the bar), what is on it answers where it is, and after it the bar is as it was.
    #[test]
    fn the_pill_grows_into_it_and_back() -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            for (edge, scale) in Edge::ALL.into_iter().zip([1.0, 1.25, 1.5, 1.0]) {
                let mut t = seen(look, edge, scale)?;
                let shut = t.bar.shapes();
                let carries = carries(&[("Mark as read", Tone::Plain), ("Later", Tone::Plain)], true);
                comes(&mut t, &note(1, "Somebody", LONG), Some(&carries), 0)?;
                let at = t.bar.notice_at().unwrap();
                assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32, "{look:?} {edge:?} {at:?}");
                let (over, row) = (t.bar.screen.lay(at), t.bar.screen.lay(shut[Part::Apps as usize]));
                let foot = if look == Look::Islands && !edge.stands() { row.y + row.h } else { row.y - t.bar.above() };
                assert_eq!(over.y + over.h, foot, "{look:?} {edge:?}");
                for spot in [Spot::Dismiss(1), Spot::Act(1, 1), Spot::Send(1), Spot::Answer(1)] {
                    let (s, _) = *t.bar.notice.as_ref().unwrap().spots.iter().find(|s| s.1 == spot).unwrap();
                    assert!(t.bar.beneath(at.x + s.x + 3.0 * scale, at.y + s.y + s.h / 2.0) == Some(Hit::Home(spot)), "{look:?} {edge:?} {spot:?}");
                }
                assert!(t.bar.beneath(at.x + 4.0, at.y + at.h / 2.0) == Some(Hit::Home(Spot::Note(1))));
                assert!(!t.bar.on_notice());
                t.bar.point(Some((at.x + 4.0, at.y + at.h / 2.0)))?;
                assert!(t.bar.on_notice());
                looked_at(&t, &format!("notice-{look:?}-{edge:?}"))?;
                goes(&mut t)?;
                assert!(t.bar.shapes() == shut && !t.bar.on_notice() && t.bar.told(false), "{look:?} {edge:?}");
                assert!(t.bar.beneath(at.x + at.w / 2.0, at.y + at.h / 2.0) != Some(Hit::Home(Spot::Note(1))));
            }
        }
        Ok(())
    }

    /// One of new mail: what can be done to the message is on its card, whole, in every language.
    #[test]
    fn new_mail_has_its_keys_at_hand() -> Result<()> {
        for (language, name, _) in crate::lang::measured() {
            crate::lang::choose(language);
            let labels = crate::feeds::mail::keys();
            let mut t = seen(Look::Islands, Edge::Bottom, 1.5)?;
            let extra = carries(&labels.map(|label| (label, Tone::Plain)), false);
            comes(&mut t, &note(1, "Somebody", "Lunch on Friday? · name@example.com"), Some(&extra), 0)?;
            let (at, spots) = (t.bar.notice_at().unwrap(), &t.bar.notice.as_ref().unwrap().spots);
            for n in 0..3 {
                let (key, _) = spots.iter().find(|s| s.1 == Spot::Act(1, n)).unwrap();
                assert!(key.x + key.w <= at.w && key.y + key.h <= at.h && crate::lang::fits(labels[n], t.bar.dim.measure(labels[n])?.0 + t.bar.px(16.0), key.w), "{name} {n}");
            }
            looked_at(&t, &format!("mail-{name}"))?;
        }
        Ok(())
    }

    /// The next one comes on the same card, as high as it needs; and the pill goes on saying what it said under it.
    #[test]
    fn the_next_takes_the_same_card() -> Result<()> {
        let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
        comes(&mut t, &note(1, "Somebody", LONG), Some(&carries(&[("Mark as read", Tone::Plain)], false)), 1)?;
        let first = t.bar.notice_at().unwrap();
        looked_at(&t, "notice-one-more")?;
        t.bar.say(&Face::Idle(Greeting::Evening), &mut t.icons, None)?;
        comes(&mut t, &note(2, "", "Hello"), None, 0)?;
        let second = t.bar.notice_at().unwrap();
        assert!(second.h < first.h && second.w == first.w && second.y + second.h == first.y + first.h);
        assert!(t.bar.notice.as_ref().unwrap().spots.iter().all(|(_, spot)| matches!(spot, Spot::Note(2) | Spot::Dismiss(2))));
        looked_at(&t, "notice-short")?;
        goes(&mut t)?;
        assert_eq!(t.bar.shapes()[1].w, t.bar.faces[0].size().0 as f32);
        Ok(())
    }

    /// One that comes from who is being answered takes the place of theirs: the box and what is typed in it stay, painted once.
    #[test]
    fn who_goes_on_doesnt_cut_the_answer() -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            let mut t = seen(look, Edge::Bottom, 1.0)?;
            let (extra, sender) = (carries(&[], true), Seen::app(1));
            let one = |id, text: &str| Notification { sender: sender.clone(), ..note(id, "Somebody", text) };
            comes(&mut t, &one(1, "Hello"), Some(&extra), 0)?;
            t.bar.answer(&t.painter, 1)?;
            t.bar.answer_typed(&t.painter, "half of an ans".encode_utf16())?;
            looked_at(&t, &format!("goes-on-{look:?}-before"))?;
            // (A text of two lines puts the box lower: another takes its place, with the same in it.)
            for (id, text, stays) in [(2, "Are you there?", true), (3, LONG, false)] {
                t.bar.answer_goes_on(id);
                comes(&mut t, &one(id, text), Some(&extra), 0)?;
                let card = t.bar.notice.as_mut().unwrap();
                assert!(card.answer(id).is_some() && card.answer(id - 1).is_none());
                assert_eq!(card.pieces.parts.iter().any(|p| p.key == Key::Cross && p.new), false);
                assert_eq!(card.pieces.parts.iter().any(|p| matches!(p.key, Key::Note(..)) && !p.new), stays, "{text}");
                assert!(card.spots.iter().any(|s| s.1 == Spot::Send(id)) && !card.spots.iter().any(|s| s.1 == Spot::Send(id - 1)));
                assert!(t.bar.typing_to() == Some((id, true)));
                looked_at(&t, &format!("goes-on-{look:?}-{id}"))?;
            }
            assert_eq!(t.bar.answer_sent(&t.painter, 3)?.as_deref(), Some("half of an ans"));
        }
        Ok(())
    }

    /// Two that are the same paint nothing, and only the count is painted when another comes to wait.
    #[test]
    fn it_paints_what_changes() -> Result<()> {
        let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
        let (one, extra) = (note(1, "Somebody", "Hello"), carries(&[("Later", Tone::Plain)], false));
        comes(&mut t, &one, Some(&extra), 0)?;
        let body = |t: &Seen| t.bar.notice.as_ref().unwrap().pieces.parts.iter().map(|p| p.new).collect::<Vec<_>>();
        comes(&mut t, &one, Some(&extra), 0)?;
        assert_eq!(body(&t), [true; 6], "it isn't gone through");
        comes(&mut t, &one, Some(&extra), 1)?;
        assert_eq!(body(&t), [false, false, false, false, true, false]);
        Ok(())
    }

    /// Every monitor's bar has its card, if all are to; but while the one of a bar is read the others tell of it in a line, and have it again after.
    #[test]
    fn it_is_read_on_one_monitor() -> Result<()> {
        let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
        let mut screen = Screen::unseen(&t.engine, SIZE.0, SIZE.1, 1.0)?;
        // (Beside it: at the same place it would be a part of the same monitor's.)
        screen.rect = RECT { left: 30_000, right: 30_000 + SIZE.0, ..t.bar.screen.rect };
        let other = Bar::new(&t.engine, &t.painter, &Sound::new(&t.painter)?, screen, t.bar.lift, &t.bar.chosen)?;
        let mut bars = [t.bar, other];
        let (mut mind, now) = (crate::Mind::new(), Instant::now());
        mind.state.note(note(1, "Somebody", "Hello"), now);
        let mut cards = |bars: &mut [Bar; 2]| -> Result<[bool; 2]> {
            mind.state.point(crate::reader(bars).is_some(), now);
            mind.speak(&t.painter, bars, &mut t.icons)?;
            assert!(crate::all_told(bars, true));
            Ok(bars.each_ref().map(Bar::noticed))
        };
        assert_eq!(cards(&mut bars)?, [true, false], "the main one's, to begin with");
        for bar in &mut bars { bar.chosen.notices_on = lumbak_core::settings::ALL.into(); }
        assert_eq!(cards(&mut bars)?, [true, true]);
        for n in [0, 1] {
            bars[n].pointer = Some(bars[n].pill_middle());
            assert!(!crate::all_told(&bars, true));
            assert_eq!(cards(&mut bars)?, [n == 0, n == 1]);
            bars[n].pointer = None;
            assert_eq!(cards(&mut bars)?, [true, true]);
        }
        Ok(())
    }

    /// From the card to the line of the pill that says the same, and back: the picture and the title are never two nor none.
    /// (With LUMBAK_SHOTS, pictures of its way for somebody to look at.)
    #[test]
    fn what_both_have_goes_from_one_to_the_other() -> Result<()> {
        for (look, edge, scale) in [(Look::Islands, Edge::Bottom, 1.0), (Look::Islands, Edge::Top, 1.5), (Look::Islands, Edge::Left, 1.0), (Look::Base, Edge::Bottom, 1.0)] {
            let mut t = seen(look, edge, scale)?;
            let (one, extra) = (note(1, "Somebody", "Something they say"), carries(&[("Open it", Tone::Plain)], false));
            let line = |t: &mut Seen| t.bar.say(&Face::Notification(one.clone()), &mut t.icons, None);
            comes(&mut t, &one, Some(&extra), 0)?;
            assert!(t.bar.said_line(1)?.is_none(), "the pill says something else");
            line(&mut t)?;
            let row = look == Look::Islands && !edge.stands();
            assert_eq!((t.bar.said_line(1)?.is_some(), t.bar.said_line(2)?.is_some()), (row, false), "{look:?} {edge:?}");
            if std::env::var_os("LUMBAK_SHOTS").is_none() || !row {
                goes(&mut t)?;
                assert!(!t.bar.noticed());
                comes(&mut t, &one, Some(&extra), 0)?;
                assert!(t.bar.noticed() && !t.bar.gone.iter().any(|gone| row && gone.is::<Card>()), "{look:?} {edge:?}");
                continue;
            }
            const TIMES: [u64; 8] = [15, 45, 80, 120, 170, 220, 290, 600];
            let keep = |t: &Seen, name: &str| -> Result<()> {
                for (n, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &TIMES)?.iter().enumerate() {
                    shot.keep(&format!("line-{edge:?}-{name}-{n}").to_lowercase())?;
                }
                Ok(())
            };
            keep(&t, "card")?;
            goes(&mut t)?;
            keep(&t, "away")?;
            comes(&mut t, &one, Some(&extra), 0)?;
            keep(&t, "back")?;
        }
        Ok(())
    }

    /// A code to sign in with is shown big and copied from there, on every edge, however many its digits are; once it is
    /// copied its plates are green, and with the next one they aren't.
    #[test]
    fn a_code_is_shown_big_and_copied() -> Result<()> {
        for (look, edge, scale, text, code) in [
            (Look::Islands, Edge::Bottom, 1.0, "482 913 is your made-up code", "482913"),
            (Look::Islands, Edge::Left, 1.25, "Your code is 4829", "4829"),
            (Look::Base, Edge::Top, 1.5, "Your code is 48291300", "48291300"),
            (Look::Base, Edge::Right, 1.0, "Your code is 48291", "48291"),
        ] {
            let mut t = seen(look, edge, scale)?;
            let one = note(1, "A made-up bank with a name that is far longer than there is room for on it", text);
            comes(&mut t, &one, Some(&carries(&[("Mark as read", Tone::Plain)], true)), 2)?;
            assert_eq!(t.bar.code(1).as_deref(), Some(code));
            assert_eq!(t.bar.code(2), None);
            let at = t.bar.notice_at().unwrap();
            let all = t.bar.plates(code.len(), at.w - 2.0 * t.bar.px(EDGE) - t.bar.px(CROSS + AWAY));
            assert!(all.windows(2).all(|two| two[0].x + two[0].w < two[1].x), "{all:?}");
            let last = all[all.len() - 1];
            assert!(last.w >= t.bar.px(BIG) && last.x + last.w <= at.w - t.bar.px(EDGE + CROSS), "{all:?}");
            let spots = &t.bar.notice.as_ref().unwrap().spots;
            assert!(!spots.iter().any(|(_, s)| matches!(s, Spot::Act(..) | Spot::Answer(_))));
            let (key, _) = *spots.iter().find(|s| s.1 == Spot::Copy(1)).unwrap();
            assert!(t.bar.beneath(at.x + key.x + key.w / 2.0, at.y + key.y + key.h / 2.0) == Some(Hit::Home(Spot::Copy(1))));
            looked_at(&t, &format!("code-{}", code.len()))?;

            t.bar.copied(2);
            assert!(t.bar.notice.as_ref().unwrap().copied.is_none(), "another's");
            t.bar.copied(1);
            comes(&mut t, &one, None, 2)?;
            assert_eq!(t.bar.notice.as_ref().unwrap().green.len(), code.len());
            looked_at(&t, &format!("copied-{}", code.len()))?;
            comes(&mut t, &note(2, "Somebody", "Your code is 7777"), None, 0)?;
            assert!(t.bar.notice.as_ref().unwrap().green.is_empty());
            comes(&mut t, &note(3, "Somebody", "Hello"), None, 0)?;
            assert_eq!(t.bar.code(3), None);
            let call = Notification { call: true, ..note(4, "Somebody", "Your code is 7777") };
            comes(&mut t, &call, None, 0)?;
            assert_eq!(t.bar.code(4), None);
        }
        Ok(())
    }

    /// Of a call that says which is which, one is green and the other red; and nothing comes with a panel open.
    #[test]
    fn a_call_has_its_colours() -> Result<()> {
        let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
        let call = Extra { call: true, ..carries(&[("Answer", Tone::Good), ("Decline", Tone::Bad)], false) };
        let note = note(3, "Somebody is calling", "Made-up calls");
        t.bar.notice(&t.painter, Some(&Notice { note: &note, name: "Made-up calls", extra: Some(&call), more: 0, until: None }), &mut t.icons)?;
        let shot = t.seen("notice-call")?;
        let at = t.bar.notice_at().unwrap();
        let of = |n: usize| {
            let (s, _) = *t.bar.notice.as_ref().unwrap().spots.iter().find(|s| s.1 == Spot::Act(3, n)).unwrap();
            shot.at((at.x + s.x + 20.0) as i32, (at.y + s.y + s.h / 2.0) as i32)
        };
        let ([_, g, r, _], [_, no_g, no_r, _]) = (of(0), of(1));
        assert!(g > r + 40 && no_r > no_g + 40, "{:?} {:?}", of(0), of(1));
        t.bar.open(Some(Panel::Quick))?;
        assert!(!t.bar.noticed() && t.bar.told(true));
        Ok(())
    }
}
