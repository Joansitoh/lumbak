//! For tests: a bar on a monitor that isn't there, as a picture. With `LUMBAK_SHOTS` naming a folder they are kept there, for
//! somebody to look at.
use lumbak_compose::rgb;
use super::*;
use lumbak_compose::{Look as Look2, Shot, shaded, shot};
use lumbak_core::settings::{Look, Settings};
use lumbak_platform::wins::Win;

/// A bar of that look on a main monitor that isn't there, over a made-up desktop, with four made-up apps: a pin, one
/// with a window, the one in front, and one with three; and a tray.
pub struct Seen {
    pub bar: Bar,
    pub painter: Painter,
    pub icons: Icons,
    pub engine: Engine,
    pub wall: Surface,
}

pub const SIZE: (i32, i32) = (1000, 640);
const HUES: [u32; 5] = [0x2E7DD6, 0xE8622C, 0x35A853, 0xE8B52A, 0x8A50C8];
/// What its windows are called.
const TITLES: [&str; 5] = ["Notes", "A letter with a title that has no room in its button - Notes", "Documents", "Report - Writer", "Mail"];

/// A round picture of one colour, premultiplied.
fn icon(side: u32, rgb: u32) -> Icon {
    let half = side as f32 / 2.0;
    let px = |i: u32| {
        let (x, y) = ((i % side) as f32 + 0.5 - half, (i / side) as f32 + 0.5 - half);
        let (far, shine) = (x.hypot(y), (1.15 - (y / half) * 0.35).min(1.4));
        let part = (half - 1.0 - far).clamp(0.0, 1.0);
        let of = |v: u32| (((v & 255) as f32 * shine).min(255.0) * part) as u8;
        [of(rgb), of(rgb >> 8), of(rgb >> 16), (part * 255.0) as u8]
    };
    Icon { w: side, h: side, bgra: (0..side * side).flat_map(px).collect() }
}

impl Seen {
    pub fn new(look: Look, hangs: bool, scale: f32) -> Result<Seen> {
        Self::with(Settings { look, position: if hangs { Edge::Top } else { Edge::Bottom }, ..Settings::default() }, scale)
    }

    pub fn with(chosen: Settings, scale: f32) -> Result<Seen> {
        Self::on(chosen, scale, SIZE)
    }

    /// The same on a monitor so big.
    pub fn on(chosen: Settings, scale: f32, size: (i32, i32)) -> Result<Seen> {
        // (Of the two bars of that look, the menu bar, that has nearly everything.)
        let chosen = if chosen.look == Look::Macos { lumbak_core::mac::dress(&chosen, lumbak_core::mac::Strip::Menu) } else { chosen };
        lumbak_compose::move_lightly(chosen.light_motion); // (this thread's own)
        // (A test may make one after another in its thread, and Windows takes a while to let go of the one before. The program has one.)
        let engine = (0..100).find_map(|_| Engine::new().inspect_err(|_| std::thread::sleep(std::time::Duration::from_millis(20))).ok()).map_or_else(Engine::new, Ok)?;
        let painter = Painter::new(&engine)?;
        let mut screen = Screen::unseen(&engine, size.0, size.1, scale)?;
        screen.rect = RECT { left: 0, top: 0, right: size.0, bottom: size.1 };
        screen.edge = chosen.edge();
        let wall = Surface::new(&painter, size.0 as u32, size.1 as u32)?;
        wall.paint(|dc| {
            let all = Shape::of(size.0 as f32, size.1 as f32, 0.0);
            shaded(dc, all, &[(0.0, rgb(0x4395D1)), (1.0, rgb(0x4395D1))])?;
            fill(dc, Shape { x: 560.0, y: 380.0, w: 220.0, h: 400.0, r: 0.0 }, WHITE)?;
            fill(dc, Shape { x: 600.0, y: 420.0, w: 60.0, h: 400.0, r: 0.0 }, rgb(0x303030))
        })?;
        screen.under(wall.visual())?;
        let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, screen, MARGIN, &chosen)?;
        bar.set(&chosen)?;
        bar.tell("12:34")?;
        let mut icons = Icons::new();
        for (n, rgb) in HUES.into_iter().enumerate() {
            for (side, dressed) in [64.0, 48.0, 44.0, 32.0, 24.0, 22.0, 20.0, 18.0, 16.0].into_iter().flat_map(|v| [(v, true), (v, false)]) {
                let side = (side * scale).round() as u32;
                icons.have.insert((Self::app(n), side, dressed), Some(icon(side, rgb)));
            }
        }
        let mut seen = Seen { bar, painter, icons, engine, wall };
        let sign = |key: &str, rgb| Sign { key: key.into(), icon: crate::bar::Drawn::Icon(Arc::new(icon((16.0 * scale).round() as u32, rgb))) };
        seen.bar.sign(&seen.painter, [vec![sign("a", 0x30A0E0)], vec![sign("b", 0xD04040), sign("c", 0x40B060)], Vec::new()], "\u{E839}\u{E767}")?;
        seen.show(3)?;
        Ok(seen)
    }

    pub fn app(n: usize) -> String {
        format!(r"C:\Made up\{n}.exe")
    }

    /// The window in front is that one: 2 of the second app, 3 of the third, 4 to 6 of the fourth.
    pub fn show(&mut self, front: isize) -> Result<()> {
        let windows: [&[isize]; 5] = [&[], &[2], &[3], &[4, 5, 6], &[7, 8]];
        let apps: Vec<Button> = windows
            .iter()
            .enumerate()
            .map(|(n, all)| Button { app: Self::app(n), windows: all.iter().map(|hwnd| Win { hwnd: *hwnd, title: TITLES[*hwnd as usize % TITLES.len()].into(), app: Self::app(n), minimized: false }).collect(), recent: 0 })
            .collect();
        let apps = titles::split(self.bar.screen.input().0 as isize, &apps).unwrap_or(apps);
        self.bar.show(&self.painter, &mut self.icons, &apps, front)
    }

    /// The middle of that on the bar, on its monitor.
    pub fn at(&self, on: Hit) -> (f32, f32) {
        let (ground, middle) = (self.bar.ground(), self.bar.middle(on));
        let deep = (if self.bar.is_menu() { 12.0 } else { 20.0 }) * self.bar.screen.scale;
        if self.bar.screen.edge.stands() { (ground.x + deep, middle) } else { (middle, ground.y + deep) }
    }

    /// With the pointer on that, `aside` px from its middle.
    pub fn point(&mut self, on: Hit, aside: f32) -> Result<()> {
        let (x, y) = (self.bar.middle(on) + aside, self.bar.ground().y + 20.0);
        self.bar.point(Some((x, y)))
    }

    pub fn seen(&self, name: &str) -> Result<Shot> {
        let seen = shot(&self.bar.screen, 900)?;
        seen.keep(name).map_err(windows::core::Error::from)?;
        Ok(seen)
    }
}

/// A picture for somebody to look at, which no test does: taken only if they are kept, for each keeps the graphics busy a
/// second and the tests at its side measure what they see.
pub fn looked_at(t: &Seen, name: &str) -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_some() { t.seen(name).map(|_| ()) } else { Ok(()) }
}

/// Moving lightly, what is there once it has ended is the same: the panel whole, and the bar after it.
#[test]
fn moving_lightly_ends_in_the_same_place() {
    for (look, position) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Left)] {
        let [usual, lightly] = [false, true].map(|light_motion| {
            let mut t = Seen::with(Settings { look, position, widgets: vec![Widget::Load], light_motion, ..Settings::default() }, 1.0).unwrap();
            let name = |what: &str| format!("light-{look:?}-{light_motion}-{what}");
            let mut take = |panel: Option<Panel>, what: &str| {
                t.bar.open(panel).unwrap();
                t.seen(&name(what)).unwrap()
            };
            [take(Some(Panel::Home), "home"), take(Some(Panel::Widget(Widget::Load)), "load"), take(None, "none")]
        });
        for (n, (a, b)) in usual.iter().zip(&lightly).enumerate() {
            let other = (0..SIZE.0).step_by(3).flat_map(|x| (0..SIZE.1).step_by(3).map(move |y| (x, y))).filter(|&(x, y)| a.at(x, y).iter().zip(b.at(x, y)).any(|(a, b)| a.abs_diff(b) > 12)).count();
            assert!(other < 40, "{look:?}, picture {n}: {other} places aren't the same");
        }
    }
}

/// Anything in any order, for a good while: nothing is used once Windows has closed it with what it was in. `LUMBAK_SEED` and
/// `LUMBAK_STEPS` say another way and how long.
#[test]
fn nothing_is_used_once_what_held_it_is_gone() {
    use lumbak_core::pill::{Greeting, Notification, Track};
    use lumbak_core::settings::Glass;
    let of = |name: &str, or: u32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (mut seed, steps) = (of("LUMBAK_SEED", 7), of("LUMBAK_STEPS", 60));
    let slow = of("LUMBAK_SLOW", 0); // (ms at most from one thing to the next: what takes its time gets to end)
    let mut dice = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    fn any(dice: &mut impl FnMut(usize) -> usize, look: Look, position: Edge) -> Settings {
        use lumbak_core::settings::{ButtonSize, Load, News, Overflow, StartIcon, StartMenu, StartSide, ValueLook};
        let values = [ValueLook::Numbers, ValueLook::Rings, ValueLook::Charts];
        let widgets = [Widget::Load, Widget::Ai, Widget::Devices, Widget::Notes, Widget::Talk].into_iter().filter(|_| dice(4) > 0).collect();
        Settings {
            look, position, widgets,
            notifications: if dice(2) == 0 { News::Own } else { News::default() },
            overflow: if dice(2) == 0 { Overflow::Compress } else { Overflow::Scroll },
            start_menu: if dice(2) == 0 { StartMenu::Tile } else { StartMenu::Pill },
            start_side: if dice(2) == 0 { StartSide::Start } else { StartSide::End },
            button_size: ButtonSize::ALL[dice(3)].0, start_icon_windows: StartIcon::ALL[dice(5)].0,
            load_look: values[dice(3)], ai_look: values[dice(3)],
            app_names: dice(3) == 0, clock_in_status: dice(3) == 0, calendar_on_clock: dice(2) == 0, pointer_light: dice(2) == 0,
            clock_seconds: dice(2) == 0, light_motion: dice(2) == 0, lock_bar: dice(5) == 0, corners: (dice(5) * 25) as u8, bar_blur: (dice(3) * 40) as u8,
            load_values: Load::ALL.into_iter().map(|(load, _)| load).filter(|_| dice(3) > 0).collect(),
            ..Settings::default()
        }
    }
    let network = lumbak_platform::status::Network { kind: lumbak_platform::status::NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
    // (Somebody's own options, as they export them: `LUMBAK_OPTIONS` names the file. Only their options: not what they have pinned.)
    let theirs = std::env::var("LUMBAK_OPTIONS").ok().and_then(|path| std::fs::read_to_string(path).ok()).map(|text| lumbak_core::carry::read(&text, &Settings::default(), &Default::default(), "").expect("their options").0);
    let mut fell = Vec::new();
    for (look, strip) in [Look::Islands, Look::Base, Look::Windows11, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista].map(|look| (look, None)).into_iter().chain(lumbak_core::mac::STRIPS.map(|strip| (Look::Macos, Some(strip)))) {
        let own = |chosen: Settings| strip.map_or_else(|| chosen.clone(), |strip| lumbak_core::mac::dress(&chosen, strip));
        for edge in [Edge::Bottom, Edge::Left] {
            if theirs.as_ref().is_some_and(|own| (own.look, own.position) != (look, edge)) {
                continue;
            }
            let islands_glass = if dice(2) == 0 { Glass::Blur } else { Glass::Liquid };
            let mut t = Seen::on(own(theirs.clone().unwrap_or_else(|| Settings { islands_glass, ..any(&mut dice, look, edge) })), 1.0, SIZE).unwrap();
            t.bar.look(if islands_glass == Glass::Liquid { Look2::Liquid } else { Look2::Glass }).unwrap();
            let sound = Sound::new(&t.painter).unwrap();
            let mut start = super::start::Start::of_nobody();
            let (mut loads, mut plans) = (Vec::new(), Vec::new());
            for (load, _) in lumbak_core::settings::Load::ALL { widget::go(&mut loads, &t.painter, lumbak_core::load::Thing { load, drive: None }, 0.4).unwrap(); }
            for (ai, _) in crate::feeds::ai::made_up_plans() { widget::go(&mut plans, &t.painter, ai, 0.6).unwrap(); }
            let mut free: Option<Bar> = None;
            let one = Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(1), playing: true };
            let day = Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: lumbak_core::month::Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M"; 7], track: Some(&one), cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
            let now = || player::Now { cover: None, previous: true, next: true, shuffle: Some(true), repeat: None, sound: Some((3, 0.6, false)), lyrics: None };
            let mut past: Vec<String> = Vec::new();
            for _ in 0..steps {
                let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
                let at = match t.bar.screen.edge {
                    Edge::Left => (dice(70) as f32, dice(h) as f32),
                    Edge::Top => (dice(w) as f32, dice(70) as f32),
                    _ => (dice(w) as f32, (h - 1 - dice(70)) as f32),
                };
                let (what, went) = match dice(64) {
                    0..9 => {
                        // (Half the time over whatever is open.)
                        let at = if dice(2) == 0 { at } else { (dice(w) as f32, dice(h) as f32) };
                        let loose = free.as_mut().map_or(Ok(()), |f| f.point(Some(at)));
                        (format!("point {at:?}"), loose.and_then(|()| t.bar.point(Some(at))))
                    }
                    9 => ("point away".into(), t.bar.point(None)),
                    10 => ("tidy".into(), { t.bar.tidy(); free.iter_mut().for_each(Bar::tidy); Ok(()) }),
                    11..14 => {
                        let many = 1 + dice(40);
                        let front = 1 + dice(60) as isize;
                        let apps: Vec<Button> = (0..many).map(|n| Button { app: Seen::app(n), windows: (0..dice(4)).map(|k| Win { hwnd: (n * 4 + k + 1) as isize, title: format!("{n} {k}"), app: Seen::app(n), minimized: false }).collect(), recent: 0 }).collect();
                        (format!("show {many}"), t.bar.show(&t.painter, &mut t.icons, &apps, front))
                    }
                    14..16 => match t.bar.hit(at.0, at.1) {
                        Some(hit @ Hit::App(n)) => (format!("peek {n}"), t.bar.peek(&t.engine, &t.painter, Some((hit, "A name")), &[(1, "one"), (2, "two")][..dice(3)])),
                        _ => ("peek none".into(), t.bar.peek(&t.engine, &t.painter, None, &[])),
                    },
                    16 => {
                        let rect = RECT { left: 100, top: 100, right: 500, bottom: 400 };
                        let on = dice(2) == 0;
                        (format!("gaze {on}"), t.bar.gaze(&t.engine, &t.painter, on.then_some((1, rect))))
                    }
                    17 => ("press".into(), t.bar.press(Some(at)).and_then(|()| t.bar.press(None))),
                    18 => ("drawer".into(), t.bar.drawer(&t.engine, &t.painter)),
                    19 => {
                        let to = [None, Some(Panel::Home), Some(Panel::Quick), Some(Panel::Month), Some(Panel::Drawer)][dice(5)];
                        (format!("open {}", to.map_or("none", |to| match to { Panel::Home => "home", Panel::Quick => "quick", Panel::Month => "month", _ => "drawer" })), t.bar.open(to))
                    }
                    20 => {
                        let n = dice(6);
                        let sign = |k: usize| Sign { key: format!("t{k}"), icon: crate::bar::Drawn::Icon(Arc::new(icon(16, 0x30A0E0))) };
                        (format!("sign {n}"), t.bar.sign(&t.painter, [(0..n / 2).map(sign).collect(), (3..3 + n).map(sign).collect(), Vec::new()], "\u{E839}\u{E767}"))
                    }
                    21 => {
                        t.bar.grasp(at.0, at.1);
                        let along = if t.bar.screen.edge == Edge::Left { at.1 } else { at.0 };
                        let mut went = Ok(());
                        for k in 0..4 { went = went.and_then(|()| t.bar.haul(&t.painter, along + 40.0 * k as f32).map(|_| ())); }
                        ("drag".into(), went.and_then(|()| t.bar.let_go().map(|_| ())))
                    }
                    22 => {
                        let chosen = theirs.clone().unwrap_or_else(|| Settings { islands_glass, ..any(&mut dice, look, edge) });
                        ("set".into(), t.bar.set(&chosen))
                    }
                    23 => {
                        let n = dice(4) as u32;
                        let note = Notification { id: n, title: "Somebody".into(), text: "Something a little longer, 123456".into(), sender: Seen::app(1), call: false, code: None };
                        let notice = notice::Notice { note: &note, name: "Made-up mail", extra: None, more: dice(3), until: None };
                        (format!("notice {n}"), t.bar.notice(&t.painter, (n > 0).then_some(&notice), &mut t.icons))
                    }
                    24..26 => {
                        let face = match dice(3) {
                            0 => Face::Media(one.clone()),
                            1 => Face::Volume(lumbak_core::pill::Volume { level: 40, muted: false }),
                            _ => Face::Idle(Greeting::Morning),
                        };
                        ("say".into(), t.bar.say(&face, &mut t.icons, None))
                    }
                    26 => ("home".into(), t.bar.head(&t.painter, &day, &mut t.icons).and_then(|()| t.bar.open(Some(Panel::Home)))),
                    27 => ("play".into(), t.bar.play_big(&t.painter, &day, now(), &mut t.icons)),
                    28 => ("shrink".into(), t.bar.shrink()),
                    29 => match free.take() {
                        None if t.bar.playing() => {
                            let went = Bar::free(&t.engine, &t.painter, &sound, &t.bar, t.bar.big_at()).and_then(|mut f| {
                                f.take_player(&mut t.bar)?;
                                t.bar.emptied()?;
                                let to = t.bar.rests_at(t.bar.player_size());
                                f.comes_at(to)?;
                                free = Some(f);
                                Ok(())
                            });
                            ("off".into(), went)
                        }
                        Some(mut f) if t.bar.opened().is_none() && !t.bar.flat() => ("back".into(), t.bar.takes_in(&mut f).map(|()| t.bar.bin(f))),
                        Some(f) => ("loose gone".into(), { t.bar.bin(f); Ok(()) }),
                        None => ("nothing".into(), Ok(())),
                    },
                    30 | 31 => {
                        let about = Button { app: Seen::app(1), windows: vec![Win { hwnd: 2, title: "one".into(), app: Seen::app(1), minimized: false }], recent: 0 };
                        let on = Hit::App(0);
                        let about = menu::About { on, name: "An app", of: menu::Of::App(&about, true, Default::default()) };
                        ("menu".into(), if dice(3) == 0 { t.bar.menu_away() } else { t.bar.menu(&t.engine, &t.painter, at, (dice(2) == 0).then_some(&about)) })
                    }
                    32 | 33 => ("start".into(), t.bar.start(&t.engine, &t.painter, &mut start, &[])),
                    34 => ("look".into(), t.bar.look(if dice(2) == 0 { Look2::Liquid } else { Look2::Glass })),
                    35..43 => {
                        let widget = [Widget::Load, Widget::Load, Widget::Ai, Widget::Devices, Widget::Notes][dice(5)];
                        let opens = dice(3) > 0;
                        let told = match widget {
                            Widget::Load => { let mut h = crate::feeds::load::Loads::made_up(|_| {}).history; if dice(2) == 0 { h.heats.clear(); } t.bar.busy(&t.painter, &h, &loads).and_then(|()| t.bar.history(&t.painter, &h)) }
                            Widget::Ai => { let p = crate::feeds::ai::made_up_plans(); let n = dice(p.len() + 1); t.bar.plans(&t.painter, &p[..n], &plans, None, 0).and_then(|()| t.bar.limits(&t.painter, &p[..n], None, 0)) }
                            Widget::Devices => { let d = crate::feeds::devices::made_up(); t.bar.batteries(&t.painter, &d[..dice(d.len() + 1)]) }
                            _ => Ok(()),
                        };
                        (format!("widget {widget:?} {opens}"), told.and_then(|()| if opens { t.bar.open(Some(Panel::Widget(widget))) } else { Ok(()) }))
                    }
                    43 => ("spin".into(), { let on = dice(2) == 0; t.bar.spin_button(Widget::Ai, on).and_then(|()| t.bar.nod_button()) }),
                    // (What was asked for as its panel opened comes when another may be open.)
                    44 => ("devices late".into(), { let d = crate::feeds::devices::made_up(); t.bar.devices(&t.painter, &d[..dice(d.len() + 1)]) }),
                    45 => {
                        let h = crate::feeds::load::Loads::made_up(|_| {}).history;
                        ("busy".into(), t.bar.busy(&t.painter, &h, &loads))
                    }
                    46 => ("button".into(), { let at = t.bar.head_button().map(|(_, s)| (s.x + 3.0, s.y + 3.0)); t.bar.point(at) }),
                    47..52 => {
                        use lumbak_core::quick::{State, Tile};
                        if t.bar.opened() == Some(Panel::Quick) {
                            t.bar.quick.view = [None, Some(Tile::Load), Some(Tile::Ai), Some(Tile::Devices), Some(Tile::Theme), Some(Tile::Sound), Some(Tile::Network), Some(Tile::Notes), Some(Tile::Agenda), Some(Tile::Calc)][dice(10)];
                        }
                        let state = State { sound: true, wifi: Some(true), quiet: Some(dice(2) == 0), ..State::default() };
                        let app = |id: usize| crate::feeds::mixer::Playing { id: id as _, app: Arc::new(lumbak_platform::sessions::App { app: format!("a{id}"), name: format!("App {id}"), icon: None }), sound: lumbak_core::sounds::Sound { level: (id % 5) as f32 / 5.0, muted: id % 3 == 0 } };
                        let apps: Vec<_> = (0..dice(6)).map(|_| dice(9)).collect::<std::collections::BTreeSet<_>>().into_iter().map(app).collect();
                        let q = Quick { sound: Some(('\u{E767}', dice(100) as u8)), outputs: &[("a", "Speakers", true), ("b", "Headphones", false)][..1 + dice(2)], apps: (dice(4) > 0).then_some(&apps[..]), screens: &[("0", "Screen", 70)], state, network: &network, devices: &[], battery: None, known: true, leaving: false };
                        let opens = dice(2) == 0;
                        (format!("quick {opens}"), t.bar.quick(&t.painter, &q).and_then(|()| if opens { t.bar.open(Some(Panel::Quick)) } else { Ok(()) }))
                    }
                    54..60 if t.bar.flat() => {
                        let panel = [Panel::Calendar, Panel::Volume, Panel::Notes][dice(3)];
                        let q = Quick { sound: Some(('\u{E767}', 30)), outputs: &[("a", "Speakers", true)], apps: None, screens: &[], state: Default::default(), network: &network, devices: &[], battery: None, known: true, leaving: false };
                        let went = t.bar.open(Some(panel)).and_then(|()| match panel {
                            Panel::Calendar => t.bar.calendar(&t.painter, &day),
                            Panel::Volume => t.bar.volume(&t.painter, &q),
                            _ => t.bar.notes(&t.painter, &[], &mut t.icons).and_then(|()| t.bar.actions(&t.painter, &q)),
                        });
                        (format!("flyout {panel:?}"), went)
                    }
                    52 | 53 => {
                        let note = |id: u32| lumbak_platform::notes::Note { id, app: String::new(), app_name: ["Made-up mail", "Chat"][id as usize % 2].into(), title: format!("Made-up {id}"), text: "Nothing of the user's".into(), when: std::time::SystemTime::now(), extra: Default::default() };
                        let all: Vec<_> = (0..dice(6) as u32).map(note).collect();
                        ("notes".into(), t.bar.notes(&t.painter, &all, &mut t.icons))
                    }
                    _ => ("settle".into(), t.bar.settle(Instant::now()).map(|_| ())),

                };
                past.push(what);
                if slow > 0 {
                    std::thread::sleep(std::time::Duration::from_millis(dice(slow as usize) as u64));
                }
                if let Err(e) = went {
                    fell.push(format!("{look:?} {edge:?}: {e} after {:?}", &past[past.len().saturating_sub(14)..]));
                    break;
                }
            }
        }
    }
    assert!(fell.is_empty(), "{}", fell.join("\n"));
}
