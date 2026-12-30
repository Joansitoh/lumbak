//! What the blocks are told while they show: the day, what is playing, what the widgets say, and how loud each app is.
use super::*;

/// What the blocks have not been told yet.
#[derive(Default)]
pub struct Due {
    pub home: bool,
    pub lines: bool,
}

impl Bar {
    /// The Start menu is open in blocks, and that point is on it.
    pub fn on_blocks(&self, x: f32, y: f32) -> bool {
        self.start_at().is_some_and(|at| at.has(x, y)) && self.start.as_ref().is_some_and(|open| open.grid().is_some())
    }

    /// Where a line held in a block is, on the screen: how far along what is playing is, or how loud an app is.
    pub fn block_spot(&self, spot: Spot) -> Option<Shape> {
        let (glass, open) = (self.start_at()?, self.start.as_ref()?);
        let (grid, (left, top)) = (open.grid()?, open.corner(glass));
        let at = grid.spot(spot, false)?;
        Some(Shape { x: left + at.x, y: top + at.y - grid.roll.to(), ..at })
    }

    pub(in crate::bar) fn slide_block(&self, spot: Spot, part: f32, at_once: bool) -> Result<()> {
        let tiles = self.start.iter().filter_map(|open| open.grid.as_ref()).flat_map(|grid| &grid.tiles);
        tiles.filter_map(|t| t.inside.as_ref()).try_for_each(|inside| if let Has::Mix(_, sliders) = &inside.has { sliders.show(spot, part, at_once) } else { Ok(()) })
    }

    /// The blocks with what the main pill's panel has say this.
    pub fn blocks_say(&mut self, painter: &Painter, home: &Home, icons: &mut Icons) -> Result<()> {
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let mut said = Ok(());
        for tile in open.grid.iter_mut().flat_map(|grid| &mut grid.tiles) {
            let Some(inside) = &mut tile.inside else { continue };
            let Has::Home(_, pieces, spots) = &mut inside.has else { continue };
            if tile.kind == Kind::Playing {
                let glow = match &mut tile.glow {
                    Some(glow) => glow,
                    none => none.insert(Glow::on(painter, &tile.ground)?),
                };
                let (app, side) = (home.track.map_or("", |track| &track.app), self.px(home::APP) as u32);
                let icon = if home.cover.is_none() && home.track.is_some() { icons.get(app, side) } else { None };
                glow.takes(Art::of(app, home.cover.filter(|_| home.track.is_some()), icon.is_some()), icon)?;
            }
            match self.home_block(tile.kind, inside.size, pieces, painter, home, icons) {
                Ok((long, new)) => {
                    (*spots, inside.told) = (new, true);
                    said = said.and(inside.takes(long));
                }
                Err(e) => said = said.and(Err(e)),
            }
        }
        self.start = Some(open);
        let writes = self.has_block(Kind::Todo);
        self.keep_draft(painter, |id| if id == home::TODO { writes } else { home.notes.iter().any(|n| n.0 == id) })?;
        said
    }

    /// What tells a widget's panel tells its block too, if it is there.
    pub(in crate::bar) fn in_start(&mut self, kind: Kind, tell: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let Some(widget) = widget_of(kind).filter(|_| self.has_block(kind)) else { return Ok(()) };
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let inside = open.grid.as_mut().and_then(|grid| grid.tiles.iter_mut().find(|t| t.kind == kind)).and_then(|t| t.inside.as_mut());
        let told = inside.map_or(Ok(()), |inside| {
            let Has::Lines(_, lines) = &mut inside.has else { return Ok(()) };
            self.in_block(widget, lines, inside.size.0, tell)?;
            let long = lines.high;
            inside.takes(long)
        });
        self.start = Some(open);
        told
    }

    /// The end of a turn of the loop: the blocks that have none get what they say. What they want to be told: what the main
    /// pill's panel has, and the widgets that were never told.
    pub fn blocks_look(&mut self, painter: &Painter, start: &mut Start) -> Result<Due> {
        let Some(mut open) = self.start.take_if(|open| open.grid.is_some()) else { return Ok(Due::default()) };
        let furnished = self.furnish(painter, start, &mut open);
        let mut due = Due::default();
        for tile in open.grid.iter_mut().flat_map(|grid| &mut grid.tiles) {
            let Some(inside) = &mut tile.inside else { continue };
            match (&inside.has, inside.told) {
                (Has::Home(..), false) => due.home = true,
                (Has::Lines(..) | Has::Rings(..), false) => (due.lines, inside.told) = (true, true),
                _ => {}
            }
        }
        self.start = Some(open);
        furnished.map(|_| due)
    }

    /// The panel that waits to be told, if it is still open: the pill's, which has its place back, or one whose day is another.
    pub fn untold(&mut self) -> Option<Panel> {
        std::mem::take(&mut self.untold).then_some(self.open).flatten().filter(|panel| matches!(panel, Panel::Home | Panel::Month))
    }

    /// For the made-up run: where to click on each thing of the blocks and of their pencil, in the bar's window.
    pub fn touches(&self) -> Vec<(Touch, (f32, f32))> {
        let (Some(glass), Some(open)) = (self.start_at(), &self.start) else { return Vec::new() };
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        let mut all: Vec<(Touch, (f32, f32))> = open.doors.iter().filter_map(|(at, pick)| if let Pick::Grid(touch) = pick { Some((*touch, middle(Shape { x: glass.x + at.x, y: glass.y + glass.h + at.y, ..*at }))) } else { None }).collect();
        // (What the shelf has, where a click brings it to its middle.)
        let offered: Vec<_> = open.grid.iter().filter_map(|grid| grid.edit.as_ref()).flat_map(|edit| edit.all.iter().enumerate()).filter_map(|(n, one)| all.iter().find(|t| t.0 == Touch::Look(n)).map(|t| (*one, t.1))).collect();
        all.extend(offered);
        if let Some(grid) = open.grid() {
            let y = glass.y + open.top + open.room.high / 2.0;
            for (n, x) in [glass.x + open.edge / 2.0, glass.x + glass.w - open.edge / 2.0].into_iter().enumerate() {
                if grid.edit.as_ref().is_some_and(|edit| edit.grips[n].shows) {
                    all.push((Touch::Side(n == 1), (x, y)));
                }
            }
            let ((left, top), side) = (open.corner(glass), (grid.zone() / 2.0).round());
            for tile in &grid.tiles {
                let at = Shape { x: left + tile.at.x, y: top + tile.at.y - grid.roll.to(), ..tile.at };
                all.extend([(Touch::Hold(tile.kind), middle(at)), (Touch::Out(tile.kind), (at.x + at.w - side, at.y + side)), (Touch::Corner(tile.kind), (at.x + at.w - side, at.y + at.h - side))]);
            }
        }
        all
    }

    pub fn has_mixer(&self) -> bool {
        self.has_block(Kind::Mixer)
    }

    /// Which of the widgets' blocks are on the screen.
    pub fn block_widgets(&self) -> [bool; 4] {
        [Kind::Load, Kind::Ai, Kind::Devices, Kind::Space].map(|kind| self.has_block(kind))
    }

    /// The mixer's block, if there is one, shows those apps; if they are not what it was last told.
    pub fn blocks_mix(&mut self, painter: &Painter, apps: Option<&[Playing]>) -> Result<()> {
        let Some(mut open) = self.start.take_if(|open| open.grid.as_ref().is_some_and(|grid| grid.has(Kind::Mixer))) else { return Ok(()) };
        let heard = apps.map(|apps| apps.iter().map(|p| (p.id, p.sound.level.to_bits(), p.sound.muted)).collect::<Vec<_>>());
        let mut said = Ok(());
        if let Some(grid) = &mut open.grid
            && let Some(inside) = grid.tiles.iter_mut().find(|t| t.kind == Kind::Mixer).and_then(|t| t.inside.as_mut())
            && (!inside.told || grid.heard != heard)
        {
            (inside.told, grid.heard) = (true, heard);
            if let Has::Mix(_, sliders) = &mut inside.has {
                said = self.mix_block(painter, sliders, inside.size.0, apps).and_then(|long| inside.takes(long));
            }
        }
        self.start = Some(open);
        said
    }
}
