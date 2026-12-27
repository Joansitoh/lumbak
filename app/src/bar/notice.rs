//! A notification that has just come, on a card: the pill's own glass grows into it and closes in again when it goes. (In
//! our look Base, whose pills are on one sheet, the card is a glass of its own that comes out of the pill, as the panels do,
//! and the pill goes on saying what it said.) On it: who sends it and how many more wait, what it says, its buttons and the
//! box to answer in, and what puts it away, with a ring around that empties as its time runs out.
//!
//! Which one shows, and for how long, is `lumbak_core::pill`'s; the pieces are the panel's (`home::Pieces`), and the box is
//! `reply.rs`'. From one notification to the next the card stays, and what is on it goes through what was.
use super::home::{self, Key, Pieces, RAISED, Told};
use super::reply::{self, Answer};
use super::*;
use lumbak_compose::{Level, Ring};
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
const AWAY: f32 = 10.0;
/// The buttons: from the words to them, how high each is, from one row to the next, and between two.
const UNDER: f32 = 10.0;
const HIGH: f32 = 32.0;
const STEP: f32 = 38.0;
const GAP: f32 = 8.0;
/// Of those that take a call and turn it down.
const GOOD: Color = Color { A: 255, R: 24, G: 134, B: 75 };
const BAD: Color = Color { A: 255, R: 205, G: 47, B: 47 };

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

pub(super) struct Card {
    pieces: Pieces,
    /// What a click on it can land on, from its corner.
    spots: home::Spots,
    /// In our look Base, its own glass. (Else it is the pill's.)
    glass: Option<Glass>,
    /// How much of its time is left, and when that was last told to end.
    level: Level,
    ring: Ring,
    /// The small letters, and the cross.
    small: Text,
    cross: Text,
    until: Option<Option<Instant>>,
    /// What is on it: this, with so many more and what it carries; and whether its sender's icon was there.
    said: Option<(Notification, usize, Extra, bool)>,
}

impl Card {
    pub(super) fn answer(&mut self, id: u32) -> Option<&mut Answer> {
        self.pieces.answer(id)
    }
}

impl Bar {
    /// A notification that comes now has a card on this bar. With anything of the bar's open the pill tells of it as it can,
    /// and nothing comes over a full-screen app.
    fn notices(&self) -> bool {
        !self.flat() && self.open.is_none() && !self.taken()
    }

    /// Its card is there.
    pub fn noticed(&self) -> bool {
        self.notice.is_some()
    }

    /// Whether `notified` is told as it has to be: something of the bar's may have opened or closed since.
    pub fn told(&self, notified: bool) -> bool {
        self.noticed() == (notified && self.notices())
    }

    /// The pointer is on the card, or it is being answered.
    pub fn on_notice(&self) -> bool {
        self.noticed() && (self.answering() || self.pointer.is_some_and(|(x, y)| self.hit_notice(x, y).is_some()))
    }

    /// The middle of the card, or of the pill: for a trial's pointer.
    pub fn pill_middle(&self) -> (f32, f32) {
        let at = self.notice_at().unwrap_or(self.shapes()[Part::Pill as usize]);
        (at.x + at.w / 2.0, at.y + at.h / 2.0)
    }

    pub(super) fn notice_size(&self) -> Option<(f32, f32)> {
        self.notice.as_ref().map(|card| card.pieces.size)
    }

    /// Where the card is.
    pub(super) fn notice_at(&self) -> Option<Shape> {
        let size = self.notice_size()?;
        let row = self.shapes();
        let pill = row[Part::Pill as usize];
        if !self.apart() {
            return Some(pill);
        }
        let (from, long) = self.run(pill);
        Some(Shape { r: self.corner(self.px(28.0)), ..self.beside(row[2], self.above(), from + long / 2.0, size, self.above()) })
    }

    pub(super) fn lay_notice(&self) -> Result<()> {
        let glass = self.notice.as_ref().and_then(|card| card.glass.as_ref());
        glass.zip(self.notice_at()).map_or(Ok(()), |(glass, at)| glass.go(at))
    }

    /// What of the card is at that point of the screen.
    pub(super) fn hit_notice(&self, x: f32, y: f32) -> Option<Hit> {
        let (card, at) = (self.notice.as_ref()?, self.notice_at()?);
        let (x, y) = (x - at.x, y - at.y);
        home::spot_at(&card.spots, x, y).filter(|_| x >= 0.0 && y >= 0.0 && x < at.w && y < at.h).map(|(spot, _)| Hit::Home(spot))
    }

    /// The pointer is on that: the light goes under it. (Not all over the card, which the ring already tells of.)
    pub(super) fn point_notice(&mut self, on: Option<Hit>) -> Result<()> {
        let Some(card) = &mut self.notice else { return Ok(()) };
        let spot = match on {
            Some(Hit::Home(spot)) if !matches!(spot, Spot::Note(_)) => Some(spot),
            _ => None,
        };
        card.pieces.point(&card.spots, spot)
    }

    /// The pill grows into the card of that notification; or, if one is there, what is on it changes; or, with none, it
    /// closes in again. To be told each time anything of it is another.
    pub fn notice(&mut self, painter: &Painter, notice: Option<&Notice>, icons: &mut Icons) -> Result<()> {
        let Some(n) = notice.filter(|_| self.notices()) else { return self.notice_away() };
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let icon = icons.get(&n.note.sender, px(SENDER) as u32);
        let said = (n.note.clone(), n.more, n.extra.cloned().unwrap_or_default(), icon.is_some());
        let opening = self.notice.is_none();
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

        let none = Extra::default();
        let (id, extra) = (n.note.id, n.extra.unwrap_or(&none));
        let (edge, wide, side, cross) = (px(EDGE), px(WIDE), px(SENDER), px(CROSS));
        let left = edge + side + px(BESIDE);
        let room = wide - left - edge - cross - px(AWAY);
        // (One without a title goes by its sender's name, which isn't said twice.)
        let (name, title) = if n.note.title.trim().is_empty() { ("", n.name) } else { (n.name, &n.note.title[..]) };
        let text = n.note.text.trim();
        let more = match n.more {
            0 => String::new(),
            many => crate::say(format!("{many} more"), format!("{many} más")),
        };
        let (face, dim, plain) = (&self.face, &self.dim, self.dim.tinted(WHITE));
        let small = &card.small;
        let line = |text: &Text| -> Result<f32> { Ok(text.measure("0")?.1 - px(CLOSER)) };
        let (nh, th) = (if name.is_empty() && more.is_empty() { 0.0 } else { line(small)? }, line(face)?);
        let sh = if text.is_empty() { 0.0 } else { dim.high(text, room, 2)? };
        // The words are beside the icon, in its middle or as much under it as they need.
        let words = nh + th + sh;
        let block = words.max(side);
        let top = edge + ((block - words) / 2.0).round();
        let rows = reply::Rows { high: px(HIGH), step: px(STEP), gap: px(GAP), round: self.corner(px(HIGH / 2.0)), loose: false };
        let many = reply::rows(extra);
        let under = edge + block + px(UNDER);
        let high = if many == 0 { edge + block + edge } else { under + px(STEP) * many as f32 - px(STEP - HIGH) + edge };

        let mut told = Told { stand: &card.pieces.stand, old: std::mem::take(&mut card.pieces.parts), parts: Vec::new() };
        told.show(Key::Note(id, many), (0.0, 0.0), (wide, high), format!("{title}\n{text}\n{}\n{}", icon.is_some(), reply::says(extra)), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, w: wide, h: high, r: 0.0 }, Spot::Note(id)));
            let at = Shape { x: edge, y: edge, w: side, h: side, r: self.corner(px(CURVE)) };
            match icon {
                Some(p) => lumbak_compose::cover(dc, &p.bgra, (p.w, p.h), at)?,
                // Whoever sent it has no picture anywhere: a bell, as Windows puts its own.
                None => {
                    fill(dc, at, RAISED)?;
                    let (w, h) = self.glyph.measure("\u{EA8F}")?;
                    self.glyph.draw(dc, "\u{EA8F}", at.x + ((side - w) / 2.0).round(), at.y + ((side - h) / 2.0).round(), f32::MAX)?
                }
            }
            face.draw(dc, title, left, top + nh, room)?;
            if !text.is_empty() {
                dim.write(dc, text, (left, top + nh + th), room, 2)?;
            }
            let parts = reply::parts(id, extra, (left, under), wide - left - edge, &rows, &plain)?;
            for (at, spot) in &parts {
                let tone = if let Spot::Act(_, n) = spot { extra.buttons.get(*n).map(|b| b.tone) } else { None };
                match tone {
                    Some(Tone::Good) => fill(dc, *at, GOOD)?,
                    Some(Tone::Bad) => fill(dc, *at, BAD)?,
                    _ => {}
                }
            }
            reply::paint(dc, extra, &parts, &plain, RAISED, None)?;
            spots.extend(parts);
            Ok(())
        })?;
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
        told.show(Key::Cross, (wide - edge - cross, edge + ((block - cross) / 2.0).round()), (cross, cross), id.to_string(), &mut |dc, spots| {
            let what = "\u{E711}";
            let glyph = &card.cross;
            let (w, h) = glyph.measure(what)?;
            glyph.draw(dc, what, ((cross - w) / 2.0).round(), ((cross - h) / 2.0).round(), f32::MAX)?;
            spots.push((Shape { x: 0.0, y: 0.0, w: cross, h: cross, r: self.corner(cross / 2.0) }, Spot::Dismiss(id)));
            Ok(())
        })?;
        let Told { old, mut parts, .. } = told;
        for part in &mut parts {
            if part.new && part.key == Key::Cross {
                part.piece.surface.visual().Children()?.InsertAtTop(card.ring.visual())?;
            }
            // Over the words, once painted, the box to answer in.
            if let (None, Some(reply), Some((at, _))) = (&part.answer, &extra.reply, part.spots.iter().find(|s| matches!(s.1, Spot::Answer(_)))) {
                part.answer = Some(Answer::new(painter, &part.piece.surface, *at, &reply.hint, (&plain, &self.glyph), scale, None)?);
            }
        }
        card.spots = home::spots_of(&parts);
        card.pieces.relight(&parts, &card.spots)?;
        card.pieces.size = (wide, high);
        self.notice = Some(card);

        if opening {
            for part in &parts {
                part.piece.put(part.x, high - part.y)?;
            }
            if let Some(card) = &mut self.notice {
                card.pieces.stand.tall(high, None)?;
                card.pieces.parts = parts;
                arrive(card.pieces.stand.visual())?;
            }
            if !self.apart() {
                leave(self.faces[0].visual())?;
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
                match old.iter().find(|o| matches!((&o.key, &part.key), (Key::Note(was, _), Key::Note(is, _)) if was == is)) {
                    Some(last) => {
                        last.piece.go(last.x, high - last.y, swing)?;
                        part.piece.surface.cross(&last.piece.surface, 180)?;
                    }
                    None => part.piece.surface.enter_after(60, 0.0, by)?,
                }
            } else {
                part.piece.go(part.x, high - part.y, swing)?;
            }
        }
        card.pieces.parts = parts;
        for part in old {
            if !matches!(part.key, Key::Note(was, _) if was == id) {
                part.piece.surface.exit(0.0, -by)?;
            }
            self.bin(part);
        }
        self.keep_draft(painter, |there| there == id)
    }

    /// With nothing on it, as big as the pill: it grows from there.
    fn new_card(&self, painter: &Painter) -> Result<Card> {
        let pieces = Pieces::of(painter, self.px(WIDE))?;
        let glass = match &self.base {
            Some(b) => {
                let glass = b.ground.another_new(&self.screen, self.shapes()[Part::Pill as usize], TINT)?;
                glass.look(&self.screen, self.look)?;
                glass.appear()?;
                Some(glass)
            }
            None => None,
        };
        pieces.stand.on(glass.as_ref().unwrap_or(&self.pill))?;
        let level = Level::new(painter)?;
        let ring = Ring::new(painter, &level, self.px(CROSS), self.px(THICK), Color { A: 225, ..WHITE }.into(), Color { A: 40, ..WHITE }.into())?;
        let (small, cross) = (Text::new(painter, self.px(LITTLE), 400, Color { A: 150, ..WHITE })?, Text::glyphs(painter, self.px(SIGN), WHITE)?);
        Ok(Card { pieces, spots: Vec::new(), glass, level, ring, small, cross, until: None, said: None })
    }

    /// The card closes into the pill, and what that says comes back.
    pub(super) fn notice_away(&mut self) -> Result<()> {
        let Some(card) = self.notice.take() else { return Ok(()) };
        if self.draft.take().is_some() {
            self.start_caret(true)?;
        }
        leave(card.pieces.stand.visual())?;
        match &card.glass {
            Some(glass) => {
                glass.go(self.shapes()[Part::Pill as usize])?;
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
    use super::super::seen::{SIZE, Seen};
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

    /// A picture for somebody to look at, which no test does: taken only if they are kept, for each keeps the graphics busy a
    /// second and the tests at its side measure what they see.
    fn looked_at(t: &Seen, name: &str) -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_some() { t.seen(name).map(|_| ()) } else { Ok(()) }
    }

    fn note(id: u32, title: &str, text: &str) -> Notification {
        Notification { id, title: title.into(), text: text.into(), sender: Seen::app(id as usize % 4), call: false }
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

    /// Two that are the same paint nothing, and only the count is painted when another comes to wait.
    #[test]
    fn it_paints_what_changes() -> Result<()> {
        let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
        let (one, extra) = (note(1, "Somebody", "Hello"), carries(&[("Later", Tone::Plain)], false));
        comes(&mut t, &one, Some(&extra), 0)?;
        let body = |t: &Seen| t.bar.notice.as_ref().unwrap().pieces.parts.iter().map(|p| p.new).collect::<Vec<_>>();
        comes(&mut t, &one, Some(&extra), 0)?;
        assert_eq!(body(&t), [true; 3], "it isn't gone through");
        comes(&mut t, &one, Some(&extra), 1)?;
        assert_eq!(body(&t), [false, true, false]);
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
