//! What Windows 7's look works out for itself (docs/WINDOWS7.md): the colour of its glass, the one an app's button is
//! lit in, how the frames of an app's windows stand one behind another, and where a clock's hands point. No Windows here.

use crate::flat::Span;

/// Red, green, blue.
pub type Rgb = [u8; 3];

/// Windows 7's own glass, "Sky", and how much of it there is, for a user who has chosen nothing else.
pub const SKY: Rgb = [0x74, 0xB8, 0xFC];

/// The glass in the user's colour: it, as light as Windows 7's own colours are, for what is behind to be seen through it.
pub fn glass(chosen: Rgb) -> Rgb {
    let [r, g, b] = chosen.map(f32::from);
    let bright = 0.3 * r + 0.59 * g + 0.11 * b;
    // (Sky's own brightness is about this. A darker one is taken half way there: it is still the user's.)
    let lift = ((168.0 - bright) / 2.0).max(0.0);
    [r, g, b].map(|v| (v + (255.0 - v) * lift / 128.0).clamp(0.0, 255.0).round() as u8)
}

/// How many hues are told apart.
const HUES: usize = 12;
/// What an icon with no colour of its own is lit in.
pub const PALE: Rgb = [0xB4, 0xD8, 0xF8];

/// The colour most of an icon is of, for the light under the pointer: of its px (premultiplied, blue, green, red and how
/// much), those of the hue that weighs most, the vivid ones more. As bright as a light has to be.
pub fn dominant(bgra: &[u8]) -> Rgb {
    let mut hues = [[0.0f32; 4]; HUES];
    let mut all = 0.0;
    for px in bgra.as_chunks::<4>().0.iter().filter(|px| px[3] > 24) {
        let part = f32::from(px[3]) / 255.0;
        all += part;
        let [b, g, r] = [px[0], px[1], px[2]].map(|v| (f32::from(v) / 255.0 / part).min(1.0));
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        let far = most - least;
        if far < 0.12 {
            continue; // a grey has no hue
        }
        let hue = if most == r { (g - b) / far } else if most == g { 2.0 + (b - r) / far } else { 4.0 + (r - g) / far };
        let bin = &mut hues[((hue.rem_euclid(6.0) / 6.0 * HUES as f32) as usize).min(HUES - 1)];
        let weight = part * far * most;
        for (sum, v) in bin.iter_mut().zip([r, g, b, 1.0]) {
            *sum += v * weight;
        }
    }
    let best = hues.into_iter().fold([0.0; 4], |a, b| if b[3] > a[3] { b } else { a });
    if best[3] < 0.02 * all || best[3] == 0.0 {
        return PALE;
    }
    let mean = [0, 1, 2].map(|i| best[i] / best[3]);
    let most = mean[0].max(mean[1]).max(mean[2]);
    mean.map(|v| (v / most * 255.0).round() as u8)
}

/// How much of a frame shows past the one before it, with one of them behind the first and with two.
const STEPS: [f32; 2] = [5.0, 4.0];
/// The most frames there are, however many windows.
pub const FRAMES: usize = 3;

/// The frames of an app with so many windows, in a button `wide` px wide: the one its icon is on, and what shows at its
/// right of each of those behind it, which shares its line with the one before. One that isn't there is under the end of
/// the last.
pub fn frames(windows: usize, wide: f32, scale: f32) -> [Span; FRAMES] {
    let behind = windows.clamp(1, FRAMES) - 1;
    let step = (STEPS[behind.saturating_sub(1)] * scale).round();
    let first = wide - step * behind as f32;
    [0, 1, 2].map(|n: usize| if n == 0 { Span { x: 0.0, w: first } } else { Span { x: first + step * (n.min(behind).max(1) - 1) as f32 - 1.0 - if behind == 0 { step } else { 0.0 }, w: step + 1.0 } })
}


#[cfg(test)]
mod tests {
    use super::*;

    fn of(px: &[([u8; 4], usize)]) -> Rgb {
        dominant(&px.iter().flat_map(|(px, n)| px.repeat(*n)).collect::<Vec<_>>())
    }

    #[test]
    fn an_icon_is_lit_in_the_colour_most_of_it_is_of() {
        // (Blue, green, red.) A dull red all over it counts for less than a vivid green.
        let (green, dull, white) = ([40, 200, 40, 255], [90, 90, 120, 255], [255, 255, 255, 255]);
        let [r, g, b] = of(&[(green, 300), (dull, 400), (white, 300)]);
        assert!(g == 255 && r < 90 && b < 90, "{r} {g} {b}");
    }

    #[test]
    fn a_soft_edge_counts_as_the_colour_it_is() {
        // Half a px of a pure red, premultiplied.
        assert_eq!(of(&[([0, 0, 128, 128], 50)]), [255, 0, 0]);
    }

    #[test]
    fn an_icon_with_no_colour_or_none_at_all_is_lit_pale() {
        assert_eq!([of(&[([80, 80, 80, 255], 500)]), of(&[([0; 4], 500)]), of(&[])], [PALE; 3]);
    }

    #[test]
    fn a_dark_colour_makes_lighter_glass_and_sky_stays() {
        assert_eq!(glass(SKY), SKY);
        let navy = glass([0, 0, 128]);
        assert!(navy[2] > navy[0] && navy[0] > 60, "{navy:?}");
    }

    #[test]
    fn frames_stand_one_behind_another_three_at_most() {
        let ends = |windows| frames(windows, 60.0, 1.0).map(|f| (f.x, f.end()));
        assert_eq!(ends(1), [(0.0, 60.0), (54.0, 60.0), (54.0, 60.0)]);
        assert_eq!(ends(2), [(0.0, 55.0), (54.0, 60.0), (54.0, 60.0)]);
        assert_eq!(ends(3), [(0.0, 52.0), (51.0, 56.0), (55.0, 60.0)]);
        assert_eq!((ends(0), ends(9)), (ends(1), ends(3)));
    }

}
