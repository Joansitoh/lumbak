//! The liquid look of one glass, by the compositor alone: what is behind it (behind.rs), blurred, bent at its edge, and light on it.
//!
//! What is behind is drawn and blurred again each time it, its place or its size is another, which on a panel takes longer than a frame.
//! So it is a still piece of the monitor, as big as all the way the glass is going to take, and the glass goes over it: only its edge,
//! which is told where it is, is drawn at each frame. And it is drawn once more for each brush with a place of its own: so there is one brush
//! that all of the edge shares, and where each part of it looks is told inside its effect.
//!
//! What is bent is a blurred picture, and half of it over the same a bit further is, blurred, the one half way: so it is seen at three levels, each
//! coming in softly over the one before as steep as the edge is there, and that does what it takes a hundred rings to do with hard ends. An effect has all three,
//! and a glass three of those: its two ends and what is between them. That is why all of it can be told anew at each frame: everything is
//! tied by expressions to the numbers of the glass, as the rest of it is, and it looks the same still and on its way.
use crate::effect;
use crate::lens::REACH;
use crate::paint::{Surface, picture};
use std::cell::{Cell, RefCell};
use windows::UI::Color;
use windows::UI::Composition::*;
use windows::Win32::Foundation::E_FAIL;
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

/// The levels from the middle to the rim: how much of all the way in each looks. No two are much further apart than what is behind is blurred, or it
/// would be seen twice.
const LEVELS: [f32; 3] = [0.3, 0.6, RIM * (1.0 + PARTS)];
/// How much of all the way in the rim looks.
const RIM: f32 = 0.735;
/// All the way in, on a pill, and how much more on a panel, px at 100 %.
const BEND: (f32, f32) = (20.0, 12.0);
/// The edge glows with the colours behind it: from where it looks how much of all the way in, and how much brighter at the rim (1: twice as bright). That is
/// about what is taken from it for what is written on the middle (effect.rs, `frost`) and a little more: with much more, what is bent there is burnt to a white band.
const GLOW: (f32, f32) = (0.3, 0.6);
/// The blur's deviation on a pill and on a panel, px at 100 %: enough to read what is over it, and no more, or there is nothing to see bent.
const BLUR: (f32, f32) = (2.4, 6.0);
/// How far out of the glass what is behind still colours it, px at 100 %: little, as the rim looks in.
pub(crate) const NEAR: f32 = 6.0;
/// How much of the light on the edge there is.
const LIGHT: f32 = 0.9;
/// How much less far in red is seen at the edge, and how much further blue.
const PARTS: f32 = 0.26;
/// How far from the pointer the edge shines, px at 100 %, and how much.
const GLINT: (f32, f32) = (120.0, 0.85);
/// The surfaces grow by so many px at once: a new size is a new surface.
const STEP: f32 = 64.0;
/// How big the corner of the edge is on a pill, and how much bigger on a panel, px at 100 %: as big as the glass's own if that is bigger. How big it is
/// painted, px, and how much of it is not flat.
const WIDE: (f32, f32) = (18.0, 8.0);
const CORNER: f32 = 32.0;
const BAND: f32 = 0.9;
/// How much of what is painted goes out of the glass: only the glass cuts it there, and smooths it once.
const OUT: f32 = 2.0;
/// In how many steps the painted edge's corners go from square to round.
const ROUND: f32 = 16.0;
/// How round the shadow's corners are, px at 100 %. (It is hollow from there in: the corners of a glass rounder than some three times that would show the hole.)
const SOFT: f32 = 20.0;

/// How far in it looks there, of all the way: the edge is a quarter of a circle, steep at the rim (0) and flat where it meets the middle (1).
fn steep(at: f32) -> f32 {
    let t = (1.0 - at).clamp(0.0, 1.0);
    1.0 - (1.0 - t * t).sqrt()
}

/// How far that px of a box of `side` px, with corners of `round`, is from its outline: into it, or less than nothing.
fn inside(x: f32, y: f32, side: f32, round: f32) -> f32 {
    let (x, y) = (x.min(side - x), y.min(side - y));
    if x < round && y < round { round - (round - x).hypot(round - y) } else { x.min(y) }
}

/// What all the glasses of a monitor are bent with.
pub(crate) struct Tools {
    comp: Compositor,
    surfaces: CompositionGraphicsDevice,
    soft: CompositionEffectFactory,
    bent: CompositionEffectFactory,
    /// The edges there have been, by how round their corners are: of an end of a glass, and of what is between the two.
    edges: RefCell<Vec<(u8, [Surface; 2])>>,
    stands: bool,
    shade: CompositionNineGridBrush,
    _shade: Surface,
}

/// Black, `w` x `h` px, with as much of it at each as `much` says (0 to 1).
fn ink(comp: &Compositor, surfaces: &CompositionGraphicsDevice, (w, h): (f32, f32), much: impl Fn(f32, f32) -> f32) -> Result<Surface> {
    let (across, down) = (w as u32, h as u32);
    let of = |n: u32| (much((n % across) as f32 + 0.5, (n / across) as f32 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
    let (all, px) = (Surface::of(comp, surfaces, across, down)?, (0..across * down).flat_map(|n| [0, 0, 0, of(n)]).collect::<Vec<u8>>());
    all.paint(|dc| picture(dc, &px, (across, down), (0.0, 0.0), (w, h)))?;
    Ok(all)
}

/// All of `of`, as big as what shows it.
fn fill(comp: &Compositor, of: &Surface) -> Result<CompositionSurfaceBrush> {
    let ink = comp.CreateSurfaceBrushWithSurface(&of.surface)?;
    ink.SetStretch(CompositionStretch::Fill)?;
    Ok(ink)
}

impl Tools {
    /// For a monitor with its bar at a side of it (`stands`), or not.
    pub fn new(comp: &Compositor, surfaces: &CompositionGraphicsDevice, scale: f32, stands: bool) -> Result<Self> {
        // From each level to the next, a colour that is seen less far in later than one that is seen further.
        let from = |start: f32, end: f32, colour: f32| [RIM * colour, -start].map(|v| v / (end - start));
        let turn = |n: usize| [1.0 - PARTS, 1.0, 1.0 + PARTS].map(|colour| from(LEVELS[n], LEVELS[n + 1], colour));
        let bent = effect::edge(comp, [turn(0), turn(1)], (from(GLOW.0, RIM, 1.0), GLOW.1), from(0.0, LEVELS[0], 1.0))?;
        // Darkest at the glass and less and less, as the square, to where it ends.
        let (reach, round) = ((REACH * scale).round(), (SOFT * scale).round());
        let side = 2.0 * (reach + round) + 2.0;
        let dark = ink(comp, surfaces, (side, side), |x, y| {
            let out = (1.0 - inside(x, y, side, reach + round) / reach).clamp(0.0, 1.0);
            0.15 * (1.0 - out) * (1.0 - out)
        })?;
        let shade = comp.CreateNineGridBrush()?;
        shade.SetInsets(reach + round)?;
        shade.SetSource(&fill(comp, &dark)?)?;
        shade.SetIsCenterHollow(true)?;
        Ok(Tools { comp: comp.clone(), surfaces: surfaces.clone(), soft: effect::frost(comp)?, bent, edges: RefCell::default(), stands, shade, _shade: dark })
    }

    /// How steep the edge is at each px of those two, with corners that round, of [`ROUND`]: painted when first asked for.
    fn edge(&self, round: u8) -> Result<[CompositionSurfaceBrush; 2]> {
        let mut edges = self.edges.borrow_mut();
        if !edges.iter().any(|(of, _)| *of == round) {
            let (corner, own) = (OUT + CORNER, CORNER * f32::from(round) / ROUND);
            let part = |from: f32, long: f32| {
                let at = |along: f32, off: f32| steep(inside(from + along - OUT, off - OUT, 2.0 * CORNER + 2.0, own) / (CORNER * BAND)) / RIM;
                let deep = 2.0 * corner + 2.0;
                if self.stands { ink(&self.comp, &self.surfaces, (deep, long), |x, y| at(y, x)) } else { ink(&self.comp, &self.surfaces, (long, deep), at) }
            };
            edges.push((round, [part(0.0, corner + 2.0)?, part(corner, 2.0)?]));
        }
        let (_, [end, between]) = edges.iter().find(|(of, _)| *of == round).ok_or(E_FAIL)?;
        Ok([fill(&self.comp, end)?, fill(&self.comp, between)?])
    }
}

/// What the numbers in an expression are of: "p" the glass, "s" the row it slides in, "w" the two pills that run together in it, with
/// the line around them (or that alone, of what is one but no box), and "l" its monitor's lens.
pub(crate) struct Of<'a> {
    pub p: &'a CompositionPropertySet,
    pub slide: Option<&'a CompositionPropertySet>,
    pub water: Option<&'a (Option<CompositionPropertySet>, CompositionPathGeometry)>,
    /// "on": how much of the bend has come over the blur. "blur": how much more blurred than by itself. "lit", "lx", "ly": whether the pointer is there, and where in the monitor.
    pub state: &'a CompositionPropertySet,
    /// Its row goes up and down.
    pub stands: bool,
    pub scale: f32,
}

pub(crate) struct Bend {
    /// What is behind, bent, under the tint; the light, over it; and the shadow, under all and as far around as it reaches.
    pub glass: ContainerVisual,
    pub light: ContainerVisual,
    pub shade: ContainerVisual,
    /// What the shadow itself is.
    pub ink: SpriteVisual,
    /// How steep the edge is, for each part of each pill it is (which of [`Tools::edge`]), and how round the corners of that are.
    edges: Vec<(usize, CompositionNineGridBrush)>,
    round: Cell<Option<u8>>,
    behind: CompositionVisualSurface,
    soft: SpriteVisual,
    blurred: CompositionVisualSurface,
    flat: SpriteVisual,
    near: f32,
    scale: f32,
    /// What the expressions count with; and among it ("rx", "ry") where in the monitor what is behind starts, and ("k") how much bigger than what is
    /// round of it the corner of the edge is.
    numbers: CompositionPropertySet,
    /// The piece of the monitor there is behind: its left, its top, its right and its foot.
    has: Cell<[f32; 4]>,
}

/// The piece of the monitor to have behind for a glass that takes `at` (left, top, right, foot), with `had` there already. On its way (`moves`) it is no
/// less than there is, for what is behind not to change under it; and still, what there is stays too, unless it is much more than it takes. (Always on
/// the same steps: a blur that starts at another px, or is of another size, is a hair another blur.)
fn piece(at: [f32; 4], had: [f32; 4], moves: bool) -> [f32; 4] {
    let step = |i: usize| if i < 2 { (at[i] / STEP).floor() * STEP } else { (at[i] / STEP).ceil() * STEP };
    let own: [f32; 4] = std::array::from_fn(step);
    let all = std::array::from_fn(|i| if i < 2 { own[i].min(had[i]) } else { own[i].max(had[i]) });
    let area = |[l, t, r, b]: [f32; 4]| (r - l) * (b - t);
    if area(had) > 0.0 && (moves || all == had && area(had) <= 2.0 * area(own)) { all } else { own }
}

/// How round, of [`ROUND`], the corners of the edge are on a glass so big; or `was`, if that is near enough: on its way from one to the other
/// (a pill that grows into its panel) nothing of it changes in a cut.
fn part(w: f32, h: f32, round: f32, scale: f32, was: Option<u8>) -> u8 {
    let half = w.min(h) / 2.0;
    let big = ((2.0 * half - 48.0 * scale) / (192.0 * scale)).clamp(0.0, 1.0);
    let corner = round.max((WIDE.0 + WIDE.1 * big * big * (3.0 - 2.0 * big)) * scale).min(half);
    let own = ROUND * round.min(half) / corner.max(1.0);
    was.filter(|was| *was > 0 && own > 0.0 && (own - f32::from(*was)).abs() <= 2.0).unwrap_or(own.round() as u8)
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
        ["rx", "ry", "k"].iter().try_for_each(|name| q.InsertScalar(&HSTRING::from(*name), 0.0))?;
        let ends = of.water.and_then(|(ends, _)| ends.as_ref());
        let tie = |what: &CompositionObject, property: &str, to: &str| -> Result<()> {
            let e = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
            for (name, set) in [("p", Some(of.p)), ("q", Some(&q)), ("s", of.slide), ("w", ends), ("l", Some(of.state))] {
                set.map_or(Ok(()), |set| e.SetReferenceParameter(&HSTRING::from(name), set))?;
            }
            what.StartAnimation(&HSTRING::from(property), &e)
        };
        let number = |name: &str, to: &str| -> Result<()> {
            q.InsertScalar(&HSTRING::from(name), 0.0)?;
            tie(&q.cast()?, name, to)
        };
        // Told along the row and across it.
        let two = |along: &str, across: &str| if of.stands { format!("{across}, {along}") } else { format!("{along}, {across}") };
        let (long, high) = if of.stands { ("p.h", "p.w") } else { ("p.w", "p.h") };

        // How big it is, 0 a pill and 1 a panel: a big one is thicker, so it bends and blurs more. How big the corner of its edge is, for its round part to be as
        // round as the glass, and how far in the rim looks. And how long each end is: rounder than the glass, so that a square corner doesn't fold the picture.
        // (The corner is a hair more than the glass's, and an end a px more than that: Windows doesn't smooth all of what cuts a picture in pieces where one of
        // them ends right where the curve begins, or is next to nothing. It is now one end of the glass and now the other.)
        let (s, least) = (of.scale, "Min(p.w, p.h)");
        let part = format!("Clamp(({least} - {}) / {}, 0, 1)", 48.0 * s, 192.0 * s);
        number("big", &format!("{part} * {part} * (3 - 2 * {part})"))?;
        number("corner", &format!("Min(Max(p.r * q.k + 0.05, {} + {} * q.big), {least} / 2)", WIDE.0 * s, WIDE.1 * s))?;
        number("bend", &format!("Min(0.55 * {least}, {} + {} * q.big)", BEND.0 * s, BEND.1 * s))?;
        number("round", &format!("Min(p.r, {least} / 2)"))?;
        number("end", &format!("Min(Max(q.corner, Max(q.round * 1.5, 0.36 * {least})), {least} / 2) + 1"))?;

        // What is behind and as far around as the blur reaches, blurred; and of that, only as far as the glass goes. (How much, in
        // steps too small to be seen: each is all of it again.)
        let near = (NEAR * s).ceil();
        let (behind, sharp) = surface(comp, source)?;
        let (x, y) = match of.slide {
            Some(_) if of.stands => ("p.x", "p.y - s.s"),
            Some(_) => ("p.x - s.s", "p.y"),
            None => ("p.x", "p.y"),
        };
        let soft = comp.CreateSpriteVisual()?;
        let frost = tools.soft.CreateBrush()?;
        frost.SetSourceParameter(h!("what"), &sharp)?;
        tie(&frost.cast()?, "Blur.BlurAmount", &format!("l.blur * ({} + {} * Round(q.big * 4) / 4)", BLUR.0 * s, (BLUR.1 - BLUR.0) * s))?;
        soft.SetBrush(&frost)?;
        let (blurred, shown) = surface(comp, &soft.cast()?)?;
        blurred.SetSourceOffset(Vector2 { X: near, Y: near })?;

        // First, all over it, as it is seen where the glass is flat.
        let whole = Vector2 { X: 1.0, Y: 1.0 };
        let glass = comp.CreateContainerVisual()?;
        tie(&glass.cast()?, "Opacity", "p.own * l.on")?;
        tie(&glass.cast()?, "Size", "Vector2(p.w, p.h)")?;
        let flat = comp.CreateSpriteVisual()?;
        tie(&flat.cast()?, "Offset", &format!("Vector3(q.rx - ({x}), q.ry - ({y}), 0)"))?;
        flat.SetBrush(&shown)?;
        glass.Children()?.InsertAtTop(&flat)?;

        // How much bigger a px gets at each level going out from the middle of an end, along; and from the middle, across. (Told of where it is seen
        // most.)
        for (n, looks) in LEVELS.iter().enumerate() {
            let at = BAND * (1.0 - (1.0 - (1.0 - looks) * (1.0 - looks)).sqrt());
            for (name, half) in [("u", "q.end"), ("v", &format!("{high} / 2"))] {
                number(&format!("{name}{n}"), &format!("1 / Max(1 - {looks} * q.bend / Max({half} - {at} * q.corner, 1), 0.05)"))?;
            }
        }
        // Two pills that run together are two of these, each as far as where they meet; any other glass is one, all of it.
        let pills: &[[&str; 4]] = if ends.is_some() { &[["w.a", "w.b", "0", "w.mid"], ["w.c", "w.d", "w.mid", long]] } else { &[["0", long, "0", long]] };
        let (first, last) = if of.stands { ("Top", "Bottom") } else { ("Left", "Right") };
        let cut = |on: &Visual, from: &str, to: &str| -> Result<()> {
            let clip = comp.CreateInsetClipWithInsets(-REACH, -REACH, -REACH, -REACH)?;
            tie(&clip.cast()?, &format!("{first}Inset"), from)?;
            tie(&clip.cast()?, &format!("{last}Inset"), to)?;
            on.SetClip(&clip)
        };
        let mut edges = Vec::new();
        for [from, to, starts, ends] in pills {
            let pill = comp.CreateContainerVisual()?;
            tie(&pill.cast()?, "Offset", &format!("Vector3({}, 0)", two(from, "0")))?;
            if pills.len() > 1 {
                tie(&pill.cast()?, "Size", &format!("Vector2({})", two(&format!("{to} - {from}"), high)))?;
                cut(&pill.cast()?, &format!("{starts} - {from}"), &format!("{to} - {ends}"))?;
            }
            glass.Children()?.InsertAtTop(&pill)?;
            // Its two ends shrink around their own middle and what is between them only across: a line that goes under it stays straight. (That goes
            // under them to the next whole px of the monitor: where each had some of one there would be a line between two.) The last end is the first in a mirror.
            let (long, along) = (format!("({to} - {from})"), format!("({} + {from})", if of.stands { y } else { x }));
            let (at, off) = if of.stands { (format!("(q.ry - ({y}) - {from})"), format!("(q.rx - ({x}))")) } else { (format!("(q.rx - ({x}) - {from})"), format!("(q.ry - ({y}))")) };
            let (out, starts) = (format!("q.corner * {}", OUT / CORNER), format!("(Floor({along} + q.end) - {along})"));
            let end = format!("q.end + {out}");
            // (Which of the pictures of the edge each has, how it is turned, where it starts, how long it is, and how far from its start what is behind does.)
            let parts = [
                (1, 1.0, starts.clone(), format!("Max(Ceil({along} + {long} - q.end) - {along} - {starts}, 0)"), format!("{at} - {starts}")),
                (0, 1.0, format!("-{out}"), end.clone(), at.clone()),
                (0, -1.0, format!("{long} + {out}"), end, format!("({long} - {at})")),
            ];
            for (n, side, starts, size, way) in parts {
                let (edge, brush, part) = (comp.CreateNineGridBrush()?, tools.bent.CreateBrush()?, comp.CreateSpriteVisual()?);
                // (Only an end has corners.)
                let (own, first) = (OUT + CORNER, if n == 0 { OUT + CORNER } else { 0.0 });
                let sides = if of.stands { [own, first, own, 0.0] } else { [first, own, 0.0, own] };
                edge.SetInsetsWithValues(sides[0], sides[1], sides[2], sides[3])?;
                for (name, _) in ["Left", "Top", "Right", "Bottom"].iter().zip(sides).filter(|(_, px)| *px > 0.0) {
                    tie(&edge.cast()?, &format!("{name}InsetScale"), &format!("q.corner / {CORNER}"))?;
                }
                brush.SetSourceParameter(h!("edge"), &edge)?;
                for (level, map) in effect::MAPS.iter().enumerate() {
                    brush.SetSourceParameter(&HSTRING::from(*map), &shown)?;
                    let (u, v) = (format!("q.u{level}"), format!("q.v{level}"));
                    let at = if n == 0 { format!("{out} + q.end * (1 - {u}) + {u} * {way}") } else { way.clone() };
                    let (u, off) = (if n == 0 { format!("{side} * {u}") } else { "1".into() }, format!("{out} + {high} / 2 * (1 - {v}) + {v} * {off}"));
                    let [a, d] = if of.stands { [v, u] } else { [u, v] };
                    tie(&brush.cast()?, &format!("{map}.TransformMatrix"), &format!("Matrix3x2({a}, 0, 0, {d}, {})", two(&at, &off)))?;
                }
                part.SetBrush(&brush)?;
                part.SetScale(if of.stands { Vector3 { X: 1.0, Y: side, Z: 1.0 } } else { Vector3 { X: side, Y: 1.0, Z: 1.0 } })?;
                tie(&part.cast()?, "Offset", &format!("Vector3({}, 0)", two(&starts, &format!("-{out}"))))?;
                tie(&part.cast()?, "Size", &format!("Vector2({})", two(&size, &format!("{high} + 2 * {out}"))))?;
                pill.Children()?.InsertAtTop(&part)?;
                edges.push((n, edge));
            }
        }
        // White is held a little lower on a panel.
        let dim = comp.CreateSpriteVisual()?;
        dim.SetRelativeSizeAdjustment(whole)?;
        dim.SetBrush(&comp.CreateColorBrushWithColor(Color { A: 255, R: 18, G: 18, B: 18 })?)?;
        tie(&dim.cast()?, "Opacity", "0.114 * q.big")?;
        glass.Children()?.InsertAtTop(&dim)?;

        let light = comp.CreateContainerVisual()?;
        tie(&light.cast()?, "Size", "Vector2(p.w, p.h)")?;
        tie(&light.cast()?, "Opacity", "p.own * l.on * (1 - 0.2 * q.big)")?;
        for [from, to, starts, ends] in pills {
            let one = shine_on(comp, &tie, of, (from, to), (x, y))?;
            if pills.len() > 1 {
                cut(&one.cast()?, starts, &format!("{long} - {ends}"))?;
            }
            light.Children()?.InsertAtTop(&one)?;
        }
        // The shadow, a little lower than the glass.
        let reach = (REACH * s).round();
        let (shade, ink) = (comp.CreateContainerVisual()?, comp.CreateSpriteVisual()?);
        ink.SetRelativeSizeAdjustment(whole)?;
        ink.SetBrush(&tools.shade)?;
        shade.Children()?.InsertAtTop(&ink)?;
        tie(&shade.cast()?, "Size", &format!("Vector2(p.w + {0}, p.h + {0})", 2.0 * reach))?;
        tie(&shade.cast()?, "Offset", &format!("Vector3(p.x - {reach}, p.y - {reach} + {}, 0)", (4.0 * s).round()))?;

        Ok(Bend { glass, light, shade, ink, edges, round: Cell::default(), behind, soft, blurred, flat, near, scale: s, numbers: q, has: Cell::default() })
    }

    pub fn show(&self, on: bool) -> Result<()> {
        self.glass.SetIsVisible(on)?;
        self.light.SetIsVisible(on)
    }

    /// It goes to `to` (its left, top, right and foot, px of the monitor), with corners that `round`, or is there: have behind `at`, all that it
    /// takes on the way.
    pub fn fit(&self, tools: &Tools, at: [f32; 4], to: [f32; 4], round: f32, moves: bool) -> Result<()> {
        let part = part(to[2] - to[0], to[3] - to[1], round, self.scale, self.round.get());
        if self.round.replace(Some(part)) != Some(part) {
            let edge = tools.edge(part)?;
            self.edges.iter().try_for_each(|(n, grid)| grid.SetSource(&edge[*n]))?;
            self.numbers.InsertScalar(h!("k"), if part > 0 { ROUND / f32::from(part) } else { 0.0 })?;
        }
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
        self.flat.SetSize(own)?;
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
    use crate::{Engine, Painter, Screen, Shape, Shot, shot};
    use windows_numerics::Vector3;

    /// Each level looks further in than the one under it, and by little more than what is behind is blurred: half of one over the other is seen as what is
    /// half way, and not as two.
    #[test]
    fn no_level_is_far_from_the_next() {
        let looks: Vec<f32> = std::iter::once(0.0).chain(LEVELS).collect();
        for (bend, blur) in [(BEND.0, BLUR.0), (BEND.0 + BEND.1, BLUR.1)] {
            assert!(looks.windows(2).all(|two| two[0] < two[1] && (two[1] - two[0]) * bend < 2.8 * blur), "{looks:?}");
        }
    }

    /// The edge is as round as the glass, whatever it is told of: it comes to where the glass is flat at the same px all around.
    #[test]
    fn the_edge_goes_around_the_corner() {
        assert!(steep(0.0) == 1.0 && steep(1.0) == 0.0 && steep(0.3) > steep(0.5));
        for round in [0.0f32, 12.0, 30.0] {
            // (Px in from the outline, half way around the corner.)
            let there = round + (5.0 - round) * 0.5f32.sqrt();
            assert!((inside(40.0, 5.0, 80.0, round) - 5.0).abs() < 1e-3 && (round == 0.0 || (inside(there, there, 80.0, round) - 5.0).abs() < 1e-3), "{round}");
        }
    }

    /// On its way a glass has all of it behind from the start, and nothing changes as long as it stays in that; nor when it stops there. But a small one has
    /// no more than twice what it takes.
    #[test]
    fn what_is_behind_holds_still_while_the_glass_goes() {
        let pill = piece([900.0, 1030.0, 1000.0, 1070.0], [0.0; 4], false);
        assert_eq!(pill, [896.0, 1024.0, 1024.0, 1088.0]);
        let slides = piece([880.0, 1030.0, 1000.0, 1070.0], pill, true);
        assert_eq!(slides, [832.0, 1024.0, 1024.0, 1088.0]);
        assert_eq!(piece([900.0, 1030.0, 1000.0, 1070.0], slides, false), slides);
        let grows = piece([600.0, 300.0, 1300.0, 1070.0], slides, true);
        assert_eq!(grows, [576.0, 256.0, 1344.0, 1088.0]);
        assert_eq!(piece([700.0, 400.0, 1200.0, 1070.0], grows, true), grows);
        assert_eq!(piece([600.0, 300.0, 1300.0, 1070.0], grows, false), grows);
        assert_eq!(piece([900.0, 1030.0, 1000.0, 1070.0], grows, false), pill);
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
        [(h!("on"), 1.0), (h!("blur"), 1.0), (h!("lit"), 0.0), (h!("lx"), 0.0), (h!("ly"), 0.0)].into_iter().try_for_each(|(name, v)| state.InsertScalar(name, v))?;
        p.InsertScalar(h!("own"), 1.0)?;
        for (name, v) in (Shape { x: 50.0, y: 50.0, w, h, r }).numbers() {
            p.InsertScalar(&HSTRING::from(name), v)?;
        }
        let painter = Painter::new(engine)?;
        let tools = Tools::new(comp, &painter.surfaces, 1.0, stands)?;
        let bend = Bend::new(comp, &tools, &source.cast()?, &Of { p: &p, slide: None, water: None, state: &state, stands, scale: 1.0 })?;
        let all = [50.0, 50.0, 50.0 + w, 50.0 + h];
        bend.fit(&tools, all, all, r, false)?;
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
