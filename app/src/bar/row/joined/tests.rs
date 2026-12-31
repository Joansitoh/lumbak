use crate::bar::seen::{SIZE, Seen, looked_at};
use super::*;
use lumbak_core::quick::State;
use lumbak_core::settings::{Look, News, Settings};

const OURS: [Look; 2] = [Look::Islands, Look::Base];

/// Its pill has said something: the bar has come up.
fn seen(chosen: Settings, scale: f32) -> Result<Seen> {
    let mut t = Seen::with(chosen, scale)?;
    t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
    Ok(t)
}

fn joined(look: Look, position: Edge) -> Settings {
    Settings { look, position, clock_in_status: true, calendar_on_clock: true, ..Settings::default() }
}

pub fn day(month: u8) -> Home<'static> {
    let month_of = ["September 2026", "October 2026", "November 2026", "December 2026"][month as usize - 9];
    Home { among: None, greeting: "Hello", date: "Sunday, December 27", time: "12:34", today: Date { year: 2026, month: 12, day: 27 }, shown: (2026, month), month: month_of, days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None }
}

pub fn tell(t: &mut Seen) -> Result<()> {
    let network = status::Network { kind: status::NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
    let state = State { wifi: Some(true), quiet: Some(false), dark: Some(true), bluetooth: Some(true), sound: true, ..Default::default() };
    t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &[("a", "Speakers", true)], apps: None, screens: &[], state, network: &network, devices: &[], battery: None, known: true, leaving: false })
}

/// With the clock in the pill and the panel open, the month as the user left it.
fn open(look: Look, position: Edge, folded: bool, scale: f32) -> Result<Seen> {
    let mut t = seen(joined(look, position), scale)?;
    t.bar.days(&day(12))?;
    tell(&mut t)?;
    if folded != t.bar.joint.folded {
        (t.bar.joint.folded, t.bar.joint.asked) = (folded, true);
    }
    t.bar.open(Some(Panel::Quick))?;
    tell(&mut t)?;
    Ok(t)
}

/// Where that is on the screen.
fn spot(t: &Seen, of: Spot) -> Option<Shape> {
    let panel = t.bar.panel_at(Panel::Quick);
    t.bar.quick.spots.iter().find(|(_, spot)| *spot == of).map(|(at, _)| Shape { x: at.x + panel.x, y: at.y + panel.y, ..*at })
}

fn middle(at: Shape) -> (f32, f32) {
    (at.x + at.w / 2.0, at.y + at.h / 2.0)
}

fn whole(at: Shape) -> bool {
    at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32
}

/// The time is at the end of the status pill, which is as much longer; the row has a part less, and each has its place again
/// when they are taken apart.
#[test]
fn the_clock_is_at_the_end_of_the_status_pill() -> Result<()> {
    for (look, position) in OURS.into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let mut t = seen(Settings { clock_in_status: false, ..joined(look, position) }, 1.0)?;
        let (apart, order) = (t.bar.shapes(), t.bar.order());
        t.bar.set(&joined(look, position))?;
        let row = t.bar.shapes();
        let [status, clock] = [Part::Status, Part::Clock].map(|part| t.bar.run(row[part as usize]));
        assert_eq!((status.0 + status.1, clock.1), (clock.0 + clock.1, t.bar.run(apart[Part::Clock as usize]).1), "{look:?} {position:?}");
        assert!(t.bar.clock.to() == row[Part::Clock as usize] && !t.bar.has(Part::Clock));
        // The signs end before the line, and that is where the clock's box starts.
        let signs = status.0 + t.bar.before_tray() + t.bar.signs_width();
        assert_eq!(clock.0 - signs, JOINT);
        looked_at(&t, &format!("joined-{look:?}-{position:?}"))?;
        t.bar.set(&Settings { clock_in_status: false, ..joined(look, position) })?;
        assert!(t.bar.shapes() == apart && t.bar.order() == order, "{look:?} {position:?}");
    }
    Ok(())
}

/// Anywhere on it that isn't an icon of the tray is one thing to a click, while each says its own name.
#[test]
fn all_of_it_but_the_tray_is_one_click() -> Result<()> {
    for (look, position) in OURS.into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let mut t = Seen::with(joined(look, position), 1.0)?;
        let on = |t: &Seen, hit| t.bar.point_of(hit).and_then(|(x, y)| t.bar.hit(x, y));
        for hit in [Hit::Tray(0), Hit::Arrow, Hit::System, Hit::Clock] {
            assert!(on(&t, hit) == Some(hit) && t.bar.tells(hit), "{look:?} {position:?}");
        }
        assert!(t.bar.meant(Hit::Clock) == Hit::System && t.bar.flyout_of(Hit::Clock).is_none());
        // One light under both, and one part to be taken elsewhere.
        t.bar.point(t.bar.point_of(Hit::Clock))?;
        assert!(t.bar.base.as_ref().is_none_or(|b| b.lit.get() == Some((Part::Status, false))));
        let (x, y) = t.bar.point_of(Hit::Clock).unwrap();
        t.bar.grasp(x, y);
        let from = t.bar.along_at(x, y);
        t.bar.haul(&t.painter, from - 60.0)?;
        assert!(t.bar.held_part() == Some(Part::Status));
        t.bar.haul(&t.painter, from - 90.0)?;
        let [status, clock] = [&t.bar.status, &t.bar.clock].map(|glass| t.bar.run(glass.to()));
        assert_eq!(status.0 + status.1, clock.0 + clock.1, "{look:?} {position:?}");
        assert_eq!(t.bar.screen.lay(t.bar.status.to()).y, t.bar.screen.lay(t.bar.clock.to()).y);
    }
    Ok(())
}

/// The month is under the quick settings, in a panel whole on the screen, folded or not; what folds it stays under the pointer, and the
/// rest of the panel at its side of it.
#[test]
fn what_folds_the_month_stays_under_the_pointer() -> Result<()> {
    // (On a low screen, and on one with room for all of it.)
    for (look, position, scale) in OURS.into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))).flat_map(|(look, edge)| [(look, edge, 1.0), (look, edge, 0.8)]) {
        let mut t = open(look, position, true, scale)?;
        looked_at(&t, &format!("joined-{look:?}-{position:?}-{}-folded", scale * 10.0))?;
        let (fold, folded) = (spot(&t, Spot::Fold).unwrap(), t.bar.quick_size().1);
        assert!(spot(&t, Spot::Earlier).is_none());
        t.bar.fold_month();
        tell(&mut t)?;
        looked_at(&t, &format!("joined-{look:?}-{position:?}-{}-unfolded", scale * 10.0))?;
        assert_eq!(spot(&t, Spot::Fold), Some(fold), "{look:?} {position:?}");
        let (panel, lock) = (t.bar.panel_at(Panel::Quick), spot(&t, Spot::Lock).unwrap());
        assert!(whole(panel) && (scale == 1.0 || panel.h > folded + 150.0) && lock.y < spot(&t, Spot::Earlier).unwrap().y, "{look:?} {position:?} {panel:?}");
        let on = |t: &Seen, of| spot(t, of).map(middle).and_then(|(x, y)| t.bar.hit(x, y)).map(|hit| t.bar.meant(hit));
        assert!(on(&t, Spot::Later) == Some(Hit::Home(Spot::Later)) && matches!(on(&t, Spot::Fold), Some(Hit::Quick(Spot::Fold, _))));
        // Another month moves nothing, and is all that is painted.
        let (later, high) = (spot(&t, Spot::Later), t.bar.quick_size());
        t.bar.days(&day(11))?;
        assert!(spot(&t, Spot::Later) == later && t.bar.quick_size() == high);
        assert_eq!(t.bar.joint.parts.iter().filter(|p| p.new).count(), 1);
        t.bar.fold_month();
        tell(&mut t)?;
        assert_eq!((spot(&t, Spot::Fold), t.bar.quick_size().1), (Some(fold), folded), "{look:?} {position:?}");
    }
    Ok(())
}

/// Where it doesn't fit whole it comes folded; and unfolded there, its weeks are lower and the panel is still on the screen.
#[test]
fn with_little_room_it_comes_folded() -> Result<()> {
    for position in [Edge::Bottom, Edge::Top] {
        // (The screen of the tests is low: with fewer sections there is room for all of it.)
        let quick_sections = vec![lumbak_core::quick::Section::Wide, lumbak_core::quick::Section::Foot];
        let mut t = Seen::with(Settings { quick_sections, ..joined(Look::Islands, position) }, 1.0)?;
        t.bar.days(&day(12))?;
        tell(&mut t)?;
        let (own, whole) = (t.bar.joint.at.0, t.bar.quick_size().1);
        assert!(!t.bar.joint.folded && t.bar.joint.week == WEEK);
        t.bar.quick_low(Some(whole - 1.0));
        tell(&mut t)?;
        assert!(t.bar.joint.folded && t.bar.quick_size().1 < whole - 200.0);
        t.bar.open(Some(Panel::Quick))?;
        t.bar.quick_low(Some(whole - 60.0));
        t.bar.fold_month();
        tell(&mut t)?;
        assert!(t.bar.joint.at.0 == own && t.bar.quick_size().1 <= whole - 60.0 && t.bar.joint.week < WEEK, "{position:?}");
    }
    Ok(())
}

/// The wheel over the days turns them, a month for each notch, and nowhere else.
#[test]
fn the_wheel_turns_the_month() -> Result<()> {
    let mut t = open(Look::Base, Edge::Bottom, false, 1.0)?;
    let later = middle(spot(&t, Spot::Later).unwrap());
    let days = (later.0, later.1 - 80.0);
    assert_eq!([(days, -0.5), (days, -0.5), (days, 1.0), (middle(spot(&t, Spot::Lock).unwrap()), 1.0)].map(|(at, by)| t.bar.month_rolls(at, by)), [Some(None), Some(Some(Spot::Later)), Some(Some(Spot::Earlier)), None]);
    Ok(())
}

/// Joined, the month is there and in no other panel, unless the user has it in the main pill's; and the notifications the clock had
/// are still by the time. A flat bar goes on as it was.
#[test]
fn the_other_panels_give_it_what_is_its() -> Result<()> {
    for calendar_on_clock in [false, true] {
        let mut t = Seen::with(Settings { calendar_on_clock, notifications: News::Clock, ..joined(Look::Islands, Edge::Bottom) }, 1.0)?;
        assert!(t.bar.month_apart() == calendar_on_clock && t.bar.news_panel() == Panel::Month);
        t.bar.days(&day(12))?;
        assert_eq!(t.bar.month_under().0 > 0.0, calendar_on_clock);
        let (was, pill) = (t.bar.status_long(), t.bar.pill_long());
        t.bar.heard(&t.painter, &mut t.icons, &["a"], 3)?;
        assert!(t.bar.status_long() > was && t.bar.pill_long() == pill && t.bar.clock.to() == t.bar.shapes()[Part::Clock as usize]);
    }
    let t = Seen::with(joined(Look::Windows10, Edge::Bottom), 1.0)?;
    assert!(!t.bar.joined() && t.bar.flyout_of(Hit::Clock) == Some(Panel::Calendar));
    Ok(())
}

/// With the seconds, the date and many icons it is one pill all the same, and a row wider than the screen has all of it in reach.
#[test]
fn a_long_one_fits() -> Result<()> {
    for overflow in [lumbak_core::settings::Overflow::Compress, lumbak_core::settings::Overflow::Scroll] {
        let mut t = seen(Settings { overflow, ..joined(Look::Islands, Edge::Bottom) }, 1.6)?;
        t.bar.tell("dom, 27 dic   12:34:56")?;
        let row = t.bar.shapes();
        let [status, clock] = [Part::Status, Part::Clock].map(|part| t.bar.run(row[part as usize]));
        assert_eq!(status.0 + status.1, clock.0 + clock.1, "{overflow:?}");
        looked_at(&t, &format!("joined-long-{overflow:?}"))?;
        if t.bar.travel(20.0)? {
            let row = t.bar.shapes();
            assert!(row[Part::Clock as usize].x + row[Part::Clock as usize].w <= SIZE.0 as f32);
        }
    }
    Ok(())
}

/// Beside each other they are water until they are one, or two: how often the switch is clicked, and whatever is told meanwhile. Then
/// nothing of it is left, and each glass is what it was.
#[test]
fn two_pills_run_together_and_part() -> Result<()> {
    if !moves() {
        return Ok(());
    }
    let parted = |position| Settings { clock_in_status: false, ..joined(Look::Islands, position) };
    for position in Edge::ALL {
        let mut t = seen(parted(position), 1.0)?;
        let apart = t.bar.shapes();
        for on in [true, false, true, false, false, true] {
            t.bar.set(&Settings { clock_in_status: on, ..parted(position) })?;
            assert!(t.bar.joint.water.is_some(), "{position:?}");
        }
        // (The time gets longer, and the row with it.)
        t.bar.tell("12:34:56")?;
        assert!(t.bar.joint.water.as_ref().is_some_and(|water| !water.over()));
        std::thread::sleep(std::time::Duration::from_millis(900));
        t.bar.tidy();
        assert!(t.bar.joint.water.is_none() && t.bar.joined());
        t.bar.set(&parted(position))?;
        // Something else is to be seen of one of them: it is that at once.
        t.bar.open(Some(Panel::Quick))?;
        assert!(t.bar.joint.water.is_none(), "{position:?}");
        t.bar.open(None)?;
        t.bar.tell("12:34")?;
        assert!(t.bar.shapes() == apart);
    }
    Ok(())
}

/// Whatever the bar is like, with Windows' animations or without them: they join and part and join, also halfway, and the
/// panel opens after it. Nothing fails, and nothing is in the end where it isn't seen.
#[test]
fn they_join_on_any_bar() -> Result<()> {
    let sizes = [(800, 600), (1024, 768), (1280, 1024), (1366, 768), (1920, 1080), (3440, 1440)];
    let mut n = 0usize;
    for still in [false, true] {
        lumbak_compose::STILL.set(still);
        for size in sizes {
            for (scale, position) in [1.0, 1.25, 1.75].into_iter().flat_map(|s| Edge::ALL.map(|e| (s, e))) {
                n += 1;
                let pick = |of: usize, step: usize| (n / step) % of;
                let chosen = Settings {
                    look: OURS[pick(2, 1)], position, corners: [20, 0, 8][pick(3, 2)], overflow: [lumbak_core::settings::Overflow::Compress, lumbak_core::settings::Overflow::Scroll][pick(2, 3)],
                    islands_glass: [lumbak_core::settings::Glass::Blur, lumbak_core::settings::Glass::Liquid][pick(2, 5)], notifications: [News::Pill, News::Own, News::Clock][pick(3, 1)], clock_date: pick(2, 7) == 1,
                    widgets: if pick(3, 3) == 0 { vec![lumbak_core::settings::Widget::Load, lumbak_core::settings::Widget::Ai, lumbak_core::settings::Widget::Devices] } else { Vec::new() },
                    ..Settings::default()
                };
                let what = format!("{size:?} {scale} still {still} {chosen:?}");
                macro_rules! ok { ($done:expr) => { match $done { Ok(done) => done, Err(e) => panic!("{e}: {what}") } } }
                // (Windows may not have let go of the one before yet.)
                let made = (0..100).find_map(|_| Seen::on(chosen.clone(), scale, size).inspect_err(|_| {
                    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW};
                    let mut m = MSG::default();
                    while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                        unsafe { DispatchMessageW(&m) };
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }).ok());
                let mut t = made.unwrap_or_else(|| panic!("{what}"));
                // (Some have nothing in the tray, nor any sign: what was taken out of Windows.)
                if pick(2, 2) == 0 { ok!(t.bar.sign(&t.painter, Default::default(), ["", "\u{E767}"][pick(2, 4)])); }
                if pick(4, 1) != 0 { ok!(t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)); }
                if pick(2, 5) == 1 { ok!(t.bar.look(lumbak_compose::Look::Liquid)); }
                for on in [true, false, true, true, false, true] {
                    ok!(t.bar.set(&Settings { clock_in_status: on, ..chosen.clone() }));
                    t.bar.tidy();
                }
                ok!(t.bar.days(&day(12)));
                ok!(tell(&mut t));
                ok!(t.bar.open(Some(Panel::Quick)));
                ok!(tell(&mut t));
                t.bar.fold_month();
                // (And with no sound, no radios and no network: what was taken out of Windows is not there to be told.)
                let network = status::Network::default();
                ok!(t.bar.quick(&t.painter, &Quick { sound: None, outputs: &[], apps: None, screens: &[], state: State::default(), network: &network, devices: &[], battery: None, known: true, leaving: false }));
                ok!(t.bar.set(&chosen));
                ok!(t.bar.open(None));
                ok!(t.bar.set(&Settings { clock_in_status: true, ..chosen.clone() }));
                let at = t.bar.status.to();
                assert!([at.x, at.y, at.w, at.h].iter().all(|v| v.is_finite()) && at.w > 0.0 && at.h > 0.0, "{at:?}: {what}");
            }
        }
    }
    lumbak_compose::STILL.set(false);
    Ok(())
}

/// With another pill between them there is no water, nor on the looks with no pills.
#[test]
fn far_from_each_other_they_do_not_run_together() -> Result<()> {
    let mut order = Settings::default().order;
    order[4..8].rotate_left(1); // (the main pill goes between the two)
    for chosen in [Settings { order, ..joined(Look::Islands, Edge::Bottom) }, joined(Look::Base, Edge::Bottom)] {
        let mut t = seen(Settings { clock_in_status: false, ..chosen.clone() }, 1.0)?;
        t.bar.set(&chosen)?;
        assert!(t.bar.joint.water.is_none() && t.bar.clock.to() == t.bar.shapes()[Part::Clock as usize]);
    }
    Ok(())
}

/// Together and apart: pictures of its way, one over the other, for somebody to look at.
#[test]
fn pictures_of_the_water() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    const SLOW: f32 = 5.0;
    let only = std::env::var("LUMBAK_ONLY").unwrap_or_default();
    for (position, corners, scale) in Edge::ALL.map(|edge| (edge, 20, 1.0)).into_iter().chain([(Edge::Bottom, 0, 1.0), (Edge::Bottom, 8, 1.5), (Edge::Bottom, 20, 2.0)]) {
        let name = format!("water-{position:?}-{corners}-{}", scale * 100.0).to_lowercase();
        if !name.contains(&only) {
            continue;
        }
        let parted = Settings { corners, clock_in_status: false, ..joined(Look::Islands, position) };
        let mut t = Seen::on(parted.clone(), scale, ((SIZE.0 as f32 * scale) as i32, (SIZE.1 as f32 * scale) as i32))?;
        t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
        t.bar.slower(SLOW);
        let (row, px) = (t.bar.shapes(), |v: f32| t.bar.px(v) as i32);
        let [status, clock] = [Part::Status, Part::Clock].map(|part| row[part as usize]);
        let (x, y, air) = (status.x as i32, status.y as i32, px(14.0));
        let (w, h) = ((clock.x + clock.w) as i32 - x + 2 * air, (clock.y + clock.h) as i32 - y + 2 * air);
        lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[700])?;
        for on in [true, false] {
            t.bar.set(&Settings { clock_in_status: on, ..parted.clone() })?;
            let times = [0.0, 0.03, 0.05, 0.07, 0.1, 0.13, 0.15, 0.17, 0.2, 0.25, 0.32, 0.45, 0.65].map(|s| (s * SLOW * 1000.0) as u64);
            let mut all = lumbak_compose::shots(&t.painter, &[&t.bar.screen], &times)?;
            std::thread::sleep(std::time::Duration::from_millis(200));
            t.bar.tidy();
            assert!(t.bar.joint.water.is_none());
            all.extend(lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[100])?);
            let at = |shot: &lumbak_compose::Shot, a: i32, b: i32| shot.at((x - air + a).clamp(0, shot.w - 1), (y - air + b).clamp(0, shot.h - 1));
            let many = all.len() as i32;
            let strip = if position.stands() {
                lumbak_compose::Shot { w: w * many, h, px: (0..h).flat_map(|b| all.iter().flat_map(move |shot| (0..w).map(move |a| at(shot, a, b)))).collect() }
            } else {
                lumbak_compose::Shot { w, h: h * many, px: all.iter().flat_map(|shot| (0..h).flat_map(move |b| (0..w).map(move |a| at(shot, a, b)))).collect() }
            };
            strip.keep(&format!("{name}-{}", if on { "joins" } else { "parts" }))?;
        }
    }
    Ok(())
}
