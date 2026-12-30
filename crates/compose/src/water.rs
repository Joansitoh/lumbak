//! Two glasses beside each other in a row that run together as drops do, or part (`lumbak_core::melt`). While they are on their
//! way neither shows what it is made of, only what it holds: under both there is one glass, blurred or liquid as they are, cut
//! to the outline of the two and with one line around it. So there is no seam, and nowhere is one glass seen through another.
//!
//! All of the way is told when it begins, and again from wherever it is after a change of mind; the compositor goes from one
//! outline to the next. Once it is still it looks as what it stood for, which [has it all back](Water::ends).
use crate::{Glass, Look, Screen, Shape};
use lumbak_core::melt::{Melt, Moment, Point, Rest, SOFT};
use std::time::{Duration, Instant};
use windows::Graphics::{IGeometrySource2D, IGeometrySource2D_Impl};
use windows::UI::Color;
use windows::UI::Composition::{CompositionPath, CompositionPathGeometry, CompositionPropertySet};
use windows::Win32::Foundation::E_NOTIMPL;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN};
use windows::Win32::Graphics::Direct2D::{D2D1_FACTORY_TYPE_MULTI_THREADED, D2D1CreateFactory, ID2D1Factory, ID2D1Geometry};
use windows::Win32::System::WinRT::Graphics::Direct2D::{IGeometrySource2DInterop, IGeometrySource2DInterop_Impl};
use windows::core::{Ref, Result, h, implement};
use windows_numerics::Vector2;

/// How many outlines it is told, all of its time: what is between two of them, the compositor knows.
const FRAMES: usize = 40;

/// A shape of Direct2D's, as the compositor asks for it.
#[implement(IGeometrySource2D, IGeometrySource2DInterop)]
struct Outline(ID2D1Geometry);

impl IGeometrySource2D_Impl for Outline_Impl {}

impl IGeometrySource2DInterop_Impl for Outline_Impl {
    fn GetGeometry(&self) -> Result<ID2D1Geometry> {
        Ok(self.0.clone())
    }

    fn TryGetGeometryUsingFactory(&self, _: Ref<ID2D1Factory>) -> Result<ID2D1Geometry> {
        Err(E_NOTIMPL.into())
    }
}

/// Lines of curves through `points`, each closed or not.
pub(crate) fn path(factory: &ID2D1Factory, lines: &[&[Vector2]], closed: bool) -> Result<CompositionPath> {
    unsafe {
        let path = factory.CreatePathGeometry()?;
        let pen = path.Open()?;
        for points in lines {
            pen.BeginFigure(points[0], if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            for [a, b, c] in points[1..].as_chunks::<3>().0 {
                pen.AddBezier(&D2D1_BEZIER_SEGMENT { point1: *a, point2: *b, point3: *c });
            }
            pen.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
        }
        pen.Close()?;
        CompositionPath::Create(&IGeometrySource2D::from(Outline(path.into())))
    }
}

/// A glass cut to an outline that changes as it was told, with one line around it: what several look as while they are one.
pub(crate) struct Cut {
    pub glass: Glass,
    /// All of it, and the line around it.
    whole: CompositionPathGeometry,
    line: CompositionPathGeometry,
    factory: ID2D1Factory,
}

impl Cut {
    /// Right under `lower`. `ends`: where the two pills in it are, if that is what it is.
    pub fn new(screen: &Screen, lower: &Glass, tint: Color, ends: Option<CompositionPropertySet>) -> Result<Self> {
        let glass = lower.another_new(screen, lower.to(), tint)?;
        glass.beneath(lower)?;
        let (whole, line) = (glass.compositor().CreatePathGeometry()?, glass.compositor().CreatePathGeometry()?);
        glass.outlined(&whole, &line)?;
        _ = glass.water.set((ends, line.clone()));
        Ok(Cut { glass, whole, line, factory: unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, None)? } })
    }

    /// From now on it goes from one of `frames` to the next, each at its part of `lasts` (0 to 1). `outline`: the curves of one, from the
    /// glass's corner, so many px in from its edge. `open`: there is no line from the end of each to its start.
    pub fn tell<T>(&self, frames: &[(f32, T)], lasts: Duration, open: bool, outline: impl Fn(&T, f32) -> Vec<Vec<Vector2>>) -> Result<()> {
        let comp = self.glass.compositor();
        // (Half a px in, the line is sharp.)
        for (geometry, inside, closed) in [(&self.whole, 0.0, true), (&self.line, 0.5, !open)] {
            let goes = comp.CreatePathKeyFrameAnimation()?;
            let even = comp.CreateLinearEasingFunction()?;
            for (part, frame) in frames {
                let curves = outline(frame, inside);
                let outline = path(&self.factory, &curves.iter().map(Vec::as_slice).collect::<Vec<_>>(), closed)?;
                if *part == 0.0 {
                    geometry.SetPath(&outline)?;
                }
                goes.InsertKeyFrameWithEasingFunction(*part, &outline, &even)?;
            }
            goes.SetDuration(lasts.into())?;
            geometry.StartAnimation(h!("Path"), &goes)?;
        }
        Ok(())
    }
}

pub struct Water {
    cut: Cut,
    melt: Melt,
    /// How far its row had gone when it was last told, and until when it moves.
    along: f32,
    until: Instant,
}

impl Water {
    /// In place of what `glasses` are made of, the lower one first, which stay `rest` (in px of the screen): with their tint
    /// and look. `slow` times slower than it is.
    pub fn new(screen: &Screen, glasses: [&Glass; 2], rest: Rest, tint: Color, look: Look, slow: f32) -> Result<Self> {
        let [lower, _] = glasses;
        let at = lower.to();
        let cut = Cut::new(screen, lower, tint, Some(lower.compositor().CreatePropertySet()?))?;
        let glass = &cut.glass;
        let along = glass.edge.pair(glass.along()).0;
        let melt = Melt::new(rest.further(along), (glass.edge.pair((at.w, at.h)).1, at.r), slow);
        let mut water = Water { cut, melt, along, until: Instant::now() };
        water.tell(Instant::now())?;
        // (It is there before they are gone.)
        water.cut.glass.shadow(false, 1)?;
        water.cut.glass.look(screen, look)?;
        glasses.into_iter().try_for_each(|glass| glass.lend(true))?;
        Ok(water)
    }

    /// Now they go to be so, from however they are.
    pub fn go(&mut self, rest: Rest) -> Result<()> {
        self.along = self.cut.glass.edge.pair(self.cut.glass.along()).0;
        let (now, rest) = (Instant::now(), rest.further(self.along));
        if rest == self.melt.to() {
            return Ok(());
        }
        self.melt.go(now, rest);
        self.tell(now)
    }

    fn tell(&mut self, now: Instant) -> Result<()> {
        let lasts = self.melt.lasts(now).max(Duration::from_millis(1)); // (the least an animation takes)
        self.until = now + lasts;
        let frames: Vec<(f32, Moment)> = self.melt.frames(now, lasts, FRAMES).collect();
        // Its box is as long as it gets: only what is in its outline is seen of it.
        let from = frames.iter().fold(f32::MAX, |v, (_, moment)| v.min(moment.ends[0])).floor() - 1.0;
        let to = frames.iter().fold(f32::MIN, |v, (_, moment)| v.max(moment.ends[1])).ceil() + 1.0;
        let (edge, at) = (self.cut.glass.edge, self.cut.glass.to());
        let ((x, y), (w, h)) = (edge.pair((from - self.along, edge.pair((at.x, at.y)).1)), edge.pair((to - from, edge.pair((at.w, at.h)).1)));
        self.cut.glass.be(Shape { x, y, w, h, r: at.r })?;

        let middle = edge.pair((w, h)).1 / 2.0;
        let put = |(along, off): Point| {
            let (x, y) = edge.pair((along - from, off + middle));
            Vector2 { X: x, Y: y }
        };
        // (The line is left open where they meet.)
        self.cut.tell(&frames, lasts, true, |moment, inside| moment.inside(inside).outline().map(|half| straight(half.map(put))).into())?;
        self.pills(&frames, from, lasts)
    }

    /// And where each of the two is, for the liquid look: "a" to "b" and "c" to "d", and "mid" where they meet, from its corner. The
    /// ends that face each other bend what is behind as any other, and go into the other pill as the two get to be one.
    fn pills(&self, frames: &[(f32, Moment)], from: f32, lasts: Duration) -> Result<()> {
        let (Some((Some(ends), _)), comp) = (self.cut.glass.water.get(), self.cut.glass.compositor()) else { return Ok(()) };
        let even = comp.CreateLinearEasingFunction()?;
        for (n, name) in [h!("a"), h!("b"), h!("mid"), h!("c"), h!("d")].into_iter().enumerate() {
            let goes = comp.CreateScalarKeyFrameAnimation()?;
            for (part, moment) in frames {
                let into = moment.soft / SOFT / 2.0 - moment.gap / 2.0;
                let at = [moment.ends[0], moment.mid + into, moment.mid, moment.mid - into, moment.ends[1]][n] - from;
                if *part == 0.0 {
                    ends.InsertScalar(name, at)?;
                }
                goes.InsertKeyFrameWithEasingFunction(*part, at, &even)?;
            }
            goes.SetDuration(lasts.into())?;
            ends.StartAnimation(name, &goes)?;
        }
        Ok(())
    }

    /// The spring of its two ends as they go to be one, or two: for what they hold to go with them.
    pub fn swing(&self, joins: bool) -> (f32, f32) {
        self.melt.swing(joins)
    }

    /// It has got there.
    pub fn over(&self) -> bool {
        Instant::now() >= self.until
    }

    /// It fades near the edges of the screen, as the rest of its row ([`Glass::veil`]).
    pub fn veil(&self, on: bool) -> Result<()> {
        self.cut.glass.veil(on)
    }

    /// Those have what they are made of again, and it goes.
    pub fn ends(self, glasses: [&Glass; 2]) -> Result<()> {
        glasses.into_iter().try_for_each(|glass| glass.lend(false))
    }
}

/// Straight lines through `points`, as the curves [`path`] takes.
fn straight(points: impl AsRef<[Vector2]>) -> Vec<Vector2> {
    let points = points.as_ref();
    let part = |a: Vector2, b: Vector2, much: f32| Vector2 { X: a.X + (b.X - a.X) * much, Y: a.Y + (b.Y - a.Y) * much };
    points[..1].iter().copied().chain(points.windows(2).flat_map(|two| [1.0 / 3.0, 2.0 / 3.0, 1.0].map(|much| part(two[0], two[1], much)))).collect()
}
