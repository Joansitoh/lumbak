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
#[path = "verses.rs"]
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
    pub lyrics: Option<crate::lyrics::Said>,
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
        let (scale, accent) = (self.screen.scale, self.accent(false));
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

        // The cover, and the colour all is on.
        let now = player.now.clone();
        let (app, picture) = (home.track.map_or("", |t| &t.app), now.cover.as_ref().or(home.cover));
        let icon = if picture.is_none() { icons.get(app, px(APP) as u32) } else { None };
        let art = Art::of(app, picture, icon.is_some());
        if player.art.as_ref().is_none_or(|(was, ..)| *was != art) {
            let surface = Surface::new(painter, wide as u32, wide as u32)?;
            let all = Shape { x: 0.0, y: 0.0, w: wide, h: wide, r: 0.0 };
            surface.paint(|dc| art.paint(dc, all, icon, px(APP), &Text::glyphs(painter, px(72.0), Color { A: 150, ..WHITE })?))?;
            surface.fills()?;
            player.slot.hold(surface.visual())?;
            let little = Surface::new(painter, px(LITTLE.0) as u32, px(LITTLE.0) as u32)?;
            let all = Shape { x: 0.0, y: 0.0, w: px(LITTLE.0), h: px(LITTLE.0), r: 0.0 };
            little.paint(|dc| art.paint(dc, all, icon, px(LITTLE.0 * 0.6), &Text::glyphs(painter, px(24.0), Color { A: 150, ..WHITE })?))?;
            little.fills()?;
            little.visual().SetOpacity(if player.verses.is_some() { 1.0 } else { 0.0 })?;
            surface.visual().Children()?.InsertAtTop(little.visual())?;
            let shade = shade(home.cover.or(picture).map(|p| &**p).or(icon));
            if player.shade != shade {
                player.shade = shade;
                player.ground.tint(shade)?;
                player.melt.tint(shade)?;
                player.verses.iter().try_for_each(|verses| verses.tint(shade))?;
                self.tint_afloat(shade)?;
            }
            if let Some((_, last, small)) = player.art.replace((art, surface, little)) {
                player.art.iter().try_for_each(|(_, new, _)| new.cross(&last, 260))?;
                self.bin((last, small));
            }
        }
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
        let mut show = |what: What, at: (f32, f32), size: (f32, f32), says: String, draw: &mut dyn FnMut(&Context, &mut Spots) -> Result<()>| told.show(Key::Big(what), at, size, says, draw);
        let (title, dim) = (&self.title, &self.dim.tinted(Color { A: 200, ..WHITE }));
        let (sign, key) = (&self.glyph, &Text::glyphs(painter, px(20.0), WHITE)?);
        // (The last, of a button that can't be pressed now.)
        let (faint, gone) = (&sign.tinted(Color { A: 150, ..WHITE }), &key.tinted(Color { A: 70, ..WHITE }));

        // (Free there is no panel to go back to: from its cover it closes. The other takes it off its bar, or back.)
        let free = self.floats();
        let shuts = free && !sings;
        let (back, pin) = (if shuts { ("\u{E711}", Spot::Shut) } else { ("\u{E76B}", Spot::Back) }, if free { "\u{E77A}" } else { "\u{E718}" });
        for (what, x, (says, spot), lit) in [(What::Back(shuts), px(BACK.0), back, false), (What::Pin(free), wide - px(BACK.0 + BACK.1), (pin, Spot::Pin), free)] {
            show(what, (x, px(BACK.0)), (px(BACK.1), px(BACK.1)), String::new(), &mut |dc, spots| {
                let at = Shape { x: 0.0, y: 0.0, w: px(BACK.1), h: px(BACK.1), r: px(BACK.1 / 2.0) * soft };
                fill(dc, at, Color { A: 96, R: 0, G: 0, B: 0 })?;
                if lit {
                    fill(dc, at, Color { A: 52, ..WHITE })?;
                }
                spots.push((at, spot));
                mark(dc, sign, at, says)
            })?;
        }
        let nothing = crate::say("Nothing is playing", "No suena nada");
        let (name, artist) = home.track.map_or((nothing, ""), |t| (&t.title, &t.artist));
        let ((tw, th), (aw, ah)) = (title.measure(name)?, dim.measure(artist)?);
        // (Beside the little cover there is less room: that is something else to paint only if they need more.)
        let beside = inner - side - px(SIDE);
        let (at, room) = if sings { ((edge + side + px(SIDE), (px(HEAD) + (side - th - ah) / 2.0).round()), beside) } else { ((edge, names), inner) };
        let cut = sings && tw.max(aw) > beside;
        show(What::Names(name.into(), artist.into()), at, (inner, th + ah), cut.to_string(), &mut |dc, _| {
            title.draw(dc, name, 0.0, 0.0, room)?;
            dim.draw(dc, artist, 0.0, th, room)
        })?;
        if let Some(track) = home.track {
            let round = |x: f32, side: f32| Shape { x, y: 0.0, w: side, h: side, r: side / 2.0 * soft };
            let (play, step, small) = (px(PLAY), px(BESIDE), px(SIGN));
            let left = ((wide - play) / 2.0).round();
            show(What::Beside(now.previous, now.next), (left + play / 2.0 - step - small / 2.0, from_foot(KEYS) - small / 2.0), (2.0 * step + small, small), String::new(), &mut |dc, spots| {
                for (x, can, what, spot) in [(0.0, now.previous, "\u{E892}", Spot::Previous), (2.0 * step, now.next, "\u{E893}", Spot::Next)] {
                    mark(dc, if can { key } else { gone }, round(x, small), what)?;
                    if can {
                        spots.push((round(x, small), spot));
                    }
                }
                Ok(())
            })?;
            show(What::Drop(accent), (left, from_foot(KEYS) - play / 2.0), (play, play), String::new(), &mut |dc, spots| {
                spots.push((round(0.0, play), Spot::Play));
                drop_of_glass(dc, round(0.0, play), accent, px(1.0))
            })?;
            let ink = &key.tinted(accent::ink(accent, accent::SIGNS));
            show(What::Sign(track.playing, accent), (left, from_foot(KEYS) - play / 2.0), (play, play), String::new(), &mut |dc, _| mark(dc, ink, round(0.0, play), if track.playing { "\u{E769}" } else { "\u{E768}" }))?;
            if let Some((own, liked)) = home.own.and_then(|own| Some((own, own.like?))) {
                show(What::Own(liked, own.on), (left + play / 2.0 + px(OWN) - small / 2.0, from_foot(KEYS) - small / 2.0), (small, small), String::new(), &mut |dc, spots| {
                    spots.push((round(0.0, small), Spot::Own));
                    peek_controls::heart(dc, &key, (liked, own.on), round(0.0, small))
                })?;
            }
        }
        // How loud its app is: from hardly to all there is.
        let (box_w, reach) = (px(30.0), px(REACH));
        if let Some((id, _, muted)) = now.sound {
            show(What::Sound(id), (edge, from_foot(SOUND) - reach / 2.0), (inner, reach), muted.to_string(), &mut |dc, spots| {
                let ends = [0.0, inner - box_w].map(|x| Shape { x, y: 0.0, w: box_w, h: reach, r: reach / 2.0 * soft });
                mark(dc, faint, Shape { w: px(18.0), ..ends[0] }, if muted { "\u{E74F}" } else { "\u{E993}" })?;
                mark(dc, faint, Shape { x: inner - px(18.0), w: px(18.0), ..ends[1] }, "\u{E995}")?;
                spots.push((Shape { x: -px(6.0), ..ends[0] }, Spot::Hush(id)));
                spots.push((Shape { x: box_w, y: 0.0, w: inner - 2.0 * box_w, h: reach, r: 0.0 }, Spot::App(id)));
                Ok(())
            })?;
        }
        // The last row: as many as there are, as far from each other as from the sides.
        let on = |on: bool| if on { Color { A: 52, ..WHITE } } else { Color::default() };
        let row: Vec<(What, &str, Spot, bool)> = [
            now.shuffle.map(|on| (What::Shuffle(on), "\u{E8B1}", Spot::Shuffle, on)),
            home.track.map(|_| (What::Lyrics(sings), "\u{ED1E}", Spot::Lyrics, sings)),
            Some((What::Outputs, "\u{E7F5}", Spot::Outputs, false)),
            now.repeat.map(|how| (What::Repeat(how), if how == Repeat::One { "\u{E8ED}" } else { "\u{E8EE}" }, Spot::Repeat, how != Repeat::Off)),
        ]
        .into_iter()
        .flatten()
        .collect();
        let step = (inner - px(SIGN)) / (row.len() as f32 - 1.0).max(1.0);
        let start = if row.len() == 1 { edge + step / 2.0 } else { edge };
        for (n, (what, sign, spot, lit)) in row.into_iter().enumerate() {
            let at = Shape { x: 0.0, y: 0.0, w: px(SIGN), h: px(SIGN), r: px(SIGN / 2.0) * soft };
            show(what, ((start + step * n as f32).round(), from_foot(ROW) - px(SIGN / 2.0)), (at.w, at.h), String::new(), &mut |dc, spots| {
                fill(dc, at, on(lit))?;
                spots.push((at, spot));
                mark(dc, if lit { &self.glyph } else { faint }, at, sign)
            })?;
        }
        // And the song's line, which is as the card's.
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
        match (now.sound, parts.iter().find(|p| matches!(p.key, Key::Big(What::Sound(_))))) {
            (Some((_, level, muted)), Some(part)) => {
                let level = if muted { 0.0 } else { level };
                if part.new {
                    let rail = Rail::new(painter, inner - 2.0 * box_w, px(4.0), px(KNOB), false, [WHITE.into(), Color { A: 46, ..WHITE }.into(), WHITE.into()])?;
                    rail.place(box_w, reach / 2.0)?;
                    rail.go(level, None, false)?;
                    part.piece.surface.visual().Children()?.InsertAtTop(rail.visual())?;
                    if let Some(last) = player.loud.replace((rail, level)) {
                        self.bin(last);
                    }
                } else if let Some((rail, is)) = player.loud.as_mut().filter(|(_, is)| *is != level) {
                    *is = level;
                    rail.go(level, None, true)?;
                }
            }
            _ => player.loud.take().into_iter().for_each(|last| self.bin(last)),
        }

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
mod tests {
    use super::super::super::seen::{SIZE, Seen};
    use super::*;
    use crate::lyrics::Said;
    use lumbak_core::lyrics::{Line, Lyrics};
    use lumbak_core::settings::{Look, Settings};
    use std::time::Duration;

    /// A picture of a red kind, brighter in the middle.
    fn picture(side: u32) -> Arc<Icon> {
        let half = side as f32 / 2.0;
        let of = |i: u32| {
            let far = ((i % side) as f32 - half).hypot((i / side) as f32 - half) / half;
            let part = |v: f32| (v * (1.2 - 0.6 * far)).clamp(0.0, 255.0) as u8;
            [part(40.0), part(70.0), part(200.0), 255]
        };
        Arc::new(Icon { w: side, h: side, bgra: (0..side * side).flat_map(of).collect() })
    }

    fn track(title: &str, playing: bool) -> Track {
        Track { title: title.into(), artist: "Nobody and some others".into(), app: "made up".into(), playing }
    }

    fn all() -> Now {
        Now { cover: Some(picture(64)), previous: true, next: true, shuffle: Some(true), repeat: Some(Repeat::Off), sound: Some((3, 0.6, false)), lyrics: None }
    }

    fn at(secs: u64, rate: f64) -> Option<Played> {
        Played::new(Duration::from_secs(secs), Instant::now(), Duration::from_secs(200), rate, true)
    }

    fn day<'a>(track: Option<&'a Track>, played: Option<Played>) -> Home<'a> {
        Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M"; 7], track, cover: None, own: None, played, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None }
    }

    /// The panel open on a bar that isn't there, and the player in its place.
    fn opened(look: Look, position: Edge, scale: f32, now: Now) -> Result<Seen> {
        let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
        let one = track("A made-up song", true);
        let home = day(Some(&one), at(50, 1.0));
        t.bar.say(&Face::Media(one.clone()), &mut Icons::new(), None)?;
        t.bar.head(&t.painter, &home, &mut Icons::new())?;
        t.bar.open(Some(Panel::Home))?;
        t.bar.play_big(&t.painter, &home, now, &mut Icons::new())?;
        Ok(t)
    }

    fn tell(t: &mut Seen, home: &Home, now: Now) -> Result<usize> {
        t.bar.hear(now);
        t.bar.head(&t.painter, home, &mut Icons::new())?;
        Ok(t.bar.home.parts.iter().filter(|p| p.new).count())
    }

    /// On every edge, in both looks, it is whole on the screen, all it has is in it, and a click lands where it is seen;
    /// and the panel comes back as it was.
    #[test]
    fn it_takes_the_place_of_the_panel_and_gives_it_back() -> Result<()> {
        for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let mut t = opened(look, position, 1.0, all())?;
            let on = t.bar.panel_at(Panel::Home);
            assert!(t.bar.playing() && on.x >= 0.0 && on.y >= 0.0 && on.x + on.w <= SIZE.0 as f32 && on.y + on.h <= SIZE.1 as f32, "{look:?} {position:?} {on:?}");
            for spot in [Spot::Back, Spot::Previous, Spot::Play, Spot::Next, Spot::Seek, Spot::Hush(3), Spot::App(3), Spot::Shuffle, Spot::Outputs, Spot::Repeat] {
                let s = t.bar.spots.iter().find(|s| s.1 == spot).unwrap_or_else(|| panic!("{spot:?}")).0;
                assert!(s.x >= 0.0 && s.y >= 0.0 && s.x + s.w <= on.w && s.y + s.h <= on.h, "{spot:?} {s:?} in {on:?}");
                assert!(t.bar.beneath(on.x + s.x + s.w / 2.0, on.y + s.y + s.h / 2.0) == Some(Hit::Home(spot)), "{look:?} {position:?} {spot:?}");
            }
            assert!(t.bar.beneath(on.x + on.w / 2.0, on.y + 80.0) == Some(Hit::Home(Spot::Bring)));
            if (look, position) == (Look::Islands, Edge::Bottom) {
                t.seen("player")?;
            }
            t.bar.shrink()?;
            let one = track("A made-up song", true);
            assert_eq!(tell(&mut t, &day(Some(&one), at(50, 1.0)), Now::default())?, 0, "the panel is as it was");
            assert!(!t.bar.playing() && t.bar.home_size().0 == t.bar.home_wide().0);
        }
        Ok(())
    }

    /// Playing on, pausing and another volume paint next to nothing; and it goes with the panel, with nothing left counting.
    #[test]
    fn only_what_is_another_is_painted() -> Result<()> {
        let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
        let (one, two) = (track("A made-up song", true), track("Another", true));
        let mut now = all();
        now.cover = t.bar.player.as_ref().and_then(|p| p.now.cover.clone());
        assert_eq!(tell(&mut t, &day(Some(&one), at(90, 1.0)), now.clone())?, 0);
        assert!(t.bar.home.timer != 0);
        assert_eq!(tell(&mut t, &day(Some(&one), at(90, 1.0)), Now { sound: Some((3, 0.2, false)), ..now.clone() })?, 0);
        assert_eq!(tell(&mut t, &day(Some(&track("A made-up song", false)), at(91, 0.0)), now.clone())?, 1);
        assert!(t.bar.home.timer == 0);
        assert_eq!(tell(&mut t, &day(Some(&two), at(0, 1.0)), Now { shuffle: Some(false), ..now })?, 3);
        t.bar.open(None)?;
        assert!(!t.bar.playing() && t.bar.home.timer == 0 && !t.bar.mixing());
        Ok(())
    }

    /// Only what the player can do is there to press; and with nothing playing it says so and there is nothing.
    #[test]
    fn what_a_player_cannot_do_is_not_there() -> Result<()> {
        let mut t = opened(Look::Islands, Edge::Bottom, 1.5, Now { previous: false, next: true, ..Now::default() })?;
        let has = |t: &Seen, spot| t.bar.spots.iter().any(|s| s.1 == spot);
        assert!([Spot::Previous, Spot::Shuffle, Spot::Repeat].into_iter().all(|s| !has(&t, s)) && has(&t, Spot::Next) && has(&t, Spot::Outputs));
        t.seen("player-little")?;
        tell(&mut t, &day(None, None), Now::default())?;
        assert!(![Spot::Play, Spot::Seek, Spot::Bring].into_iter().any(|s| has(&t, s)) && has(&t, Spot::Back));
        t.seen("player-nothing")?;
        Ok(())
    }

    /// Its app's own button, inside its margins: only it is painted when it is drawn otherwise.
    #[test]
    fn the_like_is_beside_the_players_buttons() -> Result<()> {
        use crate::fake_calls::like;
        let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
        let (one, mut now) = (track("A made-up song", true), all());
        now.cover = t.bar.player.as_ref().and_then(|p| p.now.cover.clone());
        let own = |liked, on| Button { id: 1, tip: String::new(), picture: Some(like(liked)), on, answers: on, dismisses: false, like: Some(liked) };
        for (own, name) in [(own(false, true), "player-like"), (own(true, true), "player-liked"), (own(false, false), "player-like-dim")] {
            assert_eq!(tell(&mut t, &Home { own: Some(&own), ..day(Some(&one), at(50, 0.0)) }, now.clone())?, 1);
            let at = |spot| t.bar.spots.iter().find(|s| s.1 == spot).unwrap().0;
            let (like, next) = (at(Spot::Own), at(Spot::Next));
            assert!(like.x >= next.x + next.w && like.y == next.y && like.x + like.w <= WIDE - EDGE, "{like:?}");
            super::super::super::seen::looked_at(&t, name)?;
        }
        tell(&mut t, &day(Some(&one), at(50, 0.0)), now)?;
        assert!(!t.bar.spots.iter().any(|s| s.1 == Spot::Own));
        Ok(())
    }

    /// Its app's volume is a slider: taken, it goes with the pointer.
    #[test]
    fn the_volume_is_dragged() -> Result<()> {
        let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
        let line = t.bar.line_of(Spot::App(3)).unwrap();
        assert_eq!(t.bar.grab(line.x + line.w / 2.0, line.y + 5.0)?, Some((Spot::App(3), 0.5)));
        assert_eq!(t.bar.drag(line.x + 2.0 * line.w, 0.0)?, Some((Spot::App(3), 1.0)));
        assert!(t.bar.player.as_ref().unwrap().loud.as_ref().unwrap().1 == 1.0 && t.bar.drop_slider()?);
        Ok(())
    }

    fn sung(lyrics: Lyrics) -> Option<Said> {
        Some(Said::Here(Arc::new(lyrics)))
    }

    /// A line each two seconds; the words of the even ones are timed.
    fn timed(many: usize) -> Option<Said> {
        let line = |n: usize| {
            let (at, long) = (Duration::from_secs(2 * n as u64), if n % 3 == 0 { " and it goes on to the next one, so long it is" } else { "" });
            let words = [(at, 0), (at + Duration::from_millis(900), 5)];
            Line { at, text: format!("Line {n}{long}"), words: if n % 2 == 0 { words.into() } else { Vec::new() } }
        };
        sung(Lyrics::Timed((0..many).map(line).collect()))
    }

    fn sings(t: &mut Seen, played: Option<Played>, lyrics: &Option<Said>) -> Result<usize> {
        let one = track("A made-up song", true);
        t.bar.sing(true);
        tell(t, &day(Some(&one), played), Now { lyrics: lyrics.clone(), cover: t.bar.player.as_ref().and_then(|p| p.now.cover.clone()), ..all() })
    }

    /// The cover goes to its corner with the names beside it, the lines are under them, and it all goes back; nothing is
    /// out of its place on any edge, nor on a low screen.
    #[test]
    fn the_lyrics_take_the_place_of_the_cover() -> Result<()> {
        for (look, position, scale) in [(Look::Islands, Edge::Bottom, 1.0), (Look::Islands, Edge::Left, 1.5), (Look::Base, Edge::Top, 1.0), (Look::Base, Edge::Right, 1.0)] {
            let mut t = opened(look, position, scale, all())?;
            let spot = |t: &Seen, spot| t.bar.spots.iter().find(|s| s.1 == spot).map(|s| s.0);
            let whole = t.bar.player.as_ref().unwrap().slot.to();
            // (Only its key is another piece: the names go, they aren't painted.)
            assert_eq!(sings(&mut t, at(21, 1.0), &timed(40))?, 1, "{look:?} {position:?}");
            let (on, list, slot) = (t.bar.panel_at(Panel::Home), spot(&t, Spot::Verses).unwrap(), t.bar.player.as_ref().unwrap().slot.to());
            assert!(slot.w == slot.h && slot.w < whole.w / 4.0 && slot.y + on.h + slot.h < list.y, "{slot:?} {list:?}");
            assert!(list.h > 60.0 && list.y + list.h < spot(&t, Spot::Seek).unwrap().y, "{list:?}");
            assert!(t.bar.beneath(on.x + on.w / 2.0, on.y + list.y + 20.0) == Some(Hit::Home(Spot::Verses)));
            if position == Edge::Bottom || position == Edge::Left {
                t.seen(&format!("lyrics-{position:?}"))?;
            }
            t.bar.sing(false);
            let one = track("A made-up song", true);
            let now = t.bar.player.as_ref().unwrap().now.clone();
            assert_eq!(tell(&mut t, &day(Some(&one), at(21, 1.0)), Now { lyrics: None, ..now })?, 1);
            assert!(t.bar.player.as_ref().unwrap().slot.to() == whole && spot(&t, Spot::Verses).is_none() && t.bar.home.due.is_none());
        }
        Ok(())
    }

    /// It goes on by itself, line after line, painting only what comes near; and rests when it is paused.
    #[test]
    fn the_line_that_is_sung_is_kept_in_its_place() -> Result<()> {
        let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
        let lyrics = timed(100);
        let wait = |t: &Seen| t.bar.home.due.map(|due| due.saturating_duration_since(Instant::now()).as_millis());
        sings(&mut t, at(21, 1.0), &lyrics)?;
        // (Lit 150 ms before it is sung.)
        assert!((600..=850).contains(&wait(&t).unwrap()), "{:?}", wait(&t));
        let state = |t: &Seen| t.bar.player.as_ref().unwrap().verses.as_ref().unwrap().state();
        let (n, down, there) = state(&t);
        assert!(n == Some(10) && down > 0.0 && there < 40, "{:?}", state(&t));
        sings(&mut t, at(23, 1.0), &lyrics)?;
        assert!(state(&t).0 == Some(11) && state(&t).1 > down);
        // A silence of nothing to do: paused, no line is due.
        sings(&mut t, at(23, 0.0), &lyrics)?;
        assert_eq!(t.bar.home.due, None);
        // The wheel takes it, and it goes back later, paused or not.
        let down = state(&t).1;
        t.bar.roll_lyrics(&t.painter, 3.0)?;
        assert!(state(&t).1 < down && (3500..=4000).contains(&wait(&t).unwrap()));
        t.bar.roll_lyrics(&t.painter, 999.0)?;
        assert_eq!(state(&t).1, 0.0);
        // A click on the first line goes to it, and the list is let go.
        let (on, list) = (t.bar.panel_at(Panel::Home), t.bar.spots.iter().find(|s| s.1 == Spot::Verses).unwrap().0);
        assert_eq!(t.bar.line_there(on.y + list.y + 40.0).map(|p| p.at), Some(Duration::ZERO));
        assert_eq!(t.bar.home.due, None);
        // Far away: other lines, and no more of them than before.
        sings(&mut t, at(150, 1.0), &lyrics)?;
        assert!(state(&t).0 == Some(75) && state(&t).2 < 40, "{:?}", state(&t));
        Ok(())
    }

    /// With no times it only goes with the wheel, and what there is none of is said; long lines, none, and many.
    #[test]
    fn without_times_nothing_moves_by_itself() -> Result<()> {
        let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
        let long = "Aword ".repeat(60);
        let many = sung(Lyrics::Plain((0..900).map(|n| if n % 5 == 4 { String::new() } else if n == 2 { long.clone() } else { format!("Line {n}") }).collect()));
        let state = |t: &Seen| t.bar.player.as_ref().unwrap().verses.as_ref().unwrap().state();
        for (n, lyrics) in [many, sung(Lyrics::Missing), sung(Lyrics::Instrumental), Some(Said::Looking), Some(Said::Failed), None].into_iter().enumerate() {
            sings(&mut t, at(50, 1.0), &lyrics)?;
            assert!(state(&t).0.is_none() && state(&t).1 == 0.0 && t.bar.home.due.is_none());
            t.bar.roll_lyrics(&t.painter, -5.0)?;
            assert!((state(&t).1 > 0.0) == (n == 0) && t.bar.home.due.is_none());
            assert!(t.bar.line_there(300.0).is_none());
            if n < 2 {
                t.bar.roll_lyrics(&t.painter, 4.0)?;
                t.seen(if n == 0 { "lyrics-plain" } else { "lyrics-none" })?;
            }
        }
        Ok(())
    }
}
