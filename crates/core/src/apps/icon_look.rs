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
mod tests {
    use super::*;

    const RED: Tint = Tint::Fixed([255, 0, 0]);
    const ACCENT: Rgb = [0, 120, 215];

    /// A `side` px square of one pixel.
    fn square(side: u32, pixel: [u8; 4]) -> Vec<u8> {
        pixel.repeat((side * side) as usize)
    }

    fn at(bgra: &[u8], px: u32, x: u32, y: u32) -> [u8; 4] {
        bgra[((y * px + x) * 4) as usize..][..4].try_into().unwrap()
    }

    #[test]
    fn no_look_is_the_same_pixels() {
        let icon: Vec<u8> = (0..16 * 16).flat_map(|i| [i as u8 / 2, 10, 20, 200]).collect();
        assert_eq!(IconLook::default().dress(ACCENT, 16, (16, 16), &icon), icon);
    }

    #[test]
    fn a_tint_keeps_what_is_clear() {
        let look = IconLook { tint: RED, ..Default::default() };
        let icon = [[0, 0, 0, 0], [40, 40, 40, 100], [0, 0, 0, 255], [9, 9, 9, 9]].concat();
        let alphas: Vec<u8> = look.dress(ACCENT, 2, (2, 2), &icon).chunks(4).map(|p| p[3]).collect();
        assert_eq!(alphas, [0, 100, 255, 9]);
    }

    #[test]
    fn a_tint_paints_what_has_colour_and_leaves_the_greys() {
        let look = IconLook { tint: RED, ..Default::default() };
        let dress = |pixel: [u8; 4]| look.dress(ACCENT, 1, (1, 1), &pixel);
        // White, black and a grey, as they were; a blue is that red; and a dark blue, a dark red.
        for grey in [[255; 4], [0, 0, 0, 255], [90, 90, 90, 255], [40, 40, 40, 80]] {
            assert_eq!(dress(grey), grey);
        }
        assert_eq!([dress([255, 0, 0, 255]), dress([100, 0, 0, 255])], [vec![0, 0, 255, 255], vec![0, 0, 100, 255]]);
    }

    #[test]
    fn a_colour_goes_round_the_wheel_and_back() {
        for colour in [[1.0, 0.0, 0.0], [0.2, 0.9, 0.4], [0.1, 0.3, 0.8], [0.9, 0.2, 0.7], [0.5; 3], [0.0; 3]] {
            let (h, s, v) = hsv(colour);
            assert!(rgb(h, s, v).iter().zip(colour).all(|(a, b)| (a - b).abs() < 1e-4), "{colour:?}");
        }
    }

    #[test]
    fn a_faint_tint_is_close_to_the_icon() {
        let (look, icon) = (IconLook { tint: RED, strength: FAINTEST, ..Default::default() }, [200, 100, 50, 255]);
        let dressed = look.dress(ACCENT, 1, (1, 1), &icon);
        assert!(dressed != icon && dressed.iter().zip(icon).all(|(a, b)| a.abs_diff(b) <= 26), "{dressed:?}");
    }

    #[test]
    fn no_pixel_is_brighter_than_it_is_solid() {
        let look = IconLook { tint: Tint::Fixed([255; 3]), plate: Tint::Fixed(LIGHT), border: Tint::Fixed([255; 3]), glow: 90, ..Default::default() };
        let dressed = look.dress(ACCENT, 32, (22, 22), &square(22, [77, 77, 77, 77]));
        assert!(dressed.chunks(4).all(|p| p[..3].iter().all(|v| *v <= p[3])));
    }

    #[test]
    fn a_plate_is_a_square_with_clear_corners() {
        let look = IconLook { plate: Tint::Accent, ..Default::default() };
        let dressed = look.dress(ACCENT, 32, (0, 0), &[]);
        let corners = [(0, 0), (31, 0), (0, 31), (31, 31)].map(|(x, y)| at(&dressed, 32, x, y)[3]);
        let inside = [(16, 0), (0, 16), (31, 16), (16, 31), (4, 4), (16, 16)].map(|(x, y)| at(&dressed, 32, x, y));
        assert_eq!((corners, inside), ([0; 4], [[215, 120, 0, 255]; 6]));
    }

    const NEON: IconLook = IconLook { plate: Tint::Fixed(DARK), border: RED, glow: 100, ..IconLook::NONE };

    #[test]
    fn a_border_is_along_the_plates_edge_and_inside_it() {
        let look = IconLook { glow: 0, thick: 10, ..NEON };
        let dressed = look.dress(ACCENT, 40, (0, 0), &[]);
        let across: Vec<_> = [0, 3, 4, 20, 35, 36, 39].map(|x| at(&dressed, 40, x, 20)).into();
        let (red, dark) = ([0, 0, 255, 255], [46, 34, 30, 255]);
        assert_eq!((across, at(&dressed, 40, 0, 0)), (vec![red, red, dark, dark, dark, red, red], [0; 4]));
    }

    #[test]
    fn without_a_plate_there_is_no_border_and_no_glow() {
        let (look, icon) = (IconLook { plate: Tint::Own, ..NEON }, square(16, [9, 9, 9, 200]));
        assert!(look.is_plain() && look.whole(16) == 16 && look.dress(ACCENT, 16, (16, 16), &icon) == icon);
    }

    #[test]
    fn a_glow_is_outside_and_the_plate_stays_as_big() {
        let (px, whole) = (40, NEON.whole(40));
        let (lit, not) = (NEON.dress(ACCENT, px, (0, 0), &[]), IconLook { glow: 0, ..NEON }.dress(ACCENT, px, (0, 0), &[]));
        let out = (whole - px) / 2;
        // In its place, and to its edge, the same plate; out of it, the border's colour, less and less, to nothing.
        assert!((0..px).all(|x| at(&lit, whole, out + x, whole / 2) == at(&not, px, x, px / 2)));
        let light: Vec<[u8; 4]> = (0..out).map(|x| at(&lit, whole, x, whole / 2)).collect();
        assert!(light.is_sorted_by(|a, b| a[3] < b[3]) && light.iter().all(|p| p[0] == 0 && p[1] == 0 && p[2] == p[3]), "{light:?}");
        assert!(light[0][3] < 5 && (130..200).contains(&light[out as usize - 1][3]), "{light:?}");
        assert_eq!([(0, 0), (whole - 1, 0)].map(|(x, y)| at(&lit, whole, x, y)), [[0; 4]; 2]);
    }

    #[test]
    fn a_fainter_glow_is_the_same_one_with_less_light() {
        let faint = IconLook { glow: 50, ..NEON };
        let (one, half) = (NEON.dress(ACCENT, 40, (0, 0), &[]), faint.dress(ACCENT, 40, (0, 0), &[]));
        let of = |bgra: &[u8]| at(bgra, NEON.whole(40), 8, 30)[3];
        assert!(faint.whole(40) == NEON.whole(40) && of(&half).abs_diff(of(&one) / 2) <= 1);
    }

    #[test]
    fn the_corners_go_from_a_square_to_a_circle() {
        let seen = |round| {
            let dressed = IconLook { plate: Tint::Fixed(LIGHT), round, ..Default::default() }.dress(ACCENT, 40, (0, 0), &[]);
            dressed.chunks(4).map(|p| p[3] as f32 / 255.0).sum::<f32>()
        };
        assert!(seen(0) == 1600.0 && (seen(100) - 400.0 * std::f32::consts::PI).abs() < 4.0);
    }

    #[test]
    fn a_colour_picked_is_that_colour() {
        for colour in [[0, 0, 0], [255, 255, 255], [18, 200, 99], [255, 0, 1], [124, 92, 255]] {
            assert_eq!(mixed(picked(colour)), colour);
        }
    }

    #[test]
    fn a_look_goes_in_a_line_and_comes_back() {
        let look = IconLook { tint: Tint::Accent, strength: 35, plate: Tint::Fixed(LIGHT), round: 0, border: RED, thick: 9, glow: 70, scale: 80 };
        assert_eq!([look, IconLook::NONE].map(|look| IconLook::from_line(&look.line())), [look, IconLook::NONE]);
        let odd = IconLook::from_line("tint=mauve plate=wood size=5 strength=-3 width=99 what glow=many border=#00ff00");
        assert_eq!(odd, IconLook { border: Tint::Fixed([0, 255, 0]), thick: THICK, scale: SMALLEST, ..IconLook::NONE });
    }

    #[test]
    fn a_smaller_icon_is_in_the_middle() {
        let look = IconLook { scale: SMALLEST, ..Default::default() };
        let side = look.side(20);
        let dressed = look.dress(ACCENT, 20, (side, side), &square(side, [255; 4]));
        let seen = |n: u32| (at(&dressed, 20, n, 10)[3], at(&dressed, 20, 10, n)[3]);
        assert_eq!((side, [3, 4, 15, 16].map(seen)), (12, [(0, 0), (255, 255), (255, 255), (0, 0)]));
    }

    #[test]
    fn whatever_the_size_the_icon_stands_on_whole_pixels() {
        for (px, scale, plate) in (1..=96).flat_map(|px| (SMALLEST..=100).flat_map(move |scale| [Tint::Own, Tint::Fixed(DARK)].map(|plate| (px, scale, plate)))) {
            let look = IconLook { scale, plate, ..Default::default() };
            let (side, outer) = (look.side(px), look.outer(px));
            assert!(side >= 1 && side <= outer && outer <= px && (px - side) % 2 == 0 && (px - outer) % 2 == 0, "{px} {scale}: {side} in {outer}");
        }
    }

    #[test]
    fn a_colour_is_written_and_read_back() {
        for tint in [Tint::Own, Tint::Accent, Tint::Fixed([1, 0xAB, 255])] {
            assert_eq!(Tint::parse(&tint.text()), tint);
        }
        assert_eq!(["red", "#fff", "#+12345", "#12345ñ", "#1234567"].map(Tint::parse), [Tint::Own; 5]);
    }

    #[test]
    fn a_plate_saved_by_its_old_name_is_the_one_it_was() {
        let were = ["", "none", "dark", "light", "accent", "#5fd6a8"].map(Tint::parse_plate);
        assert_eq!(were, [Tint::Own, Tint::Own, Tint::Fixed([30, 34, 46]), Tint::Fixed([242, 244, 248]), Tint::Accent, Tint::Fixed([95, 214, 168])]);
        assert_eq!(IconLook::from_line("plate=dark size=80"), IconLook { plate: Tint::Fixed(DARK), scale: 80, ..IconLook::NONE });
    }

    #[test]
    fn a_plate_is_of_any_colour() {
        let look = IconLook { plate: Tint::Fixed([1, 2, 3]), ..Default::default() };
        assert_eq!(at(&look.dress(ACCENT, 32, (0, 0), &[]), 32, 16, 16), [3, 2, 1, 255]);
    }
}
