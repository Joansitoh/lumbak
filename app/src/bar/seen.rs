//! For tests: a bar on a monitor that isn't there, as a picture. With `LUMBAK_SHOTS` naming a folder they are kept there, for
//! somebody to look at.
use super::*;
use lumbak_compose::{Shot, shaded, shot};
use lumbak_core::settings::{Look, Settings};
use lumbak_platform::wins::Win;

const fn rgb(v: u32) -> Color {
    Color { A: 255, R: (v >> 16) as u8, G: (v >> 8) as u8, B: v as u8 }
}

/// A bar of that look on a main monitor that isn't there, over a made-up desktop, with four made-up apps: a pin, one
/// with a window, the one in front, and one with three; and a tray.
pub struct Seen {
    pub bar: Bar,
    pub painter: Painter,
    pub icons: Icons,
    pub engine: Engine,
    _wall: Surface,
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
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let mut screen = Screen::unseen(&engine, size.0, size.1, scale)?;
        screen.rect = RECT { left: 0, top: 0, right: size.0, bottom: size.1 };
        screen.edge = chosen.edge();
        let wall = Surface::new(&painter, size.0 as u32, size.1 as u32)?;
        wall.paint(|dc| {
            let all = Shape { x: 0.0, y: 0.0, w: size.0 as f32, h: size.1 as f32, r: 0.0 };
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
            for (side, dressed) in [44.0, 32.0, 24.0, 22.0, 16.0].into_iter().flat_map(|v| [(v, true), (v, false)]) {
                let side = (side * scale).round() as u32;
                icons.have.insert((Self::app(n), side, dressed), Some(icon(side, rgb)));
            }
        }
        let mut seen = Seen { bar, painter, icons, engine, _wall: wall };
        let sign = |key: &str, rgb| Sign { key: key.into(), icon: Arc::new(icon((16.0 * scale).round() as u32, rgb)) };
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
