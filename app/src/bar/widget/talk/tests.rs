use super::super::super::row::fit::tests::Trial;
use super::super::super::seen::{Seen, looked_at};
use super::*;
use lumbak_core::settings::{Look, Settings};

const LOOKS: [(Look, Edge); 9] = [
    (Look::Islands, Edge::Bottom), (Look::Islands, Edge::Left), (Look::Islands, Edge::Top), (Look::Base, Edge::Bottom), (Look::Base, Edge::Right),
    (Look::Windows10, Edge::Bottom), (Look::Windows81, Edge::Bottom), (Look::Windows7, Edge::Bottom), (Look::WindowsVista, Edge::Bottom),
];

fn sound(muted: bool) -> Option<Sound> {
    Some(Sound { level: 0.6, muted })
}

fn call(app: String, seconds: u64) -> Call {
    let began = Instant::now().checked_sub(Duration::from_secs(seconds)).expect("the PC has been on for longer");
    Call { app, name: "A made-up chat with a name that no panel is wide enough for, from end to end".into(), began, microphone: sound(false), sound: sound(false), heard: false }
}

fn rings(app: String, told: bool) -> Rings {
    let tones = if told { [Tone::Bad, Tone::Good] } else { [Tone::Plain; 2] };
    let buttons = vec![("Decline".to_string(), tones[0]), ("Answer, with quite a few words".to_string(), tones[1])];
    Rings { id: 1, app, who: "Somebody with a made-up name that has no end at all".into(), buttons, keys: if told { Keys::Told { decline: 0, accept: 1 } } else { Keys::Words } }
}

/// In every look and on every edge: it takes room only while there is something to tell, a second more moves nothing, and
/// each key is under the pointer where it is, inside its pill, and on no other.
#[test]
fn it_is_there_only_during_a_call_and_its_keys_answer() -> Result<()> {
    for (look, position) in LOOKS {
        let mut t = Trial::with(Settings { look, position, ..Settings::default() })?;
        let mut tell = |bar: &mut Bar, call: Option<&Call>, rings: Option<&Rings>| -> Result<f32> {
            bar.talk(&t.painter, &mut t.icons, call, rings)?;
            Ok(bar.widget_wide(OF))
        };
        let bar = &mut t.bar;
        let (mut talking, calling) = (call("a".into(), 61), rings("b".into(), true));
        assert_eq!(tell(bar, None, None)?, 0.0, "{look:?}");
        assert!(bar.talk_keys().is_empty());
        let alone = tell(bar, Some(&talking), None)?;
        assert!(alone > 0.0, "{look:?}");
        assert_eq!(tell(bar, Some(&call("a".into(), 599)), None)?, alone, "{look:?}: another time, as wide");
        talking.microphone = sound(true);
        assert_eq!(tell(bar, Some(&talking), None)?, alone, "{look:?}: muted, as wide");
        let both = tell(bar, Some(&talking), Some(&calling))?;
        assert!(both > alone, "{look:?}");
        for told in [true, false] {
            tell(bar, Some(&talking), Some(&rings("b".into(), told)))?;
            let (keys, pill) = (bar.talk_keys(), bar.run(bar.in_row()[OF.part() as usize]));
            assert_eq!(keys.len(), if told || !bar.stands() { 6 } else { 4 }, "{look:?} {position:?}");
            let mut end = pill.0;
            for (key, at) in keys {
                let (from, long) = bar.run(at);
                assert!(from >= end && from + long <= pill.0 + pill.1 + 0.5, "{look:?} {position:?} {key:?}: {from} + {long} of {pill:?}");
                end = from + long;
                let (x, y) = bar.talk_foot(key).unwrap();
                assert!(bar.hit(x, y) == Some(Hit::Talk(key)), "{look:?} {position:?} {key:?}");
            }
        }
        // What is neither the icon nor a key is the pill's own: it brings the app too.
        let (x, y) = bar.talk_blank();
        assert!(bar.hit(x, y) == Some(Hit::Widget(OF)), "{look:?} {position:?}");
        assert!(tell(bar, None, Some(&calling))? < both);
        assert_eq!(tell(bar, None, None)?, 0.0);
        // And it isn't there when it is off.
        let mut chosen = bar.chosen().clone();
        chosen.turn(OF);
        bar.set(&chosen)?;
        assert_eq!(tell(bar, Some(&talking), Some(&calling))?, 0.0);
    }
    Ok(())
}

/// The time comes between the icon and the keys with the pointer on the pill, on whatever of it, and goes with it: one of those
/// two makes room, not the one under the pointer if there is room for that, and nothing on the other side moves; and always
/// there, none does.
#[test]
fn the_time_comes_between_the_icon_and_the_keys() -> Result<()> {
    for (look, position) in LOOKS {
        for cuts in [None, Some((10, 0)), Some((0, 10))] {
            let first = [Part::Talk, Part::Lumbi, Part::Load, Part::Ai, Part::Devices, Part::Pill, Part::Apps, Part::Notes, Part::Status, Part::Clock];
            let mut t = Seen::with(Settings { look, position, widgets: vec![OF], order: if cuts.is_some() { first } else { Settings::default().order }, order_cuts: cuts, ..Settings::default() }, 1.0)?;
            t.bar.talk(&t.painter, &mut t.icons, Some(&call(Seen::app(0), 754)), None)?;
            let (keys, wide, row) = (t.bar.talk_keys(), t.bar.widget_wide(OF), t.bar.in_row());
            assert!(!t.bar.times_call());
            let near = |a: Shape, b: Shape| (a.x - b.x).abs() <= 0.5 && (a.y - b.y).abs() <= 0.5 && a.w == b.w;
            for (key, _) in &keys {
                t.bar.point(None)?;
                let at = t.bar.talk_foot(*key).unwrap();
                t.bar.point(Some(at))?;
                let said = format!("{look:?} {position:?} {cuts:?} {key:?}");
                assert!(t.bar.times_call() && t.bar.widget_wide(OF) > wide, "{said}");
                let (before, long) = t.bar.time_out().unwrap();
                let moves = |key: Key| (key == Key::App) == before;
                let by = |key| if !moves(key) { 0.0 } else if before { -long } else { long };
                assert!(t.bar.talk_keys().iter().zip(&keys).all(|(is, was)| {
                    let (x, y) = t.bar.pair((by(was.0), 0.0));
                    is.0 == was.0 && near(is.1, Shape { x: was.1.x + x, y: was.1.y + y, ..was.1 })
                }), "{said}");
                assert!(moves(*key) || t.bar.hit(at.0, at.1) == Some(Hit::Talk(*key)), "{said}");
                let room = t.bar.run(row[OF.part() as usize]).0 - long >= t.bar.air();
                assert!(cuts.is_some() || t.bar.flat() || !room || !moves(*key), "{said}");
                let (now, pill) = (t.bar.in_row(), t.bar.run(row[OF.part() as usize]).0);
                let there = |n: usize| t.bar.has(Part::ALL[n].0) && n != OF.part() as usize;
                assert!(row.iter().zip(&now).enumerate().all(|(n, (was, is))| !there(n) || (t.bar.run(*was).0 < pill) == before || near(*was, *is)), "{said}");
            }
            t.bar.point(None)?;
            assert!(!t.bar.times_call() && t.bar.widget_wide(OF) == wide && t.bar.in_row() == row, "{look:?} {position:?}");
            t.bar.set(&Settings { talk_time: true, ..t.bar.chosen().clone() })?;
            t.bar.talk(&t.painter, &mut t.icons, Some(&call(Seen::app(0), 754)), None)?;
            let always = t.bar.widget_wide(OF);
            t.bar.point(t.bar.talk_foot(Key::App))?;
            assert!(t.bar.times_call() && always > wide && t.bar.widget_wide(OF) == always);
        }
    }
    Ok(())
}

/// The pointer leaves while the time is out: past an hour it is longer; and the call may end with it out.
#[test]
fn a_time_that_is_out_grows_and_goes_with_the_call() -> Result<()> {
    let mut t = Seen::with(Settings { widgets: vec![OF], ..Settings::default() }, 1.0)?;
    t.bar.talk(&t.painter, &mut t.icons, Some(&call("a".into(), 3_590)), None)?;
    t.bar.point(t.bar.talk_foot(Key::Microphone))?;
    let short = t.bar.time_out().unwrap().1;
    t.bar.talk.groups[0].time.as_mut().unwrap().1 = call("a".into(), 3_600).began;
    t.bar.talk(&t.painter, &mut t.icons, Some(&call("a".into(), 3_600)), None)?;
    assert!(t.bar.time_out().unwrap().1 > short);
    t.bar.talk(&t.painter, &mut t.icons, None, None)?;
    assert!(t.bar.time_out().is_none() && !t.bar.times_call() && t.bar.widget_wide(OF) == 0.0);
    Ok(())
}

/// While the user is heard there is a line around the icon, inside of its pill; not with the microphone muted.
#[test]
fn a_line_says_that_the_user_is_heard() -> Result<()> {
    for (n, (look, position)) in LOOKS.into_iter().enumerate() {
        let mut t = Seen::with(Settings { look, position, widgets: vec![OF], ..Settings::default() }, 1.0)?;
        let mut talking = Call { heard: true, ..call(Seen::app(0), 754) };
        t.bar.talk(&t.painter, &mut t.icons, Some(&talking), None)?;
        looked_at(&t, &format!("heard-{n}"))?;
        let voice = |t: &Seen| (t.bar.talk.groups[0].voice.to(), t.bar.talk.groups[0].voice.seen());
        let ((line, seen), high) = (voice(&t), t.bar.px(t.bar.high()));
        assert!(seen == 1.0 && line.x < 0.0 && line.h <= high, "{look:?}");
        talking.microphone = sound(true);
        t.bar.hears(Some(&talking))?;
        assert_eq!(voice(&t).1, 0.0, "{look:?}");
    }
    Ok(())
}

/// With no room for all, what it says goes and its keys stay, and answer where they are then.
#[test]
fn the_short_way_keeps_the_keys() -> Result<()> {
    let mut t = Trial::with(Settings { overflow: lumbak_core::settings::Overflow::Compress, ..Settings::default() })?;
    t.bar.talk(&t.painter, &mut t.icons, Some(&call("a".into(), 5)), Some(&rings("b".into(), true)))?;
    let whole = t.bar.widget_wide(OF);
    let many = (1..60).find(|many| t.apps(*many, 0).is_ok() && t.bar.fit.narrow[OF as usize]);
    assert!(many.is_some() && t.bar.widget_wide(OF) < whole);
    for (key, _) in t.bar.talk_keys() {
        let (x, y) = t.bar.talk_foot(key).unwrap();
        assert!(t.bar.hit(x, y) == Some(Hit::Talk(key)), "{key:?}");
    }
    Ok(())
}

/// As the compositor shows it: what is muted is seen in red. (`LUMBAK_SHOTS` keeps them.)
fn seen_in_red(some: std::ops::Range<usize>) -> Result<()> {
    for (n, (look, position)) in LOOKS.into_iter().enumerate().take(some.end).skip(some.start) {
        let mut t = Seen::with(Settings { look, position, widgets: vec![OF], ..Settings::default() }, 1.0)?;
        let mut icons = Icons::new();
        let icon = |rgb: [u8; 3]| Icon { w: 22, h: 22, bgra: [rgb[2], rgb[1], rgb[0], 255].repeat(22 * 22) };
        icons.have.insert(("a".into(), 22, false), Some(icon([88, 101, 242])));
        icons.have.insert(("b".into(), 22, false), Some(icon([30, 160, 220])));
        let mut talking = call("a".into(), 754);
        let red = |t: &Seen, name: &str, least: usize, looks: usize| -> Result<usize> {
            let mut found = 0;
            // (On a busy PC what fades may not be there yet at the first look.)
            for _ in 0..looks {
                let shot = t.seen(name)?;
                found = shot.px.iter().filter(|[b, g, r, _]| r.abs_diff(RED.R) < 8 && g.abs_diff(RED.G) < 10 && b.abs_diff(RED.B) < 10).count();
                if found > least {
                    break;
                }
            }
            Ok(found)
        };
        t.bar.talk(&t.painter, &mut icons, Some(&talking), None)?;
        assert_eq!(red(&t, &format!("talk-{n}-call"), 0, 1)?, 0, "{look:?}: nothing is muted");
        t.bar.point(t.bar.talk_foot(Key::Microphone))?;
        looked_at(&t, &format!("talk-{n}-over"))?;
        t.bar.point(None)?;
        talking.microphone = sound(true);
        t.bar.talk(&t.painter, &mut icons, Some(&talking), None)?;
        assert!(red(&t, &format!("talk-{n}-muted"), 150, 4)? > 150, "{look:?}");
        t.bar.talk(&t.painter, &mut icons, Some(&talking), Some(&Rings { who: "Alex Made-up".into(), ..rings("b".into(), true) }))?;
        assert!(red(&t, &format!("talk-{n}-rings"), 500, 4)? > 500, "{look:?}");
    }
    Ok(())
}

// (Each picture takes a second: in parts, which go at the same time.)
#[test]
fn what_is_muted_is_seen_in_red_on_islands() -> Result<()> {
    seen_in_red(0..2)
}

#[test]
fn what_is_muted_is_seen_in_red_on_one_bar() -> Result<()> {
    seen_in_red(2..5)
}

#[test]
fn what_is_muted_is_seen_in_red_on_windows_own() -> Result<()> {
    seen_in_red(5..8)
}
