//! What the pill says while a volume is being turned: whose it is (the PC's sign, or the icon of the app), a line filled as far
//! as it is loud, and the number. The sign is the face's; the line and the number are the pill's own, one for both, so that
//! from a notch to the next the line runs to its new place and nothing is painted. In a pill that stands the line does too.
use super::*;
use lumbak_compose::{Digits, Pin, Rail};
use lumbak_core::pill::Volume;

/// The line, how thick it is, and from one thing to the next.
const LINE: f32 = 130.0;
const THICK: f32 = 6.0;
const GAP: f32 = 12.0;
/// From the pill's ends to what is on it, and how big an app's icon is.
const PAD: f32 = 16.0;
const ICON: f32 = 24.0;
/// The same in a pill that stands.
const TALL: f32 = 76.0;
const NEXT: f32 = 9.0;
const HEAD: f32 = 13.0;
/// An app that is muted has this in the number's place.
const MUTED: &str = "\u{E74F}";

pub(super) struct Loud {
    /// It holds the line and the number.
    pin: Pin,
    size: (f32, f32),
    rail: Rail,
    figures: Digits,
    shown: bool,
    /// The number is there (an app that is muted has none).
    told: bool,
    /// The sign that is painted.
    sign: String,
}

impl Loud {
    /// In a pill `high` px across.
    pub(super) fn new(painter: &Painter, face: &Text, scale: f32, high: f32, edge: Edge, tint: Tint) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let (wide, tall) = face.measure("100%")?;
        let long = px(if edge.stands() { TALL } else { LINE });
        let size = if edge.stands() { (high, tall + px(NEXT) + long) } else { (long + px(GAP) + wide.ceil(), high) };
        let rail = Rail::new(painter, long, px(THICK), px(THICK) / 2.0, false, [tint, Color { A: 46, ..WHITE }.into(), tint])?;
        let figures = Digits::new(painter, face, "0123456789%", 4)?;
        if edge.stands() {
            // (The number is over it, where the line grows to.)
            rail.stand((high / 2.0).round(), size.1)?;
        } else {
            rail.place(0.0, (high / 2.0).round())?;
            figures.place(long + px(GAP), (high - tall) / 2.0)?;
        }
        let pin = Pin::new(painter, size)?;
        pin.visual().SetOpacity(0.0)?;
        pin.visual().Children()?.InsertAtTop(rail.visual())?;
        pin.visual().Children()?.InsertAtTop(figures.visual())?;
        Ok(Loud { pin, size, rail, figures, shown: false, told: true, sign: String::new() })
    }

    pub(super) fn on(&self, pill: &Glass, high: f32) -> Result<()> {
        self.pin.on(pill, ((high + pill.edge.pair(self.size).1) / 2.0).round())
    }
}

impl Bar {
    /// The face: whose volume it is, with room for the rest. `new`: it is another's than the last. (An app without an icon has
    /// the PC's sign.)
    pub(super) fn say_loud(&mut self, app: Option<&str>, v: Volume, icons: &mut Icons, new: bool) -> Result<()> {
        let icon = app.and_then(|app| icons.get(app, self.px(ICON) as u32));
        let glyph = status::sound_glyph(&status::Sound { volume: if v.muted { 0.0 } else { v.level as f32 / 100.0 }, muted: v.muted }).to_string();
        // (An app's is told apart from the PC's by its icon, and as muted by what is in the number's place.)
        let sign = if icon.is_some() { String::new() } else { glyph };
        if sign == self.loud.sign && !new {
            return Ok(());
        }
        let (gw, gh) = if icon.is_some() { (self.px(ICON), self.px(ICON)) } else { self.glyph.measure(&sign)? };
        let (high, size, muted) = (self.px(self.high()), self.loud.size, app.is_some() && v.muted);
        let ((w, h), at, number) = if self.stands() {
            let long = self.px(HEAD) + size.1 + self.px(NEXT) + gh + self.px(HEAD);
            ((high, long), (((high - gw) / 2.0).round(), long - self.px(HEAD) - gh), (0.0, self.px(HEAD), high, size.1 - self.px(NEXT + TALL)))
        } else {
            let wide = self.px(PAD) + gw + self.px(GAP) + size.0 + self.px(PAD);
            let line = self.px(LINE + GAP);
            ((wide, high), (self.px(PAD), ((high - gh) / 2.0).round()), (wide - self.px(PAD) - size.0 + line, 0.0, size.0 - line, high))
        };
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
    pub(super) fn stage_loud(&mut self) -> Result<()> {
        let (v, app) = match &self.said {
            Some(Face::Volume(v)) if !self.unfaced() => (*v, false),
            Some(Face::App(_, v)) if !self.unfaced() => (*v, true),
            _ => return if std::mem::take(&mut self.loud.shown) { leave(self.loud.pin.visual()) } else { Ok(()) },
        };
        let long = self.pair(self.faces[0].size()).0 as f32;
        let x = if self.stands() { self.px(HEAD) - long / 2.0 } else { long / 2.0 - self.px(PAD) - self.loud.size.0 };
        let (loud, level) = (&mut self.loud, if v.muted { 0 } else { v.level.min(100) });
        let was = std::mem::replace(&mut loud.shown, true);
        if was { loud.pin.go(x, self.pill.swing())? } else { loud.pin.put(x)? }
        loud.rail.go(f32::from(level) / 100.0, None, was)?;
        let text = format!("{level}%");
        loud.figures.show(&text)?;
        if self.screen.edge.stands() {
            loud.figures.place((loud.size.0 - loud.figures.wide(&text)) / 2.0, 0.0)?;
        }
        let told = !(app && v.muted);
        if std::mem::replace(&mut loud.told, told) != told {
            loud.figures.fade(if told { 1.0 } else { 0.0 })?;
        }
        if was { Ok(()) } else { arrive(loud.pin.visual()) }
    }
}

#[cfg(test)]
mod tests {
    use super::super::seen::{Seen, looked_at};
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
            assert!(across <= t.bar.px(t.bar.high()) && t.bar.pair(t.bar.loud.size).0 < long);
            let face = t.bar.faces[0].visual().clone();
            t.bar.say(&of(1, 100, false), &mut t.icons, None)?;
            assert!(t.bar.faces[0].visual() == &face && size(&t).0 == long);
            looked_at(&t, &format!("loud-{n}-full"))?;
            // Muted, it is another face as wide, without a number; another app is another face; and the PC's has its sign.
            t.bar.say(&of(1, 100, true), &mut t.icons, None)?;
            assert!(t.bar.faces[0].visual() != &face && !t.bar.loud.told && size(&t).0 == long);
            looked_at(&t, &format!("loud-{n}-muted"))?;
            t.bar.say(&of(2, 30, false), &mut t.icons, None)?;
            assert!(t.bar.loud.told && t.bar.loud.sign.is_empty());
            t.bar.say(&Face::Volume(Volume { level: 30, muted: false }), &mut t.icons, None)?;
            assert!(t.bar.loud.shown && !t.bar.loud.sign.is_empty());
            looked_at(&t, &format!("loud-{n}-pc"))?;
            t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
            assert!(!t.bar.loud.shown);
        }
        Ok(())
    }
}
