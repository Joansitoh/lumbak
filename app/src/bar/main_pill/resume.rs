//! What the pill says after Windows has started again: whether to open the apps that were open, with their icons and two keys;
//! and while they open, which one and how many are done, with a ring. The ring, and what lights a key under the pointer, are the
//! pill's own and the compositor moves them. In a pill that stands there is no room for words: the icons over a tick and a cross,
//! and the ring over the numbers.
use crate::bar::*;
use lumbak_compose::{Level, Pin, Ring};
use lumbak_core::pill::Resume;

/// From the pill's ends to what is on it, and from one thing to the next.
const PAD: f32 = 12.0;
const GAP: f32 = 10.0;
/// An app's icon, and from one to the next: each lies partly under the one before.
const ICON: f32 = 22.0;
const STEP: f32 = 15.0;
/// The keys: the glass that is left around them, from one to the other, and the air at their words' ends.
const AROUND: f32 = 5.0;
const BETWEEN: f32 = 6.0;
const AIR: f32 = 13.0;
/// In a pill that stands, how high they are.
const TALL: f32 = 30.0;
pub(in crate::bar) const RING: f32 = 18.0;
const THICK: f32 = 2.5;
/// An app's name is cut here.
const LONGEST: f32 = 240.0;
const TICK: &str = "\u{E73E}";
const CROSS: &str = "\u{E711}";
const SHIELD: &str = "\u{EA18}";
/// And of a newer version.
const NEWER: &str = "\u{E896}";

pub(in crate::bar) struct Asked {
    /// It holds the ring; and this one, which stands where the face begins, what lights a key.
    turns: Pin,
    lights: Pin,
    level: Level,
    /// (Kept: one that is dropped takes itself off.)
    _ring: Ring,
    shown: bool,
    /// The code whose time it tells.
    code: Option<u64>,
    light: Plate,
    hot: Option<bool>,
    /// Yes and No, from the face's corner.
    keys: [Shape; 2],
}

impl Asked {
    /// In a pill `high` px across.
    pub(in crate::bar) fn new(painter: &Painter, scale: f32, high: f32) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let level = Level::new(painter)?;
        let ring = Ring::new(painter, &level, px(RING), px(THICK), accent::LIVE, Color { A: 46, ..WHITE }.into())?;
        let (turns, lights) = (Pin::new(painter, (px(RING), px(RING)))?, Pin::new(painter, (high, high))?);
        turns.visual().SetOpacity(0.0)?;
        turns.visual().Children()?.InsertAtTop(ring.visual())?;
        let light = Plate::new(painter, Shape::default(), Color { A: 30, ..WHITE })?.hidden()?;
        lights.visual().Children()?.InsertAtTop(light.visual())?;
        Ok(Asked { turns, lights, level, _ring: ring, shown: false, code: None, light, hot: None, keys: Default::default() })
    }

    /// (`ring`: how big it is.)
    pub(in crate::bar) fn on(&self, pill: &Glass, high: f32, ring: f32) -> Result<()> {
        self.turns.on(pill, ((high + ring) / 2.0).round())?;
        self.lights.on(pill, high)
    }
}

impl Bar {
    pub(in crate::bar) fn say_resume(&mut self, what: &Resume, icons: &mut Icons) -> Result<()> {
        match what {
            Resume::Offer(apps) => {
                let words = [crate::say("Yes", "Sí"), crate::say("No", "No")];
                self.say_offer(apps, "", crate::say("Pick up where you left off?", "¿Seguir donde lo dejaste?"), words, icons)
            }
            Resume::Admin => self.say_offer(&[], SHIELD, crate::program::admin::question(), [crate::program::admin::yes(), crate::program::admin::no()], icons),
            Resume::Update => self.say_offer(&[], NEWER, crate::program::update::question(), [crate::program::update::yes(), crate::program::update::no()], icons),
            Resume::Opening(name, n, of) => self.say_opening(name, *n, *of),
        }
    }

    /// (With no apps, that sign is in their place.)
    fn say_offer(&mut self, apps: &[String], sign: &str, question: &str, words: [&str; 2], icons: &mut Icons) -> Result<()> {
        let (stands, high, side) = (self.stands(), self.px(self.high()), self.px(ICON));
        let middle = |w: f32| ((high - w) / 2.0).round();
        let (step, wide) = (self.px(STEP), side + self.px(STEP) * apps.len().saturating_sub(1) as f32);
        let (pen, words) = if stands { (&self.glyph, [TICK, CROSS]) } else { (&self.face, words) };
        let (qw, qh) = self.face.measure(question)?;
        let after = self.px(PAD) + wide + self.px(GAP);
        let around = self.px(AROUND);
        // (As they lie along the pill; across it they take all of it but the glass around them.)
        let mut at = if stands { after } else { after + qw + self.px(GAP + 4.0) };
        let mut keys = [Shape::default(); 2];
        for (key, word) in keys.iter_mut().zip(words) {
            let long = if stands { self.px(TALL) } else { pen.measure(word)?.0 + 2.0 * self.px(AIR) };
            let ((x, y), (w, h)) = (self.pair((at, around)), self.pair((long, high - 2.0 * around)));
            *key = Shape { x, y, w, h, r: self.corner(w.min(h) / 2.0) };
            at += long + self.px(BETWEEN);
        }
        let (w, h) = self.pair((at - self.px(BETWEEN) + around, high));
        let accent = self.accent(false);
        let (sw, sh) = self.glyph.measure(sign)?;
        let looks = [(accent, accent::ink(accent, accent::WORDS)), (Color { A: 36, ..WHITE }, WHITE)];
        // (Those not here yet are read together, and the face is painted again when they come.)
        apps.iter().for_each(|app| _ = icons.get(app, side as u32));
        let found = apps.iter().map(|app| icons.have.get(&(app.clone(), side as u32, false))?.as_ref());
        self.faces[0].resize(w as u32, h as u32)?;
        self.faces[0].paint(|dc| {
            // The first over the rest.
            for (n, icon) in found.enumerate().rev() {
                let Some(p) = icon else { continue };
                let scale = (side / p.w.max(p.h) as f32).min(1.0);
                let (w, h) = ((p.w as f32 * scale).round(), (p.h as f32 * scale).round());
                let (x, y) = self.pair((self.px(PAD) + step * n as f32, middle(side)));
                picture(dc, &p.bgra, (p.w, p.h), (x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round()), (w, h))?;
            }
            if apps.is_empty() {
                let (x, y) = self.pair((self.px(PAD), middle(side)));
                self.glyph.draw(dc, sign, x + ((side - sw) / 2.0).round(), y + ((side - sh) / 2.0).round(), f32::MAX)?;
            }
            if !stands {
                self.face.draw(dc, question, after, middle(qh), f32::MAX)?;
            }
            for ((key, word), (ground, ink)) in keys.iter().zip(words).zip(looks) {
                let (tw, th) = pen.measure(word)?;
                fill(dc, *key, ground)?;
                pen.tinted(ink).draw(dc, word, key.x + ((key.w - tw) / 2.0).round(), key.y + ((key.h - th) / 2.0).round(), f32::MAX)?;
            }
            Ok(())
        })?;
        self.asked.keys = keys;
        Ok(())
    }

    /// (The ring is put in the room left for it by `stage_resume`.)
    fn say_opening(&mut self, name: &str, n: usize, of: usize) -> Result<()> {
        let (high, pad, after) = (self.px(self.high()), self.px(PAD), self.px(PAD + RING + GAP));
        let middle = |w: f32| ((high - w) / 2.0).round();
        if self.stands() {
            let (text, pen) = (format!("{n}/{of}"), self.pens().1);
            let (tw, th) = pen.measure(&text)?;
            let after = self.px(PAD + RING + 5.0);
            self.faces[0].resize(high as u32, (after + th + pad) as u32)?;
            return self.faces[0].paint(|dc| pen.draw(dc, &text, middle(tw), after, high));
        }
        let what = crate::say(format!("Opening {name}"), format!("Abriendo {name}"));
        let count = crate::say(format!("· {n} of {of}"), format!("· {n} de {of}"));
        let ((tw, th), (cw, ch)) = (self.face.measure(&what)?, self.dim.measure(&count)?);
        let (tw, slit) = (tw.min(self.px(LONGEST)), self.px(6.0));
        self.faces[0].resize((after + tw + slit + cw + self.px(16.0)) as u32, high as u32)?;
        self.faces[0].paint(|dc| {
            self.face.draw(dc, &what, after, middle(th), tw)?;
            self.dim.draw(dc, &count, after + tw + slit, middle(ch), f32::MAX)
        })
    }

    /// The code of the password that was just copied, by its ring; in a pill that stands, a half over the other. (What it says is said apart:
    /// a face can be printed.)
    pub(in crate::bar) fn say_code(&mut self) -> Result<()> {
        let digits = self.quick.vault.pill.as_ref().map_or("••• •••", |pill| pill.text());
        let (high, pad) = (self.px(self.high()), self.px(PAD));
        let middle = |w: f32| ((high - w) / 2.0).round();
        if self.stands() {
            let (pen, halves) = (self.pens().1, digits.split_once(' ').unwrap_or((digits, "")));
            let (after, th) = (self.px(PAD + RING + 5.0), pen.measure("0")?.1);
            self.faces[0].resize(high as u32, (after + 2.0 * th + pad) as u32)?;
            return self.faces[0].paint(|dc| {
                pen.draw(dc, halves.0, middle(pen.measure(halves.0)?.0), after, high)?;
                pen.draw(dc, halves.1, middle(pen.measure(halves.1)?.0), after + th, high)
            });
        }
        let (after, what) = (self.px(PAD + RING + GAP), crate::say("Copy the code", "Copiar el código"));
        let ((tw, th), (ww, wh)) = (self.face.measure(digits)?, self.dim.measure(what)?);
        self.faces[0].resize((after + tw + self.px(GAP) + ww + self.px(16.0)) as u32, high as u32)?;
        self.faces[0].paint(|dc| {
            self.face.draw(dc, digits, after, middle(th), f32::MAX)?;
            self.dim.draw(dc, what, after + tw + self.px(GAP), middle(wh), f32::MAX)
        })
    }

    /// What it says ends in the keys.
    pub(in crate::bar) fn asks(&self) -> bool {
        matches!(self.said, Some(Face::Resume(Resume::Offer(_) | Resume::Admin | Resume::Update)))
    }

    fn offers(&self) -> bool {
        self.asks() && !self.unfaced()
    }

    /// The ring comes and goes with its face, at the pill's end as it is told to be now, and is as full as it says.
    pub(in crate::bar) fn stage_resume(&mut self) -> Result<()> {
        let x = self.lean() - self.pair(self.faces[0].size()).0 as f32 / 2.0;
        if self.offers() {
            self.asked.lights.put(x)?;
        } else {
            self.light_key(None)?;
        }
        let code = match &self.said {
            Some(Face::Code(code)) if !self.unfaced() => Some(*code),
            _ => None,
        };
        let part = match &self.said {
            _ if code.is_some() => 1.0,
            Some(Face::Resume(Resume::Opening(_, n, of))) if !self.unfaced() => *n as f32 / (*of).max(1) as f32,
            _ => return if std::mem::take(&mut self.asked.shown) { leave(self.asked.turns.visual()) } else { Ok(()) },
        };
        let (x, asked) = (x + self.px(PAD), &mut self.asked);
        let was = std::mem::replace(&mut asked.shown, true);
        if was { asked.turns.go(x, self.pill.swing())? } else { asked.turns.put(x)? }
        // (That of a code empties by itself with it: told once for each.)
        let step = code.map(|code| code.step);
        let other = std::mem::replace(&mut asked.code, step) != step;
        if (other || !was)
            && let Some(code) = code
        {
            let left = crate::bar::vault_view::left(code.each);
            asked.level.drain_from(left.as_secs_f32() / code.each.max(1) as f32, left)?;
        }
        if code.is_none() {
            asked.level.go(part)?;
        }
        if was { Ok(()) } else { arrive(asked.turns.visual()) }
    }

    /// The key at that point of the screen, while it asks. (From edge to edge of the pill: there is nothing else to click there.)
    pub(in crate::bar) fn resume_key(&self, x: f32, y: f32, pill: Shape) -> Option<Spot> {
        let along = |s: &Shape| self.pair((s.x, s.y)).0..self.pair((s.x + s.w, s.y + s.h)).0;
        let at = self.pair((x - pill.x, y - pill.y)).0;
        if matches!(self.said, Some(Face::Code(_))) && !self.unfaced() {
            return Some(Spot::Code);
        }
        let n = self.asked.keys.iter().position(|key| along(key).contains(&at)).filter(|_| self.offers())?;
        Some(Spot::Resume(n == 0))
    }

    /// Where Yes is, for a trial's pointer.
    pub fn resume_middle(&self) -> Option<(f32, f32)> {
        let (pill, [yes, _]) = (self.shapes()[1], self.asked.keys);
        self.offers().then_some((pill.x + yes.x + yes.w / 2.0, pill.y + yes.y + yes.h / 2.0))
    }

    /// The key under the pointer, lit.
    pub(in crate::bar) fn light_key(&mut self, on: Option<bool>) -> Result<()> {
        let asked = &mut self.asked;
        let was = std::mem::replace(&mut asked.hot, on);
        if was == on {
            return Ok(());
        }
        if let Some(yes) = on {
            let key = asked.keys[!yes as usize];
            if was.is_some() { asked.light.go(key)? } else { asked.light.put(key)? }
        }
        asked.light.fade(if on.is_some() { 1.0 } else { 0.0 })
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::pill::{Notification, Track};
    use lumbak_core::settings::{Look, Settings};

    fn offer(apps: usize) -> Face {
        Face::Resume(Resume::Offer((1..=apps).map(Seen::app).collect()))
    }

    fn opening(name: &str, n: usize) -> Face {
        Face::Resume(Resume::Opening(name.into(), n, 3))
    }

    fn each(does: impl Fn(&str, Seen) -> Result<()>) -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.5), (Edge::Left, 1.25), (Edge::Right, 2.0)] {
                does(&format!("{look:?}-{position:?}"), Seen::with(Settings { look, position, ..Settings::default() }, scale)?)?;
            }
        }
        Ok(())
    }

    /// On every edge both keys are in the pill and are clicked where they are, the rest is the pill's, and one that isn't
    /// seen can't be clicked.
    #[test]
    fn it_asks_with_two_keys() -> Result<()> {
        each(|name, mut t| {
            t.bar.say(&offer(3), &mut t.icons, None)?;
            looked_at(&t, &format!("resume-{name}"))?;
            let pill = t.bar.shapes()[1];
            let (long, across) = t.bar.pair((pill.w, pill.h));
            assert!(across <= t.bar.px(t.bar.high()) && long == t.bar.pair(t.bar.faces[0].size()).0 as f32, "{name}");
            let middle = |key: Shape| (pill.x + key.x + key.w / 2.0, pill.y + key.y + key.h / 2.0);
            let [yes, no] = t.bar.asked.keys;
            for (key, says) in [(yes, true), (no, false)] {
                assert!(key.x >= 0.0 && key.y >= 0.0 && key.x + key.w <= pill.w && key.y + key.h <= pill.h, "{name}: {key:?} in {pill:?}");
                assert!(t.bar.beneath(middle(key).0, middle(key).1) == Some(Hit::Home(Spot::Resume(says))), "{name}");
            }
            assert!(t.bar.beneath(pill.x + t.bar.px(PAD) + 2.0, pill.y + t.bar.px(PAD) + 2.0) == Some(Hit::Pill), "{name}");
            t.bar.point(Some(middle(yes)))?;
            assert!(t.bar.asked.hot == Some(true));
            looked_at(&t, &format!("resume-{name}-yes"))?;
            t.bar.point(Some(middle(no)))?;
            assert!(t.bar.asked.hot == Some(false));
            t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
            assert!(t.bar.asked.hot.is_none());
            assert!(!matches!(t.bar.beneath(middle(no).0, middle(no).1), Some(Hit::Home(_))), "{name}: no longer asked");
            Ok(())
        })
    }

    /// The other question: the same keys, with their own words, and a shield where the apps are.
    #[test]
    fn administrators_windows_are_asked_about_the_same_way() -> Result<()> {
        each(|name, mut t| {
            t.bar.say(&Face::Resume(Resume::Update), &mut t.icons, None)?;
            crate::bar::seen::looked_at(&t, "offer-update")?;
            t.bar.say(&Face::Resume(Resume::Admin), &mut t.icons, None)?;
            looked_at(&t, &format!("admin-{name}"))?;
            let pill = t.bar.shapes()[1];
            for (key, says) in t.bar.asked.keys.into_iter().zip([true, false]) {
                assert!(key.x >= 0.0 && key.y >= 0.0 && key.x + key.w <= pill.w && key.y + key.h <= pill.h, "{name}: {key:?} in {pill:?}");
                assert!(t.bar.beneath(pill.x + key.x + key.w / 2.0, pill.y + key.y + key.h / 2.0) == Some(Hit::Home(Spot::Resume(says))), "{name}");
            }
            Ok(())
        })
    }

    /// The ring stays from one app to the next, and leaves with the last; a name of any length leaves the numbers in sight.
    #[test]
    fn the_ring_goes_on_from_app_to_app() -> Result<()> {
        each(|name, mut t| {
            t.bar.say(&offer(1), &mut t.icons, None)?;
            assert!(!t.bar.asked.shown);
            t.bar.say(&opening("Made up", 1), &mut t.icons, None)?;
            assert!(t.bar.asked.shown && t.bar.asked.turns.visual().Children()?.Count()? == 1, "{name}");
            looked_at(&t, &format!("resume-{name}-opening"))?;
            t.bar.say(&opening(&"A very long name ".repeat(20), 2), &mut t.icons, None)?;
            assert!(t.bar.asked.shown && t.bar.pair(t.bar.faces[0].size()).0 as f32 <= t.bar.px(LONGEST + 160.0), "{name}");
            looked_at(&t, &format!("resume-{name}-long"))?;
            let song = Track { title: "Song".into(), artist: String::new(), app: String::new(), playing: true };
            t.bar.say(&Face::Media(song), &mut t.icons, None)?;
            assert!(!t.bar.asked.shown);
            Ok(())
        })
    }

    /// With the pill open, or under a notification's card in Islands, there is nothing to click.
    #[test]
    fn what_is_covered_is_not_clicked() -> Result<()> {
        let mut t = Seen::with(Settings::default(), 1.0)?;
        t.bar.say(&offer(2), &mut t.icons, None)?;
        assert!(t.bar.offers());
        let note = Notification { id: 1, title: "Hi".into(), text: String::new(), sender: String::new(), call: false, code: None };
        let notice = notice::Notice { note: &note, name: "Mail", extra: None, more: 0, until: None };
        t.bar.notice(&t.painter, Some(&notice), &mut t.icons)?;
        assert!(!t.bar.offers());
        t.bar.notice(&t.painter, None, &mut t.icons)?;
        assert!(t.bar.offers(), "and it is there when that goes");
        Ok(())
    }
}
