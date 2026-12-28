//! What flies: something that is somewhere on the screen and goes elsewhere on springs, growing or shrinking on its way, as a
//! window's live picture goes from where the window is to its place in the task view. Four springs on the visual itself, in the
//! compositor; and nothing in it is cut anew on the way: its corners are cut in its own px, and shrink with it.
use crate::coat::Shade;
use crate::glass::Swing;
use crate::thumbs::{Print, size, wall};
use crate::{Engine, Painter, Screen, Shape};
use lumbak_core::spring::Motion;
use std::cell::{Cell, RefCell};
use windows::Foundation::TimeSpan;
use windows::UI::Composition::{CompositionObject, Compositor, ContainerVisual, Visual};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::DwmUpdateThumbnailProperties;
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
use windows::core::{HSTRING, Interface, Result, h, w};
use windows_numerics::{Vector2, Vector3};

pub struct Flight {
    comp: Compositor,
    visual: ContainerVisual,
    /// How big it is by itself, px: where it is as big as this it is not scaled.
    size: (f32, f32),
    /// Its left, its top, and how much bigger it is than `size` across and down.
    moves: RefCell<[Motion; 4]>,
    to: Cell<Shape>,
    /// Of a window: the window with its pictures of it, the last on top.
    of: Option<(HWND, HWND)>,
    /// The first is as big as the window, and stays for the way back; over it, at most two of other sizes.
    prints: RefCell<Vec<Print>>,
}

impl Flight {
    /// `what` is at `at`, of the size it has there, and goes from there.
    pub fn carry(painter: &Painter, what: &impl Interface, at: Shape) -> Result<Self> {
        Self::made(painter.comp.clone(), what.cast()?, at)
    }

    /// A live picture of the window `of`, which is at `at` on `screen`, over the window itself. Fails if Windows has none.
    pub fn window(engine: &Engine, screen: &Screen, of: isize, at: Shape) -> Result<Self> {
        let (comp, windows) = (engine.comp.clone(), (screen.showing(), HWND(of as _)));
        size(windows.0, windows.1)?;
        let visual = comp.CreateContainerVisual()?;
        let mut flight = Self::made(comp, visual, at)?;
        flight.of = Some(windows);
        flight.print((at.w, at.h), at.r, 0)?;
        Ok(flight)
    }

    fn made(comp: Compositor, visual: ContainerVisual, at: Shape) -> Result<Self> {
        visual.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })?;
        let moves = RefCell::new([at.x, at.y, 1.0, 1.0].map(Motion::rest));
        Ok(Flight { comp, visual, size: (at.w.max(1.0), at.h.max(1.0)), moves, to: Cell::new(at), of: None, prints: RefCell::default() })
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.visual
    }

    /// Where it is going.
    pub fn to(&self) -> Shape {
        self.to.get()
    }

    /// Go to `to`, whatever it was doing.
    pub fn go(&self, to: Shape, swing: Swing) -> Result<()> {
        let was = self.to.replace(to);
        let ends = |s: Shape| [s.x, s.y, s.w / self.size.0, s.h / self.size.1];
        let names = [h!("Offset.X"), h!("Offset.Y"), h!("Scale.X"), h!("Scale.Y")];
        // (A model in px settles sooner than one of parts of one: of the same swing they end together.)
        for (((name, end), before), motion) in names.into_iter().zip(ends(to)).zip(ends(was)).zip(self.moves.borrow_mut().iter_mut()) {
            if end != before {
                self.visual.StartAnimation(name, &swing.spring(&self.comp, motion, end, 1.0)?)?;
            }
        }
        Ok(())
    }

    /// With that shadow under it, which comes in `ms`. It is as wide on the screen however big this is on its way: one visual, that
    /// follows by expressions and is still when this is.
    pub fn shade(&self, shade: &Shade, ms: i64) -> Result<()> {
        let (source, corner) = shade.ink()?;
        let brush = self.comp.CreateNineGridBrush()?;
        brush.SetSource(&source)?;
        brush.SetIsCenterHollow(true)?;
        brush.SetInsets(corner)?;
        let under = self.comp.CreateSpriteVisual()?;
        under.SetBrush(&brush)?;
        let follow = |what: &CompositionObject, property: &HSTRING, to: String| -> Result<()> {
            let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
            e.SetReferenceParameter(h!("v"), &self.visual)?;
            what.StartAnimation(property, &e)
        };
        let (reach, down, (w, h)) = (shade.reach, shade.down, self.size);
        follow(&under.cast()?, h!("Offset"), format!("Vector3(-{reach} / v.Scale.X, ({down} - {reach}) / v.Scale.Y, 0)"))?;
        follow(&under.cast()?, h!("Size"), format!("Vector2({w} + {0} / v.Scale.X, {h} + {0} / v.Scale.Y)", 2.0 * reach))?;
        for (sides, axis) in [([h!("LeftInsetScale"), h!("RightInsetScale")], "X"), ([h!("TopInsetScale"), h!("BottomInsetScale")], "Y")] {
            sides.into_iter().try_for_each(|side| follow(&brush.cast()?, side, format!("1 / v.Scale.{axis}")))?;
        }
        show(&self.comp, &under.cast()?, Some(0.0), 1.0, 0, ms)?;
        self.visual.Children()?.InsertAtBottom(&under)
    }

    /// With a picture of the window made for `px`, over the one it has: Windows makes a small one smooth, while a big one that
    /// our visual makes small has jagged text. Its corners are `r` round there; and it comes in `ms`.
    pub fn print(&self, px: (f32, f32), r: f32, ms: i64) -> Result<()> {
        let Some((on, of)) = self.of else { return Ok(()) };
        let (w, h) = (px.0.round().max(1.0), px.1.round().max(1.0));
        let new = Print::new(&self.comp, on, of, (w, h))?;
        new.holder.SetScale(Vector3 { X: self.size.0 / w, Y: self.size.1 / h, Z: 1.0 })?;
        if r > 0.0 {
            let r = Vector2 { X: r, Y: r };
            new.holder.SetClip(&self.comp.CreateRectangleClipWithSidesAndRadius(0.0, 0.0, w, h, r, r, r, r)?)?;
        }
        if ms > 0 {
            show(&self.comp, &new.holder.cast()?, Some(0.0), 1.0, 0, ms)?;
        }
        self.visual.Children()?.InsertAtTop(&new.holder)?;
        // The one before stays under it: the new one has nothing in it for a refresh.
        let mut prints = self.prints.borrow_mut();
        prints.push(new);
        if prints.len() > 3 {
            prints.remove(1);
        }
        Ok(())
    }

    /// It is there: only the last of its pictures is drawn.
    pub fn rest(&self) {
        let mut prints = self.prints.borrow_mut();
        if prints.len() > 2 {
            prints.remove(1);
        }
        if let [first, _] = &prints[..] {
            _ = first.holder.SetIsVisible(false);
        }
    }

    /// Back to the first one, made for the window's own size: the others go in `ms`. (Made anew for each window all at once, Windows would
    /// lose the frames of the very start of the way.)
    pub fn whole(&self, ms: i64) -> Result<()> {
        let prints = self.prints.borrow();
        let Some((first, others)) = prints.split_first() else { return Ok(()) };
        first.holder.SetIsVisible(true)?;
        others.iter().try_for_each(|print| show(&self.comp, &print.holder.cast()?, None, 0.0, 0, ms))
    }

    /// Have that opacity in `ms`, from `from` if given.
    pub fn show(&self, from: Option<f32>, opacity: f32, ms: i64) -> Result<()> {
        show(&self.comp, &self.visual.cast()?, from, opacity, 0, ms)
    }
}

pub(crate) fn show(comp: &Compositor, what: &Visual, from: Option<f32>, opacity: f32, wait: i64, ms: i64) -> Result<()> {
    let fade = comp.CreateScalarKeyFrameAnimation()?;
    if let Some(from) = from {
        fade.InsertKeyFrame(0.0, from)?;
    }
    fade.InsertKeyFrame(1.0, opacity)?;
    fade.SetDelayTime(TimeSpan { Duration: wait * 10_000 })?;
    fade.SetDuration(TimeSpan { Duration: ms.max(1) * 10_000 })?;
    what.StartAnimation(h!("Opacity"), &fade)
}

impl Drop for Flight {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}

/// A live picture of the desktop, as it is on that monitor: the wallpaper with its icons. It leaves when dropped.
pub struct Wall(Print);

impl Wall {
    /// Fails where there is no desktop to picture, or Windows makes no pictures.
    pub fn new(engine: &Engine, screen: &Screen) -> Result<Self> {
        unsafe {
            let desktop = FindWindowW(w!("Progman"), None)?;
            let print = Print::new(&engine.comp, screen.showing(), desktop, screen.size())?;
            DwmUpdateThumbnailProperties(print.id, &wall(&screen.rect))?;
            Ok(Wall(print))
        }
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.0.holder
    }

    /// Have that opacity in `ms`, `wait` ms from now, from `from` if given.
    pub fn show(&self, from: Option<f32>, opacity: f32, wait: i64, ms: i64) -> Result<()> {
        show(&self.0.holder.Compositor()?, &self.0.holder.cast()?, from, opacity, wait, ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Surface, fill, shots};
    use windows::UI::Color;

    /// What flies is seen where it is told to be, as big as it is told; turned around halfway it comes back without a jump.
    #[test]
    fn it_goes_where_it_is_told_and_turns_around() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, Screen::unseen(&engine, 400, 300, 1.0)?);
        let (home, away) = (Shape { x: 10.0, y: 20.0, w: 200.0, h: 100.0, r: 0.0 }, Shape { x: 300.0, y: 200.0, w: 80.0, h: 40.0, r: 0.0 });
        let box_ = Surface::new(&painter, 200, 100)?;
        box_.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, w: 200.0, h: 100.0, r: 0.0 }, Color { A: 255, R: 255, G: 255, B: 255 }))?;
        let flight = Flight::carry(&painter, box_.visual(), home)?;
        screen.over(flight.visual())?;
        let lit = |shot: &crate::Shot, x: i32, y: i32| shot.at(x, y)[1] > 200;
        let shot = shots(&painter, &[&screen], &[60])?.remove(0);
        assert!(lit(&shot, 12, 22) && lit(&shot, 207, 117) && !lit(&shot, 214, 60));
        flight.go(away, Swing::like((0.92, 0.055)))?;
        let shot = shots(&painter, &[&screen], &[900])?.remove(0);
        assert!(lit(&shot, 303, 203) && lit(&shot, 377, 237) && !lit(&shot, 296, 203) && !lit(&shot, 384, 220) && !lit(&shot, 60, 60), "as big as told");
        flight.go(home, Swing::like((0.92, 0.055)))?;
        _ = shots(&painter, &[&screen], &[60])?;
        flight.go(away, Swing::like((0.92, 0.055)))?;
        let shot = shots(&painter, &[&screen], &[900])?.remove(0);
        assert!(lit(&shot, 303, 203) && !lit(&shot, 60, 60));
        Ok(())
    }

    /// Its shadow is as wide on the screen whatever its size there, at each moment.
    #[test]
    fn its_shadow_is_as_wide_however_small_it_is() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, Screen::unseen(&engine, 400, 300, 1.0)?);
        let whole = Shape { x: 0.0, y: 0.0, w: 400.0, h: 300.0, r: 0.0 };
        let wall = Surface::new(&painter, 400, 300)?;
        wall.paint(|dc| fill(dc, whole, Color { A: 255, R: 255, G: 255, B: 255 }))?;
        screen.under(wall.visual())?;
        let box_ = Surface::new(&painter, 300, 200)?;
        box_.paint(|dc| fill(dc, Shape { w: 300.0, h: 200.0, ..whole }, Color { A: 255, R: 0, G: 0, B: 255 }))?;
        let holder = Surface::new(&painter, 300, 200)?;
        holder.visual().Children()?.InsertAtTop(box_.visual())?;
        let flight = Flight::carry(&painter, holder.visual(), Shape { x: 50.0, y: 50.0, w: 300.0, h: 200.0, r: 0.0 })?;
        flight.shade(&Shade::new(&painter, 12.0, 0.5, 4.0)?, 1)?;
        screen.over(flight.visual())?;
        // How dark it is so many px out of its right side, half way down.
        let around = |shot: &crate::Shot, right: i32| [2, 6, 20].map(|out| shot.at(right + out, 150)[1]);
        let big = around(&shots(&painter, &[&screen], &[200])?.remove(0), 350);
        assert!(big[0] < 200 && big[1] > big[0] && big[2] == 255, "{big:?}");
        flight.go(Shape { x: 100.0, y: 100.0, w: 150.0, h: 100.0, r: 0.0 }, Swing::like((0.92, 0.055)))?;
        let small = around(&shots(&painter, &[&screen], &[900])?.remove(0), 250);
        assert!(big.iter().zip(small).all(|(a, b)| a.abs_diff(b) < 14), "{big:?} and {small:?}");
        Ok(())
    }

    /// A window that has never been shown has no picture: whoever asks shows its icon.
    #[test]
    fn a_window_with_no_picture_says_so() -> Result<()> {
        let engine = Engine::new()?;
        let screen = Screen::unseen(&engine, 400, 300, 1.0)?;
        assert!(Flight::window(&engine, &screen, 1, Shape { x: 0.0, y: 0.0, w: 10.0, h: 10.0, r: 0.0 }).is_err());
        Ok(())
    }
}
