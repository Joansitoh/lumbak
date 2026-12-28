//! The liquid look of one glass, by the compositor alone: what is behind it (behind.rs), blurred, seen through rings one inside
//! the other that each shrink it a bit differently, and light on its edge.
//!
//! What is behind is drawn and blurred again each time it, its place or its size is another, which on a panel takes longer than a frame.
//! So it is a still piece of the monitor, as big as all the way the glass is going to take, and the glass goes over it: only the rings,
//! which are told where they are, are drawn at each frame. And once more for each brush with a place of its own: so there is one brush
//! that all the rings share, and the map of each is told inside its effect.
//! Everything is tied by expressions to the numbers of the glass, as the rest of it is: nothing of ours runs while it moves.
//!
//! The rings are a hundred visuals, which the compositor goes through on one thread, and with them told anew at each frame it made one in
//! three of those a monitor at 240 Hz asks for. So they, the light and the shadow are pictures of the glass as it was last still ([`Bend::fit`]):
//! as it leaves, its edge fades where it was, over what is behind, blurred, which is all there is to draw on the way; and
//! as it stops the edge of the new one comes.
use crate::effect;
use std::cell::Cell;
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::*;
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::Vector2;

/// From the rim to where the glass is flat. Fewer are seen as steps in a thin line that goes under a pill.
const RINGS: usize = 14;
/// The blur's deviation on a pill and on a panel, px at 100 %.
const BLUR: (f32, f32) = (3.2, 9.6);
/// How far out of the glass what is behind still colours it, px at 100 %: little, as the rim looks in.
pub(crate) const NEAR: f32 = 6.0;
/// How much of the light on the edge there is.
const LIGHT: f32 = 0.5;
/// How much less far in red is seen at the edge, and how much further blue; and in how many rings from the rim: further in it is less than
/// half a px.
const PARTS: f32 = 0.18;
const PARTED: usize = 6;
/// How much brighter what is behind is seen at the rim, and less and less in those rings: the edge glows with its colours.
const GLOW: f32 = 1.5;
/// How far from the pointer the edge shines, px at 100 %, and how much.
const GLINT: (f32, f32) = (120.0, 0.85);
/// The surfaces grow by so many px at once: a new size is a new surface.
const STEP: f32 = 64.0;
/// How long its edge takes to go as it leaves, and to come as it stops, ms.
const GOES: i64 = 110;
const COMES: i64 = 220;

/// What all the glasses of a monitor are bent with.
pub(crate) struct Tools {
    pub soft: CompositionEffectFactory,
    pub bent: CompositionEffectFactory,
    pub parted: CompositionEffectFactory,
}

impl Tools {
    pub fn new(comp: &Compositor) -> Result<Self> {
        Ok(Tools { soft: effect::frost(comp)?, bent: effect::bent(comp)?, parted: effect::parted(comp)? })
    }
}

/// What the numbers in an expression are of: "p" the glass, "s" the row it slides in, "w" the two pills that run together in it, with
/// the line around them (or that alone, of what is one but no box), and "l" its monitor's lens.
pub(crate) struct Of<'a> {
    pub p: &'a CompositionPropertySet,
    pub slide: Option<&'a CompositionPropertySet>,
    pub water: Option<&'a (Option<CompositionPropertySet>, CompositionPathGeometry)>,
    /// "on": how much of the bend has come over the blur. "lit", "lx", "ly": whether the pointer is there, and where in the monitor.
    pub state: &'a CompositionPropertySet,
    /// Its row goes up and down.
    pub stands: bool,
    pub scale: f32,
}

/// Many visuals, or lines that take long to draw, over a glass and `more` px around it. The compositor goes through each of them at every
/// frame that anything on the monitor changes: so there is one picture of them in their place, which it draws again
/// only if something in it changes.
pub(crate) struct Kept {
    pub visual: ContainerVisual,
    pub live: ContainerVisual,
    of: CompositionVisualSurface,
    picture: SpriteVisual,
    more: f32,
    is: Cell<bool>,
    /// Two pills that run together have another outline at each frame, and no picture: on their way what it is of is there itself.
    lives: bool,
}

impl Kept {
    /// Of nothing yet: it goes into `live`. `p` are the numbers of the glass it is of.
    fn new(comp: &Compositor, p: &CompositionPropertySet, more: f32, lives: bool) -> Result<Self> {
        let (visual, live, picture) = (comp.CreateContainerVisual()?, comp.CreateContainerVisual()?, comp.CreateSpriteVisual()?);
        // (What a surface is of has nobody over it to be as smooth as: without this every curve in it goes in steps.)
        live.SetBorderMode(CompositionBorderMode::Soft)?;
        // (By itself, for it is also what a surface is of.)
        crate::coat::tie(comp, p, &live.cast()?, h!("Size"), &format!("Vector2(p.w + {more}, p.h + {more})"))?;
        if lives { visual.Children()?.InsertAtTop(&live)? } else { visual.Children()?.InsertAtTop(&picture)? }
        let (of, brush) = surface(comp, &live.cast()?)?;
        picture.SetBrush(&brush)?;
        Ok(Kept { visual, live, of, picture, more, is: Cell::new(false), lives })
    }

    /// Still, and that big; or on its way.
    fn keep(&self, still: Option<(f32, f32)>) -> Result<()> {
        if let Some((w, h)) = still {
            let size = Vector2 { X: (w + self.more).ceil(), Y: (h + self.more).ceil() };
            self.of.SetSourceSize(size)?;
            self.picture.SetSize(size)?;
        }
        if self.is.replace(still.is_some()) == still.is_some() || !self.lives {
            return Ok(());
        }
        let all = self.visual.Children()?;
        all.RemoveAll()?;
        if still.is_some() { all.InsertAtTop(&self.picture) } else { all.InsertAtTop(&self.live) }
    }
}

/// The shadow of a glass with any sides, by a picture of a small one's: its corners as they are, and what is between them made longer.
/// (Windows' own brush for that stretches all of it when it is of a living picture.)
struct Shade {
    /// The small one's numbers.
    small: CompositionPropertySet,
    /// Each with where it is, across and down: the first end, between them or the other end.
    parts: Vec<(SpriteVisual, CompositionVisualSurface, [usize; 2])>,
    reach: f32,
    round: Cell<f32>,
}

impl Shade {
    /// In that, which is as big as the shadow.
    fn on(comp: &Compositor, over: &ContainerVisual, scale: f32, reach: f32) -> Result<Self> {
        let small = comp.CreatePropertySet()?;
        ["w", "h", "r"].iter().try_for_each(|name| small.InsertScalar(&HSTRING::from(*name), 0.0))?;
        let all = comp.CreateContainerVisual()?;
        all.SetBorderMode(CompositionBorderMode::Soft)?;
        crate::coat::tie(comp, &small, &all.cast()?, h!("Size"), &format!("Vector2(p.w + {0}, p.h + {0})", 2.0 * reach))?;
        all.Children()?.InsertAtTop(&crate::lens::shade(comp, &small, scale)?)?;
        // (The glass covers its middle.)
        let parts = (0..9).filter(|n| *n != 4).map(|n| {
            let (part, (of, brush), at) = (comp.CreateSpriteVisual()?, surface(comp, &all.cast()?)?, [n % 3, n / 3]);
            brush.SetStretch(CompositionStretch::Fill)?;
            part.SetBrush(&brush)?;
            let [x, y] = at.map(|at| if at == 1 { 1.0 } else { 0.0 });
            part.SetRelativeSizeAdjustment(Vector2 { X: x, Y: y })?;
            let [x, y] = at.map(|at| if at == 2 { 1.0 } else { 0.0 });
            part.SetRelativeOffsetAdjustment(windows_numerics::Vector3 { X: x, Y: y, Z: 0.0 })?;
            over.Children()?.InsertAtTop(&part)?;
            Ok((part, of, at))
        });
        let parts = parts.collect::<Result<_>>()?;
        Ok(Shade { small, parts, reach, round: Cell::new(-1.0) })
    }

    /// Of one with corners that round. (On its way, the smaller of the two: in what is lower than its corners there would be no room for them.)
    fn fit(&self, round: f32, moves: bool) -> Result<()> {
        let was = self.round.get();
        let round = if moves && was >= 0.0 { round.floor().min(was) } else { round.floor() };
        if self.round.replace(round) == round {
            return Ok(());
        }
        let (side, corner) = (2.0 * round + 2.0, self.reach + round);
        [(h!("w"), side), (h!("h"), side), (h!("r"), round)].into_iter().try_for_each(|(name, v)| self.small.InsertScalar(name, v))?;
        for (part, of, at) in &self.parts {
            // (Where it starts, how long it is; and of the small one from where, and how much.)
            let [(x, w, from_x, long_x), (y, h, from_y, long_y)] = at.map(|at| match at {
                0 => (0.0, corner, 0.0, corner),
                1 => (corner, -2.0 * corner, corner, 2.0),
                _ => (-corner, corner, corner + 2.0, corner),
            });
            part.SetOffset(windows_numerics::Vector3 { X: x, Y: y, Z: 0.0 })?;
            part.SetSize(Vector2 { X: w, Y: h })?;
            of.SetSourceOffset(Vector2 { X: from_x, Y: from_y })?;
            of.SetSourceSize(Vector2 { X: long_x, Y: long_y })?;
        }
        Ok(())
    }
}

pub(crate) struct Bend {
    /// The rings, under the tint; the light, over it; and the shadow, under all and as far around as it reaches.
    pub glass: ContainerVisual,
    pub light: ContainerVisual,
    pub shade: ContainerVisual,
    /// What the shadow itself is, and what it is put in.
    pub ink: (Visual, ContainerVisual),
    kept: Vec<Kept>,
    shadow: Option<Shade>,
    /// The numbers of the glass as it was last still, that the pictures are of; none of two that run together.
    last: Option<CompositionPropertySet>,
    /// And whether it is still, and how big; none before the first time.
    still: Cell<Option<(bool, f32, f32)>>,
    behind: CompositionVisualSurface,
    soft: SpriteVisual,
    blurred: CompositionVisualSurface,
    near: f32,
    /// What the expressions count with; and among it ("rx", "ry") where in the monitor what is behind starts, and ("seen") how much of the edge
    /// is there.
    pub numbers: CompositionPropertySet,
    /// The piece of the monitor there is behind: its left, its top, its right and its foot.
    has: Cell<[f32; 4]>,
}

/// The piece of the monitor to have behind for a glass that takes `at` (left, top, right, foot), with `had` there already: on its way
/// (`moves`), no less than there is, for the one it is going over not to change under it.
fn piece(at: [f32; 4], had: [f32; 4], moves: bool) -> [f32; 4] {
    let [l, t, r, b] = at;
    if !moves {
        let (l, t) = (l.floor(), t.floor());
        let long = |v: f32| (v / STEP).ceil().max(1.0) * STEP;
        return [l, t, l + long(r - l), t + long(b - t)];
    }
    let holds = had[0] <= l && had[1] <= t && had[2] >= r && had[3] >= b;
    let out = [(l / STEP).floor() * STEP, (t / STEP).floor() * STEP, (r / STEP).ceil() * STEP, (b / STEP).ceil() * STEP];
    match had {
        _ if holds => had,
        [x, _, right, _] if x == right => out,
        _ => [out[0].min(had[0]), out[1].min(had[1]), out[2].max(had[2]), out[3].max(had[3])],
    }
}

/// Of ring `n`: where it starts, from the rim (0) to where the glass is flat (1), and how much of all the way in it looks. The
/// edge is a quarter of a circle: flat where it meets the middle, steep at the rim.
fn ring(n: usize) -> (f32, f32) {
    let at = n as f32 / RINGS as f32;
    let t = 1.0 - (at + 0.5 / RINGS as f32);
    (at, if n == RINGS { 0.0 } else { 1.0 - (1.0 - t * t).sqrt() })
}

fn surface(comp: &Compositor, of: &Visual) -> Result<(CompositionVisualSurface, CompositionSurfaceBrush)> {
    let surface = comp.CreateVisualSurface()?;
    surface.SetSourceVisual(of)?;
    let brush = comp.CreateSurfaceBrushWithSurface(&surface)?;
    brush.SetStretch(CompositionStretch::None)?;
    brush.SetHorizontalAlignmentRatio(0.0)?;
    brush.SetVerticalAlignmentRatio(0.0)?;
    Ok((surface, brush))
}

impl Bend {
    /// Of `source`, px for px the monitor, through the glass with those numbers.
    pub fn new(comp: &Compositor, tools: &Tools, source: &Visual, of: &Of) -> Result<Self> {
        let q = comp.CreatePropertySet()?;
        ["rx", "ry"].iter().try_for_each(|name| q.InsertScalar(&HSTRING::from(*name), 0.0))?;
        q.InsertScalar(h!("seen"), if of.water.is_some() { 1.0 } else { 0.0 })?;
        let stood = if of.water.is_some() { None } else { Some(comp.CreatePropertySet()?) };
        if let Some(last) = &stood {
            // ("rides": what fades goes with the glass, that only goes elsewhere; or stays where it was.)
            ["x", "y", "w", "h", "r", "rides"].iter().try_for_each(|name| last.InsertScalar(&HSTRING::from(*name), 0.0))?;
        }
        let glass = stood.as_ref().unwrap_or(of.p);
        let ends = of.water.and_then(|(ends, _)| ends.as_ref());
        let tied = |p: &CompositionPropertySet, what: &CompositionObject, property: &str, to: &str| -> Result<()> {
            let e = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
            for (name, set) in [("p", Some(p)), ("k", stood.as_ref()), ("q", Some(&q)), ("s", of.slide), ("w", ends), ("l", Some(of.state))] {
                set.map_or(Ok(()), |set| e.SetReferenceParameter(&HSTRING::from(name), set))?;
            }
            what.StartAnimation(&HSTRING::from(property), &e)
        };
        // To the glass the pictures are of; and to the one there is at each moment.
        let tie = |what: &CompositionObject, property: &str, to: &str| tied(glass, what, property, to);
        let follow = |what: &CompositionObject, property: &str, to: &str| tied(of.p, what, property, to);
        let number = |name: &str, to: &str| -> Result<()> {
            q.InsertScalar(&HSTRING::from(name), 0.0)?;
            tie(&q.cast()?, name, to)
        };
        // Told along the row and across it.
        let two = |along: &str, across: &str| if of.stands { format!("Vector2({across}, {along})") } else { format!("Vector2({along}, {across})") };
        let (long, high) = if of.stands { ("p.h", "p.w") } else { ("p.w", "p.h") };

        // How big it is, 0 a pill and 1 a panel: a big one is thicker, so it bends and blurs more. How wide its edge is and how far
        // in the rim looks. And how long each end is: rounder than the glass, so that a square corner doesn't fold the picture.
        let (s, least) = (of.scale, "Min(p.w, p.h)");
        let part = format!("Clamp(({least} - {}) / {}, 0, 1)", 48.0 * s, 192.0 * s);
        let big = format!("{part} * {part} * (3 - 2 * {part})");
        number("big", &big)?;
        q.InsertScalar(h!("now"), 0.0)?;
        follow(&q.cast()?, "now", &big)?;
        number("band", &format!("Min(0.4 * {least}, {} + {} * q.big)", 16.0 * s, 10.0 * s))?;
        number("bend", &format!("Min(0.55 * {least}, {} + {} * q.big)", 22.0 * s, 22.0 * s))?;
        number("round", &format!("Min(p.r, {least} / 2)"))?;
        number("end", &format!("Floor(Min(Max(q.round * 1.5, 0.36 * {least}), {least} / 2))"))?;

        number("rim", "Ceil(Max(q.round, q.band)) + 1")?;

        // What is behind and as far around as the blur reaches, blurred; and of that, only as far as the glass goes. (How much, in
        // steps too small to be seen: each is all of it again.)
        let near = (NEAR * s).ceil();
        let (behind, sharp) = surface(comp, source)?;
        let (x, y) = match of.slide {
            Some(_) if of.stands => ("p.x", "p.y - s.s"),
            Some(_) => ("p.x - s.s", "p.y"),
            None => ("p.x", "p.y"),
        };
        // (Where it was still is said in px of the monitor, whatever row it is in.)
        let (here, (x, y)) = ((x, y), if stood.is_some() { ("p.x", "p.y") } else { (x, y) });
        let (off_along, off_across) = if of.stands { (format!("(q.ry - ({y}))"), format!("(q.rx - ({x}))")) } else { (format!("(q.rx - ({x}))"), format!("(q.ry - ({y}))")) };
        let soft = comp.CreateSpriteVisual()?;
        let frost = tools.soft.CreateBrush()?;
        frost.SetSourceParameter(h!("what"), &sharp)?;
        tie(&frost.cast()?, "Blur.BlurAmount", &format!("{} + {} * Round(q.now * 4) / 4", BLUR.0 * s, (BLUR.1 - BLUR.0) * s))?;
        soft.SetBrush(&frost)?;
        let (blurred, shown) = surface(comp, &soft.cast()?)?;
        blurred.SetSourceOffset(Vector2 { X: near, Y: near })?;

        // Two pills that run together are two of these, each as far as where they meet; any other glass is one, all of it.
        let whole = Vector2 { X: 1.0, Y: 1.0 };
        let rings = Kept::new(comp, glass, 0.0, stood.is_none())?;
        let seen = comp.CreateContainerVisual()?;
        tie(&seen.cast()?, "Opacity", "l.on")?;
        follow(&seen.cast()?, "Size", "Vector2(p.w, p.h)")?;
        // White is held a little lower on a panel.
        let dimmed = |on: &ContainerVisual, big: &str| -> Result<()> {
            let dim = comp.CreateSpriteVisual()?;
            dim.SetRelativeSizeAdjustment(whole)?;
            dim.SetBrush(&comp.CreateColorBrushWithColor(Color { A: 255, R: 18, G: 18, B: 18 })?)?;
            tie(&dim.cast()?, "Opacity", &format!("0.114 * {big}"))?;
            on.Children()?.InsertAtTop(&dim)
        };
        if stood.is_some() {
            // What there is on the way, and under the picture: as it is seen where the glass is flat, all over it.
            let flat = comp.CreateSpriteVisual()?;
            flat.SetRelativeSizeAdjustment(whole)?;
            let brush = tools.bent.CreateBrush()?;
            brush.SetSourceParameter(h!("what"), &shown)?;
            follow(&brush.cast()?, "Map.TransformMatrix", &format!("Matrix3x2(1, 0, 0, 1, q.rx - ({}), q.ry - ({}))", here.0, here.1))?;
            flat.SetBrush(&brush)?;
            seen.Children()?.InsertAtTop(&flat)?;
            dimmed(&seen, "q.now")?;
            follow(&rings.picture.cast()?, "Offset", &format!("Vector3((1 - k.rides) * (k.x - ({})), (1 - k.rides) * (k.y - ({})), 0)", here.0, here.1))?;
            tie(&rings.picture.cast()?, "Opacity", "q.seen")?;
        }
        seen.Children()?.InsertAtTop(&rings.visual)?;
        let glass = &rings.live;
        let pills: &[[&str; 4]] = if ends.is_some() { &[["w.a", "w.b", "0", "w.mid"], ["w.c", "w.d", "w.mid", long]] } else { &[["0", long, "0", long]] };
        let (first, last) = if of.stands { ("TopInset", "BottomInset") } else { ("LeftInset", "RightInset") };
        let (top, foot) = if of.stands { ("LeftInset", "RightInset") } else { ("TopInset", "BottomInset") };
        let cut = |on: &Visual, from: &str, to: &str, lines: Option<(&str, &str)>| -> Result<()> {
            let clip = comp.CreateInsetClip()?;
            tie(&clip.cast()?, first, from)?;
            tie(&clip.cast()?, last, &format!("{long} - ({to})"))?;
            if let Some((from, to)) = lines {
                tie(&clip.cast()?, top, from)?;
                tie(&clip.cast()?, foot, &format!("{high} - ({to})"))?;
            }
            on.SetClip(&clip)
        };
        for n in 0..=RINGS {
            // How much bigger a px gets going out from the middle of an end, along; and from the middle, across.
            let (at, looks) = ring(n);
            for (name, half) in [("u", "q.end"), ("v", &format!("{high} / 2"))] {
                for (colour, more) in [("", 0.0), ("r", -PARTS), ("b", PARTS)].into_iter().take(if n < PARTED { 3 } else { 1 }) {
                    number(&format!("{name}{colour}{n}"), &format!("1 / Max(1 - {} * q.bend / Max({half} - {at} * q.band, 1), 0.05)", looks * (1.0 + more)))?;
                }
            }
        }
        for [from, to, starts, ends] in pills {
            // Its two ends are bent all around and what is between them only across: a line that goes under it stays straight.
            let (one, other) = (format!("({from} + q.end)"), format!("({to} - q.end)"));
            // And only along the edge, which is all that shows of them: they are one over the other, and all over a panel that would be
            // so many times its size at each frame. The part of an end by the rim goes from top to foot, and the rest in its first lines
            // and its last ones, as what is between the ends.
            let (rim, flat, last) = (format!("({from} + q.rim)"), format!("({to} - q.rim)"), format!("({high} - q.rim)"));
            let (first, last) = (Some(("0", "q.rim")), Some((last.as_str(), high)));
            let (one, other) = (&one, &other);
            let sides: [(Option<&String>, &str, &str, _); 8] = [
                (Some(one), starts, &rim, None),
                (Some(one), &rim, one, first),
                (Some(one), &rim, one, last),
                (None, one, other, first),
                (None, one, other, last),
                (Some(other), other, &flat, first),
                (Some(other), other, &flat, last),
                (Some(other), &flat, ends, None),
            ];
            let mut columns = Vec::new();
            for (around, starts, ends, lines) in sides {
                let column = comp.CreateContainerVisual()?;
                column.SetRelativeSizeAdjustment(whole)?;
                cut(&column.cast()?, starts, ends, lines)?;
                glass.Children()?.InsertAtTop(&column)?;
                columns.push((around, column));
            }
            // (Where it is flat what is behind is seen as it is: that is one, over all.)
            let middle = comp.CreateContainerVisual()?;
            middle.SetRelativeSizeAdjustment(whole)?;
            if pills.len() > 1 {
                cut(&middle.cast()?, starts, ends, None)?;
            }
            glass.Children()?.InsertAtTop(&middle)?;
            let middle = [(None, middle)];
            for n in 0..=RINGS {
                let outline = comp.CreateRoundedRectangleGeometry()?;
                let inside = format!("{} * q.band", ring(n).0);
                tie(&outline.cast()?, "Offset", &two(&format!("{from} + {inside}"), &inside))?;
                tie(&outline.cast()?, "Size", &two(&format!("Max({to} - {from} - 2 * {inside}, 0)"), &format!("Max({high} - 2 * {inside}, 0)")))?;
                tie(&outline.cast()?, "CornerRadius", &format!("Vector2(1, 1) * Max(q.round - {inside}, 0)"))?;
                // (The first is all of the glass, which is cut already.)
                let clip = (n > 0).then(|| comp.CreateGeometricClipWithGeometry(&outline)).transpose()?;
                // (One for each of the three maps there are, whatever strips show it.)
                let mut brushes: Vec<(Option<&String>, CompositionEffectBrush)> = Vec::new();
                for (around, column) in if n == RINGS { &middle[..] } else { &columns } {
                    let made = brushes.iter().find(|(of, _)| of == around).map(|(_, brush)| brush.clone());
                    let brush = match made {
                        Some(brush) => brush,
                        None => {
                            let parted = n < PARTED;
                            let brush = if parted { &tools.parted } else { &tools.bent }.CreateBrush()?;
                            if parted {
                                brush.Properties()?.InsertScalar(h!("Glow.ExposureValue"), GLOW * (1.0 - n as f32 / PARTED as f32).powf(1.5))?;
                            }
                            for (map, name, colour) in [("Map", h!("what"), ""), ("Red", h!("red"), "r"), ("Blue", h!("blue"), "b")].into_iter().take(if parted { 3 } else { 1 }) {
                                brush.SetSourceParameter(name, &shown)?;
                                let (u, v) = (format!("q.u{colour}{n}"), format!("q.v{colour}{n}"));
                                let (u, by) = around.map_or(("1".into(), off_along.clone()), |mid| (u.clone(), format!("{mid} * (1 - {u}) + {u} * {off_along}")));
                                let off = format!("{high} / 2 * (1 - {v}) + {v} * {off_across}");
                                tie(&brush.cast()?, &format!("{map}.TransformMatrix"), &if of.stands { format!("Matrix3x2({v}, 0, 0, {u}, {off}, {by})") } else { format!("Matrix3x2({u}, 0, 0, {v}, {by}, {off})") })?;
                            }
                            brushes.push((*around, brush.clone()));
                            brush
                        }
                    };
                    let sprite = comp.CreateSpriteVisual()?;
                    sprite.SetRelativeSizeAdjustment(whole)?;
                    sprite.SetBrush(&brush)?;
                    if let Some(clip) = &clip {
                        sprite.SetClip(clip)?;
                    }
                    column.Children()?.InsertAtTop(&sprite)?;
                }
            }
        }
        dimmed(glass, "q.big")?;

        let light = Kept::new(comp, stood.as_ref().unwrap_or(of.p), 0.0, stood.is_none())?;
        let shine = &light.live;
        for [from, to, starts, ends] in pills {
            let one = shine_on(comp, &tie, of, (from, to), (x, y))?;
            if pills.len() > 1 {
                cut(&one.cast()?, starts, ends, None)?;
            }
            shine.Children()?.InsertAtTop(&one)?;
        }
        tie(&light.visual.cast()?, "Opacity", &format!("l.on * q.seen * (1 - 0.2 * q.big)"))?;
        if stood.is_some() {
            follow(&light.picture.cast()?, "Offset", &format!("Vector3((1 - k.rides) * (k.x - ({})), (1 - k.rides) * (k.y - ({})), 0)", here.0, here.1))?;
        }
        // The shadow, a little lower than the glass.
        let reach = (crate::lens::REACH * s).round();
        let mut kept = vec![rings];
        let (shade, ink, shadow) = if stood.is_some() {
            let (all, on) = (comp.CreateContainerVisual()?, comp.CreateContainerVisual()?);
            follow(&all.cast()?, "Size", &format!("Vector2(p.w + {0}, p.h + {0})", 2.0 * reach))?;
            on.SetRelativeSizeAdjustment(whole)?;
            all.Children()?.InsertAtTop(&on)?;
            (all.clone(), (on.cast()?, all), Some(Shade::on(comp, &on, s, reach)?))
        } else {
            let shade = Kept::new(comp, of.p, 2.0 * reach, true)?;
            let ink = crate::lens::shade(comp, of.p, s)?;
            shade.live.Children()?.InsertAtTop(&ink)?;
            let all = (shade.visual.clone(), (ink.cast()?, shade.live.clone()), None);
            kept.push(shade);
            all
        };
        follow(&shade.cast()?, "Offset", &format!("Vector3(p.x - {reach}, p.y - {reach} + {}, 0)", (4.0 * s).round()))?;
        follow(&shade.cast()?, "Opacity", "l.on * p.shade")?;
        let shines = light.visual.clone();
        kept.push(light);
        Ok(Bend { glass: seen, light: shines, shade, ink, kept, shadow, last: stood, still: Cell::default(), behind, soft, blurred, near, numbers: q, has: Cell::default() })
    }

    pub fn show(&self, on: bool) -> Result<()> {
        self.glass.SetIsVisible(on)?;
        self.light.SetIsVisible(on)
    }

    /// Nobody tells it any more where it goes.
    pub fn free(&self) -> Result<()> {
        self.kept.iter().try_for_each(|kept| kept.keep(None))
    }

    /// The pictures are of a glass there, with corners that round, from when it stops; until then they are of the last one, and fade.
    fn picture(&self, [l, t, r, b]: [f32; 4], round: f32, moves: bool) -> Result<()> {
        let Some(last) = &self.last else { return Ok(()) };
        let (was, (w, h)) = (self.still.get(), (r - l, b - t));
        let seen = |to: f32, ms: i64| -> Result<()> {
            let way = self.numbers.Compositor()?.CreateScalarKeyFrameAnimation()?;
            way.InsertKeyFrame(1.0, to)?;
            way.SetDuration(TimeSpan { Duration: ms * 10_000 })?;
            self.numbers.StartAnimation(h!("seen"), &way)
        };
        if moves {
            let Some((true, had_w, had_h)) = was else { return Ok(()) };
            self.still.set(Some((false, had_w, had_h)));
            let rides = (w - had_w).abs() < 1.0 && (h - had_h).abs() < 1.0;
            last.InsertScalar(h!("rides"), if rides { 1.0 } else { 0.0 })?;
            return seen(0.0, GOES);
        }
        [(h!("x"), l), (h!("y"), t), (h!("w"), w), (h!("h"), h), (h!("r"), round), (h!("rides"), 0.0)].into_iter().try_for_each(|(name, v)| last.InsertScalar(name, v))?;
        self.still.set(Some((true, w, h)));
        match was {
            Some((true, ..)) => Ok(()),
            Some(_) => seen(1.0, COMES),
            None => self.numbers.InsertScalar(h!("seen"), 1.0),
        }
    }

    /// It goes to `to` (its left, top, right and foot, px of the monitor), with corners that `round`, or is there: have behind `at`, all that it
    /// takes on the way.
    pub fn fit(&self, at: [f32; 4], to: [f32; 4], round: f32, moves: bool) -> Result<()> {
        let round = round.min((to[2] - to[0]).min(to[3] - to[1]) / 2.0).max(0.0);
        self.picture(to, round, moves)?;
        self.shadow.as_ref().map_or(Ok(()), |shade| shade.fit(round, moves))?;
        let still = (!moves).then_some((at[2] - at[0], at[3] - at[1]));
        self.kept.iter().try_for_each(|kept| kept.keep(still))?;
        let was = self.has.get();
        let has @ [l, t, r, b] = piece(at, was, moves);
        if has == was {
            return Ok(());
        }
        self.has.set(has);
        self.numbers.InsertScalar(h!("rx"), l)?;
        self.numbers.InsertScalar(h!("ry"), t)?;
        self.behind.SetSourceOffset(Vector2 { X: l - self.near, Y: t - self.near })?;
        let (own, all) = (Vector2 { X: r - l, Y: b - t }, Vector2 { X: r - l + 2.0 * self.near, Y: b - t + 2.0 * self.near });
        self.behind.SetSourceSize(all)?;
        self.soft.SetSize(all)?;
        self.blurred.SetSourceSize(own)
    }
}

/// White, that much of it.
fn white(much: f32) -> Color {
    Color { A: (much * 255.0).round() as u8, R: 255, G: 255, B: 255 }
}

/// The light comes from the top left, and out at the bottom right: a thin line, brightest there and faint at the other two corners.
fn shine_on(comp: &Compositor, tie: &impl Fn(&CompositionObject, &str, &str) -> Result<()>, of: &Of, (from, to): (&str, &str), place: (&str, &str)) -> Result<ShapeVisual> {
    let (x, y, w, h) = if of.stands { ("0", from, "p.w".into(), format!("({to} - {from})")) } else { (from, "0", format!("({to} - {from})"), "p.h".into()) };
    let light = comp.CreateShapeVisual()?;
    tie(&light.cast()?, "Size", "Vector2(p.w, p.h)")?;
    let outline = comp.CreateRoundedRectangleGeometry()?;
    tie(&outline.cast()?, "Offset", &format!("Vector2({x}, {y})"))?;
    tie(&outline.cast()?, "Size", &format!("Vector2({w}, {h})"))?;
    tie(&outline.cast()?, "CornerRadius", "Vector2(q.round, q.round)")?;
    // (Of two that run together the line is told apart, half a px in: nothing of it goes across from one to the other. Half of any
    // other is out of the glass, which cuts it.)
    let less = if of.water.is_some() { 1.0 } else { 0.0 };
    let outline: CompositionGeometry = of.water.map_or_else(|| outline.cast(), |(_, line)| line.cast())?;
    // Across the glass from one corner to its middle, and mirrored: how bright the line is where a corner is, half way
    // around it and where it ends. (How much of it looks at the light says how far along that is.)
    for (corner, way, much) in [("", 1, [0.55, 0.38, 0.0]), ("+ 1", -1, [0.28, 0.44, 0.66])] {
        let brush = comp.CreateLinearGradientBrush()?;
        brush.SetMappingMode(CompositionMappingMode::Absolute)?;
        brush.SetExtendMode(CompositionGradientExtendMode::Mirror)?;
        let start = if corner.is_empty() { x.to_string() } else { format!("{x} + {w}") };
        tie(&brush.cast()?, "StartPoint", &format!("Vector2({start}, {y})"))?;
        tie(&brush.cast()?, "EndPoint", &format!("Vector2({start} + {way} * ({w} + {h}) / 4, {y} + ({w} + {h}) / 4)"))?;
        for (at, much) in [0.414, 0.49, 0.707].into_iter().zip(much) {
            let stop = comp.CreateColorGradientStopWithOffsetAndColor(0.0, white(LIGHT * much))?;
            tie(&stop.cast()?, "Offset", &format!("{} * q.round / ({w} + {h})", 8f32.sqrt() * at))?;
            brush.ColorStops()?.Append(&stop)?;
        }
        let shape = comp.CreateSpriteShapeWithGeometry(&outline)?;
        shape.SetStrokeBrush(&brush)?;
        shape.SetStrokeThickness(2.9 * of.scale - less)?;
        light.Shapes()?.Append(&shape)?;
    }
    // And where the pointer is near, more: it goes along the edge with it.
    let near = comp.CreateRadialGradientBrush()?;
    near.SetMappingMode(CompositionMappingMode::Absolute)?;
    near.SetEllipseRadius(Vector2 { X: GLINT.0 * of.scale, Y: GLINT.0 * of.scale })?;
    tie(&near.cast()?, "EllipseCenter", &format!("Vector2(l.lx - ({}), l.ly - ({}))", place.0, place.1))?;
    for (at, much) in [(0.0, 1.0), (0.35, 0.62), (0.7, 0.16), (1.0, 0.0)] {
        near.ColorStops()?.Append(&comp.CreateColorGradientStopWithOffsetAndColor(at, white(GLINT.1 * much))?)?;
    }
    let shape = comp.CreateSpriteShapeWithGeometry(&outline)?;
    shape.SetStrokeBrush(&near)?;
    shape.SetStrokeThickness(2.9 * of.scale - less)?;
    let glint = comp.CreateShapeVisual()?;
    glint.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
    glint.Shapes()?.Append(&shape)?;
    tie(&glint.cast()?, "Opacity", "l.lit")?;
    light.Children()?.InsertAtTop(&glint)?;
    Ok(light)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Screen, Shape, Shot, shot};
    use windows_numerics::Vector3;

    /// The nearer the rim, the further in it looks; and where the glass is flat, straight.
    #[test]
    fn each_ring_looks_further_in_than_the_one_inside_it() {
        let all: Vec<_> = (0..=RINGS).map(ring).collect();
        assert!(all.is_sorted_by(|a, b| a.0 < b.0 && a.1 > b.1), "{all:?}");
        assert!(all[0].0 == 0.0 && all[0].1 > 0.7 && all[RINGS] == (1.0, 0.0));
    }

    /// On its way a glass has all of it behind from the start, and nothing changes as long as it stays in that; still, no more than its own.
    #[test]
    fn what_is_behind_holds_still_while_the_glass_goes() {
        let pill = piece([900.0, 1030.0, 1000.0, 1070.0], [0.0; 4], false);
        assert_eq!(pill, [900.0, 1030.0, 1028.0, 1094.0]);
        let grows = piece([600.0, 300.0, 1300.0, 1070.0], pill, true);
        assert_eq!(grows, [576.0, 256.0, 1344.0, 1094.0]);
        assert_eq!(piece([700.0, 400.0, 1200.0, 1070.0], grows, true), grows);
        assert_eq!(piece([700.0, 400.0, 1200.0, 1070.0], grows, false), [700.0, 400.0, 1212.0, 1104.0]);
    }

    /// A glass at 50, 50 over those boxes, on a monitor that isn't there.
    fn over(engine: &Engine, size: (f32, f32, f32), stands: bool, boxes: &[([f32; 4], Color)]) -> Result<Shot> {
        part(engine, size, stands, boxes, None)
    }

    /// The same; or only the light on it, with the pointer there.
    fn part(engine: &Engine, (w, h, r): (f32, f32, f32), stands: bool, boxes: &[([f32; 4], Color)], pointer: Option<(f32, f32)>) -> Result<Shot> {
        let (comp, screen) = (&engine.comp, Screen::unseen(engine, 400, 400, 1.0)?);
        let source = comp.CreateContainerVisual()?;
        source.SetSize(Vector2 { X: 400.0, Y: 400.0 })?;
        for ([x, y, w, h], tint) in boxes {
            let part = comp.CreateSpriteVisual()?;
            part.SetSize(Vector2 { X: *w, Y: *h })?;
            part.SetOffset(Vector3 { X: *x, Y: *y, Z: 0.0 })?;
            part.SetBrush(&comp.CreateColorBrushWithColor(*tint)?)?;
            source.Children()?.InsertAtTop(&part)?;
        }
        let (p, state) = (comp.CreatePropertySet()?, comp.CreatePropertySet()?);
        [(h!("on"), 1.0), (h!("lit"), 0.0), (h!("lx"), 0.0), (h!("ly"), 0.0)].into_iter().try_for_each(|(name, v)| state.InsertScalar(name, v))?;
        p.InsertScalar(h!("shade"), 1.0)?;
        for (name, v) in (Shape { x: 50.0, y: 50.0, w, h, r }).numbers() {
            p.InsertScalar(&HSTRING::from(name), v)?;
        }
        let bend = Bend::new(comp, &Tools::new(comp)?, &source.cast()?, &Of { p: &p, slide: None, water: None, state: &state, stands, scale: 1.0 })?;
        let all = [50.0, 50.0, 50.0 + w, 50.0 + h];
        bend.fit(all, all, r, false)?;
        if let Some((x, y)) = pointer {
            [(h!("lit"), 1.0), (h!("lx"), x), (h!("ly"), y)].into_iter().try_for_each(|(name, v)| state.InsertScalar(name, v))?;
        }
        let body = comp.CreateContainerVisual()?;
        body.SetSize(Vector2 { X: w, Y: h })?;
        body.SetOffset(Vector3 { X: 50.0, Y: 50.0, Z: 0.0 })?;
        body.Children()?.InsertAtTop(if pointer.is_some() { &bend.light } else { &bend.glass })?;
        screen.over(&body)?;
        shot(&screen, 200)
    }

    /// It is seen by pictures, and they are as what they are of: the light, the rings and the shadow are as smooth in them.
    #[test]
    fn its_picture_is_as_it_is() -> Result<()> {
        let engine = Engine::new()?;
        let comp = &engine.comp;
        for (w, h, r, scale) in [(200.0, 40.0, 20.0, 1.0), (240.0, 260.0, 26.0, 1.0), (250.0, 60.0, 30.0, 1.5)] {
            let screen = Screen::unseen(&engine, 400, 400, scale)?;
            let source = comp.CreateContainerVisual()?;
            source.SetSize(Vector2 { X: 400.0, Y: 400.0 })?;
            for n in 0..20 {
                let part = comp.CreateSpriteVisual()?;
                part.SetSize(Vector2 { X: 20.0, Y: 400.0 })?;
                part.SetOffset(Vector3 { X: n as f32 * 20.0, Y: 0.0, Z: 0.0 })?;
                part.SetBrush(&comp.CreateColorBrushWithColor([Color { A: 255, R: 30, G: 20, B: 60 }, Color { A: 255, R: 90, G: 150, B: 220 }, Color { A: 255, R: 230, G: 220, B: 200 }][n % 3])?)?;
                source.Children()?.InsertAtTop(&part)?;
            }
            let (p, state) = (comp.CreatePropertySet()?, comp.CreatePropertySet()?);
            [(h!("on"), 1.0), (h!("lit"), 0.0), (h!("lx"), 0.0), (h!("ly"), 0.0)].into_iter().try_for_each(|(name, v)| state.InsertScalar(name, v))?;
            p.InsertScalar(h!("shade"), 1.0)?;
            for (name, v) in (Shape { x: 50.0, y: 50.0, w, h, r }).numbers() {
                p.InsertScalar(&HSTRING::from(name), v)?;
            }
            let bend = Bend::new(comp, &Tools::new(comp)?, &source.cast()?, &Of { p: &p, slide: None, water: None, state: &state, stands: false, scale })?;
            let (rings, light) = (&bend.kept[0], &bend.kept[1]);
            // (The shadow is a small one's with its middle made longer.)
            let shadow = comp.CreateContainerVisual()?;
            let reach = (crate::lens::REACH * scale).round();
            shadow.SetOffset(Vector3 { X: 50.0 - reach, Y: 50.0 - reach + (4.0 * scale).round(), Z: 0.0 })?;
            shadow.SetSize(Vector2 { X: w + 2.0 * reach, Y: h + 2.0 * reach })?;
            shadow.Children()?.InsertAtTop(&crate::lens::shade(comp, &p, scale)?)?;
            for (what, picture, it) in [("rings", rings.picture.cast::<Visual>()?, &rings.live), ("light", light.picture.cast()?, &light.live), ("shade", bend.shade.cast()?, &shadow)] {
                let body = comp.CreateContainerVisual()?;
                body.SetSize(Vector2 { X: 400.0, Y: 400.0 })?;
                let ground = comp.CreateSpriteVisual()?;
                ground.SetSize(Vector2 { X: 400.0, Y: 400.0 })?;
                let dark = if what == "shade" { 255 } else { 0 };
                ground.SetBrush(&comp.CreateColorBrushWithColor(Color { A: 255, R: dark, G: dark, B: dark })?)?;
                body.Children()?.InsertAtTop(&ground)?;
                let at = comp.CreateContainerVisual()?;
                at.SetSize(Vector2 { X: w, Y: h })?;
                if what != "shade" {
                    at.SetOffset(Vector3 { X: 50.0, Y: 50.0, Z: 0.0 })?;
                }
                _ = picture.Parent().and_then(|p| p.Children()).and_then(|all| all.Remove(&picture));
                at.Children()?.InsertAtTop(&picture)?;
                body.Children()?.InsertAtTop(&at)?;
                screen.over(&body)?;
                let all = [50.0, 50.0, 50.0 + w, 50.0 + h];
                bend.fit(all, all, r, false)?;
                let still = shot(&screen, 200)?;
                at.Children()?.RemoveAll()?;
                at.Children()?.InsertAtTop(it)?;
                let goes = shot(&screen, 200)?;
                still.keep(&format!("kept-{what}-{w}-still")).and(goes.keep(&format!("kept-{what}-{w}-goes"))).map_err(windows::core::Error::from)?;
                // (Of the shadow, only what the glass doesn't cover.)
                let covered = |x: f32, y: f32| what == "shade" && x > 50.0 + r * 0.3 && x < 50.0 + w - r * 0.3 && y > 50.0 + r * 0.3 && y < 50.0 + h - r * 0.3;
                let all = (0..400 * 400).map(|n| (n % 400, n / 400)).filter(|&(x, y)| !covered(x as f32 + 0.5, y as f32 + 0.5));
                let most = all.flat_map(|(x, y)| (0..4).map(move |c| (x, y, c))).map(|(x, y, c)| still.at(x, y)[c].abs_diff(goes.at(x, y)[c])).max();
                assert!(most <= Some(3), "{what} {w} x {h}: {most:?}");
                if what == "light" {
                    // (Out of the curve at its top left, from the light to nothing: in steps there is no px in between.)
                    let faint = (50..50 + r as i32).flat_map(|y| (50..50 + r as i32).map(move |x| (x, y))).filter(|&(x, y)| (1..32).contains(&still.at(x, y)[1])).count();
                    assert!(faint as f32 > r / 2.0, "{w} x {h}: its curve goes in steps, {faint} px");
                }
            }
        }
        Ok(())
    }

    /// Black all around and white 12 px in from the edge: at the rim, where black is behind, there is white; at each side and at
    /// each corner, of a pill that lies, of one that stands and of a panel.
    #[test]
    fn every_edge_looks_in() -> Result<()> {
        let engine = Engine::new()?;
        let ink = |v: u8| Color { A: 255, R: v, G: v, B: v };
        for (w, h, r, stands) in [(200.0, 60.0, 30.0, false), (60.0, 200.0, 30.0, true), (240.0, 260.0, 26.0, false)] {
            let seen = over(&engine, (w, h, r), stands, &[([0.0, 0.0, 400.0, 400.0], ink(0)), ([62.0, 62.0, w - 24.0, h - 24.0], ink(255))])?;
            let corner = 1.0 + r * (1.0 - 0.5f32.sqrt());
            for (x, y) in [(w / 2.0, 1.0), (w / 2.0, h - 2.0), (1.0, h / 2.0), (w - 2.0, h / 2.0), (corner, corner), (w - 1.0 - corner, h - 1.0 - corner)] {
                assert!(seen.at((50.0 + x) as i32, (50.0 + y) as i32)[1] > 100, "{w} x {h} at {x}, {y}: {:?}", seen.at((50.0 + x) as i32, (50.0 + y) as i32));
            }
        }
        Ok(())
    }

    /// Where it goes from white to black near the edge there is a line of colour, and none in the middle of the glass.
    #[test]
    fn its_edge_parts_the_colours() -> Result<()> {
        let engine = Engine::new()?;
        let ink = |v: u8| Color { A: 255, R: v, G: v, B: v };
        let seen = over(&engine, (240.0, 260.0, 26.0), false, &[([0.0, 0.0, 400.0, 400.0], ink(0)), ([82.0, 0.0, 90.0, 400.0], ink(255))])?;
        let apart = |x: std::ops::Range<i32>| x.map(|x| seen.at(x, 180)).map(|px| px[0].abs_diff(px[2])).max().unwrap_or(0);
        assert!(apart(51..66) > 12, "{}", apart(51..66));
        assert!(apart(80..280) < 4, "{}", apart(80..280));
        Ok(())
    }

    /// The rim glows with the colour behind it, and what has none stays dark.
    #[test]
    fn its_edge_glows_with_what_is_behind() -> Result<()> {
        let engine = Engine::new()?;
        let lit = |r, g, b| over(&engine, (240.0, 60.0, 30.0), false, &[([0.0, 0.0, 400.0, 400.0], Color { A: 255, R: r, G: g, B: b })]);
        let (blue, black) = (lit(30, 60, 140)?, lit(0, 0, 0)?);
        let (rim, middle) = (blue.at(170, 51), blue.at(170, 80));
        assert!(rim[..3].iter().max() > middle[..3].iter().max().map(|v| v + 50).as_ref() && rim[2].abs_diff(rim[0]) > 80, "{rim:?} {middle:?}");
        assert!(black.at(170, 51)[..3].iter().all(|v| *v < 60), "{:?}", black.at(170, 51));
        Ok(())
    }

    /// The edge shines more where the pointer is, and as ever far from it.
    #[test]
    fn its_edge_shines_by_the_pointer() -> Result<()> {
        let engine = Engine::new()?;
        let light = |at| part(&engine, (300.0, 60.0, 30.0), false, &[], Some(at));
        let (left, right) = (light((120.0, 60.0))?, light((330.0, 60.0))?);
        let top = |shot: &Shot, x: i32| u32::from(shot.at(x, 50)[3].max(shot.at(x, 50)[1]));
        assert!(top(&left, 120) > top(&right, 120) + 25, "{} {}", top(&left, 120), top(&right, 120));
        assert!(top(&right, 300) > top(&left, 300) + 25, "{} {}", top(&right, 300), top(&left, 300));
        Ok(())
    }

    /// A line behind the middle of a pill goes straight under it, up to its rim; and past the edge of the monitor nothing darkens it.
    #[test]
    fn what_goes_under_a_pill_stays_straight() -> Result<()> {
        let engine = Engine::new()?;
        let (white, red) = (Color { A: 255, R: 255, G: 255, B: 255 }, Color { A: 255, R: 255, G: 0, B: 0 });
        // (There is nothing over the glass: it is right under the top of what there is.)
        let seen = over(&engine, (300.0, 40.0, 20.0), false, &[([0.0, 50.0, 400.0, 350.0], white), ([100.0, 50.0, 20.0, 350.0], red)])?;
        for y in [52, 70, 87] {
            let green = |x: i32| seen.at(x, y)[1];
            let dark: Vec<i32> = (80..140).filter(|x| green(*x) < 90).collect();
            let middle = dark.iter().sum::<i32>() / dark.len().max(1) as i32;
            assert!((107..113).contains(&middle), "{middle} at {y}");
        }
        assert!((52..88).all(|y| seen.at(250, y)[1].saturating_add(4) > seen.at(250, 70)[1]));
        Ok(())
    }
}
