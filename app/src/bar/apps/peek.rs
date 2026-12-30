//! The previews of an app's windows, or a name, over what the pointer is on; and a window looked at whole.
use crate::bar::*;

/// What is over the thing the pointer rests on: what it is in words (an app's name, the day over
/// the clock), or an app's windows as live pictures, each with its title. One glass for all: it
/// goes from one thing to the next, and what it holds changes in it.
pub(in crate::bar) struct Peek {
    pub(in crate::bar) on: Hit,
    /// None of them: the name alone.
    pub(in crate::bar) windows: Vec<isize>,
    /// What it says, with no windows.
    pub(in crate::bar) name: String,
    pub(in crate::bar) at: Shape,
    /// The card the pointer is on.
    pub(in crate::bar) hot: Option<usize>,
    /// The card whose volume the wheel moved from the app's icon: its controls show as if the pointer were on it, until it
    /// is on another.
    pub(in crate::bar) turned: Option<usize>,
    pub(in crate::bar) held: Held,
    pub(in crate::bar) glass: Glass,
    /// The window's title, by itself over its picture, in Windows Vista's look.
    pub(in crate::bar) said: Option<(Glass, Surface)>,
}

/// What a peek's glass holds, from the bottom: the light under the pointer's card, the words (the name, or
/// each card's title), the pictures, and what each card can be asked.
pub(in crate::bar) struct Held {
    pub(in crate::bar) light: Plate,
    pub(in crate::bar) words: Vec<Surface>,
    pub(in crate::bar) pictures: Vec<Thumb>,
    pub(in crate::bar) cards: Vec<peek_controls::Card>,
}

/// A window looked at whole: the monitor dimmed, and on that its live picture where the window is.
pub(in crate::bar) struct Gaze {
    pub(in crate::bar) of: isize,
    pub(in crate::bar) picture: Option<Thumb>,
    pub(in crate::bar) dim: Plate,
}

impl Bar {
    /// What has something over it (an app, or anything else that says what it is), and the windows
    /// shown as live pictures there (none: words alone).
    pub fn peeked(&self) -> Option<(Hit, &[isize])> {
        self.peek.as_ref().map(|p| (p.on, &p.windows[..]))
    }

    /// The windows whose previews are out have settled: their pictures are made again ([`Thumb::again`]). (One Windows no longer has a
    /// picture of keeps the one it had.)
    pub fn peek_again(&self) {
        self.peek.iter().flat_map(|p| &p.held.pictures).for_each(|p| _ = p.again());
    }

    /// Over `on` (what the pointer rests on, and what it is called): the `windows` of an app as
    /// live pictures, each with its title, or with none the words alone. Nothing: what is there
    /// goes back where it came from. From one thing to the next, and from the name to the
    /// pictures, the same glass goes there while what it held fades and what it holds now comes in.
    pub fn peek(&mut self, engine: &Engine, painter: &Painter, on: Option<(Hit, &str)>, windows: &[(isize, &str)]) -> Result<()> {
        // (With a button for each window: what it says whole, and only one's picture.)
        let whole = on.and_then(|on| self.whole_title(on.0));
        let (on, windows) = (on.map(|on| (on.0, whole.as_deref().unwrap_or(on.1))), if whole.is_some() && windows.len() > 1 { &[] } else { windows });
        if let (Some(_), Some(on), Some(p)) = (&whole, on, &self.peek)
            && windows.is_empty() && p.windows.is_empty() && (p.on, &p.name[..]) == on
        {
            return Ok(());
        }
        // (Where a name and the pictures are not of the same stuff, one goes and the other comes.)
        let (skin, kind) = (self.skin(), if windows.is_empty() { Kind::Name } else { Kind::Note });
        if skin.is_some_and(|s| s.aero()) && self.peek.as_ref().is_some_and(|p| p.windows.is_empty() != windows.is_empty()) {
            self.peek_away()?;
        }
        let Some((on, name)) = on else {
            self.peek_away()?;
            return self.lay();
        };
        let mut before = self.peek.take();
        if let Some((glass, word)) = before.as_mut().and_then(|p| p.said.take()) {
            glass.fade(0.0)?;
            self.bin((glass, word));
        }
        let ((card, around), title) = (self.cards(), self.px(skin.map_or(NAME, |s| s.title)));
        // (On a flat bar a name and the previews may be of another colour each, and so what is written on them.)
        let word = self.flat.as_ref().map(|f| f.word.tinted(self.ink(kind)));
        let (face, dim) = word.as_ref().map_or((&self.face, &self.dim), |word| (word, word));
        let said = face.measure(name)?;
        // Four cards to a row at most. The name: a pill as wide as it is long, within reason; one of several lines
        // (a tray icon's may be) as high as they are, and less round.
        let round = |bar: &Bar, whole: f32| if bar.flat() { bar.curve(kind) } else { bar.corner(bar.px(whole)) };
        let (w, h, r) = match windows.len() {
            0 => (said.0.min(self.px(280.0)) + self.px(22.0), if name.contains('\n') { said.1 + self.px(10.0) } else { self.px(skin.map_or(26.0, |s| s.name)) }, round(self, 13.0)),
            n => (2.0 * around + card.0 * n.min(4) as f32, 2.0 * around + card.1 * n.div_ceil(4) as f32, round(self, 24.0)),
        };
        let at = self.peek_at(on, (w, h, r));
        let place = |i: usize| self.card_place(i);
        let mut words = Vec::new();
        if windows.is_empty() {
            let word = Surface::new(painter, w as u32, h as u32)?;
            word.paint(|dc| face.draw(dc, name, self.px(11.0), ((h - said.1) / 2.0).round(), w - self.px(22.0)))?;
            words.push(word);
        }
        // (Each title by itself: those left close in when a window closes.)
        for (i, (_, title_of)) in windows.iter().enumerate() {
            let word = Surface::new(painter, card.0 as u32, title as u32)?;
            // (Over the picture it is by itself, further down.)
            word.paint(|dc| if whole.is_some() { Ok(()) } else {
                let th = dim.measure(title_of)?.1;
                // (Windows 10 has the app's icon before each.)
                let icon = match (&self.flat, on) {
                    (Some(f), Hit::App(n)) => f.icons.get(n).and_then(Option::as_ref),
                    (Some(_), Hit::Inside(n)) => self.folder_small(n),
                    _ => None,
                };
                let mut before = self.px(10.0);
                if let Some(p) = icon {
                    picture(dc, &p.bgra, (p.w, p.h), (before, ((title - p.h as f32) / 2.0).round()), (p.w as f32, p.h as f32))?;
                    before += self.px(SMALL + 8.0);
                }
                dim.draw(dc, title_of, before, ((title - th) / 2.0).round(), card.0 - before - self.px(10.0) - self.cross_room())
            })?;
            word.place(place(i).0, place(i).1)?;
            words.push(word);
        }
        // A window Windows has no picture of is a card with its title only.
        let inset = self.px(peek_controls::INSET);
        let pictures: Vec<Thumb> = windows
            .iter()
            .enumerate()
            .filter_map(|(i, (window, _))| {
                let (x, y) = place(i);
                Thumb::new(engine, &self.screen, *window, Shape { x: x + inset, y: y + title, w: card.0 - 2.0 * inset, h: card.1 - title - inset, r: self.round(9.0) }).ok()
            })
            .collect();
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: self.round(16.0) }, Color { A: if self.flat() { 9 } else { 28 }, ..WHITE })?;
        light.visual().SetOpacity(0.0)?;
        let light = if self.windows81() { self.card_plate(light)? } else { light };
        let (glass, way) = match before {
            // The glass that is there: what it held fades in it. The words come from the side it
            // is going to.
            Some(Peek { glass, held, on: was, windows: had, .. }) => {
                // (From a name to previews: on a flat bar they may not be of the same colour.)
                let other = self.plain(if had.is_empty() { Kind::Name } else { Kind::Note });
                if other != self.plain(kind) {
                    glass.tint(self.plain(kind))?;
                }
                held.words.iter().try_for_each(Surface::leave)?;
                held.cards.iter().try_for_each(peek_controls::Card::leave)?;
                held.light.fade(0.0)?;
                held.pictures.iter().try_for_each(|p| p.fade(None, 0.0))?;
                self.bin(held);
                (glass, self.pair((self.px(14.0) * (self.middle(on) - self.middle(was)).clamp(-1.0, 1.0), 0.0)))
            }
            None => {
                let glass = self.pane(engine, self.peek_from(on, at), TINT, kind)?;
                if self.flat() {
                    glass.appear()?;
                }
                (glass, self.screen.edge.towards(self.px(6.0)))
            }
        };
        glass.hold(light.visual())?;
        words.iter().try_for_each(|w| glass.hold(w.visual()))?;
        for p in &pictures {
            glass.hold(p.visual())?;
            p.fade(Some(0.0), 1.0)?;
        }
        words.iter().try_for_each(|w| w.enter(way.0, way.1))?;
        let cards = self.new_cards(painter, &glass, windows.len())?;
        glass.go(at)?;
        let said = match &whole {
            Some(title) if !windows.is_empty() => Some(self.said_over(engine, painter, title, at)?),
            _ => None,
        };
        self.peek = Some(Peek { said, on, windows: windows.iter().map(|w| w.0).collect(), name: name.to_string(), at, hot: None, turned: None, held: Held { light, words, pictures, cards }, glass });
        self.lay()
    }

    /// The words that are up say this now, where they are: what they are of has changed under the pointer (the volume, by the wheel).
    pub fn reword(&mut self, name: &str) -> Result<()> {
        let Some(mut peek) = self.peek.take_if(|p| p.windows.is_empty() && p.name != name) else { return Ok(()) };
        let face = self.flat.as_ref().map_or_else(|| self.face.clone(), |f| f.word.tinted(self.ink(Kind::Name)));
        let (wide, high) = face.measure(name)?;
        let size = (wide.min(self.px(280.0)) + self.px(22.0), peek.at.h, peek.at.r);
        if let Some(word) = peek.held.words.first_mut() {
            word.resize(size.0 as u32, size.1 as u32)?;
            word.paint(|dc| face.draw(dc, name, self.px(11.0), ((size.1 - high) / 2.0).round(), size.0 - self.px(22.0)))?;
        }
        peek.name = name.to_string();
        peek.at = self.peek_at(peek.on, size);
        peek.glass.go(peek.at)?;
        self.peek = Some(peek);
        self.lay()
    }

    /// What is over something goes back where it came from.
    pub(in crate::bar) fn peek_away(&mut self) -> Result<()> {
        let Some(p) = self.peek.take() else { return Ok(()) };
        p.glass.go(self.peek_from(p.on, p.at))?;
        p.glass.fade(0.0)?;
        p.said.iter().try_for_each(|(glass, _)| glass.fade(0.0))?;
        self.bin(p);
        Ok(())
    }

    /// What it comes out of beside `on`: the apps, but for what is in something that came out of the bar.
    fn peek_over(&self, on: Hit) -> Shape {
        let apps = self.shapes()[2];
        match on {
            // (What is in the drawer has the words over it, there; and a panel's button, over its panel, or under the
            // button itself where the panel hangs: over it there is only the edge of the screen.)
            Hit::Tray(_) | Hit::Choice(_) => self.drawer_box(on).map_or(apps, |cell| {
                let (x, y) = self.pair((0.0, self.px(4.0)));
                Shape { x: cell.x + x, y: cell.y + y, w: cell.w - 2.0 * x, h: cell.h - 2.0 * y, ..cell }
            }),
            Hit::Tasks | Hit::Again | Hit::Bluetooth => match self.head_button() {
                Some((widget, _)) if self.screen.edge != Edge::Top => self.panel_at(Panel::Widget(widget)),
                Some((_, button)) => button,
                None => apps,
            },
            Hit::Inside(_) => self.folder_at().unwrap_or(apps),
            Hit::Home(Spot::Own) => self.own_place().unwrap_or(apps),
            Hit::Home(spot) => self.block_spot(spot).or_else(|| self.home_spot(spot)).unwrap_or(apps),
            Hit::Quick(..) | Hit::Found(_) | Hit::Choose(_) => self.sign_at(on).unwrap_or(apps),
            Hit::Lumbi(key) => self.lumbi_key(key).unwrap_or(apps),
            _ if self.is_dock() => self.dock_box(0.0),
            _ => apps,
        }
    }

    /// What it is born as and goes back to: a drop on the thing. (A flat one comes a little up, there.)
    fn peek_from(&self, on: Hit, at: Shape) -> Shape {
        if self.flat() {
            return self.low(at, flat::UP_LITTLE);
        }
        let (w, h) = (self.px(self.slot()), self.px(24.0));
        if self.floats() {
            let over = self.peek_over(on);
            return Shape { x: self.middle(on) - w / 2.0, y: over.y - self.above() - h, w, h, r: self.corner(h / 2.0) };
        }
        self.screen.turn(Shape { x: self.middle(on) - w / 2.0, y: self.screen.lay(self.peek_over(on)).y - self.above() - h, w, h, r: self.corner(h / 2.0) })
    }

    /// Where one of that size and corners goes for `on`: beside what it comes out of, over the middle of the thing; or at a
    /// side of an open folder with no room there.
    pub(in crate::bar) fn peek_at(&self, on: Hit, (w, h, r): (f32, f32, f32)) -> Shape {
        let (edge, over) = (self.skin().map_or(self.apart_by(8.0), |s| self.px(s.gap)), self.peek_over(on));
        let at = Shape { r, ..self.beside(over, self.above(), self.middle(on), (w, h), edge) };
        let there = self.screen.lay(at);
        match on {
            Hit::Inside(n) if there.y < edge || there.y + there.h > self.screen.deep() - edge => {
                // (At a side, x for y and back.)
                let swap = |s: Shape| {
                    let ((x, y), (w, h)) = (self.pair((s.x, s.y)), self.pair((s.w, s.h)));
                    Shape { x, y, w, h, ..s }
                };
                swap(folders::aside(swap(at), swap(over), swap(self.folder_cell(n).unwrap_or(over)), self.above(), (self.screen.long(), self.screen.deep()), edge))
            }
            // (Over it, whatever a free one hangs from; but that may be at the top of the screen.)
            _ if self.floats() => {
                let up = over.y - self.above() - h;
                Shape { y: if up < edge { over.y + over.h + self.above() } else { up }, ..at }
            }
            _ => at,
        }
    }

    /// A window's card among the live pictures, and what is around them all.
    pub(in crate::bar) fn cards(&self) -> ((f32, f32), f32) {
        let (card, around) = self.skin().map_or((CARD, self.apart_by(AROUND)), |s| (s.card, self.px(s.around)));
        ((self.px(card.0), self.px(card.1)), around)
    }

    /// Whether something covers this monitor, bar or no bar: a window looked at whole, a picture in
    /// the air, or the switcher.
    pub fn gazing(&self) -> bool {
        self.gaze.is_some() || self.flying.is_some() || self.lent
    }

    /// The window switcher comes to this monitor, or has done with it. Its windows are there for it, over
    /// everything and taking the pointer anywhere on the monitor, also with the bar out of the way. `docked`: it comes
    /// out of the bar.
    pub fn lend(&mut self, on: bool, docked: bool) -> Result<()> {
        (self.lent, self.docked) = (on, docked);
        if on {
            self.screen.show(true);
        }
        // (Otherwise as `settle` leaves it: the bar's own pointer, or the edge that calls it.)
        let edge = self.edge(&self.shapes())[0] != RECT::default();
        self.screen.listen(on || !self.out() || edge || self.only_card());
        self.lay()
    }

    /// Look at a window whole (it, and its box in screen px, which is on this monitor): the rest is
    /// dimmed and its live picture shown where the window is, under the bar. None: no more. From
    /// one window to another the dark stays and the pictures change through each other.
    pub fn gaze(&mut self, engine: &Engine, painter: &Painter, window: Option<(isize, RECT)>) -> Result<()> {
        if self.is_tab() {
            return Ok(()); // (its bar shows it)
        }
        if self.gaze.as_ref().map(|g| g.of) == window.map(|w| w.0) {
            return Ok(());
        }
        let before = self.gaze.take();
        let Some((of, at)) = window else {
            if let Some(g) = before {
                g.dim.fade(0.0)?; // and the picture with it: it is on the dark
                self.bin(g);
            }
            return Ok(());
        };
        let screen = self.screen.rect;
        let dim = match before {
            Some(Gaze { picture, dim, .. }) => {
                picture.iter().try_for_each(|p| p.fade(None, 0.0))?;
                self.bin(picture);
                dim
            }
            None => {
                let all = Shape { x: 0.0, y: 0.0, w: (screen.right - screen.left) as f32, h: (screen.bottom - screen.top) as f32, r: 0.0 };
                let dim = Plate::new(painter, all, Color { A: 120, R: 0, G: 0, B: 0 })?;
                dim.visual().SetOpacity(0.0)?;
                self.screen.under(dim.visual())?;
                dim.fade(1.0)?;
                dim
            }
        };
        // One Windows has no picture of: the dark alone.
        let at = Shape { x: (at.left - screen.left) as f32, y: (at.top - screen.top) as f32, w: (at.right - at.left) as f32, h: (at.bottom - at.top) as f32, r: 0.0 };
        let picture = Thumb::new(engine, &self.screen, of, at).ok();
        if let Some(p) = &picture {
            dim.visual().Children()?.InsertAtTop(p.visual())?;
            p.fade(Some(0.0), 1.0)?;
        }
        self.gaze = Some(Gaze { of, picture, dim });
        Ok(())
    }

    /// The window's card there, among the live pictures that are out.
    pub(in crate::bar) fn hit_peek(&self, x: f32, y: f32) -> Option<Hit> {
        let p = self.peek.as_ref().filter(|p| !p.windows.is_empty() && x >= p.at.x && x < p.at.x + p.at.w && y >= p.at.y && y < p.at.y + p.at.h)?;
        let (card, around) = self.cards();
        let (column, row) = (((x - p.at.x - around) / card.0).floor(), ((y - p.at.y - around) / card.1).floor());
        let i = (row.max(0.0) * 4.0 + column.clamp(0.0, 3.0)) as usize;
        Some(Hit::Peek(i.min(p.windows.len() - 1)))
    }
}
