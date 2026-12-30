use super::*;
use super::notes::{KNOWN, NOTES, TRIED, changes, mark, seen};
use lumbak_compose::shot_of;

/// The section on top is this version's, with each heading a release's notes have, and nothing of the marks is left.
#[test]
fn the_newest_changes_are_this_versions() {
    assert_eq!(edition(), env!("CARGO_PKG_VERSION"), "the top section of CHANGELOG.md is not of the version in Cargo.toml");
    let all = changes(NOTES);
    assert!(!all.is_empty());
    assert!(NOTES.lines().filter_map(|line| line.strip_prefix("### ")).all(|name| ["New", "Improved", "Fixed"].contains(&name)));
    assert!(seen(edition()) && !seen("") && !seen("1.9.0"));
    assert!(all.iter().flat_map(|c| &c.1).all(|what| !what.contains("**") && !what.starts_with('-')));
}

/// A nightly tells first what wasn't told before, comes by itself only with something more, and then tells the same however often it is opened.
#[test]
fn a_nightly_tells_what_is_new_since_the_last() {
    const ONE: &str = "\n\n### New\n\n- A pond.\n\n### Fixed\n\n- A leak.\n";
    const TWO: &str = "\n\n### New\n\n- A pond.\n- A boat.\n\n### Fixed\n\n- A leak.\n- An oar.\n";
    let says = || lines().into_iter().map(|(_, text)| text).skip(1).collect::<Vec<_>>();
    let mut state = State::default();
    assert!(due(&state) && !nightly(), "no nightly: the version's own news");
    crate::lang::choose(Language::En);
    TRIED.set(ONE);
    assert!(told(&mut state) && !told(&mut state) && state.news_seen.is_empty());
    assert_eq!(says(), ["New, in beta  ·  1", "A pond.", "Fixed  ·  1", "A leak."]);
    TRIED.set(TWO);
    for due in [true, false] {
        assert_eq!(told(&mut state), due);
        assert_eq!(says(), ["New, in beta  ·  1", "A boat.", "Fixed  ·  1", "An oar.", "From the nightlies before  ·  2", "A pond.", "A leak."]);
    }
    TRIED.set("\n\n### New\n\n- A pond. (#7)\n- A boat.\n");
    assert!(!due(&state));
    // (With nothing more it doesn't come, nor when one is taken away.)
    TRIED.set(ONE);
    assert!(!due(&state));
    TRIED.set("");
    assert!(told(&mut state) && state.news_seen == edition(), "the version comes out, with its highlights");
}

/// Its window, with one page and no clock; in `LUMBAK_SHOTS`, a picture of it.
#[test]
fn a_nightlys_window_has_only_the_list() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
    crate::lang::choose(Language::Es);
    let notes: &'static str = include_str!("../../../../../CHANGELOG.md").split_once("\n## ").unwrap().1.split("\n## ").next().unwrap();
    TRIED.set(notes);
    // (As if all but the last of each had been told of.)
    KNOWN.set(changes(notes).iter().flat_map(|(_, some)| &some[..some.len() - 1]).map(|line| mark(line)).collect());
    let mut open = Latest::new(&engine, &painter, RECT { left: 0, top: 0, right: 1920, bottom: 1080 })?;
    assert!(open.all && open.timer == 0 && open.body.stage.is_none() && open.body.list.is_some());
    assert!(!open.body.leaves.iter().flat_map(|leaf| &leaf.spots).any(|s| matches!(s.1, Act::Latest(Ask::All(_) | Ask::Hot(_)))));
    if std::env::var_os("LUMBAK_SHOTS").is_some() {
        shot_of(&open.window, 900)?.keep("nightly").map_err(windows::core::Error::from)?;
    }
    let h = open.window.hwnd();
    for key in [0x25, 0x27, 0x23] {
        open.hear(&Event::Key(h, key), &painter)?;
        assert!(open.all && open.body.stage.is_none());
    }
    open.renew(&painter)?;
    assert!(matches!(open.hear(&Event::Key(h, ESC), &painter)?, Said::Close));
    Ok(())
}

/// In every language all there is to read has its room.
#[test]
fn no_text_is_cut() -> Result<()> {
    let painter = Painter::new(&Engine::new()?)?;
    for (scale, (language, ..)) in [1.0, 1.25, 1.5].into_iter().flat_map(|scale| crate::lang::measured().into_iter().map(move |l| (scale, l))) {
        crate::lang::choose(language);
        let (texts, ink, size) = (pens(&painter, scale, 24.0)?, Ink::new(&painter, scale)?, (SIZE.0 * scale, SIZE.1 * scale));
        for (n, on, all, coming) in (0..=STRIP).flat_map(|n| (0..HOT.len()).flat_map(move |on| [(n, on, false, ""), (n, on, true, ""), (n, on, true, "-")])) {
            TRIED.set(coming);
            let (plan, at) = (plan(n, on, all, &texts, scale, size)?, part_at(n, scale, size));
            for (pen, what, x, y, room) in &plan.words {
                let (w, h) = texts[*pen as usize].measure(what)?;
                assert!(crate::lang::fits(what, w, room.min(at.w - x)) && *x >= 0.0 && *y >= 0.0 && y + h <= at.h, "{language:?}: {what}");
            }
            for (spot, _) in &plan.spots {
                let inside: f32 = plan.words.iter().filter(|w| spot.has(w.2, w.3)).map(|w| w.2 + texts[w.0 as usize].measure(&w.1).unwrap().0).fold(0.0, f32::max);
                assert!(inside <= spot.x + spot.w, "{language:?}: wider than what is clicked");
            }
        }
        for hot in HOT {
            let [_, _, title, line] = hot.told();
            assert!(crate::lang::fits(title, ink.big.measure(title)?.0, STAGE.1 * scale), "{language:?}: {title}");
            assert!(crate::lang::fits(line, ink.line.high(line, (LINE * scale).round(), 3)?, ink.line.high(line, (LINE * scale).round(), 2)?), "{language:?}: {line}");
        }
    }
    Ok(())
}

/// Every scene in every language: nothing written in one is cut (`Art::left` looks).
#[test]
fn no_scene_cuts_its_words() -> Result<()> {
    let painter = Painter::new(&Engine::new()?)?;
    lumbak_compose::STILL.set(true);
    for (scale, (language, ..)) in [1.0, 1.5].into_iter().flat_map(|scale| crate::lang::measured().into_iter().map(move |l| (scale, l))) {
        crate::lang::choose(language);
        let ink = Ink::new(&painter, scale)?;
        for hot in HOT {
            Slide::new(&painter, hot, scale, &ink)?;
        }
    }
    lumbak_compose::STILL.set(false);
    Ok(())
}

/// Each scene as it comes, a picture every so often, and as it is with no animations. Only for somebody to look at, in `LUMBAK_SHOTS`.
fn filmed(language: Language, scale: f32, dark: bool) -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
    crate::lang::choose(language);
    let ink = Ink::new(&painter, scale)?;
    // (The first picture takes its time.)
    let first = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
    first.fit(100.0, 100.0);
    shot_of(&first, 0)?;
    for (hot, still) in HOT.into_iter().flat_map(|hot| [(hot, false), (hot, true)]) {
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let (w, h) = window.fit(SIZE.0 * scale / window.scale(), 420.0 * scale / window.scale());
        let under = Plate::new(&painter, Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }, if dark { Color { A: 255, R: 20, G: 22, B: 30 } } else { Color { A: 255, R: 78, G: 79, B: 84 } })?;
        window.hold(under.visual())?;
        lumbak_compose::STILL.set(still);
        let on = HOT.iter().position(|one| *one == hot).unwrap_or(0);
        let stage = Stage::new(&painter, on, scale, &ink);
        lumbak_compose::STILL.set(false);
        let stage = stage?;
        stage.back.place((EDGE * scale).round(), (20.0 * scale).round())?;
        window.hold(stage.back.visual())?;
        let from = Instant::now();
        for n in 0..if still { 1 } else { 14 } {
            let shot = shot_of(&window, 220)?;
            let name = if still { "still".to_string() } else { format!("{n:02}-{}ms", from.elapsed().as_millis()) };
            shot.keep(&format!("{hot:?}-{language:?}-{}-{name}", (scale * 100.0) as u32)).map_err(windows::core::Error::from)?;
        }
    }
    Ok(())
}

#[test]
fn the_scenes_at_100_over_something_light() -> Result<()> {
    filmed(Language::Es, 1.0, false)
}

#[test]
fn the_scenes_at_150_over_something_dark() -> Result<()> {
    filmed(Language::En, 1.5, true)
}

/// The window itself, never shown: by its clock, its keys and its clicks, through all there is. With `LUMBAK_SHOTS`, a
/// picture of each.
#[test]
fn it_goes_through_all_that_is_new() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
    crate::lang::choose(Language::Es);
    let mut open = Latest::new(&engine, &painter, RECT { left: 0, top: 0, right: 1920, bottom: 1080 })?;
    let h = open.window.hwnd();
    let keep = |open: &Latest, name: &str, ms| -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_some() {
            shot_of(&open.window, ms)?.keep(name).map_err(windows::core::Error::from)?;
        }
        Ok(())
    };
    for (n, hot) in HOT.into_iter().enumerate() {
        assert_eq!(open.on, n);
        keep(&open, &format!("latest-{hot:?}"), 4400)?;
        open.tick(&painter)?;
    }
    // It has been through all of them, and is back at the first.
    assert_eq!(open.on, 0);
    open.hear(&Event::Key(h, 0x25), &painter)?;
    assert!(open.on == HOT.len() - 1 && open.timer == 0);
    let click = |open: &mut Latest, ask: Ask| -> Result<Said> {
        let (n, at) = open.body.leaves.iter().enumerate().find_map(|(n, leaf)| Some((n, leaf.spots.iter().find(|s| s.1 == Act::Latest(ask))?.0))).expect("it isn't there to click");
        let part = part_at(n, open.body.scale, open.body.size);
        let (x, y) = (part.x + at.x + at.w / 2.0, part.y + at.y + at.h / 2.0);
        open.hear(&Event::Press(h, x, y), &painter)?;
        open.hear(&Event::Click(h, x, y), &painter)
    };
    click(&mut open, Ask::Hot(1))?;
    assert_eq!(open.on, 1);
    keep(&open, "latest-on-its-way", 110)?;
    assert!(matches!(click(&mut open, Ask::Page(HOT[1].page()))?, Said::Look(at) if at == HOT[1].page()));
    click(&mut open, Ask::All(true))?;
    assert!(open.all && open.body.stage.is_none());
    keep(&open, "latest-all", 700)?;
    for _ in 0..3 {
        open.hear(&Event::Wheel(h, 0.0, 0.0, -3.0), &painter)?;
    }
    keep(&open, "latest-all-down", 700)?;
    let list = open.body.list.as_ref().unwrap();
    assert!(list.roll.to() > 0.0 && list.lines.iter().any(|line| line.there.is_none()), "only what is near is painted");
    open.hear(&Event::Key(h, 0x23), &painter)?;
    let list = open.body.list.as_ref().unwrap();
    assert_eq!(list.roll.to(), (list.high - list.size.1).round());
    assert!(list.lines.last().is_some_and(|line| line.there.is_some()));
    assert!(matches!(click(&mut open, Ask::Web)?, Said::Page(RELEASES)));
    click(&mut open, Ask::All(false))?;
    assert!(!open.all && open.on == 1 && open.body.list.is_none());
    keep(&open, "latest-back", 1200)?;
    open.renew(&painter)?;
    assert!(matches!(click(&mut open, Ask::Leave)?, Said::Close));
    assert!(matches!(open.hear(&Event::Key(h, ESC), &painter)?, Said::Close));
    Ok(())
}
