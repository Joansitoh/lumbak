//! A window in the view: its picture on its way, its title, its icon and its cross.
use super::*;

pub(super) struct Window {
    pub(super) window: isize,
    /// Its table.
    pub(super) on: usize,
    /// Where it is on its monitor.
    pub(super) home: Shape,
    pub(super) minimized: bool,
    /// None: the search leaves it out.
    pub(super) place: Option<Place>,
    pub(super) face: Option<Flight>,
    /// Its picture is made for the size it has there.
    pub(super) fine: bool,
    pub(super) label: Option<Label>,
}

/// A window's icon and title and, if Windows has no picture of it, its big icon on a plate. All of it counts from the middle of its cell, at the
/// top of its name, and that is what travels: it is always right under its picture, that goes on the same springs.
pub(super) struct Label {
    pub(super) words: Surface,
    pub(super) plate: Option<(Plate, Surface)>,
    pub(super) title: String,
    pub(super) way: Flight,
    _corner: Surface,
}

pub(super) fn live(window: isize, home: Shape, kit: &Kit) -> Result<Flight> {
    #[cfg(test)]
    return tests::drawn(window, home, kit);
    #[cfg(not(test))]
    Flight::window(kit.engine, &kit.bar.screen, window, home)
}

/// The wallpaper in small. (What it gives is to be kept.)
pub(super) fn small_wall(mini: &Mini, kit: &Kit) -> Result<Option<Surface>> {
    #[cfg(test)]
    return tests::small_wall(mini, kit);
    #[cfg(not(test))]
    {
        _ = mini.wall(&kit.bar.screen); // (with none to be had, the ground stays)
        Ok(None)
    }
}

/// A window in small, in the same way.
pub(super) fn small_window(mini: &Mini, window: isize, at: Shape, kit: &Kit) -> Result<Option<Surface>> {
    #[cfg(test)]
    return tests::small_window(mini, window, at, kit);
    #[cfg(not(test))]
    {
        _ = mini.window(window, at); // (nor one of a window that has none: its icon stays)
        _ = kit;
        Ok(None)
    }
}

/// A window's icon and title, in the middle under its picture and on something dark of their own.
pub(super) fn title(words: &Surface, card: &Card, kit: &mut Kit) -> Result<()> {
    let ((w, h), side, tag, [ends, between]) = (words.size(), kit.px(ICON), kit.px(TAG), [ENDS, BETWEEN].map(|v| kit.px(v)));
    let (w, h, label) = (w as f32, h as f32, kit.bar.dim.tinted(WHITE));
    let besides = 2.0 * ends + side + between;
    let most = w - 2.0 * kit.px(plan::INSET) - besides;
    let (wide, high) = label.measure(&card.title)?;
    let wide = wide.min(most).max(0.0);
    let at = Shape { x: ((w - wide - besides) / 2.0).round(), y: ((h - tag) / 2.0).round(), w: wide + besides, h: tag, r: kit.bar.round(TAG / 2.0) };
    let ground = kit.painter.dyed(PANE);
    let icon = kit.icons.get(&card.app, side as u32);
    words.paint(|dc| {
        fill(dc, at, Color { A: ground.A.max(INK), ..ground })?;
        emblem(dc, icon, &card.app, (at.x + ends, at.y + ((tag - side) / 2.0).round()), side, &kit.bar.letter)?;
        label.draw(dc, &card.title, at.x + ends + side + between, at.y + ((tag - high) / 2.0).round(), wide)
    })
}

pub(super) fn big(icon: &Surface, card: &Card, kit: &mut Kit) -> Result<()> {
    let side = icon.size().0;
    let low = (side as f32) < kit.px(BIG * 0.6);
    let image = kit.icons.get(&card.app, kit.px(BIG) as u32);
    let letter = if low { &kit.bar.letter } else { &kit.bar.big };
    icon.paint(|dc| emblem(dc, image, &card.app, (0.0, 0.0), side as f32, letter))
}

/// Where a window's X is: in the corner of its picture, as its own is; or of its cell, on that corner, if it would cover much of a small one.
pub(super) fn cross_at(place: Place, kit: &Kit) -> Shape {
    let (side, off, p, cell) = (kit.px(BADGE), kit.px(IN), place.picture, place.cell);
    let (x, y) = if p.w < 4.0 * side || p.h < 2.5 * side { (cell.x + cell.w - (side * 0.7).round(), cell.y - (side * 0.3).round()) } else { (p.x + p.w - side - off, p.y + off) };
    Shape { x, y, w: side, h: side, r: 0.0 }
}

impl Window {
    /// Of that table, with its picture right over it and under those there are; or, one that has just opened (`comes`), over them.
    pub(super) fn new(w: &Win, on: usize, home: Shape, table: &Table, comes: bool, kit: &Kit) -> Result<Window> {
        let face = if w.minimized { None } else { live(w.hwnd, home, kit).ok() };
        if let Some(face) = &face {
            let faces = table.faces.visual().Children()?;
            if comes {
                faces.InsertAtTop(face.visual())?;
                face.show(Some(0.0), 1.0, 120)?;
            } else {
                faces.InsertAtBottom(face.visual())?;
            }
        }
        Ok(Window { window: w.hwnd, on, home, minimized: w.minimized, place: None, face, fine: false, label: None })
    }

    /// With all there is of it.
    pub(super) fn fade(&self, opacity: f32) -> Result<()> {
        self.face.as_ref().map_or(Ok(()), |face| face.show(None, opacity, 120))?;
        self.label.as_ref().map_or(Ok(()), |label| label.way.show(None, opacity, 120))
    }

    /// Its name is seen only while it is the one chosen, if there is a picture of it: as macOS has it.
    pub(super) fn told(&self, chosen: bool) -> Result<()> {
        self.label.as_ref().filter(|label| label.plate.is_none()).map_or(Ok(()), |label| label.way.show(None, if chosen { 1.0 } else { 0.0 }, 120))
    }

    /// What there is of it in the hand: its picture; or, with none, its plate and its name.
    pub(super) fn flight(&self) -> Option<&Flight> {
        self.face.as_ref().or(self.label.as_ref().map(|label| &label.way))
    }

    /// Its picture goes to `at`.
    pub(super) fn fly(&self, at: Shape, kit: &Kit, swing: (f32, f32)) -> Result<()> {
        let swing = Swing::like(swing);
        match (&self.face, &self.label, self.place) {
            (Some(face), ..) => face.go(at, swing),
            // (Its name goes with it, as small.)
            (None, Some(label), Some(place)) => {
                let (from, by) = (plate_at(place, kit), at.w / place.picture.w);
                label.way.go(Shape { x: at.x - from.x * by, y: at.y - from.y * by, w: by, h: by, r: 0.0 }, swing)
            }
            _ => Ok(()),
        }
    }

    /// Its icon and title, with the plate if it is to have one, in its cell.
    pub(super) fn label(&self, card: &Card, place: Place, kit: &mut Kit) -> Result<Label> {
        let (cell, picture) = (place.cell, place.picture);
        let corner = Surface::new(kit.painter, 1, 1)?;
        let way = Flight::carry(kit.painter, corner.visual(), foot(cell, kit))?;
        let (inside, words) = (corner.visual().Children()?, Surface::new(kit.painter, cell.w as u32, kit.px(plan::NAME) as u32)?);
        title(&words, card, kit)?;
        words.place(-(cell.w / 2.0).round(), 0.0)?;
        inside.InsertAtTop(words.visual())?;
        let plate = if self.face.is_none() {
            // It grows the last bit in its place.
            let at = plate_at(place, kit);
            let by = |v: f32| (v * 0.04).round();
            let plate = Plate::new(kit.painter, Shape { x: at.x + by(at.w), y: at.y + by(at.h), w: at.w - 2.0 * by(at.w), h: at.h - 2.0 * by(at.h), r: at.r }, PLATE)?;
            plate.edge(kit.px(1.0), Color { A: 40, ..WHITE })?;
            plate.go_as(at, Swing::like(TRAVEL))?;
            let side = kit.px(BIG).min((picture.w * 0.6).round()).min((picture.h * 0.6).round()).max(1.0);
            let icon = Surface::new(kit.painter, side as u32, side as u32)?;
            big(&icon, card, kit)?;
            let (x, y) = middle_of(at, &icon);
            icon.place(x, y)?;
            inside.InsertAtTop(plate.visual())?;
            inside.InsertAtTop(icon.visual())?;
            Some((plate, icon))
        } else {
            None
        };
        if plate.is_some() || !kit.bar.is_menu() { way.show(Some(0.0), 1.0, 160)? } else { way.show(Some(0.0), 0.0, 1)? }
        Ok(Label { words, plate, title: card.title.clone(), way, _corner: corner })
    }

    /// It goes to `place`, or fades where it is. `dressed`: with a picture made for the size it has there.
    pub(super) fn send(&mut self, card: Option<&Card>, place: Option<Place>, kit: &mut Kit) -> Result<()> {
        let was = std::mem::replace(&mut self.place, place);
        let (Some(to), Some(card)) = (place, card) else {
            return if was.is_some() { self.fade(0.0) } else { Ok(()) };
        };
        let (swing, p) = (Swing::like(TRAVEL), to.picture);
        if let Some(face) = &self.face {
            let r = kit.bar.round(PICTURE);
            if self.label.is_some() && (face.to().w, face.to().h) != (p.w, p.h) {
                self.fine = false;
            }
            face.go(shape(p, r), swing)?;
        }
        if let Some(label) = &mut self.label {
            label.way.go(foot(to.cell, kit), swing)?;
            if label.words.size().0 != to.cell.w as u32 || label.title != card.title {
                let words = Surface::new(kit.painter, to.cell.w as u32, kit.px(plan::NAME) as u32)?;
                title(&words, card, kit)?;
                words.place(-(to.cell.w / 2.0).round(), 0.0)?;
                label.words.visual().Parent()?.Children()?.InsertAtTop(words.visual())?;
                words.cross(&label.words, CROSS)?;
                label.title = card.title.clone();
                kit.bar.bin(std::mem::replace(&mut label.words, words));
            }
            if let Some((plate, icon)) = &label.plate {
                let at = plate_at(to, kit);
                plate.go_as(at, swing)?;
                let (x, y) = middle_of(at, icon);
                icon.slide_as(x, y, swing)?;
            }
        }
        if was.is_none() { self.fade(1.0) } else { Ok(()) }
    }
}

/// Where a name counts from: the middle of its cell, and its own top.
pub(super) fn foot(cell: Cell, kit: &Kit) -> Shape {
    Shape { x: cell.x + (cell.w / 2.0).round(), y: cell.y + cell.h - kit.px(plan::NAME), w: 1.0, h: 1.0, r: 0.0 }
}

/// Where a window's plate is from there; and an icon in the middle of it.
fn plate_at(place: Place, kit: &Kit) -> Shape {
    let (from, p) = (foot(place.cell, kit), place.picture);
    Shape { x: p.x - from.x, y: p.y - from.y, w: p.w, h: p.h, r: kit.bar.round(PICTURE) }
}

fn middle_of(at: Shape, icon: &Surface) -> (f32, f32) {
    let side = icon.size().0 as f32;
    (at.x + ((at.w - side) / 2.0).round(), at.y + ((at.h - side) / 2.0).round())
}
