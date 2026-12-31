use super::*;
use lumbak_core::files::Search;

/// Whatever is clicked, a page keeps the same plates in the same order (`Leaf::tune` pairs them), and the
/// click made what it said.
#[test]
fn a_choice_moves_the_plates_and_brings_none() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let plan = |tab, chosen: &Settings| {
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(tab, chosen, 660.0).map(|_| plan)
    };
    for entry in entries() {
        let before = plan(entry.tab, &Settings::default())?;
        for (_, act) in &before.spots {
            let Act::Become(to) = act else { continue };
            let after = plan(entry.tab, to)?;
            assert_eq!(before.moving.len(), after.moving.len(), "{}", entry.name);
        }
    }
    Ok(())
}

/// Whatever is clicked, only what it changes is seen to change: no page comes through itself, which is a blink of all of it.
#[test]
fn no_choice_has_the_whole_page_blink() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    for look in [settings::Look::Islands, settings::Look::Base, settings::Look::Windows10] {
        // (With an order of the user's, for there to be one to put back.)
        let chosen = Settings { look, start_menu: StartMenu::Tile, order_cuts: Some((1, 1)), ..Settings::default() };
        for entry in entries() {
            let plan = |chosen: &Settings| {
                let mut plan = Plan::new(&texts, 1.0);
                plan.page(entry.tab, chosen, 660.0).map(|_| plan)
            };
            for (_, act) in &plan(&chosen)?.spots {
                let Act::Become(to) = act else { continue };
                // (And with another look what is on the small card under them, which is the only one that does.)
                if entry.tab == Tab::Style && to.look != chosen.look { continue }
                // (And with the passwords what is said of their lock, under the panel's buttons.)
                if entry.tab == Tab::Tray && to.quick_small.len() + to.quick_wide.len() > chosen.quick_small.len() + chosen.quick_wide.len() && [&to.quick_small, &to.quick_wide].iter().any(|all| all.contains(&lumbak_core::quick::Tile::Vault)) { continue }
                let mut first = plan(&chosen)?;
                first.ink();
                let mut leaf = Leaf::new(&painter, first, 660.0, 700.0)?;
                for chosen in [to, &chosen] {
                    let gone = leaf.tell(&painter, plan(chosen)?, 700.0, false)?;
                    assert!(gone.iter().all(|gone| !gone.is::<Leaf>()), "{look:?}, {}", entry.name);
                }
            }
        }
    }
    Ok(())
}

/// On a light accent the words of what is chosen are dark, and none is on lumbak's own; and while an accent is being
/// picked nothing is painted.
#[test]
fn what_is_written_on_a_light_accent_is_dark() -> Result<()> {
    use lumbak_core::accent::Accent;
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let plan = |tab, accent| {
        let mut plan = Plan { free: Some(Hue::Accent), ..Plan::new(&texts, 1.0) };
        plan.page(tab, &Settings { accent, start_menu: StartMenu::Tile, ..Settings::default() }, 660.0)?;
        plan.ink();
        Ok::<_, windows::core::Error>(plan)
    };
    let yellow = Accent::Fixed([255, 230, 0]);
    let held = |tab| -> Result<_> {
        let (one, other) = (plan(tab, Accent::Own)?, plan(tab, yellow)?);
        Ok((one.inked.len(), one.fills == other.fills && one.words == other.words && other.inked.is_empty()))
    };
    assert_eq!([held(Tab::Look)?, held(Tab::Start)?], [(0, true); 2]);
    accent::follow(yellow, true);
    // Glass, its colour (the sign of none) and the typeface; of the bar its edge, when it hides, the monitors, how big the buttons are and what doesn't fit, and how many places its edges have; where the notifications are, and on which monitors they come; the hours and the calendar; of Start the kind, its mark, where its button is and its place.
    assert_eq!([plan(Tab::Look, yellow)?.inked.len(), plan(Tab::Content, yellow)?.inked.len(), plan(Tab::Notices, yellow)?.inked.len(), plan(Tab::Clock, yellow)?.inked.len(), plan(Tab::Start, yellow)?.inked.len()], [2, 6, 2, 2, 4]);
    let start = plan(Tab::Start, yellow)?;
    let dark = accent::ink(accent::now(), accent::WORDS);
    let mark: Vec<_> = start.over.iter().filter(|(at, _)| start.inked.iter().any(|lit| lit.has(at.x, at.y))).collect();
    assert!(!mark.is_empty() && mark.iter().all(|(_, tint)| *tint == dark));
    // And a page that shows goes from one to the other, by itself.
    accent::follow(Accent::Own, true);
    let mut leaf = Leaf::new(&painter, plan(Tab::Look, Accent::Own)?, 660.0, 700.0)?;
    assert!(leaf.tell(&painter, plan(Tab::Look, yellow)?, 700.0, true)?.is_empty());
    let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 700, bottom: 700 }, PANE)?;
    window.hold(leaf.back.visual())?;
    accent::follow(yellow, true);
    let gone = leaf.tell(&painter, plan(Tab::Look, yellow)?, 700.0, false)?;
    assert!(!gone.is_empty() && gone.iter().all(|gone| !gone.is::<Leaf>()));
    Ok(())
}

/// The bar's colour is chosen where the bar has our glass, and isn't there in Windows' looks. Under the hand that picks it or
/// drags how much of it there is, nothing is painted.
#[test]
fn the_bars_colour_is_only_of_our_looks_and_follows_the_hand() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let plan = |chosen: &Settings, free| {
        let mut plan = Plan { free, ..Plan::new(&texts, 1.0) };
        plan.page(Tab::Look, chosen, 660.0).map(|_| plan)
    };
    for (look, _) in looks() {
        let plan = plan(&Settings { look, ..Settings::default() }, None)?;
        let there = [Act::Slide(Dial::Ground), Act::Free(Hue::Ground)].map(|act| plan.spots.iter().any(|(_, there)| *there == act));
        assert_eq!(there, [!look.flat(); 2], "{look:?}");
    }
    let held = |tint, bar_tint_strength| plan(&Settings { bar_tint: icon_look::Tint::Fixed(tint), bar_tint_strength, ..Settings::default() }, Some(Hue::Ground));
    let (one, other) = (held([200, 30, 60], 0)?, held([10, 90, 40], 100)?);
    assert!(one.fills == other.fills && one.words == other.words && one.over == other.over);
    assert_eq!((Dial::Ground.said(0), Dial::Ground.range()), ("0 %".into(), (0, 100, 5)));
    Ok(())
}

/// How wide the Start menu is, is only of the one of blocks (macOS has a size of its own); and of one made on a wider monitor it says no more than there is.
#[test]
fn the_start_menu_of_blocks_has_a_width() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let blocks = lumbak_core::blocks::Menu::of(lumbak_core::blocks::Style::Work.laid(), 60);
    for (look, _) in looks() {
        for (start_blocks, some) in [(Default::default(), false), (blocks.clone(), !look.flat() && look != settings::Look::Macos)] {
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(Tab::Start, &Settings { look, start_blocks, ..Settings::default() }, 660.0)?;
            assert_eq!(plan.spots.iter().any(|(_, act)| *act == Act::Slide(Dial::Wide)), some, "{look:?}");
        }
    }
    let chosen = Settings { start_blocks: blocks, ..Settings::default() };
    let (least, most, _) = Dial::Wide.range();
    assert!((7..=12).contains(&least) && most >= 12 && Dial::Wide.of(&chosen) == most);
    assert!(matches!(Dial::Wide.to(9, &chosen, true), Said::Chosen(to, true) if to.start_blocks.columns == 9 && to.start_blocks.ready() == chosen.start_blocks.ready()));
    // (And for somebody to look at.)
    if std::env::var_os("LUMBAK_SHOTS").is_some() {
        accent::tell(&painter, &Settings::default(), true)?;
        let page = entries().iter().position(|e| e.tab == Tab::Start).unwrap_or_default();
        let doing = Doing::new();
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let _body = Body::new(&painter, &window, (page, None, &doing), &chosen)?;
        lumbak_compose::shot_of(&window, 700)?.keep("wide-settings").map_err(windows::core::Error::from)?;
    }
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): the page with nothing chosen, one of the ready ones, one picked, and in one of
/// Windows' looks.
#[test]
fn how_the_bars_colour_is_chosen() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    accent::tell(&painter, &Settings::default(), true)?;
    let page = entries().iter().position(|e| e.tab == Tab::Look).unwrap_or_default();
    let fixed = icon_look::Tint::Fixed;
    for (name, look, bar_tint, bar_tint_strength) in [("auto", settings::Look::Islands, icon_look::Tint::Own, 50), ("blue", settings::Look::Base, fixed([16, 38, 92]), 85), ("picked", settings::Look::Islands, fixed([255, 230, 0]), 100), ("ten", settings::Look::Windows10, fixed([0; 3]), 100)] {
        let doing = Doing::new();
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let _body = Body::new(&painter, &window, (page, None, &doing), &Settings { look, bar_tint, bar_tint_strength, ..Settings::default() })?;
        lumbak_compose::shot_of(&window, 700)?.keep(&format!("ground-page-{name}")).map_err(windows::core::Error::from)?;
    }
    Ok(())
}

/// Each kind of Start menu wakes what it has, and a click there changes that one thing.
#[test]
fn the_start_page_wakes_what_the_kind_has() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    // The three cards, and: the marks and their colours, only of a tile; the two ends of the apps, of any button; the two places and the key; the parts (the greeting is
    // only the pill's).
    for (start_menu, awake) in [(StartMenu::Tile, 6 + 9 + 2 + 2 + 1 + 5 + 3), (StartMenu::Pill, 2 + 1 + 6 + 3), (StartMenu::Windows, 2)] {
        let chosen = Settings { start_menu, ..Settings::default() };
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(Tab::Start, &chosen, 660.0)?;
        assert_eq!(plan.spots.len(), 3 + awake, "{start_menu:?}");
        // (One of the two places is the one there is, and one of the two ends; and one of the marks, and one of their colours.)
        let others = plan.spots.iter().filter(|(_, act)| *act != Act::Become(chosen.clone())).count();
        assert_eq!(others, 2 + awake - match start_menu { StartMenu::Tile => 4, StartMenu::Pill | StartMenu::Windows => 1 });
    }
    Ok(())
}

/// In macOS' look the two buttons are circles at the left, the close one first; and the names go on under the search, all in
/// the window and none over another.
#[test]
fn as_macos_the_buttons_are_at_the_left() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let mut open = None;
    let chosen = |look| Settings { look, ..Settings::default() };
    TRIAL.store(true, Relaxed);
    Sheet::open(&mut open, &engine, &painter, &chosen(settings::Look::Islands), RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, 0)?;
    let sheet = open.as_mut().unwrap();
    let middle = |at: Shape| (at.x + at.w / 2.0, at.y + at.h / 2.0);
    let (x, _) = middle(sheet.body.top(1));
    assert!(x > sheet.body.size.0 / 2.0);
    sheet.tell(&painter, &chosen(settings::Look::Macos))?;
    let body = &sheet.body;
    let (close, less) = (middle(body.top(1)), middle(body.top(0)));
    assert!(close.0 < less.0 && less.0 < body.px(SIDE));
    assert!(body.at(close.0, close.1) == Some(Place::Top(1)) && body.at(less.0, less.1) == Some(Place::Top(0)));
    let mut under = seek::place(body.scale, true);
    for n in 0..Sheet::PAGES {
        let at = item(n, body.scale, true);
        assert!(at.y >= under.y + under.h && at.y + at.h < body.size.1, "{n}");
        under = at;
    }
    sheet.tell(&painter, &chosen(settings::Look::Islands))?;
    assert!(!sheet.body.mac && !matches!(sheet.body.at(close.0, close.1), Some(Place::Top(_))));
    Ok(())
}

/// The pages that are otherwise with macOS' look, to look at (`LUMBAK_SHOTS`).
#[test]
fn what_macos_has_can_be_seen() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    accent::tell(&painter, &Settings::default(), true)?;
    for (name, tab) in [("style", Tab::Style), ("look", Tab::Look), ("content", Tab::Content), ("start", Tab::Start), ("switcher", Tab::Switcher), ("clock", Tab::Clock), ("tray", Tab::Tray), ("notices", Tab::Notices), ("widgets", Tab::Widgets)] {
        let (page, doing) = (entries().iter().position(|e| e.tab == tab).unwrap_or_default(), Doing::new());
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1400 }, PANE)?;
        let _body = Body::new(&painter, &window, (page, None, &doing), &Settings { look: settings::Look::Macos, ..Settings::default() })?;
        lumbak_compose::shot_of(&window, 700)?.keep(&format!("mac-page-{name}")).map_err(windows::core::Error::from)?;
    }
    Ok(())
}

/// Where the Start button is, to look at (`LUMBAK_SHOTS`): on a bar below, at a side, with Windows' own Start, and asleep.
#[test]
fn where_the_start_button_is_can_be_seen() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    accent::tell(&painter, &Settings::default(), true)?;
    let page = entries().iter().position(|e| e.tab == Tab::Start).unwrap_or_default();
    let own = Settings { start_menu: StartMenu::Tile, ..Settings::default() };
    for (name, chosen) in [
        ("below", own.clone()),
        ("side", Settings { position: Edge::Left, start_side: StartSide::End, ..own.clone() }),
        ("windows", Settings { start_menu: StartMenu::Windows, ..own.clone() }),
        ("ten", Settings { look: settings::Look::Windows10, ..own }),
    ] {
        let doing = Doing::new();
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let _body = Body::new(&painter, &window, (page, None, &doing), &chosen)?;
        lumbak_compose::shot_of(&window, 700)?.keep(&format!("start-settings-{name}")).map_err(windows::core::Error::from)?;
    }
    Ok(())
}

/// Each folder of the search has its way out, which takes only that one; and hidden files are asked about once there is one.
#[test]
fn the_folders_of_the_search_come_and_go() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let search = Search { folders: vec![r"D:\".into(), r"C:\Made up\Work".into()], leave_out: vec![r"D:\Old".into()], ..Search::default() };
    let chosen = Settings { start_menu: StartMenu::Tile, search: search.clone(), ..Settings::default() };
    let mut plan = Plan::new(&texts, 1.0);
    plan.page(Tab::Start, &chosen, 660.0)?;
    let to: Vec<Search> = plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to.search.clone()) } else { None }).filter(|to| *to != search).collect();
    assert_eq!(to, [
        Search { folders: vec![r"C:\Made up\Work".into()], ..search.clone() },
        Search { folders: vec![r"D:\".into()], ..search.clone() },
        Search { leave_out: Vec::new(), ..search.clone() },
        Search { hidden: true, ..search.clone() },
        Search { windows: false, ..search },
    ]);
    let asks = plan.spots.iter().filter_map(|(_, act)| if let Act::Icons(own_icons::Ask::Folder(out)) = act { Some(*out) } else { None }).collect::<Vec<_>>();
    assert_eq!(asks, [false, true]);
    Ok(())
}

/// The group of the search, to look at (`LUMBAK_SHOTS`).
#[test]
fn the_search_group_can_be_seen() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let page = entries().iter().position(|e| e.tab == Tab::Start).unwrap();
    let search = Search { folders: vec![r"D:\".into(), r"C:\Made up\A folder with a name that is long\And another in it\That is not short\Work".into()], leave_out: vec![r"D:\Old".into()], ..Search::default() };
    for (name, start_menu) in [("own", StartMenu::Tile), ("windows", StartMenu::Windows)] {
        let doing = Doing::new();
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let mut body = Body::new(&painter, &window, (page, None, &doing), &Settings { start_menu, search: search.clone(), ..Settings::default() })?;
        body.roll(9999.0)?;
        lumbak_compose::shot_of(&window, 700)?.keep(&format!("search-page-{name}")).map_err(windows::core::Error::from)?;
    }
    Ok(())
}

fn a_mailbox() -> Vec<lumbak_core::mail::Mailbox> { lumbak_core::mail::Mailbox::of("ana@example.com", "").into_iter().collect() }

/// The notifications' page, to look at (`LUMBAK_SHOTS`): with a mailbox there is more of it.
#[test]
fn the_notifications_page_can_be_seen() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let page = entries().iter().position(|e| e.tab == Tab::Notices).unwrap();
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let doing = Doing::new();
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let _body = Body::new(&painter, &window, (page, None, &doing), &Settings { mail_boxes: a_mailbox(), ..Settings::default() })?;
        lumbak_compose::shot_of(&window, 700)?.keep(&format!("notices-page-{language:?}")).map_err(windows::core::Error::from)?;
    }
    Ok(())
}

/// Windows' pins go with the pins: without those there is nothing to choose, but in Windows' looks, which always have them.
#[test]
fn windows_pins_can_be_chosen_where_there_are_pins() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let offered = |look, start_pins| -> Result<bool> {
        let chosen = Settings { look, start_pins, ..Settings::default() };
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(Tab::Start, &chosen, 660.0)?;
        Ok(plan.spots.iter().any(|(_, act)| *act == Act::Become(Settings { start_windows: false, ..chosen.clone() })))
    };
    let (islands, ten) = (settings::Look::Islands, settings::Look::Windows10);
    assert_eq!([offered(islands, true)?, offered(islands, false)?, offered(ten, false)?], [true, false, true]);
    Ok(())
}

/// In Windows' looks what they don't read takes no click, and all that they read does.
#[test]
fn what_a_look_does_not_read_is_asleep() -> Result<()> {
    [settings::Look::Windows10, settings::Look::Windows81, settings::Look::Windows7, settings::Look::WindowsVista].into_iter().try_for_each(asleep_in)
}

/// And Base reads all that Islands does, whatever is chosen: every page offers the same clicks.
#[test]
fn base_has_all_the_options_of_the_islands() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let clicks = |tab, look| -> Result<Vec<Act>> {
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(tab, &Settings { look, ..Settings::default() }, 660.0)?;
        // (As if all were of one look.)
        Ok(plan.spots.into_iter().map(|(_, act)| if let Act::Become(to) = act { Act::Become(Settings { look: settings::Look::Islands, ..to }) } else { act }).collect())
    };
    for entry in entries() {
        let (islands, base) = (clicks(entry.tab, settings::Look::Islands)?, clicks(entry.tab, settings::Look::Base)?);
        assert!(islands == base, "{}", entry.name);
    }
    // Each look offered is one click.
    let mut plan = Plan::new(&texts, 1.0);
    plan.page(Tab::Style, &Settings::default(), 660.0)?;
    let cards: Vec<_> = plan.spots.iter().filter(|(_, act)| matches!(act, Act::Become(_))).collect();
    assert!(looks().iter().zip(cards).all(|((look, _), (_, act))| matches!(act, Act::Become(to) if to.look == *look)));
    Ok(())
}

/// And macOS', whose two bars have their parts where they are, with a button in the Dock and the calendar with the clock.
#[test]
fn what_macos_does_not_read_is_asleep() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let from = Settings { look: settings::Look::Macos, start_menu: StartMenu::Pill, ..Settings::default() };
    for entry in entries().into_iter().filter(|e| e.tab != Tab::Style) {
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(entry.tab, &from, 660.0)?;
        for to in plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }) {
            let asleep = |s: &Settings| (s.window_marks, s.app_names, s.clock_in_status, s.calendar_on_clock, s.start_place, s.start_side, s.start_greeting);
            assert!(asleep(to) == asleep(&from) && to.position != Edge::Top, "{}", entry.name);
        }
    }
    Ok(())
}

fn asleep_in(look: settings::Look) -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let mut order = Settings::default().order;
    order.reverse();
    let from = Settings { look, order, ..Settings::default() };
    let mut read = from.clone();
    for entry in entries().into_iter().filter(|e| e.tab != Tab::Style) {
        let mut doing = Doing::new();
        doing.unfold(Some(Of::Widget(Widget::Load)));
        let mut plan = Plan { doing: Some(&doing), ..Plan::new(&texts, 1.0) };
        plan.page(entry.tab, &from, 660.0)?;
        for (_, act) in &plan.spots {
            // (The icons, the widgets' cards, the AI accounts and the updater's button are every look's.)
            if matches!(act, Act::Icons(_) | Act::Pick(_) | Act::Fold(_) | Act::Languages | Act::Update | Act::Restart | Act::Themes | Act::Arrange | Act::Stow | Act::Latest(_) | Act::Admin | Act::Carry(_) | Act::Free(..) | Act::Ai(_) | Act::Slide(Dial::Icons(..))) {
                continue;
            }
            let Act::Become(to) = act else { panic!("{}: the corners", entry.name) };
            let asleep = |s: &Settings| ((s.islands_glass, s.pointer_light), (s.corners, s.overflow), (s.quiet_banners, s.pill_media, s.pill_waves, s.pill_artist), s.window_marks, (s.clock_date, s.calendar_on_clock, s.clock_in_status, s.notifications), (s.start_menu, s.start_icon, s.start_place, s.start_side, s.start_key), (s.start_pins, s.start_user, s.start_power, s.start_greeting), (s.order, s.lock_bar), s.resume_apps);
            assert!(asleep(to) == asleep(&from), "{}", entry.name);
            // What a click would change, all together.
            read.screens = if to.screens != from.screens { to.screens } else { read.screens };
            read.alt_tab = if to.alt_tab != from.alt_tab { to.alt_tab } else { read.alt_tab };
            read.load_look = if to.load_look != from.load_look { to.load_look } else { read.load_look };
            read.load_values = if to.load_values != from.load_values { to.load_values.clone() } else { read.load_values };
            read.widgets.retain(|w| to.has(*w)); // (each has its own switch)
            read.hide_automatically |= to.hide_automatically;
            read.apps_by_monitor |= to.apps_by_monitor;
            read.clock_seconds |= to.clock_seconds;
            read.load_history &= to.load_history;
            read.drag_previews &= to.drag_previews;
        }
    }
    assert!(read.screens != from.screens && read.alt_tab != from.alt_tab && read.load_look != from.load_look && read.load_values != from.load_values);
    assert!(read.hide_automatically && read.apps_by_monitor && read.clock_seconds && read.widgets.is_empty() && !read.load_history && !read.drag_previews);
    Ok(())
}

/// Working with administrators' windows has its switch only where there is something to turn on, whatever it says.
#[test]
fn administrators_windows_have_a_switch_only_for_who_can_use_it() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    for stand in [Stand::Hidden, Stand::Off, Stand::On, Stand::Asking(true), Stand::Asking(false), Stand::Old, Stand::Stale, Stand::Failed] {
        crate::program::admin::stands(stand);
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(Tab::System, &Settings::default(), 660.0)?;
        assert_eq!(plan.spots.iter().filter(|(_, act)| *act == Act::Admin).count(), (stand != Stand::Hidden) as usize, "{stand:?}");
    }
    crate::program::admin::stands(Stand::Hidden);
    Ok(())
}

/// With one bar there is nothing to share out: that switch takes no click.
#[test]
fn each_monitors_own_windows_sleep_with_one_bar() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let offered = |screens| -> Result<bool> {
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(Tab::Content, &Settings { screens, ..Settings::default() }, 660.0)?;
        Ok(plan.spots.iter().any(|(_, act)| matches!(act, Act::Become(to) if to.apps_by_monitor)))
    };
    assert_eq!([offered(settings::Screens::All)?, offered(settings::Screens::MainOnly)?], [true, false]);
    Ok(())
}

/// Every text has the room it takes, with the window's own letters (in whole px, as it has them), in each language.
#[test]
fn no_text_is_cut() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [(19.0, 600), (13.0, 600), (13.0, 400), (GLYPH, 400), (12.0, 600), (13.0, 600), (13.0, 400)].map(|(size, weight)| Text::new(&painter, size, weight, WHITE).unwrap());
    let mut cut = Vec::new();
    for (language, look) in crate::lang::measured().into_iter().flat_map(|l| [settings::Look::Islands, settings::Look::Base, settings::Look::Macos, settings::Look::Windows10, settings::Look::Windows81].map(|look| (l.0, look))) {
        crate::lang::choose(language);
        for entry in entries() {
            let mut plan = Plan::new(&texts, 1.0);
            plan.word(Pen::Dim, entry.about, 0.0, 0.0, SIZE.0 - SIDE - CORNER - 2.0 * TOP.0 - 2.0 * EDGE)?;
            plan.word(Pen::Face, entry.name, 0.0, 0.0, SIDE - 24.0 - 48.0)?;
            plan.page(entry.tab, &Settings { look, ..Settings::default() }, SIZE.0 - SIDE)?;
            plan.page(entry.tab, &Settings { look, clock_in_status: true, notifications: settings::News::Clock, mail_boxes: a_mailbox(), ..Settings::default() }, SIZE.0 - SIDE)?;
            for told in [carry::Told::Kept, carry::Told::NotKept, carry::Told::Brought, carry::Told::Back, carry::Told::NotRead, carry::Told::NotOurs, carry::Told::Reported, carry::Told::NotReported] {
                if entry.tab == Tab::System {
                    carry::tells(told, Some(""));
                    plan.page(entry.tab, &Settings { look, ..Settings::default() }, SIZE.0 - SIDE)?;
                }
            }
            for told in [crate::acts::bar_pins::Told::Brought(0), crate::acts::bar_pins::Told::Brought(1), crate::acts::bar_pins::Told::Brought(88), crate::acts::bar_pins::Told::NotRead].into_iter().filter(|_| entry.tab == Tab::Content) {
                crate::acts::bar_pins::tells(told);
                plan.page(entry.tab, &Settings { look, ..Settings::default() }, SIZE.0 - SIDE)?;
            }
            for (pen, what, _, _, room) in &plan.words {
                let wide = plan.wide(*pen, what)?;
                if !crate::lang::fits(what, wide, *room) {
                    cut.push(format!("{} px in {room}: {what}", wide.round()));
                }
            }
        }
    }
    cut.sort();
    cut.dedup();
    assert!(cut.is_empty(), "{}", cut.join("\n"));
    Ok(())
}

/// The options of our Alt+Tab take a click only when it is ours that comes up: then each does what it says.
#[test]
fn the_switchers_options_sleep_with_windows_own() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    let clicks = |chosen: &Settings| -> Result<Vec<Settings>> {
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(Tab::Switcher, chosen, 660.0)?;
        Ok(plan.spots.into_iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }).collect())
    };
    // (And the task view's two and the charms' one, whoever's Alt+Tab is.)
    let made = clicks(&Settings::default())?;
    assert_eq!(made.len(), 5 + 2 + 1, "only the kinds");
    assert_eq!([made[5].win_tab, made[6].win_tab], [WinTab::Lumbak, WinTab::Windows]);
    assert!(!made[7].charms && made[6].charms);
    let ours = Settings { alt_tab: AltTab::Icons, ..Settings::default() };
    let own = |s: &Settings| (s.alt_tab_keys, s.alt_tab_search, s.alt_tab_minimized, s.alt_tab_here, s.alt_tab_apps, s.alt_tab_size, s.alt_tab_behind, s.alt_tab_docked);
    let made = clicks(&ours)?;
    assert_eq!(made.len(), 5 + 7 + 3 + 2 + 1);
    // Seven switches and the two other sizes: nine ways of being another, each once.
    let others: Vec<_> = made[5..].iter().map(own).filter(|o| *o != own(&ours)).collect();
    assert!(others.len() == 9 && others.iter().enumerate().all(|(n, o)| !others[..n].contains(o)));
    Ok(())
}

/// A page is its parts one under another: no card of rows is over another.
#[test]
fn the_parts_of_a_page_stand_one_under_another() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
    for entry in entries() {
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(entry.tab, &Settings::default(), 660.0)?;
        let cards: Vec<Shape> = plan.fills.iter().filter(|(s, _)| s.r == 16.0).map(|(s, _)| *s).collect();
        for pair in cards.windows(2) {
            assert!(pair[1].y >= pair[0].y + pair[0].h, "{}", entry.name);
        }
    }
    Ok(())
}
