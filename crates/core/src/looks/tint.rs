//! Colours made out of others: red, green, blue. For a look whose tiles take theirs from the icons and whose panels
//! take it from the accent (docs/WINDOWS81.md), with white words on all of them.

type Rgb = [u8; 3];

/// How much light a colour gives, 0 to 1 (WCAG's relative luminance).
fn light(of: Rgb) -> f32 {
    let line = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * line(of[0]) + 0.7152 * line(of[1]) + 0.0722 * line(of[2])
}

/// How well white reads on it: 1 is not at all, 21 is on black.
pub fn contrast(of: Rgb) -> f32 {
    1.05 / (light(of) + 0.05)
}

/// So much of `to` in it, 0 to 1.
pub fn mix(of: Rgb, to: Rgb, much: f32) -> Rgb {
    std::array::from_fn(|i| (f32::from(of[i]) + (f32::from(to[i]) - f32::from(of[i])) * much).round() as u8)
}

/// It, or as much darker as it takes for white to stand out on it by `least`.
fn darkened(of: Rgb, least: f32) -> Rgb {
    (0..=50).map(|n| mix(of, [0; 3], n as f32 / 50.0)).find(|c| contrast(*c) >= least).unwrap_or_default()
}

/// It, or as much darker as it takes for white words to be read on it.
pub fn readable(of: Rgb) -> Rgb {
    darkened(of, 4.5)
}

/// The shade of it that our glass takes. All that is written there is white, and some of it is only two thirds of a white:
/// for that to be read too it is darker than white by itself asks for.
// ponytail: no light bar. That takes a dark ink for all that is written and drawn on the bar and on its panels.
pub fn ground(of: Rgb) -> Rgb {
    darkened(of, 7.0)
}

/// What all of our glass is dyed with: the bar's, and that of what comes out of it. It is said once, and each thing makes its
/// own tint of it: they are of one stuff, and yet a panel lets less through than a pill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dye {
    /// None: each thing has its own.
    colour: Option<Rgb>,
    /// How much it covers, 0 to 100.
    strength: u8,
}

impl Default for Dye {
    fn default() -> Self {
        Dye { colour: None, strength: Self::OWN }
    }
}

impl Dye {
    /// As much as each thing has of its own.
    pub const OWN: u8 = 50;

    /// Of that colour, made as dark as it has to be.
    pub fn new(colour: Option<Rgb>, strength: u8) -> Self {
        Dye { colour: colour.map(ground), strength: strength.min(100) }
    }

    /// Nothing is seen through it.
    pub fn is_solid(self) -> bool {
        self.strength == 100
    }

    /// What a thing whose own tint is `own` (red, green, blue and how much it covers) is of. At the most it covers all, and at the
    /// least three quarters of what it does by itself: with half, white was lost over a white window.
    pub fn on(self, own: [u8; 4]) -> [u8; 4] {
        let [r, g, b, much] = own;
        let [r, g, b] = self.colour.unwrap_or([r, g, b]);
        let (much, part) = (f32::from(much), f32::from(self.strength) / f32::from(Self::OWN));
        let covers = if part <= 1.0 { much * (0.75 + 0.25 * part) } else { much + (255.0 - much) * (part - 1.0) };
        [r, g, b, covers.round() as u8]
    }
}

/// How much more blurred what is behind our glass is than it is by itself, with that chosen (0 to 100; [`Dye::OWN`]: as it is): in the blurred look, down to
/// nothing, and twice as much; and in the liquid one, which blurs much less, half and four times. (With less than that, what is bent at its edge is seen twice.)
pub fn blurs(chosen: u8) -> [f32; 2] {
    let part = f32::from(chosen.min(100)) / f32::from(Dye::OWN);
    if part <= 1.0 { [part * part, 0.5 + 0.5 * part] } else { [part, 3.0 * part - 2.0] }
}

/// The dark shade of it that all of a screen can be.
pub fn deep(of: Rgb) -> Rgb {
    readable(mix(of, [0; 3], 0.55))
}

/// The commonest vivid colour of a picture (blue, green, red and how much, multiplied, 4 bytes a px), made
/// [readable]; none if there is hardly any: a black, white or grey one.
pub fn of_icon(bgra: &[u8]) -> Option<Rgb> {
    // By hue, twelve of them: how much there is of each, and all of its colours added up.
    let mut hues = [(0.0f32, [0.0f32; 3]); 12];
    let mut whole = 0.0;
    for px in bgra.as_chunks::<4>().0.iter().filter(|px| px[3] > 127) {
        let rgb = [px[2], px[1], px[0]].map(|v| (f32::from(v) / f32::from(px[3])).min(1.0));
        whole += 1.0;
        let (most, least) = (rgb.iter().copied().fold(0.0, f32::max), rgb.iter().copied().fold(1.0, f32::min));
        let wide = most - least;
        // (Nearly black, or hardly a colour.)
        if most < 0.2 || wide < 0.2 * most {
            continue;
        }
        let [r, g, b] = rgb;
        let hue = if most == r { (g - b) / wide } else if most == g { 2.0 + (b - r) / wide } else { 4.0 + (r - g) / wide };
        let (much, sum) = &mut hues[(hue.rem_euclid(6.0) * 2.0) as usize % 12];
        *much += wide;
        sum.iter_mut().zip(rgb).for_each(|(sum, v)| *sum += v * wide);
    }
    let (much, sum) = hues.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))?;
    (much > 0.04 * whole && much > 0.0).then(|| readable(sum.map(|v| (v / much * 255.0).round() as u8)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// So many px of each colour.
    fn picture(of: &[([u8; 4], usize)]) -> Vec<u8> {
        of.iter().flat_map(|(px, n)| px.repeat(*n)).collect()
    }

    #[test]
    fn white_reads_on_whatever_comes_out() {
        for of in [[255, 255, 255], [255, 235, 59], [0, 120, 215], [0, 0, 0], [118, 185, 237]] {
            assert!(contrast(readable(of)) >= 4.5 && contrast(deep(of)) >= 4.5, "{of:?}");
        }
    }

    /// The bar's own tint and a panel's (`TINT` and `PANE` in the app).
    const OURS: [[u8; 4]; 2] = [[22, 26, 34, 120], [18, 20, 28, 176]];

    #[test]
    fn the_blur_goes_from_less_to_more_through_what_each_look_has() {
        let all = [0, 25, 50, 75, 100].map(blurs);
        assert_eq!((all[0], all[2], all[4]), ([0.0, 0.5], [1.0; 2], [2.0, 4.0]));
        assert!(all.windows(2).all(|two| two[0][0] < two[1][0] && two[0][1] < two[1][1]));
    }

    #[test]
    fn undyed_everything_is_as_it_was() {
        for own in (0..=255).map(|much| [22, 26, 34, much]).chain(OURS) {
            assert_eq!([Dye::default(), Dye::new(None, Dye::OWN)].map(|dye| dye.on(own)), [own; 2]);
        }
    }

    /// White on any colour there is, and the fainter white of what matters less.
    #[test]
    fn what_is_written_on_it_is_read_whatever_the_colour() {
        let steps = || (0..=255u8).step_by(17);
        for of in steps().flat_map(|r| steps().flat_map(move |g| steps().map(move |b| [r, g, b]))) {
            let [r, g, b, much] = Dye::new(Some(of), 100).on(OURS[0]);
            let faint = mix([r, g, b], [255; 3], 168.0 / 255.0);
            let (white, faint) = (contrast([r, g, b]), contrast([r, g, b]) / contrast(faint));
            assert!(much == 255 && white >= 4.5 && faint >= 3.5, "{of:?}: {white} {faint}");
        }
    }

    /// At its clearest white is still read on it over a grey half as bright as white, whatever the colour.
    #[test]
    fn at_the_least_it_is_read_over_a_middling_grey() {
        for of in [None, Some([255; 3]), Some([255, 230, 0]), Some([0, 160, 255]), Some([0; 3])] {
            for own in OURS {
                let [r, g, b, much] = Dye::new(of, 0).on(own);
                let seen = mix([128; 3], [r, g, b], f32::from(much) / 255.0);
                assert!(contrast(seen) >= 4.5, "{of:?}: {}", contrast(seen));
            }
        }
    }

    /// The stronger, the less is seen through: from three quarters of what the thing has by itself to all.
    #[test]
    fn it_covers_more_the_stronger_it_is() {
        for own in OURS {
            let covers: Vec<u8> = (0..=100).map(|strength| Dye::new(Some([90, 20, 40]), strength).on(own)[3]).collect();
            assert!(covers.is_sorted());
            assert_eq!([covers[0], covers[50], covers[100]], [own[3] / 4 * 3, own[3], 255]);
        }
        assert_eq!(Dye::new(Some([10, 20, 30]), 50).on(OURS[0]), [10, 20, 30, 120]);
    }

    #[test]
    fn a_dark_enough_colour_is_left_as_it_is() {
        assert_eq!(readable([24, 0, 83]), [24, 0, 83]);
    }

    #[test]
    fn an_icon_gives_its_commonest_vivid_colour() {
        // (Blue, green, red: mostly white, some red, a little blue.)
        let icon = picture(&[([255, 255, 255, 255], 60), ([20, 20, 180, 255], 30), ([200, 60, 20, 255], 10)]);
        assert_eq!(of_icon(&icon), Some([180, 20, 20]));
    }

    #[test]
    fn a_grey_icon_and_an_empty_one_give_none() {
        assert_eq!(of_icon(&picture(&[([90, 90, 90, 255], 50), ([255, 255, 255, 255], 50)])), None);
        assert_eq!(of_icon(&picture(&[([0; 4], 100)])), None);
        assert_eq!(of_icon(&[]), None);
    }

    #[test]
    fn what_is_half_seen_through_is_as_vivid() {
        assert_eq!(of_icon(&picture(&[([10, 10, 90, 128], 100)])), Some([179, 20, 20]));
    }
}
