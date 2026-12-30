//! The apps' icons in macOS' look: each one a tile of the same shape, as all are on a Mac. One that is a full square already is cut to that
//! shape; any other goes, smaller, on a plate of its own, light or dark by what is seen on it. All pictures are premultiplied BGRA, in rows from the top.

/// How round the shape is: `|x|^n + |y|^n = 1`.
const POWER: f32 = 5.0;
/// Of a tile, what an icon on a plate takes.
const INSIDE: f32 = 0.70;
/// An icon that fills so much of the box around it is a tile already. (A circle fills 0.785 of its own.)
const FULL: f32 = 0.89;
/// The plates, from the top to the foot.
const LIGHT: [[f32; 3]; 2] = [[255.0, 255.0, 255.0], [228.0, 231.0, 237.0]];
const DARK: [[f32; 3]; 2] = [[70.0, 73.0, 82.0], [30.0, 32.0, 38.0]];

/// A picture: how wide and how high it is, and its pixels.
pub type Picture<'a> = (u32, u32, &'a [u8]);

/// What an icon is, for the tile it is to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    /// Where there is something in it: from the left and the top, how wide and how high.
    of: (f32, f32, f32, f32),
    full: bool,
    /// Nearly white all of it: a light plate would hide it.
    pale: bool,
    /// What is along its edges, for the corners of one that is rounder than the tile.
    edge: [f32; 3],
}

/// None: there is nothing in it.
pub fn told((w, h, bgra): Picture) -> Option<Told> {
    let at = |x: u32, y: u32| &bgra[((y * w + x) * 4) as usize..][..4];
    let seen = |x: u32, y: u32| at(x, y)[3] > 48;
    let all = || (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
    let (mut left, mut top, mut right, mut foot) = (w, h, 0, 0);
    for (x, y) in all().filter(|(x, y)| seen(*x, *y)) {
        (left, top, right, foot) = (left.min(x), top.min(y), right.max(x + 1), foot.max(y + 1));
    }
    if right <= left {
        return None;
    }
    let (wide, high) = (right - left, foot - top);
    let (mut cover, mut sum) = (0.0, [0.0f32; 3]);
    let (mut edge, mut along) = ([0.0f32; 3], 0.0f32);
    for (x, y) in all().filter(|(x, y)| (left..right).contains(x) && (top..foot).contains(y)) {
        let p = at(x, y);
        cover += p[3] as f32 / 255.0;
        (0..3).for_each(|n| sum[n] += p[n] as f32);
        let near = (x - left).min(right - 1 - x).min(y - top).min(foot - 1 - y);
        if near == wide.min(high) / 16 && p[3] > 230 {
            (0..3).for_each(|n| edge[n] += p[n] as f32);
            along += 1.0;
        }
    }
    let mean = sum.map(|v| v / cover.max(1.0));
    let (most, least) = (mean[0].max(mean[1]).max(mean[2]), mean[0].min(mean[1]).min(mean[2]));
    let even = wide.min(high) as f32 / wide.max(high) as f32 > 0.9;
    let full = even && cover / (wide * high) as f32 >= FULL && wide * 10 >= w * 6;
    Some(Told { of: (left as f32, top as f32, wide as f32, high as f32), full, pale: least > 188.0 && most - least < 36.0, edge: if along > 0.0 { edge.map(|v| v / along) } else { mean } })
}

impl Told {
    /// How big the icon has to be read, from one of `had` px, for its tile of `px`.
    pub fn side(&self, had: u32, px: u32) -> u32 {
        let whole = self.of.2.max(self.of.3) / had.max(1) as f32;
        let part = if self.full { 1.0 } else { INSIDE };
        ((px as f32 * part / whole.max(0.3)).round() as u32).clamp(1, 2 * px)
    }

    /// The tile of `px`, with the icon as it was read again.
    pub fn tile(&self, px: u32, (w, h, bgra): Picture) -> Vec<u8> {
        let mut out = vec![0; (px * px * 4) as usize];
        let (half, sheet) = (px as f32 / 2.0, if self.pale { DARK } else { LIGHT });
        // (What is seen of it is in the middle; a full one goes a little past the edges, which are half clear.)
        let again = told((w, h, bgra)).map_or((0.0, 0.0, w as f32, h as f32), |told| told.of);
        let long = again.2.max(again.3).max(1.0);
        let by = if self.full { px as f32 * 1.03 } else { (px as f32 * INSIDE).round() } / long;
        let (cx, cy) = (again.0 + again.2 / 2.0, again.1 + again.3 / 2.0);
        for y in 0..px {
            for x in 0..px {
                let (dx, dy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
                let round = ((dx / half).abs().powf(POWER) + (dy / half).abs().powf(POWER)).powf(1.0 / POWER);
                let part = ((1.0 - round) * half + 0.5).clamp(0.0, 1.0);
                if part == 0.0 {
                    continue;
                }
                let down = y as f32 / px as f32;
                let icon = sample((w, h, bgra), cx + dx / by - 0.5, cy + dy / by - 0.5);
                let clear = 1.0 - icon[3] / 255.0;
                let to = &mut out[((y * px + x) * 4) as usize..][..4];
                for n in 0..3 {
                    let ground = if self.full { self.edge[n] } else { sheet[0][2 - n] + (sheet[1][2 - n] - sheet[0][2 - n]) * down };
                    to[n] = ((icon[n] + ground * clear).min(255.0) * part).round() as u8;
                }
                to[3] = (255.0 * part).round() as u8;
            }
        }
        out
    }
}

/// The pixel there, between those around it; outside there is nothing.
fn sample((w, h, bgra): Picture, x: f32, y: f32) -> [f32; 4] {
    let ((x0, y0), mut out) = ((x.floor(), y.floor()), [0.0; 4]);
    for (px, py, part) in [(0.0, 0.0, (1.0 - x + x0) * (1.0 - y + y0)), (1.0, 0.0, (x - x0) * (1.0 - y + y0)), (0.0, 1.0, (1.0 - x + x0) * (y - y0)), (1.0, 1.0, (x - x0) * (y - y0))] {
        let (px, py) = (x0 + px, y0 + py);
        if px >= 0.0 && py >= 0.0 && px < w as f32 && py < h as f32 {
            let at = ((py as u32 * w + px as u32) * 4) as usize;
            (0..4).for_each(|n| out[n] += bgra[at + n] as f32 * part);
        }
    }
    out
}

/// Whether that is an app's key, and not a document's or a folder's, whose icon is no tile.
pub fn is_app(key: &str) -> bool {
    let on_disk = key.as_bytes().get(1) == Some(&b':') || key.starts_with(r"\\");
    let last = key.rsplit('.').next().unwrap_or_default();
    !on_disk || ["exe", "lnk", "url", "appref-ms", "msc", "bat", "cmd"].iter().any(|kind| last.eq_ignore_ascii_case(kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One of `side` px where `on` says so, of that colour.
    fn made(side: u32, colour: [u8; 3], on: impl Fn(f32, f32) -> bool) -> Vec<u8> {
        let half = side as f32 / 2.0;
        (0..side * side).flat_map(|n| if on((n % side) as f32 + 0.5 - half, (n / side) as f32 + 0.5 - half) { [colour[2], colour[1], colour[0], 255] } else { [0; 4] }).collect()
    }

    fn at(tile: &[u8], px: u32, x: u32, y: u32) -> [u8; 4] {
        tile[((y * px + x) * 4) as usize..][..4].try_into().unwrap()
    }

    #[test]
    fn a_square_fills_its_tile_and_anything_else_is_on_a_plate() {
        let square = made(48, [200, 30, 30], |x, y| x.abs() < 21.0 && y.abs() < 21.0);
        let of = told((48, 48, &square)).unwrap();
        assert!(of.full && !of.pale);
        let tile = of.tile(48, (48, 48, &square));
        assert_eq!((at(&tile, 48, 1, 24), at(&tile, 48, 24, 24), at(&tile, 48, 0, 0)), ([30, 30, 200, 255], [30, 30, 200, 255], [0; 4]));
        let round = made(48, [30, 120, 220], |x, y| x.hypot(y) < 23.0);
        let of = told((48, 48, &round)).unwrap();
        assert!(!of.full && of.side(48, 48) < 40);
        let tile = of.tile(48, (48, 48, &round));
        let (by, middle) = (at(&tile, 48, 2, 24), at(&tile, 48, 24, 24));
        assert!(by[0] > 230 && by[2] > 230 && by[3] == 255 && middle == [220, 120, 30, 255], "{by:?} {middle:?}");
    }

    #[test]
    fn what_is_white_goes_on_a_dark_one_and_nothing_is_no_trouble() {
        let white = made(32, [250, 250, 250], |x, y| x.hypot(y) < 12.0);
        let of = told((32, 32, &white)).unwrap();
        assert!(of.pale && at(&of.tile(32, (32, 32, &white)), 32, 16, 1)[0] < 100);
        assert_eq!(told((4, 4, &[0; 64])), None);
    }

    #[test]
    fn a_document_is_no_app() {
        assert!([r"C:\a\b.EXE", "Made.Up_x!App", r"C:\a\b.lnk", r"{6D80}\x\y.exe"].iter().all(|key| is_app(key)));
        assert!([r"C:\a\b.pdf", r"C:\a\folder", r"\\there\a.txt"].iter().all(|key| !is_app(key)));
    }
}
