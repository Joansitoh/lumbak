use super::super::tests::{card_of, with};
use super::*;
use crate::feeds::ai::suppose;
use crate::bar::sheet::{Body, Sheet, seek};

fn doing(change: impl FnOnce(&mut Doing)) -> Doing {
    let mut doing = Doing::new();
    doing.unfold(Some(Of::Connect));
    change(&mut doing);
    doing
}

/// Those, with the widget off: nothing here goes by it.
fn off(ids: &[&str]) -> Settings { Settings { widgets: Vec::new(), ..with(ids) } }

/// All of the page with that being done in it: its parts' names, what can be clicked, and all its words. They all fit.
fn page(chosen: &Settings, doing: &Doing) -> Result<(Vec<String>, Vec<Act>, Vec<String>)> {
    let mut all = (Vec::new(), Vec::new(), Vec::new());
    for of in [Of::Connected, Of::Connect, Of::Seen] {
        let (parts, acts, words, _) = card_of(of, chosen, doing)?;
        (all.0.extend(parts), all.1.extend(acts), all.2.extend(words));
    }
    Ok(all)
}

#[test]
fn every_provider_is_the_users_or_can_be_added_and_its_box_fits() -> Result<()> {
    let _alone = crate::feeds::ai::alone();
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let chosen = off(&["claude_cli", "openrouter", "codex_local"]);
        let (parts, acts, words) = page(&chosen, &doing(|_| {}))?;
        assert_eq!((&parts[0][..], &parts[1][..], parts.last().map(|p| &p[..])), ("claude_cli", "openrouter", Some("bar")));
        for ai in Ai::all().filter(|ai| ai.source().id != "gemini") {
            // (Another account of one the user has, where there may be: Codex has only the one.)
            let to = next(ai, &chosen);
            assert!(to.is_none() == (ai == Ai::CODEX) && to.is_none_or(|to| acts.contains(&Act::Ai(Ask::Offer(Some(to))))), "{}", ai.source().id);
            assert!(words.iter().any(|w| w == ai.source().name));
            // (Claude's box is told of below, and Antigravity's.)
            if let Some(ai) = to.filter(|ai| !ai.signs_in()) {
                let (parts, acts, _) = page(&chosen, &doing(|d| d.offer(Some(ai))))?;
                let at = parts.iter().position(|p| p == BOX).unwrap();
                assert!(parts[at - 1].contains(' ') && acts.contains(&Act::Ai(Ask::Offer(None))));
                // An app is added as it is. A key has to be given first, and there is a page where it is made.
                assert!(acts.contains(&Act::Ai(Ask::Add)) != ai.by_key());
                assert!(acts.iter().any(|act| matches!(act, Act::Ai(Ask::Page(page)) if page.starts_with("https://"))) == ai.by_key());
            }
        }
    }
    Ok(())
}

#[test]
fn the_list_is_narrowed_by_what_is_typed() -> Result<()> {
    let chosen = off(&["codex_local", "zai", "zai:3"]);
    let names = |filter: &str| offered(&chosen, filter).into_iter().map(Ai::id).collect::<Vec<_>>();
    assert_eq!([names("moon"), names(" GEMINI "), names("codex"), names("claude")], [vec!["moonshot", "moonshot_cn"], vec![], vec![], vec!["claude_cli:2"]]);
    // The first number there is; and none, once the user has all there may be.
    let all = Settings { ai_providers: (1..=9).filter_map(|n| Ai::of(&format!("zai:{n}"))).collect(), ..chosen.clone() };
    assert_eq!([&chosen, &all].map(|s| next(Ai::of("zai").unwrap(), s).map(Ai::id)), [Some("zai:2".into()), None]);
    let mut doing = doing(|_| {});
    "nobody".encode_utf16().for_each(|unit| _ = doing.line(&chosen).map(|line| line.typed(unit)));
    assert!(page(&chosen, &doing)?.0.contains(&"no such".to_string()));
    // Esc: the list is whole again; and then it is the window's.
    assert_eq!([doing.undo(), doing.undo()], [true, false]);
    Ok(())
}

#[test]
fn a_key_is_shown_as_dots_and_kept_when_it_is_added() -> Result<()> {
    let _alone = crate::feeds::ai::alone();
    let (chosen, ai) = (off(&["claude_cli"]), Ai::of("venice").unwrap());
    let mut doing = doing(|d| d.offer(Some(ai)));
    assert!(doing.add(&chosen).is_none());
    assert!(doing.line(&chosen).unwrap().paste("made-up-key-of-nobody-9z8y\r\n"));
    let (_, acts, words) = page(&chosen, &doing)?;
    assert!(acts.contains(&Act::Ai(Ask::Add)) && words.iter().any(|w| *w == "•".repeat(26)) && !words.iter().any(|w| w.contains("9z8y")));
    let to = doing.add(&chosen).unwrap();
    assert!(to.ai_providers == [Ai::CLAUDE, ai] && to.widgets.is_empty() && doing.adding().is_none() && doing.key.text().is_empty());
    assert_eq!(state(ai).split(' ').next_back(), Some("…9z8y"));
    // Its key goes with it, so it is asked for twice; an app is taken away at once.
    assert!(doing.remove(ai, &to).is_none());
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        for lumbi_ai in ["", "venice"] {
            assert!(page(&Settings { lumbi_ai: lumbi_ai.into(), ..to.clone() }, &doing)?.1.contains(&Act::Ai(Ask::Stay)));
        }
    }
    assert_eq!(doing.remove(ai, &to).unwrap(), chosen);
    assert!(crate::feeds::ai::known(ai).is_none());
    assert_eq!(doing.remove(Ai::CLAUDE, &chosen).unwrap().ai_providers, []);
    Ok(())
}

fn asks(acts: &[Act], ask: Ask) -> bool { acts.contains(&Act::Ai(ask)) }

/// Both ways, or the one there is, by what this PC has; and nothing to press until that is known.
#[test]
fn claudes_box_has_the_ways_there_are() -> Result<()> {
    let _alone = crate::feeds::ai::alone();
    let two = Ai::of("claude_cli:2").unwrap();
    let (ready, old) = (Program::Ready("2.1.355".into()), Program::Old("2.1.90".into()));
    // What there is, who is signed in, the user's; and: Claude Code's own, to sign in, its page.
    let cases: [(Option<&Program>, &[Ai], &[&str], [bool; 3]); 8] = [
        (Some(&ready), &[Ai::CLAUDE], &[], [true, true, false]),
        (Some(&ready), &[], &[], [true, true, false]),
        (Some(&ready), &[Ai::CLAUDE], &["claude_cli"], [false, true, false]),
        (Some(&Program::Missing), &[], &[], [false, false, true]),
        (Some(&Program::Missing), &[Ai::CLAUDE], &[], [true, false, true]),
        (Some(&old), &[], &[], [false; 3]),
        (Some(&Program::Old(String::new())), &[], &["claude_cli"], [false; 3]),
        (None, &[], &[], [false; 3]),
    ];
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        for (n, (program, who, ids, is)) in cases.iter().enumerate() {
            suppose(program.cloned(), None, who);
            let (parts, acts, _) = page(&off(ids), &doing(|d| d.offer(Some(two))))?;
            assert_eq!([Ask::Add, Ask::SignIn, Ask::Page(SETUP)].map(|ask| asks(&acts, ask)), *is, "{n}");
            assert!(parts.contains(&BOX.into()) && asks(&acts, Ask::Offer(None)), "{n}");
        }
    }
    // With eight of them only Claude Code's own is left.
    suppose(Some(ready), None, &[]);
    let all = Settings { ai_providers: (2..=9).filter_map(|n| Ai::of(&format!("claude_cli:{n}"))).collect(), ..off(&[]) };
    assert_eq!(next(Ai::CLAUDE, &all), Some(Ai::CLAUDE));
    let (_, acts, _) = page(&all, &doing(|d| d.offer(Some(Ai::CLAUDE))))?;
    assert!(asks(&acts, Ask::Add) && !asks(&acts, Ask::SignIn));
    Ok(())
}

/// Enter is the first way, and the other once a name is being typed for it or it is the only one.
#[test]
fn claude_codes_own_is_the_first_way() {
    let _alone = crate::feeds::ai::alone();
    suppose(Some(Program::Ready("2.1.355".into())), None, &[Ai::CLAUDE]);
    let (none, own) = (off(&[]), off(&["claude_cli"]));
    let mut doing = doing(|d| d.offer(next(Ai::CLAUDE, &off(&[]))));
    assert!(doing.enter(&none) == Act::Ai(Ask::Add) && doing.line(&none).is_none());
    assert!(doing.enter(&own) == Act::Ai(Ask::SignIn) && doing.line(&own).is_some());
    assert!(doing.next_line(false, &none) && !doing.next_line(false, &none));
    assert!(doing.enter(&none) == Act::Ai(Ask::SignIn) && doing.line(&none).is_some());
    // Nothing of the second is of the first.
    doing.line(&none).unwrap().paste("Work");
    let to = doing.add(&none).unwrap();
    assert!(to.ai_providers == [Ai::CLAUDE] && to.ai_names.is_empty() && doing.adding().is_none());
}

/// Antigravity's own account is added as it is while it goes; else one signs in with Google at once. Its page's code is pasted
/// there, seen as dots, given once and kept nowhere.
#[test]
fn antigravitys_box_signs_in_with_google() -> Result<()> {
    let _alone = crate::feeds::ai::alone();
    let (two, ready) = (Ai::of("antigravity:2").unwrap(), Some(Program::Ready(String::new())));
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let ways = |program: Option<Program>, who: &[Ai], ids: &[&str]| -> Result<[bool; 3]> {
            suppose(program, None, who);
            let (_, acts, _) = page(&off(ids), &doing(|d| d.offer(next(Ai::ANTIGRAVITY, &off(ids)))))?;
            Ok([Ask::Add, Ask::SignIn, Ask::Page(AGY)].map(|ask| asks(&acts, ask)))
        };
        assert_eq!(ways(ready.clone(), &[Ai::ANTIGRAVITY], &[])?, [true, true, false]);
        assert_eq!(ways(ready.clone(), &[], &[])?, [false, true, false]);
        assert_eq!(ways(ready.clone(), &[], &["antigravity", "antigravity:2"])?, [false, true, false]);
        assert_eq!(ways(Some(Program::Missing), &[], &[])?, [false, false, true]);
        assert_eq!(ways(Some(Program::Missing), &[Ai::ANTIGRAVITY], &[])?, [true, false, true]);
        assert_eq!(ways(None, &[], &[])?, [false; 3]);

        let none = off(&[]);
        suppose(ready.clone(), Some((two, Signing::Open)), &[]);
        let mut goes = Doing::new();
        goes.accounts(&none);
        assert!(goes.adding() == Some((two.id(), false)) && goes.line(&none).is_none());
        suppose(ready.clone(), Some((two, Signing::Code)), &[]);
        assert!(!asks(&page(&none, &goes)?.1, Ask::Give));
        goes.line(&none).unwrap().paste("4/made-up-code\r\n");
        let (_, acts, words) = page(&none, &goes)?;
        assert!(asks(&acts, Ask::Give) && asks(&acts, Ask::Cancel) && words.contains(&"•".repeat(14)) && !words.iter().any(|w| w.contains("made-up")));
        assert!(goes.enter(&none) == Act::Ai(Ask::Give));
        goes.give();
        assert!(goes.key.text().is_empty() && crate::feeds::ai::signing() == Some((two, Signing::Checks)));
        let (_, acts, _) = page(&none, &goes)?;
        assert!(!asks(&acts, Ask::Give) && asks(&acts, Ask::Cancel) && goes.line(&none).is_none());
        for how in [Ended::Closed, Ended::Failed, Ended::Code, Ended::Late] {
            suppose(ready.clone(), Some((two, Signing::Not(how))), &[]);
            let (_, acts, words) = page(&none, &goes)?;
            assert!(asks(&acts, Ask::SignIn) && words.contains(&ended(two).unwrap()), "{how:?}");
        }
    }
    // For Lumbi it begins at once, says so, and is what thinks for it once somebody is in: its first, and off the pill if the PC's own is there.
    suppose(ready, None, &[]);
    let mut mine = Settings { lumbi_ai: "codex_local".into(), ..off(&["antigravity"]) };
    let mut goes = doing(|d| d.offer(Some(two)));
    assert!(goes.sign_in_for_lumbi() && !goes.sign_in_for_lumbi() && page(&mine, &goes)?.2.iter().any(|w| w.contains("Antigravity") && w.contains("Lumbi")));
    while crate::feeds::ai::signing() != Some((two, Signing::Code)) { std::thread::sleep(std::time::Duration::from_millis(5)); }
    crate::feeds::ai::give("made-up");
    while crate::feeds::ai::signing() != Some((two, Signing::In)) { std::thread::sleep(std::time::Duration::from_millis(5)); }
    assert!(crate::feeds::ai::signed_in(&mut mine) && mine.lumbi_ai == "antigravity" && mine.ai_providers == [Ai::ANTIGRAVITY, two] && mine.ai_pill() == [Ai::ANTIGRAVITY] && mine.ai_told(two) == "Antigravity Lumbi");
    // Who comes for Lumbi is led to the one it goes by, whether or not the program's own is among theirs.
    assert_eq!([&[][..], &["antigravity"], &["codex_local"]].map(|ids| [Ai::ANTIGRAVITY, Ai::CODEX].map(|ai| to_connect(ai, &off(ids)))), [[Some(two), Some(Ai::CODEX)], [Some(two), Some(Ai::CODEX)], [Some(two), None]]);
    Ok(())
}

/// Each button is where it was with another order, and the first row has no hole: its last three are at the end of them all.
#[test]
fn no_row_has_a_hole_between_its_buttons() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = letters(&painter);
    let chosen = off(&["claude_cli", "zai", "codex_local"]);
    let (plan, nothing) = (Plan::new(&texts, 1.0), Doing::new());
    let at = |n: usize| -> Result<Vec<f32>> {
        let mut row = Plan::new(&texts, 1.0);
        row.provider(chosen.ai_providers[n], n, 600.0, &chosen, &nothing)?;
        Ok(row.spots.iter().map(|spot| spot.0.x).collect())
    };
    let side = plan.px(30.0);
    let from = 600.0 - plan.px(12.0) - side;
    assert_eq!([at(0)?, at(1)?, at(2)?], [vec![from, from - side], vec![from, from - side, from - 2.0 * side], vec![from, from - side]]);
    Ok(())
}

/// While it goes on only that can be left; each end says why, but the user's own; and the box shuts once it is theirs.
#[test]
fn a_sign_in_waits_and_says_how_it_ended() -> Result<()> {
    let _alone = crate::feeds::ai::alone();
    let (two, ready) = (Ai::of("claude_cli:2").unwrap(), Some(Program::Ready("2.1.355".into())));
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        suppose(ready.clone(), Some((two, Signing::Open)), &[Ai::CLAUDE]);
        // (The page was shut meanwhile: it opens by it, with the name that was given.)
        let mut goes = Doing::new();
        goes.accounts(&off(&[]));
        let (_, acts, words) = page(&off(&[]), &goes)?;
        assert!(asks(&acts, Ask::Cancel) && words.contains(&"Work".to_string()) && goes.line(&off(&[])).is_none());
        assert!(![Ask::Add, Ask::SignIn, Ask::Line(true)].iter().any(|ask| asks(&acts, *ask)));
        assert!(goes.add(&off(&[])).is_none() && goes.undo() && goes.adding().is_some());
        for (how, says) in [(Ended::Cancelled, false), (Ended::Closed, true), (Ended::Failed, true), (Ended::Late, true)] {
            suppose(ready.clone(), Some((two, Signing::Not(how))), &[Ai::CLAUDE]);
            let mut doing = Doing::new();
            doing.accounts(&off(&[]));
            assert_eq!((doing.adding().is_some(), ended(two).is_some()), (says, says), "{how:?}");
            doing.adding = Some(two);
            let (_, acts, words) = page(&off(&[]), &doing)?;
            assert!(asks(&acts, Ask::SignIn) && ended(two).is_none_or(|why| words.contains(&why)));
            // The box shut, it isn't said again.
            assert!(doing.undo() && crate::feeds::ai::signing().is_none());
        }
        goes.settle(&off(&["claude_cli"]));
        assert!(goes.adding == Some(two));
        goes.settle(&off(&["claude_cli:2"]));
        assert!(goes.adding.is_none());
    }
    Ok(())
}

/// It has a number of its own, a key of its own, and the name the user gave it, which can be another or none.
#[test]
fn another_account_of_a_provider_is_added_and_called() -> Result<()> {
    let _alone = crate::feeds::ai::alone();
    let (chosen, two) = (off(&["zai"]), Ai::of("zai:2").unwrap());
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let mut doing = doing(|d| d.offer(next(Ai::of("zai").unwrap(), &chosen)));
        assert_eq!(doing.adding, Some(two));
        doing.line(&chosen).unwrap().paste("made-up-key-of-nobody-9z8y");
        assert!(doing.next_line(false, &chosen));
        doing.line(&chosen).unwrap().paste("Work");
        let (_, acts, words) = page(&chosen, &doing)?;
        assert!(asks(&acts, Ask::Line(false)) && asks(&acts, Ask::Line(true)) && words.contains(&"Work".into()) && !words.iter().any(|w| w.contains("9z8y")));
        let mut to = doing.add(&chosen).unwrap();
        assert!(to.ai_providers == [chosen.ai_providers[0], two] && to.ai_told(two).ends_with(" Work"));
        assert!(crate::feeds::ai::known(two).is_some() && crate::feeds::ai::known(chosen.ai_providers[0]).is_none());
        // A row each; the name is changed in its own.
        let (parts, acts, words) = page(&to, &doing)?;
        assert!(parts[..2] == ["zai", "zai:2"] && asks(&acts, Ask::Rename(two)) && words.contains(&to.ai_told(two)));
        doing.rename(two, &to);
        assert!(doing.name.text() == "Work" && doing.enter(&to) == Act::Ai(Ask::Call));
        assert!(asks(&page(&to, &doing)?.1, Ask::Call) && doing.undo() && doing.naming.is_none());
        doing.rename(two, &to);
        doing.line(&to).unwrap().clear();
        to = doing.call(&to).unwrap();
        assert!(to.ai_names.is_empty() && doing.naming.is_none() && doing.call(&to).is_none());
        crate::feeds::ai::forget(two);
    }
    Ok(())
}

/// One signed in to from here is signed out if it is taken away, so it asks first; Claude Code's own goes at once.
#[test]
fn a_claude_signed_in_from_here_asks_before_it_goes() -> Result<()> {
    let _alone = crate::feeds::ai::alone();
    let (chosen, two) = (off(&["claude_cli", "claude_cli:2"]), Ai::of("claude_cli:2").unwrap());
    let mut doing = doing(|_| {});
    assert!(doing.remove(two, &chosen).is_none());
    crate::lang::choose(Language::Es);
    let (_, acts, words) = page(&chosen, &doing)?;
    assert!(asks(&acts, Ask::Stay) && words.iter().any(|w| w == "Se cierra su sesión en este PC."));
    assert_eq!(doing.remove(two, &chosen).unwrap().ai_providers, [Ai::CLAUDE]);
    assert_eq!(doing.remove(Ai::CLAUDE, &chosen).unwrap().ai_providers, [two]);
    Ok(())
}

/// One place up, but the first; and the bar's widget on and off, which is the same setting as in its own page.
#[test]
fn they_go_up_and_the_widget_has_its_switch() -> Result<()> {
    let to = |chosen: &Settings| -> Result<Vec<Settings>> { Ok(page(chosen, &doing(|_| {}))?.1.into_iter().filter_map(|act| if let Act::Become(to) = act { Some(to) } else { None }).collect()) };
    let all = to(&off(&["claude_cli", "codex_local"]))?;
    assert!(all.len() == 2 && all[0].ai_providers == [Ai::CODEX, Ai::CLAUDE] && all[1].has(Widget::Ai));
    assert!(!to(&with(&["claude_cli"]))?[0].has(Widget::Ai));
    Ok(())
}

/// One taken away leaves, those under it go up, and nothing else is painted.
#[test]
fn the_parts_that_stay_are_moved_and_not_painted() -> Result<()> {
    use lumbak_compose::PAINTS;
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let texts = letters(&painter);
    let doing = doing(|_| {});
    let laid = |chosen: &Settings| {
        let mut plan = Plan { doing: Some(&doing), ..Plan::new(&texts, 1.0) };
        plan.page(Tab::Accounts, chosen, SIZE.0 - SIDE).map(|end| (plan, end))
    };
    let (plan, end) = laid(&off(&["claude_cli", "codex_local", "zed"]))?;
    let mut leaf = Leaf::new(&painter, plan, SIZE.0 - SIDE, end)?;
    let from = leaf.widgets[0].place("zed").unwrap();
    let (plan, end) = laid(&off(&["claude_cli", "zed"]))?;
    leaf.tell(&painter, plan, end, false)?;
    let to = leaf.widgets[0].place("zed").unwrap();
    assert!(to.0 == from.0 - ROW && leaf.widgets[0].place("codex_local").is_none());
    // Told the same again, nothing at all. (Other tests paint too: so only what this page says has left.)
    let (plan, end) = laid(&off(&["claude_cli", "zed"]))?;
    assert!(leaf.tell(&painter, plan, end, false)?.is_empty() && PAINTS.load(Relaxed) > 0);
    Ok(())
}

/// With the widget off: from its card to the page, and there one is found by typing and connected; and the search leads there.
#[test]
fn one_is_connected_with_the_widget_off() -> Result<()> {
    let _alone = crate::feeds::ai::alone();
    crate::lang::choose(Language::En);
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let chosen = off(&[]);
    accent::tell(&painter, &chosen, true)?;
    let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
    let doing = Doing::new();
    let body = Body::new(&painter, &window, (Sheet::WIDGETS, None, &doing), &chosen)?;
    let mut sheet = Sheet { tab: Sheet::WIDGETS, seek: seek::Seek::default(), lit: None, held: None, pointer: None, hot: None, picked: None, faces: None, picker: None, hint: None, list: None, doing, body, gone: Vec::new(), window };
    let h = sheet.window.hwnd();
    let place = |sheet: &Sheet, act: Act| sheet.body.page.leaf.spots.iter().position(|(_, a)| *a == act).map(Place::Page).unwrap();
    sheet.widget(&painter, &chosen, Widget::Ai)?;
    let manage = place(&sheet, Act::Ai(Ask::Accounts));
    sheet.press(&painter, &chosen, manage)?;
    assert!(sheet.tab == Sheet::ACCOUNTS && sheet.doing.unfolded == Some(Of::Connect));
    // What is typed narrows them, with no click.
    for unit in "zed".encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &chosen)?; }
    assert!(sheet.tab == Sheet::ACCOUNTS && sheet.doing.filter.text() == "zed");
    let zed = place(&sheet, Act::Ai(Ask::Offer(Ai::of("zed"))));
    sheet.press(&painter, &chosen, zed)?;
    let Said::Chosen(to, true) = sheet.hear(&Event::Key(h, 0x0D), &painter, &chosen)? else { panic!("it is connected with Enter") };
    assert!(to.ai_providers == [Ai::of("zed").unwrap()] && to.widgets.is_empty());
    sheet.tell(&painter, &to)?;
    // And from anywhere, by what it is called.
    for asked in ["account", "provider", "api key"] {
        sheet.turn(&painter, &to, 3)?;
        for unit in asked.encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &to)?; }
        let first = sheet.doing.found.first().map(|one| one.called());
        sheet.hear(&Event::Key(h, 0x0D), &painter, &to)?;
        assert!(sheet.tab == Sheet::ACCOUNTS, "{asked}: {first:?}");
    }
    // Its pencil, a name and Enter; or Esc, and it is as it was. And in the box of another, Tab goes from the key to the name.
    let (two, to) = (Ai::of("zai:2").unwrap(), off(&["zai", "zai:2"]));
    sheet.tell(&painter, &to)?;
    for keeps in [false, true] {
        let pencil = place(&sheet, Act::Ai(Ask::Rename(two)));
        sheet.press(&painter, &to, pencil)?;
        for unit in "My own".encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &to)?; }
        match sheet.hear(&Event::Key(h, if keeps { 0x0D } else { 0x1B }), &painter, &to)? {
            Said::Chosen(now, true) => assert!(keeps && now.ai_name(two) == Some("My own")),
            Said::Nothing => assert!(!keeps),
            _ => panic!("the window stays"),
        }
        assert!(sheet.doing.naming.is_none() && sheet.tab == Sheet::ACCOUNTS);
    }
    let three = place(&sheet, Act::Ai(Ask::Offer(Ai::of("zai:3"))));
    sheet.press(&painter, &to, three)?;
    sheet.hear(&Event::Key(h, 0x09), &painter, &to)?;
    for unit in "Home".encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &to)?; }
    assert!(sheet.doing.name.text() == "Home" && sheet.doing.key.text().is_empty());
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): with none, with one, with many, narrowed, and with a box open; and the bar's card.
#[test]
fn how_it_looks() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
    let _alone = crate::feeds::ai::alone();
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    accent::tell(&painter, &Settings::default(), true)?;
    const MANY: [&str; 7] = ["claude_cli", "codex_local", "openrouter", "cursor", "deepseek", "elevenlabs", "zed"];
    let key = Ai::of("openrouter").unwrap();
    let shot = |name: &str, (tab, doing): (usize, &Doing), chosen: &Settings, scale: f32, downs: &[f32]| -> Result<()> {
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let own = window.scale();
        let size = window.fit(SIZE.0 * scale / own, SIZE.1 * scale / own);
        let mut body = Body::sized(&painter, &window, (size, scale), (tab, None, doing), chosen)?;
        for down in downs {
            body.roll(down * scale)?;
            lumbak_compose::shot_of(&window, 900)?.keep(&format!("accounts-{name}-{}-{down}", scale * 100.0)).map_err(windows::core::Error::from)?;
        }
        Ok(())
    };
    for (language, tongue) in [(Language::En, "en"), (Language::Es, "es")] {
        crate::lang::choose(language);
        // (What is known of the made-up ones.)
        let (many, none) = (off(&MANY), off(&[]));
        for id in ["openrouter", "deepseek", "elevenlabs"] { crate::feeds::ai::keep(Ai::of(id).unwrap(), "made-up-key-of-nobody-9z8y"); }
        crate::feeds::ai::look(many.ai_providers.clone(), || ());
        std::thread::sleep(std::time::Duration::from_millis(200));
        for scale in [1.0, 1.5] {
            let at = |name: &str| format!("{name}-{tongue}");
            shot(&at("none"), (Sheet::ACCOUNTS, &doing(|_| {})), &none, scale, &[0.0, 2000.0])?;
            shot(&at("one"), (Sheet::ACCOUNTS, &doing(|_| {})), &with(&["claude_cli"]), scale, &[0.0])?;
            shot(&at("many"), (Sheet::ACCOUNTS, &doing(|_| {})), &many, scale, &[0.0, 400.0, 2000.0])?;
            shot(&at("leaving"), (Sheet::ACCOUNTS, &doing(|d| d.leaving = Some(key))), &many, scale, &[0.0])?;
            shot(&at("app"), (Sheet::ACCOUNTS, &doing(|d| d.offer(Some(Ai::CODEX)))), &with(&["claude_cli"]), scale, &[60.0])?;
            let (both, two) = (off(&["claude_cli", "openrouter"]), Ai::of("claude_cli:2"));
            let ready = Some(Program::Ready("2.1.355".into()));
            let claude = |d: &mut Doing| d.offer(two);
            let states: [(&str, Option<Program>, Option<Signing>, &[Ai], &Settings); 8] = [
                ("ways", ready.clone(), None, &[Ai::CLAUDE], &none),
                ("second", ready.clone(), None, &[Ai::CLAUDE], &both),
                ("waiting", ready.clone(), Some(Signing::Open), &[Ai::CLAUDE], &none),
                ("late", ready.clone(), Some(Signing::Not(Ended::Late)), &[Ai::CLAUDE], &none),
                ("missing", Some(Program::Missing), None, &[], &none),
                ("missing-app", Some(Program::Missing), None, &[Ai::CLAUDE], &none),
                ("old", Some(Program::Old("2.1.90".into())), None, &[], &none),
                ("looking", None, None, &[], &none),
            ];
            for (name, program, how, who, chosen) in states {
                suppose(program, two.zip(how), who);
                let mut doing = doing(claude);
                if how == Some(Signing::Open) { doing.name.paste("Work"); }
                shot(&at(&format!("claude-{name}")), (Sheet::ACCOUNTS, &doing), chosen, scale, &[0.0])?;
            }
            let two = Ai::of("antigravity:2");
            for (name, program, how, who) in [("ways", Program::Ready(String::new()), None, &[Ai::ANTIGRAVITY][..]), ("web", Program::Ready(String::new()), None, &[]), ("opening", Program::Ready(String::new()), Some(Signing::Open), &[]),
                ("code", Program::Ready(String::new()), Some(Signing::Code), &[]), ("wrong", Program::Ready(String::new()), Some(Signing::Not(Ended::Code)), &[]), ("missing", Program::Missing, None, &[])] {
                suppose(Some(program), two.zip(how), who);
                let mut doing = doing(|d| d.offer(two));
                if name == "code" { doing.key.paste("4/made-up-code-of-nobody"); }
                shot(&at(&format!("agy-{name}")), (Sheet::ACCOUNTS, &doing), &none, scale, &[0.0])?;
            }
            let two = Ai::of("claude_cli:2");
            let mut named = off(&["claude_cli", "claude_cli:2", "openrouter", "openrouter:2", "codex_local"]);
            named.ai_call(Ai::of("claude_cli:2").unwrap(), "Work");
            suppose(ready, None, &named.ai_providers);
            let other = Ai::of("openrouter:2").unwrap();
            shot(&at("named"), (Sheet::ACCOUNTS, &doing(|_| {})), &named, scale, &[0.0])?;
            shot(&at("renaming"), (Sheet::ACCOUNTS, &doing(|d| d.rename(two.unwrap(), &named))), &named, scale, &[0.0])?;
            shot(&at("renaming-empty"), (Sheet::ACCOUNTS, &doing(|d| d.rename(other, &named))), &named, scale, &[0.0])?;
            shot(&at("leaving-claude"), (Sheet::ACCOUNTS, &doing(|d| d.leaving = two)), &named, scale, &[0.0])?;
            shot(&at("another-key"), (Sheet::ACCOUNTS, &doing(|d| { d.offer(Ai::of("openrouter:3")); d.key.paste("made-up-key-of-nobody-9z8y"); d.go_to(true); d.name.paste("Work"); })), &named, scale, &[500.0, 900.0])?;
            crate::feeds::ai::look(many.ai_providers.clone(), || ());
            std::thread::sleep(std::time::Duration::from_millis(200));
            shot(&at("key"), (Sheet::ACCOUNTS, &doing(|d| d.offer(Ai::of("zai")))), &with(&["claude_cli"]), scale, &[120.0])?;
            let mut typed = doing(|_| {});
            "mi".encode_utf16().for_each(|unit| _ = typed.line(&none).map(|line| line.typed(unit)));
            shot(&at("typed"), (Sheet::ACCOUNTS, &typed), &none, scale, &[0.0])?;
            let mut card = Doing::new();
            card.unfold(Some(Of::Widget(Widget::Ai)));
            for (name, chosen) in [("card", with(&MANY)), ("card-off", many.clone()), ("card-none", with(&[]))] {
                shot(&at(name), (Sheet::WIDGETS, &card), &chosen, scale, &[60.0])?;
            }
        }
    }
    Ok(())
}
