//! The big player: the pill's panel with nothing in it but what is playing. Its cover from side to side, melting into a dark
//! shade of its own colour, and on that all there is to press. It takes the place of what the panel says, on the same
//! glass: while it shows, the bar's `home` is this one's pieces and the panel's own wait aside, so that all that knows of
//! the panel (where it is, what is under the pointer, the line of the song and its seconds) is told nothing.
use super::*;
use lumbak_compose::{Swing, Veil};
use lumbak_core::cover::main_colour;
use lumbak_core::tint;
use lumbak_platform::media::Repeat;
use std::sync::atomic::AtomicBool;
use verses::Verses;

// (Of this one: it is told with it.)
mod says;
mod verses;

/// How big it is, where there is room; and from its side to what it says.
pub(in crate::bar) const WIDE: f32 = 360.0;
pub(in crate::bar) const HIGH: f32 = 580.0;
const EDGE: f32 = 24.0;
/// Up from its foot: the top of the names, and the middle of the song's line, of the buttons, of the volume and of the last
/// row.
const NAMES: f32 = 250.0;
const LINE: f32 = 186.0;
const KEYS: f32 = 126.0;
const SOUND: f32 = 76.0;
const ROW: f32 = 34.0;
/// How far over the names the cover begins to melt.
const MELT: f32 = 170.0;
/// The button that goes back, from the corner; the round one that plays, and from its middle to those beside it; and the
/// buttons of the last row.
const BACK: (f32, f32) = (12.0, 32.0);
const PLAY: f32 = 54.0;
const BESIDE: f32 = 78.0;
const SIGN: f32 = 40.0;
/// From that middle to the app's own button, the like.
const OWN: f32 = 136.0;
/// The app's icon where there is no cover.
const APP: f32 = 96.0;
/// How slowly the cover goes to its corner and back: seen, and there in under half a second.
const TRAVELS: f32 = 0.06;
/// The knob of the volume.
const KNOB: f32 = 5.0;
/// What is at each end of it.
const ENDS: f32 = 30.0;
/// With the lyrics: from the top to the cover, its side and its corners' radius; from it to the names; and from it down to the
/// lines, and from them to the song's.
const HEAD: f32 = 56.0;
const LITTLE: (f32, f32) = (52.0, 8.0);
const SIDE: f32 = 14.0;
const UNDER: f32 = 10.0;
/// Of nothing in particular: under a song with no picture.
const CALM: [u8; 3] = [58, 62, 74];

/// The longer side of the picture it wants, px: as big as the player is on any monitor.
pub const PICTURE: u32 = 720;
/// It shows on some bar: only then is a picture that big read.
pub static SHOWS: AtomicBool = AtomicBool::new(false);

/// What it shows besides what the panel does.
#[derive(Clone, Default)]
pub struct Now {
    /// The picture, big.
    pub cover: Option<Arc<Icon>>,
    pub previous: bool,
    pub next: bool,
    /// None where its player can't be asked.
    pub shuffle: Option<bool>,
    pub repeat: Option<Repeat>,
    /// How loud its app is: its number in the mixer, 0 to 1, and whether it is muted.
    pub sound: Option<(isize, f32, bool)>,
    /// Its lyrics, or that they are being looked for: told only while they show ([`Bar::sings`]).
    pub lyrics: Option<crate::feeds::lyrics::Said>,
}

/// Its pieces. (The song's line is the panel's own `Key::Along`.)
#[derive(PartialEq)]
pub enum What {
    /// Or a cross, which closes the free one.
    Back(bool),
    /// It is free.
    Pin(bool),
    Names(String, String),
    /// What can be pressed: before, after.
    Beside(bool, bool),
    Drop(Color),
    Sign(bool, Color),
    Own(bool, bool),
    /// By the app's number there.
    Sound(isize),
    /// A button of the last row, by its place in it.
    Shuffle(bool),
    Lyrics(bool),
    Outputs,
    Repeat(Repeat),
}

pub struct Player {
    /// The panel's own pieces, until it goes.
    pub(in crate::bar) aside: Pieces,
    pub now: Now,
    /// The dark colour, under everything and past all its edges: the glass cuts it.
    ground: Plate,
    pub(in crate::bar) shade: Color,
    melt: Veil,
    /// What the cover is in, and that.
    slot: Glass,
    /// (Painted twice: small, the big one would be a blur. That one is on it, and seen only then.)
    art: Option<(Art, Surface, Surface)>,
    /// The lyrics show, or are to; and they, while they do.
    sings: bool,
    verses: Option<Verses>,
    /// The volume's line, on its piece, and where it is.
    loud: Option<(Rail, f32)>,
}

/// The dark colour for a song: of its picture's, or of its app's icon.
pub(in crate::bar) fn shade(picture: Option<&Icon>) -> Color {
    let of = |icon: &Icon| tint::of_icon(&icon.bgra).or(main_colour(&icon.bgra).map(|(r, g, b)| [r, g, b]));
    let [r, g, b] = tint::deep(picture.and_then(of).unwrap_or(CALM));
    Color { A: 255, R: r, G: g, B: b }
}

/// A sign in the middle of its place.
fn mark(dc: &Context, glyph: &Text, at: Shape, what: &str) -> Result<()> {
    let (w, h) = glyph.measure(what)?;
    glyph.draw(dc, what, at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), f32::MAX)
}

impl Bar {
    /// Whether the pill's panel is the big player now.
    pub fn playing(&self) -> bool {
        self.player.is_some()
    }

    /// What it shows that the panel doesn't, for the next time it is told (`head`).
    pub fn hear(&mut self, now: Now) {
        if let Some(player) = &mut self.player {
            player.now = now;
        }
    }

    /// The pill's panel, which is open, becomes the big player.
    pub fn play_big(&mut self, painter: &Painter, home: &Home, now: Now, icons: &mut Icons) -> Result<()> {
        if self.open != Some(Panel::Home) || self.playing() || self.flat() {
            return Ok(());
        }
        // (The Start menu, if it is in the pill, goes with what the panel says.)
        if let Some(start) = self.start.take_if(|start| start.panel() == Panel::Home) {
            start.leave(self.dock_from(start.at), self.flat())?;
            self.bin(start);
        }
        self.home.still()?;
        self.home.point(&self.spots, None)?;
        leave(self.home.stand.visual())?;
        let wide = self.px(WIDE);
        let own = Pieces::of(painter, wide)?;
        let (on, big) = (own.stand.visual(), 4.0 * wide);
        let (shade, nowhere) = (shade(None), Shape { x: 0.0, y: 0.0, w: wide, h: wide, r: 0.0 });
        let ground = Plate::new(painter, Shape { x: -big, y: -big, w: 2.0 * big + wide, h: 2.0 * big, r: 0.0 }, shade)?;
        on.Children()?.InsertAtTop(ground.visual())?;
        let slot = Glass::slot(painter, on, nowhere)?;
        let melt = Veil::new(painter, nowhere, shade, &[(0.0, 0.0), (0.3, 0.16), (0.62, 0.66), (0.86, 0.96), (0.94, 1.0), (1.0, 1.0)])?;
        on.Children()?.InsertAtTop(melt.visual())?;
        own.stand.on(self.glass_of(Panel::Home))?;
        let aside = std::mem::replace(&mut self.home, own);
        self.player = Some(Box::new(Player { aside, now, ground, shade, melt, slot, art: None, sings: false, verses: None, loud: None }));
        SHOWS.store(true, Relaxed);
        self.head(painter, home, icons)?;
        arrive(self.home.stand.visual())
    }

    /// What the panel says is back in its place, for whoever opens another or tells it again; the player's things go.
    pub(in crate::bar) fn ungrow(&mut self) {
        let Some(mut player) = self.player.take() else { return };
        SHOWS.store(false, Relaxed);
        std::mem::swap(&mut self.home, &mut player.aside);
        self.bin(player);
    }

    /// The player gives way to the panel it came from, which is to be told and opened again (it may have the Start menu).
    pub fn shrink(&mut self) -> Result<()> {
        if self.playing() {
            self.home.still()?;
            leave(self.home.stand.visual())?;
            self.ungrow();
            arrive(self.home.stand.visual())?;
        }
        Ok(())
    }

    /// Whether it shows the song's lyrics.
    pub fn sings(&self) -> bool {
        self.player.as_ref().is_some_and(|player| player.sings)
    }

    /// It is to show them, or its cover again, the next time it is told.
    pub fn sing(&mut self, on: bool) {
        if let Some(player) = &mut self.player {
            player.sings = on;
        }
    }

    /// What is due of the lyrics is done: the next line, or the list goes back to it.
    pub(in crate::bar) fn sing_on(&mut self, painter: &Painter) -> Result<()> {
        if self.home.due.is_some_and(|due| due <= Instant::now()) {
            self.verses(|verses| verses.sing(painter, false)).transpose()?;
        }
        Ok(())
    }

    fn verses<R>(&mut self, does: impl FnOnce(&mut Verses) -> R) -> Option<R> {
        let verses = self.player.as_mut()?.verses.as_mut()?;
        let done = does(verses);
        let gone = std::mem::take(&mut verses.gone);
        self.home.due = verses.due();
        gone.into_iter().for_each(|thing| self.bin(thing));
        Some(done)
    }

    /// The wheel over the lyrics.
    pub fn roll_lyrics(&mut self, painter: &Painter, notches: f32) -> Result<()> {
        self.verses(|verses| verses.wheel(painter, notches)).transpose()?;
        self.home.count();
        Ok(())
    }

    /// The song from the line at that height of the screen's window, if its player goes there.
    pub fn line_there(&mut self, y: f32) -> Option<Played> {
        let (at, on) = (self.spots.iter().find(|s| s.1 == Spot::Verses)?.0, self.panel_at(Panel::Home));
        self.verses(|verses| verses.from(y - on.y - at.y))?
    }

    /// Where that is in the screen's window, in the open panel.
    pub(in crate::bar) fn home_spot(&self, spot: Spot) -> Option<Shape> {
        let panel = self.open.filter(|p| matches!(p, Panel::Month | Panel::Widget(Widget::Notes))).unwrap_or(Panel::Home);
        let (at, on) = (self.spots.iter().find(|s| s.1 == spot)?.0, self.panel_at(panel));
        Some(Shape { x: on.x + at.x, y: on.y + at.y, ..at })
    }

    /// What a button of the player is for, in words: it has only its sign. And so has the one that quiets the notifications.
    pub fn said_of(&self, spot: Spot) -> Option<&'static str> {
        let say = crate::say::<&'static str>;
        if spot == Spot::Tile(Tile::Quiet) {
            return Some(say("Do not disturb", "No molestar"));
        }
        match spot {
            Spot::Tile(Tile::Mail) => return Some(say("Mail", "Correo")),
            Spot::Clear if self.is_menu() => return None, // (there it is a word)
            Spot::Clear => return Some(say("Clear all", "Borrar todas")),
            Spot::Settings => return Some(say("Notification settings", "Ajustes de notificaciones")),
            _ => {}
        }
        if let Spot::Group(id) = spot {
            return self.pile_says(id);
        }
        if let Spot::Whole(id) = spot {
            return self.note_says(id);
        }
        self.player.as_ref()?;
        Some(match spot {
            Spot::Back => say("Back", "Atrás"),
            Spot::Previous => say("Previous", "Anterior"),
            Spot::Play => say("Play or pause", "Reproducir o pausar"),
            Spot::Next => say("Next", "Siguiente"),
            Spot::Hush(_) => say("Mute", "Silenciar"),
            Spot::Shuffle => say("Shuffle", "Aleatorio"),
            Spot::Lyrics => say("Lyrics", "Letra"),
            Spot::Outputs => say("Sound output", "Salida de sonido"),
            Spot::Repeat => say("Repeat", "Repetir"),
            Spot::Pin if self.floats() => say("Back to the bar", "Volver a la barra"),
            Spot::Pin => say("Keep it on the screen", "Dejarlo en pantalla"),
            Spot::Shut => say("Close", "Cerrar"),
            _ => return None,
        })
    }

    /// The middle of that in the open panel, in the screen's window: where a made-up run clicks.
    pub fn middle_of(&self, spot: Spot) -> Option<(f32, f32)> {
        let at = self.home_spot(spot)?;
        // (The card's own middle is the song's line: on its cover.)
        let along = if spot == Spot::Player { 0.1 } else { 0.5 };
        Some((at.x + at.w * along, at.y + at.h / 2.0))
    }

    /// The volume's line follows the pointer, which has it.
    pub(in crate::bar) fn slide_player(&mut self, part: f32, at_once: bool) -> Result<()> {
        match self.player.as_mut().and_then(|player| player.loud.as_mut()) {
            Some((rail, is)) => {
                *is = part;
                rail.go(part, None, !at_once)
            }
            None => Ok(()),
        }
    }

    /// The player shows this: [`Bar::head`] of the panel that is one. Only what is another is painted.
    pub(in crate::bar) fn tell_player(&mut self, painter: &Painter, home: &Home, icons: &mut Icons) -> Result<()> {
        let Some(mut player) = self.player.take() else { return Ok(()) };
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (wide, edge, soft) = (px(WIDE), px(EDGE), self.soft());
        let (inner, high) = (wide - 2.0 * edge, px(HIGH).min(self.tallest()));
        let from_foot = |v: f32| high - px(v);
        let first = player.art.is_none();
        // (It may have come to a screen with less room, or more.)
        let other = first || self.home.size.1 != high;
        if other && let Some(verses) = player.verses.take() {
            verses.leave()?;
            self.bin(verses);
        }
        self.home.size = (wide, high);
        // (Where its glass goes is asked of a bar that has it.)
        self.player = Some(player);
        self.lay()?;
        let Some(mut player) = self.player.take() else { return Ok(()) };
        let swing = self.glass_of(Panel::Home).swing();
        self.home.stand.tall(high, if first { None } else { Some(swing) })?;

        let now = player.now.clone();
        self.player_cover(painter, &mut player, &now, home, icons)?;
        // (On a low screen there is less of the cover: what is in its middle stays over the names.)
        let (names, foot) = (from_foot(NAMES), (from_foot(NAMES) + px(12.0)).min(wide));
        let (sings, side) = (player.sings, px(LITTLE.0));
        let small = Shape { x: edge, y: px(HEAD) - high, w: side, h: side, r: px(LITTLE.1) * soft };
        let whole = Shape { x: 0.0, y: -high, w: wide, h: foot, r: 0.0 };
        // Where the lyrics are, from the panel's top.
        let list = px(HEAD) + side + px(UNDER);
        let list = Shape { x: edge, y: list, w: inner, h: (from_foot(LINE) - px(REACH / 2.0 + UNDER) - list).max(1.0), r: 0.0 };
        if other {
            // (Nobody sees it yet: all is put where it goes.)
            player.slot.put(whole)?;
            player.melt.place(Shape { x: 0.0, y: names - px(MELT) - high, w: wide, h: foot - names + px(MELT), r: 0.0 })?;
        }
        // The cover goes to its corner beside the names, or comes back from it: the same one, on one spring with them.
        let turns = sings != player.verses.is_some();
        let swing = if turns { Swing::slow(TRAVELS) } else { swing };
        if turns {
            player.slot.go_as(if sings { small } else { whole }, swing)?;
            player.melt.fade(if sings { 0.0 } else { 1.0 }, if sings { 160 } else { 420 })?;
            player.art.iter().try_for_each(|(.., little)| little.fade_after(if sings { 140 } else { 0 }, if sings { 1.0 } else { 0.0 }))?;
            if sings {
                player.verses = Some(Verses::new(painter, &self.home.stand, Shape { y: list.y - high, ..list }, scale, player.shade)?);
            } else if let Some(verses) = player.verses.take() {
                verses.leave()?;
                self.bin(verses);
            }
        }
        if let Some(verses) = &mut player.verses {
            verses.tell(painter, player.now.lyrics.as_ref(), home.played)?;
        }

        let mut told = Told { stand: &self.home.stand, old: std::mem::take(&mut self.home.parts), parts: Vec::new() };
        self.player_corners(&mut told, sings)?;
        self.player_names(&mut told, home, sings, high)?;
        if let Some(track) = home.track {
            self.player_keys(painter, &mut told, home, &now, track.playing, high)?;
        }
        if let Some((id, _, muted)) = now.sound {
            self.player_sound(&mut told, (id, muted), high)?;
        }
        self.player_row(&mut told, home, &now, sings, high)?;
        // And the song's line, which is as the card's.
        let (dim, reach) = (&self.player_dim(), px(REACH));
        if let Some(played) = &home.played {
            let (_, lh) = dim.measure("0")?;
            told.show(Key::Along, (edge, from_foot(LINE) - reach / 2.0), (inner, reach / 2.0 + px(TIMES) + lh), played.seeks.to_string(), &mut |_, spots| {
                if played.seeks {
                    spots.push((Shape { x: 0.0, y: 0.0, w: inner, h: reach, r: 0.0 }, Spot::Seek));
                }
                Ok(())
            })?;
        }
        let Told { old, mut parts, .. } = told;

        // What moves on the two lines.
        for part in parts.iter_mut().filter(|p| p.key == Key::Along) {
            let Some(played) = home.played else { continue };
            match &mut part.along {
                Some(along) if along.is(&played) => {}
                Some(along) => along.follow(played, true)?,
                None => {
                    let along = part.along.insert(Along::new(painter, &part.piece.surface, scale, false, dim, WHITE.into(), played)?.with_left(painter, &part.piece.surface, scale, dim)?);
                    along.follow(played, false)?;
                }
            }
        }
        self.player_loud(painter, &mut player, now.sound, &parts)?;

        self.spots = spots_of(&parts);
        // (Under all the rest: the cover and the names are its app.)
        if home.track.is_some() {
            let high = if sings { list.y } else { from_foot(LINE) - reach / 2.0 };
            self.spots.insert(0, (Shape { x: 0.0, y: 0.0, w: wide, h: high, r: 0.0 }, Spot::Bring));
        }
        if sings {
            self.spots.insert(0, (list, Spot::Verses));
        }
        self.home.relight(&parts, &self.spots, Swing::alone())?;
        for p in &parts {
            match p.new {
                true => {
                    p.piece.put(p.x, high - p.y)?;
                    if !first {
                        p.piece.surface.enter(0.0, 0.0)?;
                    }
                }
                false => p.piece.go(p.x, high - p.y, swing)?,
            }
        }
        self.home.parts = parts;
        for p in old {
            p.piece.surface.leave()?;
            self.bin(p);
        }
        self.player = Some(player);
        self.home.due = None;
        self.verses(|_| ());
        self.home.count();
        Ok(())
    }
}

#[cfg(test)]
mod tests;
