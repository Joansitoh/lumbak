use super::*;
use lumbak_compose::shot_of;

const MONITOR: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };

fn painter(engine: &Engine) -> Result<Painter> {
    let painter = Painter::new(engine)?;
    painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
    Ok(painter)
}

fn olds() -> Vec<Old> {
    let old = Old::default();
    let mut all: Vec<Old> = Edge::ALL.into_iter().flat_map(|edge| [true, false].map(|floating| Old { edge, floating, ..old })).collect();
    all.extend([Old { pins: 0, ..old }, Old { pins: 90, icon: 64.0, ..old }, Old { icon: f32::NAN, corners: -4.0, ..old }]);
    all.into_iter().map(Old::sane).collect()
}

/// Whatever the old bar was, it is whole in the window, with all it has in it; and so is the new one.
#[test]
fn both_bars_fit_with_all_they_have() {
    for (old, scale) in olds().into_iter().flat_map(|old| [1.0, 1.5].map(|scale| (old, scale))) {
        let size = (SIZE.0 * scale, SIZE.1 * scale);
        let was = strip(&old, size, scale);
        let at = was.at;
        assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= size.0 && at.y + at.h <= size.1, "{old:?}: {at:?}");
        let holds = |at: &Shape, (x, y): Point, half: f32| x - half >= at.x && x + half <= at.x + at.w && y - half >= at.y && y + half <= at.y + at.h;
        assert!(was.icons.iter().all(|icon| holds(&at, *icon, was.icon / 2.0)) && was.signs.iter().chain([&was.clock]).all(|sign| holds(&at, *sign, 8.0)), "{old:?}");
        let run: Vec<f32> = was.icons.iter().chain(&was.signs).chain([&was.clock]).map(|p| old.edge.pair(*p).0).collect();
        // (An icon and what comes after it are never one over the other.)
        assert!(run.windows(2).enumerate().all(|(n, two)| two[1] - two[0] >= if n <= old.pins { was.icon / 2.0 + 8.0 * was.k } else { 16.0 * was.k }), "{old:?}: {run:?}");
        assert_eq!(old.edge.stands(), at.h > at.w, "{old:?}");
        let new = row(old.pins, size.0, REST * scale, scale);
        assert!(new.pills[0].x >= AIR * scale - 2.0 && new.pills[3].x + new.pills[3].w <= size.0 - AIR * scale + 2.0, "{old:?}");
        assert!(new.pills.windows(2).all(|two| two[0].x + two[0].w < two[1].x));
        assert!(new.icons.len() == old.pins + 1 && new.icons.iter().all(|icon| holds(&new.pills[APPS], *icon, new.icon / 2.0)), "{old:?}");
    }
}

/// The icons are as big in one bar as in the other, as it came: they are painted once, and sharp in both.
#[test]
fn its_icons_are_the_same_ones() {
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let old = Old::default();
        assert_eq!(strip(&old, (SIZE.0 * scale, SIZE.1 * scale), scale).icon, row(old.pins, SIZE.0 * scale, 0.0, scale).icon);
    }
}

fn keep(scene: &Scene, name: &str, ms: u64) -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_some() {
        shot_of(&scene.window, ms)?.keep(name).map_err(windows::core::Error::from)?;
    }
    Ok(())
}

/// The window itself, never shown: beat by beat, with nothing painted after it began, and at rest with no timer. With
/// `LUMBAK_SHOTS`, a picture of each.
#[test]
fn the_old_bar_becomes_the_new_one() -> Result<()> {
    let engine = Engine::new()?;
    let painter = painter(&engine)?;
    let mut scene = Scene::new(&engine, &painter, Old::default(), Some(made_up()), MONITOR, true)?;
    let (was, mut beats) = (scene.stage.bar.to(), Vec::new());
    keep(&scene, "moved-0-old", 100)?;
    while scene.timer != 0 {
        let timer = scene.timer;
        assert!(scene.ticks(timer));
        beats.push(scene.film[0].0);
        // (Until it is there to be seen nothing can be chosen, by the keys or by the pointer.)
        let bring = middle(scene.stage.leaves[OFFER].spots[0].0);
        assert!(scene.stage.under((bring.0, bring.1 + UNDER)).is_none());
        scene.tick(&painter)?;
        let name = format!("moved-{}-{:?}", beats.len(), beats[beats.len() - 1]);
        for ms in [90, 200, 480] {
            keep(&scene, &format!("{name}-{ms}"), if ms == 90 { 90 } else { ms - 90 })?;
        }
    }
    assert_eq!(beats, [Beat::Gather, Beat::Wake, Beat::Press, Beat::Give, Beat::Rest, Beat::Offer]);
    let stage = &scene.stage;
    assert_ne!(stage.bar.to(), was);
    assert_eq!([stage.pills[0].to(), stage.bar.to(), stage.pills[1].to(), stage.pills[2].to()], stage.rest.pills);
    assert!(stage.puppet.is_some() && stage.offered && !scene.ticks(0));
    keep(&scene, "moved-6-rest", 540)?;
    let at = scene.stage.stands();
    let h = scene.window.hwnd();
    for event in [Event::Move(h, 35.0, 80.0), Event::Press(h, at.mid, at.foot - 24.0), Event::Click(h, at.mid, at.foot - 24.0)] {
        assert!(matches!(scene.hear(&event, &painter)?, Said::Nothing));
    }
    keep(&scene, "moved-pat", 420)?;
    Ok(())
}

#[test]
fn skipping_at_any_beat_never_answers_the_offer() -> Result<()> {
    let engine = Engine::new()?;
    let painter = painter(&engine)?;
    for (i, code) in [0x0D, 0x20, 0x09, 0x25, 0x27, 0x28].into_iter().enumerate() {
        let mut scene = Scene::new(&engine, &painter, Old::default(), Some(made_up()), MONITOR, true)?;
        for _ in 0..i {
            scene.tick(&painter)?;
        }
        let h = scene.window.hwnd();
        assert!(matches!(scene.hear(&Event::Key(h, ESC), &painter)?, Said::Close));
        assert!(matches!(scene.hear(&Event::Key(h, code), &painter)?, Said::Nothing));
        assert!(scene.stage.offered && scene.timer == 0 && scene.film.is_empty());
        assert_eq!(scene.stage.bar.to(), scene.stage.rest.pills[APPS]);
        assert!(matches!(scene.hear(&Event::Key(h, ESC), &painter)?, Said::Close));
    }
    Ok(())
}

#[test]
fn the_jump_stays_above_the_offer_and_clear_of_the_cross() {
    for old in olds() {
        for s in [0.8, 1.0, 1.25, 1.5, 1.75, 2.0] {
            let size = (s * SIZE.0, s * SIZE.1);
            let last = row(old.pins, size.0, s * REST, s).pills[0];
            assert!(last.y > s * FIGURE * 0.7 && middle(last).0 > s * FIGURE * 0.46);
            assert!(size.0 / 2.0 + s * FIGURE * 0.46 < part_at(1, s, size).x);
            assert!(last.y < part_at(OFFER, s, size).y);
        }
    }
}

/// With Windows' animations off the complete offer is there at once.
#[test]
fn with_animations_off_nothing_moves() -> Result<()> {
    let engine = Engine::new()?;
    let painter = painter(&engine)?;
    let mut scene = Scene::new(&engine, &painter, Old::default(), Some(made_up()), MONITOR, false)?;
    assert_eq!((scene.timer, scene.film.len(), scene.stage.offered), (0, 0, true));
    let there = |scene: &Scene| (scene.stage.bar.now(), scene.stage.icons.iter().map(Mote::to).collect::<Vec<_>>());
    let now = there(&scene);
    assert_eq!(now.0, scene.stage.rest.pills[APPS]);
    keep(&scene, "moved-still", 700)?;
    assert_eq!(there(&scene), now);
    // Painted anew it is the same.
    scene.renew(&painter)?;
    assert_eq!(there(&scene), now);
    Ok(())
}

/// What is chosen at its end is what it says: by the keys, by the pointer, and Escape at any time is for another day.
#[test]
fn it_asks_and_hears_the_answer() -> Result<()> {
    let engine = Engine::new()?;
    let painter = painter(&engine)?;
    const ENTER: usize = 0x0D;
    const TAB: usize = 0x09;
    let open = |lines| -> Result<Scene> {
        let mut scene = Scene::new(&engine, &painter, Old::default(), lines, MONITOR, false)?;
        assert!(matches!(scene.hear(&Event::Key(scene.window.hwnd(), ESC), &painter)?, Said::Close));
        scene.tick(&painter)?;
        Ok(scene)
    };
    let press = |scene: &mut Scene, keys: &[usize]| -> Result<Said> {
        let (last, before) = keys.split_last().expect("a key");
        for key in before {
            assert!(matches!(scene.hear(&Event::Key(scene.window.hwnd(), *key), &painter)?, Said::Nothing));
        }
        scene.hear(&Event::Key(scene.window.hwnd(), *last), &painter)
    };
    let mut scene = open(Some(made_up()))?;
    assert!(matches!(press(&mut scene, &[0x20, ENTER])?, Said::Scene(Ask::Bring)));
    assert!(matches!(press(&mut scene, &[TAB, 0x20])?, Said::Scene(Ask::Bring)));
    assert!(matches!(press(&mut scene, &[TAB, ENTER])?, Said::Scene(Ask::Fresh)));
    keep(&scene, "moved-lit", 300)?;
    assert!(matches!(press(&mut scene, &[TAB, ENTER])?, Said::Close));
    assert!(matches!(press(&mut scene, &[TAB, 0x26, 0x26, ENTER])?, Said::Scene(Ask::Fresh)));
    assert!(matches!(press(&mut scene, &[ESC])?, Said::Close));
    // By the pointer: down and up on the same thing, or it is nothing.
    let h = scene.window.hwnd();
    let spot = |scene: &Scene, n: usize| {
        let (x, y) = middle(scene.stage.leaves[OFFER].spots[n].0);
        (x, y + part_at(OFFER, scene.stage.scale, scene.stage.size).y)
    };
    let (bring, fresh) = (spot(&scene, 0), spot(&scene, 1));
    scene.hear(&Event::Press(h, fresh.0, fresh.1), &painter)?;
    assert!(matches!(scene.hear(&Event::Click(h, fresh.0, fresh.1), &painter)?, Said::Scene(Ask::Fresh)));
    scene.hear(&Event::Press(h, fresh.0, fresh.1), &painter)?;
    assert!(matches!(scene.hear(&Event::Click(h, bring.0, bring.1), &painter)?, Said::Nothing));
    // Seen again it asks nothing: there is only being done with it, and the cross.
    let mut again = open(None)?;
    keep(&again, "moved-again", 700)?;
    assert_eq!(again.stage.leaves.iter().map(|leaf| leaf.spots.len()).collect::<Vec<_>>(), [1, 1]);
    assert!(matches!(press(&mut again, &[ENTER])?, Said::Close));
    Ok(())
}

/// In every language, with a list, a long one, an empty one and none: no text is cut nor over another, and all is inside.
#[test]
fn all_it_says_has_its_room() -> Result<()> {
    let engine = Engine::new()?;
    let painter = painter(&engine)?;
    let texts = pens(&painter, 1.0, 24.0)?;
    let many = |n: usize| Some(made_up().into_iter().cycle().take(n).collect::<Vec<_>>());
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        // (And what may be found of a real one, all of it, a few lines at a time.)
        let found = crate::program::migrate::tests::all_lines();
        let found = found.chunks(LINES).map(|lines| Some(lines.to_vec()));
        for (lines, n) in [None, many(0), many(1), many(LINES), many(LINES + 1), many(40)].into_iter().chain(found).collect::<Vec<_>>().iter().flat_map(|lines| (0..PARTS).map(move |n| (lines, n))) {
            let (plan, at) = (plan(n, lines.as_deref(), 61.0, &texts, 1.0, SIZE)?, part_at(n, 1.0, SIZE));
            let mut words = Vec::<Shape>::new();
            for (pen, what, x, y, room) in &plan.words {
                let (wide, high) = texts[*pen as usize].measure(what)?;
                assert!(crate::lang::fits(what, wide, room.min(at.w - x)) && *x >= 0.0 && *y >= 0.0 && y + high <= at.h, "{language:?}: {what}");
                let word = Shape { x: *x, y: *y, w: wide, h: high, r: 0.0 };
                assert!(words.iter().all(|b| word.x + word.w <= b.x || b.x + b.w <= word.x || word.y + word.h <= b.y || b.y + b.h <= word.y), "{language:?}: {what} is over another");
                words.push(word);
            }
            for shape in plan.fills.iter().map(|f| f.0).chain(plan.spots.iter().map(|s| s.0)) {
                assert!(shape.x >= 0.0 && shape.y >= 0.0 && shape.x + shape.w <= at.w && shape.y + shape.h <= at.h - if n == OFFER { 48.0 } else { 0.0 }, "{language:?}: {shape:?}");
            }
            assert!(plan.words.iter().filter(|word| word.0 == Pen::Glyph).count() <= LINES);
            if n == OFFER && lines.as_ref().is_some_and(|lines| lines.len() == 40) {
                assert!(plan.words.iter().any(|word| word.1.contains("35")), "{language:?}: it says how many more");
            }
        }
    }
    Ok(())
}

#[test]
fn every_old_bar_is_drawn() -> Result<()> {
    let engine = Engine::new()?;
    let painter = painter(&engine)?;
    for (n, old) in olds().into_iter().enumerate() {
        let scene = Scene::new(&engine, &painter, old, None, MONITOR, true)?;
        keep(&scene, &format!("moved-old-{n}"), 60)?;
    }
    Ok(())
}
