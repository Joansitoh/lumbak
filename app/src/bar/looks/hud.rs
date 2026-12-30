//! In the menu bar of macOS' look the pill doesn't say that a volume is being turned, for there it has hardly any room: a small card of its
//! own glass does, in the corner under the bar. It has whose volume it is, and a line between two signs, filled as far as it is loud. What is
//! written on it is painted once, as it comes: from a notch to the next only the line moves.
use crate::bar::*;
use lumbak_compose::Rail;
use lumbak_core::pill::Volume;

/// The card, logical px: how big, from its ends to what is on it, how round, and how far to the right it comes from.
const SIZE: (f32, f32) = (290.0, 66.0);
const PAD: f32 = 18.0;
const ROUND: f32 = 24.0;
const FROM: f32 = 24.0;
/// How far down the middles of the name and of the line are; how thick that is, and what its signs take at each end.
const NAME: f32 = 21.0;
const LINE: f32 = 45.0;
const THICK: f32 = 6.0;
const SIGN: f32 = 28.0;
const ICON: f32 = 20.0;
/// From one card to the next.
const NEXT: f32 = 10.0;
/// A speaker at rest, one at its loudest, and one that is off.
const QUIET: &str = "\u{E992}";
const LOUDEST: &str = "\u{E995}";
const MUTED: &str = "\u{E74F}";

pub(in crate::bar) struct Hud {
    page: Surface,
    rail: Rail,
    /// None: it isn't there, nor has been a moment ago.
    glass: Option<Glass>,
    shown: bool,
    /// What is painted: whose it is (nobody's: the PC's), and whether it is muted.
    says: Option<(Option<String>, bool)>,
}

impl Hud {
    pub fn new(painter: &Painter, scale: f32) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let page = Surface::new(painter, px(SIZE.0) as u32, px(SIZE.1) as u32)?;
        let rail = Rail::new(painter, px(SIZE.0) - 2.0 * px(PAD + SIGN), px(THICK), px(THICK) / 2.0, false, [WHITE.into(), Color { A: 56, ..WHITE }.into(), WHITE.into()])?;
        rail.place(px(PAD + SIGN), px(LINE))?;
        page.visual().Children()?.InsertAtTop(rail.visual())?;
        Ok(Hud { page, rail, glass: None, shown: false, says: None })
    }

    /// Gone for a while: its glass isn't kept for the next time.
    pub fn tidy(&mut self) {
        if !self.shown && let Some(glass) = self.glass.take() {
            if let Ok(all) = self.page.visual().Parent().and_then(|holder| holder.Children()) {
                _ = all.Remove(self.page.visual());
            }
            drop(glass);
        }
    }
}

impl Bar {
    /// Where the card is: in the corner, under a notification's or beside the notification center.
    fn hud_at(&self) -> Shape {
        let (foot, off) = (self.ground(), self.above());
        let right = if self.open == Some(Panel::Month) { self.panel_at(Panel::Month).x } else { self.screen.size().0 };
        let top = match self.notice_at() {
            Some(card) if self.noticed() => card.y + card.h + self.px(NEXT),
            _ => foot.y + foot.h + off,
        };
        Shape { x: right - off - self.px(SIZE.0), y: top, w: self.px(SIZE.0), h: self.px(SIZE.1), r: self.corner(self.px(ROUND)) }
    }

    /// The card is where it has to be, if it is there.
    pub(in crate::bar) fn lay_hud(&self) -> Result<()> {
        let hud = self.mac.as_ref().map(|mac| &mac.hud).filter(|hud| hud.shown);
        hud.and_then(|hud| hud.glass.as_ref()).map_or(Ok(()), |glass| glass.go(self.hud_at()))
    }

    /// That is how loud the PC is now, or an app, or nothing is being turned any more. (The control centre has the same line: while it is open
    /// there is no card. Nor over an app that has the whole screen, as the pill of the other looks.)
    pub(in crate::bar) fn hud(&mut self, turned: Option<(Option<&str>, Volume)>, icons: &mut Icons) -> Result<()> {
        let turned = turned.filter(|_| self.open != Some(Panel::Quick) && !self.taken());
        let at = self.hud_at();
        let Some(mut hud) = self.mac.as_mut().map(|mac| &mut mac.hud) else { return Ok(()) };
        let Some((app, v)) = turned else {
            if std::mem::take(&mut hud.shown) {
                tidy_soon();
                return hud.glass.as_ref().map_or(Ok(()), |glass| glass.fade(0.0));
            }
            return Ok(());
        };
        let says = (app.map(String::from), v.muted);
        if hud.says.as_ref() != Some(&says) {
            self.paint_hud(app, v.muted, icons)?;
            // (One whose icon is still being read is painted again when that is told.)
            let waits = app.is_some_and(|app| icons.waits(app, self.px(ICON) as u32, false));
            let Some(mac) = &mut self.mac else { return Ok(()) };
            hud = &mut mac.hud;
            hud.says = Some(says).filter(|_| !waits);
        }
        let was = std::mem::replace(&mut hud.shown, true);
        hud.rail.go(if v.muted { 0.0 } else { f32::from(v.level.min(100)) / 100.0 }, None, was)?;
        if was {
            return Ok(());
        }
        let from = Shape { x: at.x + self.px(FROM), ..at };
        let Some((mac, base)) = self.mac.as_mut().zip(self.base.as_ref()) else { return Ok(()) };
        let glass = match mac.hud.glass.take() {
            Some(glass) => glass,
            None => {
                let glass = base.ground.another_new(&self.screen, from, TINT)?;
                glass.look(&self.screen, self.look)?;
                glass.hold(mac.hud.page.visual())?;
                glass
            }
        };
        glass.fade(1.0)?;
        glass.go(at)?;
        mac.hud.glass = Some(glass);
        Ok(())
    }

    fn paint_hud(&self, app: Option<&str>, muted: bool, icons: &mut Icons) -> Result<()> {
        let Some(hud) = self.mac.as_ref().map(|mac| &mac.hud) else { return Ok(()) };
        let (wide, pad, side) = (self.px(SIZE.0), self.px(PAD), self.px(ICON));
        let name = app.map_or_else(|| crate::say("Sound", "Sonido").to_string(), own_icons::called);
        let icon = app.and_then(|app| icons.get(app, side as u32));
        let (quiet, loudest) = if muted { (MUTED, LOUDEST) } else { (QUIET, LOUDEST) };
        hud.page.paint(|dc| {
            let high = self.face.measure(&name)?.1;
            self.face.draw(dc, &name, pad, (self.px(NAME) - high / 2.0).round(), wide - 2.0 * pad)?;
            let line = self.px(LINE);
            let faint = self.glyph.tinted(Color { A: 170, ..WHITE });
            match icon {
                Some(p) if !muted => {
                    let scale = (side / p.w.max(p.h) as f32).min(1.0);
                    let (w, h) = ((p.w as f32 * scale).round(), (p.h as f32 * scale).round());
                    picture(dc, &p.bgra, (p.w, p.h), (pad + ((side - w) / 2.0).round(), (line - h / 2.0).round()), (w, h))?;
                }
                _ => faint.draw(dc, quiet, pad, (line - faint.measure(quiet)?.1 / 2.0).round(), f32::MAX)?,
            }
            let (w, h) = faint.measure(loudest)?;
            faint.draw(dc, loudest, wide - pad - w, (line - h / 2.0).round(), f32::MAX)
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::mac::{Strip, dress};
    use lumbak_core::settings::{Look, Settings};

    /// The pill goes on with what it said, the card is inside the screen.
    #[test]
    fn a_volume_has_a_card_in_the_corner() -> Result<()> {
        for scale in [1.0, 1.5] {
            let all = Settings { look: Look::Macos, ..Settings::default() };
            let mut t = Seen::with(dress(&all, Strip::Menu), scale)?;
            let song = Face::Media(lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(13), playing: true });
            t.bar.say(&song, &mut t.icons, None)?;
            t.bar.say(&Face::Volume(Volume { level: 40, muted: false }), &mut t.icons, None)?;
            assert!(t.bar.said == Some(song.clone()) && t.bar.mac.as_ref().unwrap().hud.shown);
            let (at, size) = (t.bar.hud_at(), t.bar.screen.size());
            assert!(at.x > size.0 / 2.0 && at.x + at.w <= size.0 && at.y >= t.bar.ground().y + t.bar.ground().h);
            looked_at(&t, &format!("hud-{}", scale * 100.0))?;
            t.bar.say(&Face::Volume(Volume { level: 90, muted: false }), &mut t.icons, None)?;
            t.bar.say(&Face::App(Seen::app(1), Volume { level: 60, muted: false }), &mut t.icons, None)?;
            looked_at(&t, &format!("hud-{}-app", scale * 100.0))?;
            t.bar.say(&Face::Volume(Volume { level: 60, muted: true }), &mut t.icons, None)?;
            looked_at(&t, &format!("hud-{}-muted", scale * 100.0))?;
            t.bar.say(&song, &mut t.icons, None)?;
            t.bar.tidy();
            assert!(t.bar.said == Some(song) && t.bar.mac.as_ref().unwrap().hud.glass.is_none());
        }
        Ok(())
    }
}
