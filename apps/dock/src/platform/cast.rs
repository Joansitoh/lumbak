//! A panel pouring out of its island (popups/pour.rs), frame by frame without Slint: it draws what's
//! in the panel once, where it ends up, and again only what changes in it; each frame lays that over
//! the shape as it is then. Drawing all of it again every frame (icons, text, the blur) took longer
//! than a 240 Hz display's frame.
use super::Bgra;
use std::ops::Range;
use windows::Win32::Foundation::RECT;

/// The panel in one frame (window px).
#[derive(Clone, PartialEq)]
pub struct Cast {
    /// Its outline, all round. Every row of it is one stretch.
    pub line: Vec<(f32, f32)>,
    pub bg: slint::Color,
    /// What's in it shows inside this...
    pub cut: RECT,
    /// ...this much (0 to 1), this far below its place, this blurred (px).
    pub reveal: f32,
    pub rise: f32,
    pub blur: f32,
}

/// The edge's white, of 255: the panels' (fluent.slint `Fl.edge`).
const EDGE: f32 = 23.0;
/// Lines a row is measured in: the outline's smoothness up and down.
const SUB: usize = 8;
/// The blurred copy is this many times smaller.
const S: usize = 4;

type Span = (f32, f32);
const NONE: Span = (f32::MAX, f32::MIN);

/// What Slint draws of a panel, and what it takes to lay it on the window.
#[derive(Default)]
pub(super) struct Caster {
    /// What's in the panel, in place: as big as the window.
    pub(super) under: Vec<Bgra>,
    /// The same, `S` times smaller: what each `S` x `S` px add up to. Kept as Slint draws, not made
    /// when it first blurs: the panel moves by then.
    small: Vec<[u16; 4]>,
    soft: Vec<[u16; 4]>,
    tmp: Vec<[f32; 4]>,
    /// The outline and a pixel inside it, `SUB` lines a row.
    out: Vec<Span>,
    inn: Vec<Span>,
    last: Option<(Cast, RECT)>,
    /// Of each row of the window, what's all panel, no edge, with what's in it: from, to. And how that
    /// was drawn (its glass, how much shows, how far down). None: blurred.
    solid: Vec<(usize, usize)>,
    look: Option<([u16; 4], u16, i32)>,
}

fn union(a: RECT, b: RECT) -> RECT {
    RECT { left: a.left.min(b.left), top: a.top.min(b.top), right: a.right.max(b.right), bottom: a.bottom.max(b.bottom) }
}

/// `a / 255`, rounded.
fn d255(a: u16) -> u16 {
    let a = a + 128;
    (a + (a >> 8)) >> 8
}

fn px(p: Bgra) -> [u16; 4] {
    [p.b as u16, p.g as u16, p.r as u16, p.a as u16]
}

impl Caster {
    /// For a window of `n` px.
    pub(super) fn new(n: usize) -> Self {
        Caster { under: vec![Bgra { b: 0, g: 0, r: 0, a: 0 }; n], ..Default::default() }
    }

    /// `c` onto `buf` (`w` x `h`), `fresh`: which has nothing of it yet; `drawn`: Slint changed this of
    /// `under`. What changed of `buf` (None: nothing).
    pub(super) fn cast(&mut self, buf: &mut [Bgra], (w, h): (usize, usize), c: &Cast, fresh: bool, drawn: Option<RECT>) -> Option<RECT> {
        if let Some(r) = if fresh { Some(RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 }) } else { drawn } {
            self.shrink((w, h), r);
        }
        let still = !fresh && self.last.as_ref().is_some_and(|l| l.0 == *c);
        let rise = c.rise.round() as i32;
        let area = if still {
            // Only what's in it changed: those rows.
            let r = drawn?;
            RECT { top: r.top + rise, bottom: r.bottom + rise, ..r }
        } else {
            self.spans(c, h);
            let bounds = c.line.iter().fold(RECT { left: i32::MAX, top: i32::MAX, right: 0, bottom: 0 }, |r, p| union(r, RECT { left: p.0.floor() as i32, top: p.1.floor() as i32, right: p.0.ceil() as i32, bottom: p.1.ceil() as i32 }));
            let was = self.last.replace((c.clone(), bounds)).filter(|_| !fresh);
            was.map_or(bounds, |l| union(l.1, bounds))
        };
        let area = RECT { left: area.left.max(0), top: area.top.max(0), right: area.right.min(w as i32), bottom: area.bottom.min(h as i32) };
        if area.left >= area.right || area.top >= area.bottom {
            return None;
        }
        let bg = [c.bg.blue(), c.bg.green(), c.bg.red(), 255].map(|v| d255(v as u16 * c.bg.alpha() as u16));
        let glass = Bgra { b: bg[0] as u8, g: bg[1] as u8, r: bg[2] as u8, a: bg[3] as u8 };
        let reveal = (c.reveal.clamp(0.0, 1.0) * 255.0).round() as u16;
        // Blurred less than the small copy is, it's between that and the sharp one.
        let soft = if c.blur < 1.0 { 0.0 } else { (c.blur / S as f32).min(1.0) };
        // The part of the small copy that shows: the window has room for more panel than there is. (Its
        // first pixel is `S / 2` px in, and each px is between two of them.)
        let (sw, sh) = (w.div_ceil(S), h.div_ceil(S));
        let cell = |px: i32| (px as usize).saturating_sub(S / 2) / S;
        let (up, down) = ((area.top.max(c.cut.top) - rise).max(0), (area.bottom.min(c.cut.bottom) - rise).min(h as i32));
        let (sx, sy) = (cell(area.left)..(cell(area.right - 1) + 2).min(sw), cell(up)..(cell(down.max(1) - 1) + 2).min(sh));
        if soft > 0.0 && reveal > 0 && up < down {
            self.blur((sw, sh), c.blur, bg, reveal, sx.clone(), sy.clone());
        } else if soft == 0.0 {
            (self.soft, self.tmp) = (Vec::new(), Vec::new());
        }
        let soft = (soft * 256.0) as u16;
        let look = (soft == 0).then_some((bg, reveal, rise));
        // Almost there only its edges move: what's between them stays, but for the rows Slint drew.
        let stays = std::mem::replace(&mut self.look, look) == look && look.is_some() && !fresh;
        let redo = drawn.map_or(0..0, |r| r.top + rise..r.bottom + rise);
        self.solid.resize(h, (0, 0));
        let mut line = vec![[0u16; 4]; if soft > 0 { sx.len() + 1 } else { 0 }];
        let mut wide = vec![[0u8; 4 * S]; line.len()];
        for y in area.top as usize..area.bottom as usize {
            let row = &mut buf[y * w..][..w];
            let (out, inn) = (&self.out[y * SUB..][..SUB], &self.inn[y * SUB..][..SUB]);
            let (lo, hi) = out.iter().fold(NONE, |a, s| (a.0.min(s.0), a.1.max(s.1)));
            let (lo, hi) = if lo < hi { (lo.floor().max(0.0) as usize, (hi.ceil().max(0.0) as usize).min(w)) } else { (0, 0) };
            // All of the pixel is inside from `a` to `b`.
            let (a, b) = inn.iter().fold((0.0f32, f32::MAX), |a, s| (a.0.max(s.0), a.1.min(s.1)));
            let (a, b) = if a < b { ((a.ceil() as usize).clamp(lo, hi), (b.floor().max(0.0) as usize).clamp(lo, hi)) } else { (hi, hi) };
            let (a, b) = if a < b { (a, b) } else { (hi, hi) };
            let from = y as i32 - rise; // the row of what's in it
            let shows = reveal > 0 && (up..down).contains(&from);
            let was = std::mem::replace(&mut self.solid[y], if shows { (a, b) } else { (0, 0) });
            let (al, ar) = (area.left as usize, area.right as usize);
            let keep = if stays && !redo.contains(&(y as i32)) { (a.max(was.0), b.min(was.1)) } else { (0, 0) };
            let parts = if shows && keep.0 < keep.1 { [(al, keep.0), (keep.1, ar)] } else { [(al, ar), (ar, ar)] };
            for (al, ar) in parts {
                // (Where nothing changed stays as it is.)
                let (x0, x1) = (lo.max(al), hi.min(ar));
                row[al..x0.clamp(al, ar)].fill(Bgra { b: 0, g: 0, r: 0, a: 0 });
                row[x1.clamp(al, ar)..ar].fill(Bgra { b: 0, g: 0, r: 0, a: 0 });
                if x0 >= x1 {
                    continue;
                }
                row[x0..x1].fill(glass);
                if shows {
                    let from = from as usize;
                    let dst = &mut row[x0..x1];
                    if soft < 256 {
                        lay(dst, &self.under[from * w + x0..][..x1 - x0], reveal);
                    }
                    if soft > 0 {
                        // Between the small copy's rows, then along them.
                        let at = (2 * from + 1).saturating_sub(S);
                        let (r, f) = ((at / (2 * S)).min(sh - 1), (at % (2 * S)) as u16);
                        let of_row = |r: usize| &self.soft[(r - sy.start) * sx.len()..][..sx.len()];
                        let (up, down) = (of_row(r), of_row((r + 1).min(sh - 1)));
                        let of = 2 * S as u16;
                        for ((l, u), d) in line.iter_mut().zip(up).zip(down) {
                            *l = std::array::from_fn(|i| (u[i] * (of - f) + d[i] * f) >> 3);
                        }
                        line[sx.len()] = line[sx.len() - 1];
                        spread(&line, &mut wide);
                        // (Nothing reaches the window's very edge.)
                        let first = sx.start * S + S / 2;
                        if let Some(dst) = dst.get_mut(first.saturating_sub(x0)..) {
                            mix(dst, &wide.as_flattened()[4 * x0.saturating_sub(first)..], soft);
                        }
                    }
                }
                // The edge: how much of the pixel is in it, and how much of that is the line round it.
                for x in (x0..x1.min(a)).chain(b.max(x0)..x1) {
                    let within = |s: &[Span]| s.iter().map(|s| (s.1.min(x as f32 + 1.0) - s.0.max(x as f32)).clamp(0.0, 1.0)).sum::<f32>() / SUB as f32;
                    let (o, i) = (within(out), within(inn));
                    let p = row[x];
                    let e = (o - i).max(0.0) * EDGE;
                    let f = |v: u8, s: f32| (v as f32 * o * (1.0 - e / 255.0) + s).round().min(255.0) as u8;
                    row[x] = Bgra { b: f(p.b, e), g: f(p.g, e), r: f(p.r, e), a: f(p.a, e) };
                }
            }
        }
        Some(area)
    }

    /// `out` and `inn` for `c`, in a window `h` tall.
    fn spans(&mut self, c: &Cast, h: usize) {
        let n = h * SUB;
        self.out.clear();
        self.out.resize(n, NONE);
        for (i, &p) in c.line.iter().enumerate() {
            let q = c.line[(i + 1) % c.line.len()];
            let (p, q) = if p.1 <= q.1 { (p, q) } else { (q, p) };
            // The lines that cross it, each at the middle of its part of the row.
            let at = |y: f32| (y * SUB as f32 - 0.5).ceil().max(0.0) as usize;
            for j in at(p.1)..at(q.1).min(n) {
                let x = p.0 + (q.0 - p.0) * ((j as f32 + 0.5) / SUB as f32 - p.1) / (q.1 - p.1);
                let s = &mut self.out[j];
                *s = (s.0.min(x), s.1.max(x));
            }
        }
        // A pixel in: the furthest in of a round pen's reach, up and down.
        self.inn.clear();
        self.inn.resize(n, NONE);
        let pen: Vec<(isize, f32)> = (-(SUB as isize)..=SUB as isize).step_by(SUB / 4).map(|d| (d, (1.0 - (d as f32 / SUB as f32).powi(2)).sqrt())).collect();
        for j in 0..n {
            if self.out[j].0 >= self.out[j].1 {
                continue;
            }
            let s = pen.iter().fold((f32::MIN, f32::MAX), |s, &(d, by)| {
                let o = usize::try_from(j as isize + d).ok().and_then(|k| self.out.get(k)).copied().unwrap_or(NONE);
                (s.0.max(o.0 + by), s.1.min(o.1 - by))
            });
            if s.0 < s.1 {
                self.inn[j] = s;
            }
        }
    }

    /// `small` where `r` of `under` changed.
    fn shrink(&mut self, (w, h): (usize, usize), r: RECT) {
        let sw = w.div_ceil(S);
        self.small.resize(sw * h.div_ceil(S), [0; 4]);
        let (x0, x1, y0, y1) = (r.left as usize / S, (r.right as usize).div_ceil(S).min(sw), r.top as usize / S, (r.bottom as usize).div_ceil(S));
        for (row, four) in self.small.chunks_mut(sw).zip(self.under.chunks(w * S)).take(y1).skip(y0) {
            let row = &mut row[x0..x1];
            row.fill([0; 4]);
            for line in four.chunks(w) {
                let (fours, rest) = line[x0 * S..].as_chunks::<S>();
                let sum = |s: [u16; 4], p: &Bgra| [s[0] + p.b as u16, s[1] + p.g as u16, s[2] + p.r as u16, s[3] + p.a as u16];
                for (s, four) in row.iter_mut().zip(fours) {
                    if four.iter().fold(0, |a, p| a | p.a) > 0 {
                        *s = four.iter().fold(*s, sum);
                    }
                }
                if let Some(s) = row.get_mut(fours.len()) {
                    *s = rest.iter().fold(*s, sum);
                }
            }
        }
    }

    /// `soft`: what's in the panel over its glass, `reveal` of it, blurred by `r` px: columns `xs` and
    /// rows `ys` of the small copy, which is `sw` x `sh`.
    fn blur(&mut self, (sw, sh): (usize, usize), r: f32, bg: [u16; 4], reveal: u16, xs: Range<usize>, ys: Range<usize>) {
        // A box as wide as it's blurred, its ends in part.
        let r = r / S as f32;
        let (n, f) = (r as usize, r.fract());
        let k = 1.0 / (2.0 * r + 1.0);
        let add = |a: &mut [f32; 4], b: [f32; 4], m: f32| (0..4).for_each(|i| a[i] += b[i] * m);
        // Along the rows that these are made of...
        let rows = ys.start.saturating_sub(n + 1)..(ys.end + n + 1).min(sh);
        self.tmp.resize(xs.len() * rows.len(), [0.0; 4]);
        for (o, s) in self.tmp.chunks_mut(xs.len()).zip(self.small[rows.start * sw..].chunks(sw)) {
            let at = |x: isize| usize::try_from(x).ok().and_then(|x| s.get(x)).map_or([0.0; 4], |p| p.map(f32::from));
            let (x0, n) = (xs.start as isize, n as isize);
            let mut sum = [0.0; 4];
            (x0 - n..=x0 + n).for_each(|x| add(&mut sum, at(x), 1.0));
            for (x, o) in (x0..).zip(o) {
                *o = sum;
                add(o, at(x - n - 1), f);
                add(o, at(x + n + 1), f);
                add(&mut sum, at(x + n + 1), 1.0);
                add(&mut sum, at(x - n), -1.0);
            }
        }
        // ...then down them.
        self.soft.resize(xs.len() * ys.len(), [0; 4]);
        let none = vec![[0.0f32; 4]; xs.len()];
        let at = |y: isize| if y < 0 || y >= sh as isize { &none[..] } else { &self.tmp[(y as usize - rows.start) * xs.len()..][..xs.len()] };
        let mut sums = none.clone();
        let (y0, n) = (ys.start as isize, n as isize);
        for y in y0 - n..=y0 + n {
            sums.iter_mut().zip(at(y)).for_each(|(s, p)| add(s, *p, 1.0));
        }
        let show = reveal as f32 / 255.0 / (S * S) as f32;
        let bg = bg.map(|v| v as f32);
        for (y, o) in (y0..).zip(self.soft.chunks_mut(xs.len())) {
            let (past, next, old) = (at(y - n - 1), at(y + n + 1), at(y - n));
            for (x, o) in o.iter_mut().enumerate() {
                let mut v = sums[x];
                add(&mut v, past[x], f);
                add(&mut v, next[x], f);
                let v = v.map(|v| v * k * k * show);
                let left = 1.0 - v[3] / 255.0;
                // 16 times as much, for what's between two of them.
                *o = std::array::from_fn(|i| ((v[i] + bg[i] * left) * 16.0 + 0.5) as u16);
                add(&mut sums[x], next[x], 1.0);
                add(&mut sums[x], old[x], -1.0);
            }
        }
    }
}

/// `src` over `dst`, `reveal` (of 255) of it. (Eight at a time: most are all there or nothing.)
fn lay(dst: &mut [Bgra], src: &[Bgra], reveal: u16) {
    let ((d8, dst), (s8, src)) = (dst.as_chunks_mut::<8>(), src.as_chunks::<8>());
    for (d, s) in d8.iter_mut().zip(s8) {
        if s.iter().fold(0, |a, s| a | s.a) == 0 {
            continue;
        }
        if reveal == 255 && s.iter().fold(255, |a, s| a & s.a) == 255 {
            *d = *s;
        } else {
            blend8(d, s, reveal);
        }
    }
    blend(dst, src, reveal);
}

/// [`blend`] with SSE2, which every 64-bit PC has, four at a time: in a panel full of text and soft
/// edges (Start) that was most of a frame.
fn blend8(dst: &mut [Bgra; 8], src: &[Bgra; 8], reveal: u16) {
    use std::arch::x86_64::*;
    for (d, s) in dst.as_chunks_mut::<4>().0.iter_mut().zip(src.as_chunks::<4>().0) {
        // SAFETY: four `Bgra` are the sixteen bytes read and written, wherever they are.
        unsafe {
            let (none, half, all) = (_mm_setzero_si128(), _mm_set1_epi16(128), _mm_set1_epi16(255));
            let by = |v, m| {
                let v = _mm_add_epi16(_mm_mullo_epi16(v, m), half); // `d255`
                _mm_srli_epi16::<8>(_mm_add_epi16(v, _mm_srli_epi16::<8>(v)))
            };
            let two = |d, s| {
                let s = by(s, _mm_set1_epi16(reveal as i16));
                let a = _mm_shufflehi_epi16::<0xff>(_mm_shufflelo_epi16::<0xff>(s));
                _mm_add_epi16(by(d, _mm_sub_epi16(all, a)), s)
            };
            let (under, over) = (_mm_loadu_si128(d.as_ptr().cast()), _mm_loadu_si128(s.as_ptr().cast()));
            let low = two(_mm_unpacklo_epi8(under, none), _mm_unpacklo_epi8(over, none));
            let high = two(_mm_unpackhi_epi8(under, none), _mm_unpackhi_epi8(over, none));
            _mm_storeu_si128(d.as_mut_ptr().cast(), _mm_packus_epi16(low, high));
        }
    }
}

fn blend(dst: &mut [Bgra], src: &[Bgra], reveal: u16) {
    for (d, s) in dst.iter_mut().zip(src) {
        let s = px(*s).map(|v| d255(v * reveal));
        let left = 255 - s[3];
        let f = |d: u8, s: u16| (d255(d as u16 * left) + s) as u8;
        *d = Bgra { b: f(d.b, s[0]), g: f(d.g, s[1]), r: f(d.r, s[2]), a: f(d.a, s[3]) };
    }
}

/// `line` (a pixel in `S`, 16 times as much) with those between: from the middle of one to the
/// middle of the next, for each.
fn spread(line: &[[u16; 4]], wide: &mut [[u8; 4 * S]]) {
    const F: [u16; 4 * S] = {
        let (mut f, mut i) = ([0; 4 * S], 0);
        while i < f.len() {
            (f[i], i) = ((i / 4 * 2 + 1) as u16, i + 1);
        }
        f
    };
    for (o, two) in wide.iter_mut().zip(line.windows(2)) {
        // (All of them at once: the processor does eight.)
        let [a, b]: [[u16; 4 * S]; 2] = [two[0], two[1]].map(|v| std::array::from_fn(|i| v[i % 4]));
        let v: [u16; 4 * S] = std::array::from_fn(|i| (a[i] * (2 * S as u16 - F[i]) + b[i] * F[i]) >> 7);
        *o = v.map(|v| v as u8);
    }
}

/// `soft` (of 256) of `from` (b, g, r, a) over `dst`, the rest what's there.
fn mix(dst: &mut [Bgra], from: &[u8], soft: u16) {
    // SAFETY: a `Bgra` is four bytes, any of them. (As bytes the processor mixes many at once.)
    let dst = unsafe { std::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u8>(), size_of_val(dst)) };
    for (d, s) in dst.iter_mut().zip(from) {
        *d = ((*s as u16 * soft + *d as u16 * (256 - soft)) >> 8) as u8;
    }
}

#[test]
fn whats_in_it_shows_inside_the_shape() {
    let (w, h) = (80usize, 60usize);
    let at = |b: &[Bgra], x: usize, y: usize| px(b[y * w + x]);
    // A white square at 30..40 x 20..30.
    let mut c = Caster::new(0);
    c.under = (0..w * h).map(|i| if (30..40).contains(&(i % w)) && (20..30).contains(&(i / w)) { Bgra { b: 255, g: 255, r: 255, a: 255 } } else { Bgra { b: 0, g: 0, r: 0, a: 0 } }).collect();
    let mut buf = vec![Bgra { b: 0, g: 0, r: 0, a: 0 }; w * h];
    let shape = |l: f32, t: f32, r: f32, b: f32| vec![(l, t), (r, t), (r, b), (l, b)];
    let full = Cast { line: shape(10.0, 10.0, 70.0, 50.0), bg: slint::Color::from_rgb_u8(20, 20, 20), cut: RECT { left: 10, top: 10, right: 70, bottom: 50 }, reveal: 1.0, rise: 0.0, blur: 0.0 };
    let r = c.cast(&mut buf, (w, h), &full, true, None).unwrap();
    assert_eq!((r.left, r.top, r.right, r.bottom), (10, 10, 70, 50));
    assert_eq!((at(&buf, 9, 20), at(&buf, 20, 20), at(&buf, 35, 25)), ([0; 4], [20, 20, 20, 255], [255; 4]));
    // The line round it, brighter than its glass, all of it opaque.
    assert!(at(&buf, 10, 30)[0] > 35 && at(&buf, 40, 10)[0] > 35 && at(&buf, 10, 30)[3] == 255 && at(&buf, 11, 30)[0] == 20);
    // Nothing new: nothing to do. Slint drew a part of it again: those rows.
    assert!(c.cast(&mut buf, (w, h), &full, false, None).is_none());
    let part = RECT { left: 30, top: 20, right: 40, bottom: 30 };
    let r = c.cast(&mut buf, (w, h), &full, false, Some(part)).unwrap();
    assert!(r == part && at(&buf, 35, 25) == [255; 4] && at(&buf, 45, 25) == [20, 20, 20, 255]);
    // Smaller, faint and lower: where it was is empty, the square 5 px down, half of it.
    let less = Cast { line: shape(20.0, 15.5, 60.0, 50.0), reveal: 0.5, rise: 5.0, ..full.clone() };
    let r = c.cast(&mut buf, (w, h), &less, false, None).unwrap();
    assert!(r.left == 10 && at(&buf, 15, 30) == [0; 4] && at(&buf, 35, 22)[0] == 20);
    assert!((130..146).contains(&at(&buf, 35, 30)[0]) && (110..146).contains(&at(&buf, 30, 15)[3]));
    // Blurred: spread out, as opaque as it was, and as much light in all.
    let sum = |b: &[Bgra]| (0..w * h).filter(|i| (14..66).contains(&(i % w)) && (14..46).contains(&(i / w))).map(|i| b[i].r as u32 - 20).sum::<u32>() as f32;
    for blur in [2.0, 4.0, 6.5] {
        c.cast(&mut buf, (w, h), &Cast { blur, ..full.clone() }, false, None);
        assert!(at(&buf, 35, 25)[0] > 60 && at(&buf, 42, 25)[0] > 20 && at(&buf, 42, 25)[3] == 255, "{blur}");
        assert!((sum(&buf) / (235.0 * 100.0) - 1.0).abs() < 0.06, "{blur}: {}", sum(&buf));
    }
}

#[test]
fn eight_at_a_time_as_one_by_one() {
    // Any amount of any colour over any other.
    let any = |i: usize, k: usize| {
        let a = (i * k * 37 % 256) as u16;
        let c = |n: usize| d255((i * n % 256) as u16 * a) as u8;
        Bgra { b: c(k), g: c(k + 40), r: c(k + 91), a: a as u8 }
    };
    let (under, over): (Vec<_>, Vec<_>) = (0..8003).map(|i| (any(i, 3), any(i, 7))).unzip();
    for reveal in [0, 1, 77, 128, 254, 255] {
        let (mut a, mut b) = (under.clone(), under.clone());
        lay(&mut a, &over, reveal);
        blend(&mut b, &over, reveal);
        assert!(a.iter().zip(&b).all(|(a, b)| px(*a) == px(*b)), "{reveal}");
    }
}

#[test]
fn a_frame_is_the_same_however_it_came() {
    const EMPTY: Bgra = Bgra { b: 0, g: 0, r: 0, a: 0 };
    // Rows of something up to the panel's sides, in a window that's just it and in one with `more` around.
    // With a `seed`, a part of it is other: off the small copy's steps, which it's then made again by.
    let part = RECT { left: 30, top: 21, right: 43, bottom: 34 };
    let under = move |(w, h): (usize, usize), more: usize, seed: usize| -> Vec<Bgra> {
        let at = |i: usize| ((i % w).wrapping_sub(more), (i / w).wrapping_sub(more));
        let seed = |x: usize, y: usize| if (30..43).contains(&x) && (21..34).contains(&y) { seed } else { 0 };
        (0..w * h).map(at).map(|(x, y)| if x < 96 && y < 80 && y % 13 > 3 && x % 17 > 4 { Bgra { b: (x * 5 + seed(x, y)) as u8 / 2, g: y as u8, r: 90, a: if x % 5 == 0 { 255 } else { 130 } } } else { EMPTY }).collect()
    };
    let frame = |more: usize, t: f32, blur: f32, reveal: f32| {
        let m = more as f32;
        let line = [(8.0, 70.0 - 60.0 * t), (88.0, 70.0 - 60.0 * t), (92.0, 74.0 - 60.0 * t), (92.0, 76.0), (4.0, 76.0), (4.0, 74.0 - 60.0 * t)];
        let cut = RECT { left: 4, top: (70.0 - 60.0 * t) as i32, right: 92, bottom: 70 };
        let i = more as i32;
        Cast { line: line.map(|p| (p.0 + m, p.1 + m)).to_vec(), bg: slint::Color::from_argb_u8(220, 38, 44, 55), cut: RECT { left: cut.left + i, top: cut.top + i, right: cut.right + i, bottom: cut.bottom + i }, reveal, rise: (1.0 - t) * 20.0, blur }
    };
    let made = |more: usize| {
        let size = (96 + 2 * more, 80 + 2 * more);
        let caster = move |seed| Caster { under: under(size, more, seed), ..Default::default() };
        (size, caster(0), vec![EMPTY; size.0 * size.1], caster)
    };
    let (small, mut a, mut on_a, of_a) = made(0);
    let (big, mut b, mut on_b, _) = made(40);
    // Out, with the blur going, a last bit with only its edges on the move, something in it changed, and back.
    let out = [(0.3, 10.0, 0.4), (0.6, 5.5, 1.0), (0.8, 2.5, 1.0), (0.98, 0.3, 1.0), (0.985, 0.2, 1.0), (1.01, 0.0, 1.0), (1.005, 0.0, 1.0), (1.0, 0.0, 1.0), (0.9, 1.4, 1.0), (0.5, 7.0, 0.7)];
    for (i, (t, blur, reveal)) in out.into_iter().enumerate() {
        let drawn = (i == 6).then(|| {
            a.under = under(small, 0, 99);
            b.under = under(big, 40, 99);
            part
        });
        a.cast(&mut on_a, small, &frame(0, t, blur, reveal), i == 0, drawn);
        b.cast(&mut on_b, big, &frame(40, t, blur, reveal), i == 0, drawn.map(|r| RECT { left: r.left + 40, top: r.top + 40, right: r.right + 40, bottom: r.bottom + 40 }));
        let mut on_new = vec![EMPTY; on_a.len()];
        let c = frame(0, t, blur, reveal);
        of_a(if i < 6 { 0 } else { 99 }).cast(&mut on_new, small, &c, true, None);
        // The same in a panel that fills the window: right up to the sides of this one.
        let mut on_all = on_new.clone();
        let all = Cast { line: vec![(0.0, 0.0), (96.0, 0.0), (96.0, 80.0), (0.0, 80.0)], cut: RECT { left: 0, top: 0, right: 96, bottom: 80 }, ..c.clone() };
        of_a(if i < 6 { 0 } else { 99 }).cast(&mut on_all, small, &all, true, None);
        for (p, (x, y)) in (0..on_a.len()).map(|p| (p, (p % 96, p / 96))) {
            assert_eq!(px(on_a[p]), px(on_new[p]), "frame {i}, {x}, {y}: not as drawn all at once");
            assert_eq!(px(on_a[p]), px(on_b[(y + 40) * big.0 + x + 40]), "frame {i}, {x}, {y}: the room around it shows");
            if (5..91).contains(&x) && (c.cut.top as usize + 6..70).contains(&y) {
                assert_eq!(px(on_a[p]), px(on_all[p]), "frame {i}, {x}, {y}: not as in a bigger panel");
            }
        }
    }
}
