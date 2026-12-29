//! The small screens in the settings: what is on one is painted once, and behind it is a soft light of the accent, still, in each
//! at another place ([`Lit`]).
use super::*;
use lumbak_compose::Lit;

/// One laid out: where it is, what is on it from its own corner, its light and how much of it is seen.
#[derive(PartialEq)]
pub(super) struct Laid {
    pub at: Shape,
    pub fills: Vec<(Shape, Color)>,
    pub light: Light,
    pub seen: f32,
}

/// The ground, the light over it, and where its middle is in parts of the screen.
pub(super) type Light = (Color, Color, (f32, f32));

pub(super) struct Desk {
    laid: Laid,
    desk: Lit,
    on: Surface,
}

/// Where the light is, in one after another.
const PLACES: [(f32, f32); 7] = [(0.06, 0.08), (0.94, 0.90), (0.52, 1.10), (0.95, 0.06), (0.05, 0.95), (0.50, -0.10), (1.02, 0.50)];

/// That of the `n`th of a page: the accent, dark, with a soft light of it.
fn light(n: usize) -> Light {
    let now = accent::now();
    let dark = |c: u8| 14 + c / 6;
    (Color { A: 255, R: dark(now.R), G: dark(now.G), B: dark(now.B) }, Color { A: 170, ..now }, PLACES[n % PLACES.len()])
}

impl Plan<'_> {
    /// A small screen at `at` with what `draw` puts on it.
    pub(super) fn desk(&mut self, seen: f32, at: Shape, draw: impl FnOnce(&mut Self, Shape)) {
        let first = self.fills.len();
        draw(self, Shape { x: 0.0, y: 0.0, ..at });
        let fills = self.fills.split_off(first);
        self.desks.push(Laid { at: Shape { r: self.px(5.0), ..at }, fills, light: light(self.desks.len()), seen });
    }
}

impl Desk {
    pub fn new(painter: &Painter, laid: Laid, under: &Surface) -> Result<Desk> {
        let (ground, light, place) = laid.light;
        let desk = Lit::new(painter, laid.at, ground, light, place)?;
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
        self.laid.at == laid.at && self.laid.light == laid.light && self.laid.seen == laid.seen
    }

    /// Whether it is as that says, with what is on it.
    pub fn shows(&self, laid: &Laid) -> bool {
        self.laid == *laid
    }

    /// What is on it is that from now on: it comes through what was. What leaves.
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

    /// Another look chosen, the small screens are the same, each with its light at another place; and the pages with them, to look at (`LUMBAK_SHOTS`).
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
            let desks = &body.page.leaf.desks;
            assert!(desks.len() > 1 && desks.windows(2).all(|two| two[0].laid.light.2 != two[1].laid.light.2));
            for ms in if std::env::var_os("LUMBAK_SHOTS").is_some() { &[700][..] } else { &[] } {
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
