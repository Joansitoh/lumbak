//! What is on each monitor: the desktop's picture, a little darker, and what is searched and said over it.
use super::*;

/// One monitor's. (In the order it goes.)
pub(super) struct Table {
    /// It is as macOS has it: the desktops on top, names only under the pointer, and a line around the window that is there.
    pub(super) mac: bool,
    /// Its bar, by its window; and the monitor's corner on the desktop.
    pub(super) on: HWND,
    pub(super) corner: (f32, f32),
    /// What the bar leaves.
    pub(super) free: Shape,
    /// Over what is left free of that for the windows, and under it.
    pub(super) head: f32,
    pub(super) foot: f32,
    pub(super) mark: Plate,
    pub(super) cross: Surface,
    /// What each of its pictures throws.
    pub(super) shadow: Shade,
    /// From the bottom: the floor, the desktop with its shade, the titles, the pictures, and what is over them.
    floor: Plate,
    pub(super) wall: Option<Wall>,
    pub(super) shade: Plate,
    pub(super) words: Surface,
    pub(super) faces: Surface,
    _top: Surface,
    pub(super) _stage: Surface,
}

/// What is typed, on a glass of its own.
pub(super) struct Search {
    pub(super) field: Field,
    pub(super) glass: Glass,
}

/// That there is nothing to choose, on another.
pub(super) struct Said {
    pub(super) what: &'static str,
    _page: Surface,
    pub(super) glass: Glass,
}

pub(super) fn wall(kit: &Kit) -> Option<Wall> {
    #[cfg(test)]
    return tests::Painted::new(kit.painter, kit.bar.screen.size());
    #[cfg(not(test))]
    Wall::new(kit.engine, &kit.bar.screen).ok()
}

impl Table {
    /// With `edges` px over the windows and under them.
    pub(super) fn new(free: Shape, (head, foot): (f32, f32), kit: &Kit) -> Result<Table> {
        let (painter, screen) = (kit.painter, &kit.bar.screen);
        let (w, h) = screen.size();
        let all = Shape { x: 0.0, y: 0.0, w, h, r: 0.0 };
        let layer = || Surface::new(painter, 1, 1);
        let (stage, words, faces, top) = (layer()?, layer()?, layer()?, layer()?);
        let floor = Plate::new(painter, all, FLOOR)?.hidden()?;
        let inside = stage.visual().Children()?;
        inside.InsertAtTop(floor.visual())?;
        let mac = kit.bar.is_menu();
        let (wall, shade) = (wall(kit), Plate::new(painter, all, if mac { Color { A: 36, ..SHADE } } else { SHADE })?.hidden()?);
        if let Some(wall) = &wall {
            wall.visual().SetOpacity(0.0)?;
            inside.InsertAtTop(wall.visual())?;
            inside.InsertAtTop(shade.visual())?;
        }
        let mark = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, if mac { Tint::Is(CLEAR_ALL) } else { accent::faint(CHOSEN) })?.hidden()?;
        mark.edge_of(painter, kit.px(if mac { RING } else { 1.5 }), if mac { accent::LIVE } else { accent::faint(220) })?;
        inside.InsertAtTop(mark.visual())?;
        for layer in [&words, &faces, &top] {
            inside.InsertAtTop(layer.visual())?;
        }
        let cross = badge(kit.px(BADGE), kit)?;
        top.visual().Children()?.InsertAtTop(cross.visual())?;
        screen.under(stage.visual())?;
        let table = Table { mac, on: screen.input(), corner: (screen.rect.left as f32, screen.rect.top as f32), free, head, foot, mark, cross, shadow: Shade::new(painter, kit.px(REACH), DARK, kit.bar.round(PICTURE))?, floor, wall, shade, words, faces, _top: top, _stage: stage };
        table.behind(0, 1.0)?;
        Ok(table)
    }

    /// What hides the real windows comes, or goes, `wait` ms from now.
    pub(super) fn behind(&self, wait: u32, opacity: f32) -> Result<()> {
        self.floor.fade_after(wait, opacity)?;
        self.wall.as_ref().map_or(Ok(()), |wall| {
            wall.show(None, opacity, wait.into(), 160)?;
            self.shade.fade_after(wait, opacity)
        })
    }

    /// Where the windows go.
    pub(super) fn room(&self, scale: f32) -> Cell {
        let (air, at) = (plan::AIR * scale, self.free);
        Cell { x: (at.x + air).round(), y: (at.y + self.head).round(), w: (at.w - 2.0 * air).floor().max(1.0), h: (at.h - self.head - self.foot).floor().max(1.0) }
    }
}

/// What the bars of its monitor leave there: in macOS' look there are two.
pub(super) fn free(bars: &[Bar], host: usize) -> Shape {
    let (all, bar) = (bars[host].leaves(), &bars[host]);
    bars.iter().filter(|other| other.is_dock() && other.beside_bar(bar)).map(Bar::leaves).fold(all, |a, b| {
        let (x, y) = (a.x.max(b.x), a.y.max(b.y));
        Shape { x, y, w: (a.x + a.w).min(b.x + b.w) - x, h: (a.y + a.h).min(b.y + b.h) - y, r: 0.0 }
    })
}

/// Over the windows of the pointer's monitor and under them, with what else there is there.
pub(super) fn edges(desks: usize, free: Shape, kit: &Kit) -> (f32, f32) {
    if kit.bar.is_menu() {
        return (strip::plan(desks, free, kit).1.h + kit.px(plan::AIR), kit.px(plan::AIR));
    }
    (kit.px(SEARCH.1) + 2.0 * kit.px(ABOVE), free.y + free.h - strip::plan(desks, free, kit).1.y + kit.px(UNDER))
}

impl Search {
    /// (`top`: over it.)
    pub(super) fn new(free: Shape, top: f32, kit: &Kit) -> Result<Search> {
        let (w, h) = (kit.px(SEARCH.0).min(free.w - 2.0 * kit.px(ABOVE)), kit.px(SEARCH.1));
        let glass = pane(Shape { x: (free.x + (free.w - w) / 2.0).round(), y: free.y + top, w, h, r: kit.bar.round(SEARCH.1 / 2.0) }, kit)?;
        let field = Field::new((0.0, 0.0), (w, h), crate::say("Type to find a window", "Escribe para buscar una ventana"), accent::LIVE, kit)?;
        glass.hold(field.line.visual())?;
        Ok(Search { field, glass })
    }
}

impl Said {
    /// In the middle of `room`: a sign, `what`, and what can be done about it.
    pub(super) fn new(sign: &str, what: &'static str, besides: &str, room: Cell, kit: &Kit) -> Result<Said> {
        let (scale, dim) = (kit.bar.screen.scale, &kit.bar.dim);
        let (big, title) = (Text::glyphs(kit.painter, 28.0 * scale, Color { A: 200, ..WHITE })?, Text::new(kit.painter, 16.0 * scale, 600, WHITE)?);
        let ((sw, sh), (tw, th), (bw, bh)) = (big.measure(sign)?, title.measure(what)?, dim.measure(besides)?);
        let (around, [one, two]) = ((kit.px(SAID.0), kit.px(SAID.1)), [14.0, 4.0].map(|v| kit.px(v)));
        let (w, h) = (tw.max(bw) + 2.0 * around.0, sh + one + th + two + bh + 2.0 * around.1);
        let page = Surface::new(kit.painter, w as u32, h as u32)?;
        let middle = |wide: f32| ((w - wide) / 2.0).round();
        page.paint(|dc| {
            big.draw(dc, sign, middle(sw), around.1, f32::MAX)?;
            title.draw(dc, what, middle(tw), around.1 + sh + one, f32::MAX)?;
            dim.draw(dc, besides, middle(bw), around.1 + sh + one + th + two, f32::MAX)
        })?;
        let glass = pane(Shape { x: (room.x + (room.w - w) / 2.0).round(), y: (room.y + (room.h - h) / 2.0).round(), w, h, r: kit.bar.round(24.0) }, kit)?;
        glass.hold(page.visual())?;
        Ok(Said { what, _page: page, glass })
    }
}
