use super::super::super::row::joined::tests::{day, tell};
use super::super::super::seen::{SIZE, Seen, looked_at};
use super::*;
use lumbak_core::month::Date;
use lumbak_core::settings::{Look, Settings};
use lumbak_core::toast::{Button, Extra, Go, Reply, Tone};

fn extra(n: usize) -> Extra {
    match n {
        0 => Extra { reply: Some(Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) }), ..Extra::default() },
        1 => Extra { buttons: vec![Button { label: "Mark as read".into(), go: Go::App("read".into()), tone: Tone::Plain }], ..Extra::default() },
        _ => Extra::default(),
    }
}

/// The pile there.
fn pile(t: &Seen, on: On) -> &Pile {
    t.bar.piled(on).unwrap()
}

/// So many made-up notifications, each app's in turn, are what there is: on the pills, and in that panel.
fn hold(t: &mut Seen, many: usize, new: usize, panel: Option<Panel>) -> Result<()> {
    let apps: Vec<String> = (0..many).map(|n| Seen::app(n % 5)).collect();
    let extras: Vec<Extra> = (0..many).map(extra).collect();
    let notes: Vec<_> = (0..many).map(|n| (n as u32 + 1, &apps[n][..], "Somebody", "This is a made-up message, long enough to be cut before its end by the cross of its card", &extras[n], &apps[n][..], std::time::SystemTime::now())).collect();
    let from: Vec<&str> = apps.iter().map(|app| &app[..]).collect();
    t.bar.heard(&t.painter, &mut t.icons, &from, new)?;
    let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &notes, quiet: None, off: None, volume: None };
    match panel {
        Some(Panel::Home) => t.bar.head(&t.painter, &home, &mut t.icons),
        Some(panel) => t.bar.aside(&t.painter, panel, &home, &mut t.icons),
        None => Ok(()),
    }
}

fn trial(look: Look, position: Edge, notifications: News, calendar_on_clock: bool) -> Result<Seen> {
    scaled(Settings { look, position, notifications, calendar_on_clock, ..Settings::default() }, 1.0)
}

fn scaled(chosen: Settings, scale: f32) -> Result<Seen> {
    let mut t = Seen::on(chosen, scale, ((SIZE.0 as f32 * scale) as i32, (SIZE.1 as f32 * scale) as i32))?;
    t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
    t.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
    Ok(t)
}

fn all() -> impl Iterator<Item = (Look, Edge)> {
    [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge)))
}

fn has(t: &Seen, is: impl Fn(Spot) -> bool) -> usize {
    t.bar.spots.iter().filter(|(_, spot)| is(*spot)).count()
}

fn whole(at: Shape) -> bool {
    at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32
}

/// Each option has them in one place, and no other shows them or says how many there are; also with the clock in the status pill.
#[test]
fn they_are_in_one_place() -> Result<()> {
    for (news, place) in [(News::Pill, Panel::Home), (News::Own, Panel::Widget(OF)), (News::Clock, Panel::Month)] {
        let mut t = trial(Look::Islands, Edge::Bottom, news, true)?;
        assert!(t.bar.news_panel() == place);
        for panel in [Panel::Home, Panel::Month] {
            hold(&mut t, 2, 2, Some(panel))?;
            assert_eq!(has(&t, |spot| matches!(spot, Spot::Note(_))), if panel == place { 2 } else { 0 }, "{news:?}");
        }
        assert_eq!(ALL.map(|on| t.bar.piled(on).is_some()), [news == News::Pill, news == News::Own, news == News::Clock], "{news:?}");
        assert_eq!(t.bar.has(Part::Notes), news == News::Own);
        // From one place to another.
        let to = if news == News::Pill { News::Clock } else { News::Pill };
        let chosen = Settings { notifications: to, ..t.bar.chosen().clone() };
        t.bar.set(&chosen)?;
        hold(&mut t, 2, 2, None)?;
        assert_eq!(ALL.map(|on| t.bar.piled(on).is_some()), [to == News::Pill, false, to == News::Clock], "{news:?}");
    }
    // (One engine to a thread.)
    let mut t = scaled(Settings { notifications: News::Clock, clock_in_status: true, ..Settings::default() }, 1.0)?;
    hold(&mut t, 2, 2, None)?;
    assert_eq!(ALL.map(|on| t.bar.piled(on).is_some()), [false, false, true]);
    // Turned off in the pill, they aren't there.
    let chosen = Settings { pill_notifications: false, notifications: News::Pill, ..t.bar.chosen().clone() };
    t.bar.set(&chosen)?;
    hold(&mut t, 2, 2, None)?;
    assert!(t.bar.piled(On::Pill).is_none() && t.bar.tail_long(true) == 0.0);
    drop(t);
    // Windows' own bars have panels of theirs, whatever is chosen.
    let mut t = trial(Look::Windows10, Edge::Bottom, News::Own, true)?;
    hold(&mut t, 2, 2, None)?;
    assert!(t.bar.news_panel() == Panel::Notes && !t.bar.has(Part::Notes) && ALL.iter().all(|on| t.bar.piled(*on).is_none()));
    Ok(())
}

/// Their own pill is there only with them, beside the status one, and nothing else moves for good; its panel comes out of
/// it whole on the screen, with all its cards do; and with the last of them both go.
#[test]
fn their_own_pill_comes_opens_and_goes() -> Result<()> {
    for (look, edge) in all() {
        let mut t = trial(look, edge, News::Own, false)?;
        hold(&mut t, 0, 0, None)?;
        let none = t.bar.shapes();
        assert!(!t.bar.has(Part::Notes));
        hold(&mut t, 7, 7, None)?;
        let row = t.bar.shapes();
        let (at, status) = (t.bar.run(row[Part::Notes as usize]), t.bar.run(row[Part::Status as usize]));
        assert!(whole(row[Part::Notes as usize]) && at.0 + at.1 <= status.0, "{look:?} {edge:?} {at:?}");
        assert_eq!((pile(&t, On::Own).icons.len(), at.1), (MOST, pile(&t, On::Own).long.0 + 2.0 * t.bar.ends()));
        assert!(t.bar.flyout_of(Hit::Widget(OF)) == Some(Panel::Widget(OF)));
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        let on = middle(row[Part::Notes as usize]);
        assert!(t.bar.beneath(on.0, on.1) == Some(Hit::Widget(OF)));
        looked_at(&t, &format!("notes-pill-{look:?}-{edge:?}"))?;

        hold(&mut t, 7, 7, Some(Panel::Widget(OF)))?;
        t.bar.open(Some(Panel::Widget(OF)))?;
        assert_eq!(has(&t, |spot| matches!(spot, Spot::Group(1) | Spot::Answer(_) | Spot::Act(..))), 1, "{look:?} {edge:?}");
        t.bar.unfold_app(1);
        hold(&mut t, 7, 0, Some(Panel::Widget(OF)))?;
        hold(&mut t, 7, 0, Some(Panel::Widget(OF)))?;
        assert!(t.bar.news.pieces.parts.iter().all(|part| !part.new), "{look:?} {edge:?}: nothing is painted for what is there");
        let panel = t.bar.panel_at(Panel::Widget(OF));
        assert!(whole(panel) && t.bar.glass_of(Panel::Widget(OF)).to() == panel, "{look:?} {edge:?} {panel:?}");
        assert!(has(&t, |spot| matches!(spot, Spot::Note(_))) >= 5 && has(&t, |spot| matches!(spot, Spot::Clear | Spot::Answer(1) | Spot::Send(1))) == 3);
        // (The first and the sixth are of one app: a stack, unfolded.)
        for wanted in [Spot::Clear, Spot::Dismiss(1), Spot::Dismiss(3), Spot::Answer(1)] {
            let (x, y) = t.bar.spots.iter().find(|s| s.1 == wanted).map(|s| middle(s.0)).unwrap();
            assert!(t.bar.beneath(panel.x + x, panel.y + y) == Some(Hit::Home(wanted)), "{look:?} {edge:?} {wanted:?}");
        }
        t.bar.answer(&t.painter, 1)?;
        t.bar.answer_typed(&t.painter, "Hi".encode_utf16())?;
        assert!(t.bar.answer_sent(&t.painter, 1)?.as_deref() == Some("Hi"));
        looked_at(&t, &format!("notes-panel-{look:?}-{edge:?}"))?;
        // One goes: the panel is lower, and the rest are the same cards.
        hold(&mut t, 2, 0, Some(Panel::Widget(OF)))?;
        assert!(t.bar.panel_at(Panel::Widget(OF)).h < panel.h, "{look:?} {edge:?} {} {}", t.bar.panel_at(Panel::Widget(OF)).h, panel.h);
        assert!(t.bar.news.pieces.parts.iter().all(|part| !part.new || matches!(part.key, super::super::super::main_pill::home::Key::Many(_) | super::super::super::main_pill::home::Key::Whole(..))), "{look:?} {edge:?}");
        hold(&mut t, 0, 0, None)?;
        assert!(t.bar.opened().is_none() && !t.bar.has(Part::Notes) && t.bar.shapes() == none, "{look:?} {edge:?}");
    }
    Ok(())
}

/// The clock takes the pile in, and is as it was without it; its panel has them over the month if that is there too, and fits;
/// once seen they are still there, and quiet; with none it says so.
#[test]
fn the_clock_has_them_by_the_time() -> Result<()> {
    for (look, edge) in all() {
        let mut t = trial(look, edge, News::Clock, true)?;
        let clock = |t: &Seen| t.bar.run(t.bar.shapes()[Part::Clock as usize]).1;
        let alone = clock(&t);
        hold(&mut t, 2, 2, None)?;
        let two = clock(&t);
        assert!(two > alone, "{look:?} {edge:?}");
        looked_at(&t, &format!("notes-mark-{look:?}-{edge:?}"))?;
        hold(&mut t, 12, 12, None)?;
        assert!(clock(&t) >= two && pile(&t, On::Clock).badge.is.2 == 2);
        t.bar.tell("26 Dec   12:35")?;
        assert!(whole(t.bar.shapes()[Part::Clock as usize]));
        t.bar.tell("12:34")?;
        hold(&mut t, 2, 2, Some(Panel::Month))?;
        t.bar.open(Some(Panel::Month))?;
        hold(&mut t, 2, 0, Some(Panel::Month))?;
        let panel = t.bar.panel_at(Panel::Month);
        assert!(!pile(&t, On::Clock).badge.is.1 && whole(panel), "{look:?} {edge:?} {panel:?}");
        let top = |is: Spot| t.bar.spots.iter().find(|s| s.1 == is).map(|s| s.0.y);
        assert!(top(Spot::Note(2)) < top(Spot::Earlier) || top(Spot::Earlier).is_none(), "{look:?} {edge:?}");
        looked_at(&t, &format!("notes-clock-{look:?}-{edge:?}"))?;
        t.bar.open(None)?;
        assert_eq!(clock(&t), two, "{look:?} {edge:?}");
        hold(&mut t, 0, 0, None)?;
        assert_eq!(clock(&t), alone, "{look:?} {edge:?}");
    }
    let mut t = trial(Look::Islands, Edge::Bottom, News::Clock, false)?;
    assert!(t.bar.flyout_of(Hit::Clock) == Some(Panel::Month));
    hold(&mut t, 0, 0, Some(Panel::Month))?;
    assert!(t.bar.spots.is_empty() && t.bar.dates.parts.len() == 1);
    Ok(())
}

fn spots(t: &Seen, is: Spot) -> Option<Shape> {
    t.bar.spots.iter().find(|s| s.1 == is).map(|s| s.0)
}

/// With the clock in the status pill they are by the time all the same, and a click of their own: it opens them alone, out of that
/// pill, and shuts them from the same place. The rest of the pill has the month under the quick settings, as ever.
#[test]
fn joined_the_clock_has_them_too() -> Result<()> {
    for ((look, edge), scale) in all().flat_map(|of| [1.0, 1.25, 1.5].map(|scale| (of, scale))) {
        let of = format!("{look:?} {edge:?} {scale}");
        let mut t = scaled(Settings { look, position: edge, notifications: News::Clock, clock_in_status: true, calendar_on_clock: true, ..Settings::default() }, scale)?;
        let screen = (SIZE.0 as f32 * scale, SIZE.1 as f32 * scale);
        let on = |t: &Seen, hit| t.bar.point_of(hit).and_then(|(x, y)| t.bar.hit(x, y));
        let run = |t: &Seen, part: Part| t.bar.run(t.bar.shapes()[part as usize]);
        let none = [Part::Status, Part::Pill].map(|part| run(&t, part).1);
        assert!(on(&t, Hit::Clock) == Some(Hit::Clock), "{of}");
        hold(&mut t, 7, 7, None)?;
        assert!(run(&t, Part::Status).1 > none[0] && run(&t, Part::Pill).1 == none[1], "{of}");
        // It ends in the pill, after the time.
        let (pile, status) = (t.bar.day_pile(), run(&t, Part::Status));
        assert!(pile.0 + pile.1 <= status.0 + status.1 && pile.0 > run(&t, Part::Clock).0, "{of}");
        let (x, y) = t.bar.point_of(Hit::Notes).unwrap();
        assert!(on(&t, Hit::Notes) == Some(Hit::Notes) && t.bar.meant(Hit::Notes) == Hit::Notes && t.bar.flyout_of(Hit::Notes) == Some(Panel::Month), "{of}");
        let time = t.bar.pair((pile.0 - 20.0 * scale, t.bar.pair((x, y)).1));
        assert!(t.bar.hit(time.0, time.1).map(|hit| t.bar.meant(hit)) == Some(Hit::System) && on(&t, Hit::Tray(0)) == Some(Hit::Tray(0)), "{of}");
        looked_at(&t, &format!("joined-notes-{look:?}-{edge:?}-{}-shut", scale * 100.0))?;

        let shut = t.bar.shapes();
        hold(&mut t, 7, 7, Some(Panel::Month))?;
        t.bar.open(Some(Panel::Month))?;
        hold(&mut t, 7, 0, Some(Panel::Month))?;
        looked_at(&t, &format!("joined-notes-{look:?}-{edge:?}-{}-open", scale * 100.0))?;
        let panel = t.bar.panel_at(Panel::Month);
        assert!(panel.x >= 0.0 && panel.y >= 0.0 && panel.x + panel.w <= screen.0 && panel.y + panel.h <= screen.1, "{of} {panel:?}");
        assert!(t.bar.glass_of(Panel::Month).to() == panel && (look == Look::Base || t.bar.status.to() == panel), "{of}");
        assert!(has(&t, |spot| matches!(spot, Spot::Note(_))) > 1 && spots(&t, Spot::Earlier).is_none(), "{of}");
        let card = spots(&t, Spot::Dismiss(3)).unwrap();
        assert!(t.bar.hit(panel.x + card.x + card.w / 2.0, panel.y + card.y + card.h / 2.0) == Some(Hit::Home(Spot::Dismiss(3))), "{of}");
        assert!(t.bar.hit(panel.x + 3.0, panel.y + panel.h / 2.0) == Some(Hit::Notes), "{of}");
        if look == Look::Base {
            assert!(t.bar.shapes() == shut && on(&t, Hit::Notes) == Some(Hit::Notes), "{of}");
        }
        t.bar.open(None)?;
        assert!(t.bar.shapes() == shut, "{of}");
        // With none it is as it was, and the panel says so.
        hold(&mut t, 0, 0, None)?;
        assert!(run(&t, Part::Status).1 == none[0] && on(&t, Hit::Clock) == Some(Hit::Clock), "{of}");
        hold(&mut t, 0, 0, Some(Panel::Month))?;
        assert!(t.bar.spots.is_empty() && t.bar.dates.parts.len() == 1, "{of}");
    }
    Ok(())
}

/// How many px of the two aren't the same, but for what a soft edge or the blur may differ.
fn apart(a: &lumbak_compose::Shot, b: &lumbak_compose::Shot) -> usize {
    a.px.iter().zip(&b.px).filter(|(a, b)| a.iter().zip(b.iter()).any(|(a, b)| a.abs_diff(*b) > 24)).count()
}

/// It ends as in `want`. (On a PC with few hands a picture may be of its way there: then it is looked at again.)
fn ends_as(t: &Seen, name: &str, want: &lumbak_compose::Shot) -> Result<()> {
    let mut off = 0;
    for _ in 0..4 {
        off = apart(&t.seen(name)?, want);
        if off < 60 {
            return Ok(());
        }
    }
    panic!("{name}: {off} px aren't as they were")
}

/// From one panel of the joined pill to the other, and with either option switched while one is open, what is seen in the end is what
/// would be there without that: nothing stays over it, nor out of sight. With Windows' animations, and without them.
#[test]
fn whatever_was_open_the_joined_pill_ends_the_same() -> Result<()> {
    for still in [false, true] {
        lumbak_compose::STILL.set(still);
        the_joined_pill_ends_the_same()?;
    }
    lumbak_compose::STILL.set(false);
    Ok(())
}

fn the_joined_pill_ends_the_same() -> Result<()> {
    let joined = Settings { notifications: News::Clock, clock_in_status: true, ..Settings::default() };
    let mut t = scaled(joined.clone(), 1.0)?;
    t.bar.days(&day(12))?;
    tell(&mut t)?;
    hold(&mut t, 2, 0, Some(Panel::Month))?;
    let shut = t.seen("joined-ends-shut")?;
    t.bar.open(Some(Panel::Month))?;
    let notes = t.seen("joined-ends-notes")?;
    t.bar.open(Some(Panel::Quick))?;
    let quick = t.seen("joined-ends-quick")?;
    assert!(apart(&notes, &quick) > 10_000 && apart(&shut, &notes) > 10_000);
    t.bar.open(Some(Panel::Month))?;
    ends_as(&t, "joined-ends-notes-again", &notes)?;
    t.bar.open(None)?;
    ends_as(&t, "joined-ends-shut-again", &shut)?;
    // Taken apart with each open, and joined with them open.
    for panel in [Panel::Month, Panel::Quick] {
        t.bar.open(Some(panel))?;
        t.bar.set(&Settings { clock_in_status: false, ..joined.clone() })?;
        assert!(t.bar.opened() == Some(panel) && t.bar.glass_of(panel).to() == t.bar.panel_at(panel));
        t.bar.open(None)?;
        t.seen(&format!("joined-ends-apart-{}", panel == Panel::Quick))?;
        t.bar.open(Some(panel))?;
        t.bar.set(&joined)?;
        assert!(t.bar.glass_of(panel).to() == t.bar.panel_at(panel));
        t.bar.open(None)?;
        ends_as(&t, &format!("joined-ends-back-{}", panel == Panel::Quick), &shut)?;
    }
    // Elsewhere from now on, their panel here has nothing more to show.
    t.bar.open(Some(Panel::Month))?;
    t.bar.set(&Settings { notifications: News::Pill, ..joined })?;
    assert!(t.bar.opened().is_none());
    Ok(())
}

/// How the joined pill goes from one of its panels to the other, and parts and joins with a pile: pictures for somebody to look at.
#[test]
fn pictures_of_the_joined_ones_way() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Left), (Look::Base, Edge::Bottom)] {
        let joined = Settings { look, position: edge, notifications: News::Clock, clock_in_status: true, ..Settings::default() };
        let mut t = scaled(joined.clone(), 1.0)?;
        t.bar.days(&day(12))?;
        tell(&mut t)?;
        hold(&mut t, 2, 1, Some(Panel::Month))?;
        t.seen("joined-way-before")?;
        let way = |t: &Seen, name: &str| -> Result<()> {
            for (at, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[15, 60, 110, 180, 280, 600])?.iter().enumerate() {
                shot.keep(&format!("joined-way-{look:?}-{edge:?}-{name}-{at}"))?;
            }
            Ok(())
        };
        for (name, to) in [("a-notes", Some(Panel::Month)), ("b-quick", Some(Panel::Quick)), ("c-notes", Some(Panel::Month)), ("d-shut", None)] {
            t.bar.open(to)?;
            way(&t, name)?;
        }
        for (name, on) in [("e-parts", false), ("f-joins", true)] {
            t.bar.set(&Settings { clock_in_status: on, ..joined.clone() })?;
            way(&t, name)?;
        }
    }
    Ok(())
}

/// At twice the size it is as long as twice; and with no room for all, only the newest is there, with the number.
#[test]
fn they_are_told_the_short_way_and_at_any_scale() -> Result<()> {
    let long = |scale: f32, pins: usize| -> Result<(f32, f32, bool)> {
        let mut t = Seen::on(Settings { notifications: News::Own, ..Settings::default() }, scale, (1000, 640))?;
        let apps: Vec<_> = (0..pins).map(|n| lumbak_platform::wins::Button { app: Seen::app(n % 5) + &n.to_string(), windows: Vec::new(), recent: 0 }).collect();
        t.bar.show(&t.painter, &mut t.icons, &apps, 0)?;
        hold(&mut t, 12, 0, None)?;
        looked_at(&t, &format!("notes-scale-{scale}-{pins}"))?;
        Ok((t.bar.widget_wide(OF), pile(&t, On::Own).long.1, t.bar.fit.narrow[OF as usize]))
    };
    let ((one, slim, narrow), (two, twice, _)) = (long(1.0, 3)?, long(2.0, 1)?);
    assert!(!narrow && one == slim + STEP && (twice - 2.0 * slim).abs() <= 2.0 && two >= twice);
    let (wide, slim, narrow) = long(1.0, 20)?;
    assert!(narrow && wide == slim, "{wide} {slim}");
    Ok(())
}

fn song(playing: bool) -> Face {
    Face::Media(lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody at all".into(), app: Seen::app(1), playing })
}

fn timer() -> Face {
    Face::Timer { kind: lumbak_core::timer::Kind::Focus, left: std::time::Duration::from_secs(1499), fraction: 0.5, paused: false }
}

/// The main pill is as much longer as its pile, whatever it says; what it says changes and nothing of the pile is painted or
/// takes another's place; all of it is within the pill and after the words; and with the last of them the pill is as it was.
#[test]
fn the_main_pill_has_them_at_its_end() -> Result<()> {
    for ((look, edge), scale) in all().zip([1.0, 1.25, 1.5, 1.0].into_iter().cycle()) {
        let mut t = scaled(Settings { look, position: edge, ..Settings::default() }, scale)?;
        let pill = |t: &Seen| t.bar.run(t.bar.shapes()[Part::Pill as usize]).1;
        let none = pill(&t);
        hold(&mut t, 1, 1, None)?;
        let one = pill(&t);
        hold(&mut t, 7, 7, None)?;
        assert!(none < one && one < pill(&t), "{look:?} {edge:?}");
        let parts: Vec<_> = pile(&t, On::Pill).icons.iter().map(|icon| icon.surface.visual().clone()).collect();
        let volume = lumbak_core::pill::Volume { level: 40, muted: false };
        for face in [song(true), timer(), Face::Volume(volume), song(false)] {
            t.bar.say(&face, &mut t.icons, None)?;
            let (long, said) = (pill(&t), t.bar.pair(t.bar.faces[0].size()).0 as f32);
            assert_eq!(long, said + t.bar.tail_long(false), "{look:?} {edge:?}");
            // (From the pill's middle: what is said ends before it, and it ends in the pill.)
            let (from, badge) = (t.bar.pile_at(On::Pill), pile(&t, On::Pill).badge.on.size());
            assert_eq!(t.bar.lean() + said / 2.0, from, "{look:?} {edge:?}");
            assert_eq!(from + t.bar.pile_long(On::Pill) + t.bar.px(END), long / 2.0);
            let (x, y) = t.bar.badge_in(badge.0 as f32, 2, false);
            let across = t.bar.pair((x + badge.0 as f32, y + badge.1 as f32)).1;
            assert!(t.bar.pair((x, y)).1 >= 1.0 && across < t.bar.px(t.bar.high()), "{look:?} {edge:?}");
        }
        assert!(parts.iter().eq(pile(&t, On::Pill).icons.iter().map(|icon| icon.surface.visual())));
        // A click on it is one on the pill.
        let at = t.bar.shapes()[Part::Pill as usize];
        let end = t.bar.pair((t.bar.run(at).0 + pill(&t) - 12.0, t.bar.pair((at.x, at.y)).1 + 20.0));
        assert!(t.bar.beneath(end.0, end.1) == Some(Hit::Pill), "{look:?} {edge:?}");
        // As a panel it has none, but where that is another glass.
        hold(&mut t, 7, 7, Some(Panel::Home))?;
        t.bar.open(Some(Panel::Home))?;
        assert_eq!(t.bar.news.out, look == Look::Islands);
        t.bar.open(None)?;
        assert!(!t.bar.news.out);
        hold(&mut t, 0, 0, None)?;
        t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
        assert_eq!((pill(&t), t.bar.lean()), (none, 0.0), "{look:?} {edge:?}");
    }
    Ok(())
}

/// With too many apps its pile is only the newest icon with the number, and whole again with room.
#[test]
fn a_full_row_has_the_newest_alone() -> Result<()> {
    let mut t = trial(Look::Islands, Edge::Bottom, News::Pill, false)?;
    hold(&mut t, 7, 7, None)?;
    let whole = t.bar.pill_long();
    for (pins, short) in [(18, true), (3, false)] {
        let apps: Vec<_> = (0..pins).map(|n| lumbak_platform::wins::Button { app: Seen::app(n % 5) + &n.to_string(), windows: Vec::new(), recent: 0 }).collect();
        t.bar.show(&t.painter, &mut t.icons, &apps, 0)?;
        assert_eq!(t.bar.fit.narrow[OF as usize], short);
        assert_eq!(t.bar.pill_long(), whole - if short { STEP } else { 0.0 });
        assert_eq!(pile(&t, On::Pill).icons.iter().map(|icon| icon.at.unwrap().1).collect::<Vec<_>>(), [true, !short]);
        looked_at(&t, &format!("pile-short-{short}"))?;
    }
    drop(t);
    // The same by the time in the joined pill, where it is still a click of its own.
    let mut t = scaled(Settings { notifications: News::Clock, clock_in_status: true, ..Settings::default() }, 1.0)?;
    hold(&mut t, 7, 7, None)?;
    let whole = t.bar.status_long();
    let apps: Vec<_> = (0..18).map(|n| lumbak_platform::wins::Button { app: Seen::app(n % 5) + &n.to_string(), windows: Vec::new(), recent: 0 }).collect();
    t.bar.show(&t.painter, &mut t.icons, &apps, 0)?;
    assert!(t.bar.fit.narrow[OF as usize] && t.bar.status_long() <= whole - STEP);
    assert!(t.bar.point_of(Hit::Notes).and_then(|(x, y)| t.bar.hit(x, y)) == Some(Hit::Notes));
    looked_at(&t, "pile-short-joined")?;
    Ok(())
}

/// The number is lit until all have been seen, and then another takes its place; another more changes only the figures.
#[test]
fn the_number_is_quiet_once_seen() -> Result<()> {
    let mut t = trial(Look::Islands, Edge::Bottom, News::Pill, false)?;
    let badge = |t: &Seen| (pile(t, On::Pill).badge.is.1, pile(t, On::Pill).badge.on.visual().clone());
    hold(&mut t, 2, 2, None)?;
    let two = badge(&t);
    hold(&mut t, 3, 1, None)?;
    assert!(two == badge(&t) && two.0);
    hold(&mut t, 3, 0, None)?;
    assert!(!badge(&t).0 && badge(&t).1 != two.1);
    Ok(())
}

/// The icon of who sent it goes from the card into the pile; with another there, or none, the card just goes.
#[test]
fn a_card_goes_into_the_pile() -> Result<()> {
    let mut t = trial(Look::Islands, Edge::Bottom, News::Pill, false)?;
    t.bar.say(&song(true), &mut t.icons, None)?;
    assert!(t.bar.newest_at(&Seen::app(0)).is_none());
    hold(&mut t, 2, 2, None)?;
    assert!(t.bar.newest_at(&Seen::app(0)).is_some() && t.bar.newest_at(&Seen::app(1)).is_none());
    let note = lumbak_core::pill::Notification { id: 1, title: "Somebody".into(), text: "Something they say".into(), sender: Seen::app(0), call: false, code: None };
    let notice = Notice { note: &note, name: "Made-up mail", extra: None, more: 0, until: None };
    t.bar.notice(&t.painter, Some(&notice), &mut t.icons)?;
    assert!(t.bar.news.out);
    let strips = std::env::var_os("LUMBAK_SHOTS").is_some();
    for name in ["card", "goes"] {
        if strips {
            for (n, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[15, 60, 110, 170, 240, 310, 380, 450, 700])?.iter().enumerate() {
                shot.keep(&format!("pile-{name}-{n}"))?;
            }
        }
        t.bar.notice(&t.painter, None, &mut t.icons)?;
    }
    assert!(!t.bar.news.out && !t.bar.noticed());
    Ok(())
}

/// How it comes, takes another in, is seen, stays while the pill says something else, and goes: pictures for somebody to look at.
#[test]
fn pictures_of_its_way() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    for (edge, news) in [(Edge::Bottom, News::Pill), (Edge::Left, News::Pill), (Edge::Bottom, News::Clock)] {
        let mut t = trial(Look::Islands, edge, news, false)?;
        t.seen("way-before")?;
        for (n, (many, new, face)) in [(1, 1, None), (2, 2, None), (2, 0, None), (2, 0, Some(song(true))), (2, 0, Some(timer())), (0, 0, None)].into_iter().enumerate() {
            if let Some(face) = face {
                t.bar.say(&face, &mut t.icons, None)?;
            }
            hold(&mut t, many, new, None)?;
            for (at, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[15, 45, 80, 130, 200, 300, 600])?.iter().enumerate() {
                shot.keep(&format!("way-{edge:?}-{news:?}-{n}-{at}").to_lowercase())?;
            }
        }
    }
    Ok(())
}

/// Pictures of it, for somebody to look at: every edge and look, at some scales, with what the pill says and how many there are.
#[test]
fn pictures_of_the_pile() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let only = std::env::var("LUMBAK_ONLY").unwrap_or_default();
    let idle = || Face::Idle(lumbak_core::pill::Greeting::Morning);
    for ((look, edge), scale) in all().flat_map(|of| [1.0, 1.25, 1.5].map(|scale| (of, scale))) {
        for (place, notifications) in [("pill", News::Pill), ("own", News::Own), ("clock", News::Clock)] {
            let name = format!("pile-{place}-{look:?}-{edge:?}-{}", scale * 100.0).to_lowercase();
            if !name.contains(&only) {
                continue;
            }
            let mut t = scaled(Settings { look, position: edge, notifications, ..Settings::default() }, scale)?;
            for (n, (many, new, face)) in [(1, 1, idle()), (2, 2, song(true)), (5, 0, timer()), (120, 9, song(true))].into_iter().enumerate() {
                t.bar.say(&face, &mut t.icons, None)?;
                hold(&mut t, many, new, None)?;
                t.seen(&format!("{name}-{n}"))?;
            }
        }
    }
    Ok(())
}

#[test]
fn a_number_is_never_of_more_than_three_figures() {
    assert_eq!([1, 9, 10, 99, 100, 12000].map(figures), ["1", "9", "10", "99", "99+", "99+"]);
}
