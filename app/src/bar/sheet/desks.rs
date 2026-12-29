//! The small screens in the settings: what is on one is painted once, and behind it lights of its look's colours wander ([`Drift`]).
use super::*;
use lumbak_compose::Drift;

/// One laid out: where it is, what is on it from its own corner, its colours and how much of it is seen.
#[derive(PartialEq)]
pub(super) struct Laid {
    pub at: Shape,
    pub fills: Vec<(Shape, Color)>,
    pub tints: Tints,
    pub seen: f32,
}

/// The ground, and the lights that wander over it.
pub(super) type Tints = (Color, [Color; 3]);

pub(super) struct Desk {
    laid: Laid,
    desk: Drift,
    on: Surface,
}

const fn rgb(a: u8, c: u32) -> Color {
    Color { A: a, R: (c >> 16) as u8, G: (c >> 8) as u8, B: c as u8 }
}

/// The desk of that look, and its lights.
pub(super) fn of_look(look: settings::Look) -> Tints {
    use settings::Look::*;
    match look {
        Islands => (rgb(255, 0x231B4D), [rgb(230, 0x8B5CF6), rgb(210, 0xE0529C), rgb(200, 0x22B8D8)]),
        Base | Windows11 => (rgb(255, 0x0E2F45), [rgb(220, 0x14B8A6), rgb(220, 0x3B82F6), rgb(170, 0x6EE7B7)]),
        Windows10 => (rgb(255, 0x061B3C), [rgb(230, 0x0078D7), rgb(200, 0x4CC2FF), rgb(210, 0x1B3FA0)]),
        Windows81 => (rgb(255, 0x3A1766), [rgb(230, 0xB4317F), rgb(220, 0x00A3A3), rgb(210, 0xE8792B)]),
        Windows7 => (rgb(255, 0x155A9C), [rgb(230, 0x6FC7F2), rgb(190, 0x7CC850), rgb(170, 0xF5D26B)]),
        WindowsVista => (rgb(255, 0x07303A), [rgb(220, 0x2FA36B), rgb(180, 0xB5DB7A), rgb(210, 0x1C7FA8)]),
    }
}

/// Of what is no look's: the accent, dark, with a soft light of it.
pub(super) fn of_accent() -> Tints {
    let now = accent::now();
    let light = |a| Color { A: a, ..now };
    let dark = |c: u8| 14 + c / 6;
    (Color { A: 255, R: dark(now.R), G: dark(now.G), B: dark(now.B) }, [light(120), light(70), light(90)])
}

impl Plan<'_> {
    /// A small screen at `at` with what `draw` puts on it, in those colours.
    pub(super) fn desk(&mut self, tints: Tints, seen: f32, at: Shape, draw: impl FnOnce(&mut Self, Shape)) {
        let first = self.fills.len();
        draw(self, Shape { x: 0.0, y: 0.0, ..at });
        let fills = self.fills.split_off(first);
        self.desks.push(Laid { at: Shape { r: self.px(5.0), ..at }, fills, tints, seen });
    }
}

impl Desk {
    pub fn new(painter: &Painter, laid: Laid, under: &Surface) -> Result<Desk> {
        let (ground, lights) = laid.tints;
        let desk = Drift::new(painter, laid.at, ground, lights)?;
        desk.visual().SetOpacity(laid.seen)?;
        let on = Self::painted(painter, &laid)?;
        desk.hold(on.visual())?;
        under.visual().Children()?.InsertAtBottom(desk.visual())?;
        Ok(Desk { laid, desk, on })
    }

    fn painted(painter: &Painter, laid: &Laid) -> Result<Surface> {
        let on = Surface::new(painter, laid.at.w as u32, laid.at.h as u32)?;
        on.paint(|dc| laid.fills.iter().try_for_each(|(at, tint)| fill(dc, *at, *tint)))?;
        Ok(on)
    }

    /// Whether that is this one, whatever is on it.
    pub fn is(&self, laid: &Laid) -> bool {
        self.laid.at == laid.at && self.laid.tints == laid.tints && self.laid.seen == laid.seen
    }

    /// Whether it is as that says, with what is on it.
    pub fn shows(&self, laid: &Laid) -> bool {
        self.laid == *laid
    }

    /// What is on it is that from now on: it comes through what was, and the lights go on. What leaves.
    pub fn tell(&mut self, painter: &Painter, laid: Laid) -> Result<Option<Surface>> {
        if laid == self.laid {
            return Ok(None);
        }
        let on = Self::painted(painter, &laid)?;
        self.desk.hold(on.visual())?;
        on.cross(&self.on, 220)?;
        self.laid = laid;
        Ok(Some(std::mem::replace(&mut self.on, on)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Another look chosen, the small screens are the same and their lights go on; and the pages with them, to look at (`LUMBAK_SHOTS`).
    #[test]
    fn the_small_screens_stay_when_another_look_is_chosen() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        accent::tell(&painter, &Settings::default(), true)?;
        for tab in [Tab::Style, Tab::Start, Tab::Switcher] {
            let page = entries().iter().position(|e| e.tab == tab).unwrap();
            let doing = Doing::new();
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let mut body = Body::new(&painter, &window, (page, None, &doing), &Settings::default())?;
            assert!(body.page.leaf.desks.len() > 1);
            for ms in if std::env::var_os("LUMBAK_SHOTS").is_some() { &[700, 3000, 3000][..] } else { &[] } {
                lumbak_compose::shot_of(&window, *ms)?.keep(&format!("desks-{page}-{ms}")).map_err(windows::core::Error::from)?;
            }
            let was: Vec<_> = body.page.leaf.desks.iter().map(|desk| desk.desk.visual().clone()).collect();
            let mut plan = Plan::new(&body.texts, 1.0);
            plan.page(tab, &Settings { look: if tab == Tab::Style { settings::Look::Base } else { settings::Look::Islands }, ..Settings::default() }, SIZE.0 - SIDE)?;
            _ = body.page.leaf.tell(&painter, plan, body.size.1, false)?;
            assert!(body.page.leaf.desks.iter().map(|desk| desk.desk.visual()).eq(&was));
        }
        Ok(())
    }
}
