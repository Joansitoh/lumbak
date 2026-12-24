//! Start pouring out of its island (the Islands design), as a widget's bubble grows into its panel
//! (widgets/grow.rs, the same springs), but the bar stays: the panel rises from the island Start's
//! button is in and stays joined to it, one shape with a neck into the bar, over the others, which
//! keep their places. The window sits under the bar's, whose island only gives up its glass
//! (`Dock::pour`): its icons are drawn over the neck. The search box, the grid, the board, Windows
//! 10's and the classic one do; the ones as tall as the screen or as big as it, and all of them
//! where nothing can grow (another design, a vertical bar, the flat look, Windows' animations off,
//! no room), come as always.
use super::*;
use crate::widgets::grow::{Grown, Origin, RIM};

/// Between the panel and the bar, as between two bubbles; what's kept to the monitor's edges.
const GAP: f32 = 8.0;
const EDGE: f32 = 8.0;
/// The panel's corners, and those where it meets the neck.
const CORNER: f32 = 20.0;
const JOIN: f32 = 12.0;
/// Around it all in the window, for the springs to go past: each side (the island may grow too), and
/// away from the bar.
const SLACK: (f32, f32) = (40.0, 36.0);

/// A rectangle in floats: left, top, right, bottom.
type Rect4 = [f32; 4];

pub(super) struct Pour {
    pub(super) dock: HWND,
    /// The bar is at the bottom.
    up: bool,
    pub(super) g: Grown,
    bg: slint::Color,
    /// In the window (logical px): the panel at its tallest, and the island as the bar draws it now.
    panel: Rect4,
    neck: Rect4,
    round: f32,
    /// How tall the content is drawn: it glides to the layout's height.
    high: f32,
}

/// What kind of menu pours: not the ones as big or as tall as the screen.
fn pours(kind: Kind) -> bool {
    !matches!(kind, Kind::Full | Kind::Win8 | Kind::Side)
}

/// Room over the box for what sticks out of it (the classic picture).
fn over(kind: Kind) -> f32 {
    if kind == Kind::Classic { -FRAME[1] } else { 0.0 }
}

/// The menu poured out of island `o`: its layout, its window (screen px) and the rest. None: it doesn't
/// fit, or it isn't one that does. `place`: where along the bar (`start_position`), as far as it
/// stays joined; by itself, over the island.
pub(super) fn fit(kind: Kind, place: &str, o: &Origin, at: &menu::At, name_w: f32) -> Option<(Geo, POINT, SIZE, Pour)> {
    if !pours(kind) || at.edge.vertical() {
        return None;
    }
    let (k, m, b, up) = (at.scale, at.mon, o.rect, at.edge == Position::Bottom);
    let px = |v: f32| (v * k).round() as i32;
    let high = if up { b.top - m.top } else { m.bottom - b.bottom } as f32 / k - GAP - EDGE - 2.0 * RIM - over(kind);
    let wide = (m.right - m.left) as f32 / k - 2.0 * (EDGE + RIM);
    let mut g = Geo::of(kind, wide, high, name_w);
    if g.w > wide || g.tall > high {
        return None;
    }
    let (w, h) = (px(g.w + 2.0 * RIM), px(g.tall + over(kind) + 2.0 * RIM));
    let (lo, hi) = (m.left + px(EDGE), m.right - px(EDGE) - w);
    let x = match place {
        "left" => lo,
        "center" => (m.left + m.right - w) / 2,
        "right" => hi,
        _ => (b.left + b.right - w) / 2,
    };
    // The island's whole top (or the panel's whole bottom) between their corners.
    let (one, other) = (b.right + px(CORNER) - w, b.left - px(CORNER));
    let (one, other) = if one <= other { (one, other) } else { (b.left + px(CORNER), b.right - px(CORNER) - w) };
    let x = if one <= other { x.clamp(one, other) } else { (b.left + b.right - w) / 2 }.clamp(lo.min(hi), hi);
    let (top, bottom) = if up { (b.top - px(GAP) - h, b.top - px(GAP)) } else { (b.bottom + px(GAP), b.bottom + px(GAP) + h) };
    let pos = POINT { x: x.min(b.left) - px(SLACK.0), y: if up { top - px(SLACK.1) } else { b.top } };
    let size = SIZE { cx: (x + w).max(b.right) + px(SLACK.0) - pos.x, cy: if up { b.bottom } else { bottom + px(SLACK.1) } - pos.y };
    let r = |r: RECT| [r.left - pos.x, r.top - pos.y, r.right - pos.x, r.bottom - pos.y].map(|v| v as f32 / k);
    let p = Pour { dock: o.dock, up, g: Grown::new(0, o, at.hz).heavy(), bg: o.bg, panel: r(RECT { left: x, top, right: x + w, bottom }), neck: r(b), round: o.radius, high: g.h };
    (g.pad, g.pad_y) = (p.panel[0] + RIM, p.top(&g));
    Some((g, pos, size, p))
}

impl Pour {
    /// Where the box starts, down the window: by the bar's side of the panel.
    pub(super) fn top(&self, g: &Geo) -> f32 {
        if self.up { self.panel[3] - RIM - g.h } else { self.panel[1] + RIM + over(g.kind) }
    }

    /// The island as the bar draws it now (screen px): the neck goes with it.
    pub(super) fn follow(&mut self, r: RECT, pos: POINT, k: f32) {
        (self.neck[0], self.neck[2]) = ((r.left - pos.x) as f32 / k, (r.right - pos.x) as f32 / k);
    }

    /// It's still moving for a box `h` tall.
    pub(super) fn moving(&self, h: f32) -> bool {
        self.g.moving() || self.high != h
    }

    pub(super) fn dress(&self, ui: &StartUi) {
        ui.set_pour(true);
        ui.set_pour_bg(self.bg);
    }

    /// Draw `ui`'s shape as far as it is; what to blur of it ([`Layered::melt`]).
    pub(super) fn draw(&mut self, ui: &StartUi, g: &Geo, dt: f32, k: f32) -> (RECT, f32) {
        self.high += (g.h - self.high) * (1.0 - (-dt / 0.045).exp());
        if (self.high - g.h).abs() < 0.5 {
            self.high = g.h;
        }
        let (wide, tall) = (self.g.t(), self.g.tall());
        let ([nl, nt, nr, nb], [pl, pt, pr, pb]) = (self.neck, self.panel);
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t.max(0.0);
        let less = g.h - self.high; // the box is drawn this much lower than it's laid out
        let (l, r) = (mix(nl, pl, wide), mix(nr, pr, wide));
        // Out of the island's top edge; the gap over the others opens as it widens.
        let (t, b) = if self.up {
            let b = mix(nt, pb, wide.min(1.0));
            (mix(nt, pb - 2.0 * RIM - over(g.kind) - self.high, tall).min(b), b)
        } else {
            let t = mix(nb, pt, wide.min(1.0));
            (t, mix(nb, pt + 2.0 * RIM + over(g.kind) + self.high, tall).max(t))
        };
        ui.set_shape(outline([l, t, r, b], self.neck, self.up, self.round).into());
        // Down to the island where the panel is the narrower one.
        let (ct, cb) = if self.up { (t, if l > nl && r < nr { nt } else { b }) } else { (if l > nl && r < nr { nb } else { t }, b) };
        (ui.set_gx(l), ui.set_gy(ct), ui.set_gw(r - l), ui.set_gh(cb - ct));
        ui.set_gr(CORNER.min((r - l).min(cb - ct) / 2.0).max(0.0));
        let (reveal, rise, blur) = crate::widgets::grow::look(tall, k);
        ui.set_reveal(reveal);
        ui.set_rise(if self.up { rise + less } else { -rise });
        let px = |v: f32| (v * k).round() as i32;
        (RECT { left: px(l), top: px(ct), right: px(r), bottom: px(cb) }, blur)
    }
}

impl Open {
    /// Under the bar again, whose icons go over the neck (taking the focus raised it).
    pub(super) fn tuck(&self) {
        if let Some(p) = &self.pour {
            self.layer.show_under(p.dock);
        }
    }

    /// The poured shape as it is this frame.
    pub(super) fn pour_on(&mut self) {
        if let Some(p) = &mut self.pour {
            let dt = 1.0 / self.hz.max(30) as f32;
            self.layer.melt = vec![p.draw(&self.ui, &self.g, dt, self.scale)];
        }
    }
}

/// The panel and the island as one shape (SVG path commands, logical px), rounded where they meet:
/// around the panel, then down (`up`) into the island.
fn outline([l, t, r, b]: Rect4, [nl, nt, nr, nb]: Rect4, up: bool, round: f32) -> String {
    // As if the bar were below; else upside down.
    let flip = |y: f32| if up { y } else { -y };
    let (t, b, nt, nb) = if up { (t, b, nt, nb) } else { (-b, -t, -nb, -nt) };
    let mut v = vec![(l, t, CORNER), (r, t, CORNER)];
    // The panel wider than the island on that side: its own corner, then into the neck. Narrower: onto
    // the island, then its corner.
    let side = |edge: f32, neck: f32, past: bool| if past { [(edge, b, CORNER), (neck, b, JOIN)] } else { [(edge, nt, JOIN), (neck, nt, round)] };
    v.extend(side(r, nr, r > nr));
    v.extend([(nr, nb, round), (nl, nb, round)]);
    v.extend(side(l, nl, l < nl).into_iter().rev());
    let n = v.len();
    let mut out = String::new();
    for i in 0..n {
        let (p, c, q) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n]);
        let len = |a: (f32, f32, f32), b: (f32, f32, f32)| (a.0 - b.0).abs() + (a.1 - b.1).abs();
        let rad = c.2.min(len(p, c) / 2.0).min(len(c, q) / 2.0);
        // `by` from the corner towards `a`.
        let on = |a: (f32, f32, f32), by: f32| (c.0 + (a.0 - c.0).signum() * by.min((a.0 - c.0).abs()), flip(c.1 + (a.1 - c.1).signum() * by.min((a.1 - c.1).abs())));
        let ((x0, y0), (x1, y1), (x2, y2), (x3, y3)) = (on(p, rad), on(p, rad * 0.448), on(q, rad * 0.448), on(q, rad));
        out += &format!("{}{x0:.2} {y0:.2}C{x1:.2} {y1:.2} {x2:.2} {y2:.2} {x3:.2} {y3:.2}", if i == 0 { 'M' } else { 'L' });
    }
    out + "Z"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every corner's place and every end of the path, as numbers.
    fn nums(s: &str) -> Vec<f32> {
        s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter(|t| !t.is_empty()).map(|t| t.parse().unwrap()).collect()
    }

    #[test]
    fn one_shape_from_the_island_to_the_panel() {
        let neck = [100.0, 500.0, 200.0, 540.0];
        // Closed: the island itself, whatever the panel is about to be.
        let n = nums(&outline([100.0, 500.0, 200.0, 500.0], neck, true, 20.0));
        let ends = |n: &[f32]| {
            let (x, y): (Vec<f32>, Vec<f32>) = n.chunks(2).map(|c| (c[0], c[1])).unzip();
            let f = |v: &[f32]| (v.iter().copied().fold(f32::MAX, f32::min), v.iter().copied().fold(f32::MIN, f32::max));
            (f(&x), f(&y))
        };
        assert_eq!(ends(&n), ((100.0, 200.0), (500.0, 540.0)));
        // Open: from the panel's corners to the island's bottom; upside down the same.
        let n = nums(&outline([10.0, 40.0, 400.0, 492.0], neck, true, 20.0));
        assert_eq!(ends(&n), ((10.0, 400.0), (40.0, 540.0)));
        let n = nums(&outline([10.0, 48.0, 400.0, 500.0], [100.0, 0.0, 200.0, 40.0], false, 20.0));
        assert_eq!(ends(&n), ((10.0, 400.0), (0.0, 500.0)));
    }

    #[test]
    fn it_fits_and_stays_joined() {
        let mon = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        for (edge, y) in [(Position::Bottom, 1032), (Position::Top, 8)] {
            let at = menu::At { dock: "main".into(), mon, scale: 1.0, hz: 60, up: edge == Position::Bottom, edge };
            for (left, right) in [(20, 70), (700, 1200), (1850, 1900), (100, 1800)] {
                let o = Origin { dock: HWND::default(), rect: RECT { left, top: y, right, bottom: y + 40 }, radius: 18.0, bg: Default::default() };
                for kind in [Kind::Classic, Kind::Grid, Kind::Tiles, Kind::Search, Kind::Board] {
                    for place in ["", "left", "center", "right"] {
                        let (g, pos, size, p) = fit(kind, place, &o, &at, 80.0).unwrap();
                        let (l, r) = (pos.x + p.panel[0] as i32, pos.x + p.panel[2] as i32);
                        assert!(l >= 8 && r <= 1912 && r > left && l < right, "{kind:?} {place} {l} {r}");
                        // The box is inside the panel, the panel inside the window.
                        assert!(g.pad >= p.panel[0] && g.pad + g.w <= p.panel[2] && g.pad_y - over(kind) >= p.panel[1] && g.pad_y + g.h <= p.panel[3]);
                        assert!(p.panel[1] >= 0.0 && p.panel[3] <= size.cy as f32 && p.neck[3] <= size.cy as f32);
                    }
                }
                for kind in [Kind::Full, Kind::Win8, Kind::Side] {
                    assert!(fit(kind, "", &o, &at, 80.0).is_none());
                }
            }
        }
        // A screen too low for the grid: it comes as always.
        let low = RECT { bottom: 600, ..mon };
        let at = menu::At { dock: "main".into(), mon: low, scale: 1.0, hz: 60, up: true, edge: Position::Bottom };
        let o = Origin { dock: HWND::default(), rect: RECT { left: 700, top: 552, right: 1200, bottom: 592 }, radius: 18.0, bg: Default::default() };
        assert!(fit(Kind::Grid, "", &o, &at, 80.0).is_none() && fit(Kind::Board, "", &o, &at, 80.0).is_some());
    }
}
