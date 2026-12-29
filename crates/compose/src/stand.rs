//! A stand: what a glass holds in pieces. Each piece is painted by itself and has its place counted
//! up from the glass's foot: while the glass grows or shrinks over them, a piece whose place is the
//! same stays where it is on the screen, and one that moves by as much as the glass's top, on the same
//! swing, rides with it exactly.
//!
//! In a glass that hangs from the top edge (or is beside a bar at a side) the foot is what moves, so it isn't followed:
//! the pieces count from where it will be, which the stand is [told](Stand::tall).
use crate::glass::{Glass, Swing};
use crate::{Painter, Surface};
use lumbak_core::edge::Edge;
use lumbak_core::spring::Motion;
use std::cell::{Cell, RefCell};
use std::time::Instant;
use windows::UI::Composition::{CompositionGraphicsDevice, CompositionPropertySet, Compositor, SpriteVisual};
use windows::core::{HSTRING, Result, h};
use windows_numerics::{Vector2, Vector3};

pub struct Stand {
    comp: Compositor,
    surfaces: CompositionGraphicsDevice,
    /// A line as wide as the pieces, on the glass's foot. It shows nothing itself: they stand on it.
    foot: SpriteVisual,
    /// In a glass that hangs: how far under its top the foot is, "h", and the model of the spring that moves it. And how wide it
    /// stands, "w", with its own.
    high: CompositionPropertySet,
    tall: RefCell<(f32, Motion)>,
    wide: RefCell<(f32, Motion)>,
    hangs: Cell<bool>,
}

impl Stand {
    /// For pieces `wide` px wide in all. Out of sight until it is told to [`arrive`](crate::arrive).
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        let foot = painter.comp.CreateSpriteVisual()?;
        foot.SetSize(Vector2 { X: wide, Y: 0.0 })?;
        foot.SetOpacity(0.0)?;
        let high = painter.comp.CreatePropertySet()?;
        high.InsertScalar(h!("h"), 0.0)?;
        high.InsertScalar(h!("w"), wide)?;
        let (tall, wide) = (RefCell::new((0.0, Motion::rest(0.0))), RefCell::new((wide, Motion::rest(wide))));
        Ok(Stand { comp: painter.comp.clone(), surfaces: painter.surfaces.clone(), foot, high, tall, wide, hangs: Cell::new(false) })
    }

    /// For one that stands in no glass: its left and its foot, within what holds it.
    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.foot.SetOffset(Vector3 { X: x.round(), Y: y.round(), Z: 0.0 })
    }

    /// Stand in that glass, in the middle of it whatever its width; and no more in the one it was in, if in any.
    pub fn on(&self, glass: &Glass) -> Result<()> {
        // (That one may be gone by now, and then so has what tied them.)
        if let Ok(last) = self.foot.Parent().and_then(|p| p.Children()) {
            _ = last.Remove(&self.foot);
        }
        // (Not in whole px, as `Glass::rest` is: the glass's top moves in parts of a px, and rounding
        // only one of the two would shake what should stay still. Where they come to rest is whole.)
        let hangs = glass.edge != Edge::Bottom;
        self.hangs.set(hangs);
        let to = if hangs { h!("Vector3((p.w - t.w) / 2, t.h, 0)") } else { h!("Vector3((p.w - t.w) / 2, p.h, 0)") };
        let e = self.comp.CreateExpressionAnimationWithExpression(to)?;
        e.SetReferenceParameter(h!("p"), glass.props())?;
        e.SetReferenceParameter(h!("t"), &self.high)?;
        self.foot.StartAnimation(h!("Offset"), &e)?;
        glass.hold(&self.foot)
    }

    /// How high the glass is, or will be: at once, or as `swing` says (the glass's own). It only counts in one that
    /// hangs, where a piece told to go as far up on the same swing stays where it is.
    pub fn tall(&self, high: f32, swing: Option<Swing>) -> Result<()> {
        let (to, motion) = &mut *self.tall.borrow_mut();
        if *to == high {
            return Ok(());
        }
        *to = high;
        if let Some(swing) = swing.filter(|_| self.hangs.get()) {
            // (Said too, under the spring, as in `Piece::go`.)
            self.high.InsertScalar(h!("h"), high)?;
            return self.high.StartAnimation(h!("h"), &swing.spring(&self.comp, motion, high, 1.0)?);
        }
        *motion = Motion::rest(high);
        crate::rest(&self.comp, &self.high, h!("h"), high)
    }

    /// For pieces that wide in all from now on, as the glass is: on its own swing, or at once with its side in the hand. Its left end
    /// stays at the glass's, and the pieces, which count from there, with it.
    pub fn widen(&self, to: f32, swing: Option<Swing>) -> Result<()> {
        let (wide, motion) = &mut *self.wide.borrow_mut();
        if *wide == to && !motion.moving(Instant::now()) {
            return Ok(());
        }
        *wide = to;
        if let Some(swing) = swing {
            self.high.InsertScalar(h!("w"), to)?;
            return self.high.StartAnimation(h!("w"), &swing.spring(&self.comp, motion, to, 1.0)?);
        }
        *motion = Motion::rest(to);
        crate::rest(&self.comp, &self.high, h!("w"), to)
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.foot
    }

    /// A new piece of `w` x `h` px, over the others. Paint it and [`put`](Piece::put) it somewhere.
    pub fn piece(&self, w: u32, h: u32) -> Result<Piece> {
        self.hung(&self.foot, w, h)
    }

    /// The same in another piece: its place counts from that one's top left corner, and up from it.
    pub fn within(&self, holder: &Piece, w: u32, h: u32) -> Result<Piece> {
        self.hung(holder.surface.visual(), w, h)
    }

    fn hung(&self, from: &SpriteVisual, w: u32, h: u32) -> Result<Piece> {
        let surface = Surface::of(&self.comp, &self.surfaces, w, h)?;
        from.Children()?.InsertAtTop(surface.visual())?;
        Ok(Piece { surface, x: RefCell::new((0.0, Motion::rest(0.0))), up: RefCell::new((0.0, Motion::rest(0.0))), times: RefCell::new(Motion::rest(1.0)) })
    }

    /// That piece is there now, as with [`Piece::hold`]. `rides`: the foot may be on its way, in a glass whose top stays, and the piece
    /// goes with it, so that it is under the pointer all the while.
    pub fn hold(&self, piece: &Piece, x: f32, up: f32, rides: bool) -> Result<()> {
        piece.hold(x, up)?;
        let (tall, motion) = *self.tall.borrow();
        if !rides || !motion.moving(Instant::now()) {
            return Ok(());
        }
        let (to, own) = &mut *piece.up.borrow_mut();
        (*to, *own) = (up, motion);
        own.shift(up - tall);
        let visual = piece.surface.visual();
        visual.StartAnimation(h!("Offset.Y"), &Swing::like(motion.feel()).spring(&self.comp, own, up, -1.0)?)
    }
}

impl Drop for Stand {
    fn drop(&mut self) {
        if let Ok(p) = self.foot.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.foot));
        }
    }
}

/// One piece on a [`Stand`]. It leaves when dropped.
pub struct Piece {
    pub surface: Surface,
    /// Where it is going (from the stand's left, and its top, up from the foot), and the models of the springs that take it
    /// there.
    x: RefCell<(f32, Motion)>,
    up: RefCell<(f32, Motion)>,
    /// And of the one that takes it to its own size.
    times: RefCell<Motion>,
}

impl Piece {
    /// Be there now: `x` from the stand's left, its top `up` px over the foot.
    pub fn put(&self, x: f32, up: f32) -> Result<()> {
        *self.x.borrow_mut() = (x, Motion::rest(x));
        *self.up.borrow_mut() = (up, Motion::rest(up));
        self.surface.visual().SetOffset(Vector3 { X: x, Y: -up, Z: 0.0 })
    }

    /// From `from` times its size to `to` times, about its top left corner, as `swing` says: with [`Piece::go`], all of it goes
    /// from one place to another of another size.
    pub fn size(&self, from: f32, to: f32, swing: Swing) -> Result<()> {
        let visual = self.surface.visual();
        visual.SetCenterPoint(Vector3::default())?;
        if from == to {
            // (A spring with no way to go leaves one of the two as it was.)
            [h!("Scale.X"), h!("Scale.Y")].iter().try_for_each(|name| visual.StopAnimation(name))?;
            *self.times.borrow_mut() = Motion::rest(to);
            return visual.SetScale(Vector3 { X: to, Y: to, Z: 1.0 });
        }
        for name in [h!("Scale.X"), h!("Scale.Y")] {
            let mut times = Motion::rest(from);
            visual.StartAnimation(name, &swing.spring(&visual.Compositor()?, &mut times, to, 1.0)?)?;
            *self.times.borrow_mut() = times;
        }
        Ok(())
    }

    /// Be where `old` is, wherever that is on its way, and as big: `times` this one's own size when that one is at its own. It comes to its
    /// own as `swing` says, and [`Piece::go`] takes it from there to its place.
    pub fn takes(&self, old: &Piece, times: f32, swing: Swing) -> Result<()> {
        let now = Instant::now();
        // (No place is this one's yet: wherever it is told to go, it goes.)
        (*self.x.borrow_mut(), *self.up.borrow_mut()) = ((f32::NAN, old.x.borrow().1), (f32::NAN, old.up.borrow().1));
        self.size(times * old.times.borrow().value(now), 1.0, swing)
    }

    /// How big it is now, of its own size, wherever the spring has it.
    pub fn sized(&self) -> f32 {
        self.times.borrow().value(Instant::now())
    }

    /// Where it is now, wherever the springs have it: from the stand's left, and its top over the foot.
    pub fn now(&self) -> (f32, f32) {
        let now = Instant::now();
        (self.x.borrow().1.value(now), self.up.borrow().1.value(now))
    }

    /// It is on its way across.
    pub fn moves(&self) -> bool {
        self.x.borrow().1.moving(Instant::now())
    }

    /// Where it is going, or is if it is still: as [`Piece::now`].
    pub fn to(&self) -> (f32, f32) {
        (self.x.borrow().0, self.up.borrow().0)
    }

    /// What holds it is somewhere else at once, and it `by` px further up in it: on the screen it goes on as it was, still or on its way.
    pub fn shift(&self, by: f32) -> Result<()> {
        let ((x, across), (to, motion)) = (*self.x.borrow(), &mut *self.up.borrow_mut());
        *to += by;
        if !motion.moving(Instant::now()) && !across.moving(Instant::now()) {
            *motion = Motion::rest(*to);
            return self.surface.put(x, -*to);
        }
        motion.shift(by);
        let visual = self.surface.visual();
        visual.StartAnimation(h!("Offset.Y"), &Swing::like(motion.feel()).spring(&visual.Compositor()?, motion, *to, -1.0)?)
    }

    /// How far over the foot its top is, or is going to be.
    pub fn goes_up(&self) -> f32 {
        self.up.borrow().0
    }

    /// Where its top is now, on its way or not.
    pub fn is_up(&self) -> f32 {
        self.up.borrow().1.value(Instant::now())
    }

    /// How far from the stand's left it is, or is going to be.
    pub fn goes_across(&self) -> f32 {
        self.x.borrow().0
    }

    /// Be there now, whatever was taking it somewhere: for one in the hand, that follows the pointer.
    pub fn hold(&self, x: f32, up: f32) -> Result<()> {
        *self.x.borrow_mut() = (x, Motion::rest(x));
        *self.up.borrow_mut() = (up, Motion::rest(up));
        self.surface.put(x, -up)
    }

    /// One in the hand is let go of at that speed across: [`Piece::go`] is to say where to, at once.
    pub fn thrown(&self, speed: f32) -> Result<()> {
        let (x, motion) = &mut *self.x.borrow_mut();
        // (Wherever it is told to go, it goes.)
        (*motion, *x) = (Motion::thrown(*x, speed), f32::NAN);
        Ok(())
    }

    /// Go there, as `swing` says: the glass's own ([`Glass::swing`]), so that both move as one.
    pub fn go(&self, x: f32, up: f32, swing: Swing) -> Result<()> {
        let ((left, across), (to, motion)) = (&mut *self.x.borrow_mut(), &mut *self.up.borrow_mut());
        if (*left, *to) == (x, up) {
            return Ok(());
        }
        // (Most go up or down only. One still on its way across goes on from where it is.)
        let sideways = *left != x || across.moving(Instant::now());
        (*left, *to) = (x, up);
        let visual = self.surface.visual();
        // Its place is said too, under the springs: the compositor doesn't know where an animation left a
        // value, and a later `put` where it was before would be taken for no change.
        visual.SetOffset(Vector3 { X: x, Y: -up, Z: 0.0 })?;
        if sideways {
            visual.StartAnimation(h!("Offset.X"), &swing.spring(&visual.Compositor()?, across, x, 1.0)?)?;
        }
        // (Down is more in the compositor, and up is more here.)
        visual.StartAnimation(h!("Offset.Y"), &swing.spring(&visual.Compositor()?, motion, up, -1.0)?)
    }
}

/// Something at a place of its own in a glass that changes width (a picture at its left end, say),
/// counted from the glass's middle, as what [`Glass::rest`] keeps there is. Told where that is for the
/// glass's new width on the glass's own swing, it stays at its end all the way; and when the
/// glass only gives a little under a press, it stays still with the rest. (In a pill of a row that stands, up and down:
/// its top from the middle of the glass's height.)
pub struct Pin {
    comp: Compositor,
    /// How big what it holds is.
    size: (f32, f32),
    /// What stands there goes in this one, which shows nothing itself.
    holder: SpriteVisual,
    /// Its left from the middle, "x": what the spring runs on.
    place: CompositionPropertySet,
    x: RefCell<(f32, Motion)>,
}

impl Pin {
    /// For something of `size`.
    pub fn new(painter: &Painter, size: (f32, f32)) -> Result<Self> {
        Self::of(&painter.comp, size)
    }

    fn of(comp: &Compositor, size: (f32, f32)) -> Result<Self> {
        let holder = comp.CreateSpriteVisual()?;
        holder.SetSize(Vector2 { X: size.0, Y: size.1 })?;
        let place = comp.CreatePropertySet()?;
        place.InsertScalar(h!("x"), 0.0)?;
        Ok(Pin { comp: comp.clone(), size, holder, place, x: RefCell::new((0.0, Motion::rest(0.0))) })
    }

    /// Stand in that glass, its top `up` px over the glass's foot (in one that hangs, over that of the row it was made
    /// with, which is at its top). In a row that stands "over the foot" is away from the edge of the screen.
    /// [`put`](Pin::put) it somewhere.
    pub fn on(&self, glass: &Glass, up: f32) -> Result<()> {
        let from = match glass.edge {
            Edge::Bottom => format!("Floor(p.h - {up})"),
            Edge::Top | Edge::Right => (glass.row - up).floor().to_string(),
            Edge::Left => (up - self.size.0).floor().to_string(),
        };
        self.tie(glass.props(), glass.edge, &from)?;
        glass.hold(&self.holder)
    }

    /// Keep `content`, which that glass holds, as [`Glass::rest`] does, but with its middle as far from the glass's as this is.
    pub fn rests(&self, glass: &Glass, content: &SpriteVisual) -> Result<()> {
        // (The two springs that keep it still are not the same to the last bit: a quarter of a px, and none of it is rounded away.)
        let along = |long: &str, size: &str| format!("Floor((p.{long} - this.Target.Size.{size}) / 2 + o.x + 0.25)");
        let to = match glass.edge {
            Edge::Bottom => format!("Vector3({}, Floor(p.h - this.Target.Size.Y), 0)", along("w", "X")),
            Edge::Top => format!("Vector3({}, 0, 0)", along("w", "X")),
            Edge::Left | Edge::Right => format!("Vector3(0, {}, 0)", along("h", "Y")),
        };
        let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
        e.SetReferenceParameter(h!("p"), glass.props())?;
        e.SetReferenceParameter(h!("o"), &self.place)?;
        content.StartAnimation(h!("Offset"), &e)
    }

    fn tie(&self, glass: &CompositionPropertySet, edge: Edge, from: &str) -> Result<()> {
        let to = if edge.stands() { format!("Vector3({from}, p.h / 2 + o.x, 0)") } else { format!("Vector3(p.w / 2 + o.x, {from}, 0)") };
        let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
        e.SetReferenceParameter(h!("p"), glass)?;
        e.SetReferenceParameter(h!("o"), &self.place)?;
        self.holder.StartAnimation(h!("Offset"), &e)
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.holder
    }

    /// Be there now, `x` px from the glass's middle (along its row).
    pub fn put(&self, x: f32) -> Result<()> {
        *self.x.borrow_mut() = (x, Motion::rest(x));
        // (Not by stopping its spring: one told to go and then put in the same frame would stay where it began.)
        crate::rest(&self.comp, &self.place, h!("x"), x)
    }

    /// Go there as `swing` says: the glass's own ([`Glass::swing`]).
    pub fn go(&self, x: f32, swing: Swing) -> Result<()> {
        let (to, motion) = &mut *self.x.borrow_mut();
        if *to == x {
            return Ok(());
        }
        *to = x;
        self.place.StartAnimation(h!("x"), &swing.spring(&self.comp, motion, x, 1.0)?)
    }
}

impl Drop for Pin {
    fn drop(&mut self) {
        if let Ok(p) = self.holder.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.holder));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Shape};
    use std::time::Duration;

    /// One in the hand stays under a still pointer while the foot of a glass that hangs goes down.
    #[test]
    fn a_piece_held_stays_where_it_is_as_the_foot_goes() -> Result<()> {
        let engine = Engine::new()?;
        let stand = Stand::new(&Painter::new(&engine)?, 360.0)?;
        stand.hangs.set(true);
        stand.tall(400.0, None)?;
        let piece = stand.piece(10, 10)?;
        stand.hold(&piece, 0.0, 380.0, true)?;
        stand.tall(464.0, Some(Swing::grows()))?;
        for _ in 0..3 {
            stand.hold(&piece, 0.0, 444.0, true)?;
            for ms in [0, 20, 60, 150, 600] {
                let when = Instant::now() + Duration::from_millis(ms);
                assert!((stand.tall.borrow().1.value(when) - piece.up.borrow().1.value(when) - 20.0).abs() < 0.05, "at {ms} ms");
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        Ok(())
    }

    /// One that takes the place of another halfway goes on from there.
    #[test]
    fn a_piece_that_takes_anothers_place_goes_on_from_it() -> Result<()> {
        let engine = Engine::new()?;
        let stand = Stand::new(&Painter::new(&engine)?, 360.0)?;
        let holder = stand.piece(1, 1)?;
        let (old, new) = (stand.within(&holder, 10, 10)?, stand.within(&holder, 20, 20)?);
        old.put(0.0, 0.0)?;
        old.go(100.0, -50.0, Swing::alone())?;
        std::thread::sleep(Duration::from_millis(30));
        new.takes(&old, 0.5, Swing::alone())?;
        new.go(100.0, -50.0, Swing::alone())?;
        let now = Instant::now();
        assert!((new.x.borrow().1.value(now) - old.x.borrow().1.value(now)).abs() < 8.0 && new.x.borrow().1.value(now) > 1.0);
        assert!(new.goes_across() == 100.0 && new.times.borrow().value(now) < 0.8 && new.times.borrow().value(now + Duration::from_secs(2)) > 0.99);
        Ok(())
    }

    /// What rides with the glass's top (the panel's head) stays where it is in the glass all the way, also
    /// when the glass turns around halfway: one swing for both.
    #[test]
    fn a_piece_on_the_glass_swing_rides_with_it() -> Result<()> {
        let engine = Engine::new()?;
        let glass = |h: f32| Shape { x: 0.0, y: 1000.0 - h, w: 456.0, h, r: 28.0 };
        let (mut high, mut up, mut was) = (Motion::rest(400.0), Motion::rest(380.0), 400.0);
        for to in [508.0, 460.0, 460.0 + 48.0, 400.0] {
            let swing = Swing::between(glass(was), glass(to));
            swing.spring(&engine.comp, &mut high, to, 1.0)?;
            swing.spring(&engine.comp, &mut up, to - 20.0, -1.0)?;
            for ms in [0, 20, 60, 150, 600] {
                let when = Instant::now() + Duration::from_millis(ms);
                assert!((high.value(when) - up.value(when) - 20.0).abs() < 0.01, "to {to} at {ms} ms");
            }
            std::thread::sleep(Duration::from_millis(30)); // on its way: the next one interrupts it
            was = to;
        }
        Ok(())
    }

    /// In a glass that hangs, what is told to go as far up from the foot as the foot goes down doesn't move.
    #[test]
    fn a_piece_stays_under_the_top_of_a_glass_that_hangs() -> Result<()> {
        let engine = Engine::new()?;
        let stand = Stand::new(&Painter::new(&engine)?, 456.0)?;
        stand.hangs.set(true);
        stand.tall(400.0, None)?;
        let piece = stand.piece(10, 10)?;
        piece.put(0.0, 380.0)?;
        let glass = |h: f32| Shape { x: 0.0, y: 6.0, w: 456.0, h, r: 28.0 };
        let mut was = 400.0;
        for to in [508.0, 460.0, 400.0] {
            let swing = Swing::between(glass(was), glass(to));
            stand.tall(to, Some(swing))?;
            piece.go(0.0, to - 20.0, swing)?;
            for ms in [0, 20, 60, 150, 600] {
                let when = Instant::now() + Duration::from_millis(ms);
                assert!((stand.tall.borrow().1.value(when) - piece.up.borrow().1.value(when) - 20.0).abs() < 0.01, "to {to} at {ms} ms");
            }
            std::thread::sleep(Duration::from_millis(30));
            was = to;
        }
        Ok(())
    }

    /// The left end of what stands in a glass that is made wider is at the glass's all the way.
    #[test]
    fn a_stand_goes_on_from_the_left_of_a_glass_that_widens() -> Result<()> {
        let engine = Engine::new()?;
        let stand = Stand::new(&Painter::new(&engine)?, 740.0)?;
        let glass = |w: f32| Shape { x: 0.0, y: 0.0, w, h: 400.0, r: 28.0 };
        let (mut wide, mut was) = (Motion::rest(740.0), 740.0);
        for to in [860.0, 800.0, 440.0] {
            let swing = Swing::between(glass(was), glass(to));
            swing.spring(&engine.comp, &mut wide, to, 1.0)?;
            stand.widen(to, Some(swing))?;
            for ms in [0, 20, 60, 150, 600] {
                let when = Instant::now() + Duration::from_millis(ms);
                assert!((stand.wide.borrow().1.value(when) - wide.value(when)).abs() < 0.01, "to {to} at {ms} ms");
            }
            std::thread::sleep(Duration::from_millis(30));
            was = to;
        }
        stand.widen(500.0, None)?;
        assert_eq!(stand.wide.borrow().1.value(Instant::now()), 500.0);
        Ok(())
    }

    /// One told of another place across while it is on its way goes on from where it is, and one that only goes up stays in
    /// its column.
    #[test]
    fn a_piece_goes_across_without_a_jump() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let stand = Stand::new(&painter, 360.0)?;
        let piece = stand.piece(10, 10)?;
        piece.put(0.0, 100.0)?;
        let glass = |h: f32| Shape { x: 0.0, y: 0.0, w: 360.0, h, r: 28.0 };
        let swing = || Swing::between(glass(400.0), glass(468.0));
        piece.go(0.0, 168.0, swing())?;
        assert_eq!(piece.x.borrow().1.value(Instant::now()), 0.0);
        piece.go(249.0, 168.0, swing())?;
        std::thread::sleep(Duration::from_millis(40));
        let before = piece.x.borrow().1.value(Instant::now());
        piece.go(249.0, 100.0, swing())?;
        let after = piece.x.borrow().1;
        assert!(before > 1.0 && (after.value(Instant::now()) - before).abs() < 60.0, "{before} {after:?}");
        assert!((after.value(Instant::now() + Duration::from_secs(3)) - 249.0).abs() < 0.01);
        Ok(())
    }

    /// The left end of a glass that grows and shrinks around its middle, and a pin told of it: the same
    /// distance all the way. And the compositor takes what ties them.
    #[test]
    fn a_pin_stays_at_its_end() -> Result<()> {
        let engine = Engine::new()?;
        let props = engine.comp.CreatePropertySet()?;
        props.InsertScalar(h!("w"), 300.0)?;
        props.InsertScalar(h!("h"), 40.0)?;
        let pin = Pin::of(&engine.comp, (26.0, 26.0))?;
        pin.tie(&props, Edge::Top, "7")?;
        pin.tie(&props, Edge::Left, "7")?;
        pin.tie(&props, Edge::Bottom, "Floor(p.h - 33)")?;
        pin.put(9.0 - 150.0)?;
        let glass = |w: f32| Shape { x: 0.0, y: 0.0, w, h: 40.0, r: 20.0 };
        let (mut wide, mut was) = (Motion::rest(300.0), 300.0);
        for to in [420.0, 250.0, 333.0] {
            let swing = Swing::between(glass(was), glass(to));
            swing.spring(&engine.comp, &mut wide, to, 1.0)?;
            pin.go(9.0 - to / 2.0, swing)?;
            for ms in [0, 20, 60, 150, 600] {
                let when = Instant::now() + Duration::from_millis(ms);
                assert!((wide.value(when) / 2.0 + pin.x.borrow().1.value(when) - 9.0).abs() < 0.01, "to {to} at {ms} ms");
            }
            std::thread::sleep(Duration::from_millis(30));
            was = to;
        }
        Ok(())
    }
}
