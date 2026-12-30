use super::*;
use super::options::values;

const LOAD: Option<Of> = Some(Of::Widget(Widget::Load));

/// The page for those settings with that card unfolded, and the window's own letters.
fn laid<T>(chosen: &Settings, unfolded: Option<Of>, with: impl FnOnce(&Plan) -> Result<T>) -> Result<T> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = letters(&painter);
    let mut doing = Doing::new();
    doing.unfold(unfolded);
    let mut plan = Plan { doing: Some(&doing), ..Plan::new(&texts, 1.0) };
    plan.page(Tab::Widgets, chosen, SIZE.0 - SIDE)?;
    with(&plan)
}

/// The heads, and the rows of the one unfolded.
fn parts<'p>(plan: &'p Plan) -> impl Iterator<Item = &'p Plan<'p>> {
    plan.widgets.iter().flat_map(|card| std::iter::once(&card.head).chain(card.rows.iter().flatten().map(|part| &part.plan)))
}

/// What a click on each choice of the page leaves, with the load's card unfolded. (The first is the widget's own switch.)
fn choices(chosen: &Settings) -> Vec<Settings> {
    // (But the buttons at the end of a value: `a_value_leaves_the_bar_and_stays_in_the_history`.)
    let more = |to: &Settings| to.load_panel == chosen.load_panel;
    laid(chosen, LOAD, |plan| Ok(plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to.clone()) } else { None }).filter(more).collect())).unwrap()
}

fn click(chosen: &Settings, n: usize) -> Settings {
    choices(chosen).swap_remove(n)
}

fn off() -> Settings {
    Settings { widgets: Vec::new(), ..Settings::default() }
}

#[test]
fn the_page_is_where_the_window_looks_for_it() {
    assert!(entries()[Sheet::WIDGETS].tab == Tab::Widgets && entries()[Sheet::LUMBI].tab == Tab::Lumbi);
    assert!(entries()[Sheet::SYSTEM].tab == Tab::System);
}

/// Nothing folds there, and off only its switch takes a click.
#[test]
fn lumbi_has_a_page_of_its_own_always_open() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = letters(&painter);
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        for on in [false, true] {
            let chosen = Settings { widgets: if on { vec![Widget::Lumbi] } else { Vec::new() }, ..Settings::default() };
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(Tab::Lumbi, &chosen, SIZE.0 - SIDE)?;
            assert!(plan.widgets.iter().map(|card| (card.of, card.rows.is_some())).eq([(Of::Widget(Widget::Lumbi), true), (Of::Voice, true), (Of::Mind, true)]));
            assert!(!plan.spots.iter().any(|(_, act)| matches!(act, Act::Fold(_))) && (plan.spots.len() > 1) == on);
            for (pen, what, _, _, room) in parts(&plan).flat_map(|part| &part.words) { assert!(crate::lang::fits(what, plan.wide(*pen, what)?, *room), "{what}"); }
        }
    }
    Ok(())
}

#[test]
fn a_widget_is_turned_off_and_on_by_its_switch() {
    assert_eq!(click(&Settings::default(), 0), off());
    assert_eq!(click(&off(), 0), Settings::default());
}

#[test]
fn off_only_its_switch_takes_a_click_and_nothing_moves() -> Result<()> {
    // (Its words are those it had, in the same places: some in a dimmer pen.)
    for unfolded in [None, LOAD] {
        let places = |chosen: &Settings| laid(chosen, unfolded, |plan| {
            let words: Vec<_> = parts(plan).flat_map(|part| &part.words).map(|(_, what, x, y, _)| (what.clone(), *x, *y)).collect();
            let plates: Vec<_> = parts(plan).flat_map(|part| &part.moving).map(|m| (m.at.y, m.at.w, m.knob)).collect();
            Ok((words, plates, plan.widgets.iter().map(|card| card.at).collect::<Vec<_>>()))
        });
        assert!(places(&off())? == places(&Settings::default())?);
    }
    assert_eq!(choices(&off()).len(), Widget::OFFERED.len());
    Ok(())
}

#[test]
fn folded_there_is_its_head_to_click_besides_its_switch() -> Result<()> {
    laid(&Settings::default(), None, |plan| {
        assert_eq!(plan.spots.len(), 2 * Widget::OFFERED.len());
        for (card, spots) in plan.widgets.iter().zip(plan.spots.chunks(2)) {
            // The switch first, which is over the head; and the head is all of the card.
            assert!(matches!(spots[0].1, Act::Become(_)) && spots[1].1 == Act::Fold(card.of));
            assert!(spots[1].0 == card.at && card.rows.is_none());
        }
        Ok(())
    })
}

#[test]
fn a_click_on_a_head_unfolds_that_card_and_folds_the_one_that_was() -> Result<()> {
    for on in Widget::OFFERED.map(Of::Widget) {
        assert_eq!(after(Some(on), on), None);
        for from in Widget::OFFERED.map(|w| Some(Of::Widget(w))).into_iter().chain([None]).filter(|from| *from != Some(on)) {
            assert_eq!(after(from, on), Some(on));
        }
        laid(&Settings::default(), Some(on), |plan| {
            assert!(plan.widgets.iter().all(|card| card.rows.is_some() == (card.of == on)));
            assert!(plan.widgets.windows(2).all(|two| two[1].at.y > two[0].at.y + two[0].at.h));
            Ok(())
        })?;
    }
    Ok(())
}

/// The card there is grows and shrinks, and its head is the same one: nothing of it comes through another.
#[test]
fn a_card_that_folds_goes_there_and_only_its_rows_come_and_leave() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = letters(&painter);
    let mut doing = [Doing::new(), Doing::new()];
    doing[1].unfold(LOAD);
    let page = |unfolded: Option<Of>, chosen: &Settings| {
        let mut plan = Plan { doing: Some(&doing[unfolded.is_some() as usize]), ..Plan::new(&texts, 1.0) };
        plan.page(Tab::Widgets, chosen, SIZE.0 - SIDE).map(|end| (plan, end))
    };
    let (plan, end) = page(None, &Settings::default())?;
    let mut leaf = Leaf::new(&painter, plan, SIZE.0 - SIDE, end)?;
    let head = leaf.widgets[0].head.back.visual().clone();
    // (Unfolded, off with its rows asleep, folded: how high it is, and how many things leave. Asleep, the two rows of
    // tiles and the one of the rest come through what they were; the heading says the same.)
    for (unfolded, chosen, leaves) in [(LOAD, Settings::default(), 0), (LOAD, off(), 3), (None, off(), 1)] {
        let (plan, end) = page(unfolded, &chosen)?;
        let at = plan.widgets[0].at;
        assert_eq!(leaf.tell(&painter, plan, end, false)?.len(), leaves);
        let card = &leaf.widgets[0];
        assert!(card.ground.to() == at && card.rows.is_some() == unfolded.is_some() && *card.head.back.visual() == head);
        assert_eq!(at.h > TITLE, unfolded.is_some());
    }
    Ok(())
}

#[test]
fn with_no_value_chosen_it_says_why_it_is_not_there() -> Result<()> {
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let says = |chosen: &Settings| laid(chosen, LOAD, |plan| {
            for (pen, what, _, _, room) in parts(plan).flat_map(|part| &part.words) {
                assert!(crate::lang::fits(what, plan.wide(*pen, what)?, *room), "{what}");
            }
            Ok(plan.widgets[0].head.words.iter().any(|w| Some(&w.1[..]) == lacks(Widget::Load, &Settings { load_values: Vec::new(), ..Settings::default() }, |_| false)))
        });
        let none = Settings { load_values: Vec::new(), ..Settings::default() };
        assert_eq!([says(&none)?, says(&Settings::default())?, says(&Settings { widgets: Vec::new(), ..none })?], [true, false, false]);
    }
    Ok(())
}

const AI: Option<Of> = Some(Of::Widget(Widget::Ai));

pub(super) fn with(ids: &[&str]) -> Settings {
    Settings { widgets: vec![Widget::Ai], ai_providers: ids.iter().filter_map(|id| Ai::of(id)).collect(), ..Settings::default() }
}

/// The AI's card, unfolded, with that being done in it: its parts' names, what can be clicked, and all its words. They
/// all fit.
fn card(chosen: &Settings, doing: &Doing) -> Result<(Vec<String>, Vec<Act>, Vec<String>)> {
    card_of(Of::Widget(Widget::Ai), chosen, doing).map(|(parts, acts, words, _)| (parts, acts, words))
}

type Card = (Vec<String>, Vec<Act>, Vec<String>, f32);

/// And any widget's, with how high it is under its head.
pub(super) fn card_of(of: Of, chosen: &Settings, doing: &Doing) -> Result<Card> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = letters(&painter);
    let w = SIZE.0 - SIDE - 2.0 * EDGE;
    let mut parts = Plan { doing: Some(doing), ..Plan::new(&texts, 1.0) }.options(of, w, chosen)?;
    let mut end = 0.0;
    for part in &parts {
        assert_eq!(part.y, end, "{}", part.key);
        end += part.h;
        for (pen, what, x, y, room) in &part.plan.words {
            assert!(crate::lang::fits(what, part.plan.wide(*pen, what)?, room.min(w - x)) && *y >= 0.0 && *y < part.h, "{what}");
        }
    }
    let acts = parts.iter_mut().flat_map(|part| part.plan.spots.drain(..)).map(|spot| spot.1).collect();
    let words = parts.iter().flat_map(|part| &part.plan.words).map(|word| word.1.clone()).collect();
    Ok((parts.into_iter().map(|part| part.key).collect(), acts, words, end))
}

fn doing(change: impl FnOnce(&mut Doing)) -> Doing {
    let mut doing = Doing::new();
    doing.unfold(AI);
    change(&mut doing);
    doing
}

/// The bar's card has what is of the bar, and the way to the accounts, which is there also with the widget off.
#[test]
fn the_ai_card_chooses_who_is_on_the_pill_and_leads_to_the_accounts() -> Result<()> {
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let chosen = with(&["claude_cli", "codex_local", "cursor", "copilot", "zed"]);
        let (parts, acts, words) = card(&chosen, &doing(|_| {}))?;
        assert_eq!(parts, ["accounts", "pill", "pill 0", "pill 1", "air", "shown"]);
        assert!(acts[0] == Act::Ai(Ask::Accounts) && words.iter().any(|w| w.starts_with("Claude, Codex")));
        let all: Vec<&Settings> = acts.iter().filter_map(|act| if let Act::Become(to) = act { Some(to) } else { None }).collect();
        // A tile for each, that takes it off the pill; the fifth, with the pill full, changes nothing. Then the looks.
        assert_eq!(all.len(), 5 + 4 + 1);
        assert!(all[0].ai_panel == [Ai::CLAUDE] && all[1].ai_panel == [Ai::CODEX] && *all[4] == chosen);
        assert_eq!((all[6].ai_look, all[8].ai_shows), (ValueLook::Rings, AiShows::Left));
        assert!(all[9].ai_pace && !chosen.ai_pace);
        // Off, that is all that takes a click. With one there is nothing to choose, and with none one starts there.
        assert!(card(&Settings { widgets: Vec::new(), ..chosen }, &doing(|_| {}))?.1 == [Act::Ai(Ask::Accounts)]);
        assert_eq!(card(&with(&["zed"]), &doing(|_| {}))?.0, ["accounts", "shown"]);
        assert!(card(&with(&[]), &doing(|_| {}))?.2.iter().any(|w| w == connect()));
        // However many, their names have room.
        card(&Settings { ai_providers: Ai::all().collect(), ..with(&[]) }, &doing(|_| {}))?;
    }
    Ok(())
}

#[test]
fn the_ai_card_says_why_there_is_nothing_on_the_bar() {
    let says = |ids: &[&str], out: fn(Ai) -> bool| lacks(Widget::Ai, &with(ids), out).is_some();
    assert_eq!([says(&["claude_cli"], |_| false), says(&[], |_| false), says(&["claude_cli", "zed"], |ai| ai == Ai::CLAUDE), says(&["zed"], |_| true)], [false, true, false, true]);
}

#[test]
fn a_value_of_the_load_comes_and_goes_in_its_place() {
    let some = click(&click(&Settings { load_values: vec![Load::Vram], ..Settings::default() }, 2), 1);
    assert_eq!(some.load_values, [Load::Cpu, Load::Ram, Load::Vram]);
    assert_eq!(click(&some, 2).load_values, [Load::Cpu, Load::Vram]);
    // Every value has its tile, and from the last up they still end in their order.
    let (none, tiles) = (Settings { load_values: Vec::new(), ..Settings::default() }, values().len());
    let all = (0..tiles).rev().fold(none, |chosen, n| click(&chosen, 1 + n));
    assert_eq!(all.load_values, Load::ALL.map(|l| l.0));
    // The network is one, both ways of it; and one way alone, which only the file can say, goes with it.
    assert_eq!(click(&all, tiles).load_values, [Load::Cpu, Load::Ram, Load::Gpu, Load::Vram, Load::Disk]);
    assert!(click(&Settings { load_values: vec![Load::Up], ..Settings::default() }, tiles).load_values.is_empty());
    // With the disk on, which drives it is comes after them: Windows' or all.
    assert_eq!([1, 2].map(|n| click(&all, tiles + n).load_disks), [LoadDisks::Windows, LoadDisks::All]);
    assert_eq!(click(&click(&all, tiles + 2), tiles + 1).load_disks, LoadDisks::Windows);
}

/// Each value that is on has a button of its own, over its tile, that takes it off the bar and back; the last there has none.
#[test]
fn a_value_leaves_the_bar_and_stays_in_the_history() {
    let turns = |chosen: &Settings| -> Vec<Settings> {
        laid(chosen, LOAD, |plan| Ok(plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to.clone()) } else { None }).filter(|to| to.load_panel != chosen.load_panel).collect())).unwrap()
    };
    let all = Settings { load_values: vec![Load::Cpu, Load::Ram, Load::Down, Load::Up], ..Settings::default() };
    let to = turns(&all);
    assert_eq!(to.iter().map(|s| s.load_pill().len()).collect::<Vec<_>>(), [3, 3, 2]);
    let one = &turns(&to[2])[0];
    assert_eq!((one.load_pill(), &one.load_values), (vec![Load::Ram], &all.load_values));
    assert_eq!(turns(one).iter().map(|s| s.load_pill()).collect::<Vec<_>>(), [vec![Load::Cpu, Load::Ram], vec![Load::Ram, Load::Down, Load::Up]]);
    assert!(turns(&Settings { load_history: false, ..all }).is_empty(), "with no history there is nowhere else to see it");
}

/// The row of the drives is there only while the disk is, and the card is as much higher.
#[test]
fn what_depends_on_the_disk_comes_and_goes_with_it() -> Result<()> {
    for language in [Language::Es, Language::En] {
        crate::lang::choose(language);
        let of = |load_values: &[Load]| card_of(Of::Widget(Widget::Load), &Settings { load_values: load_values.to_vec(), ..Settings::default() }, &doing(|_| {}));
        let ((with, _, _, high), (without, _, _, low)) = (of(&[Load::Disk])?, of(&[Load::Cpu])?);
        assert_eq!((with, high), (["values", "values 0", "values 1", "air", "drives", "shown"].map(String::from).into(), low + ROW));
        assert_eq!(without, ["values", "values 0", "values 1", "air", "shown"]);
    }
    Ok(())
}

/// Every option of the peripherals does what it says, in every language, and off it takes no click.
#[test]
fn the_peripherals_card_changes_each_of_its_settings() -> Result<()> {
    let chosen = Settings { widgets: vec![Widget::Devices], ..Settings::default() };
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let (parts, acts, ..) = card_of(Of::Widget(Widget::Devices), &chosen, &doing(|_| {}))?;
        assert_eq!(parts, ["kinds", "kinds 0", "kinds 1", "air", "shown"]);
        let to: Vec<Settings> = acts.into_iter().filter_map(|act| if let Act::Become(to) = act { Some(to) } else { None }).collect();
        assert_eq!(to.len(), 5 + 4 + 1 + 3 + 1);
        assert_eq!(to[0].devices_kinds, Kind::ALL.map(|k| k.0)[1..]);
        assert_eq!([5, 6, 7, 8].map(|n| to[n].devices_many), [1, 2, 3, 4]);
        assert!(!to[9].devices_numbers && to[13].devices_only_low);
        assert_eq!([10, 11, 12].map(|n| to[n].devices_low), [10, 20, 30]);
    }
    assert!(card_of(Of::Widget(Widget::Devices), &Settings { widgets: Vec::new(), ..chosen.clone() }, &doing(|_| {}))?.1.is_empty());
    assert!(lacks(Widget::Devices, &Settings { devices_kinds: Vec::new(), ..chosen }, |_| false).is_some());
    Ok(())
}

#[test]
fn the_calls_card_has_the_time_always_or_not() -> Result<()> {
    let chosen = Settings { widgets: vec![Widget::Talk], ..Settings::default() };
    let (parts, acts, ..) = card_of(Of::Widget(Widget::Talk), &chosen, &doing(|_| {}))?;
    assert_eq!(parts, ["shown", "hint"]);
    assert!(!chosen.talk_time && matches!(&acts[..], [Act::Become(to)] if to.talk_time));
    assert!(card_of(Of::Widget(Widget::Talk), &Settings { widgets: Vec::new(), ..chosen }, &doing(|_| {}))?.1.is_empty());
    Ok(())
}

/// How the values are told: the load has one way more than the plans.
#[test]
fn the_load_can_be_told_with_charts_and_the_plans_not() -> Result<()> {
    let looks = |widget, look: fn(&Settings) -> ValueLook| -> Result<bool> {
        let (_, acts, ..) = card_of(Of::Widget(widget), &Settings { widgets: vec![widget], ..Settings::default() }, &doing(|_| {}))?;
        Ok(acts.iter().any(|act| matches!(act, Act::Become(to) if look(to) == ValueLook::Charts)))
    };
    assert!(looks(Widget::Load, |s| s.load_look)? && !looks(Widget::Ai, |s| s.ai_look)?);
    Ok(())
}
