use super::*;
use super::super::tests::card_of;

fn doing(change: impl FnOnce(&mut Doing)) -> Doing {
    let mut doing = Doing::new();
    doing.unfold(Some(Of::Mind));
    change(&mut doing);
    doing
}

/// Nobody until one is chosen in its box, which says who pays; one with a key wants it first; and nothing is chosen by
/// itself when it is taken away.
#[test]
fn who_thinks_is_chosen_knowing_where_it_goes() -> Result<()> {
    const OF: Of = Of::Mind;
    let _alone = connected();
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let none = all();
        assert!(none.lumbi_ai.is_empty());
        for maker in &MAKERS {
            let mut open = doing(|d| d.consider(Some(maker.id)));
            let (parts, acts, words, _) = card_of(OF, &none, &open)?;
            assert!(parts.contains(&BOX.to_string()) && words.contains(&goes(maker)), "{}", maker.id);
            assert!(acts.contains(&Act::Mind(Mind::Use)) == maker.page().is_none(), "{}", maker.id);
            if maker.page().is_some() {
                assert!(open.mind(&none).is_none());
                "sk-made-up-0123456789".encode_utf16().for_each(|unit| _ = open.line(&none).unwrap().typed(unit));
                let (_, acts, words, _) = card_of(OF, &none, &open)?;
                assert!(acts.contains(&Act::Mind(Mind::Use)) && !words.iter().any(|w| w.contains("made-up")));
            }
            let to = open.mind(&none).unwrap();
            assert!(to.lumbi_ai == maker.id && to.lumbi_model.is_empty() && open.key.text().is_empty());
            assert!(card_of(OF, &to, &open)?.1.contains(&Act::Mind(Mind::Off)));
            assert!(open.unmind(&to) == none);
        }
    }
    Ok(())
}

/// Everybody is signed in, and nobody has a key.
fn connected() -> std::sync::MutexGuard<'static, ()> {
    let alone = crate::feeds::ai::alone();
    // (What another test had one say of its models goes.)
    thinks::forget(Maker::of("claude_cli").unwrap(), true);
    crate::feeds::ai::suppose(None, None, &[Ai::CLAUDE, Ai::CODEX, Ai::of("grok").unwrap(), Ai::of("antigravity:2").unwrap()]);
    alone
}

/// The settings that go with it: Antigravity's account is one of the person's.
fn all() -> Settings { Settings { widgets: vec![Widget::Lumbi], ai_providers: vec![Ai::of("antigravity:2").unwrap()], ..Settings::default() } }

/// Those that aren't connected come last, under a head of their own, and none of them can be used: each says what it lacks and leads to it.
#[test]
fn only_who_is_connected_can_be_used() -> Result<()> {
    let _alone = connected();
    let who = |chosen: &Settings| -> Result<(Vec<&'static str>, usize)> {
        let (parts, acts, words, _) = card_of(Of::Mind, chosen, &doing(|_| ()))?;
        assert!(parts.contains(&out().to_string()));
        let ids: Vec<&'static str> = acts.iter().filter_map(|act| if let Act::Mind(Mind::Open(Some(id))) = act { Some(*id) } else { None }).collect();
        // (So many tiles are named before that head.)
        let before = words.iter().take_while(|word| *word != out() && *word != nearly()).filter(|word| MAKERS.iter().any(|m| m.name() == *word)).count();
        Ok((ids, before))
    };
    let (chosen, own) = (all(), Settings { ai_providers: vec![Ai::ANTIGRAVITY], ..all() });
    let (ids, connected) = who(&chosen)?;
    assert!(ids.len() == MAKERS.len() && connected == 10 && ids[..connected].contains(&"antigravity") && !ids[..connected].contains(&"openrouter"));
    // Of Antigravity only an account of lumbak's counts: its program isn't run for its own.
    let (ids, connected) = who(&own)?;
    assert!(connected == 7 && ids[connected] == "antigravity");
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let acts = |chosen: &Settings, id| card_of(Of::Mind, chosen, &doing(|d| d.consider(Some(id)))).map(|card| card.1);
        let lacks = acts(&own, "antigravity")?;
        assert!(lacks.contains(&Act::Ai(Ask::Connect(Ai::ANTIGRAVITY))) && !lacks.contains(&Act::Mind(Mind::Use)) && doing(|d| d.consider(Some("antigravity"))).mind(&own).is_none());
        assert!(acts(&chosen, "antigravity")?.contains(&Act::Mind(Mind::Use)));
        // Until its program has answered it can't be used, and isn't said to be out.
        crate::feeds::ai::forget(Ai::CODEX);
        assert!(!acts(&chosen, "codex_local")?.contains(&Act::Mind(Mind::Use)) && who(&chosen)?.1 == 10);
        crate::feeds::ai::suppose(None, None, &[Ai::CLAUDE, Ai::CODEX, Ai::of("grok").unwrap(), Ai::of("antigravity:2").unwrap()]);
    }
    Ok(())
}

/// One that was chosen and isn't connected any more stays chosen, and says so with the way back; which leaves it as it was.
#[test]
fn who_was_chosen_says_that_it_is_out() -> Result<()> {
    let _alone = connected();
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let gone = Settings { ai_providers: Vec::new(), lumbi_ai: "antigravity".into(), ..all() };
        let (parts, acts, words, _) = card_of(Of::Mind, &gone, &doing(|_| ()))?;
        assert!(parts == ["mind"] && acts == [Act::Mind(Mind::Off), Act::Ai(Ask::Connect(Ai::ANTIGRAVITY))] && words.contains(&out().to_string()));
        assert!(lacking(&gone) && doing(|_| ()).line(&gone).is_none());
        // By its key: it is pasted under it.
        let gone = Settings { lumbi_ai: "deepseek".into(), lumbi_model: "one".into(), lumbi_sees: true, ..all() };
        let open = Act::Mind(Mind::Open(Some("deepseek")));
        assert!(card_of(Of::Mind, &gone, &doing(|_| ()))?.1.contains(&open));
        let mut doing = doing(|d| d.consider(Some("deepseek")));
        doing.line(&gone).unwrap().paste("sk-made-up-0123456789");
        let (parts, acts, ..) = card_of(Of::Mind, &gone, &doing)?;
        assert!(parts == ["mind", BOX] && acts.contains(&Act::Mind(Mind::Use)) && acts.contains(&Act::Mind(Mind::Open(None))));
        assert!(doing.mind(&gone).unwrap() == gone && !lacking(&gone));
        doing.unmind(&gone);
    }
    Ok(())
}

/// Lumbi goes by the first account of each: with only the second of one, nobody comes before the others.
#[test]
fn who_thinks_goes_by_the_first_account() -> Result<()> {
    let _alone = connected();
    let first = |ids: &[&str]| {
        let chosen = Settings { widgets: vec![Widget::Lumbi], ai_providers: ids.iter().filter_map(|id| Ai::of(id)).collect(), ..Settings::default() };
        card_of(Of::Mind, &chosen, &doing(|_| ())).map(|card| card.1)
    };
    assert!(first(&["openrouter"])? != first(&[])? && first(&["openrouter:2"])? == first(&[])?);
    crate::lang::choose(Language::En);
    Ok(())
}

/// How much it thinks is offered beside its model, where it can be told; and with another model, or another who thinks, it is
/// as it was.
#[test]
fn how_much_it_thinks_is_of_the_model() -> Result<()> {
    const OF: Of = Of::Mind;
    let _alone = connected();
    let one = Settings { lumbi_ai: "claude_cli".into(), lumbi_model: "opus".into(), lumbi_effort: "max".into(), ..all() };
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let (parts, acts, ..) = card_of(OF, &one, &doing(|_| ()))?;
        assert!(parts.contains(&"effort".to_string()));
        let becomes: Vec<&Settings> = acts.iter().filter_map(|a| if let Act::Become(to) = a { Some(to) } else { None }).collect();
        assert!(["", "low", "xhigh"].iter().all(|level| becomes.iter().any(|to| to.lumbi_effort == *level && to.lumbi_model == "opus")));
        assert!(becomes.iter().filter(|to| to.lumbi_model != "opus").all(|to| to.lumbi_effort.is_empty()));
    }
    // (It is started with it, by the program itself: nothing to ask it.)
    let (parts, ..) = card_of(OF, &Settings { lumbi_ai: "antigravity".into(), ..one.clone() }, &doing(|_| ()))?;
    assert!(!parts.contains(&"effort".to_string()), "nobody said that it can be told");
    assert!(doing(|_| ()).unmind(&one).lumbi_effort.is_empty());
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): the card with nobody, with a box open, and with one chosen.
#[test]
fn how_it_looks() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
    let _alone = connected();
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let none = all();
    let one = Settings { lumbi_ai: "claude_cli".into(), lumbi_model: "haiku".into(), ..none.clone() };
    let out = Settings { ai_providers: Vec::new(), ..none.clone() };
    let gone = |id: &str| Settings { lumbi_ai: id.into(), ..out.clone() };
    thinks::look(Maker::of("claude_cli").unwrap(), "haiku", || ());
    for (language, tongue) in [(Language::En, "en"), (Language::Es, "es")] {
        crate::lang::choose(language);
        for (name, chosen, box_of) in [("none", &none, None), ("program", &none, Some("antigravity")), ("key", &none, Some("anthropic")), ("one", &one, None),
            ("out", &out, Some("antigravity")), ("gone", &gone("antigravity"), None), ("gone-key", &gone("deepseek"), Some("deepseek"))] {
            let doing = doing(|d| d.consider(box_of));
            let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 2400 };
            let window = Window::new(&engine, Some(heard), "", monitor, PANE)?;
            let mut body = super::super::super::Body::new(&painter, &window, (Sheet::LUMBI, None, &doing), chosen)?;
            for down in [560.0, 1100.0] {
                body.roll(down)?;
                lumbak_compose::shot_of(&window, 900)?.keep(&format!("mind-{name}-{tongue}-{down}")).map_err(windows::core::Error::from)?;
            }
        }
    }
    Ok(())
}
