//! The icons themselves on their page: asked for as they are wanted, and painted together.
use super::*;

/// Icons side by side in one picture: where it is in the page, how big each is, and whose, with its corner in it.
#[derive(PartialEq)]
pub(super) struct Board {
    pub(super) at: Shape,
    pub(super) side: f32,
    pub(super) icons: Vec<(String, f32, f32)>,
    /// A dot in it for each that has something of its own.
    pub(super) dots: Vec<Shape>,
}

/// Where the icons go in the page.
pub(in crate::bar::sheet) struct Places {
    pub(super) boards: [Board; 2],
    /// From where to where what is about one app is, and of it what is under the grid; and which app.
    pub one: (f32, f32),
    pub rows: (f32, f32),
    pub app: Option<String>,
    /// How far down the page itself has something painted: under that, all is on cards.
    pub paper: f32,
}

impl Places {
    /// The pictures of the icons have the same ones in the same places.
    pub fn same(one: Option<&Places>, other: Option<&Places>) -> bool {
        one.map(|p| &p.boards) == other.map(|p| &p.boards)
    }
}

/// The page's icons, while it shows.
pub(in crate::bar::sheet) struct Faces {
    pub(super) icons: Icons,
    /// What they were last asked for with (`own_icons::turn`), and whether it has changed since, while they were read.
    pub(super) turn: u32,
    pub(super) stale: bool,
    /// Some came that are not painted yet.
    pub(super) fresh: bool,
    /// The accent the dots were last painted in.
    pub(super) tint: Color,
    /// All of them came once: one read again keeps its place meanwhile, a letter too.
    pub(super) read: bool,
}

impl Faces {
    /// While there are some, an icon read from the disk is kept (`own_icons::keep`): a slider that is held has them
    /// dressed again and again, and none read twice.
    pub fn new() -> Faces {
        own_icons::keep(true);
        Faces { icons: Icons::new(), turn: own_icons::turn(), stale: false, fresh: false, tint: accent::now(), read: false }
    }

    /// Have those of `places` read, or read again if what they are to be like has changed.
    pub(super) fn want(&mut self, places: &Places) {
        for board in &places.boards {
            for (app, ..) in &board.icons {
                _ = self.icons.dressed(app, board.side as u32);
            }
        }
        if std::mem::replace(&mut self.turn, own_icons::turn()) != self.turn {
            self.stale = true;
        }
        if self.stale && self.icons.asked.iter().eq(&self.icons.wanted) {
            self.again();
        }
        self.icons.fetch(crate::sheet_icons_came);
    }

    pub(super) fn again(&mut self) {
        self.stale = false;
        self.icons.again(|_| true, crate::sheet_icons_came);
    }

    /// Icons came. True once all that were asked for are here.
    // ponytail: one that never comes (a file on a drive that doesn't answer) keeps the rest from showing, as on the bar.
    pub fn came(&mut self) -> bool {
        self.fresh |= self.icons.arrived();
        if !self.icons.asked.is_empty() {
            return false;
        }
        self.read = true;
        if self.stale {
            self.again();
        }
        true
    }

    /// The two pictures of `places` in `there`, as the icons are now, if they are not. Those they come through, on their
    /// way out: `quick`ly under a slider that is held, to keep up with the hand.
    pub fn show(&mut self, painter: &Painter, places: &Places, there: &mut Option<[Surface; 2]>, letter: &Text, under: &Surface, quick: bool) -> Result<Option<[Surface; 2]>> {
        self.want(places);
        let recoloured = std::mem::replace(&mut self.tint, accent::now()) != self.tint;
        if there.is_some() && !self.fresh && !recoloured {
            return Ok(None);
        }
        self.fresh = false;
        let new = [self.paint(painter, &places.boards[0], letter)?, self.paint(painter, &places.boards[1], letter)?];
        let inside = under.visual().Children()?;
        new.iter().try_for_each(|new| inside.InsertAtTop(new.visual()))?;
        for (new, old) in new.iter().zip(there.iter().flatten()) {
            new.cross(old, if quick { 70 } else { 220 })?;
        }
        Ok(there.replace(new))
    }

    /// (One that is being read for the first time leaves its place empty.)
    pub(super) fn paint(&mut self, painter: &Painter, board: &Board, letter: &Text) -> Result<Surface> {
        let there = Surface::new(painter, board.at.w as u32, board.at.h as u32)?;
        there.place(board.at.x, board.at.y)?;
        there.paint(|dc| {
            for (app, x, y) in &board.icons {
                let waits = !self.read && self.icons.waits(app, board.side as u32, true);
                match self.icons.dressed(app, board.side as u32) {
                    None if waits => {}
                    // As big as it was read: a glow hangs out of its place.
                    Some(p) => {
                        let at = |v: f32, long: u32| v + ((board.side - long as f32) / 2.0).round();
                        picture(dc, &p.bgra, (p.w, p.h), (at(*x, p.w), at(*y, p.h)), (p.w as f32, p.h as f32))?;
                    }
                    None => crate::switch::emblem(dc, None, app, (*x, *y), board.side, letter)?,
                }
            }
            board.dots.iter().try_for_each(|dot| fill(dc, *dot, self.tint))
        })?;
        Ok(there)
    }

    /// Others are to be painted in the places there are.
    pub fn moved(&mut self) {
        self.fresh = true;
    }
}

impl Drop for Faces {
    fn drop(&mut self) {
        own_icons::keep(false);
    }
}
