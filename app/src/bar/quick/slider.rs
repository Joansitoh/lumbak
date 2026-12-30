//! The sliders of the sound, of a screen and of an app: a bar with its sign at its start and its number at its end, and the
//! mixer, which is one for each app.
use super::*;

pub(super) struct Slider {
    pub(super) spot: Spot,
    /// What it is of. The sound's changes with it (and mutes).
    pub(super) sign: Surface,
    pub(super) what: char,
    pub(super) bar: Shape,
    pub(super) gauge: Gauge,
    pub(super) count: Digits,
    /// Where the slider is all its box, the same number and the same icon in the ink of what fills it: they are on that, and are seen
    /// as far as it is.
    pub(super) over: Option<(Digits, Surface)>,
    /// Where the number ends (or its middle), and its top.
    pub(super) at: (f32, f32),
    pub(super) middle: bool,
}

/// What shows how full a slider is.
pub(super) enum Gauge {
    Fill(Plate),
    /// What shows of the whole follows a level.
    Level(Level, #[expect(dead_code, reason = "kept: it goes with it")] Box<(Reveal, Surface)>),
}

/// `bar` filled up to `part` of it, 0 to 1; from its foot, if it is higher than wide. Empty, it is still a dot: its round end.
pub(in crate::bar) fn filled(bar: Shape, part: f32) -> Shape {
    if bar.h > bar.w {
        let h = bar.w + (bar.h - bar.w) * part;
        return Shape { y: bar.y + bar.h - h, h, ..bar };
    }
    Shape { w: bar.h + (bar.w - bar.h) * part, ..bar }
}

/// How far along `bar` that point is, 0 to 1; up from its foot, if it is higher than wide. `ends`: what fills it ends round, about the point.
pub(super) fn part(bar: Shape, ends: bool, x: f32, y: f32) -> f32 {
    if !ends {
        return if bar.h > bar.w { 1.0 - (y - bar.y) / bar.h } else { (x - bar.x) / bar.w }.clamp(0.0, 1.0);
    }
    if bar.h <= bar.w {
        return along(bar, x);
    }
    1.0 - ((y - bar.y - bar.w / 2.0) / (bar.h - bar.w)).clamp(0.0, 1.0)
}

impl Slider {
    /// It shows `part`, 0 to 1: at once, or on its way there.
    pub(super) fn show(&self, part: f32, at_once: bool) -> Result<()> {
        let (to, said) = (filled(self.bar, part), style::said(matches!(self.gauge, Gauge::Fill(_)), part));
        match &self.gauge {
            Gauge::Fill(fill) if at_once => fill.put(to)?,
            Gauge::Fill(fill) => fill.go(to)?,
            Gauge::Level(level, _) if at_once => level.put(part)?,
            Gauge::Level(level, _) => level.go(part)?,
        }
        let wide = self.count.wide(&said);
        let left = if self.middle { self.at.0 - (wide / 2.0).round() } else { self.at.0 - wide };
        for count in [Some(&self.count), self.over.as_ref().map(|over| &over.0)].into_iter().flatten() {
            count.show(&said)?;
            count.place(left, self.at.1)?;
        }
        Ok(())
    }
}

/// How a slider is to look: where its parts are, and with what they are painted.
pub(super) struct Shown<'a> {
    pub(super) form: Slide,
    pub(super) rail: Rail,
    pub(super) tint: Tint,
    pub(super) rest: Color,
    pub(super) count: &'a Text,
    /// The ink on what fills it, where that is all its box.
    pub(super) over: Option<Color>,
    pub(super) glyph: Text,
}

/// Where an app's slider goes, and how wide it is. `shows`: it is seen, and goes where it goes on its way.
#[derive(Clone, Copy)]
pub(super) struct Line {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) wide: f32,
    pub(super) shows: bool,
}

/// The mixer's sliders in a block of the Start menu, and what a click on them can land on, from the block's top.
pub(in crate::bar) struct Sliders {
    pub stand: Stand,
    pub(super) parts: Vec<Part>,
    pub spots: Vec<(Shape, Spot)>,
}

impl Sliders {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Sliders { stand: Stand::new(painter, wide)?, parts: Vec::new(), spots: Vec::new() })
    }

    /// The slider held goes to `part` of its way.
    pub fn show(&self, spot: Spot, part: f32, at_once: bool) -> Result<()> {
        slider_of(&self.parts, spot).map_or(Ok(()), |slider| slider.show(part, at_once))
    }
}

pub(super) fn slider_of(parts: &[Part], spot: Spot) -> Option<&Slider> {
    parts.iter().find_map(|p| match &p.inside {
        Inside::Slider(slider) if slider.spot == spot => Some(&**slider),
        _ => None,
    })
}

pub(super) fn called(playing: &Playing) -> &str {
    if playing.app.app.is_empty() { crate::say("System sounds", "Sonidos del sistema") } else { &playing.app.name }
}

impl Bar {
    /// A slider, which goes to so many of 100 unless it is held: then it is already where the pointer is. `shows`: it is seen, and goes there
    /// on its way. What is `under` it is painted first.
    pub(super) fn slider(&self, painter: &Painter, laying: &mut Laying, key: Key, (at, shows): (Shape, bool), look: &Shown, (what, spot, percent): (char, Spot, u8), under: &dyn Fn(&Context) -> Result<()>) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (rail, bar) = (look.rail, look.rail.bar);
        // (A thin one answers for more than what is seen of it.)
        let more = |v: f32| ((px(28.0) - v) / 2.0).max(0.0).round();
        let (mx, my) = (more(bar.w), more(bar.h).min(bar.y).min(at.h - bar.y - bar.h).max(0.0));
        laying.spots.push((Shape { x: at.x + bar.x - mx, y: at.y + bar.y - my, w: bar.w + 2.0 * mx, h: bar.h + 2.0 * my, ..bar }, spot));
        let written = |pen: &Text| -> Result<Surface> {
            let mut of = [0; 4];
            let of = what.encode_utf8(&mut of);
            let (w, h) = pen.measure(of)?;
            let surface = Surface::new(painter, w.ceil() as u32 + 1, h.ceil() as u32)?;
            surface.paint(|dc| pen.draw(dc, of, 0.0, 0.0, f32::MAX))?;
            surface.place((rail.sign.0 - w / 2.0).round(), (rail.sign.1 - h / 2.0).round())?;
            Ok(surface)
        };
        let part = laying.piece(key, at, |dc| {
            under(dc)?;
            fill(dc, bar, look.rest)
        })?;
        if part.new {
            let digits = |pen: &Text| Digits::new(painter, pen, "0123456789%", 4);
            let (count, sign) = (digits(look.count)?, written(&look.glyph)?);
            let over = look.over.map(|ink| Ok::<_, windows::core::Error>((digits(&look.count.tinted(ink))?, written(&look.glyph.tinted(ink))?))).transpose()?;
            let inside = part.piece.surface.visual().Children()?;
            let gauge = match look.form {
                // (What is lit is cut straight where it is, inside the shape of the whole.)
                Slide::Block | Slide::Pillar => {
                    let (level, lit) = (Level::new(painter)?, Surface::new(painter, bar.w as u32, bar.h as u32)?);
                    let ink = self.quick.style.fill().1;
                    lit.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, ..bar }, ink))?;
                    let seen = if look.form == Slide::Pillar { Reveal::up(painter, &level, &lit)? } else { Reveal::new(painter, &level, &lit)? };
                    if let Some((count, sign)) = &over {
                        lit.visual().Children()?.InsertAtTop(sign.visual())?;
                        lit.visual().Children()?.InsertAtTop(count.visual())?;
                    }
                    (inside.InsertAtTop(sign.visual())?, inside.InsertAtTop(count.visual())?);
                    inside.InsertAtTop(seen.visual())?;
                    Gauge::Level(level, Box::new((seen, lit)))
                }
                Slide::Bar | Slide::Module => {
                    let fill = Plate::new(painter, bar, look.tint)?;
                    inside.InsertAtTop(fill.visual())?;
                    Gauge::Fill(fill)
                }
            };
            if over.is_none() {
                inside.InsertAtTop(sign.visual())?;
                // (A module says no number.)
                if look.form != Slide::Module {
                    inside.InsertAtTop(count.visual())?;
                }
            }
            let top = rail.count.1.round() - (count.high() / 2.0).round();
            part.inside = Inside::Slider(Box::new(Slider { spot, sign, what, bar, gauge, count, over, at: (rail.count.0, top), middle: rail.middle }));
        }
        let Inside::Slider(slider) = &mut part.inside else { return Ok(()) };
        slider.spot = spot;
        let mut gone = Vec::new();
        if slider.what != what {
            slider.what = what;
            let mut change = |sign: &mut Surface, pen: &Text| -> Result<()> {
                let new = written(pen)?;
                // (Next to the one there was: under what is lit, or on it.)
                sign.visual().Parent()?.Children()?.InsertAbove(new.visual(), sign.visual())?;
                new.enter(0.0, 0.0)?;
                let old = std::mem::replace(sign, new);
                old.leave()?;
                gone.push(old);
                Ok(())
            };
            change(&mut slider.sign, &look.glyph)?;
            if let (Some((_, sign)), Some(ink)) = (&mut slider.over, look.over) {
                change(sign, &look.glyph.tinted(ink))?;
            }
        }
        if self.quick.held.is_none_or(|held| held.spot != spot) {
            slider.show(percent as f32 / 100.0, part.new || !shows)?;
        }
        laying.signs.extend(gone);
        Ok(())
    }

    /// One of the panel's own, as its theme has them.
    pub(super) fn slide(&self, painter: &Painter, laying: &mut Laying, id: &str, (at, shows): (Shape, bool), told: (char, Spot, u8)) -> Result<()> {
        let style = &*self.quick.style;
        let (sliders, rail, (tint, _, on)) = (&style.theme.sliders, style::rail(style.theme.sliders.form, (style.scale, style.of.flat), (at.w, at.h)), style.fill());
        let inside = sliders.form != Slide::Bar;
        let look = Shown {
            form: sliders.form,
            rail,
            tint,
            rest: style.rest(),
            count: &style.count,
            over: inside.then_some(on),
            glyph: style.slide.clone(),
        };
        self.slider(painter, laying, Key::Slide(id.into(), String::new(), (at.w as u32, at.h as u32)), (at, shows), &look, told, &|_| Ok(()))?;
        if told.1 == Spot::Volume {
            laying.spots.push((Shape { x: at.x + rail.sign.0 - self.px(17.0), y: at.y + rail.sign.1 - self.px(16.0), w: self.px(34.0), h: self.px(32.0), r: self.px(16.0) }, Spot::Mute));
        }
        Ok(())
    }

    /// An app of the mixer: its name over how loud it is, and its sign, which mutes it.
    pub(super) fn app_slider(&self, painter: &Painter, laying: &mut Laying, playing: &Playing, at: Line) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (dim, glyph, name) = (&self.dim, &self.glyph, called(playing));
        let (app, percent) = (&playing.app, (playing.sound.level * 100.0).round() as u8);
        let sign = status::sound_glyph(&status::Sound { volume: playing.sound.level, muted: playing.sound.muted });
        let bar = Shape { x: px(34.0), y: px(UNDER + (ROW - THIN) / 2.0), w: at.wide - px(34.0 + 44.0), h: px(THIN), r: self.round(THIN / 2.0) };
        let middle = px(UNDER) + px(ROW) / 2.0;
        let rail = Rail { bar, sign: (px(11.0), middle), count: (at.wide, middle), middle: false };
        let look = Shown { form: Slide::Bar, rail, tint: self.lit(false), rest: Color { A: 31, ..WHITE }, count: &self.face, over: None, glyph: glyph.clone() };
        let place = Shape { x: at.x, y: at.y, w: at.wide, h: px(UNDER + ROW), r: 0.0 };
        self.slider(painter, laying, Key::App(app.app.clone(), name.to_string(), app.icon.is_some()), (place, at.shows), &look, (sign, Spot::App(playing.id), percent), &|dc| {
            // Its icon over the middle of its sign, and its name where its bar starts.
            let (side, high) = (px(ICON), dim.measure(name)?.1);
            let (x, y) = (px(11.0) - (side / 2.0).round(), px(2.0));
            if app.app.is_empty() {
                let (w, h) = glyph.measure("\u{E770}")?;
                glyph.draw(dc, "\u{E770}", x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round(), f32::MAX)?;
            } else {
                self.app_icon(dc, app.icon.as_ref(), &app.app, (x, y), side)?;
            }
            dim.draw(dc, name, px(34.0), y + ((side - high) / 2.0).round(), at.wide - px(34.0))
        })?;
        laying.spots.push((Shape { x: at.x - px(6.0), y: at.y + px(UNDER + 4.0), w: px(34.0), h: px(32.0), r: px(16.0) }, Spot::Hush(playing.id)));
        Ok(())
    }

    /// A block of the Start menu, so wide, has a slider for each of those apps, as the mixer has. How high that is.
    pub(in crate::bar) fn mix_block(&mut self, painter: &Painter, held: &mut Sliders, wide: f32, apps: Option<&[Playing]>) -> Result<f32> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let shows = !held.parts.is_empty();
        let mut laying = Laying { stand: &held.stand, old: std::mem::take(&mut held.parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let line = |laying: &mut Laying, text: &Text, what: &str, y: f32| {
            let high = text.measure(what)?.1.ceil();
            laying.piece(Key::Name(String::new(), what.into()), Shape { x: 0.0, y, w: wide, h: high, r: 0.0 }, |dc| text.draw(dc, what, 0.0, 0.0, wide)).map(|_| ())
        };
        line(&mut laying, &self.face, crate::say("Volume mixer", "Mezclador de volumen"), 0.0)?;
        let mut y = px(28.0);
        for playing in apps.unwrap_or_default() {
            self.app_slider(painter, &mut laying, playing, Line { x: 0.0, y, wide, shows })?;
            y += px(MIXED);
        }
        if apps.is_some_and(<[_]>::is_empty) {
            line(&mut laying, &self.dim, crate::say("No app is playing sound", "Ninguna aplicación está sonando"), y)?;
            y += px(MIXED);
        }
        let Laying { old, parts, signs, spots, .. } = laying;
        for p in &parts {
            if p.new { p.piece.put(p.at.x, -p.at.y)? } else { p.piece.go(p.at.x, -p.at.y, Swing::alone())? }
            if p.new && shows {
                p.piece.surface.enter(0.0, px(8.0))?;
            }
        }
        (held.parts, held.spots) = (parts, spots);
        // (One that is gone can't be held.)
        self.quick.held = self.quick.held.filter(|h| !matches!(h.spot, Spot::App(_)) || held.spots.iter().any(|s| s.1 == h.spot));
        for p in old {
            p.piece.surface.leave()?;
            self.bin(p);
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(y)
    }
}
