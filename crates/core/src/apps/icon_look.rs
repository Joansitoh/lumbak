//! The look given to the bar's icons, all of them in one go, or one app's by itself: one colour with their shading
//! kept; a plate behind, with a border that may glow; and a smaller size. Only pixels are made here: who reads the icon
//! asks [`IconLook::side`] how big it is wanted, so that nothing is scaled twice.
//!
//! A glow goes outside the plate, so the picture it makes is bigger than the icon's place ([`IconLook::whole`]) and
//! hangs out of it evenly: an icon keeps its size when it is lit.

pub type Rgb = [u8; 3];

/// The colour the icons are drawn in, or that of their plate or of its border.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tint {
    /// Their own colours; no plate; no border.
    #[default]
    Own,
    /// Lumbak's accent, whatever it is.
    Accent,
    Fixed(Rgb),
}

/// The two plates offered beside the colours.
pub const DARK: Rgb = [30, 34, 46];
pub const LIGHT: Rgb = [242, 244, 248];

impl Tint {
    /// A plate's colour as the settings have it: as any other, or by the two names it had before it could be any.
    pub fn parse_plate(text: &str) -> Tint {
        match text {
            "dark" => Tint::Fixed(DARK),
            "light" => Tint::Fixed(LIGHT),
            _ => Tint::parse(text),
        }
    }

    /// As the settings have it: "", "accent" or "#rrggbb". Anything else is no colour.
    pub fn parse(text: &str) -> Tint {
        let fixed = |hex: &str| {
            let whole = hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit());
            let [_, r, g, b] = u32::from_str_radix(hex, 16).ok().filter(|_| whole)?.to_be_bytes();
            Some(Tint::Fixed([r, g, b]))
        };
        if text == "accent" { Tint::Accent } else { text.strip_prefix('#').and_then(fixed).unwrap_or_default() }
    }

    pub fn text(self) -> String {
        match self {
            Tint::Own => String::new(),
            Tint::Accent => "accent".into(),
            Tint::Fixed([r, g, b]) => format!("#{r:02x}{g:02x}{b:02x}"),
        }
    }

    /// The colour itself, with the accent being `accent`.
    pub fn colour(self, accent: Rgb) -> Option<Rgb> {
        match self {
            Tint::Own => None,
            Tint::Accent => Some(accent),
            Tint::Fixed(colour) => Some(colour),
        }
    }
}

/// The least the colour's strength and the icons' size can be, in hundredths. (The most is 100.)
pub const FAINTEST: u8 = 10;
pub const SMALLEST: u8 = 60;
/// The least and the most a border takes of its plate, in hundredths. (The most stops short of the icon.)
pub const THIN: u8 = 2;
pub const THICK: u8 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconLook {
    pub tint: Tint,
    /// How much of that colour, in hundredths: the rest is the icon's own.
    pub strength: u8,
    /// The rounded square behind each icon.
    pub plate: Tint,
    /// How round the plate's corners are, in hundredths: from a square to a circle.
    pub round: u8,
    /// The line along the plate's edge, and how much of the plate it takes, in hundredths.
    pub border: Tint,
    pub thick: u8,
    /// How strong the border's glow is, in hundredths.
    pub glow: u8,
    /// Of the icon's whole size, in hundredths.
    pub scale: u8,
}

impl Default for IconLook {
    fn default() -> Self {
        Self::NONE
    }
}

/// On a plate the icon is this much of it. (v1's.)
const INSIDE: f32 = 0.68;
/// How far a glow reaches out of the icon's place, of its size: what the bar has free around an icon.
const REACH: f32 = 0.25;
/// How much of the colour the strongest glow has beside the border: less than the line itself, to tell it from it.
const BRIGHT: f32 = 0.7;

impl IconLook {
    pub const NONE: IconLook = IconLook { tint: Tint::Own, strength: 100, plate: Tint::Own, round: 44, border: Tint::Own, thick: 6, glow: 0, scale: 100 };

    /// It changes nothing. (A strength with no colour is nothing, nor is a border with no plate.)
    pub fn is_plain(&self) -> bool {
        (self.tint, self.plate, self.scale) == (Tint::Own, Tint::Own, 100)
    }

    pub fn uses_accent(&self) -> bool {
        self.tint == Tint::Accent || self.plate == Tint::Accent || self.plate != Tint::Own && self.border == Tint::Accent
    }

    /// With each number within what it can be.
    pub fn within(self) -> IconLook {
        IconLook { strength: self.strength.clamp(FAINTEST, 100), round: self.round.min(100), thick: self.thick.clamp(THIN, THICK), glow: self.glow.min(100), scale: self.scale.clamp(SMALLEST, 100), ..self }
    }

    /// In a line, for one app's own look; and back. What a line doesn't say, or says wrong, is as in no look.
    pub fn line(&self) -> String {
        let IconLook { tint, strength, plate, round, border, thick, glow, scale } = self;
        format!("tint={} strength={strength} plate={} corners={round} border={} width={thick} glow={glow} size={scale}", tint.text(), plate.text(), border.text())
    }

    pub fn from_line(line: &str) -> IconLook {
        let mut look = IconLook::NONE;
        for (key, value) in line.split_whitespace().filter_map(|word| word.split_once('=')) {
            let number = |was| value.parse().unwrap_or(was);
            match key {
                "tint" => look.tint = Tint::parse(value),
                "strength" => look.strength = number(look.strength),
                "plate" => look.plate = Tint::parse_plate(value),
                "corners" => look.round = number(look.round),
                "border" => look.border = Tint::parse(value),
                "width" => look.thick = number(look.thick),
                "glow" => look.glow = number(look.glow),
                "size" => look.scale = number(look.scale),
                _ => {}
            }
        }
        look.within()
    }

    /// Of `whole` px this much of `px`, on the same whole px around the middle.
    fn part(px: u32, share: f32) -> u32 {
        let side = (px as f32 * share).round() as u32;
        (side + (px - side.min(px)) % 2).clamp(1, px.max(1))
    }

    /// The plate's side for an icon of `px`; or, with none, the icon's.
    fn outer(&self, px: u32) -> u32 {
        Self::part(px, self.scale as f32 / 100.0)
    }

    /// How big the icon itself has to be read, for [`IconLook::dress`] to give one of `px`.
    pub fn side(&self, px: u32) -> u32 {
        let share = if self.plate == Tint::Own { 1.0 } else { INSIDE };
        Self::part(px, self.scale as f32 / 100.0 * share)
    }

    /// How far the glow goes out of a place of `px`, at each side. Nothing without a border to glow, or its plate.
    fn reach(&self, px: u32) -> u32 {
        let glows = self.plate != Tint::Own && self.border != Tint::Own && self.glow > 0;
        if glows { ((px as f32 * REACH).round() as u32).max(1) } else { 0 }
    }

    /// The side of the picture [`IconLook::dress`] makes for a place of `px`: that, or more if it glows. It is shown at
    /// that size, its middle on the place's.
    pub fn whole(&self, px: u32) -> u32 {
        px + 2 * self.reach(px)
    }

    /// The icon with this look for a place of `px`, [`IconLook::whole`] square: `bgra` is it as read, `w` x `h` and no
    /// bigger than the place. Both are premultiplied, in rows from the top.
    pub fn dress(&self, accent: Rgb, px: u32, (w, h): (u32, u32), bgra: &[u8]) -> Vec<u8> {
        let whole = self.whole(px);
        let mut out = vec![0; (whole * whole * 4) as usize];
        if let Some(colour) = self.plate.colour(accent) {
            let (side, reach) = (self.outer(px) as f32, self.reach(px) as f32);
            let round = side * self.round as f32 / 200.0;
            let border = self.border.colour(accent);
            let thick = if border.is_some() { side * self.thick as f32 / 100.0 } else { 0.0 };
            let line = border.unwrap_or(colour);
            for (i, to) in (0..).zip(out.as_chunks_mut::<4>().0) {
                let out = outside(i % whole, i / whole, whole as f32, side, round);
                let (plate, inner) = (covered(out), covered(out + thick));
                // (Under the plate's edge, as light behind it.)
                let lit = if reach > 0.0 { left_of(out / reach) * BRIGHT * self.glow as f32 / 100.0 * (1.0 - plate) } else { 0.0 };
                let part = |n: usize| (colour[n] as f32 * inner + line[n] as f32 * (plate - inner + lit)).round() as u8;
                *to = [part(2), part(1), part(0), (255.0 * (plate + lit)).round() as u8];
            }
        }
        let tint = self.tint.colour(accent);
        let (left, top) = (whole.saturating_sub(w) / 2, whole.saturating_sub(h) / 2);
        for y in 0..h.min(whole) {
            for x in 0..w.min(whole) {
                let from = &bgra[((y * w + x) * 4) as usize..][..4];
                let icon = [from[0], from[1], from[2], from[3]];
                let icon = tint.map_or(icon, |colour| tinted(icon, colour, self.strength as f32 / 100.0));
                let to = &mut out[(((y + top) * whole + x + left) * 4) as usize..][..4];
                let behind = 255 - icon[3] as u32;
                for (to, icon) in to.iter_mut().zip(icon) {
                    *to = (icon as u32 + (*to as u32 * behind + 127) / 255).min(255) as u8;
                }
            }
        }
        out
    }
}

/// `strength` of the way from what the pixel is to that pixel in `colour`: its hue becomes the colour's as much as the
/// pixel has colour. White, black and greys stay as they are, so a letter, a rim or a shadow is not painted over; a
/// full colour takes the colour's saturation and brightness too. (v1's "only the coloured parts", here always.)
fn tinted([b, g, r, a]: [u8; 4], colour: Rgb, strength: f32) -> [u8; 4] {
    if a == 0 {
        return [0; 4];
    }
    let seen = a as f32;
    let (_, s, v) = hsv([r, g, b].map(|c| (c as f32 / seen).min(1.0)));
    let (hue, ts, tv) = hsv(colour.map(|c| c as f32 / 255.0));
    let [nr, ng, nb] = rgb(hue, ts * s, v * (1.0 - s + s * tv));
    let mix = |from: u8, to: f32| (from as f32 + (to * seen - from as f32) * strength).round().clamp(0.0, seen) as u8;
    [mix(b, nb), mix(g, ng), mix(r, nr), a]
}

/// A colour's hue (0 to 6 around the wheel), how much colour it has and how bright it is; and back.
fn hsv([r, g, b]: [f32; 3]) -> (f32, f32, f32) {
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let span = most - least;
    if span <= f32::EPSILON {
        return (0.0, 0.0, most);
    }
    let hue = if most == r { ((g - b) / span).rem_euclid(6.0) } else if most == g { (b - r) / span + 2.0 } else { (r - g) / span + 4.0 };
    (hue, span / most, most)
}

fn rgb(hue: f32, s: f32, v: f32) -> [f32; 3] {
    let part = |n: f32| {
        let k = (n + hue).rem_euclid(6.0);
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    [part(5.0), part(3.0), part(1.0)]
}

/// A colour as one is picked: its hue (0 to 1 around the wheel), how much colour it has and how bright it is; and back.
pub fn picked(colour: Rgb) -> (f32, f32, f32) {
    let (hue, s, v) = hsv(colour.map(|c| c as f32 / 255.0));
    (hue / 6.0, s, v)
}

pub fn mixed((hue, s, v): (f32, f32, f32)) -> Rgb {
    rgb(hue * 6.0, s, v).map(|c| (c * 255.0).round() as u8)
}

/// How far the middle of that pixel is outside a square of `side` with corners of `round`, in the middle of one of `px`
/// (inside, less than nothing).
fn outside(x: u32, y: u32, px: f32, side: f32, round: f32) -> f32 {
    let straight = side / 2.0 - round;
    let from = |v: u32| (v as f32 + 0.5 - px / 2.0).abs() - straight;
    let (x, y) = (from(x), from(y));
    x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - round
}

/// How much of a pixel so far outside of a shape is covered by it.
pub(crate) fn covered(out: f32) -> f32 {
    (0.5 - out).clamp(0.0, 1.0)
}

/// What is left of a glow so far out, of its reach: fast at first and then slowly, as light goes.
fn left_of(out: f32) -> f32 {
    (1.0 - out).clamp(0.0, 1.0).powi(2)
}

#[cfg(test)]
mod tests;
