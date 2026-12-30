use super::*;
use crate::bar::seen::{Seen, looked_at};
use lumbak_compose::Shot;
use lumbak_core::settings::{Look, Settings};

/// Through the whole trial, in each look: a click where the one that opened it was is still the widget's, each key is
/// where it is seen, and there is a yes only while something is asked. (In four, to go at once.)
#[test]
fn its_keys_in_islands() -> Result<()> { played(&[(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Top)]) }
#[test]
fn its_keys_at_a_side() -> Result<()> { played(&[(Look::Islands, Edge::Left), (Look::Islands, Edge::Right)]) }
#[test]
fn its_keys_on_a_base() -> Result<()> { played(&[(Look::Base, Edge::Right), (Look::Base, Edge::Bottom)]) }
#[test]
fn its_keys_in_the_old_looks() -> Result<()> { played(&[(Look::Windows10, Edge::Bottom), (Look::Windows81, Edge::Bottom), (Look::Windows7, Edge::Top), (Look::WindowsVista, Edge::Bottom)]) }

fn with(look: Look, position: Edge, scale: f32) -> Result<Seen> {
    Seen::with(Settings { look, position, widgets: vec![OF], ..Settings::default() }, scale)
}

/// How many px around the mascot changed much from one picture to another.
fn differ(a: &Shot, b: &Shot, home: Foothold) -> usize {
    let [l, t, r, b_] = home.takes().map(|v| v as i32);
    let out = (home.side * 0.12) as i32;
    (t - out..b_ + out).flat_map(|y| (l - out..r + out).map(move |x| (x, y))).filter(|&(x, y)| a.at(x, y).iter().zip(b.at(x, y)).any(|(a, b)| a.abs_diff(b) > 40)).count()
}

/// Its microphone open is seen on the bar, whatever it is doing, and in the head of its panel; and with it shut nothing of
/// that is left.
#[test]
fn an_open_microphone_is_always_seen() -> Result<()> {
    for look in [Look::Islands, Look::Base] {
        let mut t = with(look, Edge::Bottom, 1.0)?;
        let mut state = Lumbi::new(false, true);
        t.bar.lumbi(&state, &t.painter, true)?;
        // (The pill is still growing in the first one, with all the tests at once.)
        t.seen("lumbi-comes")?;
        let (home, off) = (t.bar.lumbi_home(), t.seen("lumbi-deaf")?);
        state.hears = true;
        t.bar.lumbi(&state, &t.painter, true)?;
        let on = t.seen("lumbi-hears")?;
        assert!(differ(&off, &on, home) > 40, "{look:?} {}", differ(&off, &on, home));
        state.hears = false;
        t.bar.lumbi(&state, &t.painter, true)?;
        assert_eq!(differ(&off, &t.seen("lumbi-deaf-again")?, home), 0);
        assert_eq!(mascot::motion(mascot::Pose::Rests), None, "at rest nothing goes on");
    }
    for hearing in [Hearing::Waiting, Hearing::Talking, Hearing::Awake] {
        for phase in [Phase::Thinking, Phase::Acting, Phase::Asking, Phase::Paused] {
            assert!(mascot::Pose::of(phase, hearing) != mascot::Pose::Rests);
        }
    }
    Ok(())
}

/// Its panel open, the bar's own is in the head of it (white where its face is), whatever edge the bar is on; and back.
#[test]
fn it_goes_to_the_head_of_its_panel() -> Result<()> {
    for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.0), (Edge::Left, 1.0), (Edge::Right, 1.25)] {
        let mut t = with(Look::Islands, position, scale)?;
        let mut state = Lumbi::new(false, true);
        t.bar.lumbi(&state, &t.painter, true)?;
        let face = |t: &Seen, name: &str| -> Result<([u8; 4], Foothold)> {
            let at = t.bar.lumbi_home();
            Ok((t.seen(name)?.at((at.mid - at.side * 0.28) as i32, (at.foot - at.side * 0.25) as i32), at))
        };
        // The first picture may be of its arrival.
        t.seen("lumbi-comes")?;
        let (white, home) = face(&t, "lumbi-home")?;
        assert!(white[0] > 240 && white[2] > 240, "{position:?} {white:?}");
        state.open(&mut t.bar, &t.painter)?;
        t.bar.open(Some(PANEL))?;
        t.bar.lumbi(&state, &t.painter, true)?;
        let (white, head) = face(&t, &format!("lumbi-head-{position:?}"))?;
        assert!(white[0] > 240 && white[2] > 240 && head.side > home.side, "{position:?} {white:?}");
        t.bar.open(None)?;
        t.bar.lumbi(&state, &t.painter, true)?;
        assert!(t.bar.lumbi_home() == home);
    }
    Ok(())
}

/// With its panel shut in the middle of something it goes on, and the bar says how it is: the pill is wider for that, and
/// as it was once it is over. A question opens the panel again.
#[test]
fn the_pill_says_how_it_is_while_its_panel_is_shut() -> Result<()> {
    let chosen = Settings { widgets: vec![OF], ..Settings::default() };
    let mut t = Seen::with(chosen.clone(), 1.0)?;
    let mut state = Lumbi::new(false, false);
    let show = |t: &mut Seen, state: &mut Lumbi| state.show(std::slice::from_mut(&mut t.bar), &t.painter, &chosen);
    show(&mut t, &mut state)?;
    let (home, alone) = (t.bar.lumbi_home(), t.bar.widget_size(OF).0);
    let word = |t: &Seen| t.bar.lumbi.as_ref().unwrap().word.as_ref().map(|w| w.0.clone());
    state.open(&mut t.bar, &t.painter)?;
    t.bar.open(Some(PANEL))?;
    assert!(!t.bar.tells(Hit::Widget(OF)), "its own words would be over the panel");
    state.play(10);
    show(&mut t, &mut state)?;
    assert_eq!((state.task.phase(), word(&t)), (Phase::Thinking, None));
    t.bar.open(None)?;
    show(&mut t, &mut state)?;
    assert_eq!((state.task.phase(), word(&t).as_deref()), (Phase::Thinking, Some(status(Phase::Thinking))));
    assert!(t.bar.widget_size(OF).0 > alone + 20.0 && t.bar.lumbi_home().foot == home.foot);
    looked_at(&t, "lumbi-pill-thinks")?;
    // A click opens it on what goes on, which isn't stopped by that.
    state.open(&mut t.bar, &t.painter)?;
    t.bar.open(Some(PANEL))?;
    show(&mut t, &mut state)?;
    assert_eq!((state.task.phase(), word(&t)), (Phase::Thinking, None));
    t.bar.open(None)?;
    show(&mut t, &mut state)?;
    state.play(4);
    show(&mut t, &mut state)?;
    assert_eq!(word(&t).as_deref(), Some(status(Phase::Listening)));
    // The person shut it: what it asks waits, and the bar says it. It is asked in the panel once they open it.
    state.play(8);
    show(&mut t, &mut state)?;
    assert!(t.bar.opened().is_none() && state.task.phase() == Phase::Asking && word(&t).is_some_and(|w| w.ends_with('…')));
    state.open(&mut t.bar, &t.painter)?;
    t.bar.open(Some(PANEL))?;
    show(&mut t, &mut state)?;
    assert!(state.task.phase() == Phase::Asking && word(&t).is_none());
    state.play(24);
    t.bar.open(None)?;
    show(&mut t, &mut state)?;
    assert!(state.task.phase() == Phase::Idle && word(&t).is_none());
    assert_eq!((t.bar.lumbi_home(), t.bar.widget_size(OF).0), (home, alone));
    Ok(())
}

/// Each of its states on the bar, one beside another: for somebody to look at.
#[test]
fn its_states_to_look_at() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
    let all = [
        (Phase::Idle, Hearing::Off), (Phase::Idle, Hearing::Waiting), (Phase::Listening, Hearing::Awake), (Phase::Listening, Hearing::Talking), (Phase::Thinking, Hearing::Waiting), (Phase::Acting, Hearing::Waiting),
        (Phase::Asking, Hearing::Off), (Phase::Paused, Hearing::Off), (Phase::Done, Hearing::Off), (Phase::Failed, Hearing::Off), (Phase::Listening, Hearing::Speaks), (Phase::Listening, Hearing::Off),
    ];
    std::thread::scope(|s| {
        for look in [Look::Islands, Look::Base] {
            for scale in [1.0, 1.25, 1.5] {
                s.spawn(move || -> Result<()> {
                    let mut t = with(look, Edge::Bottom, scale)?;
                    accent::tell(&t.painter, &Settings::default(), true)?;
                    t.bar.lumbi(&Lumbi::new(false, true), &t.painter, true)?;
                    let (home, half) = (t.bar.lumbi_home(), (28.0 * scale) as i32);
                    let (w, h) = (2 * half, 2 * half);
                    let mut strip = Shot { w: w * all.len() as i32, h, px: vec![[0; 4]; (w * h) as usize * all.len()] };
                    for (n, (phase, hearing)) in all.into_iter().enumerate() {
                        if let Some(face) = &mut t.bar.lumbi { face.mascot.be(phase, hearing)?; }
                        // (What it does once is seen halfway.)
                        let shot = lumbak_compose::shot(&t.bar.screen, if matches!(phase, Phase::Done | Phase::Failed) { 330 } else { 1300 })?;
                        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                            strip.px[(y * strip.w + n as i32 * w + x) as usize] = shot.at(home.mid as i32 - half + x, ((home.foot - home.side * UNDER) as i32 - half + y).min(shot.h - 1));
                        }
                    }
                    strip.keep(&format!("states-{look:?}-{}", scale * 100.0)).map_err(windows::core::Error::from)
                });
            }
        }
    });
    Ok(())
}

/// The caret goes where the pointer is, also in a text longer than the box; the answer can be copied only while there is one;
/// and a key with no words says what it is for.
#[test]
fn its_box_its_rows_and_what_its_keys_say() -> Result<()> {
    let mut t = Seen::with(Settings { widgets: vec![OF], ..Settings::default() }, 1.0)?;
    let mut state = Lumbi::new(false, false);
    t.bar.lumbi(&state, &t.painter, true)?;
    state.open(&mut t.bar, &t.painter)?;
    t.bar.open(Some(PANEL))?;
    let place = |bar: &Bar, key: Key| {
        let (at, k) = (bar.panel_at(PANEL), bar.lumbi_keys().iter().find(|k| k.1 == key).map(|k| k.0));
        k.map(|k| (at.x + bar.px(EDGE) + k.x, at.y + bar.px(EDGE) + k.y + k.h / 2.0, k.w))
    };
    assert!(place(&t.bar, Key::Copy).is_none(), "there is nothing to copy yet");
    let (x, _, w) = place(&t.bar, Key::Field).unwrap();
    state.field.paste("abre paint");
    state.revision += 1;
    t.bar.lumbi(&state, &t.painter, true)?;
    assert_eq!((t.bar.lumbi_letter(&state.field, x), t.bar.lumbi_letter(&state.field, x + w)), (0, 10));
    let some = t.bar.lumbi_letter(&state.field, x + t.bar.px(rows::IN) + t.bar.face.measure("abre")?.0);
    assert_eq!(some, 4);
    // (Longer than the box, its end shows; with the caret at the start, its start.)
    state.field.paste(&" y otra cosa".repeat(20));
    state.revision += 1;
    t.bar.lumbi(&state, &t.painter, true)?;
    assert!(state.field.rolled.get() < 0.0 && t.bar.lumbi_letter(&state.field, x) > 20);
    state.field.point(0, false);
    state.revision += 1;
    t.bar.lumbi(&state, &t.painter, true)?;
    assert_eq!((state.field.rolled.get(), t.bar.lumbi_letter(&state.field, x)), (0.0, 0));

    state.answer = "Ya".into();
    state.tells();
    t.bar.lumbi(&state, &t.painter, true)?;
    // (Said by the words that the bar has over things, over that very key.)
    for (key, tells) in [(Key::Copy, false), (Key::Field, false), (Key::New, true), (Key::Chats, true), (Key::Tuck, true), (Key::Send, true), (Key::Speak, true), (Key::Wake, true)] {
        let (x, y, w) = place(&t.bar, key).unwrap();
        let says = t.bar.lumbi_tip(key, &state);
        assert!(says.is_some() == tells && t.bar.hit(x + w / 2.0, y) == Some(Hit::Lumbi(key)), "{key:?}");
        if let Some(says) = says {
            t.bar.peek(&t.engine, &t.painter, Some((Hit::Lumbi(key), says)), &[])?;
            let at = t.bar.peek.as_ref().unwrap().at;
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x <= x + w / 2.0 && at.x + at.w >= x + w / 2.0 && at.y + at.h <= y, "{key:?}");
        }
    }
    (state.wake, state.copied) = (true, Some(std::time::Instant::now()));
    state.revision += 1;
    t.bar.lumbi(&state, &t.painter, true)?;
    assert!(t.bar.lumbi_tip(Key::Copy, &state).is_none());
    looked_at(&t, "lumbi-rows")
}

/// A whole job in its panel: its steps, what it asks and the chats, whatever edge the bar is on. The click that opened it is
/// still the widget's all along; each key is where it is seen; and what shows something hides it from the same place.
#[test]
fn a_job_in_its_panel() -> Result<()> { worked(&[(Look::Islands, Edge::Bottom), (Look::Base, Edge::Bottom)]) }
#[test]
fn a_job_in_its_panel_at_the_top_and_at_a_side() -> Result<()> { worked(&[(Look::Islands, Edge::Top), (Look::Islands, Edge::Left)]) }

fn worked(looks: &[(Look, Edge)]) -> Result<()> {
    for &(look, position) in looks {
        let mut t = with(look, position, 1.0)?;
        let mut state = Lumbi::new(false, true);
        t.bar.lumbi(&state, &t.painter, true)?;
        let (x, y) = t.bar.widget_foot(OF);
        state.open(&mut t.bar, &t.painter)?;
        t.bar.open(Some(PANEL))?;
        let left = position.stands() && !t.bar.apart();
        let mut toggles = [None; 2];
        for second in 0..=24 {
            state.act_job(second);
            t.bar.lumbi(&state, &t.painter, true)?;
            assert!(t.bar.hit(x, y) == Some(Hit::Widget(OF)) || left && t.bar.hit(x, y).is_none(), "{look:?} {position:?} {second}");
            let at = t.bar.panel_at(PANEL);
            let keys = &t.bar.lumbi_keys();
            let has = |key: Key| keys.iter().any(|k| k.1 == key);
            let folds = |k: &&(Shape, Key)| matches!(k.1, Key::Steps(_));
            assert_eq!((has(Key::Approve), keys.iter().any(|k| folds(&k)), has(Key::Delete(None))), (matches!(second, 17 | 18), matches!(second, 21 | 22 | 24), second == 23), "{second}");
            for (a, key) in keys {
                let hit = t.bar.hit(at.x + t.bar.px(EDGE) + a.x + a.w / 2.0, at.y + t.bar.px(EDGE) + a.y + a.h / 2.0);
                assert!(hit == Some(Hit::Lumbi(*key)), "{look:?} {position:?} {second} {key:?}");
            }
            for (toggle, key) in toggles.iter_mut().zip([keys.iter().find(folds), keys.iter().find(|k| k.1 == Key::Chats)]) {
                let Some(place) = key.map(|k| at.y + k.0.y) else { continue };
                assert!((toggle.replace(place).unwrap_or(place) - place).abs() < 1.0, "{look:?} {position:?} {second}");
            }
            let steps = t.bar.lumbi_lines().filter(|r| matches!(r.has, Has::Step(_))).count();
            assert_eq!(steps, match second { 0..=2 | 21 | 23 => 0, 3..=20 => 4, _ => 10 }, "{second}");
            if matches!(second, 1 | 4 | 11 | 17 | 21 | 22 | 23 | 24) { looked_at(&t, &format!("lumbi-job-{look:?}-{position:?}-{second}"))?; }
        }
        // (A chat goes with a second press on the same place.)
        state.turns_chats(Key::Chats);
        let id = state.chats.all.list().last().unwrap().id;
        t.bar.lumbi(&state, &t.painter, true)?;
        let bin = |t: &Seen| t.bar.lumbi_keys().iter().rfind(|k| k.1 == Key::Delete(Some(id))).unwrap().0;
        let was = bin(&t);
        state.turns_chats(Key::Delete(Some(id)));
        t.bar.lumbi(&state, &t.painter, true)?;
        let (at, now) = (t.bar.panel_at(PANEL), bin(&t));
        assert!(now.x < was.x + was.w / 2.0 && now.x + now.w > was.x + was.w / 2.0);
        assert!(t.bar.hit(at.x + t.bar.px(EDGE) + was.x + was.w / 2.0, at.y + t.bar.px(EDGE) + was.y + was.h / 2.0) == Some(Hit::Lumbi(Key::Delete(Some(id)))));
        looked_at(&t, &format!("lumbi-deletes-{look:?}-{position:?}"))?;
        // (Pointed at, a chat is lit; and one is marked as the open one.)
        let chat = t.bar.lumbi_keys().iter().rfind(|k| matches!(k.1, Key::Chat(_))).unwrap().0;
        t.bar.point(Some((at.x + t.bar.px(EDGE) + chat.x + 30.0, at.y + t.bar.px(EDGE) + chat.y + chat.h / 2.0)))?;
        looked_at(&t, &format!("lumbi-pointed-{look:?}-{position:?}"))?;
        t.bar.point(None)?;
        state.turns_chats(Key::Chats);
        t.bar.lumbi(&state, &t.painter, true)?;
        // (Shut and open again, the chat is still there.)
        t.bar.open(None)?;
        state.open(&mut t.bar, &t.painter)?;
        assert!(state.chats.all.turns().len() == 4 && state.chats.all.list().count() == 2 && state.job.is_none());
    }
    Ok(())
}

/// Through the trial of a conversation, with its panel open and shut: the microphone's key is there while it lasts, the yes
/// only while something is asked, all of them where they are seen; and what it says fits.
#[test]
fn a_conversation_in_its_panel() -> Result<()> {
    for (look, position) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Top)] {
        let mut t = with(look, position, 1.0)?;
        let mut state = Lumbi::new(false, true);
        t.bar.lumbi(&state, &t.painter, true)?;
        state.open(&mut t.bar, &t.painter)?;
        t.bar.open(Some(PANEL))?;
        for second in 0..=24 {
            state.act_live(second);
            t.bar.lumbi(&state, &t.painter, true)?;
            let (at, keys) = (t.bar.panel_at(PANEL), &t.bar.lumbi_keys());
            let has = |key: Key| keys.iter().any(|k| k.1 == key);
            let live = (1..24).contains(&second);
            assert_eq!((state.live.is_some(), has(Key::Mute), has(Key::Stop), has(Key::Approve)), (live, live, live, (14..17).contains(&second)), "{second}");
            for (a, key) in keys {
                let hit = t.bar.hit(at.x + t.bar.px(EDGE) + a.x + a.w / 2.0, at.y + t.bar.px(EDGE) + a.y + a.h / 2.0);
                assert!(hit == Some(Hit::Lumbi(*key)), "{look:?} {second}");
            }
            if matches!(second, 2 | 4 | 6 | 8 | 12 | 14 | 20 | 24) { looked_at(&t, &format!("live-{look:?}-{second}"))?; }
        }
    }
    Ok(())
}

fn typed(state: &mut Lumbi, text: &str, answer: &str) {
    state.says(text);
    state.answer = answer.into();
    state.tells();
}

/// With much said, only what is seen of it is painted, when it opens and when it rolls; it stays at its foot until the person rolls
/// it, and then what they read stays there while it goes on; and what they say brings them back.
#[test]
fn a_long_chat_is_painted_as_far_as_it_is_seen() -> Result<()> {
    let mut t = with(Look::Islands, Edge::Bottom, 1.0)?;
    let mut state = Lumbi::new(false, false);
    for n in 0..100 { typed(&mut state, &format!("orden {n}"), &"Una respuesta de unas cuantas palabras que ocupa más de una línea. ".repeat(3)); }
    t.bar.lumbi(&state, &t.painter, true)?;
    state.open(&mut t.bar, &t.painter)?;
    t.bar.open(Some(PANEL))?;
    let lines = |t: &Seen| t.bar.lumbi_lines().count();
    let place = |t: &Seen| t.bar.lumbi_scrolled().unwrap();
    let foot = place(&t);
    assert!(lines(&t) < 40 && foot > 4000.0, "{} {foot}", lines(&t));
    let at = t.bar.panel_at(PANEL);
    let over = (at.x + at.w / 2.0, at.y + at.h / 2.0);
    for _ in 0..12 { assert!(t.bar.lumbi_rolls(&t.painter, &state, over, 1.0)?); }
    assert!(place(&t) < foot - 700.0 && lines(&t) < 60, "{}", lines(&t));
    looked_at(&t, "chat-rolled")?;
    // (Something comes at the foot: what is read doesn't move.)
    let read = place(&t);
    state.answer = "Algo más.".into();
    state.tells();
    t.bar.lumbi(&state, &t.painter, true)?;
    assert_eq!(place(&t), read);
    typed(&mut state, "y otra", "Sí.");
    t.bar.lumbi(&state, &t.painter, true)?;
    assert!(place(&t) > foot);
    assert!(!t.bar.lumbi_rolls(&t.painter, &state, (0.0, 0.0), 1.0)?, "it isn't over it");
    Ok(())
}

/// What is heard is written as it comes, and settles there: the same line from the first word to the last; and so is the answer.
#[test]
fn what_is_heard_settles_in_its_place() -> Result<()> {
    let mut t = with(Look::Islands, Edge::Bottom, 1.0)?;
    let mut state = Lumbi::new(false, true);
    t.bar.lumbi(&state, &t.painter, true)?;
    state.open(&mut t.bar, &t.painter)?;
    t.bar.open(Some(PANEL))?;
    let mut all = Vec::new();
    for second in 0..=9 {
        state.act_live(second);
        t.bar.lumbi(&state, &t.painter, true)?;
        all.push(t.bar.lumbi_lines().filter_map(|r| if let Has::Said(said) = &r.has { Some(said.words.visual().clone()) } else { None }).collect::<Vec<_>>());
    }
    let first = &all[3][0];
    assert!(all[4..].iter().all(|lines| lines[0] == *first), "one line, from its first words on");
    let answer = &all[7][1];
    assert!(all[8..].iter().all(|lines| lines[1] == *answer));
    assert_eq!(all.iter().map(Vec::len).collect::<Vec<_>>(), [0, 0, 0, 1, 1, 1, 1, 2, 2, 3]);
    Ok(())
}

fn played(looks: &[(Look, Edge)]) -> Result<()> {
    for &(look, position) in looks {
        let mut t = Seen::with(Settings { look, position, widgets: vec![OF], ..Settings::default() }, 1.0)?;
        let mut state = Lumbi::new(false, true);
        t.bar.lumbi(&state, &t.painter, true)?;
        let (x,y) = t.bar.widget_foot(OF);
        assert!(t.bar.hit(x,y) == Some(Hit::Widget(OF)), "{look:?} {position:?}");
        state.open(&mut t.bar, &t.painter)?;
        t.bar.open(Some(PANEL))?;
        // (Its pill leaves the row for the panel at a side, as any other's does: there is nothing where it was.)
        let left = position.stands() && !t.bar.apart();
        for second in 0..=24 {
            state.play(second);
            t.bar.lumbi(&state, &t.painter, true)?;
            assert!(t.bar.hit(x,y) == Some(Hit::Widget(OF)) || left && t.bar.hit(x, y).is_none(), "{look:?} {position:?} {second}");
            let at = t.bar.panel_at(PANEL);
            let keys = &t.bar.lumbi_keys();
            assert_eq!(keys.iter().any(|k| k.1 == Key::Approve), matches!(second, 8 | 9 | 12 | 13 | 15 | 16), "{second}");
            assert_eq!(keys.iter().any(|k| k.1 == Key::Continue), second == 19);
            assert_eq!(keys.iter().any(|k| k.1 == Key::Stop), state.task.phase().busy() || second == 19);
            for (a, key) in keys {
                let hit = t.bar.hit(at.x + t.bar.px(EDGE) + a.x + a.w/2.0, at.y + t.bar.px(EDGE) + a.y + a.h/2.0);
                assert!(hit == Some(Hit::Lumbi(*key)), "{look:?} {position:?} {second}");
            }
            if second == 12 || (matches!(second, 3 | 16 | 17 | 19 | 21 | 23) && position == Edge::Bottom) {
                looked_at(&t, &format!("lumbi-{look:?}-{position:?}-{second}"))?;
            }
        }
        t.bar.open(None)?;
        t.bar.lumbi(&state, &t.painter, false)?;
        assert!(!t.bar.has(Part::Lumbi));
    }
    Ok(())
}
