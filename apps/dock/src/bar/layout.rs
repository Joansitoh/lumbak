//! Where a dock's bubbles go: their order (`bubbleOrder`) and x / width per bar shape, and how
//! they glide between layouts.
use super::dock::EDGE_GAP;
use std::time::Instant;

/// Space between bubbles.
pub(super) const BUBBLE_GAP: f32 = 8.0;

/// A bubble: the main bar plus whatever the user split off (src/routes/+page.svelte `bubbles`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Seg {
    Start,
    Main,
    Tray,
    /// P5: widget card n of the dock's `cards`.
    Card(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Pill,
    Full,
    Spread,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    pub seg: Seg,
    pub x: f32,
    pub w: f32,
}

/// The bubbles gliding from where they were to `target`. A bubble that splits off comes out of
/// the main bar's end (a new widget card grows from its middle); one that goes away (`gone`, its
/// start and end) sinks back into the main bar. `tray_x`: where the tray icons were, so they glide
/// between the row and their own bubble too.
pub(super) struct Slide {
    pub(super) from: Vec<Placed>,
    pub(super) gone: Vec<(Placed, Placed)>,
    /// Set when the tray moves between the row and its own bubble.
    pub(super) tray_x: Option<f32>,
    pub(super) t0: Instant,
}

/// Where a bubble that appears or disappears starts or ends, next to main bar `m`.
pub(super) fn tucked(p: &Placed, m: &Placed) -> Placed {
    let x = match p.seg {
        Seg::Card(_) => return Placed { seg: p.seg, x: p.x + p.w / 2.0, w: 0.0 },
        _ if p.x + p.w / 2.0 > m.x + m.w / 2.0 => m.x + m.w - p.w,
        _ => m.x,
    };
    Placed { seg: p.seg, x, w: p.w }
}

/// The `present` bubble keys ("main", "start", "tray", "w:<id>" / "g:<group>") in the user's
/// `bubbleOrder`, as indices into `present`; new ones: Start on the left, each new widget card
/// right after the bar (+page.svelte `bubbles`), the rest at the end.
pub fn bubble_order(saved: &[String], present: &[&str]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for k in saved {
        if let Some(i) = present.iter().position(|p| p == k)
            && !out.contains(&i)
        {
            out.push(i);
        }
    }
    for (i, k) in present.iter().enumerate() {
        if out.contains(&i) {
            continue;
        }
        if *k == "start" {
            out.insert(0, i);
        } else if k.starts_with("w:") || k.starts_with("g:") {
            out.insert(out.iter().position(|&j| present[j] == "main").map_or(out.len(), |m| m + 1), i);
        } else {
            out.push(i);
        }
    }
    out
}

/// x and width of each bubble (`items`: segment and its pill width, `Main` among them).
/// Pill: all together, centred. Full: edge to edge, the main bar takes what the others leave.
/// Spread: side bubbles at the screen edges, the main bar at the exact centre unless a neighbour
/// is in the way (then right next to it).
pub fn place(win_w: f32, shape: Shape, items: &[(Seg, f32)]) -> Vec<Placed> {
    let mut w: Vec<f32> = items.iter().map(|i| i.1).collect();
    let mi = items.iter().position(|i| i.0 == Seg::Main).unwrap_or(0);
    let gaps = BUBBLE_GAP * items.len().saturating_sub(1) as f32;
    let mut x = vec![0.0; items.len()];
    match shape {
        Shape::Pill | Shape::Full => {
            if shape == Shape::Full {
                w[mi] = (win_w - 2.0 * EDGE_GAP - gaps - (w.iter().sum::<f32>() - w[mi])).max(w[mi]);
            }
            let mut at = if shape == Shape::Full { EDGE_GAP } else { (win_w - w.iter().sum::<f32>() - gaps) / 2.0 };
            for (x, w) in x.iter_mut().zip(&w) {
                *x = at;
                at += w + BUBBLE_GAP;
            }
        }
        Shape::Spread => {
            let mut at = EDGE_GAP;
            for i in 0..mi {
                x[i] = at;
                at += w[i] + BUBBLE_GAP;
            }
            let lo = at;
            let mut at = win_w - EDGE_GAP;
            for i in (mi + 1..w.len()).rev() {
                at -= w[i];
                x[i] = at;
                at -= BUBBLE_GAP;
            }
            let hi = at - w[mi];
            x[mi] = ((win_w - w[mi]) / 2.0).max(lo).min(hi.max(lo));
        }
    }
    items.iter().zip(x).zip(w).map(|((i, x), w)| Placed { seg: i.0, x, w }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubbles_place_and_order() {
        let at = |p: &[Placed], s| p.iter().find(|p| p.seg == s).map(|p| (p.x, p.w)).unwrap();
        let items = [(Seg::Start, 60.0), (Seg::Main, 300.0), (Seg::Tray, 100.0)];
        // Pill: together, centred.
        let p = place(1000.0, Shape::Pill, &items);
        assert_eq!(at(&p, Seg::Start).0, (1000.0 - 460.0 - 16.0) / 2.0);
        assert_eq!(at(&p, Seg::Tray).0 + 100.0, 1000.0 - at(&p, Seg::Start).0);
        // Full: edge to edge, the main bar takes the rest.
        let p = place(1000.0, Shape::Full, &items);
        assert_eq!((at(&p, Seg::Main).1, at(&p, Seg::Tray).0 + 100.0), (980.0 - 160.0 - 16.0, 990.0));
        // Spread: sides at the edges, main at the exact centre while it fits...
        let p = place(1000.0, Shape::Spread, &items);
        assert_eq!((at(&p, Seg::Start).0, at(&p, Seg::Main).0, at(&p, Seg::Tray).0), (10.0, 350.0, 890.0));
        // ...and next to the neighbour when it doesn't.
        let p = place(1000.0, Shape::Spread, &[(Seg::Start, 400.0), (Seg::Main, 300.0)]);
        assert_eq!(at(&p, Seg::Main).0, 10.0 + 400.0 + BUBBLE_GAP);
        // Order: saved first, new Start on the left, each new widget card right after the bar.
        let saved: Vec<String> = ["tray", "main", "w:clock", "gone", "g:a"].map(String::from).into();
        let order = |saved: &[String], present: &[&'static str]| bubble_order(saved, present).into_iter().map(|i| present[i]).collect::<Vec<_>>();
        assert_eq!(order(&saved, &["main", "start", "tray", "w:clock", "g:a"]), ["start", "tray", "main", "w:clock", "g:a"]);
        assert_eq!(order(&[], &["main", "tray", "w:x"]), ["main", "w:x", "tray"]);
        // Two new cards: +page.svelte splices each one right after main (so the later one comes first).
        assert_eq!(order(&saved, &["main", "tray", "w:clock", "w:new1", "g:new2"]), ["tray", "main", "g:new2", "w:new1", "w:clock"]);
    }
}
