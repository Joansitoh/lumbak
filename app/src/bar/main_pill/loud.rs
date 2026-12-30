//! What the pill says while a volume is being turned: whose it is (the PC's sign, or the icon of the app), a line filled as far
//! as it is loud, and the number. The sign is the face's; the line and the number are the pill's own, one for both, so that
//! from a notch to the next the line runs to its new place and nothing is painted. In a pill that stands the line does too.
//!
//! An app that is muted says so in words where the line was, if there is room, with the mute sign in the number's place.
//!
//! The pill is never shorter than it was, and the line takes what room there is; with the pointer on the bar it is no longer
//! either: nothing moves away from under the pointer, which may be turning that very volume over an app.
use crate::bar::*;
use lumbak_compose::{Digits, Pin, Rail};
use lumbak_core::pill::Volume;

/// The line, how thick it is, and from one thing to the next.
const LINE: f32 = 130.0;
const THICK: f32 = 6.0;
const GAP: f32 = 12.0;
/// Shorter than this it says nothing, and there is none.
const LEAST: f32 = 24.0;
/// From the pill's ends to what is on it, and how big an app's icon is.
const PAD: f32 = 16.0;
const ICON: f32 = 24.0;
/// The same in a pill that stands.
const TALL: f32 = 76.0;
const NEXT: f32 = 9.0;
const HEAD: f32 = 13.0;
/// An app that is muted has this in the number's place.
const MUTED: &str = "\u{E74F}";

pub(in crate::bar) struct Loud {
    /// It holds the line and the number.
    pin: Pin,
    /// How big that is without the line, and how long the line is (none: 0).
    rest: (f32, f32),
    line: f32,
    /// The pill is no shorter than this meanwhile.
    held: Option<f32>,
    rail: Rail,
    figures: Digits,
    shown: bool,
    /// The number is there (an app that is muted has none).
    told: bool,
    /// The line is there (that of an app that is muted gives its place to the word).
    lined: bool,
    /// The face says it in words.
    worded: bool,
    /// The sign that is painted.
    sign: String,
}

impl Loud {
    /// In a pill `high` px across.
    pub(in crate::bar) fn new(painter: &Painter, face: &Text, scale: f32, high: f32, edge: Edge, tint: Tint) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let (wide, tall) = face.measure("100%")?;
        let long = px(if edge.stands() { TALL } else { LINE });
        let rest = if edge.stands() { (high, tall.ceil()) } else { (wide.ceil(), high) };
        let rail = Rail::new(painter, long, px(THICK), px(THICK) / 2.0, false, [tint, Color { A: 46, ..WHITE }.into(), tint])?;
        let figures = Digits::new(painter, face, "0123456789%", 4)?;
        // (In one that stands the number is over the line, where that grows to.)
        if !edge.stands() {
            rail.place(0.0, (high / 2.0).round())?;
        }
        let pin = Pin::new(painter, rest)?;
        pin.visual().SetOpacity(0.0)?;
        pin.visual().Children()?.InsertAtTop(rail.visual())?;
        pin.visual().Children()?.InsertAtTop(figures.visual())?;
        Ok(Loud { pin, rest, line: long, held: None, rail, figures, shown: false, told: true, lined: true, worded: false, sign: String::new() })
    }

    /// How long it is along the pill, and how much of that the line takes with what parts it from the number.
    fn long(&self, stands: bool, gap: f32) -> (f32, f32) {
        let line = if self.line > 0.0 { self.line + gap } else { 0.0 };
        (if stands { self.rest.1 } else { self.rest.0 } + line, line)
    }

    pub(in crate::bar) fn on(&self, pill: &Glass, high: f32) -> Result<()> {
        self.pin.on(pill, ((high + pill.edge.pair(self.rest).1) / 2.0).round())
    }
}

impl Bar {
    /// The face: whose volume it is, with room for the rest. `new`: it is another's than the last. (An app without an icon has
    /// the PC's sign.)
    pub(in crate::bar) fn say_loud(&mut self, app: Option<&str>, v: Volume, icons: &mut Icons, new: bool) -> Result<()> {
        let icon = app.and_then(|app| icons.get(app, self.px(ICON) as u32));
        let glyph = status::sound_glyph(&status::Sound { volume: if v.muted { 0.0 } else { v.level as f32 / 100.0 }, muted: v.muted }).to_string();
        // (An app's is told apart from the PC's by its icon, and as muted by what is in the number's place.)
        let sign = if icon.is_some() { String::new() } else { glyph };
        if sign == self.loud.sign && !new {
            return Ok(());
        }
        let (gw, gh) = if icon.is_some() { (self.px(ICON), self.px(ICON)) } else { self.glyph.measure(&sign)? };
        let (stands, high, rest, muted) = (self.stands(), self.px(self.high()), self.loud.rest, app.is_some() && v.muted);
        // What there is but for the line, and what the line has from the number.
        let (short, gap) = if stands { (2.0 * self.px(HEAD) + rest.1 + self.px(NEXT) + gh, self.px(NEXT)) } else { (2.0 * self.px(PAD) + gw + self.px(GAP) + rest.0, self.px(GAP)) };
        if new {
            let was = self.pair(self.faces[1].size()).0 as f32;
            let (room, own) = (was - short - gap, self.px(if stands { TALL } else { LINE }));
            self.loud.line = if self.pointer.is_some() { room } else { room.max(own) };
            if self.loud.line < self.px(LEAST) {
                self.loud.line = 0.0;
            }
            self.loud.held = Some(was);
            self.loud.rail.visual().SetIsVisible(self.loud.line > 0.0)?;
            self.loud.rail.resize(self.loud.line)?;
            let (all, line) = self.loud.long(stands, gap);
            if stands {
                self.loud.rail.stand((high / 2.0).round(), all)?;
            } else {
                self.loud.figures.place(line, ((high - self.face.measure("100%")?.1) / 2.0).round())?;
            }
        }
        // (With no room for a line, what is left is between the sign and the number.)
        let long = (short + self.loud.long(stands, gap).1).max(self.loud.held.unwrap_or(0.0));
        let ((w, h), at, number) = if stands {
            ((high, long), (((high - gw) / 2.0).round(), long - self.px(HEAD) - gh), (0.0, self.px(HEAD), high, rest.1))
        } else {
            ((long, high), (self.px(PAD), ((high - gh) / 2.0).round()), (long - self.px(PAD) - rest.0, 0.0, rest.0, high))
        };
        let word = crate::say("Muted", "Silenciado");
        let (wide, tall) = self.face.measure(word)?;
        self.loud.worded = muted && !stands && wide.ceil() <= self.loud.line;
        self.faces[0].resize(w as u32, h as u32)?;
        self.faces[0].paint(|dc| {
            match icon {
                Some(p) => {
                    let scale = (gw / p.w.max(p.h) as f32).min(1.0);
                    let (w, h) = ((p.w as f32 * scale).round(), (p.h as f32 * scale).round());
                    picture(dc, &p.bgra, (p.w, p.h), (at.0 + ((gw - w) / 2.0).round(), at.1 + ((gh - h) / 2.0).round()), (w, h))?;
                }
                None => self.glyph.draw(dc, &sign, at.0, at.1, f32::MAX)?,
            }
            if self.loud.worded {
                self.face.draw(dc, word, at.0 + gw + gap, ((high - tall) / 2.0).round(), f32::MAX)?;
            }
            if muted {
                let (w, h) = self.glyph.measure(MUTED)?;
                self.glyph.draw(dc, MUTED, (number.0 + (number.2 - w) / 2.0).round(), (number.1 + (number.3 - h) / 2.0).round(), f32::MAX)?;
            }
            Ok(())
        })?;
        self.loud.sign = sign;
        Ok(())
    }

    /// The line and the number come and go with that face, in the pill as it is told to be now, and are as loud as it says.
    pub(in crate::bar) fn stage_loud(&mut self) -> Result<()> {
        let (v, app) = match &self.said {
            Some(Face::Volume(v)) if !self.unfaced() => (*v, false),
            Some(Face::App(_, v)) if !self.unfaced() => (*v, true),
            _ => return if std::mem::take(&mut self.loud.shown) { leave(self.loud.pin.visual()) } else { Ok(()) },
        };
        let long = self.pair(self.faces[0].size()).0 as f32;
        let x = self.lean() + if self.stands() { self.px(HEAD) - long / 2.0 } else { long / 2.0 - self.px(PAD) - self.loud.long(false, self.px(GAP)).0 };
        let (loud, level) = (&mut self.loud, if v.muted { 0 } else { v.level.min(100) });
        let was = std::mem::replace(&mut loud.shown, true);
        if was { loud.pin.go(x, self.pill.swing())? } else { loud.pin.put(x)? }
        loud.rail.go(f32::from(level) / 100.0, None, was)?;
        let text = format!("{level}%");
        loud.figures.show(&text)?;
        if self.screen.edge.stands() {
            loud.figures.place((loud.rest.0 - loud.figures.wide(&text)) / 2.0, 0.0)?;
        }
        let told = !(app && v.muted);
        if std::mem::replace(&mut loud.told, told) != told {
            loud.figures.fade(if told { 1.0 } else { 0.0 })?;
        }
        // (Of a pill that comes with all of this it is a part from the start.)
        if std::mem::replace(&mut loud.lined, !loud.worded) == loud.worded {
            loud.rail.show(loud.lined, was)?;
        }
        if was { Ok(()) } else { arrive(loud.pin.visual()) }
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::settings::{Look, Settings};

    fn of(app: usize, level: u8, muted: bool) -> Face {
        Face::App(Seen::app(app), Volume { level, muted })
    }

    /// On every edge what is on the pill is inside of it, and from a notch to the next nothing is painted nor changes size.
    #[test]
    fn a_notch_only_moves_the_line() -> Result<()> {
        for (n, (look, position, scale)) in [(Look::Islands, Edge::Bottom, 1.0), (Look::Base, Edge::Top, 1.5), (Look::Islands, Edge::Left, 1.25), (Look::Base, Edge::Right, 1.0)].into_iter().enumerate() {
            let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
            t.bar.say(&of(1, 40, false), &mut t.icons, None)?;
            looked_at(&t, &format!("loud-{n}"))?;
            let size = |t: &Seen| t.bar.pair((t.bar.shapes()[1].w, t.bar.shapes()[1].h));
            let (long, across) = size(&t);
            assert!(across <= t.bar.px(t.bar.high()) && t.bar.loud.line > 0.0);
            let face = t.bar.faces[0].visual().clone();
            t.bar.say(&of(1, 100, false), &mut t.icons, None)?;
            assert!(t.bar.faces[0].visual() == &face && size(&t).0 == long);
            looked_at(&t, &format!("loud-{n}-full"))?;
            // Muted, it is another face as wide, without a number; another app is another face; and the PC's has its sign.
            t.bar.say(&of(1, 100, true), &mut t.icons, None)?;
            assert!(t.bar.faces[0].visual() != &face && !t.bar.loud.told && size(&t).0 == long);
            assert!(t.bar.loud.worded != t.bar.stands() && t.bar.loud.lined != t.bar.loud.worded, "in words where there is room");
            looked_at(&t, &format!("loud-{n}-muted"))?;
            t.bar.say(&of(2, 30, false), &mut t.icons, None)?;
            assert!(t.bar.loud.told && t.bar.loud.lined && t.bar.loud.sign.is_empty());
            t.bar.say(&Face::Volume(Volume { level: 30, muted: false }), &mut t.icons, None)?;
            assert!(t.bar.loud.shown && !t.bar.loud.sign.is_empty());
            looked_at(&t, &format!("loud-{n}-pc"))?;
            t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
            assert!(!t.bar.loud.shown);
        }
        Ok(())
    }

    /// With the pointer over an app, or on the pill itself, the pill is as long as it was, whatever it said; and with the pointer
    /// nowhere it is no shorter.
    #[test]
    fn nothing_moves_from_under_the_pointer() -> Result<()> {
        for (n, (look, position, scale)) in [(Look::Islands, Edge::Bottom, 1.0), (Look::Base, Edge::Top, 1.5), (Look::Islands, Edge::Left, 1.25)].into_iter().enumerate() {
            let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
            let song = |title: &str| Face::Media(lumbak_core::pill::Track { title: title.into(), artist: "Nobody".into(), app: Seen::app(1), playing: true });
            for (m, idle) in [Face::Idle(lumbak_core::pill::Greeting::Morning), song("Song"), song("A song whose name is a very long one")].into_iter().enumerate() {
                t.bar.point(None)?;
                t.bar.say(&idle, &mut t.icons, None)?;
                let row = t.bar.shapes();
                for (app, level, muted, on) in [(1, 40, false, 2), (1, 100, false, 2), (2, 7, false, 1), (2, 7, true, 1)] {
                    t.bar.point(Some((row[on].x + row[on].w / 2.0, row[on].y + row[on].h / 2.0)))?;
                    t.bar.say(&of(app, level, muted), &mut t.icons, None)?;
                    // (A standing pill may have only a dot or a cover, and no room for a sign and a number: it is as long as those.)
                    let grows = t.bar.stands() && t.bar.loud.line == 0.0;
                    assert!(t.bar.shapes() == row || grows, "{look:?} {position:?} {idle:?}");
                    if !muted {
                        looked_at(&t, &format!("loud-held-{n}-{m}-{level}"))?;
                    }
                }
                t.bar.say(&idle, &mut t.icons, None)?;
                t.bar.point(None)?;
                t.bar.say(&of(1, 40, false), &mut t.icons, None)?;
                let long = |s: Shape| t.bar.pair((s.w, s.h)).0;
                assert!(long(t.bar.shapes()[1]) >= long(row[1]) && t.bar.loud.line >= t.bar.px(if t.bar.stands() { TALL } else { LINE }));
            }
        }
        Ok(())
    }
}
