use super::*;
use lumbak_compose::shot_of;

const LOOKS: [Look; 7] = [Look::Islands, Look::Base, Look::Macos, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista];

#[test]
fn the_keys_go_through_the_steps_and_escape_leaves() {
    use Step::*;
    const LEFT: usize = 0x25;
    const RIGHT: usize = 0x27;
    const ENTER: usize = 0x0D;
    let to = |step| Does::Ask(Ask::To(step));
    for (n, step) in Step::ALL.into_iter().enumerate() {
        assert_eq!(step as usize, n);
        assert_eq!([key(step, ESC, false, false), key(step, CLOSE, true, false)], [Does::Ask(Ask::Leave); 2]);
        assert_eq!((key(step, 0x09, false, true), key(step, 0x28, true, false)), (Does::Light(true), Does::Light(false)));
    }
    assert_eq!([Hello, Look, Ready].map(|step| key(step, LEFT, false, false)), [Does::Nothing, to(Hello), to(Know)]);
    // (Right at the end is nothing: only Enter, or its button, is done with it.)
    assert_eq!([Hello, Know, Ready].map(|step| key(step, RIGHT, true, false)), [to(Look), to(Ready), Does::Nothing]);
    assert_eq!([Hello, Know, Ready].map(|step| key(step, ENTER, false, false)), [to(Look), to(Ready), Does::Ask(Ask::Leave)]);
    // What the keys lit is what Enter and Space press; with nothing lit a space is nothing.
    assert_eq!([key(Look, ENTER, true, false), key(Look, 0x20, true, false), key(Look, 0x20, false, false)], [Does::Press, Does::Press, Does::Nothing]);
}

#[test]
fn each_choice_has_a_reply() {
    assert_eq!(Step::ALL.map(|s| reaction(s, false)), [Mood::Wake, Mood::Nod, Mood::Delight, Mood::Nod, Mood::Delight]);
    assert_eq!(reaction(Step::Colour, true), Mood::Play);
}

/// Done, and only that, sends the character over to the real bar: whatever its look and its edge it lands on something of
/// it that is on the screen, it is seen there, and it is gone after. With `LUMBAK_SHOTS`, on its way.
#[test]
fn when_it_is_done_it_leaps_to_the_real_bar() -> Result<()> {
    use super::super::super::seen::Seen;
    use lumbak_compose::shot;
    let all = [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Bottom), (Look::Windows10, Edge::Bottom), (Look::Islands, Edge::Top), (Look::Islands, Edge::Left), (Look::Base, Edge::Right)];
    for (look, position) in all {
        let chosen = Settings { look, position, ..Settings::default() };
        let mut t = Seen::with(chosen.clone(), 1.0)?;
        t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut Icons::new(), None)?;
        let (on, (w, h)) = (t.bar.landing(), t.bar.screen.size());
        assert!(on.w > 0.0 && on.h > 0.0 && on.x >= 0.0 && on.y >= 0.0 && on.x + on.w <= w && on.y + on.h <= h, "{look:?} {position:?}: {on:?}");
        let [stands, into] = landing(on, 1.0, position, w);
        let [left, _, right, _] = stands.takes();
        assert!(on.has(into.mid, into.foot) && left >= 0.0 && right <= w && stands.foot > stands.side * 0.4 && stands.foot <= h, "{look:?} {position:?}: {stands:?}");
        let open = |t: &Seen| -> Result<Welcome> {
            let mut tour = Welcome::new(&t.engine, &t.painter, &chosen, RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 })?;
            tour.stand(&t.painter, &chosen)?;
            tour.done = true;
            Ok(tour)
        };
        let mut tour = open(&t)?;
        tour.done = false;
        // Left in any other way it is not there.
        tour.finish(&t.painter, &mut t.bar)?;
        assert!(tour.puppet.is_some() && t.bar.guest.is_none());
        tour.done = true;
        if !tour.body.moves {
            continue;
        }
        tour.finish(&t.painter, &mut t.bar)?;
        assert!(tour.puppet.is_none() && t.bar.guest.is_some());
        // (What leaves the bar meanwhile doesn't take it along.)
        t.bar.tidy();
        assert!(t.bar.guest.is_some());
        // (Each its own leap: a picture takes longer than a moment of it.)
        for ms in if std::env::var_os("LUMBAK_SHOTS").is_some() { &[60, 170, 300, 420, 500, 590, 700, 800][..] } else { &[] } {
            open(&t)?.finish(&t.painter, &mut t.bar)?;
            shot(&t.bar.screen, *ms)?.keep(&format!("leap-{look:?}-{position:?}-{ms}")).map_err(windows::core::Error::from)?;
        }
        std::thread::sleep(Duration::from_millis(u64::from(Puppet::LEAP)));
        t.bar.tidy();
        assert!(t.bar.guest.is_none());
    }
    Ok(())
}

/// The entire flight stays in a clear band, including the squash on landing. A change of direction
/// starts inside the same band. Only the cross shares its height.
#[test]
fn the_character_has_the_whole_path_to_itself() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    for scale in [0.8, 1.0, 1.25, 1.5, 1.75, 2.0] {
        let size = (SIZE.0 * scale, SIZE.1 * scale);
        let texts = pens(&painter, scale, 24.0)?;
        let cross = Body::at(2, scale, size);
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            for look in LOOKS {
                let chosen = Settings { look, ..Settings::default() };
                for step in Step::ALL {
                    let plan = Body::plan(STEP, step, &chosen, &texts, scale, size)?;
                    let areas = Body::areas(STEP, step, &plan, Body::at(STEP, scale, size));
                    for (pen, word, x, y, room) in &plan.words {
                        let (w, h) = texts[*pen as usize].measure(word)?;
                        assert!(crate::lang::fits(word, w, *room) && *y > 153.0 * scale, "{scale} {look:?} {language:?} {word}");
                        let room = areas.iter().filter(|a| a.has(*x, *y) && y + h <= a.y + a.h).map(|a| a.x + a.w - x).fold(0.0, f32::max);
                        assert!(room > 0.0 && crate::lang::fits(word, w, room), "{scale} {look:?} {language:?} {word} outside its piece");
                    }
                    assert!(plan.spots.iter().all(|(at, _)| at.y > 153.0 * scale));
                    for to in plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }).chain([&chosen]) {
                        let spots = Body::plan(STEP, step, to, &texts, scale, size)?.spots;
                        for glass in [false, true] {
                            for stand in places(step, &spots, to, glass, (scale, size.0)) {
                                let margin = stand.side * 0.46;
                                assert!(stand.mid - margin >= 0.0 && stand.mid + margin < cross.x);
                                assert!(stand.foot <= 146.0 * scale && stand.foot >= stand.side * 0.68);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// Each step in each look and language: every word has its room and is within its part, and so is all there is to click.
#[test]
fn every_step_is_laid_out_and_no_text_is_cut() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = pens(&painter, 1.0, 24.0)?;
    for ((language, ..), look, step) in crate::lang::measured().into_iter().flat_map(|l| LOOKS.into_iter().flat_map(move |look| Step::ALL.map(|step| (l, look, step)))) {
        crate::lang::choose(language);
        let chosen = Settings { look, ..Settings::default() };
        for n in 0..PARTS {
            let (plan, at) = (Body::plan(n, step, &chosen, &texts, 1.0, SIZE)?, Body::at(n, 1.0, SIZE));
            let mut words = Vec::new();
            for (pen, what, x, y, room) in &plan.words {
                let (wide, high) = texts[*pen as usize].measure(what)?;
                assert!(crate::lang::fits(what, wide, room.min(at.w - x)) && *x >= 0.0 && *y >= 0.0 && y + high <= at.h, "{step:?} {look:?}: {what}");
                words.push(Shape { x: *x, y: *y, w: wide, h: high, r: 0.0 });
            }
            let apart = |a: &Shape, b: &Shape| a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
            assert!(words.iter().enumerate().all(|(i, a)| words[..i].iter().all(|b| apart(a, b))), "{step:?} {look:?}: words over others");
            // Where the character stands no word is, whatever is chosen.
            for (to, glass) in plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }).chain([&chosen]).flat_map(|to| [(to, false), (to, true)]) {
                for stand in if n == STEP { places(step, &Body::plan(n, step, to, &texts, 1.0, SIZE)?.spots, to, glass, (1.0, at.w)) } else { vec![] } {
                    let [left, top, right, bottom] = stand.takes();
                    let takes = Shape { x: left, y: top, w: right - left, h: bottom - top, r: 0.0 };
                    assert!(left >= 0.0 && top >= 0.0 && right <= at.w && bottom <= at.h, "{step:?} {look:?}: {stand:?}");
                    assert!(words.iter().all(|word| apart(word, &takes)), "{step:?} {look:?} {language:?}: the character is over words, {stand:?}");
                }
            }
            for shape in plan.fills.iter().map(|f| f.0).chain(plan.spots.iter().map(|s| s.0)) {
                assert!(shape.x >= 0.0 && shape.y >= 0.0 && shape.x + shape.w <= at.w && shape.y + shape.h <= at.h, "{step:?} {look:?}: {shape:?}");
            }
        }
    }
    Ok(())
}

/// What there is to choose is the settings': the looks, the accents but the one picked by hand, the glass only where
/// the look has it, and starting with Windows. Each a click that changes that and no more.
#[test]
fn a_step_offers_what_it_is_about() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = pens(&painter, 1.0, 24.0)?;
    let clicks = |step, look| -> Result<Vec<Settings>> {
        let plan = Body::plan(STEP, step, &Settings { look, ..Settings::default() }, &texts, 1.0, SIZE)?;
        Ok(plan.spots.into_iter().map(|(_, act)| if let Act::Become(to) = act { to } else { panic!("{step:?}") }).collect())
    };
    let first = Settings::default();
    assert_eq!(clicks(Step::Look, first.look)?, LOOKS.map(|look| Settings { look, ..first.clone() }));
    for look in LOOKS {
        let all = clicks(Step::Colour, look)?;
        let (accents, glass) = all.split_at(2 + PRESETS.len());
        assert!(accents.iter().enumerate().all(|(n, to)| accents[..n].iter().all(|other| other.accent != to.accent)));
        assert_eq!(glass.iter().map(|to| to.islands_glass).collect::<Vec<_>>(), if look.flat() { vec![] } else { vec![Glass::Blur, Glass::Liquid] });
    }
    assert_eq!(clicks(Step::Ready, first.look)?, [Settings { start_with_windows: !first.start_with_windows, ..first }]);
    assert!(clicks(Step::Hello, Look::Base)?.is_empty() && clicks(Step::Know, Look::Base)?.is_empty());
    Ok(())
}

/// The window itself, never shown: from its first step to its last by the keys, choosing on the way; the character goes
/// along, to what is chosen. With `LUMBAK_SHOTS`, a picture of each step.
#[test]
fn it_goes_from_hello_to_done() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    painter.recolour(accent::follow(Accent::Own, true))?;
    let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
    let mut chosen = Settings::default();
    let mut tour = Welcome::new(&engine, &painter, &chosen, monitor)?;
    let h = tour.window.hwnd();
    let keep = |tour: &Welcome, name: &str, ms| -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_some() {
            shot_of(&tour.window, ms)?.keep(name).map_err(windows::core::Error::from)?;
        }
        Ok(())
    };
    for ms in [60, 160, 460] {
        keep(&tour, &format!("welcome-wake-{ms}"), ms)?;
    }
    let s = tour.body.scale;
    for (x, y, name) in [(56.0, 220.0, "left"), (680.0, 390.0, "right")] {
        tour.hear(&Event::Move(h, x * s, y * s), &painter, &chosen)?;
        keep(&tour, &format!("welcome-watch-{name}"), 330)?;
    }
    let at = tour.landing();
    let (x, y) = (at.mid, at.foot + tour.body.shift - at.side * 0.25);
    assert!(tour.body.under(x, y).is_none());
    for event in [Event::Press(h, x, y), Event::Click(h, x, y)] {
        assert!(matches!(tour.hear(&event, &painter, &chosen)?, Said::Nothing));
    }
    keep(&tour, "welcome-pat", 380)?;
    tour.point(None)?;
    for (n, step) in Step::ALL.into_iter().enumerate() {
        assert_eq!((tour.step, tour.puppet.is_some(), tour.places.len()), (step, true, if step == Step::Know { 3 } else { 1 }));
        let (first, spot) = (tour.places[0], |tour: &Welcome, n: usize| tour.body.leaves[STEP].spots[n].0);
        // Tab goes to the first thing to choose, and Enter chooses it.
        if step == Step::Colour {
            // (The third: not lumbak's own, nor Windows'.)
            for _ in 0..3 {
                assert!(matches!(tour.hear(&Event::Key(h, 0x09), &painter, &chosen)?, Said::Nothing));
            }
            let Said::Chosen(to, true) = tour.hear(&Event::Key(h, 0x0D), &painter, &chosen)? else { panic!("nothing chosen") };
            assert_eq!(to.accent, Accent::Fixed(PRESETS[0]));
            chosen = to;
            painter.recolour(accent::follow(chosen.accent, true))?;
            tour.tell(&painter, &chosen)?;
            // A change elsewhere must leave it over the last choice.
            assert!(tour.places[0].mid > first.mid);
            keep(&tour, "welcome-2-colour-hopped", 900)?;
            tour.hear(&Event::Key(h, 0x25), &painter, &chosen)?;
            tour.hear(&Event::Key(h, 0x27), &painter, &chosen)?;
            let last = tour.body.leaves[STEP].spots.len() - 1;
            let Said::Chosen(to, true) = tour.press(&painter, &chosen, (STEP, last))? else { panic!("nothing chosen") };
            chosen = to;
            tour.tell(&painter, &chosen)?;
            let under = tour.places[0];
            assert!(under.foot < spot(&tour, last).y && under.mid > first.mid);
            chosen.clock_seconds ^= true;
            tour.tell(&painter, &chosen)?;
            assert_eq!(tour.places, [under]);
        }
        if step == Step::Look {
            keep(&tour, "welcome-1-in-the-air", 180)?;
            keep(&tour, "welcome-1-cards", 510)?;
        }
        if step == Step::Know {
            keep(&tour, "welcome-3-on-its-way", 3250)?;
            keep(&tour, "welcome-3-at-the-last", 3700)?;
        }
        if step == Step::Ready {
            keep(&tour, "welcome-4-smile", 760)?;
        }
        keep(&tour, &format!("welcome-{n}-{step:?}"), 900)?;
        let said = tour.hear(&Event::Key(h, if step == Step::Ready { 0x0D } else { 0x27 }), &painter, &chosen)?;
        assert_eq!(matches!(said, Said::Close), step == Step::Ready);
    }
    assert_eq!(chosen.accent, Accent::Fixed(PRESETS[0]));
    // What was changed elsewhere, with nobody telling the tour, stays through a choice made here.
    chosen.clock_seconds ^= true;
    tour.hear(&Event::Key(h, 0x09), &painter, &chosen)?;
    let Said::Chosen(to, true) = tour.hear(&Event::Key(h, 0x20), &painter, &chosen)? else { panic!("nothing chosen") };
    assert_eq!(to, Settings { start_with_windows: !chosen.start_with_windows, ..chosen.clone() });
    // Back it is the step there was, and the character with it.
    assert!(matches!(tour.hear(&Event::Key(h, 0x25), &painter, &chosen)?, Said::Nothing));
    assert_eq!((tour.step, tour.puppet.is_some(), tour.places.len()), (Step::Know, true, 3));
    for look in [Look::Base, Look::Macos, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
        chosen.look = look;
        tour.tell(&painter, &chosen)?;
        keep(&tour, &format!("welcome-know-{look:?}"), 500)?;
    }
    tour.hear(&Event::Key(h, 0x25), &painter, &chosen)?;
    keep(&tour, "welcome-colour-flat", 500)?;
    // Escape says to close, and says nothing of the settings.
    assert!(matches!(tour.hear(&Event::Key(h, ESC), &painter, &chosen)?, Said::Close));
    Ok(())
}
