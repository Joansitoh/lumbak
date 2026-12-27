//! A theme (`lumbak_core::theme`) made into what the panel is painted with: its pens, its colours and its ground; and what is
//! painted of a tile and of a slider, for the panel itself and for the small picture of it there is to choose a theme by.
use super::*;
use lumbak_compose::{Ground as Floor, arc};
use lumbak_core::icon_look::{Rgb, Tint as Hue};
use lumbak_core::theme::{self, Case, Face, Font, Form, Ground, Lit, Pattern, Rgba, Slide, Theme};

/// What of the settings a theme is made with.
#[derive(Clone, Debug, PartialEq)]
pub struct Wants {
    pub theme: &'static Theme,
    /// The user's own colour in place of the theme's, and how much blacker than it is the panel is, of 100.
    pub hue: Hue,
    pub black: u8,
    /// The accent of the rest of lumbak, as it is now; and whether it is written in our own typeface.
    accent: Rgb,
    ours: bool,
    flat: bool,
    /// So many hundredths of its size.
    scale: u32,
}

impl Wants {
    pub fn new(chosen: &lumbak_core::settings::Settings, flat: bool, scale: f32) -> Self {
        // (The looks of Windows are as Windows has them.)
        let theme = if flat { theme::own() } else { theme::named(&chosen.quick_theme) };
        let (hue, black) = if flat { (Hue::Own, 0) } else { (chosen.quick_accent, chosen.quick_black) };
        Wants { theme, hue, black, accent: accent::rgb(), ours: chosen.font == lumbak_core::settings::Font::Inter, flat, scale: (scale * 100.0).round() as u32 }
    }
}

pub(super) struct Style {
    pub of: Wants,
    pub theme: &'static Theme,
    /// It is another each time it is made again: what is painted with one is painted again with the next.
    pub stamp: u32,
    pub scale: f32,
    /// What is on, and what is written on that.
    pub accent: Tint,
    pub shade: Color,
    pub on: Color,
    pub card: Color,
    line: Color,
    /// Names, how things are, the names under the small ones, the numbers of the sliders, a big one, icons, and the little marks.
    pub name: Text,
    pub state: Text,
    pub little: Text,
    pub count: Text,
    pub big: Text,
    pub huge: Text,
    pub glyph: Text,
    pub mark: Text,
    pub floor: Option<Floor>,
}

pub(super) fn tone([r, g, b, a]: Rgba) -> Color {
    Color { A: a, R: r, G: g, B: b }
}

fn round(v: f32) -> f32 {
    v.round()
}

impl Style {
    /// `tall`: how high the panel can be, px. None: it is only to be painted small, and has no ground of its own.
    pub fn new(painter: &Painter, of: Wants, stamp: u32, tall: Option<f32>) -> Result<Self> {
        let (theme, scale) = (of.theme, of.scale as f32 / 100.0);
        let px = |v: f32| (v * scale).round();
        let own = match of.hue {
            Hue::Own => theme.accent,
            Hue::Accent => None,
            Hue::Fixed(colour) => Some(colour),
        };
        let accent = own.map_or(if of.flat { Tint::Live(lumbak_compose::Accent::Filled, 255) } else { crate::accent::LIVE }, |colour| crate::accent::colour(colour).into());
        let shade = crate::accent::colour(own.unwrap_or(of.accent));
        let written = |size: f32, weight: u16, colour: Color| match theme.font {
            _ if of.flat => Text::named(painter, "Segoe UI", size, weight, colour),
            Font::Own => Text::new(painter, size, weight, colour),
            Font::Mono => Text::either(painter, "Cascadia Mono", "Consolas", size * 0.96, weight, colour),
            Font::Serif => Text::either(painter, "Cambria", "Segoe UI", size * 1.06, weight, colour),
            Font::Technical => Text::either(painter, "Bahnschrift", "Segoe UI", size, weight, colour),
            Font::Hand => Text::either(painter, "Segoe Print", "Segoe UI", size * 0.92, weight, colour),
        };
        let icons = |size: f32, colour: Color| if of.flat { Text::named(painter, super::super::flat::ICONS, size, 400, colour) } else { Text::glyphs(painter, size, colour) };
        let (ink, dim) = (tone(theme.ink), tone(theme.dim));
        let fainter = |part: f32| Color { A: (f32::from(ink.A) * part) as u8, ..ink };
        let floor = match tall {
            Some(tall) => Self::floor(painter, &of, (px(WIDE), tall), scale)?,
            None => None,
        };
        Ok(Style {
            theme,
            stamp,
            scale,
            accent,
            shade,
            on: if of.flat { WHITE } else { crate::accent::ink(shade, crate::accent::WORDS) },
            card: tone(theme.card),
            line: tone(theme.line),
            name: written(px(13.0), 600, ink)?,
            state: written(px(12.5), 400, dim)?,
            little: written(px(11.0), 400, fainter(0.8))?,
            count: written(px(13.0), 600, ink)?,
            big: written(px(26.0), 600, ink)?,
            huge: written(px(46.0), 300, ink)?,
            glyph: icons(px(GLYPH), ink)?,
            mark: icons(px(10.0), fainter(0.55))?,
            floor,
            of,
        })
    }

    pub fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// What the panel has between its glass and what it holds.
    fn floor(painter: &Painter, of: &Wants, (w, h): (f32, f32), scale: f32) -> Result<Option<Floor>> {
        let theme = of.theme;
        let Some(ground) = blacker(theme.ground, of.black) else { return Ok(None) };
        let drawn = if theme.pattern == Pattern::None {
            None
        } else {
            let drawn = Surface::new(painter, w as u32, h as u32)?;
            drawn.paint(|dc| pattern(dc, theme.pattern, tone(theme.pattern_ink), (w, h), scale))?;
            Some(drawn)
        };
        Floor::new(painter, ground.map(tone), drawn).map(Some)
    }

    /// The colour of a tile's icon while it is off, by its place among all there are: it has the same one wherever it is.
    fn icon(&self, tile: Tile) -> Color {
        let n = Tile::ALL.iter().position(|(one, _)| *one == tile).unwrap_or_default();
        match self.theme.icons.len() {
            0 => tone(self.theme.ink),
            many => crate::accent::colour(self.theme.icons[n % many]),
        }
    }

    pub fn tiles(&self, form: super::Form) -> &'static theme::Tiles {
        match form {
            super::Form::Wide => &self.theme.wide,
            super::Form::Small => &self.theme.small,
            super::Form::More => lumbak_core::panel::shelf(self.theme),
        }
    }

    /// With what a tile's icon, its name and how it is are written.
    pub fn pens(&self, tiles: &theme::Tiles, tile: Tile, on: bool) -> [Text; 4] {
        // (What is written on the accent has its ink; and where only the words are lit, they have the accent.)
        let (over, sign, state) = match (on, tiles.lit) {
            (true, Lit::Box) => (Some(self.on), self.on, Color { A: 205, ..self.on }),
            (true, Lit::Icon) => (None, if tiles.circle > 0.0 { self.on } else { self.shade }, self.state.colour()),
            (true, Lit::Words) => (None, self.shade, self.shade),
            _ => (None, self.icon(tile), self.state.colour()),
        };
        let names = if matches!(tiles.form, Form::Beside | Form::Above | Form::Line) { &self.name } else { &self.little };
        [self.glyph.tinted(sign), over.map_or(names.clone(), |ink| names.tinted(ink)), self.state.tinted(state), over.map_or(self.mark.clone(), |ink| self.mark.tinted(ink))]
    }

    /// Of a card, or of what is on it: with its line around it, if the theme has one.
    pub fn plate(&self, painter: &Painter, at: Shape) -> Result<Plate> {
        let plate = Plate::new(painter, at, self.card)?;
        if self.lined() {
            plate.edge(self.theme.line_px * self.scale, self.line)?;
        }
        Ok(plate)
    }

    fn lined(&self) -> bool {
        self.theme.line_px > 0.0 && self.line.A > 0
    }

    /// The same, painted.
    pub fn carded(&self, dc: &Context, at: Shape) -> Result<()> {
        if self.lined() {
            let px = self.theme.line_px * self.scale;
            // (Its line is inside it, as a plate's.)
            fill(dc, at, over(self.line, self.card))?;
            let within = Shape { x: at.x + px, y: at.y + px, w: at.w - 2.0 * px, h: at.h - 2.0 * px, r: (at.r - px).max(0.0) };
            return fill(dc, within, self.card);
        }
        fill(dc, at, self.card)
    }

    pub fn cased(&self, text: &str) -> String {
        if self.theme.case == Case::Same { text.to_string() } else { self.theme.cased(text) }
    }

    /// What a slider is filled with, and what is written over that.
    pub fn fill(&self) -> (Tint, Color, Color) {
        let (tint, shade) = self.theme.sliders.fill.map_or((self.accent, self.shade), |own| (tone(own).into(), tone(own)));
        (tint, shade, crate::accent::ink(shade, crate::accent::SIGNS))
    }

    pub fn rest(&self) -> Color {
        tone(self.theme.sliders.rest)
    }
}

/// One colour over another, neither solid.
fn over(top: Color, under: Color) -> Color {
    let (a, b) = (f32::from(top.A) / 255.0, f32::from(under.A) / 255.0);
    let all = a + b * (1.0 - a);
    let mix = |t: u8, u: u8| if all <= 0.0 { 0 } else { ((f32::from(t) * a + f32::from(u) * b * (1.0 - a)) / all).round() as u8 };
    Color { A: (all * 255.0).round() as u8, R: mix(top.R, under.R), G: mix(top.G, under.G), B: mix(top.B, under.B) }
}

/// That ground, `much` of 100 on its way to a solid black.
pub(super) fn blacker(ground: Option<[Rgba; 2]>, much: u8) -> Option<[Rgba; 2]> {
    if ground.is_none() && much == 0 {
        return None;
    }
    let part = f32::from(much.min(100)) / 100.0;
    let to = |from: u8, end: f32| round(f32::from(from) + (end - f32::from(from)) * part) as u8;
    Some(ground.unwrap_or([[0; 4]; 2]).map(|[r, g, b, a]| [to(r, 0.0), to(g, 0.0), to(b, 0.0), to(a, 255.0)]))
}

/// What is drawn on a ground, all over it.
fn pattern(dc: &Context, kind: Pattern, ink: Color, (w, h): (f32, f32), scale: f32) -> Result<()> {
    let px = |v: f32| v * scale;
    let dot = |x: f32, y: f32, side: f32, ink: Color| fill(dc, Shape { x, y, w: side, h: side, r: side / 2.0 }, ink);
    let faint = |part: f32| Color { A: (f32::from(ink.A) * part) as u8, ..ink };
    // (Always the same ones: nothing in it is by chance.)
    let mut seed = 0x2545_F491u32;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    let step = |by: f32, long: f32| (0..(long / px(by)).ceil() as usize).map(move |n| n as f32 * px(by));
    match kind {
        Pattern::None => {}
        Pattern::Dots => {
            for y in step(14.0, h) {
                step(14.0, w).try_for_each(|x| dot(x + px(6.0), y + px(6.0), px(1.6), ink))?;
            }
        }
        Pattern::Grid => {
            for x in step(24.0, w) {
                fill(dc, Shape { x: x.round(), y: 0.0, w: 1.0, h, r: 0.0 }, ink)?;
            }
            for y in step(24.0, h) {
                fill(dc, Shape { x: 0.0, y: y.round(), w, h: 1.0, r: 0.0 }, ink)?;
            }
        }
        Pattern::Lines => {
            for y in step(3.0, h) {
                fill(dc, Shape { x: 0.0, y: y.round(), w, h: 1.0, r: 0.0 }, ink)?;
            }
        }
        Pattern::Stars => {
            for _ in 0..(w * h / px(38.0).powi(2)) as usize {
                let (x, y, side, much) = (next() * w, next() * h, px(0.8 + 1.6 * next()), 0.35 + 0.65 * next());
                dot(x, y, side, faint(much))?;
            }
        }
        Pattern::Rain => {
            for _ in 0..(w * h / px(30.0).powi(2)) as usize {
                let (x, y, long, much) = (next() * w, next() * h, px(6.0 + 16.0 * next()), 0.3 + 0.7 * next());
                fill(dc, Shape { x, y, w: px(1.2), h: long, r: px(0.6) }, faint(much))?;
            }
        }
        Pattern::Waves => {
            // (Rings one in another, in rows: each hides the foot of those over it.)
            for (n, y) in step(20.0, h + px(40.0)).enumerate() {
                let from = if n % 2 == 0 { 0.0 } else { px(20.0) };
                for x in step(40.0, w + px(40.0)) {
                    for r in [px(17.0), px(11.0), px(5.0)] {
                        arc(dc, (x - from, y), r, (-0.25, 0.25), px(1.0), ink)?;
                    }
                }
            }
        }
        Pattern::Leaves => {
            for _ in 0..(w * h / px(64.0).powi(2)) as usize {
                let (x, y, r, turn) = (next() * w, next() * h, px(8.0 + 12.0 * next()), next());
                // (Two arcs that meet: a leaf.)
                arc(dc, (x, y), r, (turn, turn + 0.25), px(1.2), ink)?;
                let (a, b) = ((turn * std::f32::consts::TAU).sin_cos(), ((turn + 0.25) * std::f32::consts::TAU).sin_cos());
                arc(dc, (x + r * (a.0 + b.0), y - r * (a.1 + b.1)), r, (turn + 0.5, turn + 0.75), px(1.2), ink)?;
            }
        }
    }
    Ok(())
}

/// Where the parts of a slider are, from the corner of its cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rail {
    /// What of it fills; as high as it is long, if it is a dial.
    pub bar: Shape,
    /// The middle of its icon.
    pub sign: (f32, f32),
    /// Where its number is: its end, or its middle; and the middle of its line.
    pub count: (f32, f32),
    pub middle: bool,
    /// Where its name starts (or its middle, in a dial), and the middle of its line.
    pub caption: Option<(f32, f32)>,
}

/// Those of a slider of the theme's in a cell of that size.
pub(super) fn rail(style: &Style, (w, h): (f32, f32)) -> Rail {
    let (px, sliders) = (|v: f32| style.px(v), &style.theme.sliders);
    // (With no card its icon starts where all else does.)
    let inset = match sliders.ground {
        Ground::Card => px(12.0),
        Ground::Group => px(8.0),
        Ground::None => 0.0,
    };
    let (mid, soft) = (h / 2.0, if style.of.flat { 0.0 } else { 1.0 });
    let r = |side: f32| (px(sliders.round)).min(side / 2.0) * soft;
    match sliders.form {
        Slide::Bar | Slide::Line | Slide::Ruler => {
            let thick = px(sliders.thick);
            let bar = Shape { x: inset + px(34.0), y: round((h - thick) / 2.0), w: w - 2.0 * inset - px(34.0 + 44.0), h: thick, r: if sliders.form == Slide::Ruler { 0.0 } else { r(thick) } };
            Rail { bar, sign: (inset + px(11.0), mid), count: (w - inset, mid), middle: false, caption: None }
        }
        Slide::Block => Rail { bar: Shape { x: 0.0, y: 0.0, w, h, r: r(h) }, sign: (round(h / 2.0), mid), count: (w - px(18.0), mid), middle: false, caption: None },
        Slide::Notches => {
            let (thick, top) = (px(sliders.thick).min(h - px(34.0)), px(17.0));
            let bar = Shape { x: inset, y: h - thick - px(if inset > 0.0 { 12.0 } else { 4.0 }), w: w - 2.0 * inset, h: thick, r: 0.0 };
            Rail { bar, sign: (inset + px(9.0), top), count: (w - inset, top), middle: false, caption: Some((inset + px(26.0), top)) }
        }
        Slide::Dial => {
            let side = (h - px(38.0)).min(w - 2.0 * px(10.0));
            let bar = Shape { x: round((w - side) / 2.0), y: px(12.0), w: side, h: side, r: 0.0 };
            Rail { bar, sign: (w / 2.0, bar.y + side - px(7.0)), count: (w / 2.0, bar.y + side / 2.0 - px(1.0)), middle: true, caption: Some((w / 2.0, h - px(14.0))) }
        }
        Slide::Pillar => Rail { bar: Shape { x: 0.0, y: 0.0, w, h, r: r(w) }, sign: (w / 2.0, h - round(w / 2.0)), count: (w / 2.0, px(22.0)), middle: true, caption: None },
    }
}

/// How thick the ring of a dial is.
pub(super) fn thickness(style: &Style) -> f32 {
    (style.theme.sliders.thick * style.scale).min(style.px(14.0))
}

/// Something written about a point: its middle there, or its end.
pub(super) fn at_point(pen: &Text, what: &str, (x, y): (f32, f32), middle: bool) -> Result<(f32, f32, f32, f32)> {
    let (w, h) = pen.measure(what)?;
    Ok((round(if middle { x - w / 2.0 } else { x - w }), round(y - h / 2.0), w, h))
}

/// A tile, all of it painted: for a picture of the panel.
pub(super) fn paint_tile(dc: &Context, style: &Style, (tile, form): (Tile, super::Form), at: Shape, on: bool, (what, name, state): (&str, &str, &str), arrow: bool) -> Result<()> {
    let tiles = style.tiles(form);
    let [glyph, names, dim, mark] = style.pens(tiles, tile, on);
    let (name, state) = (style.cased(name), style.cased(state));
    let face = tiles.face((at.w, at.h), [glyph.measure(what)?, names.measure(&name)?, dim.measure(&state)?], arrow && tiles.tells(), style.scale);
    let on_it = |p: Place, r: f32| Shape { x: at.x + p.x, y: at.y + p.y, w: p.w, h: p.h, r: r.min(p.h / 2.0).min(p.w / 2.0) };
    if tiles.ground == Ground::Card {
        style.carded(dc, on_it(face.own, style.px(tiles.round)))?;
    }
    if let Some(circle) = face.circle {
        fill(dc, on_it(circle, f32::MAX), Color { A: 26, ..WHITE })?;
    }
    if on && tiles.lit != Lit::Words {
        fill(dc, on_it(face.lit, if face.circle == Some(face.lit) { f32::MAX } else { style.px(tiles.round) }), style.shade)?;
    }
    glyph.draw(dc, what, at.x + face.sign.x, at.y + face.sign.y, f32::MAX)?;
    if tiles.form != Form::Icon {
        names.draw(dc, &name, at.x + face.name.x, at.y + face.name.y, face.name.w)?;
    }
    if tiles.tells() {
        dim.draw(dc, &state, at.x + face.state.x, at.y + face.state.y, face.state.w)?;
        if let Some(at) = arrow.then(|| arrow_at(tiles, at)) {
            let (w, h) = mark.measure(INTO)?;
            mark.draw(dc, INTO, round(at.0 - w / 2.0), round(at.1 - h / 2.0), f32::MAX)?;
        }
    }
    Ok(())
}

/// The middle of the arrow of a tile that opens something, or of its mark.
pub(super) fn arrow_at(tiles: &theme::Tiles, at: Shape) -> (f32, f32) {
    let side = at.h.min(at.w);
    match tiles.form {
        Form::Beside => (at.x + at.w - side * 0.32, at.y + at.h / 2.0),
        Form::Line => (at.x + at.w - side.min(36.0) * 0.36, at.y + at.h / 2.0),
        _ => (at.x + at.w - side * 0.17, at.y + side * 0.17),
    }
}

/// A slider at `part`, all of it painted.
pub(super) fn paint_slider(dc: &Context, style: &Style, at: Shape, (what, caption, part): (&str, &str, f32)) -> Result<()> {
    let (form, rail) = (style.theme.sliders.form, rail(style, (at.w, at.h)));
    let (_, lit, on) = style.fill();
    let (bar, rest) = (Shape { x: at.x + rail.bar.x, y: at.y + rail.bar.y, ..rail.bar }, style.rest());
    if style.theme.sliders.ground == Ground::Card && !matches!(form, Slide::Block | Slide::Pillar) {
        style.carded(dc, Shape { r: style.px(style.theme.sliders.round).min(at.h / 2.0), ..at })?;
    }
    match form {
        Slide::Notches | Slide::Ruler => {
            for (until, ink) in [(bar.w, rest), (bar.w * part, lit)] {
                notches(dc, style, bar, until, ink)?;
            }
        }
        Slide::Dial => {
            let (thick, middle) = (thickness(style), (bar.x + bar.w / 2.0, bar.y + bar.h / 2.0));
            arc(dc, middle, (bar.w - thick) / 2.0, (-0.375, 0.375), thick, rest)?;
            arc(dc, middle, (bar.w - thick) / 2.0, (-0.375, -0.375 + 0.75 * part), thick, lit)?;
        }
        _ => {
            fill(dc, bar, rest)?;
            fill(dc, filled(bar, part), lit)?;
        }
    }
    let inside = matches!(form, Slide::Block | Slide::Pillar);
    let said = said(form, part);
    let pen = if form == Slide::Dial { &style.big } else { &style.count };
    let glyph = if inside { style.glyph.tinted(on) } else { style.glyph.clone() };
    let (w, h) = glyph.measure(what)?;
    glyph.draw(dc, what, round(at.x + rail.sign.0 - w / 2.0), round(at.y + rail.sign.1 - h / 2.0), f32::MAX)?;
    let (x, y, ..) = at_point(pen, &said, (at.x + rail.count.0, at.y + rail.count.1), rail.middle)?;
    pen.draw(dc, &said, x, y, f32::MAX)?;
    if let Some((x, y)) = rail.caption {
        let caption = style.cased(caption);
        let (w, h) = style.name.measure(&caption)?;
        let left = if rail.middle { x - w / 2.0 } else { x };
        style.name.draw(dc, &caption, round(at.x + left), round(at.y + y - h / 2.0), f32::MAX)?;
    }
    Ok(())
}

/// The notches of a slider, or the ticks of a ruler, as far as `until`.
pub(super) fn notches(dc: &Context, style: &Style, bar: Shape, until: f32, ink: Color) -> Result<()> {
    let ruler = style.theme.sliders.form == Slide::Ruler;
    let (step, wide) = (style.px(if ruler { 6.0 } else { 7.0 }).max(3.0), style.px(if ruler { 1.4 } else { 4.0 }).max(1.0));
    let many = ((bar.w - wide) / step).floor().max(1.0) as usize;
    (0..=many).map(|n| (n, round((bar.w - wide) * n as f32 / many as f32))).filter(|(_, x)| *x + wide <= until + 0.5).try_for_each(|(n, x)| {
        let high = if ruler && n % 5 != 0 { round(bar.h * 0.55) } else { bar.h };
        fill(dc, Shape { x: bar.x + x, y: bar.y + round((bar.h - high) / 2.0), w: wide, h: high, r: if ruler { 0.0 } else { wide / 2.0 } }, ink)
    })
}

/// How a slider says how far it is.
pub(super) fn said(form: Slide, part: f32) -> String {
    let much = (part * 100.0).round();
    if form == Slide::Bar { format!("{much}%") } else { format!("{much}") }
}

/// Where the parts of a tile go, as plates and words have them.
pub(super) fn faced(face: &Face, by: (f32, f32), r: f32) -> (Shape, Shape) {
    let to = |p: Place, r: f32| Shape { x: by.0 + p.x, y: by.1 + p.y, w: p.w, h: p.h, r };
    (to(face.own, r), to(face.lit, if face.circle == Some(face.lit) { face.lit.h / 2.0 } else { r }))
}
