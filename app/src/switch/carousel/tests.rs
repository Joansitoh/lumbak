use super::*;
use lumbak_compose::{Screen, Sound, shot};
use lumbak_core::settings::Look;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP};
use windows::core::w;

const SHAPES: [(i32, i32); 6] = [(1600, 1000), (1400, 900), (500, 1000), (1300, 860), (2400, 700), (300, 220)];
/// (In the tests' own px: a monitor that isn't there.)
const MONITOR: (i32, i32) = (1920, 1080);

/// A switcher over made-up windows, which are never shown: Windows has no picture of them.
struct Table {
    engine: Engine,
    painter: Painter,
    bars: Vec<Bar>,
    icons: Icons,
    switcher: Switcher,
    chosen: Settings,
    windows: Vec<Win>,
}

impl Table {
    /// Its timer rings until there is nothing for it to do.
    fn rest(&mut self) -> Result<()> {
        while let Some(ms) = self.carousel().wants() {
            std::thread::sleep(Duration::from_millis(ms.into()));
            self.tick()?;
        }
        Ok(())
    }

    fn new(many: usize, chosen: Settings) -> Result<Table> {
        Self::at_scale(many, chosen, MONITOR, 1.0)
    }

    fn at_scale(many: usize, chosen: Settings, (w, h): (i32, i32), scale: f32) -> Result<Table> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let chosen = Settings { alt_tab: AltTab::Carousel, ..chosen };
        let mut screen = Screen::unseen(&engine, w, h, scale)?;
        screen.edge = chosen.edge();
        let bars = vec![Bar::new(&engine, &painter, &Sound::new(&painter)?, screen, 10.0, &chosen)?];
        let made = |n: usize| unsafe {
            let (w, h) = SHAPES[n % SHAPES.len()];
            CreateWindowExW(WINDOW_EX_STYLE::default(), w!("STATIC"), None, WS_POPUP, -30_000, -30_000, w, h, None, None, None, None)
        };
        let windows = (0..many).map(|n| Ok(Win { hwnd: made(n)?.0 as isize, title: format!("Window {n}"), app: format!(r"C:\Made up\{}.exe", ["Quill", "Ledger", "Atlas"][n % 3]), minimized: false })).collect::<Result<_>>()?;
        Ok(Table { engine, painter, bars, icons: Icons::new(), switcher: Switcher::new(true, false), chosen, windows })
    }

    fn with(&mut self, act: impl FnOnce(&mut Switcher, &mut Room) -> Result<()>) -> Result<()> {
        act(&mut self.switcher, &mut Room { engine: &self.engine, painter: &self.painter, bars: &mut self.bars, icons: &mut self.icons })
    }

    fn ask(&mut self, ask: Ask) -> Result<()> {
        let (chosen, windows) = (self.chosen.clone(), self.windows.clone());
        self.with(|switcher, room| switcher.ask(ask, &chosen, || windows, room))
    }

    /// Its timer rings.
    fn tick(&mut self) -> Result<()> {
        self.with(|switcher, room| switcher.tick(room))
    }

    fn open(&mut self) -> Result<()> {
        self.ask(Ask::Next)?;
        self.tick()?;
        assert_eq!(self.carousel().pages.len(), 1, "the front one alone");
        self.rest()
    }

    fn click(&mut self, (x, y): (f32, f32)) -> Result<()> {
        let on = self.bars[0].screen.input();
        self.with(|switcher, room| {
            switcher.point(&Event::Press(on, x, y), room)?;
            switcher.point(&Event::Click(on, x, y), room).map(|_| ())
        })
    }

    fn carousel(&mut self) -> &mut Carousel {
        self.switcher.carousel().expect("it shows")
    }

    fn at(&self) -> usize {
        self.switcher.open.as_ref().expect("open").list.at()
    }

    /// The windows near the one chosen have a page each, at their number, and no other window is seen; the chosen one alone has
    /// its X. All that is left once everything stands still.
    fn holds(&mut self, what: &str) {
        let list: Vec<isize> = self.switcher.open.as_ref().expect("open").list.cards().map(|c| c.window).collect();
        let at = self.at();
        let all = self.carousel();
        assert_eq!(all.deck.at(), at as f32, "{what}");
        for (n, window) in list.iter().enumerate().filter(|(n, _)| n.abs_diff(at) <= NEAR) {
            let page = all.pages.iter().find(|p| p.window == *window).unwrap_or_else(|| panic!("{what}: {n} is missing"));
            assert_eq!((page.leaf.at(), page.front), (n as f32, n == at), "{what}: {n}");
        }
        for page in &all.pages {
            assert_eq!(list.get(page.leaf.at() as usize), Some(&page.window), "{what}: one that isn't in the list");
        }
    }

    fn shot(&self, name: &str) -> Result<()> {
        shot(&self.bars[0].screen, 700)?.keep(name).expect("written");
        Ok(())
    }
}

impl Drop for Table {
    fn drop(&mut self) {
        self.windows.iter().for_each(|w| unsafe { _ = DestroyWindow(HWND(w.hwnd as _)) });
    }
}

#[test]
fn with_forty_windows_only_those_near_are_there() -> Result<()> {
    let mut table = Table::new(40, Settings::default())?;
    table.open()?;
    // (No made-up window is in front: it opens on the first.)
    assert_eq!((table.at(), table.carousel().pages.len()), (0, NEAR + 1));
    for n in 1..60 {
        table.ask(Ask::Next)?; // (Tab held down: the timer never rings)
        assert_eq!(table.at(), n % 40);
        table.holds("on and on");
        assert!(table.carousel().pages.len() <= 2 * LOST + 1, "{n}: {}", table.carousel().pages.len());
    }
    table.ask(Ask::Back)?;
    table.holds("back");
    table.rest()?;
    std::thread::sleep(Duration::from_millis(900));
    table.tick()?;
    assert!(table.carousel().pages.len() <= 2 * NEAR + 3);
    table.holds("at rest");
    Ok(())
}

/// Tab again before all of them have come: the one gone to and those beside it are there, and the rest still come.
#[test]
fn tab_does_not_wait_for_it_to_open() -> Result<()> {
    let mut table = Table::new(9, Settings::default())?;
    table.ask(Ask::Next)?;
    table.tick()?;
    for _ in 0..4 {
        table.ask(Ask::Next)?;
    }
    let at = table.at() as f32;
    assert!([-1.0, 0.0, 1.0].iter().all(|n| table.carousel().pages.iter().any(|p| p.leaf.at() == at + n)));
    table.rest()?;
    table.holds("once open");
    Ok(())
}

#[test]
fn it_goes_round_the_ends() -> Result<()> {
    for many in [1, 2, 3, 9, 30] {
        let mut table = Table::new(many, Settings::default())?;
        table.open()?;
        for _ in 0..many + 1 {
            table.ask(Ask::Back)?;
            table.holds(&format!("{many}, backwards"));
        }
        assert_eq!(table.carousel().foot.is_some(), many > 1);
        table.ask(Ask::Pick)?;
        assert!(table.switcher.open.is_none());
    }
    Ok(())
}

#[test]
fn what_is_typed_leaves_those_it_finds() -> Result<()> {
    let mut table = Table::new(30, Settings::default())?;
    table.open()?;
    for (letter, left) in [('2', 12), ('7', 1), ('x', 0)] {
        table.ask(Ask::Type(letter))?;
        table.holds(&format!("with a {letter}"));
        let all = table.carousel();
        assert_eq!((all.sizes.len(), all.foot.is_some(), all.field.is_some()), (left, left > 1, true));
    }
    // (With none there are none, and going on is nothing.)
    table.ask(Ask::Next)?;
    for _ in 0..3 {
        table.ask(Ask::Erase)?;
    }
    table.holds("all of them again");
    assert!(table.carousel().field.is_none() && table.carousel().sizes.len() == 30);
    Ok(())
}

#[test]
fn a_window_that_closes_has_the_next_in_its_place() -> Result<()> {
    let mut table = Table::new(5, Settings::default())?;
    table.open()?;
    for left in (1..5).rev() {
        let closed = table.switcher.open.as_ref().and_then(|o| o.list.chosen()).expect("one").window;
        table.windows.retain(|w| w.hwnd != closed || unsafe { DestroyWindow(HWND(closed as _)) }.is_err());
        let there: Vec<Button> = table.windows.iter().map(|w| Button { app: w.app.clone(), windows: vec![w.clone()], recent: w.hwnd }).collect();
        table.with(|switcher, room| switcher.heard(&there, room))?;
        table.holds(&format!("{left} left"));
        assert_eq!(table.carousel().sizes.len(), left);
    }
    Ok(())
}

/// On the front one's X nothing is gone to; on another window that one is, and beside all of them it goes.
#[test]
fn a_click_goes_to_the_window_under_it() -> Result<()> {
    let mut table = Table::new(5, Settings::default())?;
    table.open()?;
    table.ask(Ask::Next)?;
    let ((x, y), (w, h)) = (table.carousel().middle, table.carousel().sizes[1]);
    table.click((x + w / 2.0 - 16.0, y - h / 2.0 + 16.0))?;
    assert!(table.switcher.open.is_some(), "on its X");
    let on = table.bars[0].screen.input();
    for at in [(x + w / 2.0 + 20.0, y), (x + w / 2.0 + 21.0, y)] {
        table.with(|switcher, room| switcher.point(&Event::Move(on, at.0, at.1), room).map(|_| ()))?;
    }
    assert_eq!(table.at(), 1, "the pointer over another moves nothing");
    table.click((x + w / 2.0 + 20.0, y))?;
    assert!(table.switcher.open.is_none(), "on the next");
    table.open()?;
    table.click((8.0, 8.0))?;
    assert!(table.switcher.open.is_none(), "beside them");
    Ok(())
}

/// In every look, at every edge and from the bar: nothing is out of the monitor.
#[test]
fn it_fits_wherever_the_bar_is() -> Result<()> {
    for look in [Look::Islands, Look::Base, Look::Windows10] {
        for position in [lumbak_core::edge::Edge::Bottom, lumbak_core::edge::Edge::Top, lumbak_core::edge::Edge::Left, lumbak_core::edge::Edge::Right] {
            for (docked, monitor, scale) in [(false, MONITOR, 1.0), (true, MONITOR, 1.0), (true, (2560, 1440), 2.0), (true, (1080, 1920), 1.0)] {
                let mut table = Table::at_scale(20, Settings { look, position, alt_tab_docked: docked, alt_tab_size: lumbak_core::settings::AltTabSize::Large, ..Settings::default() }, monitor, scale)?;
                table.open()?;
                let all = table.carousel();
                let (at, foot, keys) = (all.pill.to(), all.foot.as_ref().expect("some").glass.to(), all.keys.as_ref().expect("on").to());
                let what = format!("{look:?} {position:?} {docked} {scale}");
                assert!(at.y >= all.middle.1 + all.sizes.iter().map(|s| s.1).fold(0.0, f32::max) / 2.0 && foot.y >= at.y + at.h && keys.y >= foot.y + foot.h, "{what}: one over another: {at:?} {foot:?} {keys:?}");
                assert!(keys.x >= 0.0 && keys.x + keys.w <= monitor.0 as f32 && keys.y + keys.h <= monitor.1 as f32, "{what}: {keys:?}");
                table.ask(Ask::Cancel)?;
            }
        }
    }
    Ok(())
}

/// Nothing is said of these: they are for somebody to look at, with a folder in `LUMBAK_SHOTS`.
#[test]
fn it_can_be_looked_at() -> Result<()> {
    let mut table = Table::new(7, Settings::default())?;
    table.open()?;
    table.ask(Ask::Next)?;
    table.rest()?;
    table.shot("carousel")?;
    table.ask(Ask::Next)?;
    table.ask(Ask::Next)?;
    table.rest()?;
    table.shot("carousel-wide")?;
    table.ask(Ask::Type('w'))?;
    table.rest()?;
    table.shot("carousel-typed")?;
    drop(table);
    let mut table = Table::new(24, Settings { alt_tab_docked: true, alt_tab_behind: AltTabBehind::Dim, ..Settings::default() })?;
    table.open()?;
    for _ in 0..8 {
        table.ask(Ask::Next)?;
    }
    table.rest()?;
    table.shot("carousel-many")?;
    table.ask(Ask::Type('z'))?;
    table.shot("carousel-none")
}
