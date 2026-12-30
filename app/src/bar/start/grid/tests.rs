use super::super::super::seen::Seen;
use super::*;
use crate::{Mind, ai, devices, load, mixer};
use lumbak_core::edge::Edge;
use lumbak_core::pill;
use lumbak_core::search::Item;
use lumbak_core::settings::Look;

/// A menu on a monitor that isn't there, with made-up apps, and all that tells its blocks.
struct Tried {
    seen: Seen,
    start: Start,
    mind: Mind,
    loads: load::Loads,
    ais: ai::Ais,
    devices: devices::Devices,
    chosen: Settings,
}

impl Tried {
    fn new(chosen: Settings, scale: f32, size: (i32, i32)) -> Result<Tried> {
        let mut chosen = chosen;
        let seen = Seen::on(chosen.clone(), scale, size)?;
        let mut start = Start::of_nobody();
        let names = ["Calculator", "Camera", "Clock", "Editor", "Files", "Mail", "Maps", "Notes", "Paint", "Photos", "Player", "Terminal", "Weather"];
        start.index = Index::new(names.iter().enumerate().map(|(n, name)| Item { name: name.to_string(), key: Seen::app(n), ..Item::default() }).collect());
        (start.stamp, start.user) = (Some(1), "Somebody".into());
        let mut mind = Mind::new();
        mind.state.media = Some(pill::Track { title: "A song".into(), artist: "Nobody".into(), app: "made up".into(), playing: true });
        mind.played = lumbak_core::played::Played::new(std::time::Duration::from_secs(50), Instant::now(), std::time::Duration::from_secs(200), 1.0, true);
        let (loads, ais) = (load::Loads::made_up(|_| {}), ai::Ais::watch(&mut chosen, false, false, |_| {}));
        let devices = devices::Devices::watch(&mut chosen, false, false, |_| {});
        mixer::pretend(3);
        Ok(Tried { seen, start, mind, loads, ais, devices, chosen })
    }

    fn open(&mut self) -> Result<()> {
        self.turn()?; // (the bar's widgets are told first: they move its tile)
        let (pins, Tried { seen, start, mind, .. }) = ((0..8).map(Seen::app).collect::<Vec<_>>(), &mut *self);
        let mut icons = Icons::new();
        if seen.bar.start_in_pill() {
            seen.bar.start_room(start, &pins);
            mind.home(|home| seen.bar.head(&seen.painter, home, &mut icons))?;
            seen.bar.open(Some(Panel::Home))?;
        }
        seen.bar.start(&seen.engine, &seen.painter, start, &pins)?;
        self.turn()
    }

    /// The end of a turn of the loop, and what the blocks asked for then.
    fn turn(&mut self) -> Result<()> {
        let mut icons = Icons::new();
        for _ in 0..2 {
            let bars = std::slice::from_mut(&mut self.seen.bar);
            crate::acts::blocks::look(bars, crate::acts::blocks::Room { painter: &self.seen.painter, start: &mut self.start, icons: &mut icons, mind: &mut self.mind, loads: &mut self.loads, ais: &mut self.ais, devices: &mut self.devices, chosen: &mut self.chosen, keep: None })?;
            self.loads.came(0, &mut self.chosen, bars, &self.seen.painter)?;
            self.ais.show(&self.chosen, bars, &self.seen.painter)?;
            self.devices.came(0, &mut self.chosen, bars, &self.seen.painter)?;
        }
        self.sound();
        Ok(())
    }

    /// Where that is, as the pointer finds it.
    fn at(&self, touch: Touch) -> (f32, f32) {
        self.seen.bar.touches().into_iter().find(|t| t.0 == touch).unwrap_or_else(|| panic!("{touch:?} is not there")).1
    }

    fn click(&mut self, touch: Touch) -> Result<()> {
        // (One there is to add may be in another page.)
        let there = |tried: &Self, touch| tried.seen.bar.touches().iter().any(|t| t.0 == touch);
        for page in (0..9).map(Touch::Page) {
            if matches!(touch, Touch::Add(_)) && !there(self, touch) && there(self, page) {
                self.click(page)?;
            }
        }
        let (x, y) = self.at(touch);
        // (An arrangement is tried by bringing it to the middle.)
        if let Some(Hit::Found(Some(Pick::Grid(look @ Touch::Look(_))))) = self.seen.bar.beneath(x, y).filter(|_| !matches!(touch, Touch::Look(_))) {
            return self.click(look);
        }
        assert!(self.seen.bar.beneath(x, y) == Some(Hit::Found(Some(Pick::Grid(touch)))), "{touch:?} at {x} {y}");
        self.seen.bar.point(Some((x, y)))?;
        self.seen.bar.start_pick(&self.seen.painter, &mut self.start, Pick::Grid(touch))?;
        self.turn()
    }

    fn drag(&mut self, touch: Touch, by: (f32, f32)) -> Result<()> {
        let (x, y) = self.at(touch);
        assert!(self.seen.bar.grab(x, y)?.is_some());
        for n in 1..=10 {
            assert!(self.seen.bar.drag(x + by.0 * n as f32 / 10.0, y + by.1 * n as f32 / 10.0)?.is_some());
            self.turn()?;
        }
        assert!(self.seen.bar.drop_slider()?);
        self.turn()
    }

    fn key(&mut self, key: usize) -> Result<Option<Ask>> {
        let ask = self.seen.bar.start_key(&self.seen.painter, &mut self.start, key)?;
        self.turn().map(|_| ask)
    }

    fn typed(&mut self, text: &str) -> Result<()> {
        text.encode_utf16().try_for_each(|unit| self.seen.bar.start_typed(&self.seen.painter, &mut self.start, unit))?;
        self.turn()
    }

    fn grid(&self) -> Option<&Grid> {
        self.seen.bar.start.as_ref().and_then(|open| open.grid.as_ref())
    }

    /// The menu is on the screen whole; each block is where its cells say, as wide as the grid at most, with what it says as
    /// big as it is; and the foot's words are in the menu, none on another.
    fn sound(&self) {
        let bar = &self.seen.bar;
        let (Some(open), Some(at)) = (&bar.start, bar.start_at()) else { return };
        let (w, h) = bar.screen.size();
        assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= w && at.y + at.h <= h, "{at:?} on {w} x {h}");
        for (n, (one, pick)) in open.doors.iter().enumerate() {
            assert!(one.x >= 0.0 && one.x + one.w <= at.w && one.y >= -at.h && one.y + one.h <= 0.0, "{pick:?} {one:?} in {at:?}");
            // (The arrows of the shelf are over its pictures.)
            for (other, what) in open.doors[n + 1..].iter().filter(|_| !matches!(pick, Pick::Grid(Touch::Turn(_)))) {
                assert!(one.x + one.w <= other.x || other.x + other.w <= one.x || one.y + one.h <= other.y || other.y + other.h <= one.y, "{pick:?} {what:?}");
            }
        }
        let Some(grid) = &open.grid else { return };
        assert_eq!(grid.tiles.len(), grid.laid.len());
        assert!((at.w, at.h) == (open.at.w, open.at.h), "{at:?} {:?}", open.at);
        assert!(open.top + open.room.high + grid.shelf() <= at.h, "{:?}", open.at);
        for tile in &grid.tiles {
            let block = grid.laid.iter().find(|b| b.kind == tile.kind).unwrap();
            let held = grid.edit.as_ref().and_then(|e| e.hand.as_ref()).is_some_and(|h| h.kind == tile.kind && !h.corner);
            assert!((held || tile.at == grid.place(block)) && tile.at.x + tile.at.w <= open.room.wide + 0.5, "{:?}", tile.at);
            let inside = tile.inside.as_ref().unwrap();
            assert!(inside.told && inside.size == grid.inner(tile).1, "{:?}", tile.kind);
            assert_eq!(tile.marks.is_some(), grid.editing(), "{:?}", tile.kind);
        }
    }
}

/// Each button of the foot is lit under the pointer, in a menu with blocks and in one without; and says over it what it is for, but for the
/// name of the user.
#[test]
fn the_buttons_of_the_foot_are_lit() -> Result<()> {
    for (n, laid) in [Laid { blocks: Vec::new(), ..Style::Work.laid() }, Style::Work.laid()].into_iter().enumerate() {
        let mut tried = Tried::new(of(StartMenu::Pill, laid), 1.0, (1920, 1080))?;
        tried.open()?;
        let glass = tried.seen.bar.start_at().unwrap();
        let doors: Vec<_> = tried.seen.bar.start.as_ref().unwrap().doors.iter().map(|d| (d.0, d.1)).collect();
        assert!(doors.len() > 2);
        for (i, (at, pick)) in doors.into_iter().enumerate() {
            tried.seen.bar.point(Some((glass.x + at.x + at.w / 2.0, glass.y + glass.h + at.y + at.h / 2.0)))?;
            assert!(tried.seen.bar.start.as_ref().unwrap().hot == Some(pick), "{n} {i}");
            let (on, seen) = (Hit::Found(Some(pick)), &mut tried.seen);
            assert_eq!(seen.bar.tells(on), pick != Pick::Account, "{n} {i}");
            if let Some(says) = seen.bar.sign_says(on) {
                seen.bar.peek(&seen.engine, &seen.painter, Some((on, says)), &[])?;
                let tip = seen.bar.peek.as_ref().unwrap().at;
                assert!(tip.y + tip.h <= glass.y + glass.h + at.y && tip.x < glass.x + at.x + at.w && tip.x + tip.w > glass.x + at.x, "{n} {i}");
            }
            if i == 1 {
                crate::bar::seen::looked_at(&tried.seen, &format!("foot-lit-{n}"))?;
            }
        }
    }
    Ok(())
}

/// That kind of menu, with those blocks.
fn of(kind: StartMenu, laid: Laid) -> Settings {
    let columns = laid.columns;
    Settings { start_menu: kind, start_blocks: if laid.is_empty() { Menu::default() } else { Menu::of(laid, columns) }, ..Settings::default() }
}

/// Those, in the columns it comes with.
fn laid(blocks: Vec<Block>) -> Laid {
    Laid { columns: blocks::COLUMNS, blocks }
}

fn none() -> Laid {
    laid(Vec::new())
}

const BOTH: [StartMenu; 2] = [StartMenu::Tile, StartMenu::Pill];
const BIG: (i32, i32) = (1600, 1000);

#[test]
fn as_it_comes_it_has_no_blocks_and_the_pencil_brings_them() -> Result<()> {
    for kind in BOTH {
        let mut tried = Tried::new(of(kind, none()), 1.0, BIG)?;
        tried.open()?;
        assert!(tried.grid().is_none());
        let (was, parts) = (tried.seen.bar.start_at(), tried.seen.bar.home.parts.len());
        tried.click(Touch::Edit)?;
        assert!(tried.grid().is_some_and(Grid::editing));
        // Left as it was, it is as it comes again, in the same place, and nothing is written down.
        tried.click(Touch::Done)?;
        assert!(tried.grid().is_none() && tried.chosen.start_blocks.is_empty());
        assert_eq!(tried.seen.bar.start_at(), was, "{kind:?}");
        assert_eq!(tried.seen.bar.home.parts.len(), parts);
    }
    Ok(())
}

#[test]
fn every_block_says_something_at_every_edge_scale_and_size() -> Result<()> {
    let mut all = none();
    for (kind, _) in Kind::ALL {
        all = blocks::with(&all, kind).unwrap();
    }
    for (kind, position, scale, size) in [
        (StartMenu::Tile, Edge::Bottom, 1.0, BIG),
        (StartMenu::Pill, Edge::Bottom, 1.0, BIG),
        (StartMenu::Tile, Edge::Top, 1.5, (1920, 1080)),
        (StartMenu::Pill, Edge::Top, 1.25, (1366, 768)),
        (StartMenu::Tile, Edge::Left, 1.0, (1280, 720)),
        (StartMenu::Pill, Edge::Right, 1.5, (1280, 800)),
        (StartMenu::Pill, Edge::Bottom, 1.0, (800, 600)),
    ] {
        for look in [Look::Islands, Look::Base] {
            let mut tried = Tried::new(Settings { position, look, ..of(kind, all.clone()) }, scale, size)?;
            tried.open()?;
            for tile in &tried.grid().unwrap().tiles {
                assert!(tile.inside.as_ref().unwrap().long > 0.0, "{:?}", tile.kind);
            }
            tried.click(Touch::Edit)?;
            tried.click(Touch::Out(Kind::Pins))?;
            tried.click(Touch::Done)?;
        }
    }
    Ok(())
}

#[test]
fn one_is_dragged_sized_added_taken_out_and_undone() -> Result<()> {
    for kind in BOTH {
        let first = Style::Balanced.laid();
        let mut tried = Tried::new(of(kind, first.clone()), 1.0, BIG)?;
        tried.open()?;
        tried.click(Touch::Edit)?;
        let place = |tried: &Tried, kind| tried.grid().unwrap().laid.iter().find(|b| b.kind == kind).copied();
        tried.drag(Touch::Hold(Kind::Playing), (0.0, -260.0))?;
        assert_eq!(place(&tried, Kind::Playing).unwrap().y, 0);
        assert_eq!(tried.chosen.start_blocks.at(blocks::COLUMNS), tried.grid().unwrap().laid, "it is kept at once");
        tried.drag(Touch::Corner(Kind::Playing), (-120.0, 50.0))?;
        assert_eq!(place(&tried, Kind::Playing).map(|b| (b.w, b.h)), Some((6, 4)));
        tried.click(Touch::Add(Kind::Mixer))?;
        assert!(place(&tried, Kind::Mixer).is_some() && tried.seen.bar.mixing());
        tried.click(Touch::Out(Kind::Mixer))?;
        assert!(place(&tried, Kind::Mixer).is_none() && !tried.seen.bar.mixing());
        tried.click(Touch::Undo)?;
        assert!(place(&tried, Kind::Mixer).is_some(), "a step at a time");
        tried.click(Touch::Undo)?;
        // What was done is still to undo when the edition is over and begins again; and with nothing left to, there is no button.
        tried.click(Touch::Done)?;
        tried.click(Touch::Edit)?;
        for _ in 0..2 {
            tried.click(Touch::Undo)?;
        }
        assert!(tried.grid().unwrap().laid == first && tried.seen.bar.touches().iter().all(|t| t.0 != Touch::Undo));
        // A press that goes nowhere moves nothing, and the ring is around that one.
        tried.drag(Touch::Hold(Kind::Date), (1.0, 1.0))?;
        assert!(tried.grid().unwrap().laid == first && tried.grid().unwrap().edit.as_ref().unwrap().focus == Some(Kind::Date));
        // Esc leaves the edition, and the next one the menu.
        assert!(tried.key(0x1B)?.is_none() && tried.grid().is_some_and(|g| !g.editing()));
        assert_eq!(tried.key(0x1B)?, Some(Ask::Close));
    }
    Ok(())
}

#[test]
fn the_rest_is_neither_painted_nor_made_again() -> Result<()> {
    let mut tried = Tried::new(of(StartMenu::Tile, Style::Balanced.laid()), 1.0, BIG)?;
    tried.open()?;
    tried.click(Touch::Edit)?;
    let views = |tried: &Tried| tried.grid().unwrap().tiles.iter().map(|t| (t.kind, t.inside.as_ref().unwrap().view.visual().clone())).collect::<Vec<_>>();
    let was = views(&tried);
    tried.drag(Touch::Hold(Kind::Playing), (0.0, -260.0))?;
    for (kind, view) in views(&tried) {
        assert!(was.iter().any(|w| w.0 == kind && w.1 == view), "{kind:?} was made again");
    }
    tried.click(Touch::Add(Kind::Timer))?;
    assert!(was.iter().all(|w| views(&tried).contains(w)));
    Ok(())
}

#[test]
fn what_is_typed_finds_the_same_and_the_blocks_come_back() -> Result<()> {
    for kind in BOTH {
        let mut found = Vec::new();
        for blocks in [none(), Style::Leisure.laid()] {
            let mut tried = Tried::new(of(kind, blocks.clone()), 1.0, BIG)?;
            tried.open()?;
            if !blocks.is_empty() {
                tried.click(Touch::Edit)?;
            }
            let at = tried.seen.bar.start_at();
            tried.typed("ca")?;
            let open = tried.seen.bar.start.as_ref().unwrap();
            assert!(open.page.list == List::Found && open.grid.as_ref().is_none_or(|g| !g.editing()));
            found.push((open.page.places.iter().map(|p| p.key).collect::<Vec<_>>(), chosen(open, &tried.start)));
            tried.typed("\u{8}\u{8}")?;
            if !blocks.is_empty() {
                assert!(tried.seen.bar.start.as_ref().unwrap().grid().is_some());
            }
            assert!(blocks.is_empty() == (tried.seen.bar.start_at() == at), "{at:?}"); // (it was being arranged, which is higher)
        }
        assert_eq!(found[0], found[1]);
    }
    Ok(())
}

#[test]
fn the_arrows_go_from_block_to_block_and_enter_starts_what_is_chosen() -> Result<()> {
    let blocks = [(Kind::Apps, 0, 0, 5, 9), (Kind::Pins, 5, 0, 7, 5), (Kind::Playing, 5, 5, 7, 4)].map(|(kind, x, y, w, h)| Block { kind, x, y, w, h });
    let mut tried = Tried::new(of(StartMenu::Pill, laid(blocks.into())), 1.0, BIG)?;
    tried.open()?;
    tried.key(0x28)?;
    assert_eq!(tried.grid().unwrap().chosen, Some((Kind::Apps, 1)));
    tried.key(0x27)?;
    assert_eq!(tried.grid().unwrap().chosen.unwrap().0, Kind::Pins);
    assert!(matches!(tried.key(0x0D)?, Some(Ask::Start(_))));
    // While they are arranged, from one to another; Del takes it out, and the ring goes to the next.
    tried.click(Touch::Edit)?;
    let focus = |tried: &Tried| tried.grid().unwrap().edit.as_ref().unwrap().focus;
    tried.key(0x28)?;
    assert_eq!(focus(&tried), Some(Kind::Apps));
    tried.key(0x27)?;
    assert_eq!(focus(&tried), Some(Kind::Pins));
    tried.key(0x28)?;
    assert_eq!(focus(&tried), Some(Kind::Playing));
    tried.key(0x2E)?;
    assert!(focus(&tried).is_some_and(|kind| kind != Kind::Playing) && !tried.seen.bar.has_block(Kind::Playing));
    Ok(())
}

/// The arrows go along them as in any other list, and a click opens the one there, by its path alone.
#[test]
fn the_folders_and_the_last_files_are_chosen_and_opened() -> Result<()> {
    for kind in BOTH {
        let mut tried = Tried::new(of(kind, blocks::with(&blocks::with(&none(), Kind::Places).unwrap(), Kind::Files).unwrap()), 1.0, BIG)?;
        tried.open()?;
        tried.key(0x28)?;
        assert_eq!(tried.grid().unwrap().chosen, Some((Kind::Places, 1)));
        assert_eq!(tried.key(0x0D)?, Some(Ask::File(tried.start.near.of(Kind::Places)[0].path.clone())));
        let (x, y) = tried.at(Touch::Hold(Kind::Files));
        let Some(Hit::Found(Some(pick @ Pick::Grid(Touch::Thing(Kind::Files, i))))) = tried.seen.bar.beneath(x, y) else { panic!("no file there") };
        let path = tried.start.near.of(Kind::Files)[i - 1].path.clone();
        assert_eq!(tried.seen.bar.start_pick(&tried.seen.painter, &mut tried.start, pick)?, Some(Ask::File(path)));
    }
    Ok(())
}

/// Read again, those that stay go to their place without being painted; and what was chosen in another block still is.
#[test]
fn files_that_come_later_find_their_place() -> Result<()> {
    let mut tried = Tried::new(of(StartMenu::Tile, blocks::with(&blocks::with(&none(), Kind::Pins).unwrap(), Kind::Files).unwrap()), 1.0, BIG)?;
    tried.open()?;
    let tell = |tried: &mut Tried, names: &[&str]| tried.seen.bar.near_told(&tried.seen.painter, &mut tried.start, Kind::Files, names);
    let faces = |tried: &mut Tried| tried.seen.bar.start.as_mut().unwrap().grid.as_mut().unwrap().pages().filter(|p| p.0 == Kind::Files).flat_map(|p| &p.1.things).map(|t| (t.key, t.face.visual().clone())).collect::<Vec<_>>();
    let face = |tried: &mut Tried, i| faces(tried).into_iter().find(|f| f.0 == Key::Near(Kind::Files, i)).map(|f| f.1);
    tell(&mut tried, &["One.txt", "Two.txt"])?;
    tried.key(0x28)?;
    let (chosen, one) = (tried.grid().unwrap().chosen, face(&mut tried, 0));
    assert!(chosen.is_some_and(|c| c.0 == Kind::Pins) && one.is_some());
    tell(&mut tried, &["New.txt", "One.txt"])?;
    assert!(faces(&mut tried).len() == 3 && face(&mut tried, 1) == one && tried.grid().unwrap().chosen == chosen);
    tell(&mut tried, &[])?;
    assert_eq!(faces(&mut tried).iter().map(|f| f.0).collect::<Vec<_>>(), [Key::Block(Kind::Files), Key::NoFiles]);
    tried.sound();
    Ok(())
}

/// What is typed in a block's box is not searched for: it is one more thing to do, which is ticked and goes; and the same boxes
/// answer a notification.
#[test]
fn what_there_is_to_do_is_written_ticked_and_taken_out() -> Result<()> {
    for kind in BOTH {
        let mut tried = Tried::new(of(kind, blocks::with(&Style::Work.laid(), Kind::Notes).unwrap()), 1.0, BIG)?;
        let reply = lumbak_core::toast::Reply { input: "box".into(), hint: "Type".into(), go: lumbak_core::toast::Go::App("made up".into()) };
        let extra = std::sync::Arc::new(lumbak_core::toast::Extra { reply: Some(reply), ..Default::default() });
        tried.mind.held = Some(vec![lumbak_platform::notes::Note { id: 7, app: String::new(), app_name: "Trial".into(), title: "One".into(), text: String::new(), when: std::time::SystemTime::now(), extra }]);
        tried.open()?;
        let write = |tried: &mut Tried, text: &str| -> Result<bool> {
            let Tried { seen: Seen { bar, painter, .. }, mind, .. } = tried;
            assert!(bar.block_spot(Spot::Answer(home::TODO)).is_some());
            bar.answer(painter, home::TODO)?;
            bar.answer_typed(painter, text.encode_utf16())?;
            let sent = crate::send_answer(bar, painter, mind, home::TODO, true)?;
            mind.home(|home| bar.blocks_say(painter, home, &mut Icons::new())).map(|_| sent)
        };
        assert!(write(&mut tried, "  ")? != true && write(&mut tried, "water the plants")? && write(&mut tried, "call")?);
        assert!(tried.seen.bar.answering() && tried.seen.bar.start.as_ref().unwrap().field.text().is_empty());
        let ids: Vec<u32> = tried.mind.todo.things.iter().map(|t| t.id).collect();
        assert_eq!(ids.len(), 2);
        let say = |tried: &mut Tried| tried.mind.home(|home| tried.seen.bar.blocks_say(&tried.seen.painter, home, &mut Icons::new()));
        tried.mind.do_this(|todo| todo.turn(ids[0]));
        tried.mind.do_this(|todo| todo.drop(ids[1]));
        say(&mut tried)?;
        assert!(tried.seen.bar.block_spot(Spot::Did(ids[0])).is_some() && tried.seen.bar.block_spot(Spot::Undo(ids[1])).is_none());
        tried.seen.bar.answer(&tried.seen.painter, 7)?;
        assert!(tried.seen.bar.answering() && tried.seen.bar.block_spot(Spot::Send(7)).is_some());
        // Its block away, nothing is typed anywhere but in the field.
        tried.mind.held = None;
        say(&mut tried)?;
        assert!(!tried.seen.bar.answering());
    }
    Ok(())
}

/// Closed, or the pill's panel opened to see the day, nothing of the blocks is there, and nobody reads for them.
#[test]
fn closed_it_costs_nothing_and_the_day_is_as_it_was() -> Result<()> {
    let mut tried = Tried::new(of(StartMenu::Pill, Style::Leisure.laid()), 1.0, BIG)?;
    tried.open()?;
    assert!(tried.seen.bar.mixing() && tried.seen.bar.block_widgets() == [true, false, false, false] && tried.seen.bar.home.timer == 0);
    assert!(tried.seen.bar.start.as_ref().unwrap().song_timer() != 0 && tried.seen.bar.song_line().is_some());
    tried.seen.bar.open(None)?;
    tried.turn()?;
    assert!(!tried.seen.bar.mixing() && tried.seen.bar.block_widgets() == [false; 4] && tried.grid().is_none());
    tried.seen.bar.plain = true;
    tried.open()?;
    assert!(tried.grid().is_none() && !tried.seen.bar.home.parts.is_empty());
    tried.seen.bar.open(None)?;
    tried.open()?;
    assert!(tried.grid().is_some());
    Ok(())
}

/// They take the place of what there is to add, each is tried with a click, and the user's own comes back.
#[test]
fn the_templates_are_in_the_pencil_and_give_back_the_users_own() -> Result<()> {
    for kind in BOTH {
        let mut tried = Tried::new(of(kind, none()), 1.0, BIG)?;
        tried.open()?;
        tried.click(Touch::Edit)?;
        let there = |tried: &Tried, touch| tried.seen.bar.touches().iter().any(|t| t.0 == touch);
        assert!(there(&tried, Touch::Add(Kind::Used)) && !there(&tried, Touch::Style(Some(Style::Work))));
        tried.click(Touch::Templates(true))?;
        assert!(!there(&tried, Touch::Add(Kind::Used)) && !there(&tried, Touch::Mine));
        tried.click(Touch::Style(Some(Style::Essential)))?;
        tried.click(Touch::Templates(false))?;
        tried.click(Touch::Add(Kind::Timer))?;
        let own = tried.chosen.start_blocks.clone();
        tried.click(Touch::Templates(true))?;
        tried.click(Touch::Style(Some(Style::Work)))?;
        assert_eq!(tried.chosen.start_blocks.ready(), Some(Style::Work));
        crate::bar::seen::looked_at(&tried.seen, &format!("blocks-templates-{kind:?}"))?;
        tried.click(Touch::Mine)?;
        assert_eq!((&tried.chosen.start_blocks, &tried.chosen.start_own), (&own, &own));
    }
    Ok(())
}

/// The arrangements turn by their arrows, by the wheel over them and by their dots; going through them is undone in one step; and
/// the way back is over the blocks.
#[test]
fn the_arrangements_turn_and_are_undone_in_one() -> Result<()> {
    for kind in BOTH {
        let mut tried = Tried::new(of(kind, Style::Balanced.laid()), 1.0, BIG)?;
        tried.open()?;
        tried.click(Touch::Edit)?;
        tried.click(Touch::Add(Kind::Notes))?;
        let own = tried.grid().unwrap().laid.clone();
        tried.click(Touch::Templates(true))?;
        let middle = |tried: &Tried| tried.grid().and_then(|grid| grid.edit.as_ref()).map(|edit| edit.all[edit.at]).unwrap();
        assert_eq!(middle(&tried), Touch::Mine);
        tried.click(Touch::Turn(false))?;
        assert_eq!(middle(&tried), Touch::Style(Some(Style::Panorama)), "it has no end");
        let over = tried.at(Touch::Turn(true));
        for (notches, is) in [(-0.5, Touch::Style(Some(Style::Panorama))), (-0.5, Touch::Mine), (-1.0, Touch::Style(None)), (-1.0, Touch::Style(Some(Style::Balanced)))] {
            tried.seen.bar.start_wheel(&tried.seen.painter, &mut tried.start, over, notches)?;
            tried.turn()?;
            assert_eq!(middle(&tried), is);
        }
        assert_eq!(tried.grid().unwrap().laid, Style::Balanced.laid());
        tried.click(Touch::Undo)?;
        assert!(tried.grid().unwrap().laid == own && middle(&tried) == Touch::Mine);
        tried.click(Touch::Back)?;
        assert!(!tried.grid().unwrap().editing());
    }
    Ok(())
}

/// Dragged, a pin goes with the pointer and the others make room: nothing starts, and that is the order; not dragged, it starts.
#[test]
fn a_pin_is_dragged_to_another_place() -> Result<()> {
    for (kind, blocks) in BOTH.into_iter().flat_map(|kind| [none(), Style::Balanced.laid()].map(|blocks| (kind, blocks))) {
        let mut tried = Tried::new(of(kind, blocks.clone()), 1.0, BIG)?;
        tried.open()?;
        let first = if blocks.is_empty() { if kind == StartMenu::Pill { 0 } else { 1 } } else { 1 };
        let pick = |n: usize| if blocks.is_empty() { Pick::Thing(first + n) } else { Pick::Grid(Touch::Thing(Kind::Pins, first + n)) };
        let place = |tried: &mut Tried, n| tried.seen.bar.start_place(Some(pick(n))).map(|(_, at)| (at.x + at.w / 2.0, at.y + at.h / 2.0)).unwrap();
        let apps = |tried: &Tried| tried.start.buttons();
        let (was, from, mut to) = (apps(&tried), place(&mut tried, 0), place(&mut tried, 2));
        to.0 += (to.0 - place(&mut tried, 1).0) * 0.4; // (past its middle, where it would wait to be a folder)
        assert!(tried.seen.bar.take_pin(&tried.start, from.0, from.1));
        assert!(tried.seen.bar.drag_pin(&tried.seen.painter, &mut tried.start, (from.0 + 2.0, from.1))?);
        assert!(tried.seen.bar.drop_pin(&tried.seen.painter, &mut tried.start)?.is_none(), "that is a click");
        assert!(tried.seen.bar.take_pin(&tried.start, from.0, from.1));
        for n in 1..=10 {
            let at = |a: f32, b: f32| a + (b - a) * n as f32 / 10.0;
            assert!(tried.seen.bar.drag_pin(&tried.seen.painter, &mut tried.start, (at(from.0, to.0), at(from.1, to.1)))?);
            tried.turn()?;
            if n == 7 {
                crate::bar::seen::looked_at(&tried.seen, &format!("pins-{kind:?}-{}", blocks.len()))?;
            }
        }
        let is = [&was[1..3], &was[..1], &was[3..]].concat();
        assert_eq!(tried.seen.bar.drop_pin(&tried.seen.painter, &mut tried.start)?.map(|own| own.pins), Some(is.clone()), "{kind:?}");
        assert!(apps(&tried) == is && !tried.seen.bar.drag_pin(&tried.seen.painter, &mut tried.start, from)?);
    }
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): the edition as it comes, as its shelf turns, and as one of it is added.
#[test]
fn how_the_shelf_moves() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let mut tried = Tried::new(of(StartMenu::Tile, Style::Balanced.laid()), 1.0, BIG)?;
    tried.open()?;
    crate::bar::seen::looked_at(&tried.seen, "shelf-0")?;
    for (name, touch) in [("a-edit", Touch::Edit), ("b-add", Touch::Add(Kind::Used)), ("c-templates", Touch::Templates(true)), ("d-turn", Touch::Turn(true)), ("e-back", Touch::Back)] {
        tried.click(touch)?;
        let times = [40, 90, 160, 260];
        let seen = lumbak_compose::shots(&tried.seen.painter, &[&tried.seen.bar.screen], &times)?;
        seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("shelf-{name}-{ms:03}")))?;
        crate::bar::seen::looked_at(&tried.seen, &format!("shelf-{name}-end"))?;
    }
    Ok(())
}

/// It is nearly as big as it is going to be from the first moment, its corners as the options have them. (And for somebody to look at.)
#[test]
fn it_comes_nearly_at_its_size() -> Result<()> {
    for corners in [20, 6] {
        let mut tried = Tried::new(Settings { corners, ..of(StartMenu::Tile, Style::Balanced.laid()) }, 1.0, BIG)?;
        tried.open()?;
        let bar = &mut tried.seen.bar;
        let at = bar.start.as_ref().unwrap().at;
        assert_eq!(at.r, (28.0 * f32::from(corners) / 20.0_f32).round());
        assert!(bar.dock_from(at).w > at.w * 0.8 && bar.dock_from(at).y + bar.dock_from(at).h == at.y + at.h);
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            continue;
        }
        let times = [16, 50, 90, 140, 220, 400];
        let film = |tried: &Tried, what: &str| -> Result<()> {
            let seen = lumbak_compose::shots(&tried.seen.painter, &[&tried.seen.bar.screen], &times)?;
            Ok(seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("born-{corners:02}-{what}-{ms:03}")))?)
        };
        film(&tried, "a-comes")?;
        tried.seen.bar.open(None)?;
        film(&tried, "b-goes")?;
    }
    Ok(())
}

fn columns(tried: &Tried) -> i32 {
    tried.grid().unwrap().laid.columns
}

/// The menu is in the middle of the bar's edge, over the bar, and its glass is where it says.
fn in_the_middle(tried: &Tried) {
    let bar = &tried.seen.bar;
    let (at, foot) = (bar.start_at().unwrap(), bar.floor());
    let ((from, long), laid) = (bar.run(at), bar.screen.lay(at));
    // (One as long as its side of the screen is where its air lets it.)
    assert!((from + long / 2.0 - bar.screen.long() / 2.0).abs() <= bar.px(2.0) && laid.y + laid.h == foot, "{at:?} on {:?}, foot {foot}", bar.screen.size());
    assert!(!bar.start_in_pill() || bar.glass_of(Panel::Home).to() == at, "{at:?}");
}

/// In the main pill too, at any edge, scale and width, as it comes or in blocks: it opens in the middle, nothing on the bar moves
/// for it, the pill neither, with its face on it; a click on it finds it, and the menu goes back there.
#[test]
fn out_of_the_pill_it_opens_in_the_middle() -> Result<()> {
    let looks = [Look::Islands, Look::Base];
    for (look, position, scale) in looks.into_iter().flat_map(|look| Edge::ALL.into_iter().flat_map(move |edge| [1.0, 1.25, 1.5].map(|scale| (look, edge, scale)))) {
        let size = ((1920.0 * scale) as i32, (1080.0 * scale) as i32);
        for columns in [0, 8, 12, blocks::MOST] {
            let what = format!("{look:?} {position:?} {scale} {columns}");
            let mut chosen = Settings { look, position, start_place: StartPlace::Middle, ..of(StartMenu::Pill, if columns == 0 { none() } else { Style::Work.laid() }) };
            chosen.start_blocks.columns = columns.max(blocks::LEAST);
            let mut tried = Tried::new(chosen, scale, size)?;
            tried.turn()?;
            let row = tried.seen.bar.shapes();
            let pill = row[Part::Pill as usize];
            tried.open()?;
            in_the_middle(&tried);
            let bar = &tried.seen.bar;
            assert!(bar.shapes() == row && bar.pill.to() == pill && !bar.unfaced(), "{what}");
            let (x, y) = (pill.x + pill.w / 2.0, pill.y + pill.h / 2.0);
            assert!(bar.beneath(x, y) == Some(Hit::Pill) && bar.on_row((x, y)), "{what}");
            let at = bar.start_at().unwrap();
            assert!(!bar.on_row((at.x + at.w / 2.0, at.y + at.h / 2.0)), "{what}");
            tried.seen.bar.open(None)?;
            assert!(tried.seen.bar.shapes() == row && tried.seen.bar.pill.to() == pill, "{what}");
        }
    }
    Ok(())
}

/// What else opens out of the pill is by it: the day, asked for as such, and the big player, also from the menu in the middle.
#[test]
fn the_day_and_the_player_stay_by_the_pill() -> Result<()> {
    for position in Edge::ALL {
        let place = |start_place, plain| -> Result<(Shape, Shape)> {
            let mut tried = Tried::new(Settings { position, start_place, ..of(StartMenu::Pill, none()) }, 1.0, BIG)?;
            tried.seen.bar.plain = plain;
            tried.open()?;
            let (day, Tried { seen, mind, .. }) = (tried.seen.bar.start_at().unwrap(), &mut tried);
            let now = player::Now { cover: None, previous: true, next: true, shuffle: None, repeat: None, sound: None, lyrics: None };
            mind.home(|home| seen.bar.play_big(&seen.painter, home, now, &mut Icons::new()))?;
            assert!(seen.bar.playing());
            assert_eq!(seen.bar.glass_of(Panel::Home).to(), seen.bar.panel_at(Panel::Home), "{position:?} {start_place:?} {plain}");
            Ok((day, seen.bar.panel_at(Panel::Home)))
        };
        let (by_it, middle) = (place(StartPlace::Tile, false)?, place(StartPlace::Middle, false)?);
        assert_eq!(place(StartPlace::Middle, true)?, by_it, "{position:?}");
        assert!(middle.1 == by_it.1 && middle.0 != by_it.0, "{position:?}");
    }
    Ok(())
}

/// With the menu open and its place changed, it goes from one to the other.
#[test]
fn it_goes_to_the_middle_as_that_is_chosen() -> Result<()> {
    for look in [Look::Islands, Look::Base] {
        let mut tried = Tried::new(Settings { look, ..of(StartMenu::Pill, none()) }, 1.0, BIG)?;
        tried.open()?;
        let was = tried.seen.bar.start_at();
        for start_place in [StartPlace::Middle, StartPlace::Tile] {
            tried.seen.bar.set(&Settings { start_place, ..tried.seen.bar.chosen().clone() })?;
            tried.seen.bar.start_follow(&tried.seen.painter, &mut tried.start)?;
            if start_place == StartPlace::Middle { in_the_middle(&tried) } else { assert_eq!(tried.seen.bar.start_at(), was, "{look:?}") }
        }
    }
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): the menu of the pill in the middle, at each edge, as it comes and in blocks; and its
/// way there and back, out of a pill that is under it and out of one that is at the end of the bar.
#[test]
fn what_the_middle_looks_like() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    for end in [false, true] {
        let mut chosen = Settings { start_place: StartPlace::Middle, ..of(StartMenu::Pill, none()) };
        if end {
            lumbak_core::order::few(&mut chosen.order, |part| *part == Part::Pill);
        }
        let mut tried = Tried::new(chosen, 1.0, BIG)?;
        tried.seen.bar.say(&Face::Idle(pill::Greeting::Morning), &mut Icons::new(), None)?;
        tried.turn()?;
        crate::bar::seen::looked_at(&tried.seen, &format!("way-{end}-shut"))?;
        let frames = |tried: &Tried, way: &str| -> Result<()> {
            let times = [30, 60, 90, 130, 180, 260];
            let seen = lumbak_compose::shots(&tried.seen.painter, &[&tried.seen.bar.screen], &times)?;
            seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("way-{end}-{way}-{ms:03}")).map_err(Into::into))
        };
        tried.open()?;
        frames(&tried, "a-there")?;
        crate::bar::seen::looked_at(&tried.seen, &format!("way-{end}-a-there-end"))?;
        tried.seen.bar.open(None)?;
        frames(&tried, "b-back")?;
        crate::bar::seen::looked_at(&tried.seen, &format!("way-{end}-c-back"))?;
    }
    for (look, (position, scale)) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.into_iter().zip([1.0, 1.25, 1.5, 1.0]).map(move |at| (look, at))) {
        for (name, columns) in [("comes", 0), ("blocks", 12), ("wide", 20)] {
            let mut chosen = Settings { look, position, start_place: StartPlace::Middle, ..of(StartMenu::Pill, if columns == 0 { none() } else { Style::Work.laid() }) };
            chosen.start_blocks.columns = columns.max(blocks::LEAST);
            let mut tried = Tried::new(chosen, scale, ((1920.0 * scale) as i32, (1080.0 * scale) as i32))?;
            tried.open()?;
            crate::bar::seen::looked_at(&tried.seen, &format!("middle-{look:?}-{position:?}-{name}"))?;
        }
    }
    Ok(())
}

/// Wherever the menu is: the side stays under the pointer, the blocks are as big as they were, and it ends on whole columns.
#[test]
fn a_side_in_the_hand_makes_it_wider_by_whole_columns() -> Result<()> {
    for (kind, position, look, place) in [
        (StartMenu::Tile, Edge::Bottom, Look::Islands, StartPlace::Middle),
        (StartMenu::Tile, Edge::Bottom, Look::Base, StartPlace::Tile),
        (StartMenu::Tile, Edge::Left, Look::Islands, StartPlace::Tile),
        (StartMenu::Tile, Edge::Right, Look::Islands, StartPlace::Tile),
        (StartMenu::Pill, Edge::Bottom, Look::Islands, StartPlace::Tile),
        (StartMenu::Pill, Edge::Top, Look::Base, StartPlace::Tile),
        (StartMenu::Pill, Edge::Left, Look::Islands, StartPlace::Tile),
        (StartMenu::Pill, Edge::Bottom, Look::Islands, StartPlace::Middle),
        (StartMenu::Pill, Edge::Top, Look::Islands, StartPlace::Middle),
        (StartMenu::Pill, Edge::Bottom, Look::Base, StartPlace::Middle),
        (StartMenu::Pill, Edge::Right, Look::Islands, StartPlace::Middle),
    ] {
        let mut tried = Tried::new(Settings { position, look, start_place: place, ..of(kind, Style::Work.laid()) }, 1.0, (2200, 1100))?;
        tried.open()?;
        tried.click(Touch::Edit)?;
        let sides: Vec<bool> = tried.seen.bar.touches().iter().filter_map(|t| if let Touch::Side(right) = t.0 { Some(right) } else { None }).collect();
        assert!(!sides.is_empty(), "{kind:?} {position:?}");
        if position.stands() {
            assert_eq!(sides, [position == Edge::Left], "{kind:?} {position:?}");
        } else if place == StartPlace::Middle {
            assert_eq!(sides.len(), 2, "{kind:?} {position:?}: both open");
        }
        for right in sides {
            let was = tried.grid().unwrap().laid.clone();
            let out = if right { 1.0 } else { -1.0 };
            let (x, y) = tried.at(Touch::Side(right));
            assert!(tried.seen.bar.beneath(x, y) == Some(Hit::Found(Some(Pick::Grid(Touch::Side(right))))));
            tried.seen.bar.point(Some((x, y)))?;
            assert!(tried.grid().unwrap().edit.as_ref().unwrap().grips[usize::from(right)].hot);
            assert!(tried.seen.bar.grab(x, y)?.is_some());
            let side = |tried: &Tried| tried.seen.bar.start_at().map(|at| if right { at.x + at.w } else { at.x }).unwrap();
            let from = side(&tried);
            for by in (0..=200).step_by(10).map(|by| by as f32) {
                assert!(tried.seen.bar.drag(x + out * by, y)?.is_some());
                tried.turn()?;
                assert!((side(&tried) - from - out * by).abs() <= 2.0, "{kind:?} {position:?} {right}: {} for {by}", side(&tried) - from);
                if place == StartPlace::Middle {
                    in_the_middle(&tried);
                }
            }
            assert!(tried.seen.bar.drop_slider()?);
            tried.turn()?;
            let grid = tried.grid().unwrap();
            assert!(columns(&tried) >= was.columns + 3 && tried.chosen.start_blocks.columns == columns(&tried), "{kind:?} {position:?}: {}", columns(&tried));
            let open = tried.seen.bar.start.as_ref().unwrap();
            assert_eq!(open.at.w, grid.cells.0 * columns(&tried) as f32 - APART + 2.0 * open.edge);
            assert!(grid.laid.iter().all(|b| was.iter().any(|w| w.kind == b.kind && w.h == b.h && w.w <= b.w)));
            // Back in, all of it is where it was.
            while columns(&tried) > was.columns {
                tried.drag(Touch::Side(right), (-out * 24.0, 0.0))?;
            }
            assert_eq!(tried.grid().unwrap().laid, was);
        }
    }
    Ok(())
}

#[test]
fn what_each_width_had_comes_back_and_undo_knows_of_widths() -> Result<()> {
    for kind in BOTH {
        let mut tried = Tried::new(of(kind, Style::Work.laid()), 1.0, (2200, 1100))?;
        tried.open()?;
        tried.click(Touch::Edit)?;
        let by = |tried: &mut Tried, by| {
            tried.seen.bar.widen_by(&tried.seen.painter, &mut tried.start, by)?;
            tried.turn()
        };
        by(&mut tried, 6)?;
        assert_eq!(columns(&tried), 18);
        tried.click(Touch::Add(Kind::Playing))?;
        tried.drag(Touch::Hold(Kind::Playing), (600.0, -500.0))?;
        let wide = tried.grid().unwrap().laid.clone();
        by(&mut tried, -99)?;
        assert_eq!((columns(&tried), tried.grid().unwrap().laid.len()), (blocks::LEAST, wide.len()));
        by(&mut tried, 11)?;
        assert_eq!(tried.grid().unwrap().laid, wide);
        for (left, blocks) in [(blocks::LEAST, 7), (18, 7), (18, 7), (18, 6), (12, 6)] {
            tried.click(Touch::Undo)?;
            assert_eq!((columns(&tried), tried.grid().unwrap().laid.len()), (left, blocks), "{kind:?}");
        }
        assert_eq!(tried.grid().unwrap().laid, Style::Work.laid());
        // A ready-made one is as wide as it was made for, and wider is still that one; and so is as it comes.
        tried.click(Touch::Templates(true))?;
        tried.click(Touch::Style(Some(Style::Panorama)))?;
        assert_eq!((columns(&tried), tried.chosen.start_blocks.ready()), (23, Some(Style::Panorama)));
        tried.click(Touch::Style(Some(Style::Compact)))?;
        assert_eq!(columns(&tried), 8);
        tried.click(Touch::Style(Some(Style::Leisure)))?;
        by(&mut tried, 4)?;
        assert_eq!((columns(&tried), tried.chosen.start_blocks.ready()), (16, Some(Style::Leisure)));
        tried.click(Touch::Style(None))?;
        assert!(columns(&tried) == 12 && tried.chosen.start_blocks.is_empty());
    }
    Ok(())
}

/// On a monitor with no room for it, it is as wide as fits; and what is kept is as it was.
#[test]
fn a_smaller_monitor_shows_what_fits_and_changes_nothing() -> Result<()> {
    for kind in BOTH {
        let mut chosen = of(kind, Style::Work.laid());
        chosen.start_blocks.columns = 30;
        let mut tried = Tried::new(chosen.clone(), 1.25, (1366, 768))?;
        tried.open()?;
        assert!((12..30).contains(&columns(&tried)));
        tried.click(Touch::Edit)?;
        // (Nor a press on its side that goes nowhere.)
        if let Some((touch, _)) = tried.seen.bar.touches().into_iter().find(|t| matches!(t.0, Touch::Side(_))) {
            tried.drag(touch, (0.0, 0.0))?;
        }
        tried.click(Touch::Done)?;
        assert_eq!(tried.chosen.start_blocks, chosen.start_blocks);
    }
    Ok(())
}

/// Nothing is painted for a side that is dragged but what has other columns to say it in.
#[test]
fn as_it_gets_wider_only_the_lists_that_grow_are_made_again() -> Result<()> {
    let mut tried = Tried::new(of(StartMenu::Tile, Style::Balanced.laid()), 1.0, (2200, 1100))?;
    tried.open()?;
    tried.click(Touch::Edit)?;
    let views = |tried: &Tried| tried.grid().unwrap().tiles.iter().map(|t| (t.kind, t.inside.as_ref().unwrap().view.visual().clone())).collect::<Vec<_>>();
    let cells = |tried: &Tried| tried.grid().unwrap().edit.as_ref().unwrap().cells.iter().map(|c| (c.0, c.1.surface.visual().clone())).collect::<Vec<_>>();
    let was = (views(&tried), cells(&tried));
    tried.drag(Touch::Side(true), (200.0, 0.0))?;
    assert!(columns(&tried) > 12 && views(&tried) == was.0);
    let now = cells(&tried);
    assert!(now.len() >= was.1.len() && was.1.iter().all(|cell| now.contains(cell)), "and a wider row has more of them");
    Ok(())
}

/// With nothing left to add the shelf says so, as high as it was, and the arrangements are there still; the hint is apart, by the
/// foot's words.
#[test]
fn the_shelf_says_when_it_is_empty() -> Result<()> {
    for kind in BOTH {
        let mut tried = Tried::new(of(kind, Style::Work.laid()), 1.0, (1920, 1400))?;
        tried.open()?;
        tried.click(Touch::Edit)?;
        let edit = |tried: &Tried, of: &dyn Fn(&Edit) -> f32| of(tried.grid().unwrap().edit.as_ref().unwrap());
        let high = edit(&tried, &|e| e.shelf);
        assert!(high > 0.0 && edit(&tried, &|e| e.cells.len() as f32) > 0.0);
        assert_eq!(edit(&tried, &|e| e.hint.as_ref().map_or(0.0, |h| h.0.len() as f32)), 1.0);
        for (kind, _) in Kind::ALL {
            if !tried.seen.bar.has_block(kind) {
                tried.click(Touch::Add(kind))?;
            }
        }
        assert_eq!((edit(&tried, &|e| e.shelf), edit(&tried, &|e| e.cells.len() as f32)), (high, 0.0));
        assert!(edit(&tried, &|e| e.none.iter().len() as f32) == 1.0 && tried.seen.bar.touches().iter().any(|t| t.0 == Touch::Templates(true)));
        tried.seen.bar.widen_by(&tried.seen.painter, &mut tried.start, -99)?;
        tried.turn()?;
        // The hint never reaches the foot's words.
        let open = tried.seen.bar.start.as_ref().unwrap();
        let hint = open.grid.as_ref().unwrap().edit.as_ref().unwrap().hint.as_ref();
        assert!(hint.is_none_or(|(_, piece)| piece.goes_across() + (piece.surface.size().0 as f32) < open.foot.as_ref().unwrap().goes_across()));
    }
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): arranged at three widths, at three scales, in the two looks of lumbak's own.
#[test]
fn what_the_widths_look_like() -> Result<()> {
    for (scale, look, kind) in [(1.0, Look::Islands, StartMenu::Tile), (1.0, Look::Base, StartMenu::Tile), (1.0, Look::Islands, StartMenu::Pill), (1.25, Look::Islands, StartMenu::Tile), (1.25, Look::Base, StartMenu::Pill), (1.5, Look::Islands, StartMenu::Pill), (1.5, Look::Base, StartMenu::Tile)] {
        let size = ((1920.0 * scale) as i32, (1080.0 * scale) as i32);
        for columns in [8, 12, 18] {
            let mut chosen = Settings { look, start_place: StartPlace::Middle, ..of(kind, Style::Work.laid()) };
            chosen.start_blocks.columns = columns;
            let mut tried = Tried::new(chosen, scale, size)?;
            tried.open()?;
            tried.click(Touch::Edit)?;
            tried.seen.bar.point(Some(tried.at(Touch::Side(true))))?;
            // (In percent: a dot would begin the picture's kind.)
            let name = format!("wide-{kind:?}-{look:?}-{}-{columns}", scale * 100.0);
            crate::bar::seen::looked_at(&tried.seen, &name)?;
            if scale == 1.0 {
                tried.click(Touch::Templates(true))?;
                crate::bar::seen::looked_at(&tried.seen, &format!("{name}-templates"))?;
                tried.typed("c")?;
                crate::bar::seen::looked_at(&tried.seen, &format!("{name}-found"))?;
            }
        }
    }
    Ok(())
}

/// The block of what is playing goes from one source to another as the panel's card does, in a wide block and in a narrow one.
#[test]
fn what_plays_goes_across_its_block() -> Result<()> {
    use crate::bar::{Among, sources::tests};
    for (scale, wide) in [(1.0, 7), (1.5, 7), (1.0, 4)] {
        let mut tried = Tried::new(of(StartMenu::Tile, laid(vec![Block { kind: Kind::Playing, x: 0, y: 0, w: wide, h: 3 }, Block { kind: Kind::Pins, x: 0, y: 3, w: 12, h: 4 }])), scale, if scale > 1.0 { (2200, 1500) } else { BIG })?;
        let songs = tests::all();
        tried.mind.sources.among = Among { ids: vec![1, 2, 3, 4], at: 0, sides: [None, Some(songs[1].clone())] };
        tried.open()?;
        for (at, song) in songs.iter().enumerate() {
            let side = |n: Option<usize>| n.and_then(|n| songs.get(n)).cloned();
            tried.mind.sources.among = Among { ids: vec![1, 2, 3, 4], at, sides: [side(at.checked_sub(1)), side(Some(at + 1))] };
            (tried.mind.state.media, tried.mind.cover, tried.mind.played) = (Some(song.track.clone()), song.cover.clone(), song.played);
            tried.mind.home(|home| tried.seen.bar.blocks_say(&tried.seen.painter, home, &mut tried.seen.icons))?;
            assert!(tried.seen.bar.songs().parts.iter().any(|p| p.key == home::Key::Song(song.track.title.clone(), song.track.artist.clone())));
            std::thread::sleep(std::time::Duration::from_millis(500));
            crate::bar::seen::looked_at(&tried.seen, &format!("block-{}-{wide}-{at}", scale * 100.0))?;
            let dot = tried.seen.bar.block_spot(Spot::Source(at)).expect("its dot");
            assert!(tried.seen.bar.hit(dot.x + dot.w / 2.0, dot.y + dot.h / 2.0) == Some(Hit::Home(Spot::Source(at))));
            assert!(tried.seen.bar.has_card() && tried.seen.bar.on_card((dot.x + dot.w / 2.0, dot.y + dot.h / 2.0)));
        }
        tried.seen.bar.card_hold(0.45)?;
        crate::bar::seen::looked_at(&tried.seen, &format!("block-{}-{wide}-halfway", scale * 100.0))?;
    }
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`), and that each opens.
#[test]
fn what_they_look_like() -> Result<()> {
    let all = std::env::var_os("LUMBAK_SHOTS").is_some();
    for (look, (kind, name)) in BOTH.into_iter().zip(["tile", "pill"]).enumerate() {
        // (With nobody to look, each in one of the two.)
        for style in Style::ALL.into_iter().enumerate().filter(|(n, _)| all || n % 2 == look).map(|(_, style)| style) {
            let mut tried = Tried::new(Settings { start_blocks: style.menu(), ..of(kind, style.laid()) }, 1.0, (2200, 1100))?;
            tried.open()?;
            crate::bar::seen::looked_at(&tried.seen, &format!("blocks-{name}-{style:?}"))?;
            if style == Style::Leisure {
                tried.click(Touch::Edit)?;
                crate::bar::seen::looked_at(&tried.seen, &format!("blocks-{name}-edit"))?;
            }
        }
    }
    // What the day has, with a timer that runs, things to do, a cover and peripherals.
    for kind in BOTH {
        let mut tried = Tried::new(of(kind, blocks::moved(&blocks::with(&blocks::without(&Style::Work.laid(), Kind::Pins).unwrap(), Kind::Playing).unwrap(), Kind::Playing, (0, 2)).unwrap()), 1.0, BIG)?;
        let cover = Icon { w: 8, h: 8, bgra: [30, 90, 220, 255].repeat(64) };
        tried.mind.cover = Some(Arc::new(cover));
        tried.mind.state.timer = Some(lumbak_core::timer::Timer::start(lumbak_core::timer::Kind::Focus, std::time::Duration::from_secs(1500), Instant::now() - std::time::Duration::from_secs(500)));
        ["Buy bread", "Mend the bike", "Answer Ana"].into_iter().for_each(|text| _ = tried.mind.todo.add(text));
        tried.mind.todo.things[0].done = true;
        tried.open()?;
        use lumbak_core::devices::Kind as Of;
        let found = [("Controller", Of::Gamepad, Some(54)), ("Headphones", Of::Audio, Some(12)), ("Mouse", Of::Mouse, Some(90)), ("Keyboard", Of::Keyboard, None)].map(|(name, kind, battery)| lumbak_core::devices::Device { name: name.into(), kind, battery, charging: battery == Some(90), approx: false });
        tried.seen.bar.devices(&tried.seen.painter, &found)?;
        crate::bar::seen::looked_at(&tried.seen, &format!("blocks-day-{kind:?}"))?;
    }
    let mut tried = Tried::new(of(StartMenu::Tile, laid(vec![Block { kind: Kind::Ai, x: 0, y: 0, w: 6, h: 6 }, Block { kind: Kind::Devices, x: 6, y: 0, w: 6, h: 6 }, Block { kind: Kind::Used, x: 0, y: 6, w: 12, h: 3 }])), 1.0, BIG)?;
    tried.open()?;
    crate::bar::seen::looked_at(&tried.seen, "blocks-rest")?;
    drop(tried);
    // The folders and the last files, in blocks as they come and in the least they can be; and with no files.
    for kind in BOTH {
        for (name, blocks) in [("near", vec![(Kind::Places, 0, 0, 7, 5), (Kind::Files, 7, 0, 5, 6)]), ("near-least", vec![(Kind::Files, 0, 0, 4, 4), (Kind::Places, 4, 0, 3, 8), (Kind::Pins, 7, 0, 5, 4)])] {
            let mut tried = Tried::new(of(kind, laid(blocks.into_iter().map(|(kind, x, y, w, h)| Block { kind, x, y, w, h }).collect())), 1.0, BIG)?;
            tried.open()?;
            // (Their icons are those of their kinds, which are read as they are for the user.)
            std::thread::sleep(std::time::Duration::from_millis(700));
            tried.seen.bar.start_icons(&tried.seen.painter, &mut tried.start)?;
            let (x, y) = tried.at(Touch::Hold(Kind::Files));
            tried.seen.bar.point(Some((x, y)))?;
            crate::bar::seen::looked_at(&tried.seen, &format!("blocks-{name}-{kind:?}"))?;
            if name == "near" {
                tried.seen.bar.near_told(&tried.seen.painter, &mut tried.start, Kind::Files, &[])?;
                crate::bar::seen::looked_at(&tried.seen, &format!("blocks-near-none-{kind:?}"))?;
            }
        }
    }
    Ok(())
}
