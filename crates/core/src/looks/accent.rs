//! The accent: the colour of what is on or chosen. Lumbak's own blue, Windows', or one of the user's.
use crate::icon_look::{Rgb, Tint};

/// Lumbak's own.
pub const OWN: Rgb = [122, 162, 247];

/// The ready ones: all read well on the dark panels (more than 5 to 1), and take white words (more than 2.8).
pub const PRESETS: [Rgb; 7] = [[56, 152, 236], [20, 160, 150], [60, 166, 96], [214, 134, 30], [232, 104, 92], [224, 100, 164], [156, 122, 240]];

pub const WHITE: Rgb = [255; 3];
/// The ink for what is too light for white: the panels' own dark.
pub const DARK: Rgb = [22, 26, 34];
/// White words stay while they stand out this much. Lumbak's blue is at 2.52: they were always white on it.
pub const WORDS: f32 = 2.5;
/// A small sign in a circle wants more: it is dark on lumbak's blue, and white on Windows' (4.5).
pub const SIGNS: f32 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    #[default]
    Own,
    /// Windows' own, whatever it is.
    Windows,
    Fixed(Rgb),
}

impl Accent {
    /// As the settings have it: "default", "windows" or "#rrggbb". Anything else is lumbak's own.
    pub fn parse(text: &str) -> Accent {
        match Tint::parse(text) {
            _ if text == "windows" => Accent::Windows,
            Tint::Fixed(colour) => Accent::Fixed(colour),
            _ => Accent::Own,
        }
    }

    pub fn text(self) -> String {
        match self {
            Accent::Own => "default".into(),
            Accent::Windows => "windows".into(),
            Accent::Fixed(colour) => Tint::Fixed(colour).text(),
        }
    }

    /// The colour itself, with Windows' being `windows`.
    pub fn colour(self, windows: Rgb) -> Rgb {
        match self {
            Accent::Own => OWN,
            Accent::Windows => windows,
            Accent::Fixed(colour) => colour,
        }
    }
}

/// How bright a colour is to the eye, 0 to 1.
fn bright([r, g, b]: Rgb) -> f32 {
    let line = |part: u8| {
        let part = f32::from(part) / 255.0;
        if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * line(r) + 0.7152 * line(g) + 0.0722 * line(b)
}

/// How much one stands out on the other: 1 (not at all) to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (bright(a), bright(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// What to write with on `on`: white while it stands out by `least` ([`WORDS`], [`SIGNS`]), else dark.
pub fn ink(on: Rgb, least: f32) -> Rgb {
    if contrast(WHITE, on) >= least { WHITE } else { DARK }
}

/// `part` of the way from one to the other.
fn between(from: Rgb, to: Rgb, part: f32) -> Rgb {
    std::array::from_fn(|n| (f32::from(from[n]) + (f32::from(to[n]) - f32::from(from[n])) * part).round() as u8)
}

/// The two shades a flat bar has of a colour of the user's, as Windows makes them of its own: what is filled, dark enough
/// for the white words on it, and the lighter one for lines and links on the dark.
pub fn shades(colour: Rgb) -> (Rgb, Rgb) {
    let filled = (0..=20).map(|step| between(colour, [0; 3], step as f32 / 20.0)).find(|c| contrast(WHITE, *c) >= WORDS).unwrap_or_default();
    (filled, between(colour, WHITE, 0.45))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The darkest a panel gets.
    const PANEL: Rgb = [18, 20, 28];

    #[test]
    fn it_is_read_strictly_and_written_back() {
        for (text, is) in [("default", Accent::Own), ("windows", Accent::Windows), ("#14a096", Accent::Fixed([20, 160, 150]))] {
            assert_eq!((Accent::parse(text), is.text().as_str()), (is, text));
        }
        assert_eq!(Accent::parse("#14A096"), Accent::Fixed([20, 160, 150]));
        for wrong in ["", "accent", "Windows", "14a096", "#14a09", "#14a0966", "#+4a096", "#14a09g", "#ñaaaa", "red"] {
            assert_eq!(Accent::parse(wrong), Accent::Own, "{wrong}");
        }
    }

    #[test]
    fn windows_is_whatever_windows_has() {
        assert_eq!([Accent::Own, Accent::Windows, Accent::Fixed([1, 2, 3])].map(|a| a.colour([9, 9, 9])), [OWN, [9, 9, 9], [1, 2, 3]]);
    }

    #[test]
    fn the_ready_ones_read_on_the_dark_and_under_white() {
        for colour in PRESETS {
            let (white, panel) = (contrast(WHITE, colour), contrast(colour, PANEL));
            println!("{} white {white:.2} panel {panel:.2}", Tint::Fixed(colour).text());
            assert!(white > 2.8 && panel > 5.0, "{colour:?}: {white} {panel}");
        }
    }

    /// As it was painted before there was a choice; and dark once white is lost.
    #[test]
    fn the_ink_is_white_until_it_is_lost() {
        assert!((contrast(WHITE, [0; 3]) - 21.0).abs() < 0.01);
        assert_eq!((ink(OWN, WORDS), ink(OWN, SIGNS), ink([0, 120, 215], SIGNS)), (WHITE, DARK, WHITE));
        for light in [[255, 255, 255], [255, 230, 0], [160, 230, 160]] {
            assert_eq!(ink(light, WORDS), DARK);
            assert!(contrast(DARK, light) > 7.0);
        }
    }

    #[test]
    fn whatever_the_colour_a_flat_bar_can_write_on_it() {
        assert_eq!(shades([0, 120, 215]).0, [0, 120, 215]);
        for colour in [WHITE, [255, 230, 0], [0; 3], OWN].into_iter().chain(PRESETS) {
            let (filled, light) = shades(colour);
            assert!(contrast(WHITE, filled) >= WORDS && contrast(light, PANEL) > 3.0, "{colour:?}: {filled:?} {light:?}");
        }
    }
}
