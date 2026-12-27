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

/// It, or as much darker as it takes for white words to be read on it.
pub fn readable(of: Rgb) -> Rgb {
    (0..=50).map(|n| mix(of, [0; 3], n as f32 / 50.0)).find(|c| contrast(*c) >= 4.5).unwrap_or_default()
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
