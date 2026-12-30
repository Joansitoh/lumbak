use super::*;
use super::swatches::GROUNDS;
use lumbak_core::folders::Folder;

/// The page for those apps, with the window's own letters.
fn laid<T>(own: &Own, picked: Option<&str>, chosen: &Settings, with: impl FnOnce(&Plan, f32) -> Result<T>) -> Result<T> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [(19.0, 600), (13.0, 600), (13.0, 400), (GLYPH, 400), (12.0, 600), (13.0, 600), (13.0, 400)].map(|(size, weight)| Text::new(&painter, size, weight, WHITE).unwrap());
    let mut plan = Plan { picked: picked.map(str::to_string), ..Plan::new(&texts, 1.0) };
    let end = plan.icons(EDGE, 0.0, SIZE.0 - SIDE - 2.0 * EDGE, chosen, own)?;
    with(&plan, end)
}

fn app(n: usize) -> String {
    format!(r"C:\made-up\App {n}.exe")
}

/// Twelve on the bar; the first has a picture, the second one that is gone, the third is left out of the look, the
/// fourth has one of its own, and one that isn't on the bar has a picture too.
fn some() -> Own {
    let picture = |n| (app(n), r"C:\made-up\a picture.png".to_string());
    Own { apps: (0..12).map(app).collect(), chosen: vec![picture(0), picture(1), picture(40)], plain: vec![app(2), app(3)], looks: vec![(app(3), FULL)], gone: vec![app(1)], ..Own::default() }
}

/// The same with two folders among them, the first with a sign.
fn folded() -> (Own, [String; 2]) {
    let folder = |id, sign, n: usize| Folder { id, name: String::new(), sign, apps: vec![app(n), app(n + 1)] };
    let folders = vec![folder(1, Some(folding::SIGNS[2]), 0), folder(4, None, 5)];
    let keys = [folders[0].key(), folders[1].key()];
    (Own { folders, keys: keys.to_vec(), ..some() }, keys)
}

/// With all of it awake, and colours that aren't among those offered.
const FULL: IconLook = IconLook { tint: Tint::Fixed([1, 2, 3]), plate: Tint::Fixed([7, 8, 9]), border: Tint::Fixed([4, 5, 6]), glow: 50, ..IconLook::NONE };

fn with(icon_look: IconLook) -> Settings {
    Settings { icon_look, ..Settings::default() }
}

fn acts(plan: &Plan, of: impl Fn(&Act) -> bool) -> usize {
    plan.spots.iter().filter(|(_, act)| of(act)).count()
}

/// What is laid on the cards, a card after another.
fn parts<'p>(plan: &'p Plan) -> impl Iterator<Item = &'p Plan<'p>> {
    plan.cards.iter().flat_map(|card| std::iter::once(&card.head).chain(&card.rows))
}

#[test]
fn whatever_is_chosen_its_texts_fit_and_nothing_is_over_another() -> Result<()> {
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        for (own, picked) in [(Own::default(), None), (some(), None), (some(), Some(0)), (some(), Some(1)), (some(), Some(2)), (some(), Some(3)), (some(), Some(40)), (some(), Some(99))] {
            for look in [IconLook::NONE, FULL] {
                laid(&own, picked.map(app).as_deref(), &with(look), |plan, end| {
                    let news = plan.news.iter().flat_map(|(_, news)| &news.words);
                    for (pen, what, _, _, room) in plan.words.iter().chain(news).chain(parts(plan).flat_map(|part| &part.words)) {
                        assert!(crate::lang::fits(what, plan.wide(*pen, what)?, *room), "{what}");
                    }
                    let mut cards: Vec<_> = plan.fills.iter().filter(|(s, _)| s.r == 16.0).map(|(s, _)| *s).chain(plan.cards.iter().map(|card| card.at)).chain(plan.news.iter().map(|news| news.0)).collect();
                    cards.sort_by(|a, b| a.y.total_cmp(&b.y));
                    assert!(cards.windows(2).all(|two| two[1].y >= two[0].y + two[0].h));
                    assert!(cards.iter().all(|card| card.y + card.h <= end));
                    // (All that the page itself paints is over where its paper ends.)
                    let paper = plan.icons.as_ref().unwrap().paper;
                    assert!(plan.fills.iter().all(|(s, _)| s.y + s.h <= paper) && plan.words.iter().all(|w| w.3 < paper));
                    Ok(())
                })?;
            }
        }
    }
    Ok(())
}

#[test]
fn every_app_has_a_tile_and_those_with_something_of_their_own_a_dot() -> Result<()> {
    laid(&some(), Some(&app(0)), &Settings::default(), |plan, _| {
        let places = plan.icons.as_ref().unwrap();
        assert_eq!(acts(plan, |act| matches!(act, Act::Pick(_))), 13);
        assert_eq!(places.boards[1].icons.len(), 13);
        // (As many as fit in the sample, and each inside its picture.)
        assert!((8..=12).contains(&places.boards[0].icons.len()));
        for board in &places.boards {
            assert!(board.icons.iter().all(|(_, x, y)| *x >= 0.0 && *y >= 0.0 && x + board.side <= board.at.w && y + board.side <= board.at.h));
        }
        assert_eq!((places.boards[0].dots.len(), places.boards[1].dots.len()), (0, 5));
        Ok(())
    })
}

#[test]
fn a_folder_is_one_more_with_a_row_of_signs() -> Result<()> {
    let (own, keys) = folded();
    let signs = |act: &Act| matches!(act, Act::Icons(Ask::Do(Change::Sign(..))));
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        for (n, key) in keys.iter().enumerate() {
            laid(&own, Some(key), &Settings::default(), |plan, _| {
                let places = plan.icons.as_ref().unwrap();
                assert_eq!((places.app.as_ref(), acts(plan, |act| matches!(act, Act::Pick(_))), acts(plan, signs)), (Some(key), 15, 1 + folding::SIGNS.len()));
                // (The first has a dot, for its sign.)
                assert_eq!(places.boards[1].dots.len(), 6);
                for (pen, what, _, _, room) in parts(plan).flat_map(|part| &part.words) {
                    assert!(crate::lang::fits(what, plan.wide(*pen, what)?, *room), "{what}");
                }
                // The plate of the row is the last of its card, on the one it has.
                let lit = plan.cards[2].head.moving.last().unwrap();
                let first = plan.cards[2].at;
                let on = plan.spots.iter().find(|(at, _)| at.x == lit.at.x + first.x && at.y == lit.at.y + first.y).unwrap();
                assert!(lit.opacity == 1.0 && on.1 == Act::Icons(Ask::Do(Change::Sign(key.clone(), own.folders[n].sign))));
                Ok(())
            })?;
        }
    }
    laid(&own, Some(&app(0)), &Settings::default(), |plan, _| {
        assert_eq!(acts(plan, signs), 0);
        Ok(())
    })
}

#[test]
fn what_would_do_nothing_is_asleep() -> Result<()> {
    let its_own = |act: &Act| matches!(act, Act::Icons(Ask::Do(Change::App(_, None))));
    let back = |act: &Act| *act == Act::Icons(Ask::Do(Change::AllBack));
    let awake = |own: &Own, picked| laid(own, Some(&app(picked)), &Settings::default(), |plan, _| Ok([acts(plan, its_own), acts(plan, back)]));
    let bare = Own { apps: vec![app(5)], ..Own::default() };
    assert_eq!([awake(&bare, 5)?, awake(&some(), 0)?, awake(&some(), 2)?], [[0, 0], [1, 1], [0, 1]]);
    Ok(())
}

/// The sliders that have a say, and the border's colours: with a colour, with a plate, with a border on it.
#[test]
fn a_row_wakes_with_what_it_is_about() -> Result<()> {
    let plate = IconLook { plate: Tint::Fixed(icon_look::DARK), ..IconLook::NONE };
    for (look, parts, border) in [
        (IconLook::NONE, vec![Part::Size], 0),
        (IconLook { tint: Tint::Accent, border: Tint::Accent, ..IconLook::NONE }, vec![Part::Strength, Part::Size], 0),
        (plate, vec![Part::Corners, Part::Size], 1),
        (IconLook { border: Tint::Accent, ..plate }, vec![Part::Corners, Part::Width, Part::Glow, Part::Size], 1),
    ] {
        // The same for the look of all and for an app's own.
        let own = Own { looks: vec![(app(3), look)], ..some() };
        for whose in [Whose::All, Whose::App] {
            laid(&own, Some(&app(3)), &with(if whose == Whose::All { look } else { IconLook::NONE }), |plan, _| {
                let awake: Vec<Part> = Part::ALL.into_iter().filter(|part| acts(plan, |act| *act == Act::Slide(Dial::Icons(whose, *part))) == 1).collect();
                assert_eq!((awake, acts(plan, |act| *act == Act::Free(Hue::Icons(whose, Which::Border)))), (parts.clone(), border), "{look:?}");
                Ok(())
            })?;
        }
    }
    Ok(())
}

#[test]
fn an_apps_own_look_is_there_only_left_out_of_that_of_all() -> Result<()> {
    let own = |act: &Act| matches!(act, Act::Slide(Dial::Icons(Whose::App, _)) | Act::Icons(Ask::Do(Change::Given(..))) | Act::Free(Hue::Icons(Whose::App, _)));
    let there = |picked| laid(&some(), Some(&app(picked)), &with(FULL), |plan, _| Ok((acts(plan, own), plan.cards.iter().filter(|card| card.rows.is_some()).count())));
    assert_eq!(there(0)?, (0, 0));
    // Three rows of colours, each with a free one (the background's with a dark and a light), and five sliders.
    assert_eq!(there(3)?, (10 + 11 + 10 + 5, 1));
    Ok(())
}

/// A click on a colour of an app's own look changes that look, and nothing of the look of all.
#[test]
fn a_click_changes_the_look_it_is_about() -> Result<()> {
    laid(&some(), Some(&app(3)), &with(FULL), |plan, _| {
        let given: Vec<IconLook> = plan.spots.iter().filter_map(|(_, act)| if let Act::Icons(Ask::Do(Change::Given(of, look, true))) = act { (*of == app(3)).then_some(*look) } else { None }).collect();
        let all: Vec<IconLook> = plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { (!to.icons_in_start).then_some(to.icon_look) } else { None }).collect(); // (not the Start menu's switch)
        assert!(given == all && given.contains(&IconLook { border: Tint::Accent, ..FULL }) && given.contains(&IconLook { tint: Tint::Own, ..FULL }) && given.contains(&IconLook { plate: Tint::Fixed(icon_look::DARK), ..FULL }));
        Ok(())
    })
}

/// A colour that isn't offered is the free one: that one is seen, and in its colour. One being picked is it too,
/// though it be like another.
#[test]
fn a_colour_of_the_users_is_the_free_one() -> Result<()> {
    let told = |all: Vec<(Swatch, Act, bool)>| {
        let lit: Vec<usize> = (0..all.len()).filter(|n| all[*n].2).collect();
        (lit, all.last().and_then(|last| if let Swatch::Free(is) = last.0 { is } else { None }))
    };
    let lit = |is, free| told(swatches(Swatch::Own, &[[255; 3]], is, free, |_| Act::Update, Act::Update));
    assert_eq!(lit(Tint::Own, false), (vec![0], None));
    assert_eq!(lit(Tint::Fixed(COLOURS[0]), false), (vec![3], None));
    assert_eq!(lit(Tint::Fixed([1, 2, 3]), false), (vec![9], Some(colour([1, 2, 3]))));
    assert_eq!(lit(Tint::Fixed(COLOURS[0]), true), (vec![9], Some(colour(COLOURS[0]))));
    // The accent's the same: ours, Windows', the ready ones and the free one.
    let lit = |accent, free| told(accents(&Settings { accent, ..Settings::default() }, free));
    assert_eq!((lit(Chosen::Own, false), lit(Chosen::Windows, false)), ((vec![0], None), (vec![1], None)));
    assert_eq!(lit(Chosen::Fixed(PRESETS[6]), false), (vec![8], None));
    assert_eq!(lit(Chosen::Fixed([1, 2, 3]), false), (vec![9], Some(colour([1, 2, 3]))));
    assert_eq!(lit(Chosen::Own, true), (vec![9], Some(colour(OWN))));
    Ok(())
}

/// What is offered for the bar is of that very colour on it; and what is picked is seen as the bar has it.
#[test]
fn a_colour_for_the_bar_is_seen_as_it_will_be() {
    assert_eq!(GROUNDS.map(ground), GROUNDS);
    let of = |tint| grounds(&Settings { bar_tint: tint, ..Settings::default() }, false).pop().map(|last| if let (Swatch::Free(is), .., true) = last { is } else { None });
    assert_eq!((of(Tint::Own), of(Tint::Fixed([255, 230, 0]))), (Some(None), Some(Some(colour(ground([255, 230, 0]))))));
}

/// The plates go by their order: whichever app is chosen, and whatever the look is. And under a slider or a colour
/// that is held nothing on a card is painted: its boxes and its words are the same ones.
#[test]
fn choosing_moves_the_plates_and_brings_none() -> Result<()> {
    type Painted = (Vec<(Shape, Color)>, Vec<(Pen, String, f32, f32, f32)>);
    let page = |own: &Own, picked: usize, look| {
        laid(own, Some(&app(picked)), &with(look), |plan, _| {
            let plates: Vec<_> = std::iter::once(plan).chain(parts(plan)).map(|part| (part.moving.iter().map(|m| m.knob).collect::<Vec<_>>(), part.dots.len(), part.numbers.len())).collect();
            let painted: Vec<Painted> = std::iter::once(plan).chain(parts(plan)).map(|part| (part.fills.clone(), part.words.clone())).collect();
            Ok((plates, painted))
        })
    };
    let first = page(&some(), 0, IconLook::NONE)?;
    let other = page(&some(), 7, IconLook { tint: Tint::Accent, ..FULL })?;
    assert!(first.0 == other.0 && first.0 == page(&some(), 0, FULL)?.0);
    // The page itself is never painted again; nor a card's other parts.
    assert!(first.1[0] == other.1[0]);
    let held = IconLook { tint: Tint::Fixed([200, 0, 99]), plate: Tint::Fixed([0, 99, 200]), strength: 20, round: 90, border: Tint::Fixed([7, 7, 7]), thick: 14, glow: 3, scale: 61, ..FULL };
    assert!(page(&some(), 3, FULL)?.1 == page(&some(), 3, held)?.1);
    assert!(page(&some(), 3, FULL)?.1 == page(&Own { looks: vec![(app(3), held)], ..some() }, 3, FULL)?.1);
    Ok(())
}

/// The trial's window shows whole the look of all, and then all that is about an app with a look of its own.
#[test]
fn a_trial_shows_each_half_of_the_page_at_once() -> Result<()> {
    laid(&some(), Some(&app(3)), &Settings::default(), |plan, _| {
        let (all, places) = (plan.cards[0].at, plan.icons.as_ref().unwrap());
        for high in [all.h, places.rows.1 - places.rows.0] {
            assert!(HEAD + high + EDGE <= TALL, "it takes {}", HEAD + high + EDGE);
        }
        Ok(())
    })
}

#[test]
fn a_slider_says_what_it_changes_and_only_when_it_does() {
    assert!(entries()[Sheet::ICONS].tab == Tab::Icons && entries().len() == Sheet::PAGES);
    let from = Settings::default();
    for dial in Part::ALL.map(|part| Dial::Icons(Whose::All, part)).into_iter().chain([Dial::Corners]) {
        let (least, most, _) = dial.range();
        assert!((least..=most).contains(&dial.of(&from)));
        assert!(matches!(dial.to(dial.of(&from), &from, true), Said::Nothing));
        let to = if dial.of(&from) == most { least } else { most };
        let Said::Chosen(chosen, true) = dial.to(to, &from, true) else { panic!("nothing said") };
        assert!(dial.of(&chosen) == to && chosen != from && chosen.icon_look == chosen.icon_look.within());
    }
}
