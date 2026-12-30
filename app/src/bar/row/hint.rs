//! What tells that a part of the bar can be taken to any edge of the screen: as one is taken in the hand those edges light up, until it gets
//! to one or is let go. Whoever hasn't hooked a couple of them yet is told in words too: the screen dims a little, and a card in the middle of
//! it says so, with a small screen that has them lit.
use crate::bar::*;
use lumbak_compose::ring;

thread_local! {
    /// `State::hooks_learnt`: how many times one was hooked. (All bars are of one thread.)
    pub static LEARNT: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}
/// So many are enough for the words.
pub const ENOUGH: i64 = 2;

/// The card, logical px: how wide, from its sides to what it says, how high up in the screen its middle is, and how far it comes from.
const WIDE: f32 = 292.0;
const PAD: f32 = 20.0;
const UP: f32 = 0.46;
const FROM: f32 = 10.0;
/// The small screen in it, and what is lit of its edges: how long and how thick.
const SMALL: (f32, f32) = (96.0, 58.0);
const LIT: (f32, f32) = (26.0, 6.0);
/// The lines at the edges of the big one: how much of each, how thick, and how far off it.
const LINE: (f32, f32, f32) = (0.3, 3.0, 4.0);
const DARK: Color = Color { A: 92, R: 4, G: 7, B: 12 };

pub(in crate::bar) struct Hint {
    words: Option<Words>,
    lines: Vec<Plate>,
}

struct Words {
    dim: Plate,
    card: Glass,
    _page: Surface,
}

impl Hint {
    /// Whether it says it in words, and how many edges it lights.
    #[cfg(test)]
    pub fn is(&self) -> (bool, usize) {
        (self.words.is_some(), self.lines.len())
    }

    pub fn leave(&self) -> Result<()> {
        if let Some(words) = &self.words {
            words.dim.fade(0.0)?;
            words.card.fade(0.0)?;
        }
        self.lines.iter().try_for_each(|line| line.fade(0.0))
    }
}

/// Where else than the edge the bar is at.
fn elsewhere(bar: Edge) -> &'static str {
    match bar {
        Edge::Bottom => crate::say("To the top or a side. It stays where you let go of it.", "Arriba o a los lados. Se queda donde lo sueltes."),
        Edge::Top => crate::say("To the bottom or a side. It stays where you let go of it.", "Abajo o a los lados. Se queda donde lo sueltes."),
        Edge::Left => crate::say("To the top, the bottom or the right. It stays where you let go of it.", "Arriba, abajo o a la derecha. Se queda donde lo sueltes."),
        Edge::Right => crate::say("To the top, the bottom or the left. It stays where you let go of it.", "Arriba, abajo o a la izquierda. Se queda donde lo sueltes."),
    }
}

/// What is so long and so thick in the middle of that edge of a screen so big, `off` px from it.
fn by_edge(edge: Edge, size: (f32, f32), (long, thick, off): (f32, f32, f32)) -> Shape {
    let (all, deep) = edge.pair(size);
    let [x, y, w, h] = edge.turn([((all - long) / 2.0).round(), deep - thick - off, long, thick], deep);
    Shape { x, y, w, h, r: thick / 2.0 }
}

impl Bar {
    /// The small screen, its corner at (0, 0) of the picture: the bar at its edge, the others lit, and a pill in the middle that can go to them.
    fn draw_edges(&self, dc: &Context, arrows: &Text, (left, top): (f32, f32)) -> Result<()> {
        let px = |v: f32| v * self.screen.scale;
        let there = |s: Shape| Shape { x: s.x + left, y: s.y + top, ..s };
        let (size, accent) = ((px(SMALL.0), px(SMALL.1)), self.accent(false));
        let all = there(Shape { x: 0.0, y: 0.0, w: size.0, h: size.1, r: px(8.0) });
        fill(dc, all, Color { A: 14, ..WHITE })?;
        ring(dc, all, Color { A: 64, ..WHITE }, px(1.5))?;
        for edge in Edge::ALL {
            if edge == self.screen.edge {
                fill(dc, there(by_edge(edge, size, (px(28.0), px(4.0), px(4.0)))), Color { A: 90, ..WHITE })?;
                continue;
            }
            fill(dc, there(by_edge(edge, size, (px(LIT.0), px(LIT.1), 0.0))), accent)?;
            let sign = match edge {
                Edge::Bottom => "\u{E70D}",
                Edge::Top => "\u{E70E}",
                Edge::Left => "\u{E76B}",
                Edge::Right => "\u{E76C}",
            };
            let (w, h) = arrows.measure(sign)?;
            let (dx, dy) = edge.towards(if edge.stands() { px(21.0) } else { px(13.0) });
            arrows.draw(dc, sign, left + size.0 / 2.0 + dx - w / 2.0, top + size.1 / 2.0 + dy - h / 2.0, f32::MAX)?;
        }
        let (w, h) = (px(20.0), px(10.0));
        fill(dc, there(Shape { x: (size.0 - w) / 2.0, y: (size.1 - h) / 2.0, w, h, r: h / 2.0 }), WHITE)
    }

    /// The hint for what is in the hand now, on its way in: with words, whose card is so round, or only the edges.
    pub(in crate::bar) fn hint(&self, painter: &Painter, corner: Option<f32>) -> Result<Hint> {
        let (words, size) = (corner.map(|corner| self.hint_words(painter, corner)).transpose()?, self.screen.size());
        let lines = Edge::ALL.into_iter().filter(|edge| *edge != self.screen.edge).map(|edge| {
            let long = edge.pair(size).0 * LINE.0;
            let line = Plate::new(painter, by_edge(edge, size, (long.round(), self.px(LINE.1), self.px(LINE.2))), self.lit(false))?.hidden()?;
            self.screen.over(line.visual())?;
            line.fade(0.6)?;
            Ok(line)
        });
        Ok(Hint { words, lines: lines.collect::<Result<_>>()? })
    }

    fn hint_words(&self, painter: &Painter, corner: f32) -> Result<Words> {
        let (px, size) = (|v: f32| self.px(v), self.screen.size());
        let (title, text) = (Text::new(painter, px(15.5), 600, WHITE)?, Text::new(painter, px(12.0), 400, Color { A: 190, ..WHITE })?);
        let (says, more) = (crate::say("Take it to any edge", "Llévalo a cualquier borde"), elsewhere(self.screen.edge));
        let (named, told) = (title.measure(says)?, text.measure(more)?);
        let w = px(WIDE).max(named.0.max(told.0) + 2.0 * px(PAD)).min(size.0 - 2.0 * px(PAD)).ceil();
        let (top, under) = (px(PAD), px(SMALL.1) + px(13.0));
        let h = (top + under + named.1 + px(3.0) + told.1 + px(PAD) - px(2.0)).ceil();
        let at = Shape { x: ((size.0 - w) / 2.0).round(), y: (size.1 * UP - h / 2.0).round(), w, h, r: corner };

        let dim = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: size.0, h: size.1, r: 0.0 }, DARK)?;
        dim.visual().SetOpacity(0.0)?;
        self.screen.under(dim.visual())?;
        dim.fade(1.0)?;

        let page = Surface::new(painter, w as u32, h as u32)?;
        let glyphs = Text::glyphs(painter, px(9.0), Color { A: 200, ..WHITE })?;
        page.paint(|dc| {
            let middle = |long: f32| ((w - long) / 2.0).round();
            self.draw_edges(dc, &glyphs, (middle(px(SMALL.0)), top))?;
            title.draw(dc, says, middle(named.0), top + under, f32::MAX)?;
            text.draw(dc, more, middle(told.0).max(px(PAD)), top + under + named.1 + px(3.0), w - 2.0 * px(PAD))
        })?;
        let glass = self.base.as_ref().map(|base| &base.ground).or(self.flat.as_ref().map(|flat| &flat.ground)).unwrap_or(&self.pill);
        let card = glass.another_new(&self.screen, Shape { y: at.y + px(FROM), ..at }, TINT)?;
        card.look(&self.screen, self.look)?;
        card.hold(page.visual())?;
        card.appear()?;
        card.go(at)?;
        Ok(Words { dim, card, _page: page })
    }
}
