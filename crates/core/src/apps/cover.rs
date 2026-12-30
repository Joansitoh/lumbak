//! The colours of a picture that stands for something: the main one of an app's icon, and the quiet plate of it that the
//! icon is put on where a track has no cover of its own.

/// Red, green, blue.
pub type Rgb = (u8, u8, u8);

/// How many parts the wheel of hues is cut in.
const HUES: usize = 12;
/// How far apart a pixel's strongest and weakest channels are to call it coloured, and one in how many must be.
const COLOURED: u64 = 48;
const ENOUGH: u64 = 50;

/// The main colour of a picture, premultiplied BGRA: the average of the fullest of a dozen hues, each pixel counting as
/// much as it is coloured. So a small bright mark on grey gives its colour, and a picture half red and half green one of
/// the two, not brown. One with next to no colour gives its plain average. None: nothing in it can be seen.
pub fn main_colour(bgra: &[u8]) -> Option<Rgb> {
    main_colours(bgra).map(|(main, _)| main)
}

/// The same, and the main one of its other colours; the same again if it has no other worth the name.
pub fn main_colours(bgra: &[u8]) -> Option<(Rgb, Rgb)> {
    // Sums of b, g, r, and of weights: of each hue, and of all.
    let (mut hues, mut plain) = ([[0u64; 4]; HUES], [0u64; 4]);
    let mut count = 0;
    for p in bgra.as_chunks::<4>().0.iter().filter(|p| p[3] >= 128) {
        let c = [p[0], p[1], p[2]].map(|v| (v as u64 * 255 / p[3] as u64).min(255)); // premultiplied no more
        let spread = c.iter().max()? - c.iter().min()?;
        let add = |sum: &mut [u64; 4], weight| {
            c.iter().zip(sum.iter_mut()).for_each(|(v, s)| *s += v * weight);
            sum[3] += weight;
        };
        add(&mut plain, 1);
        if spread >= COLOURED {
            add(&mut hues[hue(c, spread)], spread);
            count += 1;
        }
    }
    let of = |[b, g, r, all]: [u64; 4]| (all > 0).then(|| ((r / all) as u8, (g / all) as u8, (b / all) as u8));
    let fullest = (0..HUES).max_by_key(|n| hues[*n][3])?;
    if count == 0 || count * ENOUGH < plain[3] {
        return of(plain).map(|one| (one, one));
    }
    // (Not the one at its side, which is a shade of the same; and with at least a sixth of its weight.)
    let other = (0..HUES).filter(|n| (2..=HUES - 2).contains(&n.abs_diff(fullest)) && hues[*n][3] * 6 >= hues[fullest][3]).max_by_key(|n| hues[*n][3]);
    let main = of(hues[fullest])?;
    Some((main, other.and_then(|n| of(hues[n])).unwrap_or(main)))
}

/// Which part of the wheel a pixel is of, whose channels are that far apart. Red is in the middle of the first.
fn hue([b, g, r]: [u64; 3], spread: u64) -> usize {
    let (b, g, r, spread) = (b as f32, g as f32, r as f32, spread as f32);
    let sixth = if r >= g && r >= b { (g - b) / spread } else if g >= b { 2.0 + (b - r) / spread } else { 4.0 + (r - g) / spread };
    (sixth.rem_euclid(6.0) * HUES as f32 / 6.0).round() as usize % HUES
}

/// How light a colour is, 0 to 1.
fn light((r, g, b): Rgb) -> f32 {
    (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0
}

/// The plate for an icon of that main colour: the same hue taken well into the dark of the glass, so that the icon stands
/// out of it; or, for a dark icon, towards white.
pub fn plate(main: Rgb) -> Rgb {
    const DARK: Rgb = (28, 30, 36);
    const PALE: Rgb = (255, 255, 255);
    let (to, part) = if light(main) < 0.25 { (PALE, 0.72) } else { (DARK, 0.58) };
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * part).round() as u8;
    (mix(main.0, to.0), mix(main.1, to.1), mix(main.2, to.2))
}

/// That colour as light as something thin has to be to show on the dark of the glass: towards white, no more than it needs.
pub fn bright(main: Rgb) -> Rgb {
    const LEAST: f32 = 0.6;
    let part = ((LEAST - light(main)) / (1.0 - light(main)).max(0.01)).clamp(0.0, 1.0);
    let mix = |v: u8| (v as f32 + (255.0 - v as f32) * part).round() as u8;
    (mix(main.0), mix(main.1), mix(main.2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREY: [u8; 4] = [90, 90, 90, 255];
    const RED: [u8; 4] = [0, 0, 200, 255];

    #[test]
    fn a_dark_colour_is_made_light_and_a_light_one_stays() {
        for dark in [(0, 0, 0), (200, 0, 0), (10, 20, 120), (60, 60, 60)] {
            assert!(light(bright(dark)) >= 0.59, "{dark:?} {:?}", bright(dark));
        }
        let (r, _, b) = bright((200, 0, 0));
        assert!(r > b + 60, "it is still red");
        assert_eq!(bright((250, 200, 60)), (250, 200, 60));
        assert_eq!(bright((255, 255, 255)), (255, 255, 255));
    }

    fn of(parts: &[([u8; 4], usize)]) -> Option<Rgb> {
        main_colour(&parts.iter().flat_map(|(c, n)| c.repeat(*n)).collect::<Vec<_>>())
    }

    #[test]
    fn a_bright_mark_on_grey_gives_its_colour_and_a_speck_does_not() {
        assert_eq!(of(&[(RED, 10), (GREY, 90)]), Some((200, 0, 0)));
        assert_eq!(of(&[(RED, 1), (GREY, 999)]), Some((90, 89, 89)));
        assert_eq!(of(&[(GREY, 4)]), Some((90, 90, 90)));
    }

    #[test]
    fn of_two_colours_the_fuller_and_never_a_mix() {
        let green = [0, 200, 0, 255];
        assert_eq!(of(&[(RED, 60), (green, 40)]), Some((200, 0, 0)));
        assert_eq!(of(&[(RED, 40), (green, 60)]), Some((0, 200, 0)));
    }

    #[test]
    fn the_other_colour_is_another_hue_and_no_speck() {
        let both = |parts: &[([u8; 4], usize)]| main_colours(&parts.iter().flat_map(|(c, n)| c.repeat(*n)).collect::<Vec<_>>());
        let (blue, orange) = ([200, 0, 0, 255], [0, 100, 200, 255]);
        assert_eq!(both(&[(RED, 60), (blue, 40)]), Some(((200, 0, 0), (0, 0, 200))));
        assert_eq!(both(&[(RED, 60), (orange, 30), (blue, 5)]), Some(((200, 0, 0), (200, 0, 0))));
        assert_eq!(both(&[(GREY, 9)]), Some(((90, 90, 90), (90, 90, 90))));
    }

    /// Red is where the wheel of hues begins and ends: a little to each side of it is still one hue.
    #[test]
    fn reds_to_both_sides_are_one() {
        let (warm, cold, blue) = ([0, 20, 200, 255], [20, 0, 200, 255], [200, 0, 0, 255]);
        assert_eq!(of(&[(warm, 30), (cold, 30), (blue, 40)]), Some((200, 10, 10)));
    }

    #[test]
    fn what_is_clear_does_not_count() {
        assert_eq!(of(&[([0; 4], 90), ([0, 0, 100, 128], 10)]), Some((199, 0, 0)));
        assert_eq!(of(&[([0; 4], 9)]), None);
        assert_eq!(main_colour(&[]), None);
    }

    /// Whatever the icon's colour, the plate is told apart from it.
    #[test]
    fn a_plate_is_never_as_light_as_the_icon() {
        let step = |n: u32| (n % 6 * 51) as u8;
        for icon in (0..216).map(|n| (step(n / 36), step(n / 6), step(n))) {
            let plate = plate(icon);
            assert!((light(icon) - light(plate)).abs() > 0.07, "{icon:?} on {plate:?}");
        }
    }

    #[test]
    fn a_plate_keeps_the_hue() {
        assert_eq!(plate((30, 215, 96)), (29, 108, 61));
        assert_eq!(plate((0, 0, 0)), (184, 184, 184));
    }
}
