//! The icons there are, on the bar, in the drawer and hidden, and which is where.
use super::*;

pub(in crate::bar) struct Tray {
    /// Those of each group.
    pub(super) signs: [Vec<Sign>; 3],
    pub(super) cells: Vec<Cell>,
    pub(super) arrow: Surface,
    /// Whether the arrow is there.
    pub(super) out: bool,
    /// The arrow and the icons, and the system's signs: each at its end of the pill while that changes width.
    pub(super) left: Pin,
    pub(super) right: Pin,
    pub(super) drawer: Option<Drawer>,
    /// In a menu bar, those kept away are in it too, before the arrow: there is no drawer.
    pub(super) spread: bool,
    pub(super) held: Option<Held>,
    /// One let go, on its way to its place there: in the drawer (true), if it has one in it, or on the bar.
    pub(super) landing: Option<(String, Surface, bool)>,
}

/// The drawer while it is open.
pub(super) struct Drawer {
    pub(super) at: Shape,
    /// Where its middle was asked for: it stays there while icons come and go.
    pub(super) middle: f32,
    /// A drag opened it, not a click.
    pub(super) by_drag: bool,
    /// The light is on.
    pub(super) lit: bool,
    pub(super) light: Plate,
    pub(super) cells: Vec<Cell>,
    pub(super) words: Vec<(Word, Piece)>,
    pub(super) plan: Plan,
    /// The mode in which a click hides an icon or brings it back. While it lasts the rows of those that aren't hidden are never less
    /// (`held`), and at a side of the screen its foot stays there: nothing goes from under the pointer.
    pub(super) sorts: bool,
    pub(super) held: usize,
    pub(super) foot: Option<f32>,
    /// The line under Windows 7's link while the pointer is there.
    pub(super) line: Option<Plate>,
    /// What it all stands on.
    pub(super) stand: Stand,
    pub(super) glass: Glass,
}

impl Tray {
    /// The arrow is one of `signs`, which `glyph` writes, `cell` is what it and each icon take along the bar, and across it
    /// there are `abreast`.
    pub(in crate::bar) fn new(painter: &Painter, (glyph, signs): (&Text, [skin::Drawing; 4]), (cell, high): (f32, f32), abreast: usize, scale: f32, edge: Edge) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let (w, h) = edge.pair((px(cell), px(high) / abreast as f32));
        let arrow = Surface::new(painter, w as u32, h as u32)?;
        signs[edge as usize].on(&arrow, glyph, scale)?;
        arrow.visual().SetOpacity(0.0)?;
        let all = edge.pair((px(cell), px(high)));
        let (left, right) = (Pin::new(painter, all)?, Pin::new(painter, all)?);
        left.visual().Children()?.InsertAtTop(arrow.visual())?;
        Ok(Tray { signs: Default::default(), cells: Vec::new(), arrow, out: false, left, right, drawer: None, spread: false, held: None, landing: None })
    }

    /// Stand in the status pill, with the system's signs.
    pub(in crate::bar) fn on(&self, status: &Glass, system: &Surface, high: f32) -> Result<()> {
        self.right.visual().Children()?.InsertAtTop(system.visual())?;
        self.left.on(status, high)?;
        self.right.on(status, high)
    }

    /// What the pill shows of the tray, for when it is a panel instead.
    pub(in crate::bar) fn ends(&self) -> [&windows::UI::Composition::SpriteVisual; 2] {
        [self.left.visual(), self.right.visual()]
    }

    pub(in crate::bar) fn look(&self, screen: &Screen, look: Look) -> Result<()> {
        self.drawer.as_ref().map_or(Ok(()), |d| d.glass.look(screen, look))
    }

    /// A flat bar's drawer, if it is open, is of that colour now.
    pub fn recolour(&self, to: Color) -> Result<()> {
        self.drawer.as_ref().map_or(Ok(()), |d| d.glass.tint(to))
    }

    /// Where the drawer is, for the pointer.
    pub(in crate::bar) fn at(&self) -> Option<Shape> {
        self.drawer.as_ref().map(|d| d.at)
    }

    /// Go along with the pill, which has just been told where to go: `from` its middle, so `wide`.
    /// (Those before the arrow, `before` px of them, are at the other side of where that end stands: the arrow stays as they come.)
    pub(in crate::bar) fn follow(&self, status: &Glass, from: f32, (wide, before): (f32, f32), system: f32) -> Result<()> {
        self.left.go(from + before, status.swing())?;
        self.right.go(from + wide - system, status.swing())
    }

    pub(in crate::bar) fn dragging(&self) -> bool {
        matches!(self.held, Some(Held { hold: Hold::Drag { .. }, .. }))
    }

    /// Of a group, the one in the hand, and where the others make room for it.
    pub(super) fn gap(&self, group: Group) -> (Option<usize>, Option<usize>) {
        match &self.held {
            Some(Held { hold: Hold::Drag { from, to, .. }, .. }) => ((from.group == group).then_some(from.at), (to.group == group).then_some(to.at)),
            _ => (None, None),
        }
    }

    pub(super) fn room(&self, group: Group) -> usize {
        let (taken, hole) = self.gap(group);
        drawer::room(self.of(group).len(), taken, hole)
    }

    /// How many of a group stay when the one in the hand is out of it.
    pub(super) fn others(&self, group: Group) -> usize {
        self.of(group).len() - self.gap(group).0.is_some() as usize
    }

    pub(super) fn of(&self, group: Group) -> &[Sign] {
        &self.signs[group as usize]
    }

    /// How many cells of the pill go to the arrow and the icons.
    pub(in crate::bar) fn wide(&self) -> usize {
        self.before() + self.out as usize + self.room(Group::Bar)
    }

    /// How many of them are before the arrow. (There is always room for the one in the hand.)
    pub(in crate::bar) fn before(&self) -> usize {
        if self.spread { self.room(Group::Drawer).max(self.dragging() as usize) } else { 0 }
    }

    pub(super) fn find(&self, key: &str) -> Option<Place> {
        Group::ALL.into_iter().find_map(|group| Some(Place { group, at: self.of(group).iter().position(|s| s.key == key)? }))
    }

    /// The hand is empty, and what was in it on its way back.
    pub(super) fn let_go(&mut self) -> bool {
        let Some(held) = &mut self.held else { return false };
        match std::mem::replace(&mut held.hold, Hold::Spent) {
            Hold::Drag { hand, .. } => {
                self.landing = Some((held.key.clone(), hand, held.inside));
                true
            }
            _ => false,
        }
    }
}
