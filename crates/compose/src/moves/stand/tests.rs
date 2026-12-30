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
