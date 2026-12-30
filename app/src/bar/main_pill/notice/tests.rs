use crate::bar::seen::{SIZE, Seen, looked_at};
use super::*;
use lumbak_core::pill::{Greeting, Track};
use lumbak_core::settings::{Look, Settings};
use lumbak_core::toast::{Button, Go, Reply};
use std::time::Duration;

const LONG: &str = "Somebody has written something long enough to need more than one line of a card, and then some more of it, so that it is seen how it ends when it takes more than two";

fn seen(look: Look, position: Edge, scale: f32) -> Result<Seen> {
    let mut seen = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
    seen.bar.say(&Face::Media(Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(1), playing: true }), &mut seen.icons, None)?;
    Ok(seen)
}

fn note(id: u32, title: &str, text: &str) -> Notification {
    Notification { id, title: title.into(), text: text.into(), sender: Seen::app(id as usize % 4), call: false, code: lumbak_core::code::of(title, text) }
}

fn carries(buttons: &[(&str, Tone)], reply: bool) -> Extra {
    let go = || Go::App("made up".into());
    let buttons = buttons.iter().map(|(label, tone)| Button { label: label.to_string(), go: go(), tone: *tone }).collect();
    Extra { buttons, reply: reply.then(|| Reply { input: "box".into(), hint: "Type a reply".into(), go: go() }), ..Extra::default() }
}

fn comes(t: &mut Seen, note: &Notification, extra: Option<&Extra>, more: usize) -> Result<()> {
    t.bar.notice(&t.painter, Some(&Notice { note, name: "Made-up mail", extra, more, until: Some(Instant::now() + Duration::from_secs(6)) }), &mut t.icons)
}

fn goes(t: &mut Seen) -> Result<()> {
    t.bar.notice(&t.painter, None, &mut t.icons)
}

/// In the looks of older Windows it comes as theirs did: whole on the screen on every edge, clear of the bar, what is on it
/// answers where it is, and nothing is left of it after.
#[test]
fn older_windows_have_their_own() -> Result<()> {
    for look in [Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
        for (edge, scale) in Edge::ALL.into_iter().zip([1.0, 1.25, 1.5, 1.0]) {
            let mut t = seen(look, edge, scale)?;
            let shut = t.bar.shapes();
            let carries = carries(&[("Mark as read", Tone::Plain), ("Later", Tone::Plain)], true);
            comes(&mut t, &note(1, "Somebody", LONG), Some(&carries), 0)?;
            let at = t.bar.notice_at().unwrap();
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32, "{look:?} {edge:?} {at:?}");
            assert!(t.bar.shapes() == shut, "{look:?} {edge:?}: the bar moved");
            for spot in [Spot::Dismiss(1), Spot::Act(1, 1), Spot::Send(1), Spot::Answer(1), Spot::Note(1)] {
                let Some(&(s, _)) = t.bar.notice.as_ref().unwrap().spots.iter().find(|s| s.1 == spot) else {
                    assert!(spot == Spot::Note(1), "{look:?} {edge:?} {spot:?}");
                    continue;
                };
                assert!(t.bar.beneath(at.x + s.x + 3.0 * scale, at.y + s.y + s.h / 2.0) == Some(Hit::Home(spot)), "{look:?} {edge:?} {spot:?}");
            }
            looked_at(&t, &format!("notice-{look:?}-{edge:?}"))?;
            // Another in its place, and a call, and none.
            comes(&mut t, &note(2, "Somebody else", "Short"), None, 1)?;
            looked_at(&t, &format!("notice-{look:?}-{edge:?}-short"))?;
            goes(&mut t)?;
            assert!(t.bar.notice_at().is_none() && t.bar.shapes() == shut && t.bar.beneath(at.x + at.w / 2.0, at.y + at.h / 2.0) != Some(Hit::Home(Spot::Note(1))), "{look:?} {edge:?}");
        }
    }
    Ok(())
}

/// On every edge, in both looks and at any scale it is whole on the screen, its foot stays in the row's line (or it
/// stands over the bar), what is on it answers where it is, and after it the bar is as it was.
#[test]
fn the_pill_grows_into_it_and_back() -> Result<()> {
    for look in [Look::Islands, Look::Base] {
        for (edge, scale) in Edge::ALL.into_iter().zip([1.0, 1.25, 1.5, 1.0]) {
            let mut t = seen(look, edge, scale)?;
            let shut = t.bar.shapes();
            let carries = carries(&[("Mark as read", Tone::Plain), ("Later", Tone::Plain)], true);
            comes(&mut t, &note(1, "Somebody", LONG), Some(&carries), 0)?;
            let at = t.bar.notice_at().unwrap();
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32, "{look:?} {edge:?} {at:?}");
            let (over, row) = (t.bar.screen.lay(at), t.bar.screen.lay(shut[Part::Apps as usize]));
            let foot = if look == Look::Islands && !edge.stands() { row.y + row.h } else { row.y - t.bar.above() };
            assert_eq!(over.y + over.h, foot, "{look:?} {edge:?}");
            for spot in [Spot::Dismiss(1), Spot::Act(1, 1), Spot::Send(1), Spot::Answer(1)] {
                let (s, _) = *t.bar.notice.as_ref().unwrap().spots.iter().find(|s| s.1 == spot).unwrap();
                assert!(t.bar.beneath(at.x + s.x + 3.0 * scale, at.y + s.y + s.h / 2.0) == Some(Hit::Home(spot)), "{look:?} {edge:?} {spot:?}");
            }
            assert!(t.bar.beneath(at.x + 4.0, at.y + at.h / 2.0) == Some(Hit::Home(Spot::Note(1))));
            assert!(!t.bar.on_notice());
            t.bar.point(Some((at.x + 4.0, at.y + at.h / 2.0)))?;
            assert!(t.bar.on_notice());
            looked_at(&t, &format!("notice-{look:?}-{edge:?}"))?;
            goes(&mut t)?;
            assert!(t.bar.shapes() == shut && !t.bar.on_notice() && t.bar.told(false), "{look:?} {edge:?}");
            assert!(t.bar.beneath(at.x + at.w / 2.0, at.y + at.h / 2.0) != Some(Hit::Home(Spot::Note(1))));
        }
    }
    Ok(())
}

/// One of new mail: what can be done to the message is on its card, whole, in every language.
#[test]
fn new_mail_has_its_keys_at_hand() -> Result<()> {
    for (language, name, _) in crate::lang::measured() {
        crate::lang::choose(language);
        let labels = crate::feeds::mail::keys();
        let mut t = seen(Look::Islands, Edge::Bottom, 1.5)?;
        let extra = carries(&labels.map(|label| (label, Tone::Plain)), false);
        comes(&mut t, &note(1, "Somebody", "Lunch on Friday? · name@example.com"), Some(&extra), 0)?;
        let (at, spots) = (t.bar.notice_at().unwrap(), &t.bar.notice.as_ref().unwrap().spots);
        for n in 0..3 {
            let (key, _) = spots.iter().find(|s| s.1 == Spot::Act(1, n)).unwrap();
            assert!(key.x + key.w <= at.w && key.y + key.h <= at.h && crate::lang::fits(labels[n], t.bar.dim.measure(labels[n])?.0 + t.bar.px(16.0), key.w), "{name} {n}");
        }
        looked_at(&t, &format!("mail-{name}"))?;
    }
    Ok(())
}

/// The next one comes on the same card, as high as it needs; and the pill goes on saying what it said under it.
#[test]
fn the_next_takes_the_same_card() -> Result<()> {
    let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
    comes(&mut t, &note(1, "Somebody", LONG), Some(&carries(&[("Mark as read", Tone::Plain)], false)), 1)?;
    let first = t.bar.notice_at().unwrap();
    looked_at(&t, "notice-one-more")?;
    t.bar.say(&Face::Idle(Greeting::Evening), &mut t.icons, None)?;
    comes(&mut t, &note(2, "", "Hello"), None, 0)?;
    let second = t.bar.notice_at().unwrap();
    assert!(second.h < first.h && second.w == first.w && second.y + second.h == first.y + first.h);
    assert!(t.bar.notice.as_ref().unwrap().spots.iter().all(|(_, spot)| matches!(spot, Spot::Note(2) | Spot::Dismiss(2))));
    looked_at(&t, "notice-short")?;
    goes(&mut t)?;
    assert_eq!(t.bar.shapes()[1].w, t.bar.faces[0].size().0 as f32);
    Ok(())
}

/// One that comes from who is being answered takes the place of theirs: the box and what is typed in it stay, painted once.
#[test]
fn who_goes_on_doesnt_cut_the_answer() -> Result<()> {
    for look in [Look::Islands, Look::Base] {
        let mut t = seen(look, Edge::Bottom, 1.0)?;
        let (extra, sender) = (carries(&[], true), Seen::app(1));
        let one = |id, text: &str| Notification { sender: sender.clone(), ..note(id, "Somebody", text) };
        comes(&mut t, &one(1, "Hello"), Some(&extra), 0)?;
        t.bar.answer(&t.painter, 1)?;
        t.bar.answer_typed(&t.painter, "half of an ans".encode_utf16())?;
        looked_at(&t, &format!("goes-on-{look:?}-before"))?;
        // (A text of two lines puts the box lower: another takes its place, with the same in it.)
        for (id, text, stays) in [(2, "Are you there?", true), (3, LONG, false)] {
            t.bar.answer_goes_on(id);
            comes(&mut t, &one(id, text), Some(&extra), 0)?;
            let card = t.bar.notice.as_mut().unwrap();
            assert!(card.answer(id).is_some() && card.answer(id - 1).is_none());
            assert_eq!(card.pieces.parts.iter().any(|p| p.key == Key::Cross && p.new), false);
            assert_eq!(card.pieces.parts.iter().any(|p| matches!(p.key, Key::Note(..)) && !p.new), stays, "{text}");
            assert!(card.spots.iter().any(|s| s.1 == Spot::Send(id)) && !card.spots.iter().any(|s| s.1 == Spot::Send(id - 1)));
            assert!(t.bar.typing_to() == Some((id, true)));
            looked_at(&t, &format!("goes-on-{look:?}-{id}"))?;
        }
        assert_eq!(t.bar.answer_sent(&t.painter, 3)?.as_deref(), Some("half of an ans"));
    }
    Ok(())
}

/// Two that are the same paint nothing, and only the count is painted when another comes to wait.
#[test]
fn it_paints_what_changes() -> Result<()> {
    let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
    let (one, extra) = (note(1, "Somebody", "Hello"), carries(&[("Later", Tone::Plain)], false));
    comes(&mut t, &one, Some(&extra), 0)?;
    let body = |t: &Seen| t.bar.notice.as_ref().unwrap().pieces.parts.iter().map(|p| p.new).collect::<Vec<_>>();
    comes(&mut t, &one, Some(&extra), 0)?;
    assert_eq!(body(&t), [true; 6], "it isn't gone through");
    comes(&mut t, &one, Some(&extra), 1)?;
    assert_eq!(body(&t), [false, false, false, false, true, false]);
    Ok(())
}

/// Every monitor's bar has its card, if all are to; but while the one of a bar is read the others tell of it in a line, and have it again after.
#[test]
fn it_is_read_on_one_monitor() -> Result<()> {
    let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
    let mut screen = Screen::unseen(&t.engine, SIZE.0, SIZE.1, 1.0)?;
    // (Beside it: at the same place it would be a part of the same monitor's.)
    screen.rect = RECT { left: 30_000, right: 30_000 + SIZE.0, ..t.bar.screen.rect };
    let other = Bar::new(&t.engine, &t.painter, &Sound::new(&t.painter)?, screen, t.bar.lift, &t.bar.chosen)?;
    let mut bars = [t.bar, other];
    let (mut mind, now) = (crate::Mind::new(), Instant::now());
    mind.state.note(note(1, "Somebody", "Hello"), now);
    let mut cards = |bars: &mut [Bar; 2]| -> Result<[bool; 2]> {
        mind.state.point(crate::reader(bars).is_some(), now);
        mind.speak(&t.painter, bars, &mut t.icons)?;
        assert!(crate::all_told(bars, true));
        Ok(bars.each_ref().map(Bar::noticed))
    };
    assert_eq!(cards(&mut bars)?, [true, false], "the main one's, to begin with");
    for bar in &mut bars { bar.chosen.notices_on = lumbak_core::settings::ALL.into(); }
    assert_eq!(cards(&mut bars)?, [true, true]);
    for n in [0, 1] {
        bars[n].pointer = Some(bars[n].pill_middle());
        assert!(!crate::all_told(&bars, true));
        assert_eq!(cards(&mut bars)?, [n == 0, n == 1]);
        bars[n].pointer = None;
        assert_eq!(cards(&mut bars)?, [true, true]);
    }
    Ok(())
}

/// From the card to the line of the pill that says the same, and back: the picture and the title are never two nor none.
/// (With LUMBAK_SHOTS, pictures of its way for somebody to look at.)
#[test]
fn what_both_have_goes_from_one_to_the_other() -> Result<()> {
    for (look, edge, scale) in [(Look::Islands, Edge::Bottom, 1.0), (Look::Islands, Edge::Top, 1.5), (Look::Islands, Edge::Left, 1.0), (Look::Base, Edge::Bottom, 1.0)] {
        let mut t = seen(look, edge, scale)?;
        let (one, extra) = (note(1, "Somebody", "Something they say"), carries(&[("Open it", Tone::Plain)], false));
        let line = |t: &mut Seen| t.bar.say(&Face::Notification(one.clone()), &mut t.icons, None);
        comes(&mut t, &one, Some(&extra), 0)?;
        assert!(t.bar.said_line(1)?.is_none(), "the pill says something else");
        line(&mut t)?;
        let row = look == Look::Islands && !edge.stands();
        assert_eq!((t.bar.said_line(1)?.is_some(), t.bar.said_line(2)?.is_some()), (row, false), "{look:?} {edge:?}");
        if std::env::var_os("LUMBAK_SHOTS").is_none() || !row {
            goes(&mut t)?;
            assert!(!t.bar.noticed());
            comes(&mut t, &one, Some(&extra), 0)?;
            assert!(t.bar.noticed() && !t.bar.gone.iter().any(|gone| row && gone.is::<Card>()), "{look:?} {edge:?}");
            continue;
        }
        const TIMES: [u64; 8] = [15, 45, 80, 120, 170, 220, 290, 600];
        let keep = |t: &Seen, name: &str| -> Result<()> {
            for (n, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &TIMES)?.iter().enumerate() {
                shot.keep(&format!("line-{edge:?}-{name}-{n}").to_lowercase())?;
            }
            Ok(())
        };
        keep(&t, "card")?;
        goes(&mut t)?;
        keep(&t, "away")?;
        comes(&mut t, &one, Some(&extra), 0)?;
        keep(&t, "back")?;
    }
    Ok(())
}

/// A code to sign in with is shown big and copied from there, on every edge, however many its digits are; once it is
/// copied its plates are green, and with the next one they aren't.
#[test]
fn a_code_is_shown_big_and_copied() -> Result<()> {
    for (look, edge, scale, text, code) in [
        (Look::Islands, Edge::Bottom, 1.0, "482 913 is your made-up code", "482913"),
        (Look::Islands, Edge::Left, 1.25, "Your code is 4829", "4829"),
        (Look::Base, Edge::Top, 1.5, "Your code is 48291300", "48291300"),
        (Look::Base, Edge::Right, 1.0, "Your code is 48291", "48291"),
    ] {
        let mut t = seen(look, edge, scale)?;
        let one = note(1, "A made-up bank with a name that is far longer than there is room for on it", text);
        comes(&mut t, &one, Some(&carries(&[("Mark as read", Tone::Plain)], true)), 2)?;
        assert_eq!(t.bar.code(1).as_deref(), Some(code));
        assert_eq!(t.bar.code(2), None);
        let at = t.bar.notice_at().unwrap();
        let all = t.bar.plates(code.len(), at.w - 2.0 * t.bar.px(EDGE) - t.bar.px(CROSS + AWAY));
        assert!(all.windows(2).all(|two| two[0].x + two[0].w < two[1].x), "{all:?}");
        let last = all[all.len() - 1];
        assert!(last.w >= t.bar.px(BIG) && last.x + last.w <= at.w - t.bar.px(EDGE + CROSS), "{all:?}");
        let spots = &t.bar.notice.as_ref().unwrap().spots;
        assert!(!spots.iter().any(|(_, s)| matches!(s, Spot::Act(..) | Spot::Answer(_))));
        let (key, _) = *spots.iter().find(|s| s.1 == Spot::Copy(1)).unwrap();
        assert!(t.bar.beneath(at.x + key.x + key.w / 2.0, at.y + key.y + key.h / 2.0) == Some(Hit::Home(Spot::Copy(1))));
        looked_at(&t, &format!("code-{}", code.len()))?;

        t.bar.copied(2);
        assert!(t.bar.notice.as_ref().unwrap().copied.is_none(), "another's");
        t.bar.copied(1);
        comes(&mut t, &one, None, 2)?;
        assert_eq!(t.bar.notice.as_ref().unwrap().green.len(), code.len());
        looked_at(&t, &format!("copied-{}", code.len()))?;
        comes(&mut t, &note(2, "Somebody", "Your code is 7777"), None, 0)?;
        assert!(t.bar.notice.as_ref().unwrap().green.is_empty());
        comes(&mut t, &note(3, "Somebody", "Hello"), None, 0)?;
        assert_eq!(t.bar.code(3), None);
        let call = Notification { call: true, ..note(4, "Somebody", "Your code is 7777") };
        comes(&mut t, &call, None, 0)?;
        assert_eq!(t.bar.code(4), None);
    }
    Ok(())
}

/// Of a call that says which is which, one is green and the other red; and nothing comes with a panel open.
#[test]
fn a_call_has_its_colours() -> Result<()> {
    let mut t = seen(Look::Islands, Edge::Bottom, 1.0)?;
    let call = Extra { call: true, ..carries(&[("Answer", Tone::Good), ("Decline", Tone::Bad)], false) };
    let note = note(3, "Somebody is calling", "Made-up calls");
    t.bar.notice(&t.painter, Some(&Notice { note: &note, name: "Made-up calls", extra: Some(&call), more: 0, until: None }), &mut t.icons)?;
    let shot = t.seen("notice-call")?;
    let at = t.bar.notice_at().unwrap();
    let of = |n: usize| {
        let (s, _) = *t.bar.notice.as_ref().unwrap().spots.iter().find(|s| s.1 == Spot::Act(3, n)).unwrap();
        shot.at((at.x + s.x + 20.0) as i32, (at.y + s.y + s.h / 2.0) as i32)
    };
    let ([_, g, r, _], [_, no_g, no_r, _]) = (of(0), of(1));
    assert!(g > r + 40 && no_r > no_g + 40, "{:?} {:?}", of(0), of(1));
    t.bar.open(Some(Panel::Quick))?;
    assert!(!t.bar.noticed() && t.bar.told(true));
    Ok(())
}
