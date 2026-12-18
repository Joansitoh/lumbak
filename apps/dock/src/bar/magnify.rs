//! The magnifier. Pure math, no UI: dock.rs feeds it the pointer and the tiles' rest centres
//! every animation frame and lays out what it returns: approach ramp (vertical zone), label,
//! several bubbles.

/// Approach zone left/right of the bubbles (logical px).
pub const SIDE_ZONE: f32 = 40.0;

/// Approach ramp: 0 at the outer edge of the zone around the bubbles
/// (`edge_gap` above and below, SIDE_ZONE left and right), 1 a bit inside them; the smallest of the
/// four edges, i.e. the one the pointer comes through. `bar`: (left, top, right, bottom) at rest.
pub fn ramp(p: (f32, f32), bar: (f32, f32, f32, f32), edge_gap: f32, tile: f32) -> f32 {
    let (l, t, r, b) = bar;
    let (v, h) = (edge_gap + (b - t) * 0.5, SIDE_ZONE + tile * 0.5);
    let c = |x: f32| x.clamp(0.0, 1.0);
    c((p.1 - (t - edge_gap)) / v).min(c((b + edge_gap - p.1) / v)).min(c((p.0 - (l - SIDE_ZONE)) / h)).min(c((r + SIDE_ZONE - p.0) / h))
}

/// How far a tile `d` px from the pointer grows, 0..1 of the full magnification (cosine falloff
/// over 2.6 tiles).
fn falloff(d: f32, tile: f32) -> f32 {
    ((std::f32::consts::PI * (d.abs() / (tile * 2.6)).min(1.0)).cos() + 1.0) / 2.0
}

/// How far the row reaches past its rest ends (left, right), at most, wherever the pointer is
/// along it, per unit of magnification (`max_scale` - 1; the growth is proportional to it): the
/// bubble takes that room as soon as the pointer is over it, so it doesn't resize while the
/// pointer moves along the icons. `centers`: rest centres; `tile`: icon + 10.
pub fn reach(centers: &[f32], tile: f32) -> (f32, f32) {
    let (Some(&lo), Some(&hi)) = (centers.first(), centers.last()) else { return (0.0, 0.0) };
    // The pointer every 1/32 of a tile, a tile and a half past either end (the approach zone).
    let (lo, hi) = (lo - tile * 1.5, hi + tile * 1.5);
    let steps = ((hi - lo) / (tile / 32.0)).ceil().max(1.0) as usize;
    let mut best = (0f32, 0f32);
    for k in 0..=steps {
        let x = lo + (hi - lo) * k as f32 / steps as f32;
        // As `step` lays them out: the first tile moves left by what grows before the pointer,
        // the last one right by the rest.
        let (mut before, mut total) = (0f32, 0f32);
        for &c in centers {
            let g = tile * falloff(x - c, tile);
            total += g;
            before += g * ((x - (c - tile / 2.0)) / tile).clamp(0.0, 1.0);
        }
        best = (best.0.max(before), best.1.max(total - before));
    }
    best
}

/// Tile pitch the falloff is measured in (logical px): `tile` = icon + 10.
pub struct Magnifier {
    pub scales: Vec<f32>,
    /// Px each tile slides so the point under the pointer stays put.
    pub offsets: Vec<f32>,
    /// Pointer x while magnifying, kept so the offsets ease out with the scales.
    last_x: Option<f32>,
}

impl Magnifier {
    pub fn new() -> Self {
        Magnifier { scales: Vec::new(), offsets: Vec::new(), last_x: None }
    }

    /// Nothing to animate: pointer gone and every tile back at rest.
    #[cfg(test)]
    pub fn idle(&self) -> bool {
        self.last_x.is_none()
    }

    /// One frame. `centers`: rest centre of each tile relative to the row's centre; `x`: pointer
    /// in the same coords (None: not over the dock); `tile`: icon + 10; `max_scale` 1 disables it.
    /// Fills `scales`/`offsets`; true while still moving.
    pub fn step(&mut self, centers: &[f32], x: Option<f32>, tile: f32, max_scale: f32, dt: f32) -> bool {
        let n = centers.len();
        if self.scales.len() != n {
            self.scales = vec![1.0; n];
            self.offsets = vec![0.0; n];
        }
        let k = 1.0 - 0.6f32.powf(dt * 60.0); // EASE 0.4 per 60 Hz frame, frame-rate independent
        let mut moving = false;
        for (s, c) in self.scales.iter_mut().zip(centers) {
            let t = x.map_or(1.0, |x| 1.0 + (max_scale - 1.0) * falloff(x - c, tile));
            *s += (t - *s) * k;
            if (t - *s).abs() < 0.002 {
                *s = t
            } else {
                moving = true
            }
        }
        if x.is_some() {
            self.last_x = x
        }
        let Some(lx) = self.last_x else {
            self.offsets.fill(0.0);
            return moving;
        };
        let before: f32 = centers.iter().zip(&self.scales).map(|(c, s)| tile * (s - 1.0) * ((lx - (c - tile / 2.0)) / tile).clamp(0.0, 1.0)).sum();
        let mut left = 0.0;
        for (o, s) in self.offsets.iter_mut().zip(&self.scales) {
            let g = tile * (s - 1.0);
            *o = left + g / 2.0 - before;
            left += g;
        }
        if !moving && x.is_none() {
            self.last_x = None
        }
        moving
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_bubble_holds_the_row_wherever_the_pointer_is() {
        let centers: Vec<f32> = (0..7).map(|i| (i as f32 - 3.0) * 54.0).collect();
        let r = reach(&centers, 50.0);
        assert!((r.0 - r.1).abs() < 1e-3 && r.0 > 0.0, "a symmetric row reaches as far both ways: {r:?}");
        // Wherever the pointer settles, the magnified row stays inside rest ± reach.
        for x in [-200.0, -81.0, -3.0, 0.0, 40.0, 150.0, 190.0] {
            let mut m = Magnifier::new();
            for _ in 0..300 {
                m.step(&centers, Some(x), 50.0, 1.6, 1.0 / 60.0);
            }
            let left = centers[0] + m.offsets[0] - 25.0 * m.scales[0];
            let right = centers[6] + m.offsets[6] + 25.0 * m.scales[6];
            assert!(left >= centers[0] - 25.0 - r.0 * 0.6 - 0.5 && right <= centers[6] + 25.0 + r.1 * 0.6 + 0.5, "{x}: {left} {right} {r:?}");
        }
        assert_eq!(reach(&[], 50.0), (0.0, 0.0));
    }

    #[test]
    fn grows_under_pointer_and_settles() {
        let centers = [-54.0, 0.0, 54.0];
        let mut m = Magnifier::new();
        for _ in 0..200 {
            m.step(&centers, Some(0.0), 50.0, 1.6, 1.0 / 60.0);
        }
        assert!((m.scales[1] - 1.6).abs() < 1e-3 && m.scales[0] > 1.0 && m.scales[0] < m.scales[1]);
        assert!(m.offsets[1].abs() < 1e-3, "the icon under the pointer stays put: {:?}", m.offsets);
        let mut frames = 0;
        while m.step(&centers, None, 50.0, 1.6, 1.0 / 60.0) {
            frames += 1;
        }
        assert!(frames < 60 && m.idle() && m.scales.iter().all(|&s| s == 1.0));
    }
}
