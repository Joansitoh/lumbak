//! The compositor: the windows of each monitor and an app's own, glass, surfaces, text, icons, animations.
//! Knows nothing about taskbars.
//!
//! Nothing here runs per frame. A [`Glass`] is told where to be and Windows' compositor takes it
//! there, on its own thread, at the screen's refresh rate.
mod beat;
mod behind;
mod bend;
mod chart;
mod cloth;
mod cloud;
mod coat;
mod deck;
mod effect;
mod flag;
mod flight;
mod glass;
mod ground;
mod halo;
mod lens;
mod lit;
mod mini;
mod mote;
mod paint;
mod plate;
mod pointer;
mod puppet;
mod rail;
mod rise;
mod roll;
mod sash;
mod screen;
mod shot;
mod slide;
mod swell;
mod stand;
mod thumbs;
mod tint;
mod under;
mod unpack;
mod veil;
mod stem;
mod water;
mod waves;
mod window;
mod words;
#[cfg(test)]
mod pace;

pub use chart::{Level, Reveal, Ring, arc, hand, line};
pub use cloud::Cloud;
pub use coat::{ACROSS, Coat, DOWN, Glow, Page, Ramp, Shade, Sheet, Stamp};
pub use deck::{Deck, Leaf, Pose};
pub use flag::{FLAG, flag};
pub use flight::{Flight, Wall};
pub use ground::Ground;
pub(crate) use glass::sprung;
pub use glass::{Glass, Look, PACKS, Shape, Swing};
pub use halo::Halo;
pub use lit::Lit;
pub use mini::Mini;
pub use mote::{Berth, Mote};
pub use paint::{Context, Digits, PAINTS, Painter, Surface, Text, arrive, arrive_still, ball, cover, dashed, fill, fill_but, leave, leave_in, logo, mark, drawing, marked, picture, rgb, ring, shaded, stay, washed};
pub use plate::Plate;
pub use pointer::{Pointer, scale_at};
pub use puppet::{Foothold, HEAD, Puppet};
pub use rail::Rail;
pub use rise::{Rise, rise};
pub use roll::{Roll, View};
pub use sash::Sash;
pub use screen::Screen;
#[doc(hidden)]
pub use shot::{Shot, shot, shot_of, shots};
pub use slide::Slide;
pub use swell::{BIG, HOP, Swell};
pub use stand::{Piece, Pin, Stand};
pub use thumbs::Thumb;
pub use tint::{Accent, Tint};
pub use under::Under;
pub use unpack::unpack;
pub use veil::Veil;
pub use stem::Stem;
pub use water::Water;
pub use waves::{Sound, Waves};
#[cfg(debug_assertions)]
pub use window::STILL;
pub use window::{Window, idles, light, move_lightly, moves};
pub use words::Words;

pub use windows::core::Result;

use windows::System::DispatcherQueueController;
use windows::UI::Composition::Compositor;
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT, DispatcherQueueOptions};

/// The compositor of the thread that draws, and the queue it works from (which must live as long
/// as the thread). Make it once, on the main thread, before anything else here.
pub struct Engine {
    _queue: DispatcherQueueController,
    comp: Compositor,
    /// What our own glass is of: see `cloth.rs`.
    cloth: std::rc::Rc<cloth::Cloth>,
}

impl Engine {
    pub fn new() -> Result<Self> {
        let o = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let queue = unsafe { CreateDispatcherQueueController(o)? };
        // The one live pictures need; without it, the usual one and no pictures.
        let comp = thumbs::compositor().or_else(|_| Compositor::new())?;
        Ok(Engine { _queue: queue, cloth: cloth::Cloth::new(&comp)?.into(), comp })
    }
}

/// A clip of `w` by `h` px with corners of `r`. Windows 11 has one for just that; Windows 10 hasn't, and says so with an
/// error: there it is one with a geometry (#26).
pub(crate) fn round(comp: &Compositor, w: f32, h: f32, r: f32) -> windows::core::Result<windows::UI::Composition::CompositionClip> {
    let corner = windows_numerics::Vector2 { X: r, Y: r };
    match comp.CreateRectangleClipWithSidesAndRadius(0.0, 0.0, w, h, corner, corner, corner, corner) {
        Ok(clip) => windows::core::Interface::cast(&clip),
        Err(_) => cut(comp, w, h, r),
    }
}

/// The same with a geometry.
fn cut(comp: &Compositor, w: f32, h: f32, r: f32) -> windows::core::Result<windows::UI::Composition::CompositionClip> {
    let outline = comp.CreateRoundedRectangleGeometry()?;
    outline.SetSize(windows_numerics::Vector2 { X: w, Y: h })?;
    outline.SetCornerRadius(windows_numerics::Vector2 { X: r, Y: r })?;
    windows::core::Interface::cast(&comp.CreateGeometricClipWithGeometry(&outline)?)
}

/// Have that number of `props` be `v` now, whatever was moving it. Not by stopping what moves it: a spring stopped
/// in the frame it began in leaves the number where the spring began, and the value set after it is lost (several
/// moves of the pointer come in one frame). What takes the spring's place is another animation, with one value.
pub(crate) fn rest(comp: &windows::UI::Composition::Compositor, props: &windows::UI::Composition::CompositionPropertySet, name: &windows::core::HSTRING, v: f32) -> windows::core::Result<()> {
    props.InsertScalar(name, v)?;
    let still = comp.CreateScalarKeyFrameAnimation()?;
    still.InsertKeyFrame(0.0, v)?;
    still.InsertKeyFrame(1.0, v)?;
    still.SetDuration(windows::Foundation::TimeSpan { Duration: 10_000 })?;
    props.StartAnimation(name, &still)
}

/// A box is done with: it leaves what holds it, and what is in it leaves it. (Windows closes a visual once nobody has it, **and all
/// that is still in it, though somebody has that**: the next thing asked of one of those would be an error for good.)
pub(crate) fn let_go(visual: &impl windows::core::Interface) {
    let Ok(visual) = visual.cast::<windows::UI::Composition::ContainerVisual>() else { return };
    if let Ok(p) = visual.Parent() {
        _ = p.Children().and_then(|all| all.Remove(&visual));
    }
    empty(&visual);
}

/// What is in it leaves it, to go on by itself if somebody has it.
pub(crate) fn empty(visual: &windows::UI::Composition::ContainerVisual) {
    _ = visual.Children().and_then(|all| all.RemoveAll());
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::UI::Color;
    use windows::core::Result;

    /// Windows 10's rounded clip cuts as Windows 11's own.
    #[test]
    fn both_rounded_clips_cut_the_corners() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        for clip in [round, cut] {
            let (screen, box_) = (Screen::unseen(&engine, 100, 100, 1.0)?, Surface::new(&painter, 100, 100)?);
            box_.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, w: 100.0, h: 100.0, r: 0.0 }, Color { A: 255, R: 255, G: 255, B: 255 }))?;
            let holder = engine.comp.CreateContainerVisual()?;
            holder.SetSize(windows_numerics::Vector2 { X: 100.0, Y: 100.0 })?;
            holder.SetClip(&clip(&engine.comp, 80.0, 60.0, 20.0)?)?;
            holder.Children()?.InsertAtTop(box_.visual())?;
            screen.over(&holder)?;
            let shot = shots(&painter, &[&screen], &[60])?.remove(0);
            let lit = |x, y| shot.at(x, y)[1] > 200;
            assert!(lit(40, 30) && lit(78, 30) && lit(40, 58), "all of it but its corners");
            assert!(!lit(1, 1) && !lit(78, 58) && !lit(90, 30), "its corners and what is past it");
        }
        Ok(())
    }

    /// What somebody still has when the box it is in goes can be moved, lit and put in another, whatever box it was. (It was the bar
    /// going away and coming back: one error is enough for all of it to be made again.)
    #[test]
    fn what_was_in_a_box_that_is_gone_is_still_good() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, Screen::unseen(&engine, 200, 200, 1.0)?);
        let (at, tint) = (Shape { x: 0.0, y: 0.0, w: 40.0, h: 40.0, r: 4.0 }, Color { A: 255, R: 9, G: 9, B: 9 });
        let plate = || Plate::new(&painter, at, tint);
        let good = |what: &str, plate: Plate| {
            let used = plate.go(Shape { x: 5.0, ..at }).and_then(|()| plate.fade(1.0)).and_then(|()| screen.under(plate.visual()));
            assert!(used.is_ok(), "{what}: {used:?}");
        };
        let held = plate()?;
        let glass = Glass::new(&engine, &screen, at, tint)?;
        glass.hold(held.visual())?;
        drop(glass);
        good("a glass", held);

        let held = plate()?;
        let surface = Surface::new(&painter, 40, 40)?;
        surface.visual().Children()?.InsertAtTop(held.visual())?;
        drop(surface);
        good("a surface", held);

        let (held, box_) = (plate()?, plate()?);
        box_.visual().Children()?.InsertAtTop(held.visual())?;
        drop(box_);
        good("a plate", held);

        let held = plate()?;
        let stand = Stand::new(&painter, 40.0)?;
        stand.visual().Children()?.InsertAtTop(held.visual())?;
        let glass = Glass::new(&engine, &screen, at, tint)?;
        stand.on(&glass)?;
        drop(glass);
        assert!(stand.on(&Glass::new(&engine, &screen, at, tint)?).is_ok(), "a stand in a glass that is gone");
        drop(stand);
        good("a stand", held);

        let held = plate()?;
        let other = Screen::unseen(&engine, 200, 200, 1.0)?;
        other.under(held.visual())?;
        drop(other);
        good("a screen", held);
        Ok(())
    }
}
