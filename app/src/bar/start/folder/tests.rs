use super::super::super::seen::{Seen, looked_at};
use super::*;
use crate::Mind;
use lumbak_core::blocks::Style;
use lumbak_core::edge::Edge;
use lumbak_core::search::Item;
use lumbak_core::settings::Look;
use lumbak_core::state::{self, State};

const APPS: [&str; 28] = [
    "Calculator", "Camera", "Clock", "Editor", "Files", "Mail", "Maps", "Notes", "Paint", "Photos", "Player", "Terminal", "Traffic", "Translator", "Trips", "Video", "Voice", "Wallet", "Weather", "Web", "Whiteboard", "Wiki", "Words", "World",
    "Writer", "Year", "Yoga", "Zip",
];
const HUES: [[u8; 3]; 6] = [[46, 125, 214], [232, 98, 44], [53, 168, 83], [232, 181, 42], [138, 80, 200], [30, 170, 180]];
const WHOLE: (f32, f32) = (1100.0, 860.0);
const ESC: usize = 0x1B;
const ENTER: usize = 0x0D;
const DOWN: usize = 0x28;
const RIGHT: usize = 0x27;

/// A Start menu of one kind on a monitor that isn't there, with made-up pins, two of them in a folder and five in another.
struct Tried {
    seen: Seen,
    start: Start,
    pins: State,
    mind: Mind,
    name: String,
}

impl Tried {
    fn new(name: &str, chosen: Settings, hangs: bool, scale: f32, size: (f32, f32)) -> Result<Tried> {
        let chosen = Settings { position: if hangs { Edge::Top } else { Edge::Bottom }, icons_in_start: false, start_windows: false, ..chosen };
        let size = ((size.0 * scale) as i32, (size.1 * scale) as i32);
        let mut start = Start::of_nobody();
        start.index = Index::new(APPS.iter().enumerate().map(|(n, name)| Item { name: name.to_string(), key: Seen::app(n), ..Item::default() }).collect());
        (start.stamp, start.user) = (Some(1), "Somebody".into());
        for (n, side) in (0..APPS.len()).flat_map(|n| [ICON, TILE, eight::PICTURE, 28.0, BIG].map(|v| (n, (v * scale).round() as u32))) {
            let ([r, g, b], half) = (HUES[n % HUES.len()], side as f32 / 2.0);
            let of = |i: u32| if ((i % side) as f32 + 0.5 - half).hypot((i / side) as f32 + 0.5 - half) < half - 1.0 { [b, g, r, 255] } else { [0; 4] };
            start.icons.have.insert((Seen::app(n), side, false), Some(Icon { w: side, h: side, bgra: (0..side * side).flat_map(of).collect() }));
        }
        let of = |id, name: &str, apps: Range<usize>| Folder { id, name: name.into(), apps: apps.map(Seen::app).collect(), ..Folder::default() };
        let pins = State { pins: (0..11).map(Seen::app).collect(), folders: vec![of(1, "Work", 1..6), of(2, "", 8..10)], ..State::default() };
        let mut tried = Tried { seen: Seen::on(chosen, scale, size)?, start, pins, mind: Mind::new(), name: format!("start-folder-{name}-{}", if hangs { "top" } else { "low" }) };
        tried.show()?;
        Ok(tried)
    }

    /// The menu opens.
    fn show(&mut self) -> Result<()> {
        self.start.on_bar(&self.pins);
        let (pins, Tried { seen, start, mind, .. }) = (self.pins.start_buttons(), &mut *self);
        if seen.bar.start_in_pill() {
            seen.bar.start_room(start, &pins);
            mind.home(|home| seen.bar.head(&seen.painter, home, &mut Icons::new()))?;
            seen.bar.open(Some(Panel::Home))?;
        }
        seen.bar.start(&seen.engine, &seen.painter, start, &pins)?;
        self.turn()
    }

    fn turn(&mut self) -> Result<()> {
        let Tried { seen, start, mind, .. } = self;
        _ = seen.bar.blocks_look(&seen.painter, start)?;
        if seen.bar.untold().is_some() { mind.home(|home| seen.bar.head(&seen.painter, home, &mut Icons::new())) } else { Ok(()) }
    }

    fn look(&self, what: &str) -> Result<()> {
        looked_at(&self.seen, &format!("{}-{what}", self.name))
    }

    /// The same halfway through a change.
    fn half(&self, what: &str) -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        lumbak_compose::shot(&self.seen.bar.screen, 90)?.keep(&format!("{}-{what}", self.name)).map_err(windows::core::Error::from).map(|_| ())
    }

    fn has(&self, key: Key) -> bool {
        self.seen.bar.lane().is_some_and(|lane| lane.places.iter().any(|p| p.key == key) && lane.things.iter().any(|t| t.key == key))
    }

    /// Where the pins are, whether a card is over them or not.
    fn pins(&self) -> Vec<Place> {
        self.seen.bar.pins_lane().map_or(Vec::new(), |lane| lane.places.to_vec())
    }

    /// A point of the menu that is out of the card, by its corner.
    fn out(&self) -> (f32, f32) {
        self.seen.bar.start_at().map(|at| (at.x + 6.0, at.y + 6.0)).unwrap()
    }

    fn open(&self) -> usize {
        self.start.folding.inside.len()
    }

    /// The middle of that on the screen.
    fn middle(&self, key: Key) -> (f32, f32) {
        let lane = self.seen.bar.lane().unwrap();
        let (at, from) = (lane.place(key).unwrap_or_else(|| panic!("{key:?} is not there")), lane.from());
        (from.0 + at.x + at.w / 2.0, from.1 + at.y + at.h / 2.0)
    }

    /// The loop does what is asked for.
    fn keep(&mut self, ask: Option<Ask>) -> Result<Option<Ask>> {
        let Some(Ask::Keep(what, key)) = &ask else { return Ok(ask) };
        assert_eq!(*what, offers::Do::Open);
        self.start.turn(key, false);
        self.tell().map(|()| None)
    }

    fn tell(&mut self) -> Result<()> {
        self.start.on_bar(&self.pins);
        self.seen.bar.start_pinned(&self.seen.painter, &mut self.start, &self.pins.start_buttons())?;
        self.turn()
    }

    fn click(&mut self, key: Key) -> Result<Option<Ask>> {
        let at = self.middle(key);
        self.press(at)
    }

    fn press(&mut self, (x, y): (f32, f32)) -> Result<Option<Ask>> {
        self.seen.bar.point(Some((x, y)))?;
        let Some(Hit::Found(Some(pick))) = self.seen.bar.hit(x, y) else { panic!("{}: nothing is found at {x}, {y}", self.name) };
        let ask = self.seen.bar.start_pick(&self.seen.painter, &mut self.start, pick)?;
        self.keep(ask)
    }

    fn key(&mut self, key: usize) -> Result<Option<Ask>> {
        let ask = self.seen.bar.start_key(&self.seen.painter, &mut self.start, key)?;
        self.keep(ask)
    }

    /// That is dragged there, held so long, and let go; `seen`: with it in the hand it is looked at.
    fn drag(&mut self, key: Key, to: (f32, f32), hold: bool, seen: &str) -> Result<()> {
        let from = self.middle(key);
        assert!(self.seen.bar.take_pin(&self.start, from.0, from.1), "{}", self.name);
        for n in 1..=12 {
            let on = |a: f32, b: f32| a + (b - a) * n as f32 / 12.0;
            assert!(self.seen.bar.drag_pin(&self.seen.painter, &mut self.start, (on(from.0, to.0), on(from.1, to.1)))?);
            self.turn()?;
        }
        if hold {
            std::thread::sleep(folders::HOLD);
        }
        if !seen.is_empty() {
            self.look(seen)?;
        }
        let own = self.seen.bar.drop_pin(&self.seen.painter, &mut self.start)?.unwrap();
        state::on_start(&mut self.pins, |now| (now.pins, now.folders) = (own.pins, own.folders));
        self.start.on_bar(&self.pins);
        assert_eq!(self.start.buttons(), self.pins.start_buttons(), "{}", self.name);
        self.turn()
    }
}

/// All there is to do with one, in a menu of that kind, below and above, at each scale.
fn play(name: &str, chosen: Settings) -> Result<()> {
    for (hangs, scale) in [(false, 1.0), (true, 1.5)] {
        let mut t = Tried::new(name, chosen.clone(), hangs, scale, WHOLE)?;
        let bar = (t.pins.pins.clone(), t.pins.folders.clone());
        assert_eq!(t.start.pins.iter().map(|p| &p.1[..]).take(3).collect::<Vec<_>>(), ["Calculator", "Work", "Maps"]);
        t.look("shut")?;
        // A click opens it over the pins, none of which moves; and any click out of it only closes it.
        let was = t.pins();
        assert_eq!(t.click(Key::Pin(1))?, None);
        t.look("open")?;
        assert!(t.open() == 5 && (0..5).all(|n| t.has(Key::In(n))) && t.pins() == was, "{name}: open");
        let (card, menu) = (t.seen.bar.starts.card.as_ref().unwrap().at, t.seen.bar.start_at().unwrap());
        let pin = t.seen.bar.pin_at(1).unwrap();
        assert!(card.x > 0.0 && card.x + card.w < menu.w && card.y > -menu.h && card.y + card.h < 0.0, "{name}: {card:?} in {menu:?}");
        assert!(card.x <= pin.x + pin.w + 8.0 * scale && card.x + card.w >= pin.x - 8.0 * scale && card.y <= pin.y + pin.h + 8.0 * scale && card.y + card.h >= pin.y - 8.0 * scale, "{name}: {card:?} by {pin:?}");
        let out = t.out();
        assert_eq!((t.press(out)?, t.open(), t.pins() == was, t.seen.bar.starting()), (None, 0, true, true), "{name}: out of it");
        assert_eq!(t.seen.bar.start_place(None).map(|p| p.0), Some(Key::Pin(1)), "{name}: its light");
        t.look("closed")?;
        t.click(Key::Pin(1))?;
        t.half("opening")?;
        // (Its own place is out of it too, or under it.)
        let own = t.pins().iter().find(|p| p.key == Key::Pin(1)).unwrap().at;
        let from = t.seen.bar.pins_lane().unwrap().from();
        let own = (from.0 + own.x + own.w / 2.0, from.1 + own.y + 4.0);
        assert!(matches!(t.seen.bar.hit(own.0, own.1), Some(Hit::Found(Some(Pick::Out | Pick::In(_) | Pick::Name) | None))), "{name}: what is under it");
        t.look("open again")?;
        t.press(out)?;
        t.half("closing")?;
        assert!(!t.seen.bar.start_card() && !t.has(Key::In(0)));
        // By the keys: Enter, to its first app, about its apps only, and Enter starts that. Esc closes it and nothing else.
        assert_eq!(t.key(ENTER)?, None);
        let on = |t: &mut Tried| t.seen.bar.start_place(None).map(|p| p.0);
        assert_eq!(on(&mut t), None);
        t.key(DOWN)?;
        assert_eq!(on(&mut t), Some(Key::In(0)), "{name}");
        for _ in 0..12 {
            t.key(RIGHT)?;
            t.key(DOWN)?;
            assert!(matches!(on(&mut t), Some(Key::In(_))), "{name}");
        }
        t.look("keys")?;
        let Some(Key::In(n)) = on(&mut t) else { panic!() };
        assert_eq!(t.key(ENTER)?, Some(Ask::Start(t.start.folding.inside[n].0.clone())));
        assert_eq!(t.click(Key::In(0))?, Some(Ask::Start(Seen::app(1))));
        assert_eq!((t.key(ESC)?, t.open(), t.seen.bar.starting()), (None, 0, true));
        // What is typed closes it, and finds.
        t.click(Key::Pin(1))?;
        let Tried { seen, start, .. } = &mut t;
        seen.bar.start_typed(&seen.painter, start, u16::from(b'c'))?;
        assert_eq!((t.open(), t.seen.bar.start_card(), t.seen.bar.start_text()), (0, false, "c"), "{name}");
        // (Windows 8.1's leaves its search by another.)
        for _ in 0..2 {
            if t.pins().is_empty() || !t.seen.bar.start_text().is_empty() {
                t.key(ESC)?;
            }
        }
        t.turn()?;
        // Its name is written where it is, by a click on it or from its menu, and is Start's own from then on.
        t.click(Key::Pin(1))?;
        let card = t.seen.bar.starts.card.as_ref().unwrap();
        let line = (menu.x + card.at.x + card.at.w / 2.0, menu.y + menu.h + card.at.y + t.seen.bar.px(HEAD / 2.0));
        t.press(line)?;
        assert!(t.seen.bar.naming() && t.seen.bar.hit(line.0, line.1) == Some(Hit::Head), "{name}");
        crate::acts::folders::named(&mut t.seen.bar, &t.seen.painter, &mut t.start, &mut t.pins, None, false)?;
        assert!(!t.seen.bar.naming(), "{name}");
        t.press(out)?;
        let folder = t.start.pins[1].0.clone();
        t.start.turn(&folder, true);
        t.tell()?;
        assert!(t.seen.bar.naming());
        t.look("selected")?;
        t.seen.bar.name_typed("Office".encode_utf16())?;
        t.look("naming")?;
        crate::acts::folders::named(&mut t.seen.bar, &t.seen.painter, &mut t.start, &mut t.pins, None, true)?;
        assert_eq!((&t.start.pins[1].1[..], t.pins.folders[0].name.as_str(), t.seen.bar.naming(), t.open()), ("Office", "Work", false, 5));
        // One of its apps is put in another order there.
        let first = t.middle(Key::In(0));
        t.drag(Key::In(3), (first.0 + 16.0 * scale, first.1 + 14.0 * scale), false, "dragging")?;
        assert_eq!((&t.start.folding.inside[0].1[..], t.open()), ("Files", 5), "{name}");
        // Out of the card, that goes, and the app is a pin in the hand.
        let to = if name == "81" { (menu.x + menu.w * 0.9, menu.y + menu.h * 0.5) } else { out };
        t.drag(Key::In(0), to, false, "out")?;
        let pinned = |t: &Tried, app: &str| t.start.pins[..t.start.pinned].iter().filter(|p| p.1 == app).count();
        assert_eq!((t.open(), t.seen.bar.start_card(), pinned(&t, "Files")), (0, false, 1), "{name}");
        t.look("shut again")?;
        // And held over the closed one it goes in.
        let (n, folder) = (t.start.pins.iter().position(|p| p.1 == "Files").unwrap(), t.start.pins.iter().position(|p| p.1 == "Office").unwrap());
        t.drag(Key::Pin(n), t.middle(Key::Pin(folder)), true, "")?;
        assert_eq!(pinned(&t, "Files"), 0, "{name}");
        // One that has none left but one is no folder: its card goes too.
        let n = t.start.pins.iter().position(|p| folders::is(&p.0) && p.1 != "Office").unwrap();
        t.click(Key::Pin(n))?;
        t.look("nameless")?;
        assert_eq!(t.open(), 2);
        state::on_start(&mut t.pins, |own| folders::take_out(own, &Seen::app(8)));
        t.tell()?;
        t.half("undone")?;
        assert_eq!((t.open(), t.seen.bar.start_card()), (0, false), "{name}");
        // Held over another they are a folder.
        let n = t.start.pins.iter().position(|p| p.1 == "Maps").unwrap();
        t.drag(Key::Pin(n), t.middle(Key::Pin(n + 1)), true, "over")?;
        assert_eq!(folders::inside(&t.start.pins[n].0).count(), 2, "{name}: {:?}", t.start.pins);
        t.look("two")?;
        // Over the side of what shows it goes past the one that is there, and isn't kept waiting to be in a folder with it.
        if matches!(name, "tile" | "10") {
            let (row, last) = (if name == "10" { 3 } else { 6 }, t.start.pinned - 1);
            let n = if last + 1 >= row { row - 1 } else { last };
            let (was, to) = (t.start.pins[n - 1].0.clone(), t.middle(Key::Pin(n)));
            t.drag(Key::Pin(n - 1), (to.0 + 400.0, to.1), false, "")?;
            assert_eq!(t.start.pins[n].0, was, "{name}: at the side");
        }
        assert_eq!((t.pins.pins.clone(), t.pins.folders.clone()), bar, "the bar's are as they were");
        // More than fit roll, and those that show are under the wheel.
        let all: Vec<String> = (0..APPS.len()).map(Seen::app).collect();
        state::on_start(&mut t.pins, |own| {
            own.pins = all.clone();
            own.folders = vec![Folder { id: 1, name: "All".into(), apps: all.clone(), ..Folder::default() }];
        });
        t.tell()?;
        t.click(Key::Pin(0))?;
        t.look("all")?;
        let lane = t.seen.bar.lane().unwrap();
        let (first, long, shown) = (t.middle(Key::In(0)), t.seen.bar.starts.card.as_ref().unwrap().long, lane.size.1);
        assert!(long > shown, "{name}");
        t.seen.bar.start_wheel(&t.seen.painter, &mut t.start, first, -20.0)?;
        assert_eq!(first.1 - t.middle(Key::In(0)).1, long - shown, "{name}: rolled");
        t.look("rolled")?;
        // One that leaves it goes, and it is still open.
        state::on_start(&mut t.pins, |own| folders::take_out(own, &Seen::app(2)));
        t.tell()?;
        assert_eq!((t.open(), t.seen.bar.start_card(), t.has(Key::In(26)), t.has(Key::In(27))), (27, true, true, false), "{name}");
        t.look("one less")?;
    }
    Ok(())
}

fn own(start_menu: StartMenu) -> Settings {
    Settings { start_menu, ..Settings::default() }
}

fn of(look: Look, start_menu: StartMenu) -> Settings {
    Settings { look, start_menu, ..Settings::default() }
}

fn blocks() -> Settings {
    let mut chosen = own(StartMenu::Tile);
    chosen.start_blocks.arrange(Style::Balanced.laid());
    chosen
}

/// By its folder, wherever that is, with as little way for the pointer as there can be.
#[test]
fn a_card_is_beside_its_folder() {
    let at = |x, y| beside(Shape { x, y, w: 100.0, h: 80.0, r: 0.0 }, (300.0, 200.0), (800.0, 600.0), (12.0, 4.0));
    assert_eq!(at(350.0, -560.0), (250.0, -476.0), "under it");
    assert_eq!(at(350.0, -120.0), (250.0, -324.0), "no room under it: over it");
    assert_eq!((at(0.0, -560.0).0, at(700.0, -560.0).0), (12.0, 488.0), "within the menu");
    let low = |x| beside(Shape { x, y: -200.0, w: 100.0, h: 80.0, r: 0.0 }, (300.0, 200.0), (800.0, 300.0), (12.0, 4.0));
    assert_eq!((low(100.0), low(600.0)), ((204.0, -212.0), (296.0, -212.0)), "at a side");
}

/// The menu is closed with one open and opened again at once: there is none open, and one click opens it.
#[test]
fn closed_with_the_menu_it_is_closed() -> Result<()> {
    for (name, chosen) in [("tile", own(StartMenu::Tile)), ("pill", own(StartMenu::Pill)), ("10", of(Look::Windows10, StartMenu::Tile)), ("81", of(Look::Windows81, StartMenu::Tile))] {
        let mut t = Tried::new(&format!("again-{name}"), chosen, false, 1.0, WHOLE)?;
        t.click(Key::Pin(1))?;
        assert_eq!(t.open(), 5, "{name}");
        t.seen.bar.open(None)?;
        t.show()?;
        t.look("again")?;
        assert!(t.open() == 0 && !t.seen.bar.start_card(), "{name}");
        t.click(Key::Pin(1))?;
        assert!(t.open() == 5 && t.seen.bar.start_card(), "{name}");
    }
    Ok(())
}

/// On a small screen, and on one with everything bigger, the card is still within its menu.
#[test]
fn one_on_a_small_screen() -> Result<()> {
    for (name, chosen) in [("tile", own(StartMenu::Tile)), ("pill", own(StartMenu::Pill)), ("blocks", blocks()), ("10", of(Look::Windows10, StartMenu::Tile)), ("81", of(Look::Windows81, StartMenu::Tile))] {
        let mut t = Tried::new(&format!("small-{name}"), chosen, false, 1.5, (683.0, 512.0))?;
        t.click(Key::Pin(1))?;
        t.look("open")?;
        let (card, menu) = (t.seen.bar.starts.card.as_ref().unwrap(), t.seen.bar.start_at().unwrap());
        assert!(card.at.x >= 0.0 && card.at.w <= menu.w && card.at.h <= menu.h && card.shown > 0.0, "{name}: {:?} in {menu:?}", card.at);
        t.key(DOWN)?;
        assert!(matches!(t.key(ENTER)?, Some(Ask::Start(_))), "{name}");
    }
    Ok(())
}

#[test]
fn one_in_the_menu_of_its_own() -> Result<()> {
    play("tile", own(StartMenu::Tile))
}

#[test]
fn one_in_the_pill() -> Result<()> {
    play("pill", own(StartMenu::Pill))
}

#[test]
fn one_in_the_pins_block() -> Result<()> {
    play("blocks", blocks())
}

#[test]
fn one_among_windows_10s_tiles() -> Result<()> {
    play("10", of(Look::Windows10, StartMenu::Tile))
}

#[test]
fn one_among_windows_81s_tiles() -> Result<()> {
    play("81", of(Look::Windows81, StartMenu::Tile))
}

/// A tile of Windows 8.1's is pulled by its corner: it takes two columns, or two of each, and the rest make room; a big folder's icons
/// start their apps, and the rest of it opens it. And that Start has all the screen, with the bar there only for the pointer.
#[test]
fn a_tile_is_made_bigger_by_its_corner() -> Result<()> {
    let mut t = Tried::new("sizes", of(Look::Windows81, StartMenu::Tile), false, 1.0, WHOLE)?;
    let (step, all) = (t.pins()[1].at.y - t.pins()[0].at.y, t.seen.bar.start_at().unwrap());
    assert_eq!((all.w, all.h), WHOLE);
    let from = |t: &Tried| t.seen.bar.pins_lane().unwrap().from();
    let pull = |t: &mut Tried, key: Key, by: (f32, f32), name: &str| -> Result<Shape> {
        let (at, (x, y)) = (t.pins().iter().find(|p| p.key == key).unwrap().at, from(t));
        let corner = (x + at.x + at.w - 6.0, y + at.y + at.h - 6.0);
        t.seen.bar.point(Some(corner))?;
        t.look(&format!("{name}-0"))?;
        assert!(grid::widens() && t.seen.bar.take_pin(&t.start, corner.0, corner.1));
        for n in 1..=6 {
            let to = (corner.0 + by.0 * n as f32 / 6.0, corner.1 + by.1 * n as f32 / 6.0);
            assert!(t.seen.bar.drag_pin(&t.seen.painter, &mut t.start, to)?);
        }
        t.half(&format!("{name}-1"))?;
        let own = t.seen.bar.drop_pin(&t.seen.painter, &mut t.start)?.unwrap();
        assert_eq!(own.pins, t.pins.pins);
        t.pins.tile_sizes = own.tile_sizes;
        t.look(&format!("{name}-2"))?;
        Ok(t.pins().iter().find(|p| p.key == key).unwrap().at)
    };
    let side = t.pins()[0].at.w;
    let big = pull(&mut t, Key::Pin(1), (step, step), "folder")?;
    assert_eq!((big.w, big.h), (step + side, step + side));
    let wide = pull(&mut t, Key::Pin(0), (step, 10.0), "app")?;
    assert_eq!((wide.w, wide.h), (step + side, side));
    assert_eq!(t.pins.tile_sizes.len(), 2);
    let places = t.pins();
    for (n, a) in places.iter().enumerate() {
        assert!(places[n + 1..].iter().all(|b| a.at.x + a.at.w <= b.at.x || b.at.x + b.at.w <= a.at.x || a.at.y + a.at.h <= b.at.y || b.at.y + b.at.h <= a.at.y), "none is over another");
    }
    // Its second icon is its second app; the rest of it is the folder.
    let (at, (x, y)) = (places[1].at, from(&t));
    let icon = t.seen.bar.folder_mini(at, 1);
    assert_eq!(t.press((x + icon.x + icon.w / 2.0, y + icon.y + icon.h / 2.0))?, Some(Ask::Start(Seen::app(2))));
    assert!(t.press((x + at.x + 8.0, y + at.y + at.h - 60.0))?.is_none() && t.open() == 5);
    t.look("open")?;
    t.key(ESC)?;
    // Small again, it is forgotten.
    pull(&mut t, Key::Pin(1), (-step, -step), "small")?;
    assert_eq!(t.pins.tile_sizes.len(), 1);
    // The bar is out until the pointer gets to its edge, and while it is on it.
    let foot = |t: &Tried| t.seen.bar.screen.deep() - t.seen.bar.screen.lay(t.seen.bar.ground()).y;
    assert!(foot(&t) <= 0.0);
    t.seen.bar.point(Some((500.0, WHOLE.1 - 1.0)))?;
    t.look("called")?;
    assert!(foot(&t) > 0.0 && !matches!(t.seen.bar.hit(500.0, WHOLE.1 - 10.0), Some(Hit::Found(_))));
    t.seen.bar.point(Some((500.0, WHOLE.1 - 20.0)))?;
    assert!(foot(&t) > 0.0);
    t.seen.bar.point(Some((500.0, WHOLE.1 - 90.0)))?;
    assert!(foot(&t) <= 0.0);
    t.seen.bar.open(None)?;
    assert!(foot(&t) > 0.0);
    Ok(())
}

/// Windows 7's list has each app by itself, and Vista's.
#[test]
fn windows_7s_list_is_a_plain_one() -> Result<()> {
    for (name, look) in [("7", Look::Windows7), ("vista", Look::WindowsVista)] {
        let t = Tried::new(name, of(look, StartMenu::Tile), false, 1.0, WHOLE)?;
        assert_eq!((t.start.pinned, &t.start.pins[1].1[..]), (11, "Camera"));
        t.look("list")?;
    }
    Ok(())
}
