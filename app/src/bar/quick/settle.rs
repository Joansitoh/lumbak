//! The panel laid out again takes its place: what is new comes in, what has gone fades out, and the rest slide there.
use super::*;

/// The panel as it is laid out again, for `Bar::quick_settle`: the pieces that go, those there are, and what gave its place to others; what can
/// be clicked; how high it is, without the month and with it; and how far to a side the small tiles and those there are to add have turned.
pub(super) struct Told {
    pub(super) old: Vec<Part>,
    pub(super) parts: Vec<Part>,
    pub(super) signs: Vec<Surface>,
    pub(super) spots: Vec<(Shape, Spot)>,
    pub(super) own: f32,
    pub(super) high: f32,
    pub(super) turned: f32,
    pub(super) racked: f32,
    /// The foot has something else than the battery.
    pub(super) busy: bool,
}

impl Bar {
    /// All that was laid goes to its place, with the glass if it is another size.
    pub(super) fn quick_settle(&mut self, told: Told) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let shows = self.open == Some(Panel::Quick);
        let Told { mut old, mut parts, signs, spots, own, high, turned, racked, busy } = told;
        let hand = self.quick.taken.as_ref().filter(|taken| taken.moves).map(|taken| (taken.tile, taken.at, taken.grip));
        let in_hand = |key: &Key| hand.is_some_and(|(tile, ..)| key.tile() == Some(tile));
        let was = self.quick.size.1;
        let (grows, wide) = (high > was, px(self.quick_wide()));
        let same = (wide, high) == self.quick.size;
        let moves = !same || parts.iter().any(|p| !p.new && !in_hand(&p.key) && p.up != high - p.at.y);
        self.quick.size = (wide, high);
        let soft = self.soft();
        self.quick.spots = spots.into_iter().map(|(at, spot)| (crate::bar::main_pill::home::softened(at, soft), spot)).collect();
        // (Not at each step of a slider: it cuts the window's region again.)
        if shows && moves {
            self.lay()?;
        }
        // (One in the hand is held by the same point of it, never past the panel's sides: where that is now.)
        if let Some((_, (x, y), grip)) = hand {
            let panel = self.panel_at(Panel::Quick);
            for p in parts.iter_mut().filter(|p| in_hand(&p.key)) {
                let Inside::Tile(dress) = &p.inside else { continue };
                let along = |at: f32, from: f32, grip: f32, own: f32, most: f32| (at - from - grip * own).round().clamp(0.0, (most - own).max(0.0));
                p.at.x = along(x, panel.x, grip.0, p.at.w, wide) - dress.own.x;
                p.at.y = along(y, panel.y, grip.1, p.at.h, high) - dress.own.y;
            }
        }
        // (The glass's own when it moves too. When it doesn't, one of now: its last one is of another moment.)
        let swing = if same { Swing::alone() } else { self.glass_of(Panel::Quick).swing() };
        self.quick.stand.tall(high, shows.then_some(swing))?;
        self.quick.stand.widen(wide, shows.then_some(swing))?;
        let anew = self.lay_month(own, high, shows.then_some(swing))?;
        // Into a subview, or back: one leaves to a side as the other comes from the other.
        let from = std::mem::replace(&mut self.quick.viewed, self.quick.view);
        let aside = match self.quick.view {
            now if !shows || now == from => 0.0,
            Some(_) => px(subview::SLIDES),
            None => -px(subview::SLIDES),
        };
        // (What is in both, the sign and the name of its tile, goes from one to the other, if the tile is there.)
        let of = match self.quick.view.or(from) {
            Some(Tile::Keys) => self.quick.desk.of,
            of => of,
        };
        let goes = aside != 0.0 && subview::tile(if aside > 0.0 { &old } else { &parts }, of).is_some();
        let rides = |key: &Key| goes && subview::rides(key, of);
        if aside != 0.0 {
            self.quick.came = Some(Instant::now());
        }
        let unseen = self.quick.unseen();
        for p in &mut parts {
            p.up = high - p.at.y;
            if !shows || p.new || unseen && !matches!(p.key, Key::Sign(..) | Key::Title(..)) {
                p.piece.put(p.at.x, p.up)?;
                // (Where it hangs the foot they count from is on its way: a new one by the top is where it is to be all along, and doesn't go with it.)
                if shows && p.new && !unseen && !same && self.screen.hangs() && p.at.y < high / 2.0 {
                    p.piece.put(p.at.x, was - p.at.y)?;
                    p.piece.go(p.at.x, p.up, swing)?;
                }
            } else if in_hand(&p.key) {
                // (Only at the top is it the panel's foot that moves as it grows.)
                self.quick.stand.hold(&p.piece, p.at.x, p.up, self.screen.edge == Edge::Top)?;
            } else {
                p.piece.go(p.at.x, p.up, swing)?;
            }
            if let Inside::Tile(dress) = &p.inside {
                dress.settle((shows && !p.new).then_some(swing))?;
            }
            if shows && p.new {
                if !rides(&p.key) {
                    self.comes_in(p, aside, (turned, racked), grows)?;
                }
            }
        }
        if aside != 0.0 {
            if self.screen.hangs() {
                // (They count from the foot, which is what moves here: they leave from where they are.)
                for p in &mut old {
                    p.up += high - was;
                    p.piece.go(p.at.x, p.up, swing)?;
                }
            }
            for p in old.iter().filter(|p| !rides(&p.key)) {
                p.piece.surface.exit(-aside, 0.0)?;
                leave_in(p.piece.surface.visual(), subview::GOES)?;
            }
            if goes {
                subview::travel(&self.quick.stand, &old, &parts, of, swing)?;
            }
        }
        if shows {
            self.unpanel(false)?;
        }
        // The light is over everything; and it goes out if what it was on is no longer there.
        if anew || aside != 0.0 || parts.iter().any(|p| p.new) {
            self.quick.light_over()?;
        }
        self.quick.relight()?;
        self.quick.held = self.quick.held.filter(|h| self.quick.spots.iter().any(|(_, spot)| *spot == h.spot));
        let anew = parts.iter().any(|p| p.new);
        self.quick.parts = parts;
        if let Some((tile, ..)) = hand.filter(|_| anew) {
            self.quick.raise(tile)?;
        }
        for sign in signs {
            self.bin(sign);
        }
        for p in old.into_iter().filter(|_| shows) {
            if aside == 0.0 {
                self.goes_out(&p, (turned, racked), busy)?;
            }
            self.bin(p);
        }
        Ok(())
    }

    /// A piece that wasn't there comes: from the side the other view left, or as each does.
    fn comes_in(&self, p: &Part, aside: f32, (turned, racked): (f32, f32), grows: bool) -> Result<()> {
        let (px, way, surface) = (|v: f32| self.px(v), self.px(12.0), &p.piece.surface);
        match p.key {
            _ if aside != 0.0 => surface.enter_after(subview::GOES, aside, 0.0),
            // These take the place of another.
            Key::Power | Key::Cancel | Key::Sign(..) | Key::Title(..) => surface.enter(0.0, 0.0),
            Key::Offer(_, None) => surface.enter(0.0, 0.0),
            // The ways of leaving come one after another out of their button's side, and what they
            // took the place of comes back from its own.
            Key::Way(i) => surface.enter_after(70 + 30 * i as u32, way, 0.0),
            Key::Battery(..) | Key::Theme(_) => surface.enter_after(70, -way, 0.0),
            // (With its tile, wherever that comes from.)
            Key::Cross(_) => surface.enter_after(140, 0.0, 0.0),
            Key::Tile(_, Form::More) | Key::Add if racked != 0.0 => surface.enter_after(40, racked, 0.0),
            Key::Lock | Key::Gear | Key::Pencil | Key::Done | Key::Unkey => surface.enter_after(70, way, 0.0),
            // A page comes from its side.
            Key::Tile(_, Form::Small) if turned != 0.0 => surface.enter_after(40, turned, 0.0),
            // The rest need room: they wait until what is over them has mostly left it.
            _ => surface.enter_after(140, 0.0, self.edgeward(if grows { px(10.0) } else { -px(10.0) })),
        }
    }

    /// And one that isn't there now goes. (`busy`: the foot has something else than the battery.)
    fn goes_out(&self, p: &Part, (turned, racked): (f32, f32), busy: bool) -> Result<()> {
        let (way, surface) = (self.px(12.0), &p.piece.surface);
        match p.key {
            Key::Power | Key::Cancel | Key::Sign(..) | Key::Title(..) | Key::Offer(..) => surface.leave(),
            Key::Way(_) | Key::Lock | Key::Gear | Key::Pencil | Key::Done | Key::Unkey => surface.exit(way, 0.0),
            Key::Cross(_) => surface.leave(),
            Key::Tile(_, Form::More) if racked != 0.0 => surface.exit(-racked, 0.0),
            Key::Theme(_) => surface.exit(-way, 0.0),
            Key::Battery(..) if busy => surface.exit(-way, 0.0),
            Key::Battery(..) => surface.leave(),
            Key::Tile(_, Form::Small) if turned != 0.0 => surface.exit(-turned, 0.0),
            _ => surface.exit(0.0, self.edgeward(self.px(8.0))),
        }
    }
}
