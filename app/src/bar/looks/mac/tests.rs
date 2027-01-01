use super::seen::{Seen, looked_at};
use super::*;
use lumbak_compose::shaded;
use lumbak_core::settings::Load;
use lumbak_platform::icons::Icon;
use lumbak_platform::wins::Win;

const SIZE: (i32, i32) = (1440, 900);
pub(in crate::bar) const NAMES: [&str; 9] = ["Browser", "Letters", "Notes", "Music", "Photos", "Terminal", "Drawing", "Maps", "Paper"];

/// A made-up app's icon: a round plate from one colour to another, with something light on it.
pub(in crate::bar) fn icon(side: u32, n: usize) -> Icon {
    const HUES: [[u32; 2]; 9] = [[0x3BA9FF, 0x0B62E8], [0x5AD1FF, 0x1784F5], [0xFFE27A, 0xF5B81C], [0xFF6A88, 0xF02040], [0xFDFDFD, 0xDCE1EA], [0x3A3D46, 0x15171C], [0xC58BFF, 0x6C35D8], [0x7BE495, 0x1FA95A], [0xFFB067, 0xF0681E]];
    let (all, r) = (side as f32, side as f32 * 0.23);
    let px = |i: u32| {
        let (x, y) = ((i % side) as f32 + 0.5, (i / side) as f32 + 0.5);
        let within = |x: f32, y: f32, half: f32, r: f32| {
            let (dx, dy) = (((x - all / 2.0).abs() - half + r).max(0.0), ((y - all / 2.0).abs() - half + r).max(0.0));
            (r - dx.hypot(dy) + 0.5).clamp(0.0, 1.0)
        };
        let (part, on) = (within(x, y, all / 2.0, r), match n % 3 {
            0 => within(x, y, all * 0.24, all * 0.24),
            1 => within(x, y * 1.35 - all * 0.175, all * 0.28, all * 0.07),
            _ => within(x, y, all * 0.22, all * 0.09),
        });
        let of = |shift: u32| {
            let [a, b] = HUES[n % HUES.len()].map(|v| ((v >> shift) & 255) as f32);
            let (sign, ground) = (if n == 4 { [90.0, 150.0, 240.0][shift as usize / 8] } else { 250.0 }, a + (b - a) * y / all);
            ((ground + (sign - ground) * on * 0.92) * part) as u8
        };
        [of(0), of(8), of(16), (part * 255.0) as u8]
    };
    Icon { w: side, h: side, bgra: (0..side * side).flat_map(px).collect() }
}

/// One of the two over a desktop, with nine apps: five of them open, and the third in front.
pub(in crate::bar) fn made(chosen: &Settings, strip: Strip, scale: f32, light: bool) -> Result<Seen> {
    let size = ((SIZE.0 as f32 * scale) as i32, (SIZE.1 as f32 * scale) as i32);
    let mut t = Seen::on(core::dress(&Settings { look: Look::Macos, ..chosen.clone() }, strip), scale, size)?;
    t.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
    t.wall.paint(|dc| {
        let (w, h) = (size.0 as f32, size.1 as f32);
        let of = |v: u32| Color { A: 255, R: (v >> 16) as u8, G: (v >> 8) as u8, B: v as u8 };
        let hues = if light { [0xBFE3F5, 0xF3E6D8, 0xF7C9A8, 0xE9F1F7] } else { [0x141B3C, 0x46306E, 0x9C3F63, 0x1D2C55] };
        shaded(dc, Shape::of(w, h, 0.0), &[(0.0, of(hues[0])), (0.55, of(hues[1])), (1.0, of(hues[2]))])?;
        fill(dc, Shape { x: -0.1 * w, y: 0.62 * h, w: 0.7 * w, h: 0.7 * w, r: 0.35 * w }, of(hues[3]))?;
        fill(dc, Shape { x: 0.55 * w, y: -0.35 * w, w: 0.5 * w, h: 0.5 * w, r: 0.25 * w }, Color { A: 90, ..of(hues[2]) })
    })?;
    iconed(&mut t.icons, scale);
    pinned(&(10..17).map(Seen::app).collect::<Vec<_>>());
    t.bar.show(&t.painter, &mut t.icons, &apps(), 2)?;
    Ok(t)
}

pub(in crate::bar) fn iconed(icons: &mut Icons, scale: f32) {
    for n in 0..NAMES.len() {
        for side in [ICON, BIG * ICON, 64.0, 72.0, 44.0, 32.0, 24.0, 22.0, 16.0] {
            let side = (side * scale).round() as u32;
            for dressed in [true, false] {
                icons.have.insert((Seen::app(n + 10), side, dressed), Some(icon(side, n)));
            }
        }
    }
}

fn apps() -> Vec<Button> {
    let windows: [&[isize]; 9] = [&[1], &[], &[2, 3], &[4], &[], &[5], &[], &[6], &[]];
    windows.iter().enumerate().map(|(n, all)| Button { app: Seen::app(n + 10), windows: all.iter().map(|hwnd| Win { hwnd: *hwnd, title: NAMES[n].into(), app: Seen::app(n + 10), minimized: false }).collect(), recent: 0 }).collect()
}

/// What the big panels have, made up.
fn told(t: &mut Seen) -> Result<()> {
    let one = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(13), playing: true };
    let day = Home { among: None, greeting: "Good evening", date: "Wednesday, 30 December", time: "12:34", today: lumbak_core::month::Date { year: 2026, month: 12, day: 30 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: Some(&one), cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
    t.bar.head(&t.painter, &day, &mut t.icons)?;
    t.bar.aside(&t.painter, Panel::Month, &day, &mut t.icons)?;
    let network = status::Network { kind: status::NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
    let state = lumbak_core::quick::State { wifi: Some(true), bluetooth: Some(true), quiet: Some(false), dark: Some(true), sound: true, ..Default::default() };
    t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 60)), outputs: &[("a", "Speakers", true)], apps: None, screens: &[("0", "Screen", 70)], state, network: &network, devices: &[], battery: None, known: true, leaving: false })
}

#[test]
fn the_line_is_after_the_last_pinned_app_if_there_is_another() {
    pinned(&["a".into(), "b".into()]);
    let all = |apps: &[&str]| ruled(apps.iter().copied());
    assert_eq!((all(&["a", "B", "c"]), all(&["b", "c", "a", "d"]), all(&["a", "b"]), all(&["c"]), all(&[])), (Some(2), Some(3), None, None, None));
}

/// A folder among them, shut, under the pointer and open; and what the apps say of themselves, on icons at rest and on big ones.
#[test]
fn folders_and_badges_are_on_it() -> Result<()> {
    let mut t = made(&Settings::default(), Strip::Dock, 1.0, false)?;
    let folder = lumbak_core::folders::Folder { id: 7, name: "Made up".into(), sign: None, apps: [4, 5, 6].map(|n| Seen::app(n + 10)).into() };
    let all = apps();
    own_icons::seat(&all, std::slice::from_ref(&folder));
    let mut on: Vec<Button> = all[..4].to_vec();
    on.insert(2, Button { app: folder.key(), windows: all[5].windows.clone(), recent: 0 });
    t.bar.show(&t.painter, &mut t.icons, &on, 1)?;
    let says = |number: &str| lumbak_core::calls::Calls { badge: (!number.is_empty()).then(|| lumbak_core::calls::Badge { number: number.into(), picture: None }), progress: None };
    t.bar.wear(&t.painter, vec![says("3"), says(""), says(""), says("12"), says("99+")])?;
    looked_at(&t, "mac-folder")?;
    let dock = t.bar.screen.lay(t.bar.shapes()[2]);
    let y = dock.y + dock.h / 2.0;
    t.bar.point(Some((t.bar.middle(Hit::App(3)), y)))?;
    looked_at(&t, "mac-folder-grown")?;
    t.bar.folder_open(&t.engine, &t.painter, &mut t.icons, 2, &all)?;
    let at = t.bar.folder_at().expect("it opened");
    assert!(t.bar.stands_out() == 0.0 && at.y + at.h <= dock.y, "{at:?} over {dock:?}");
    assert!(t.bar.hit(t.bar.middle(Hit::App(2)), y) == Some(Hit::App(2)), "the same place closes it");
    looked_at(&t, "mac-folder-open")
}

/// What stands out of the Dock takes the pointer as what is in it does, only while it is out; and the pointer is over the same as at rest.
#[test]
fn an_icon_that_has_grown_is_there_for_the_pointer() -> Result<()> {
    for edge in [Edge::Bottom, Edge::Left, Edge::Right] {
        let mut t = made(&Settings { position: edge, ..Settings::default() }, Strip::Dock, 1.0, false)?;
        let dock = t.bar.screen.lay(t.bar.shapes()[2]);
        let along = t.bar.middle(Hit::App(3));
        let at = |up: f32| { let at = t.bar.screen.turn(Shape { x: along, y: dock.y - up, w: 1.0, h: 1.0, r: 0.0 }); (at.x, at.y) };
        let (on, over, far) = (at(-20.0), at(8.0), at(40.0));
        assert!(t.bar.hit(on.0, on.1) == Some(Hit::App(3)) && t.bar.hit(over.0, over.1).is_none(), "{edge:?}");
        t.bar.point(Some(on))?;
        assert!([on, over].iter().all(|at| t.bar.hit(at.0, at.1) == Some(Hit::App(3))) && t.bar.hit(far.0, far.1).is_none(), "{edge:?}");
        t.bar.point(Some(over))?;
        assert!(t.bar.stands_out() > 0.0);
        t.bar.point(None)?;
        assert!(t.bar.hit(over.0, over.1).is_none(), "{edge:?}");
        // Nor does it grow if the user doesn't want it to.
        let chosen = Settings { dock_grows: false, ..t.bar.chosen().clone() };
        t.bar.set(&chosen)?;
        t.bar.point(Some(on))?;
        assert_eq!(t.bar.stands_out(), 0.0);
    }
    Ok(())
}

/// The icons kept away come at the arrow's left, which stays where it is; and there each is found, and goes from one side to the other.
#[test]
fn those_kept_away_unfold_in_the_menu_bar() -> Result<()> {
    let mut t = made(&Settings::default(), Strip::Menu, 1.0, false)?;
    let on = |t: &Seen, what: Hit| { let at = t.bar.middle(what); t.bar.hit(at, 12.0) };
    let arrow = t.bar.middle(Hit::Arrow);
    assert_eq!(on(&t, Hit::Arrow), Some(Hit::Arrow));
    t.bar.spread_tray(&t.painter)?;
    assert_eq!(t.bar.middle(Hit::Arrow), arrow);
    for what in [Hit::Arrow, Hit::Tray(0), Hit::Tray(1), Hit::Tray(2), Hit::System] {
        assert_eq!(on(&t, what), Some(what));
    }
    assert!(t.bar.middle(Hit::Tray(1)) < t.bar.middle(Hit::Tray(2)) && t.bar.middle(Hit::Tray(2)) < arrow && arrow < t.bar.middle(Hit::Tray(0)));
    // The one on the bar, taken over the first of the others.
    let (from, to) = (t.bar.middle(Hit::Tray(0)), t.bar.middle(Hit::Tray(1)));
    assert!(t.bar.tray_down(from, 12.0));
    for x in [from - 10.0, to, to] {
        t.bar.tray_move(&t.painter, x, 12.0)?;
    }
    let stowed = t.bar.tray_up().and_then(|up| up.1).expect("it goes there");
    assert!(stowed.group == lumbak_core::drawer::Group::Drawer && stowed.key == "a");
    t.bar.spread_tray(&t.painter)?;
    assert_eq!((t.bar.middle(Hit::Arrow), t.bar.hit(to, 12.0) == Some(Hit::Tray(1))), (arrow, false));
    Ok(())
}

/// Each word has its menu under it, and from one the arrows go to the next; with the desktop in front there are others.
#[test]
fn the_words_have_menus() -> Result<()> {
    let mut t = made(&Settings::default(), Strip::Menu, 1.0, false)?;
    let all = apps();
    t.bar.show(&t.painter, &mut t.icons, &all, 4)?;
    let app = all.iter().find(|app| app.windows.iter().any(|w| w.hwnd == 4));
    let middle = |t: &Seen, word| { let at = t.bar.word_box(Hit::Word(word)).expect("it is there"); (at.x + at.w / 2.0, at.y + at.h / 2.0) };
    for word in Word::all(true) {
        let (x, y) = middle(&t, *word);
        assert_eq!(t.bar.word_at(x, y), Some(*word));
        t.bar.point(Some((x, y)))?;
        t.bar.word_menu(&t.engine, &t.painter, *word, app)?;
        let (at, on) = (t.bar.menu.as_ref().expect("it opened").at, t.bar.word_box(Hit::Word(*word)).expect("it is there"));
        assert!(at.y > on.y + on.h && (at.x - on.x).abs() < 9.0, "{word:?}: {at:?} under {on:?}");
        assert_eq!(t.bar.word_open(), Some(*word));
        looked_at(&t, &format!("words-{word:?}").to_lowercase())?;
    }
    assert_eq!((t.bar.word_beside(true), t.bar.word_beside(false)), (Some(Word::Mark), Some(Word::View)));
    t.bar.word_asks(&t.engine, &t.painter, lumbak_platform::power::Action::ShutDown)?;
    looked_at(&t, "words-ask")?;
    t.bar.menu_away()?;
    assert!(t.bar.word_open().is_none());
    t.bar.show(&t.painter, &mut t.icons, &all, 0)?;
    assert!(t.bar.word_box(Hit::Word(Word::File)).is_none() && t.bar.word_box(Hit::Word(Word::Go)).is_some());
    t.bar.word_menu(&t.engine, &t.painter, Word::Go, None)?;
    looked_at(&t, "words-go")
}

/// For somebody to look at.
#[test]
fn how_it_looks() -> Result<()> {
    looks(1.0, false)
}

#[test]
fn how_it_looks_bigger() -> Result<()> {
    looks(1.5, false)
}

#[test]
fn how_it_looks_over_something_light() -> Result<()> {
    looks(1.0, true)
}

fn looks(scale: f32, light: bool) -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let all = Settings { widgets: vec![Widget::Load, Widget::Devices], load_values: vec![Load::Cpu, Load::Ram], ..Settings::default() };
    {
        let name = |what: &str| format!("mac-{what}-{}{}", (scale * 100.0) as u32, if light { "-light" } else { "" });
        let mut t = made(&all, Strip::Dock, scale, light)?;
        looked_at(&t, &name("dock"))?;
        let dock = t.bar.shapes()[2];
        t.bar.point(Some((dock.x + dock.w * 0.47, dock.y + dock.h / 2.0)))?;
        looked_at(&t, &name("dock-grown"))?;
        t.bar.point(None)?;
        // What is over it: a name, some windows, a menu, and a folder.
        t.bar.point(Some((t.bar.middle(Hit::App(3)), dock.y + dock.h / 2.0)))?;
        t.bar.peek(&t.engine, &t.painter, Some((Hit::App(3), "Music")), &[])?;
        looked_at(&t, &name("dock-name"))?;
        t.bar.peek(&t.engine, &t.painter, Some((Hit::App(3), "Music")), &[(4, "A made-up song - Music"), (5, "Another window")])?;
        looked_at(&t, &name("dock-peek"))?;
        t.bar.peek(&t.engine, &t.painter, None, &[])?;
        let music = apps()[3].clone();
        t.bar.menu(&t.engine, &t.painter, (t.bar.middle(Hit::App(3)), dock.y + dock.h / 2.0), Some(&menu::About { on: Hit::App(3), name: "Music", of: menu::Of::App(&music, true, Default::default()) }))?;
        let row = t.bar.acts()[1].1;
        t.bar.point(Some((row.x + 30.0, row.y + 10.0)))?;
        looked_at(&t, &name("dock-menu"))?;
        t.bar.menu_away()?;
        t.bar.point(None)?;
        t.bar.begin(&t.painter, &Seen::app(11))?;
        looked_at(&t, &name("dock-hop"))?;
        t.bar.look(lumbak_compose::Look::Liquid)?;
        looked_at(&t, &name("dock-liquid"))?;
        drop(t); // (one engine at a time in a thread)
        let mut t = made(&all, Strip::Menu, scale, light)?;
        looked_at(&t, &name("menu"))?;
        t.bar.busy(&t.painter, &crate::feeds::load::Loads::made_up(|_| {}).history, &[])?;
        t.bar.devices(&t.painter, &crate::feeds::devices::made_up())?;
        let track = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(13), playing: true };
        t.bar.say(&Face::Media(track), &mut t.icons, None)?;
        looked_at(&t, &name("menu-full"))?;
        t.bar.spread_tray(&t.painter)?;
        looked_at(&t, &name("menu-tray"))?;
        t.bar.spread_tray(&t.painter)?;
        t.bar.menu(&t.engine, &t.painter, (700.0 * scale, 12.0 * scale), None)?;
        looked_at(&t, &name("menu-menu"))?;
        t.bar.menu_away()?;
        t.bar.say(&Face::Volume(lumbak_core::pill::Volume { level: 40, muted: false }), &mut t.icons, None)?;
        let note = lumbak_core::pill::Notification { id: 1, title: "Somebody".into(), text: "Shall we meet at five, by the door?".into(), sender: Seen::app(11), call: false, code: None };
        t.bar.notice(&t.painter, Some(&notice::Notice { note: &note, name: "Letters", extra: None, more: 0, until: None }), &mut t.icons)?;
        t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
        looked_at(&t, &name("notice"))?;
        // (The next one has the pointer on it, and its cross.)
        let next = lumbak_core::pill::Notification { id: 2, title: "Another with a title so long that it has no room beside when it came".into(), text: "Yes".into(), ..note };
        let on = t.bar.pill_middle();
        t.bar.point(Some(on))?;
        t.bar.notice(&t.painter, Some(&notice::Notice { note: &next, name: "Letters", extra: None, more: 2, until: None }), &mut t.icons)?;
        looked_at(&t, &name("notice-over"))?;
        t.bar.point(None)?;
        t.bar.notice(&t.painter, None, &mut t.icons)?;
        t.bar.history(&t.painter, &crate::feeds::load::Loads::made_up(|_| {}).history)?;
        let song = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(13), playing: true };
        for (panel, what) in [(Panel::Widget(Widget::Load), "load"), (Panel::Quick, "quick"), (Panel::Month, "month"), (Panel::Home, "home")] {
            told(&mut t)?;
            t.bar.song(&t.painter, Some(&song), None, &mut t.icons)?;
            t.bar.open(Some(panel))?;
            looked_at(&t, &name(what))?;
        }
    }
    Ok(())
}
