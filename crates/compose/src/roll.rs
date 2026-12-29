//! A list longer than its place: a window that cuts what is out of it, and the strips that roll behind it.
//! Windows moves a strip; nothing is painted for it.
use crate::glass::{Swing, move_all};
use crate::{Painter, Shape, Surface, effect, fill};
use lumbak_core::spring::Motion;
use std::cell::{Cell, RefCell};
use std::time::Instant;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use crate::rise::slowly;
use windows::UI::Color;
use windows::UI::Composition::{CompositionGraphicsDevice, CompositionPropertySet, CompositionStretch, CompositionSurfaceBrush, Compositor, InsetClip, LayerVisual, SpriteVisual, Visual};
use windows::core::{HSTRING, Interface, Param, Result, h};
use windows_numerics::{Vector2, Vector3};

/// The place: what is held in it shows only within its size.
pub struct View {
    comp: Compositor,
    visual: SpriteVisual,
    clip: InsetClip,
    size: Vector2,
    surfaces: CompositionGraphicsDevice,
    fade: RefCell<Option<Fade>>,
}

/// What a view has once something in it goes on past one of its ends: all of it in a layer, seen as far as two masks let it.
struct Fade {
    layer: LayerVisual,
    /// "m": how far its strip can roll. "s": how much of it shows.
    props: CompositionPropertySet,
    told: Cell<(f32, f32)>,
    /// Where each mask is laid, and the strip that they follow.
    inks: [(CompositionSurfaceBrush, String); 2],
    of: SpriteVisual,
    _mask: Surface,
}

impl Fade {
    fn follow(&mut self, view: &View, roll: &Roll) -> Result<()> {
        self.of = roll.visual.clone();
        for (ink, at) in &self.inks {
            let e = view.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(at))?;
            e.SetReferenceParameter(h!("r"), &self.of)?;
            e.SetReferenceParameter(h!("c"), &view.clip)?;
            e.SetReferenceParameter(h!("p"), &self.props)?;
            ink.StartAnimation(h!("Offset"), &e)?;
        }
        Ok(())
    }
}

impl View {
    /// Of `w` x `h` px. It goes under a visual ([`View::visual`]) and is put somewhere in it.
    pub fn new(painter: &Painter, w: f32, h: f32) -> Result<Self> {
        let (comp, size) = (painter.comp.clone(), Vector2 { X: w, Y: h });
        let visual = comp.CreateSpriteVisual()?;
        visual.SetSize(size)?;
        let clip = comp.CreateInsetClip()?;
        visual.SetClip(&clip)?;
        Ok(View { comp, visual, clip, size, surfaces: painter.surfaces.clone(), fade: RefCell::new(None) })
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.visual.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })
    }

    /// Show it without its last `foot` px, going there in `ms` (0: at once): something else takes that room, or gives
    /// it back. [`Roll::glide`] goes along with it.
    pub fn cut(&self, foot: f32, ms: i64) -> Result<()> {
        if ms == 0 {
            return self.clip.SetBottomInset(foot);
        }
        self.clip.StartAnimation(h!("BottomInset"), &slowly(&self.comp, foot, ms)?)
    }

    /// A new strip, over the others and at its top. [`leave`](crate::leave) and [`arrive`](crate::arrive)
    /// change one for another.
    pub fn roll(&self) -> Result<Roll> {
        let visual = self.comp.CreateSpriteVisual()?;
        visual.SetSize(self.size)?;
        match &*self.fade.borrow() {
            Some(fade) => fade.layer.Children()?.InsertAtTop(&visual)?,
            None => self.visual.Children()?.InsertAtTop(&visual)?,
        }
        Ok(Roll { visual, to: Cell::new(0.0), way_to: Cell::new(Motion::rest(0.0)), aside: false })
    }

    /// `roll`, the strip that is there now, is `long` px and `shown` of them show: past an end where there is more of it, it fades in the last
    /// `soft` px. How much is how far it has rolled, up to all of it, so the fade comes and goes with the strip and nothing of ours
    /// runs for it. It costs nothing until something is longer than its place. (One that is shorter and stands at the foot is rolled to less than
    /// nothing, and doesn't fade either.)
    pub fn fades(&self, roll: &Roll, long: f32, shown: f32, soft: f32) -> Result<()> {
        let most = long - shown;
        if most <= 0.0 && self.fade.borrow().is_none() {
            return Ok(());
        }
        let mut fade = self.fade.borrow_mut();
        let fade = match &mut *fade {
            Some(fade) => fade,
            none => none.insert(self.faded(roll, soft)?),
        };
        if fade.of != roll.visual {
            fade.follow(self, roll)?;
        }
        if fade.told.replace((most, shown)) != (most, shown) {
            fade.props.StartAnimation(h!("m"), &slowly(&self.comp, most, 160)?)?;
        }
        Ok(())
    }

    fn faded(&self, roll: &Roll, soft: f32) -> Result<Fade> {
        /// The mask is painted this wide, and stretched to be wider than anything.
        const WIDE: (f32, f32) = (8.0, 1000.0);
        let (layer, props) = (self.comp.CreateLayerVisual()?, self.comp.CreatePropertySet()?);
        props.InsertScalar(h!("m"), 0.0)?;
        // Clear to solid, solid for all the view, and to clear again.
        let solid = self.size.Y.ceil();
        let all = solid + 2.0 * soft;
        let mask = Surface::of(&self.comp, &self.surfaces, WIDE.0 as u32, all as u32)?;
        mask.paint(|dc| {
            let row = |y: f32, h: f32, a: f32| fill(dc, Shape { x: 0.0, y, w: WIDE.0, h, r: 0.0 }, Color { A: (a * 255.0).round() as u8, R: 255, G: 255, B: 255 });
            row(soft, solid, 1.0)?;
            (0..soft as u32).try_for_each(|i| {
                let t = (i as f32 + 0.5) / soft;
                let a = t * t * (3.0 - 2.0 * t); // no corner where it starts nor where it ends
                row(i as f32, 1.0, a)?;
                row(all - 1.0 - i as f32, 1.0, a)
            })
        })?;
        let masked = effect::any_masked(&self.comp)?;
        // (Each is solid over all the view where the other is at work.)
        let head = format!("Clamp(-r.Offset.Y, 0, {soft}) - {soft}");
        let foot = format!("{} - c.BottomInset + {soft} - Clamp(p.m + r.Offset.Y, 0, {soft}) - {all}", self.size.Y);
        let ink = |name: &HSTRING, at: String| -> Result<(CompositionSurfaceBrush, String)> {
            let ink = self.comp.CreateSurfaceBrushWithSurface(&mask.surface)?;
            ink.SetStretch(CompositionStretch::None)?;
            ink.SetHorizontalAlignmentRatio(0.0)?;
            ink.SetVerticalAlignmentRatio(0.0)?;
            ink.SetScale(Vector2 { X: WIDE.1, Y: 1.0 })?;
            masked.SetSourceParameter(name, &ink)?;
            Ok((ink, format!("Vector2({}, {at})", -WIDE.0 * WIDE.1 / 2.0)))
        };
        let inks = [ink(h!("left"), head)?, ink(h!("right"), foot)?];
        layer.SetSize(self.size)?;
        layer.SetEffect(&masked)?;
        let held = self.visual.Children()?;
        move_all(&held, &layer.Children()?)?;
        held.InsertAtTop(&layer)?;
        let mut fade = Fade { layer, props, told: Cell::new((0.0, 0.0)), inks, of: roll.visual.clone(), _mask: mask };
        fade.follow(self, roll)?;
        Ok(fade)
    }

    /// One that rolls sideways: all that is said of how far down it is, is how far to the right.
    pub fn roll_aside(&self) -> Result<Roll> {
        let mut roll = self.roll()?;
        roll.aside = true;
        Ok(roll)
    }
}

impl Drop for View {
    fn drop(&mut self) {
        remove(&self.visual);
    }
}

/// A strip in a [`View`]. It leaves when dropped.
pub struct Roll {
    visual: SpriteVisual,
    to: Cell<f32>,
    /// The model of the spring that takes it there.
    way_to: Cell<Motion>,
    aside: bool,
}

impl Roll {
    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    /// Puts `content` on it, over what it holds; its offset counts from the strip's top left corner.
    pub fn hold(&self, content: impl Param<Visual>) -> Result<()> {
        self.visual.Children()?.InsertAtTop(content)
    }

    /// How far down it is, or is going: the px of it over the view's top.
    pub fn to(&self) -> f32 {
        self.to.get()
    }

    /// How far down it is by now, on its way or not. (Not while it [glides](Roll::glide).)
    pub fn now(&self) -> f32 {
        self.way_to.get().value(Instant::now())
    }

    /// Have `down` px of it over the view's top at once: a strip that comes in the place of another, or another thing
    /// on the same one.
    pub fn put(&self, down: f32) -> Result<()> {
        self.to.set(down);
        self.way_to.set(Motion::rest(down));
        let (x, y) = if self.aside { (-down, 0.0) } else { (0.0, -down) };
        self.visual.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
        // (And over the spring that was taking it elsewhere, as `crate::rest` does.)
        let still = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
        still.InsertKeyFrame(0.0, -down)?;
        still.InsertKeyFrame(1.0, -down)?;
        still.SetDuration(TimeSpan { Duration: 10_000 })?;
        self.visual.StartAnimation(self.way(), &still)
    }

    /// Roll to have `down` px of it over the view's top, on a spring that doesn't swing past.
    pub fn go(&self, down: f32) -> Result<()> {
        if self.to.replace(down) == down {
            return Ok(());
        }
        let mut motion = self.way_to.get();
        motion.go(Instant::now(), down, 1.0, 0.045);
        self.way_to.set(motion);
        let spring = self.visual.Compositor()?.CreateSpringScalarAnimation()?;
        spring.SetFinalValue(&PropertyValue::CreateSingle(-down)?.cast::<IReference<f32>>()?)?;
        spring.SetDampingRatio(1.0)?;
        spring.SetPeriod(TimeSpan { Duration: 450_000 })?;
        self.visual.StartAnimation(self.way(), &spring)
    }

    /// The same as `swing` says: that of what moves on it at once.
    pub fn go_as(&self, down: f32, swing: Swing) -> Result<()> {
        self.to.set(down);
        let mut motion = self.way_to.get();
        let spring = swing.spring(&self.visual.Compositor()?, &mut motion, down, -1.0)?;
        self.way_to.set(motion);
        self.visual.StartAnimation(self.way(), &spring)
    }

    fn way(&self) -> &'static HSTRING {
        if self.aside { h!("Offset.X") } else { h!("Offset.Y") }
    }

    /// The same in `ms`, slowing down all the way, as what is [cut](View::cut) does.
    pub fn glide(&self, down: f32, ms: i64) -> Result<()> {
        self.to.set(down);
        self.way_to.set(Motion::rest(down));
        self.visual.StartAnimation(self.way(), &slowly(&self.visual.Compositor()?, -down, ms)?)
    }
}

impl Drop for Roll {
    fn drop(&mut self) {
        remove(&self.visual);
    }
}

fn remove(visual: &SpriteVisual) {
    if let Ok(p) = visual.Parent() {
        _ = p.Children().and_then(|c| c.Remove(visual));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Plate, Shape, Surface, arrive, leave};

    /// A white strip twice as long as its view: solid at its top, soft at the foot; half way, soft at both; at its end, only at
    /// the top; and with nothing more to show, at neither.
    #[test]
    fn what_goes_on_past_an_end_fades_there() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let root = painter.comp.CreateContainerVisual()?;
        root.SetSize(Vector2 { X: 60.0, Y: 200.0 })?;
        let view = View::new(&painter, 60.0, 200.0)?;
        root.Children()?.InsertAtTop(view.visual())?;
        let roll = view.roll()?;
        let white = Plate::new(&painter, Shape { x: 0.0, y: 0.0, w: 60.0, h: 300.0, r: 0.0 }, Color { A: 255, R: 255, G: 255, B: 255 })?;
        roll.hold(white.visual())?;
        view.cut(50.0, 0)?;
        for (down, long, (top, foot)) in [(0.0, 300.0, (true, false)), (70.0, 300.0, (false, false)), (150.0, 300.0, (false, true)), (0.0, 150.0, (true, true))] {
            view.fades(&roll, long, 150.0, 20.0)?;
            roll.put(down)?;
            let shot = crate::shot::seen(&root, 60, 200, 400)?;
            let a = |y: i32| shot.at(30, y)[3];
            assert_eq!((a(1) > 250, a(148) > 250), (top, foot), "{down} of {long}: {} {}", a(1), a(148));
            assert!(a(75) > 250 && a(24) > 250 && a(125) > 250 && a(152) == 0, "{down} of {long}");
        }
        // Another strip in its place: it goes by that one.
        let next = view.roll()?;
        let white = Plate::new(&painter, Shape { x: 0.0, y: 0.0, w: 60.0, h: 300.0, r: 0.0 }, Color { A: 255, R: 255, G: 255, B: 255 })?;
        next.hold(white.visual())?;
        roll.put(150.0)?;
        view.fades(&next, 300.0, 150.0, 20.0)?;
        drop(roll);
        let shot = crate::shot::seen(&root, 60, 200, 400)?;
        assert!(shot.at(30, 1)[3] > 250 && shot.at(30, 148)[3] < 60);
        Ok(())
    }

    /// Nothing here is on any screen: only that Windows takes all that is asked of it.
    #[test]
    fn windows_takes_the_view_the_strip_and_the_caret() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let view = View::new(&painter, 300.0, 200.0)?;
        view.place(10.0, -210.0)?;
        let (old, new) = (view.roll()?, view.roll()?);
        let caret = Plate::new(&painter, Shape { x: 0.0, y: 0.0, w: 2.0, h: 20.0, r: 1.0 }, windows::UI::Color::default())?;
        caret.blink()?;
        new.hold(caret.visual())?;
        let row = Surface::new(&painter, 300, 44)?;
        new.hold(row.visual())?;
        row.enter(0.0, 8.0)?;
        row.slide(0.0, 44.0)?;
        leave(old.visual())?;
        arrive(new.visual())?;
        new.go(132.0)?;
        view.cut(20.0, 0)?;
        view.cut(80.0, 160)?;
        old.glide(-60.0, 160)?;
        assert!(new.to() == 132.0 && view.visual().Children()?.Count()? == 2);
        drop(old);
        assert_eq!(view.visual().Children()?.Count()?, 1);
        Ok(())
    }
}
