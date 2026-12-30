//! The little bar that is as the one chosen, and where lumbak stands by it.
use super::*;

/// How big the character is in that step and where its name goes under it. None: it is a small one, beside what there is.
pub(super) fn stands(step: Step) -> Option<(f32, f32)> {
    match step {
        Step::Hello => Some((BIG, 250.0)),
        Step::Ready => Some((BIG, 258.0)),
        _ => None,
    }
}

/// All landings and the whole path between them fit above the first line of text.
pub(super) fn places(step: Step, spots: &[(Shape, Act)], chosen: &Settings, glass: bool, (scale, w): (f32, f32)) -> Vec<Foothold> {
    if let Some((side, _)) = stands(step) {
        return vec![Foothold { mid: w / 2.0, foot: 146.0 * scale, side: side * scale }];
    }
    let small = |mid: f32| Foothold { mid: mid.clamp(124.0 * scale, w - 124.0 * scale), foot: 101.0 * scale, side: SMALL * scale };
    if step == Step::Know {
        return [-186.0, 0.0, 186.0].map(|x| small(w / 2.0 + x * scale)).to_vec();
    }
    let glass = glass && step == Step::Colour && !chosen.look.flat();
    let is = |spot: &&(Shape, Act)| matches!(&spot.1, Act::Become(to) if to == chosen);
    let at = if glass { spots.iter().rfind(is) } else { spots.iter().find(is) };
    let mid = at.map_or(w / 2.0, |(at, _)| at.x + at.w / 2.0);
    // Each swatch gets a distinct landing even near the close button.
    vec![small(if !glass && step == Step::Colour { w / 2.0 + (mid - w / 2.0) * 0.78 } else { mid })]
}

/// Where the leap to the real bar lands, whole on a screen `wide` px across, and where it goes in: the middle of what is at
/// `on`.
pub(super) fn landing(on: Shape, scale: f32, edge: Edge, wide: f32) -> [Foothold; 2] {
    let (mid, middle, side) = (on.x + on.w / 2.0, on.y + on.h / 2.0, 76.0 * scale);
    let into = Foothold { mid, foot: middle, side: 0.01 };
    // (There is only something to stand on where the bar is at the bottom.)
    let foot = if edge == Edge::Bottom { on.y } else { middle + 12.0 * scale };
    [Foothold { mid: mid.clamp(side * 0.5, wide - side * 0.5), foot, side }, into]
}

pub(super) fn reaction(step: Step, glass: bool) -> Mood {
    match step {
        Step::Hello => Mood::Wake,
        Step::Ready => Mood::Delight,
        Step::Colour if glass => Mood::Play,
        Step::Colour => Mood::Delight,
        Step::Know | Step::Look => Mood::Nod,
    }
}

/// Four islands, five apps and the status marks. The same shapes join into a single bar and split again.
pub(super) struct Model {
    pub(super) shapes: Vec<(Plate, Color)>,
    pub(super) glow: Mote,
    pub(super) accent: Color,
    pub(super) lit: bool,
    pub(super) ring: Plate,
}

pub(super) fn miniature(step: Step, chosen: &Settings, scale: f32, w: f32) -> Vec<(Shape, Color)> {
    let (flat, split) = (chosen.look.flat(), chosen.look == Look::Islands);
    let large = stands(step).is_some();
    let k = if large { 0.76 } else { 1.0 };
    let width = if flat { 596.0 } else { 544.0 } * k;
    let left = (w / scale - width) / 2.0;
    let y = if large { 158.0 } else { 111.0 };
    let h = if large { 32.0 } else { 26.0 };
    let gap = if split { 7.0 } else { 0.0 };
    let glass = !flat && chosen.islands_glass == Glass::Liquid;
    let dye = chosen.dye(accent::rgb());
    let [r, g, b, cover] = dye.on([TINT.R, TINT.G, TINT.B, TINT.A]);
    let ground = match chosen.look {
        Look::Windows10 => Color { A: 245, R: 12, G: 12, B: 14 },
        Look::Windows81 => Color { A: 255, R: 43, G: 108, B: 158 },
        Look::Windows7 => Color { A: 160, R: 89, G: 141, B: 190 },
        Look::WindowsVista => Color { A: 235, R: 26, G: 32, B: 38 },
        _ if glass && dye == Dye::default() => Color { A: 48, ..WHITE },
        _ if glass => Color { A: cover, R: r, G: g, B: b },
        // (What is behind it, blurred, under the bar's own tint.)
        _ => Color { A: 244, ..accent::colour(mix([64, 71, 94], [r, g, b], f32::from(cover) / 255.0)) },
    };
    let mut shapes = Vec::new();
    let mut set = |x: f32, down: f32, wide: f32, high: f32, radius: f32, tint| {
        let px = |v: f32| (v * scale).round();
        shapes.push((Shape { x: px(left + x), y: px(y + down + (h - high) / 2.0), w: px(left + x + wide) - px(left + x), h: px(high), r: px(radius) }, tint));
    };
    let light = Color { A: 202, ..WHITE };
    // (macOS': a menu bar and a Dock. Of the four parts two are not to be seen, behind the Dock.)
    if chosen.look == Look::Macos {
        let (bar, dock, down) = (6.0 - 0.5 * h, 24.0 * 5.0 + 10.0, 18.0); // (the character stands on the first)
        let from = (width - dock) / 2.0;
        set(0.0, bar, width, 12.0, 3.0, ground);
        set(from, down, dock, 26.0, 8.0, ground);
        for _ in 0..2 {
            set(width / 2.0, down, 1.0, 1.0, 0.0, Color { A: 0, ..WHITE });
        }
        set(8.0, bar, 40.0, 4.0, 2.0, accent::now());
        for n in 0..5 {
            set(from + 9.0 + 24.0 * n as f32, down, 16.0, 16.0, 4.5, if n == 1 { accent::now() } else { light });
        }
        for n in 0..3 {
            set(width - 84.0 + 12.0 * n as f32, bar, 4.0, 4.0, 2.0, light);
        }
        set(width - 42.0, bar, 32.0, 4.0, 2.0, light);
        return shapes;
    }
    let mut place = |x: f32, wide: f32, high: f32, radius: f32, tint| set(x, 0.0, wide, high, radius, tint);
    let mut x = 0.0;
    for fraction in [0.23, 0.42, 0.18, 0.17] {
        let wide = (width - 3.0 * gap) * fraction;
        place(x, wide, h, if split { h / 2.0 } else { 0.0 }, ground);
        x += wide + gap;
    }
    place(14.0, if flat { 12.0 } else { 0.23 * width - 32.0 }, if flat { 12.0 } else { 5.0 }, if flat { 1.0 } else { 2.5 }, accent::now());
    let start = if flat { 48.0 } else { width * 0.44 - 53.0 };
    for n in 0..5 {
        place(start + 24.0 * n as f32, 12.0, 12.0, if flat { 1.0 } else { 4.0 }, if n == 1 { accent::now() } else { light });
    }
    for n in 0..3 {
        place(width * 0.74 - 14.0 + 13.0 * n as f32, 5.0, 5.0, 2.5, light);
    }
    place(width * 0.91 - 16.0, 32.0, 5.0, 2.5, light);
    shapes
}

impl Model {
    pub(super) fn glow_at(body: &Body, mid: f32, large: bool) -> Berth {
        let scale = body.scale;
        let (y, w, h) = if large { (132.0, 670.0, 388.0) } else { (94.0, 490.0, 236.0) };
        Berth { mid: (mid, y * scale), size: (w * scale, h * scale) }
    }

    pub(super) fn glow(painter: &Painter, body: &Body, at: Berth) -> Result<Mote> {
        let halo = Mote::new(painter, (192.0, 192.0), at, |dc| {
            let ink = |a| Color { A: a, ..accent::now() };
            ball(dc, Shape { w: 192.0, h: 192.0, ..Shape::default() }, (0.5, 0.5), &[(0.0, ink(78)), (0.48, ink(28)), (1.0, ink(0))])
        })?;
        body.stage.visual().Children()?.InsertAtBottom(halo.visual())?;
        if body.moves {
            halo.visual().SetOpacity(0.0)?;
            halo.show(1.0, 260)?;
        }
        Ok(halo)
    }

    pub(super) fn new(painter: &Painter, step: Step, chosen: &Settings, body: &Body) -> Result<Self> {
        let mut shapes = Vec::new();
        for (at, tint) in miniature(step, chosen, body.scale, body.size.0) {
            let from = if body.moves { Shape { x: body.size.0 / 2.0, w: 1.0, ..at } } else { at };
            let plate = Plate::new(painter, from, tint)?;
            body.stage.visual().Children()?.InsertAtTop(plate.visual())?;
            plate.go(at)?;
            shapes.push((plate, tint));
        }
        let ring = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, Color { A: 0, ..WHITE })?;
        ring.edge_of(painter, 2.0 * body.scale, accent::LIVE)?;
        let ring = ring.hidden()?;
        body.stage.visual().Children()?.InsertAtTop(ring.visual())?;
        let glow = Self::glow(painter, body, Self::glow_at(body, body.size.0 / 2.0, stands(step).is_some()))?;
        Ok(Self { shapes, ring, glow, accent: accent::now(), lit: false })
    }

    pub(super) fn set(&mut self, step: Step, chosen: &Settings, body: &Body, target: Option<Shape>) -> Result<()> {
        for ((plate, was), (at, tint)) in self.shapes.iter_mut().zip(miniature(step, chosen, body.scale, body.size.0)) {
            if at != plate.to() {
                if body.moves { plate.go(at)? } else { plate.put(at)? }
            }
            if *was != tint {
                if body.moves { plate.tint(tint)? } else { plate.tint_now(tint)? }
                *was = tint;
            }
        }
        if let Some(at) = target && at != self.ring.to() {
            if !body.moves || !self.lit { self.ring.put(at)? } else { self.ring.go(at)? }
        }
        if self.lit != target.is_some() {
            self.lit = target.is_some();
            let seen = if self.lit { 1.0 } else { 0.0 };
            if body.moves { self.ring.fade_after(if self.lit { 220 } else { 0 }, seen)? } else { self.ring.visual().SetOpacity(seen)? }
        }
        Ok(())
    }
}
