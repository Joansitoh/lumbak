//! The card of what is playing where several programs have something to play: it shows one of them, a dot for each says which, and one goes to
//! another by the wheel, by a dot, or by dragging the card. All that is on it is on a face, and the faces stand side by side on a strip that
//! goes across under the card's edges: one spring of the compositor's moves them all, and what was painted stays as it is. And the light
//! its cover gives, over the ground of the card.
use crate::bar::main_pill::cover::Art;
use crate::bar::main_pill::home::{Home, Key, Part, Told, Way, on_card};
use crate::bar::*;
use lumbak_compose::{Piece, Stand, Swing, Veil};
use lumbak_core::cover::{Rgb, main_colours};
use lumbak_core::pill::Track;
use lumbak_core::played::Played;
use lumbak_core::sources;
use lumbak_core::tint;
use std::time::{Duration, Instant};

/// What one of them plays, whole.
#[derive(Clone)]
pub struct Song {
    pub track: Track,
    pub cover: Option<Arc<Icon>>,
    pub played: Option<Played>,
    /// And what only the big player says of it.
    pub more: player::Now,
}

/// All that have something to play, by their numbers; which of them shows; and the one before and the one after it, once they are read.
#[derive(Clone, Default)]
pub struct Among {
    pub ids: Vec<u32>,
    pub at: usize,
    pub sides: [Option<Song>; 2],
}

impl Among {
    /// The one that shows, or 0: nobody knows which it is.
    pub fn id(&self) -> u32 {
        self.ids.get(self.at).copied().unwrap_or(0)
    }
}

/// A dot, how high what answers around it is, and from the middle of one to the next.
const DOT: f32 = 5.0;
const AROUND: f32 = 14.0;
const NEXT: f32 = 11.0;
/// How far the pointer goes with the button down before the card goes with it; how much of its way it follows where there is no other;
/// and how old what it did last can be to say how fast it goes.
const PULLS: f32 = 4.0;
const HARD: f32 = 0.22;
const RECENT: Duration = Duration::from_millis(80);

/// The way it goes from one to another: with hardly a swing past.
fn slides() -> Swing {
    Swing::like((0.94, 0.052))
}

// ---- The light of its cover

/// What that colour gives as light: the same hue, a dark one brighter, and no lighter than white words can be read on.
fn light((r, g, b): Rgb) -> Rgb {
    const LEAST: f32 = 170.0;
    let times = (LEAST / f32::from(r.max(g).max(b).max(1))).clamp(1.0, 4.0);
    let [r, g, b] = tint::ground([r, g, b].map(|v| (f32::from(v) * times) as u8));
    (r, g, b)
}

/// The light of a cover over a ground: its main colour from the cover's side, and the other past it.
pub(in crate::bar) struct Glow {
    veils: [Veil; 2],
    colours: [Rgb; 2],
    of: Option<Art>,
}

impl Glow {
    pub fn on(painter: &Painter, ground: &Plate) -> Result<Self> {
        let inside = ground.within()?;
        let veil = |much: &[(f32, f32)]| -> Result<Veil> {
            let veil = Veil::across(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, Color::default(), much)?;
            veil.fills()?;
            inside.Children()?.InsertAtTop(veil.visual())?;
            Ok(veil)
        };
        Ok(Glow { veils: [veil(&[(0.0, 1.0), (0.22, 0.94), (0.5, 0.55), (0.8, 0.16), (1.0, 0.04)])?, veil(&[(0.0, 0.0), (0.25, 0.1), (0.6, 0.62), (0.85, 0.42), (1.0, 0.3)])?], colours: [(0, 0, 0); 2], of: None })
    }

    /// It is the light of that one now, whose app's icon that is.
    pub fn takes(&mut self, art: Art, icon: Option<&Icon>) -> Result<()> {
        if self.of.as_ref() == Some(&art) {
            return Ok(());
        }
        let colours = match &art {
            Art::Picture(p) => main_colours(&p.bgra),
            Art::App(_) => icon.and_then(|icon| main_colours(&icon.bgra)),
            Art::Note => None,
        };
        // (As light as they can be for white words to be read on them. With none, the last ones go out.)
        let much = if colours.is_some() { [215, 170] } else { [0, 0] };
        if let Some((main, other)) = colours {
            self.colours = [main, other].map(light);
        }
        self.of = Some(art);
        self.veils.iter().zip(self.colours).zip(much).try_for_each(|((veil, (r, g, b)), a)| veil.tint(Color { A: a, R: r, G: g, B: b }))
    }
}

// ---- The faces

/// One source's card: all but its ground.
struct Face {
    id: u32,
    /// Its place on the strip.
    place: i32,
    holder: Piece,
    /// What is on it, while it isn't the one that shows: that one's are the panel's.
    parts: Vec<Part>,
}

/// The card in the hand.
struct Hand {
    /// Where the button went down, and how far from its place the strip was.
    from: f32,
    was: f32,
    /// It goes with the pointer: before that it is only pressed.
    moves: bool,
    /// How far from its place it is, and where the pointer was, and when.
    by: f32,
    last: [(Instant, f32); 3],
}

pub(in crate::bar) struct Deck {
    /// It cuts what is past the card's sides; and on it, what goes across.
    band: Piece,
    strip: Piece,
    faces: Vec<Face>,
    /// The source that shows, its place on the strip, and which of how many it is.
    id: u32,
    place: i32,
    at: usize,
    many: usize,
    /// From one face to the next.
    step: f32,
    hand: Option<Hand>,
    /// The dot of the one that shows.
    lit: Option<Plate>,
    /// The card's ground and its light, where it has its own.
    ground: Option<(Plate, Glow)>,
}

impl Deck {
    fn new(stand: &Stand) -> Result<Self> {
        let band = stand.piece(1, 1)?;
        band.put(0.0, 0.0)?;
        let strip = stand.within(&band, 1, 1)?;
        strip.put(0.0, 0.0)?;
        let mut deck = Deck { band, strip, faces: Vec::new(), id: 0, place: 0, at: 0, many: 1, step: 0.0, hand: None, lit: None, ground: None };
        deck.add(stand, 0, 0)?;
        Ok(deck)
    }

    fn add(&mut self, stand: &Stand, id: u32, place: i32) -> Result<()> {
        let holder = stand.within(&self.strip, 1, 1)?;
        holder.put(place as f32 * self.step, 0.0)?;
        self.faces.push(Face { id, place, holder, parts: Vec::new() });
        Ok(())
    }

    fn face(&mut self, place: i32) -> Option<&mut Face> {
        self.faces.iter_mut().find(|f| f.place == place)
    }

    /// Where the strip is with that one in sight.
    fn there(&self, place: i32) -> f32 {
        -place as f32 * self.step
    }

    /// The card is as wide as that, from `edge`.
    fn fits(&mut self, edge: f32, inner: f32) -> Result<()> {
        if self.step == inner {
            return Ok(());
        }
        self.step = inner;
        self.band.surface.cut_to(edge, edge + inner)?;
        self.faces.iter().try_for_each(|f| f.holder.put(f.place as f32 * inner, 0.0))?;
        self.strip.put(self.there(self.place), 0.0)
    }

    /// That one shows now. If another did and it is `seen`, all that was on the card (among `old`) goes across with its face as this one's
    /// comes: true.
    fn turns(&mut self, stand: &Stand, among: Option<&Among>, seen: bool, old: &mut Vec<Part>) -> Result<bool> {
        let (id, at, many) = among.map_or((0, 0, 1), |a| (a.id(), a.at, a.ids.len()));
        let (was, last) = (std::mem::replace(&mut self.id, id), std::mem::replace(&mut self.at, at));
        self.many = many;
        let turns = seen && was != id && was != 0 && id != 0 && old.iter().any(|p| on_card(&p.key));
        if !turns {
            let (place, step) = (self.place, self.step);
            self.faces.retain(|f| f.place == place || seen && f.id != id);
            if let Some(face) = self.face(place) {
                face.id = id;
            }
            if !seen {
                self.hand = None;
                self.strip.put(-place as f32 * step, 0.0)?;
            } else if self.hand.is_none() {
                self.strip.go(self.there(place), 0.0, slides())?;
            }
            return Ok(false);
        }
        // As far as it is from the last one. (That may be gone: then from the side its place was at.)
        let by = match among.and_then(|a| a.ids.iter().position(|one| *one == was)) {
            Some(n) => at as i32 - n as i32,
            None if at < last => -1,
            None => 1,
        };
        let goes: Vec<Part> = old.extract_if(.., |p| on_card(&p.key)).collect();
        if let Some(face) = self.face(self.place) {
            face.parts = goes;
        }
        self.place = match self.faces.iter().find(|f| f.id == id) {
            Some(ready) => ready.place,
            None => {
                let place = self.place + by;
                self.faces.retain(|f| f.place != place);
                self.add(stand, id, place)?;
                place
            }
        };
        if let Some(face) = self.face(self.place) {
            let comes = std::mem::take(&mut face.parts);
            // (Its time went on, and nobody counted it.)
            comes.iter().filter_map(|p| p.along.as_ref()).try_for_each(|along| along.wakes())?;
            old.extend(comes);
        }
        self.hand = None;
        self.strip.go(self.there(self.place), 0.0, slides())?;
        Ok(true)
    }

    /// The face for the one `by` places from the one that shows. None: another is there still, on its way out.
    fn side(&mut self, stand: &Stand, id: u32, by: i32) -> Result<Option<usize>> {
        let (place, moves) = (self.place + by, self.strip.moves() || self.hand.is_some());
        if let Some(n) = self.faces.iter().position(|f| f.place == place) {
            if self.faces[n].id == id {
                return Ok(Some(n));
            }
            if moves {
                return Ok(None);
            }
            self.faces.remove(n);
        }
        self.faces.retain(|f| f.id != id);
        self.add(stand, id, place)?;
        Ok(Some(self.faces.len() - 1))
    }

    /// What is on the others stays as high over the foot as what is on this one: `high` px from the panel's top to that.
    pub fn rides(&mut self, high: f32, swing: Option<Swing>) -> Result<()> {
        let place = self.place;
        for p in self.faces.iter_mut().filter(|f| f.place != place).flat_map(|f| &mut f.parts) {
            match swing.filter(|_| !std::mem::take(&mut p.new)) {
                Some(swing) => p.piece.go(p.x, high - p.y, swing)?,
                None => p.piece.put(p.x, high - p.y)?,
            }
        }
        Ok(())
    }

    /// Whoever isn't at the side of the one that shows is dropped, or with `all` those too, if nothing moves. Whether it still does.
    fn rests(&mut self, all: bool) -> bool {
        if self.strip.moves() || self.hand.is_some() {
            return self.faces.len() > 1;
        }
        let (place, near) = (self.place, if all { 0 } else { 1 });
        self.faces.retain(|f| (f.place - place).abs() <= near);
        false
    }
}

impl Bar {
    /// What is playing, as wide as `inner` from `edge` and from `y` down: its card, or with `bare` only what is on it, for a ground that is
    /// there already. `seen`: another source goes across it; else it is that one at once.
    pub(in crate::bar) fn song_card(&self, painter: &Painter, home: &Home, icons: &mut Icons, (edge, y, inner): (f32, f32, f32), (bare, seen): (bool, bool), (told, deck): (&mut Told, &mut Option<Deck>)) -> Result<()> {
        let Some(track) = home.track else { return Ok(()) };
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let card = Shape { x: 0.0, y: 0.0, w: inner, h: px(home::PLAYING), r: px(18.0) * soft };
        told.show(Key::Card, (edge, y), (card.w, card.h), String::new(), &mut |_, spots| {
            // (Under all that is on it: the last spot told is the first asked.)
            spots.push((card, home::Spot::Player));
            Ok(())
        })?;
        let ground = told.parts.last().filter(|p| p.new).map(|p| p.piece.surface.visual().clone());
        let deck = match deck {
            Some(deck) => deck,
            none => none.insert(Deck::new(told.stand)?),
        };
        if let Some(under) = ground {
            if !bare {
                let ground = Plate::new(painter, card, home::RAISED)?;
                under.Children()?.InsertAtTop(ground.visual())?;
                let glow = Glow::on(painter, &ground)?;
                deck.ground = Some((ground, glow));
            }
            // (What is on it, over it.)
            let (all, band) = (told.stand.visual().Children()?, deck.band.surface.visual());
            all.Remove(band)?;
            all.InsertAtTop(band)?;
        }
        if let Some((ground, glow)) = &mut deck.ground {
            if ground.to() != card {
                ground.put(card)?;
            }
            let icon = if home.cover.is_none() { icons.get(&track.app, px(home::APP) as u32) } else { None };
            glow.takes(Art::of(&track.app, home.cover, icon.is_some()), icon)?;
        }

        deck.fits(edge, inner)?;
        let among = home.among.filter(|a| a.ids.len() > 1);
        let turned = deck.turns(told.stand, home.among, seen, &mut told.old)?;
        let from = told.parts.len();
        if let Some(face) = deck.faces.iter().find(|f| f.place == deck.place) {
            self.song_face(painter, home, icons, (edge, y, inner), told, &face.holder)?;
        }
        if turned {
            // (It comes with its face; and the one that is left far behind is dropped once all is still.)
            tidy_soon();
            told.parts[from..].iter_mut().for_each(|p| p.way = Way::Faced);
        }
        let Some(among) = among else { return Ok(()) };
        for (by, song) in [-1, 1].into_iter().zip(&among.sides) {
            let (Some(song), Some(id)) = (song, among.at.checked_add_signed(by as isize).and_then(|n| among.ids.get(n))) else { continue };
            let Some(n) = deck.side(told.stand, *id, by)? else { continue };
            let face = &mut deck.faces[n];
            let its = Home { track: Some(&song.track), cover: song.cover.as_ref(), played: song.played, own: None, ..home.clone() };
            let mut aside = Told { stand: told.stand, old: std::mem::take(&mut face.parts), parts: Vec::new() };
            self.song_face(painter, &its, icons, (edge, y, inner), &mut aside, &face.holder)?;
            self.moves(painter, &its, &mut aside.parts, true)?;
            face.parts = aside.parts;
        }

        // The dots, at the end of the artist's row: they stay as the rest goes across.
        let (dots, side, next) = (sources::dots(among.at, among.ids.len()), px(AROUND), px(NEXT));
        let (dot, wide) = (px(DOT), px(NEXT) * (dots.len() as f32 - 1.0) + side);
        let (from, long) = self.song_beside(inner);
        let at = (edge + from + long - wide + ((side - dot) / 2.0).round(), y + px(home::SINGER) - (side / 2.0).round());
        let of = |n: usize| Shape { x: next * n as f32 + ((side - dot) / 2.0).round(), y: ((side - dot) / 2.0).round(), w: dot, h: dot, r: dot / 2.0 * soft };
        told.show(Key::Dots(dots.len()), at, (wide, side), dots.start.to_string(), &mut |dc, spots| {
            (0..dots.len()).try_for_each(|n| {
                spots.push((Shape { x: next * n as f32 + ((side - next) / 2.0).round(), y: 0.0, w: next, h: side, r: 0.0 }, home::Spot::Source(dots.start + n)));
                fill(dc, of(n), Color { A: 84, ..WHITE })
            })
        })?;
        let on = of(among.at - dots.start);
        match (told.parts.last().filter(|p| p.new), &deck.lit) {
            (None, Some(lit)) => lit.go(on),
            (Some(part), _) => {
                let lit = Plate::new(painter, on, WHITE)?;
                part.piece.surface.visual().Children()?.InsertAtTop(lit.visual())?;
                deck.lit = Some(lit);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// How much of the artist's row the dots take, with the air before them.
    pub(in crate::bar) fn dots_room(&self, home: &Home) -> f32 {
        let many = home.among.map_or(0, |a| sources::dots(a.at, a.ids.len()).len());
        if many > 1 { self.px(NEXT * (many as f32 - 1.0) + AROUND + 4.0) } else { 0.0 }
    }

    /// The card shows somewhere on this bar: in the pill's panel, or in the Start menu's block.
    pub fn has_card(&self) -> bool {
        self.open == Some(Panel::Home) && !self.playing() || self.block_spot(home::Spot::Player).is_some()
    }

    /// That point is on it.
    pub fn on_card(&self, (x, y): (f32, f32)) -> bool {
        use home::Spot::{Next, Own, Play, Player, Previous, Seek, Source};
        !self.playing() && matches!(self.hit(x, y), Some(Hit::Home(Player | Previous | Play | Next | Own | Seek | Source(_))))
    }

    /// The others are no longer to be had: nobody sees the card.
    pub fn card_alone(&mut self) {
        if let Some(deck) = &mut self.songs().deck {
            deck.rests(true);
        }
    }

    /// Something has gone: so do the faces nobody sees, once the last is in its place.
    pub(in crate::bar) fn tidy_card(&mut self) {
        if self.songs().deck.as_mut().is_some_and(|deck| deck.rests(false)) {
            tidy_soon();
        }
    }

    // ---- In the hand

    /// The button went down on the card at `x`: with others to go to, it may be about to be dragged.
    pub(in crate::bar) fn card_grab(&mut self, x: f32) -> bool {
        let Some(deck) = self.songs().deck.as_mut().filter(|deck| deck.many > 1) else { return false };
        let was = deck.strip.now().0 - deck.there(deck.place);
        deck.hand = Some(Hand { from: x, was, moves: false, by: was, last: [(Instant::now(), x); 3] });
        true
    }

    /// The pointer is there, with the button down: the card goes with it. False: it isn't in the hand.
    pub(in crate::bar) fn card_drag(&mut self, x: f32) -> Result<bool> {
        let pulls = self.px(PULLS);
        let Some(deck) = &mut self.songs().deck else { return Ok(false) };
        let (home, place) = (deck.there(deck.place), deck.place);
        let there = [1, -1].map(|by| deck.faces.iter().any(|f| f.place == place + by));
        let Some(hand) = &mut deck.hand else { return Ok(false) };
        hand.last.rotate_right(1);
        hand.last[0] = (Instant::now(), x);
        if !hand.moves && (x - hand.from).abs() < pulls {
            return Ok(true);
        }
        hand.moves = true;
        // (Where there is none to come it follows less and less; and never further than the next.)
        let by = hand.was + x - hand.from;
        hand.by = if there[usize::from(by > 0.0)] { by.clamp(-deck.step, deck.step) } else { by * HARD };
        deck.strip.hold(home + hand.by, 0.0)?;
        Ok(true)
    }

    /// The button came up. None: the card wasn't dragged. Else to which it goes: the one after (1), the one before (-1), or back to its place.
    pub fn card_let_go(&mut self) -> Result<Option<isize>> {
        let Some(deck) = &mut self.songs().deck else { return Ok(None) };
        let Some(hand) = deck.hand.take().filter(|hand| hand.moves) else { return Ok(None) };
        let (now, (when, x)) = (Instant::now(), hand.last[2]);
        let gone = (hand.last[0].0 - when).as_secs_f32().max(0.008);
        let speed = if now - hand.last[0].0 < RECENT { (hand.last[0].1 - x) / gone } else { 0.0 };
        let by = sources::lands(hand.by, speed, deck.step);
        let by = if deck.faces.iter().any(|f| f.place == deck.place + by as i32) { by } else { 0 };
        deck.strip.thrown(speed.clamp(-4.0 * deck.step, 4.0 * deck.step))?;
        deck.strip.go(deck.there(deck.place + by as i32), 0.0, slides())?;
        Ok(Some(by))
    }

    /// It is in the hand, `part` of its width from its place: a made-up run's.
    pub fn card_hold(&mut self, part: f32) -> Result<()> {
        let Some(at) = self.block_spot(home::Spot::Player).or_else(|| self.home_spot(home::Spot::Player)) else { return Ok(()) };
        let middle = at.x + at.w / 2.0;
        if self.songs().deck.as_ref().is_some_and(|deck| deck.hand.is_none()) {
            self.card_grab(middle);
        }
        self.card_drag(middle + part * at.w).map(|_| ())
    }
}

#[cfg(test)]
pub(in crate::bar) mod tests;
