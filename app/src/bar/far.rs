//! The button beside what is hooked at the edge that faces the bar's: a click there makes that a bar too, from end to end (`Settings::far_bar`).
//! It comes out of the edge while the pointer is on what is hooked, and it is taken back in the bar's menu.
use super::*;

/// How high it is, from its ends to what it says, from the sign to the words, and from what is hooked to it, logical px.
const HIGH: f32 = 30.0;
const PAD: f32 = 12.0;
const SIGN: f32 = 10.0;
const AWAY: f32 = 6.0;
const LIGHT: Color = Color { A: 30, ..WHITE };

pub(super) struct Offer {
    pub glass: Glass,
    light: Plate,
    _word: Surface,
    /// With its words, and with the sign alone, where there is no room for them.
    size: (f32, f32),
    small: f32,
    /// Where it is, if it is out, with what is between it and what it is beside.
    out: Option<(Shape, Shape)>,
    hot: bool,
}

/// What it says, and the bar's menu too.
pub(super) fn makes(edge: Edge) -> &'static str {
    if edge == Edge::Top { crate::say("Make a bar at the top", "Crear barra arriba") } else { crate::say("Make a bar at the bottom", "Crear barra abajo") }
}

impl Offer {
    pub fn new(engine: &Engine, painter: &Painter, bar: &Bar) -> Result<Offer> {
        let px = |v: f32| bar.px(v);
        let (says, sign) = (makes(bar.screen.edge), "\u{E710}");
        let (words, signs) = (Text::new(painter, px(12.5), 600, WHITE)?, Text::glyphs(painter, px(11.0), WHITE)?);
        let ((long, tall), (first, across)) = (words.measure(says)?, signs.measure(sign)?);
        let (w, h) = ((long + first + px(SIGN) + 2.0 * px(PAD)).ceil(), px(HIGH));
        let word = Surface::new(painter, w as u32, h as u32)?;
        word.paint(|dc| {
            signs.draw(dc, sign, px(PAD), ((h - across) / 2.0).round(), f32::MAX)?;
            words.draw(dc, says, px(PAD) + first + px(SIGN), ((h - tall) / 2.0).round(), f32::MAX)
        })?;
        let mut glass = Glass::new(engine, &bar.screen, Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }, TINT)?;
        glass.hook()?;
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }, LIGHT)?.hidden()?;
        glass.hold(light.visual())?;
        glass.hold(word.visual())?;
        glass.hide()?;
        Ok(Offer { glass, light, _word: word, size: (w, h), small: (first + px(PAD) + px(SIGN)).floor(), out: None, hot: false })
    }
}

fn within(at: Shape, (x, y): (f32, f32)) -> bool {
    x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h
}

impl Bar {
    fn offer(&self) -> Option<&Offer> {
        self.tab()?.offer.as_ref()
    }

    /// Whether what is hooked here may be on a bar.
    pub(super) fn offers_bar(&self) -> bool {
        self.offer().is_some()
    }

    pub(super) fn on_offer(&self, at: (f32, f32)) -> bool {
        self.offer().and_then(|offer| offer.out).is_some_and(|out| within(out.0, at))
    }

    /// What of it takes the pointer, up to what it is beside: on its way there that goes from one to the other.
    pub(super) fn offer_reach(&self) -> Option<Shape> {
        self.offer().and_then(|offer| offer.out).map(|out| out.1)
    }

    /// Where it goes beside the section that is there, with what is between: after it, or before if there is no room; else the sign alone.
    fn offer_at(&self, (x, y): (f32, f32)) -> Option<(Shape, Shape)> {
        let (offer, spots, (along, deep)) = (self.offer()?, self.spots_of(), self.screen.point((x, y)));
        let on = spots.iter().find(|spot| along >= spot.from && along < spot.from + spot.long).filter(|_| deep >= self.screen.deep() - self.px(self.high()))?;
        let run = |of: &hooked::Spot| {
            let mine = || spots.iter().filter(|spot| spot.hook.place == of.hook.place);
            (mine().map(|spot| spot.from).fold(f32::MAX, f32::min), mine().map(|spot| spot.from + spot.long).fold(0.0, f32::max))
        };
        let (own, away) = (run(on), self.px(AWAY));
        let next = spots.iter().map(run).filter(|other| other.0 > own.1).map(|other| other.0 - away).fold(self.screen.long(), f32::min);
        let last = spots.iter().map(run).filter(|other| other.1 < own.0).map(|other| other.1 + away).fold(0.0, f32::max);
        let h = offer.size.1;
        let (from, w) = [offer.size.0, offer.small].into_iter().find_map(|w| [own.1 + away, own.0 - away - w].into_iter().find(|from| *from >= last && from + w <= next).map(|from| (from, w)))?;
        let at = Shape { x: from, y: self.screen.deep() - h, w, h, r: self.corner(h / 2.0) };
        let reach = Shape { x: from.min(own.1), w: if from > own.0 { from + w - own.1 } else { own.0 - from }, r: 0.0, ..at };
        Some((self.screen.turn(at), self.screen.turn(reach)))
    }

    /// The pointer is there, or gone.
    pub(super) fn point_offer(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let Some(out) = self.offer().map(|offer| offer.out) else { return Ok(()) };
        let free = self.open.is_none() && self.menu.is_none() && !self.out() && self.movable();
        let wanted = at.filter(|_| free).and_then(|at| out.filter(|out| within(out.1, at) || within(out.0, at)).or_else(|| self.offer_at(at)));
        let hot = wanted.zip(at).is_some_and(|(out, at)| within(out.0, at));
        let low = |at: Shape| self.screen.turn(Shape { y: self.screen.deep() + self.px(2.0), ..self.screen.lay(at) });
        let Some(offer) = self.offer() else { return Ok(()) };
        match (out, wanted) {
            (None, Some((to, _))) => {
                offer.glass.be(low(to))?;
                offer.glass.appear()?;
                offer.glass.go(to)?;
            }
            (Some((was, _)), Some((to, _))) if was != to => offer.glass.go(to)?,
            (Some((was, _)), None) => {
                offer.glass.go(low(was))?;
                offer.glass.fade(0.0)?;
            }
            _ => {}
        }
        if offer.hot != hot {
            offer.light.fade(if hot { 1.0 } else { 0.0 })?;
        }
        if let Some(offer) = self.hooks_offer() {
            (offer.out, offer.hot) = (wanted, hot);
        }
        if out != wanted { self.take_pointer(&self.shapes()) }
        Ok(())
    }

    pub(super) fn offer_away(&mut self) -> Result<()> {
        self.point_offer(None)
    }
}
