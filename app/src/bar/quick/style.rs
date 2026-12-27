//! A theme (`lumbak_core::theme`) made into what the panel is painted with: its pens, its colours and its ground; and what is
//! painted of a tile and of a slider.
use super::*;
use lumbak_compose::{Ground as Floor, arc};
use lumbak_core::icon_look::{Rgb, Tint as Hue};
use lumbak_core::panel::{Asked, What};
use lumbak_core::theme::{self, Case, Font, Form, Ground, Lit, Pattern, Rgba, Slide, Theme, Weight};

/// How high the name under a tile's box is, with what is between them, px at 100 %.
pub(super) const NAMED: f32 = 20.0;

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
    pub(super) flat: bool,
    /// The longest name there is under an icon, as it is said now: all of them are written as big as that one fits.
    longest: &'static str,
    /// So many hundredths of its size.
    scale: u32,
}

impl Wants {
    pub fn new(chosen: &lumbak_core::settings::Settings, flat: bool, scale: f32) -> Self {
        // (The looks of Windows are as Windows has them.)
        let theme = if flat { theme::own() } else { theme::named(chosen.quick_theme) };
        let (hue, black) = if flat { (Hue::Own, 0) } else { (chosen.quick_accent, chosen.quick_black) };
        let longest = Tile::ALL.iter().map(|(tile, _)| told(*tile).1).max_by_key(|name| name.chars().count()).unwrap_or_default();
        Wants { theme, hue, black, accent: accent::rgb(), ours: chosen.font == lumbak_core::settings::Font::Inter, flat, longest, scale: (scale * 100.0).round() as u32 }
    }

    /// Lumbak's own colours and letters: those the rest of the bar has.
    pub fn is_plain(&self) -> bool {
        self.flat || self.theme.id == theme::own().id && self.hue == Hue::Own
    }
}

pub(in crate::bar) struct Style {
    pub of: Wants,
    pub theme: &'static Theme,
    pub scale: f32,
    /// What is on, and what is written on that.
    pub accent: Tint,
    pub shade: Color,
    pub on: Color,
    pub card: Color,
    line: Color,
    /// With what the wide tiles are written, the small ones, and those there are to add.
    tiles: [Pens; 3],
    /// Names, how things are, what is small, the number of a slider and its icon, a big one, the title of a subview, icons, and the little marks.
    pub name: Text,
    pub state: Text,
    pub little: Text,
    pub count: Text,
    pub slide: Text,
    pub huge: Text,
    pub title: Text,
    pub glyph: Text,
    pub mark: Text,
    pub floor: Option<Floor>,
}

/// What a kind of tile is written with: its icon, its name, and how it is.
struct Pens {
    sign: Text,
    name: Text,
    state: Text,
}

pub(super) fn tone([r, g, b, a]: Rgba) -> Color {
    Color { A: a, R: r, G: g, B: b }
}

fn round(v: f32) -> f32 {
    v.round()
}

impl Style {
    /// `size`: how wide and how high the panel can be, px.
    pub fn new(painter: &Painter, of: Wants, size: (f32, f32)) -> Result<Self> {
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
        // Of the names, of what is small, of the rest, and of the icons. (Their typeface has one weight: DirectWrite thickens it.)
        let [names, small, rest, thick] = match theme.weight {
            Weight::Light => [500, 400, 400, 400],
            Weight::Normal => [600, 400, 400, 400],
            Weight::Bold => [700, 600, 500, 700],
            Weight::Heavy => [800, 700, 600, 700],
        };
        let icons = |size: f32, colour: Color| if of.flat { Text::named(painter, super::super::flat::ICONS, size, 400, colour) } else { Text::either(painter, "Segoe Fluent Icons", "Segoe MDL2 Assets", size, thick, colour) };
        let (ink, dim) = (tone(theme.ink), tone(theme.dim));
        let fainter = |part: f32| Color { A: (f32::from(ink.A) * part) as u8, ..ink };
        let floor = Self::floor(painter, &of, size, scale)?;
        let pens = |tiles: &theme::Tiles| -> Result<Pens> {
            // (What says nothing but its name says it lower.)
            let (weight, colour) = if tiles.tells() { (names, ink) } else { (small, fainter(if small > 400 { 0.9 } else { 0.785 })) };
            let mut name = written(px(tiles.text), weight, colour)?;
            if matches!(tiles.form, Form::Within | Form::Under) {
                // (A line less wide than its box: letters aren't cut, and don't touch its sides.)
                let room = (super::WIDE - 2.0 * theme.edge + theme.gap) / tiles.columns as f32 - theme.gap - if tiles.form == Form::Within { 9.0 } else { 1.0 };
                let mut wide = 0.0f32;
                for (tile, _) in Tile::ALL {
                    wide = wide.max(name.measure(&theme.cased(told(tile).1))?.0);
                }
                if wide > room * scale {
                    name = written((px(tiles.text) * room * scale / wide * 2.0).floor() / 2.0, weight, colour)?;
                }
            }
            Ok(Pens { sign: icons(px(tiles.icon), ink)?, name, state: written(px(tiles.state), rest, dim)? })
        };
        let tiles = [pens(&theme.wide)?, pens(&theme.small)?, pens(lumbak_core::panel::shelf(theme))?];
        Ok(Style {
            theme,
            scale,
            accent,
            shade,
            on: if of.flat { WHITE } else { crate::accent::ink(shade, crate::accent::WORDS) },
            card: tone(theme.card),
            line: tone(theme.line),
            tiles,
            name: written(px(13.0), names, ink)?,
            state: written(px(12.5), rest, dim)?,
            little: written(px(11.0), small, fainter(0.785))?,
            count: written(px(theme.sliders.count()), names, ink)?,
            slide: icons(px(theme.sliders.icon), ink)?,
            huge: written(px(46.0), if theme.weight == Weight::Heavy { 700 } else { 300 }, ink)?,
            title: written(px(19.0), names, ink)?,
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

    pub(super) fn tiles(&self, form: super::Form) -> &'static theme::Tiles {
        match form {
            super::Form::Wide => &self.theme.wide,
            super::Form::Small => &self.theme.small,
            super::Form::More => lumbak_core::panel::shelf(self.theme),
        }
    }

    /// How round the tiles of that kind are. (Those there are to add, no more than the theme's small ones.)
    pub(super) fn round_of(&self, form: super::Form) -> f32 {
        let round = self.tiles(form).round;
        if form == super::Form::More { round.min(self.theme.small.round) } else { round }
    }

    /// What is behind an icon in a circle: with no card under it, that is its card.
    pub fn circle(&self, tiles: &theme::Tiles) -> Color {
        if tiles.ground == Ground::Card { Color { A: 26, ..WHITE } } else { self.card }
    }

    /// With what a tile's icon, its name and how it is are written.
    pub(super) fn pens(&self, form: super::Form, tile: Tile, on: bool) -> [Text; 4] {
        let tiles = self.tiles(form);
        let pens = &self.tiles[match form {
            super::Form::Wide => 0,
            super::Form::Small => 1,
            super::Form::More => 2,
        }];
        // (What is written on the accent has its ink; and where only the words are lit, they have the accent.)
        let (over, sign, state) = match (on, tiles.lit) {
            (true, Lit::Box) => (Some(self.on), self.on, Color { A: 205, ..self.on }),
            (true, Lit::Icon) => (None, if tiles.circle > 0.0 { self.on } else { self.shade }, pens.state.colour()),
            (true, Lit::Words) => (None, self.shade, self.shade),
            _ => (None, self.icon(tile), pens.state.colour()),
        };
        // (Under its box, a name isn't on the accent.)
        let named = over.filter(|_| tiles.form != Form::Under);
        [pens.sign.tinted(sign), named.map_or(pens.name.clone(), |ink| pens.name.tinted(ink)), pens.state.tinted(state), over.map_or(self.mark.clone(), |ink| self.mark.tinted(ink))]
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
pub(super) fn rail(theme: &Theme, (scale, flat): (f32, bool), (w, h): (f32, f32)) -> Rail {
    let (px, sliders) = (|v: f32| (v * scale).round(), &theme.sliders);
    // (With no card its icon starts where all else does.)
    let inset = match sliders.ground {
        Ground::Card => px(sliders.pad),
        Ground::Group => px((sliders.pad - 4.0).max(0.0)),
        Ground::None => 0.0,
    };
    let (mid, soft) = (h / 2.0, if flat { 0.0 } else { 1.0 });
    let r = |side: f32| (px(sliders.round)).min(side / 2.0) * soft;
    // (Half a line of its number, and what its icon and its number take at the ends of a bar.)
    let (icon, line) = (sliders.icon, sliders.count() * 0.67);
    let (before, after) = (px(icon + 19.0), px(if sliders.form == Slide::Bar { sliders.count() * 2.6 + 10.0 } else { sliders.count() * 2.0 + 18.0 }));
    match sliders.form {
        Slide::Bar | Slide::Line | Slide::Ruler => {
            let thick = px(sliders.thick);
            let bar = Shape { x: inset + before, y: round((h - thick) / 2.0), w: w - 2.0 * inset - before - after, h: thick, r: if sliders.form == Slide::Ruler { 0.0 } else { r(thick) } };
            Rail { bar, sign: (inset + px(icon / 2.0 + 3.5), mid), count: (w - inset, mid), middle: false, caption: None }
        }
        Slide::Block => Rail { bar: Shape { x: 0.0, y: 0.0, w, h, r: r(h) }, sign: (round(h / 2.0).max(px(sliders.pad + icon / 2.0)), mid), count: (w - px(sliders.pad + 6.0), mid), middle: false, caption: None },
        Slide::Notches => {
            let top = inset + px(line.max(icon / 2.0));
            let thick = px(sliders.thick).min(h - top - px(line + 8.0) - inset);
            let bar = Shape { x: inset, y: h - thick - inset, w: w - 2.0 * inset, h: thick, r: 0.0 };
            Rail { bar, sign: (inset + px(icon / 2.0), top), count: (w - inset, top), middle: false, caption: Some((inset + px(icon + 9.0), top)) }
        }
        Slide::Dial => {
            let side = (h - px(38.0)).min(w - 2.0 * px(10.0));
            let bar = Shape { x: round((w - side) / 2.0), y: px(12.0), w: side, h: side, r: 0.0 };
            Rail { bar, sign: (w / 2.0, bar.y + side - px(icon / 2.0)), count: (w / 2.0, bar.y + side / 2.0 - px(1.0)), middle: true, caption: Some((w / 2.0, h - px(14.0))) }
        }
        // (Both as far from its round ends as the ends are round.)
        Slide::Pillar => Rail { bar: Shape { x: 0.0, y: 0.0, w, h, r: r(w) }, sign: (w / 2.0, h - round(w * 0.42).max(px(icon / 2.0 + 10.0))), count: (w / 2.0, round(w * 0.36).max(px(line + 8.0))), middle: true, caption: None },
    }
}

/// How thick the ring of a dial is.
pub(super) fn thickness(style: &Style) -> f32 {
    (style.theme.sliders.thick * style.scale).min(style.px(14.0))
}

/// The middle of the arrow of a tile that opens something, or of its mark.
pub(super) fn arrow_at(style: &Style, tiles: &theme::Tiles, at: Shape) -> (f32, f32) {
    let side = at.h.min(at.w);
    match tiles.form {
        Form::Beside => (at.x + at.w - style.px(tiles.pad + 10.0), at.y + at.h / 2.0),
        // (By the middle of its icon, as far in as that.)
        Form::Above => (at.x + at.w - style.px(tiles.pad + 5.0), at.y + style.px(tiles.pad + tiles.icon.max(tiles.circle) / 2.0)),
        Form::Line => (at.x + at.w - side.min(36.0) * 0.36, at.y + at.h / 2.0),
        _ => (at.x + at.w - side * 0.17, at.y + side * 0.17),
    }
}

/// How many of them go in that bar after the first, and how wide each is.
pub(super) fn steps(style: &Style, bar: Shape) -> (usize, f32) {
    let ruler = style.theme.sliders.form == Slide::Ruler;
    let (step, wide) = (style.px(if ruler { 6.0 } else { 7.0 }).max(3.0), style.px(if ruler { 1.4 } else { 4.0 }).max(1.0));
    (((bar.w - wide) / step).floor().max(1.0) as usize, wide)
}

/// The notches of a slider, or the ticks of a ruler, as far as `until`.
pub(super) fn notches(dc: &Context, style: &Style, bar: Shape, until: f32, ink: Color) -> Result<()> {
    let ruler = style.theme.sliders.form == Slide::Ruler;
    let (many, wide) = steps(style, bar);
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


/// A small picture of the panel in that theme, to choose it by: its cards, what is on in them, and where its icons and its words
/// are. (No letters: as small as they would be, nobody would read them.) `colours`: the user's own accent for it, and how much blacker it is.
pub(in crate::bar) fn picture(theme: &Theme, colours: (Hue, u8), accent: Rgb, at: Shape) -> Vec<(Shape, Color)> {
    let k = at.w / super::WIDE;
    let order: Vec<_> = theme.order.iter().copied().filter(|section| *section != lumbak_core::quick::Section::Foot).collect();
    let stand = if theme.sliders.form == Slide::Pillar { 4 } else { 0 };
    let lay = |rows: usize| {
        let asked = Asked { sections: &order, wide: 2, sliders: &[false; 2], mixer: false, themes: false, small: rows * theme.small.columns - stand, page: 0, edits: false, more: 0, shelf: 0, most: f32::MAX };
        lumbak_core::panel::lay(theme, super::WIDE, 1.0, &asked)
    };
    // (As many rows as there is room for, and one at the least; beside pillars, two.)
    let least = if stand > 0 { 2 } else { 1 };
    let laid = (least..=4).rev().map(lay).find(|laid| laid.high * k <= at.h + 0.5).unwrap_or_else(|| lay(least));

    let solid = |top: Color, under: Color| Color { A: 255, ..over(top, under) };
    let glass = Color { A: 255, R: 34, G: 38, B: 48 };
    let ground = blacker(theme.ground, colours.1).map_or(glass, |[a, b]| {
        let half = |n: usize| ((u16::from(a[n]) + u16::from(b[n])) / 2) as u8;
        solid(tone([half(0), half(1), half(2), half(3)]), glass)
    });
    let card = solid(tone(theme.card), ground);
    let shade = crate::accent::colour(match colours.0 {
        Hue::Own => theme.accent.unwrap_or(accent),
        Hue::Accent => accent,
        Hue::Fixed(own) => own,
    });
    let (ink, dim, on) = (tone(theme.ink), tone(theme.dim), crate::accent::ink(shade, crate::accent::WORDS));
    let lined = (theme.line_px > 0.0 && theme.line[3] > 0).then(|| solid(tone(theme.line), ground));

    let mut all = vec![(Shape { r: 26.0 * k, ..at }, ground)];
    // Something from the corner of a cell, as big as it is here, on whole pixels.
    let put = |cell: Place, p: Shape| {
        let (x, y) = ((at.x + (cell.x + p.x) * k).round(), (at.y + (cell.y + p.y) * k).round());
        let (w, h) = ((at.x + (cell.x + p.x + p.w) * k).round() - x, (at.y + (cell.y + p.y + p.h) * k).round() - y);
        Shape { x, y, w: w.max(1.0), h: h.max(1.0), r: (p.r * k).min(w / 2.0).min(h / 2.0).max(0.0) }
    };
    let whole = |cell: Place, r: f32| Shape { x: 0.0, y: 0.0, w: cell.w, h: cell.h, r };
    let carded = |all: &mut Vec<_>, s: Shape| {
        if let Some(line) = lined {
            let px = (theme.line_px * k).max(1.0);
            all.push((s, line));
            all.push((Shape { x: s.x + px, y: s.y + px, w: s.w - 2.0 * px, h: s.h - 2.0 * px, r: (s.r - px).max(0.0) }, card));
        } else {
            all.push((s, card));
        }
    };
    // A line of letters: as high as the small ones are.
    let words = |p: Place| Shape { x: p.x, y: p.y + p.h * 0.28, w: p.w, h: p.h * 0.5, r: p.h };
    let sign = |p: Place| Shape { x: p.x + p.w * 0.1, y: p.y + p.h * 0.1, w: p.w * 0.8, h: p.h * 0.8, r: p.w * 0.3 };
    for (what, cell) in laid.places {
        if (cell.y + cell.h) * k > at.h {
            continue;
        }
        match what {
            What::Status => {
                let high = if theme.status == theme::Status::Number { 34.0 } else { 10.0 };
                all.push((put(cell, Shape { x: 0.0, y: 6.0, w: high * 2.1, h: high, r: high * 0.3 }), ink));
            }
            What::Under(section) => {
                let r = if section == lumbak_core::quick::Section::Sliders { theme.sliders.round } else { theme.tiles(section == lumbak_core::quick::Section::Wide).round };
                carded(&mut all, put(cell, whole(cell, r)));
            }
            What::Wide(n) | What::Small(n) => {
                let wide = matches!(what, What::Wide(_));
                let (tiles, lit) = (theme.tiles(wide), n == if wide { 0 } else { 1 });
                let face = tiles.face((cell.w, cell.h), [(tiles.icon, tiles.icon), (tiles.text * 3.6, tiles.text * 1.33), (tiles.state * 2.6, tiles.state * 1.33)], false, 1.0);
                let of = |p: Place, r: f32| Shape { x: p.x, y: p.y, w: p.w, h: p.h, r };
                if tiles.ground == Ground::Card {
                    carded(&mut all, put(cell, of(face.own, tiles.round)));
                }
                if let Some(circle) = face.circle {
                    all.push((put(cell, of(circle, f32::MAX)), if tiles.ground == Ground::Card { Color { A: 26, ..WHITE } } else { card }));
                }
                if lit && (tiles.lit == Lit::Box || tiles.lit == Lit::Icon && face.circle.is_some()) {
                    all.push((put(cell, of(face.lit, if face.circle.is_some() && tiles.lit == Lit::Icon { f32::MAX } else { tiles.round })), shade));
                }
                let (icon, name, state) = match tiles.lit {
                    Lit::Box if lit => (on, on, Color { A: 160, ..on }),
                    Lit::Icon if lit => (if face.circle.is_some() { on } else { shade }, ink, dim),
                    Lit::Words if lit => (shade, ink, shade),
                    _ => (theme.icons.get(n % theme.icons.len().max(1)).map_or(ink, |own| crate::accent::colour(*own)), ink, dim),
                };
                all.push((put(cell, sign(face.sign)), icon));
                if tiles.form != Form::Icon {
                    all.push((put(cell, words(face.name)), if tiles.tells() { name } else { Color { A: (f32::from(name.A) * 0.8) as u8, ..name } }));
                }
                if tiles.tells() {
                    all.push((put(cell, words(face.state)), state));
                }
            }
            What::Slider(n) => {
                let (sliders, part) = (&theme.sliders, [0.45, 0.72][n % 2]);
                let (rail, lit) = (rail(theme, (1.0, false), (cell.w, cell.h)), sliders.fill.map_or(shade, tone));
                let rest = solid(tone(sliders.rest), if sliders.ground == Ground::None { ground } else { card });
                let inside = matches!(sliders.form, Slide::Block | Slide::Pillar);
                if sliders.ground == Ground::Card && !inside {
                    carded(&mut all, put(cell, whole(cell, sliders.round)));
                }
                let bar = rail.bar;
                match sliders.form {
                    Slide::Dial => {
                        // (Dots so close together that they are a ring.)
                        const DOTS: usize = 40;
                        let (thick, r) = (sliders.thick.max(1.6 / k), bar.w / 2.0);
                        for dot in 0..=DOTS {
                            let far = dot as f32 / DOTS as f32;
                            let (sin, cos) = ((far * 270.0 - 135.0).to_radians()).sin_cos();
                            let (x, y) = (cell.x + bar.x + r + (r - thick / 2.0) * sin, cell.y + bar.y + r - (r - thick / 2.0) * cos);
                            let side = thick * k;
                            all.push((Shape { x: at.x + x * k - side / 2.0, y: at.y + y * k - side / 2.0, w: side, h: side, r: side / 2.0 }, if far <= part { lit } else { rest }));
                        }
                    }
                    Slide::Notches | Slide::Ruler => {
                        // (Fewer than there are: as close, they would be one.)
                        let many = (bar.w * k / 4.0).floor().max(4.0);
                        for n in 0..=many as usize {
                            let high = if sliders.form == Slide::Ruler && n % 4 != 0 { bar.h * 0.55 } else { bar.h };
                            let one = put(cell, Shape { x: bar.x + (bar.w - 2.0 / k) * n as f32 / many, y: bar.y + (bar.h - high) / 2.0, w: 2.0 / k, h: high, r: 0.0 });
                            all.push((one, if n as f32 / many <= part { lit } else { rest }));
                        }
                    }
                    Slide::Pillar => {
                        // (Its fill is straight at its top and round at its foot: the bare part goes over it.)
                        all.push((put(cell, bar), rest));
                        all.push((put(cell, Shape { y: bar.y + bar.h * (1.0 - part), h: bar.h * part, ..bar }), lit));
                    }
                    _ => {
                        all.push((put(cell, bar), rest));
                        all.push((put(cell, Shape { w: bar.w * part, ..bar }), lit));
                    }
                }
                let icon = sliders.icon;
                all.push((put(cell, sign(Place { x: rail.sign.0 - icon / 2.0, y: rail.sign.1 - icon / 2.0, w: icon, h: icon })), if inside { crate::accent::ink(lit, crate::accent::SIGNS) } else { ink }));
                let (wide, high) = (sliders.count() * 1.1, sliders.count() * 1.33);
                all.push((put(cell, words(Place { x: rail.count.0 - if rail.middle { wide / 2.0 } else { wide }, y: rail.count.1 - high / 2.0, w: wide, h: high })), ink));
            }
            _ => {}
        }
    }
    all
}
