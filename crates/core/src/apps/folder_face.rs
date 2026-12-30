//! What a folder shows in place of an app's icon: the small icons of the first apps in it, or a sign, on a faint plate.
//! Made as pixels, so that it goes wherever an app's icon does and takes the same looks (`crate::icon_look`). All the
//! pictures here are premultiplied BGRA, in rows from the top.
use crate::folders::FACE;
use crate::icon_look::covered;
use crate::settings::Look;

/// A picture: how wide and how high it is, and its pixels.
pub type Picture<'a> = (u32, u32, &'a [u8]);

/// Of the face's side: a small icon, what is between two, the plate's corners in our own looks, and the sign.
const MINI: f32 = 9.0 / 24.0;
const APART: f32 = 2.0 / 24.0;
pub const ROUND: f32 = 7.0 / 24.0;
const SIGN: f32 = 14.0 / 24.0;
/// How much is seen of the plate, and of a place with no icon, of 255.
const PLATE: f32 = 40.0;
const EMPTY: f32 = 60.0;

/// The plate's corners on a bar of that look: as its buttons'.
pub fn round(look: Look) -> f32 {
    match look {
        Look::Windows10 | Look::Windows81 => 0.0,
        Look::Windows7 | Look::WindowsVista => 2.0 / 24.0,
        _ => ROUND,
    }
}

/// How big the sign is on a face of `px`.
pub fn sign(px: u32) -> u32 {
    ((px as f32 * SIGN).round() as u32).max(1)
}

/// The face with that sign, read at that size, on a plate so round. (None, there is no plate: the look has its own.)
pub fn with_sign(px: u32, plate: Option<f32>, glyph: Picture) -> Vec<u8> {
    let mut face = ground(px, plate);
    let middle = |long: u32| ((px as f32 - long as f32) / 2.0).round();
    put(&mut face, px, glyph, (middle(glyph.0), middle(glyph.1)), (glyph.0 as f32, glyph.1 as f32));
    face
}

/// Where the small icon of the `n`th app is on a face of `px`, and how big.
pub fn place(px: u32, n: usize) -> (f32, f32, f32) {
    let part = |share: f32| (px as f32 * share).round().max(1.0);
    let (mini, step) = (part(MINI), part(MINI) + part(APART));
    let edge = ((px as f32 - mini - step) / 2.0).round();
    (edge + step * (n % 2) as f32, edge + step * (n / 2) as f32, mini)
}

/// The face with the icons of its first apps, each read for a place of `place` px: one that is bigger glows, and hangs
/// out of its place as much here. (`None`: it isn't here, or the app has none.)
pub fn with_apps(px: u32, plate: Option<f32>, place: u32, icons: &[Option<Picture>]) -> Vec<u8> {
    let mut face = ground(px, plate);
    for (n, icon) in icons.iter().take(FACE).enumerate() {
        let (x, y, mini) = self::place(px, n);
        let at = (x, y);
        match icon {
            // (One smaller than its place was all there was: it fills this one, that is smaller still.)
            Some(icon) => {
                let k = mini / place.min(icon.0.max(icon.1)).max(1) as f32;
                let (w, h) = (icon.0 as f32 * k, icon.1 as f32 * k);
                put(&mut face, px, *icon, (at.0 + (mini - w) / 2.0, at.1 + (mini - h) / 2.0), (w, h));
            }
            None => box_of(&mut face, px, (at.0 + mini / 2.0, at.1 + mini / 2.0), mini, mini * plate.unwrap_or(ROUND), EMPTY),
        }
    }
    face
}

fn ground(px: u32, plate: Option<f32>) -> Vec<u8> {
    let mut face = vec![0; (px * px * 4) as usize];
    if let Some(round) = plate {
        let side = px as f32;
        box_of(&mut face, px, (side / 2.0, side / 2.0), side, side * round, PLATE);
    }
    face
}

/// A white box with round corners, that much of it seen, over what is there.
fn box_of(face: &mut [u8], px: u32, middle: (f32, f32), side: f32, round: f32, seen: f32) {
    for (i, to) in (0..).zip(face.as_chunks_mut::<4>().0) {
        let from = |v: u32, middle: f32| (v as f32 + 0.5 - middle).abs();
        let (x, y) = (from(i % px, middle.0), from(i / px, middle.1));
        let straight = side / 2.0 - round;
        let out = (x - straight).max(0.0).hypot((y - straight).max(0.0)) + (x - straight).max(y - straight).min(0.0) - round;
        over(to, [seen * covered(out); 4]);
    }
}

/// `icon` over the picture with its corner at `at`, `size` big: each pixel is what is under it of the icon, evened out.
fn put(face: &mut [u8], px: u32, (w, h, bgra): Picture, at: (f32, f32), size: (f32, f32)) {
    if bgra.len() as u64 != w as u64 * h as u64 * 4 || size.0 <= 0.0 || size.1 <= 0.0 {
        return;
    }
    // What of a row, or a column, of the icon that pixel has: from which place to which.
    let span = |to: u32, at: f32, size: f32, long: u32| {
        let k = long as f32 / size;
        (((to as f32 - at) * k).clamp(0.0, long as f32), ((to as f32 + 1.0 - at) * k).clamp(0.0, long as f32), k)
    };
    for (i, to) in (0..).zip(face.as_chunks_mut::<4>().0) {
        let ((left, right, kx), (top, end, ky)) = (span(i % px, at.0, size.0, w), span(i / px, at.1, size.1, h));
        if left >= right || top >= end {
            continue;
        }
        let mut sum = [0.0; 4];
        for y in top as u32..end.ceil() as u32 {
            let tall = end.min(y as f32 + 1.0) - top.max(y as f32);
            for x in left as u32..right.ceil() as u32 {
                let much = tall * (right.min(x as f32 + 1.0) - left.max(x as f32)) / (kx * ky);
                let from = &bgra[((y * w + x) * 4) as usize..][..4];
                sum.iter_mut().zip(from).for_each(|(sum, from)| *sum += *from as f32 * much);
            }
        }
        over(to, sum);
    }
}

fn over(to: &mut [u8; 4], from: [f32; 4]) {
    let behind = 1.0 - from[3] / 255.0;
    to.iter_mut().zip(from).for_each(|(to, from)| *to = (from + *to as f32 * behind).round().clamp(0.0, 255.0) as u8);
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 4] = [0, 0, 255, 255];

    fn red(side: u32) -> Vec<u8> {
        RED.repeat((side * side) as usize)
    }

    fn at(face: &[u8], px: u32, x: u32, y: u32) -> [u8; 4] {
        std::array::from_fn(|n| face[((y * px + x) * 4) as usize + n])
    }

    #[test]
    fn the_icons_are_in_their_places_and_the_plate_around_them() {
        let icon = red(22);
        let face = with_apps(24, Some(ROUND), 22, &[Some((22, 22, &icon)), None, Some((22, 22, &icon))]);
        assert_eq!(face.len(), 24 * 24 * 4);
        // The first, the third under it; where the second would be, a faint box; the fourth's place, the plate; the corner, nothing.
        assert_eq!([at(&face, 24, 2, 2), at(&face, 24, 10, 10), at(&face, 24, 6, 17)], [RED; 3]);
        assert!(at(&face, 24, 17, 6)[3] > PLATE as u8 && at(&face, 24, 17, 17) == [PLATE as u8; 4]);
        assert_eq!(at(&face, 24, 0, 0), [0; 4]);
    }

    #[test]
    fn its_corners_are_those_of_the_look_the_bar_has() {
        let corner = |look| at(&with_apps(24, Some(round(look)), 22, &[]), 24, 0, 0)[3];
        assert_eq!([Look::Islands, Look::Base, Look::Windows10, Look::Windows81].map(corner), [0, 0, PLATE as u8, PLATE as u8]);
        assert!((1..PLATE as u8).contains(&corner(Look::Windows7)));
    }

    #[test]
    fn a_small_icon_fills_its_place_and_one_that_glows_hangs_out_of_it() {
        let (small, big) = (red(16), red(32));
        let seen = |icon: &[u8], side| {
            let face = with_apps(24, None, 22, &[Some((side, side, icon))]);
            face.as_chunks::<4>().0.iter().map(|p| p[3] as f32 / 255.0).sum::<f32>().sqrt()
        };
        assert!((seen(&small, 16) - 9.0).abs() < 0.2, "{}", seen(&small, 16));
        assert!((seen(&big, 32) - 13.1).abs() < 0.2, "{}", seen(&big, 32));
    }

    #[test]
    fn a_sign_is_in_the_middle() {
        let side = sign(24);
        let face = with_sign(24, None, (side, side, &red(side)));
        let edge = (24 - side) / 2;
        assert_eq!([at(&face, 24, edge, edge), at(&face, 24, 23 - edge, 23 - edge)], [RED; 2]);
        assert_eq!([at(&face, 24, edge - 1, 12), at(&face, 24, 24 - edge, 12)], [[0; 4]; 2]);
    }

    #[test]
    fn whatever_its_size_it_is_whole_and_what_is_no_picture_is_nothing() {
        for px in [1, 2, 7, 22, 45, 96] {
            assert_eq!(with_apps(px, Some(ROUND), 22, &[Some((3, 3, &[0; 5])), None, None, None, None]).len(), (px * px * 4) as usize);
            assert_eq!(with_sign(px, Some(ROUND), (0, 0, &[])).len(), (px * px * 4) as usize);
        }
    }
}
