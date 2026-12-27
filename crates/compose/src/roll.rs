//! A list longer than its place: a window that cuts what is out of it, and the strips that roll behind it.
//! Windows moves a strip; nothing is painted for it.
use crate::Painter;
use std::cell::Cell;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use crate::rise::slowly;
use windows::UI::Composition::{Compositor, InsetClip, SpriteVisual, Visual};
use windows::core::{HSTRING, Interface, Param, Result, h};
use windows_numerics::{Vector2, Vector3};

/// The place: what is held in it shows only within its size.
pub struct View {
    comp: Compositor,
    visual: SpriteVisual,
    clip: InsetClip,
    size: Vector2,
}

impl View {
    /// Of `w` x `h` px. It goes under a visual ([`View::visual`]) and is put somewhere in it.
    pub fn new(painter: &Painter, w: f32, h: f32) -> Result<Self> {
        let (comp, size) = (painter.comp.clone(), Vector2 { X: w, Y: h });
        let visual = comp.CreateSpriteVisual()?;
        visual.SetSize(size)?;
        let clip = comp.CreateInsetClip()?;
        visual.SetClip(&clip)?;
        Ok(View { comp, visual, clip, size })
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
        self.visual.Children()?.InsertAtTop(&visual)?;
        Ok(Roll { visual, to: Cell::new(0.0), aside: false })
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

    /// Have `down` px of it over the view's top at once: a strip that comes in the place of another, or another thing
    /// on the same one.
    pub fn put(&self, down: f32) -> Result<()> {
        self.to.set(down);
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
        let spring = self.visual.Compositor()?.CreateSpringScalarAnimation()?;
        spring.SetFinalValue(&PropertyValue::CreateSingle(-down)?.cast::<IReference<f32>>()?)?;
        spring.SetDampingRatio(1.0)?;
        spring.SetPeriod(TimeSpan { Duration: 450_000 })?;
        self.visual.StartAnimation(self.way(), &spring)
    }

    fn way(&self) -> &'static HSTRING {
        if self.aside { h!("Offset.X") } else { h!("Offset.Y") }
    }

    /// The same in `ms`, slowing down all the way, as what is [cut](View::cut) does.
    pub fn glide(&self, down: f32, ms: i64) -> Result<()> {
        self.to.set(down);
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
