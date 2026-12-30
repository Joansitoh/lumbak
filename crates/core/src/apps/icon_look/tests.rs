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
