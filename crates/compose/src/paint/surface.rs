//! What is painted once and moved by the compositor: a picture on a visual, and the ways it comes, goes and turns.

use super::*;

/// How many surfaces have been painted since the program started: what has to stay as it is while things
/// only move.
pub static PAINTS: AtomicU32 = AtomicU32::new(0);

/// How something travels: fast at first, with a long soft end; or slowing down all the way.
pub(super) const FAST: [Vector2; 2] = [Vector2 { X: 0.16, Y: 1.0 }, Vector2 { X: 0.3, Y: 1.0 }];
pub(super) const EVEN: [Vector2; 2] = [Vector2 { X: 0.33, Y: 1.0 }, Vector2 { X: 0.68, Y: 1.0 }];

/// A painted picture on screen, one px of it per px of the screen. Leaves the tree when dropped.
pub struct Surface {
    pub(crate) surface: CompositionDrawingSurface,
    visual: SpriteVisual,
    size: Cell<(u32, u32)>,
    leans: Cell<f32>,
    /// Where it was put, if nothing has moved it since.
    held: Cell<Option<(f32, f32)>>,
}

impl Surface {
    /// Of `w` x `h` physical px. It shows nothing until it is painted and put somewhere
    /// ([`Glass::hold`](crate::Glass::hold)).
    pub fn new(painter: &Painter, w: u32, h: u32) -> Result<Self> {
        Self::of(&painter.comp, &painter.surfaces, w, h)
    }

    pub(crate) fn of(comp: &Compositor, surfaces: &CompositionGraphicsDevice, w: u32, h: u32) -> Result<Self> {
        let (w, h) = (w.max(1), h.max(1));
        let surface = surfaces.CreateDrawingSurface(Size { Width: w as f32, Height: h as f32 }, DirectXPixelFormat::B8G8R8A8UIntNormalized, DirectXAlphaMode::Premultiplied)?;
        let brush = comp.CreateSurfaceBrushWithSurface(&surface)?;
        brush.SetStretch(CompositionStretch::None)?;
        brush.SetHorizontalAlignmentRatio(0.0)?;
        brush.SetVerticalAlignmentRatio(0.0)?;
        let visual = comp.CreateSpriteVisual()?;
        visual.SetBrush(&brush)?;
        visual.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        Ok(Surface { surface, visual, size: Cell::new((w, h)), leans: Cell::new(0.0), held: Cell::new(None) })
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    /// In physical px.
    pub fn size(&self) -> (u32, u32) {
        self.size.get()
    }

    /// Its top left corner within what holds it. Whole px: between two, everything in it blurs.
    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.held.set(None);
        self.visual.SetOffset(Vector3 { X: x.round(), Y: y.round(), Z: 0.0 })
    }

    /// Be at `x`, `y` now, whatever was taking it somewhere: for what follows the pointer.
    pub fn put(&self, x: f32, y: f32) -> Result<()> {
        // (By an animation of a moment: a place that is only set, over one that was moving it, may be skipped by the compositor, which
        // doesn't say where that left it.)
        let (x, y) = (x.round(), y.round());
        for (part, to) in [(h!("Offset.X"), x), (h!("Offset.Y"), y)] {
            let there = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
            there.InsertKeyFrame(0.0, to)?;
            there.InsertKeyFrame(1.0, to)?;
            there.SetDuration(TimeSpan { Duration: 10_000 })?;
            self.visual.StartAnimation(part, &there)?;
        }
        self.held.set(Some((x, y)));
        Ok(())
    }

    /// Nothing of what it holds is seen past its sides.
    pub fn cut(&self) -> Result<()> {
        self.visual.SetClip(&self.visual.Compositor()?.CreateInsetClip()?)
    }

    /// Nothing of what it holds is seen left of `left` nor right of `right`, however high or low that is.
    pub fn cut_to(&self, left: f32, right: f32) -> Result<()> {
        const FAR: f32 = 100_000.0;
        let clip = self.visual.Compositor()?.CreateInsetClipWithInsets(left, -FAR, self.size.get().0 as f32 - right, -FAR)?;
        self.visual.SetClip(&clip)
    }

    /// Slide to `x` within what holds it, on a spring of the compositor's.
    // ponytail: `place` while this still runs may be skipped by the compositor (others found:
    // it does not know where an animation left a value). A 1 ms animation instead, if it shows.
    pub fn glide(&self, x: f32) -> Result<()> {
        let spring = crate::sprung(&self.visual.Compositor()?, None, x.round(), (0.9, 0.03))?;
        self.visual.StartAnimation(h!("Offset.X"), &spring)
    }

    /// Slide to `x`, `y` within what holds it, on a spring of the compositor's that doesn't swing past.
    pub fn slide(&self, x: f32, y: f32) -> Result<()> {
        self.slide_as(x, y, Swing::like((0.92, 0.038)))
    }

    /// The same as `swing` says: that of what it goes with.
    pub fn slide_as(&self, x: f32, y: f32, swing: Swing) -> Result<()> {
        let ((damping, period), held) = (swing.feel(), self.held.take());
        for (part, to, from) in [(h!("Offset.X"), x, held.map(|h| h.0)), (h!("Offset.Y"), y, held.map(|h| h.1))] {
            // (A spring that has no way to go would leave it where the compositor saw it last.)
            if from == Some(to.round()) {
                continue;
            }
            let spring = crate::sprung(&self.visual.Compositor()?, None, to.round(), (damping, period))?;
            self.visual.StartAnimation(part, &spring)?;
        }
        Ok(())
    }

    /// A short spring from below. The delay and all the motion belong to the compositor.
    pub fn rise_after(&self, wait: u32, by: f32) -> Result<()> {
        if crate::light() {
            return self.enter_after(0, 0.0, by);
        }
        self.appear(i64::from(wait) * 10_000)?;
        let comp = self.visual.Compositor()?;
        let way = comp.CreateScalarKeyFrameAnimation()?;
        // A natural spring has no delay. Sample its path once for the compositor's delayed key frames.
        let spring = lumbak_core::spring::Spring { from: by, to: 0.0, velocity: 0.0, damping: 0.68, period: 0.041 };
        let even = comp.CreateLinearEasingFunction()?;
        for i in 0..24 {
            let at = i as f32 / 24.0;
            way.InsertKeyFrameWithEasingFunction(at, spring.at(0.39 * at).0, &even)?;
        }
        way.InsertKeyFrameWithEasingFunction(1.0, 0.0, &even)?;
        way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
        way.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
        way.SetDuration(TimeSpan { Duration: 3_900_000 })?;
        self.visual.StartAnimation(h!("TransformMatrix._42"), &way)
    }

    /// Give a little, then spring back. Also works while the surface is still rising.
    pub fn bounce(&self, wait: u32) -> Result<()> {
        self.middle()?;
        let way = self.visual.Compositor()?.CreateVector3KeyFrameAnimation()?;
        for (at, v) in [(0.19, 0.955), (0.53, 1.025), (1.0, 1.0)] {
            way.InsertKeyFrame(at, Vector3 { X: v, Y: v, Z: 1.0 })?;
        }
        way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
        way.SetDuration(TimeSpan { Duration: 3_600_000 })?;
        self.visual.StartAnimation(h!("Scale"), &way)
    }

    /// Come in: it appears while it travels the last `dx`, `dy` px to its place. (The way is made
    /// with its anchor, so whatever decides its place, a spring or an expression, is left alone.)
    pub fn enter(&self, dx: f32, dy: f32) -> Result<()> {
        self.appear(300_000)?;
        self.travel(Some((dx, dy)), (0.0, 0.0), 0, 3_200_000, FAST)
    }

    /// Come in `wait` ms from now, to a place that others have to leave first. The way is seen: it
    /// starts with the fade, and more evenly than [`enter`](Self::enter)'s.
    pub fn enter_after(&self, wait: u32, dx: f32, dy: f32) -> Result<()> {
        let wait = wait as i64 * 10_000;
        self.appear(wait)?;
        self.travel(Some((dx, dy)), (0.0, 0.0), wait, 3_200_000, EVEN)
    }

    /// Travel the last `dx`, `dy` px to its place, seen all the way: what was just painted that much further
    /// on doesn't jump there.
    pub fn follow(&self, dx: f32, dy: f32) -> Result<()> {
        self.travel(Some((dx, dy)), (0.0, 0.0), 0, 3_200_000, EVEN)
    }

    fn appear(&self, wait: i64) -> Result<()> {
        let (wait, lasts) = if crate::light() { (wait / 3, 1_000_000) } else { (wait, 1_800_000) };
        let comp = self.visual.Compositor()?;
        let fade = comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(0.0, 0.0)?;
        fade.InsertKeyFrame(1.0, 1.0)?;
        fade.SetDelayTime(TimeSpan { Duration: wait })?;
        fade.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
        fade.SetDuration(TimeSpan { Duration: lasts })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    /// Go away: it fades fast while it starts towards `dx`, `dy`. Keep it until it has gone (a
    /// quarter of a second), then drop it.
    pub fn exit(&self, dx: f32, dy: f32) -> Result<()> {
        self.leave()?;
        self.travel(None, (dx, dy), 0, 2_000_000, FAST)
    }

    /// Go away into something smaller that holds it from now on, at `x`, `y` (this one's own corner there): it shrinks
    /// around its middle on its way, and fades at the end. Keep it until it has gone, as for [`exit`](Self::exit).
    pub fn sink(&self, x: f32, y: f32) -> Result<()> {
        self.slide(x, y)?;
        let (comp, (w, h)) = (self.visual.Compositor()?, self.size.get());
        let time = TimeSpan { Duration: 2_600_000 };
        self.visual.SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })?;
        let shrink = comp.CreateVector3KeyFrameAnimation()?;
        shrink.InsertKeyFrameWithEasingFunction(1.0, Vector3 { X: 0.35, Y: 0.35, Z: 1.0 }, &comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?)?;
        shrink.SetDuration(time)?;
        self.visual.StartAnimation(h!("Scale"), &shrink)?;
        let fade = comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(0.4, 1.0)?;
        fade.InsertKeyFrame(1.0, 0.0)?;
        fade.SetDuration(time)?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    /// Go in 240 ms from one place to another, each with how big it is there, of its own size: what is in two things, small in one of
    /// them, is seen to go from the one to the other. (`from`, none: from where it is.)
    pub fn fly(&self, from: Option<(f32, f32, f32)>, to: (f32, f32, f32)) -> Result<()> {
        self.fly_after(0, 240, from, to)
    }

    /// The same, `wait` ms from now and in `ms`. Until then it is where it comes from.
    pub fn fly_after(&self, wait: u32, ms: u32, from: Option<(f32, f32, f32)>, (x, y, scale): (f32, f32, f32)) -> Result<()> {
        self.held.set(None);
        self.visual.SetCenterPoint(Vector3::default())?;
        let comp = self.visual.Compositor()?;
        let ease = comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?;
        for (part, was, to) in [(h!("Offset.X"), from.map(|f| f.0), x.round()), (h!("Offset.Y"), from.map(|f| f.1), y.round()), (h!("Scale.X"), from.map(|f| f.2), scale), (h!("Scale.Y"), from.map(|f| f.2), scale)] {
            let way = comp.CreateScalarKeyFrameAnimation()?;
            if let Some(was) = was {
                way.InsertKeyFrame(0.0, was)?;
            }
            way.InsertKeyFrameWithEasingFunction(1.0, to, &ease)?;
            way.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
            if wait > 0 {
                way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
                way.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
            }
            self.visual.StartAnimation(part, &way)?;
        }
        Ok(())
    }

    /// The same as `swing` says: with a glass that goes so, and what is in it.
    pub fn fly_as(&self, from: Option<(f32, f32, f32)>, (x, y, scale): (f32, f32, f32), swing: Swing) -> Result<()> {
        self.held.set(None);
        self.visual.SetCenterPoint(Vector3::default())?;
        let (damping, period) = swing.feel();
        for (part, was, to) in [(h!("Offset.X"), from.map(|f| f.0), x.round()), (h!("Offset.Y"), from.map(|f| f.1), y.round()), (h!("Scale.X"), from.map(|f| f.2), scale), (h!("Scale.Y"), from.map(|f| f.2), scale)] {
            let spring = crate::sprung(&self.visual.Compositor()?, was, to, (damping, period))?;
            self.visual.StartAnimation(part, &spring)?;
        }
        Ok(())
    }

    fn travel(&self, from: Option<(f32, f32)>, to: (f32, f32), wait: i64, ticks: i64, ease: [Vector2; 2]) -> Result<()> {
        let (wait, ticks) = if crate::light() { (wait / 3, ticks / 2) } else { (wait, ticks) };
        let comp = self.visual.Compositor()?;
        let (w, h) = self.size.get();
        let anchor = |(dx, dy): (f32, f32)| Vector2 { X: -dx / w as f32, Y: -dy / h as f32 };
        let ease = comp.CreateCubicBezierEasingFunction(ease[0], ease[1])?;
        let way = comp.CreateVector2KeyFrameAnimation()?;
        if let Some(from) = from {
            way.InsertKeyFrame(0.0, anchor(from))?;
        }
        way.InsertKeyFrameWithEasingFunction(1.0, anchor(to), &ease)?;
        way.SetDuration(TimeSpan { Duration: ticks })?;
        if wait > 0 {
            way.SetDelayTime(TimeSpan { Duration: wait })?;
            way.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
        }
        self.visual.StartAnimation(h!("AnchorPoint"), &way)
    }

    /// Fade to `opacity` (0 to 1), a short one.
    pub fn fade(&self, opacity: f32) -> Result<()> {
        self.fade_after(0, opacity)
    }

    /// The same, `wait` ms from now.
    pub fn fade_after(&self, wait: u32, opacity: f32) -> Result<()> {
        let fade = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDelayTime(TimeSpan { Duration: wait as i64 * 10_000 })?;
        fade.SetDuration(TimeSpan { Duration: 1_200_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    /// Take the place of `old`, which is under the same parent, one through the other in `ms`: over it, and
    /// only once it can't be seen through does the old one go (a picture with clear parts would keep it).
    pub fn cross(&self, old: &Surface, ms: u32) -> Result<()> {
        let comp = self.visual.Compositor()?;
        let all = self.visual.Parent()?.Children()?;
        all.Remove(&self.visual)?;
        all.InsertAtTop(&self.visual)?;
        let time = TimeSpan { Duration: ms.max(1) as i64 * 10_000 };
        let come = comp.CreateScalarKeyFrameAnimation()?;
        come.InsertKeyFrame(0.0, 0.0)?;
        come.InsertKeyFrameWithEasingFunction(0.6, 1.0, &comp.CreateLinearEasingFunction()?)?;
        come.SetDuration(time)?;
        self.visual.StartAnimation(h!("Opacity"), &come)?;
        // From however far the old one had come itself; it goes slowly at first.
        let late = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.7, Y: 0.0 }, Vector2 { X: 1.0, Y: 1.0 })?;
        let go = comp.CreateScalarKeyFrameAnimation()?;
        go.InsertKeyFrameWithEasingFunction(1.0, 0.0, &late)?;
        go.SetDuration(time)?;
        old.visual.StartAnimation(h!("Opacity"), &go)
    }

    /// Stand `by` px to the right of its place, wherever that is; it goes there in 200 ms.
    pub fn lean(&self, by: f32) -> Result<()> {
        if self.leans.replace(by) == by {
            return Ok(());
        }
        let comp = self.visual.Compositor()?;
        let way = comp.CreateScalarKeyFrameAnimation()?;
        way.InsertKeyFrameWithEasingFunction(1.0, by, &comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?)?;
        way.SetDuration(TimeSpan { Duration: 2_000_000 })?;
        self.visual.StartAnimation(h!("TransformMatrix._41"), &way)
    }

    /// Shake its head, `by` px to each side and less each time, and be where it was: what was written there isn't it.
    pub fn shake(&self, by: f32) -> Result<()> {
        let comp = self.visual.Compositor()?;
        let (way, ease) = (comp.CreateScalarKeyFrameAnimation()?, comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?);
        for (at, part) in [(0.15, -1.0), (0.38, 0.8), (0.6, -0.5), (0.8, 0.25), (1.0, 0.0)] {
            way.InsertKeyFrameWithEasingFunction(at, by * part, &ease)?;
        }
        way.SetDuration(TimeSpan { Duration: 4_200_000 })?;
        self.visual.StartAnimation(h!("TransformMatrix._41"), &way)
    }

    /// Turn around its middle to that many degrees, slowing down all the way.
    pub fn turn(&self, degrees: f32) -> Result<()> {
        let (comp, (w, h)) = (self.visual.Compositor()?, self.size.get());
        self.visual.SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })?;
        let turn = comp.CreateScalarKeyFrameAnimation()?;
        turn.InsertKeyFrameWithEasingFunction(1.0, degrees, &comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?)?;
        turn.SetDuration(TimeSpan { Duration: 2_600_000 })?;
        self.visual.StartAnimation(h!("RotationAngleInDegrees"), &turn)
    }

    /// Turn round and round, a turn each 0.9 s; or stop where it began, slowing down from wherever it is.
    pub fn spin(&self, goes: bool) -> Result<()> {
        let (comp, (w, h)) = (self.visual.Compositor()?, self.size.get());
        self.visual.SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })?;
        let turn = comp.CreateScalarKeyFrameAnimation()?;
        if goes {
            turn.InsertKeyFrame(0.0, 0.0)?;
            turn.InsertKeyFrameWithEasingFunction(1.0, 360.0, &comp.CreateLinearEasingFunction()?)?;
            turn.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        } else {
            turn.InsertKeyFrameWithEasingFunction(1.0, 360.0, &comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?)?;
        }
        turn.SetDuration(TimeSpan { Duration: if goes { 9_000_000 } else { 6_000_000 } })?;
        self.visual.StartAnimation(h!("RotationAngleInDegrees"), &turn)
    }

    /// One turn, and no more.
    pub fn round(&self) -> Result<()> {
        self.visual.SetRotationAngleInDegrees(0.0)?;
        self.spin(false)
    }

    /// Come out of its middle, a little past its size and back.
    pub fn pop(&self) -> Result<()> {
        let comp = self.visual.Compositor()?;
        self.middle()?;
        let one = |v: f32| PropertyValue::CreateSingle(v)?.cast::<IReference<f32>>();
        for part in [h!("Scale.X"), h!("Scale.Y")] {
            let spring = comp.CreateSpringScalarAnimation()?;
            spring.SetInitialValue(&one(0.2)?)?;
            spring.SetFinalValue(&one(1.0)?)?;
            spring.SetDampingRatio(0.55)?;
            spring.SetPeriod(TimeSpan { Duration: 550_000 })?;
            self.visual.StartAnimation(part, &spring)?;
        }
        self.appear(0)
    }

    /// Go back into its middle. Keep it until it has gone, as for [`exit`](Self::exit).
    pub fn shrink(&self) -> Result<()> {
        let comp = self.visual.Compositor()?;
        self.middle()?;
        for part in [h!("Scale.X"), h!("Scale.Y")] {
            let small = comp.CreateScalarKeyFrameAnimation()?;
            small.InsertKeyFrame(1.0, 0.2)?;
            small.SetDuration(TimeSpan { Duration: 1_600_000 })?;
            self.visual.StartAnimation(part, &small)?;
        }
        self.fade(0.0)
    }

    fn middle(&self) -> Result<()> {
        let (w, h) = self.size.get();
        self.visual.SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })
    }

    /// Go away: a quick fade, so that what comes in its place is never read through it.
    pub fn leave(&self) -> Result<()> {
        leave(&self.visual)
    }

    /// Come in place of what left: a moment later, a soft fade while it grows the last bit from
    /// its foot.
    pub fn arrive(&self) -> Result<()> {
        arrive(&self.visual)
    }

    /// The same picture once more, on nothing yet: one goes while the other comes, somewhere else, and nothing is
    /// painted. (What is painted on one later is on both.)
    pub fn twin(&self) -> Result<Surface> {
        let visual = self.visual.Compositor()?.CreateSpriteVisual()?;
        visual.SetBrush(&self.visual.Brush()?)?;
        visual.SetSize(self.visual.Size()?)?;
        Ok(Surface { surface: self.surface.clone(), visual, size: self.size.clone(), leans: Cell::new(0.0), held: Cell::new(None) })
    }

    /// Be as big as what holds it from now on, whatever its own size: its picture covers it, cut from the middle, and nothing is painted.
    pub fn fills(&self) -> Result<()> {
        let brush = self.visual.Brush()?.cast::<CompositionSurfaceBrush>()?;
        brush.SetStretch(CompositionStretch::UniformToFill)?;
        brush.SetHorizontalAlignmentRatio(0.5)?;
        brush.SetVerticalAlignmentRatio(0.5)?;
        self.visual.SetSize(Vector2::default())?;
        self.visual.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })
    }

    /// Paint it again after this if the size changed.
    pub fn resize(&self, w: u32, h: u32) -> Result<()> {
        let (w, h) = (w.max(1), h.max(1));
        if self.size.get() == (w, h) {
            return Ok(());
        }
        unsafe { self.surface.cast::<ICompositionDrawingSurfaceInterop>()?.Resize(SIZE { cx: w as i32, cy: h as i32 })? };
        self.visual.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        self.size.set((w, h));
        Ok(())
    }

    /// Paints all of it anew, from transparent. One surface at a time: `draw` must not paint another.
    pub fn paint(&self, draw: impl FnOnce(&Context) -> Result<()>) -> Result<()> {
        let mut draw = Some(draw);
        self.paints(&mut |dc| draw.take().map_or(Ok(()), |draw| draw(dc)))
    }

    /// (Once in the program and not once for each that paints, which are hundreds.)
    #[inline(never)]
    fn paints(&self, draw: &mut dyn FnMut(&Context) -> Result<()>) -> Result<()> {
        PAINTS.fetch_add(1, Relaxed);
        unsafe {
            let surface: ICompositionDrawingSurfaceInterop = self.surface.cast()?;
            // Windows packs small surfaces into one big one; `at` is where in it this one is.
            let mut at = POINT::default();
            let dc: Context = surface.BeginDraw(None, &mut at)?;
            dc.SetDpi(96.0, 96.0); // a unit is a physical px
            dc.SetTransform(&Matrix3x2::translation(at.x as f32, at.y as f32));
            dc.Clear(None);
            let drawn = draw(&dc);
            // Always, or the device refuses every paint after this one.
            surface.EndDraw()?;
            drawn
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        crate::let_go(&self.visual);
    }
}

/// [`Surface::leave`], for any visual and all it holds.
pub fn leave(visual: &SpriteVisual) -> Result<()> {
    leave_in(visual, 80)
}

/// The same in so many ms: what goes with a big glass, which takes longer.
pub fn leave_in(visual: &SpriteVisual, ms: u32) -> Result<()> {
    let fade = visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
    fade.InsertKeyFrame(1.0, 0.0)?;
    fade.SetDuration(TimeSpan { Duration: ms as i64 * 10_000 })?;
    visual.StartAnimation(h!("Opacity"), &fade)
}

/// The same, and it doesn't grow: what has many glasses in it, which would each be made anew at every size.
pub fn arrive_still(visual: &SpriteVisual) -> Result<()> {
    let fade = visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
    fade.InsertKeyFrame(0.0, 0.0)?;
    fade.InsertKeyFrame(1.0, 1.0)?;
    fade.SetDuration(TimeSpan { Duration: 1_400_000 })?;
    visual.SetScale(Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
    visual.StartAnimation(h!("Opacity"), &fade)
}

/// [`Surface::arrive`], for any visual and all it holds.
pub fn arrive(visual: &SpriteVisual) -> Result<()> {
    let comp = visual.Compositor()?;
    let fade = comp.CreateScalarKeyFrameAnimation()?;
    fade.InsertKeyFrame(0.0, 0.0)?;
    fade.InsertKeyFrame(1.0, 1.0)?;
    if crate::light() {
        // (With its glass, which is there whole: `Glass::turn`. It may have been left smaller.)
        fade.SetDuration(TimeSpan { Duration: 800_000 })?;
        visual.SetScale(Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
        return visual.StartAnimation(h!("Opacity"), &fade);
    }
    fade.SetDelayTime(TimeSpan { Duration: 200_000 })?;
    fade.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    fade.SetDuration(TimeSpan { Duration: 1_100_000 })?;
    let ease = comp.CreateCubicBezierEasingFunction(FAST[0], FAST[1])?;
    let grow = comp.CreateVector3KeyFrameAnimation()?;
    grow.InsertKeyFrame(0.0, Vector3 { X: 0.95, Y: 0.95, Z: 1.0 })?;
    grow.InsertKeyFrameWithEasingFunction(1.0, Vector3 { X: 1.0, Y: 1.0, Z: 1.0 }, &ease)?;
    grow.SetDuration(TimeSpan { Duration: 3_000_000 })?;
    let size = visual.Size()?;
    visual.SetCenterPoint(Vector3 { X: size.X / 2.0, Y: size.Y, Z: 0.0 })?;
    visual.StartAnimation(h!("Opacity"), &fade)?;
    visual.StartAnimation(h!("Scale"), &grow)
}

/// Seen, all of it, now: whatever was bringing it or taking it away.
pub fn stay(visual: &SpriteVisual) -> Result<()> {
    let comp = visual.Compositor()?;
    let (seen, whole) = (comp.CreateScalarKeyFrameAnimation()?, comp.CreateVector3KeyFrameAnimation()?);
    for at in [0.0, 1.0] {
        seen.InsertKeyFrame(at, 1.0)?;
        whole.InsertKeyFrame(at, Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
    }
    seen.SetDuration(TimeSpan { Duration: 10_000 })?;
    whole.SetDuration(TimeSpan { Duration: 10_000 })?;
    visual.StartAnimation(h!("Opacity"), &seen)?;
    visual.StartAnimation(h!("Scale"), &whole)
}
