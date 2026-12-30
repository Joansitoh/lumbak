//! What a window's card among the previews offers while the pointer is on it: a cross that closes it, and over the
//! picture's foot a strip with the player's buttons (if its app is who plays) and its app's volume (if it has a sound). Where the app
//! put buttons of its own there, those are in the place of the player's (`core::buttons`).
//! They come in and go with the light under the card. What each does is `crate::cards`'.
//!
//! Each is painted once, when it is known to be needed. How full the slider is and what is under the pointer are plates;
//! of the signs, the speaker's and the middle button's are painted again, alone, when they are another.
use crate::bar::main_pill::home::along;
use crate::bar::quick::filled;
use crate::bar::*;
use lumbak_core::buttons::{Button, inked};
use lumbak_core::calls::Picture;
use lumbak_core::sounds::Sound as Heard;

/// The cross's side, and its sign's size.
const CROSS: f32 = 24.0;
const MARK: f32 = 10.0;
/// The strip: how high, what a button takes, and the air at its ends.
const STRIP: f32 = 30.0;
const BUTTON: f32 = 28.0;
const AIR: f32 = 4.0;
/// A button where there are many; and an app's own picture on one.
const TIGHT: f32 = 24.0;
const OWN: f32 = 16.0;
/// The slider's line, the shortest that one can aim with, and from it to the strip's end.
const LINE: f32 = 8.0;
const AIMED: f32 = 45.0;
const END: f32 = 12.0;
/// From the card's edge to its picture.
pub(in crate::bar) const INSET: f32 = 6.0;
/// The strip is read over any picture; what closes is red under the pointer, as everywhere in Windows.
const GROUND: Color = Color { A: 224, R: 22, G: 26, B: 34 };
const RED: Color = Color { A: 255, R: 196, G: 43, B: 28 };
/// How well a button that would do nothing now is seen.
const IDLE: u8 = 80;

/// Something on a card that can be clicked or dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    Close,
    Previous,
    Play,
    Next,
    Mute,
    Level,
    /// The app's own, by its id.
    Own(u32),
}

/// What the player of the previews' app is at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub playing: bool,
    pub previous: bool,
    pub next: bool,
}

/// Where the cross is in a card of `card` px whose title takes `title`.
fn cross(card: (f32, f32), title: f32, px: impl Fn(f32) -> f32) -> Shape {
    let side = px(CROSS);
    let at = Shape { x: card.0 - px(INSET) - side, y: ((title - side) / 2.0).round(), w: side, h: side, r: side / 2.0 };
    // (With no band for a title it is on the picture's corner.)
    if title < side { Shape { x: at.x - px(AIR), y: title + px(AIR), ..at } } else { at }
}

const LIKED: Color = Color { A: 255, R: 30, G: 215, B: 96 };

/// The player's three.
const PLAYS: [Control; 3] = [Control::Previous, Control::Play, Control::Next];

/// Where the strip is in that card, and what is on it, from the strip's corner: the `keys`, and the speaker with its slider's
/// line. With many, those are closer together; and with more than that leaves room for, the speaker is alone.
fn strip(card: (f32, f32), keys: &[Control], sounds: bool, px: impl Fn(f32) -> f32) -> (Shape, Vec<(Control, Shape)>) {
    let (h, air, line) = (px(STRIP), px(AIR), px(LINE));
    let most = card.0 - 4.0 * px(INSET);
    let count = keys.len() as f32 + if sounds { 1.0 } else { 0.0 };
    let slides = |button: f32| sounds && most - count * button - 2.0 * air - px(END) >= px(AIMED);
    let button = [px(BUTTON), px(TIGHT)].into_iter().find(|b| slides(*b)).unwrap_or(px(BUTTON).min(((most - 2.0 * air) / count).floor()));
    let slides = slides(button);
    let w = if slides { most } else { count * button + 2.0 * air };
    let at = Shape { x: ((card.0 - w) / 2.0).round(), y: card.1 - 2.0 * px(INSET) - h, w, h, r: h / 2.0 };
    let (mut x, mut all) = (air, Vec::new());
    let mut key = |what| {
        all.push((what, Shape { x, y: px(2.0), w: button, h: h - 2.0 * px(2.0), r: h / 2.0 - px(2.0) }));
        x += button;
    };
    keys.iter().copied().for_each(&mut key);
    if sounds {
        key(Control::Mute);
    }
    if slides {
        x += air;
        all.push((Control::Level, Shape { x, y: ((h - line) / 2.0).round(), w: w - px(END) - x, h: line, r: line / 2.0 }));
    }
    (at, all)
}

/// What is at `x` across a strip: all of it is something, so that a click a little off a button isn't one on the window.
fn across(all: &[(Control, Shape)], x: f32) -> Option<Control> {
    all.iter().rev().find(|(_, s)| x >= s.x).or(all.first()).map(|(what, _)| *what)
}

/// What a sign shows: one of ours; or an app's picture, and whether what it is on can be used now.
#[derive(Clone, PartialEq)]
enum Mark {
    Ours(char),
    Own(Arc<Picture>, bool),
    /// A player's like: whether it is, and whether that can be changed now.
    Like(bool, bool),
}

impl Mark {
    fn of(own: &Button) -> Option<Mark> {
        own.like.map(|liked| Mark::Like(liked, own.on)).or_else(|| own.picture.clone().map(|picture| Mark::Own(picture, own.on)))
    }

    fn paint(&self, dc: &Context, glyph: &Text, at: Shape, own: f32) -> Result<()> {
        match self {
            Mark::Ours(what) => centred(dc, glyph, *what, at),
            Mark::Own(picture, on) => own_face(dc, glyph.colour(), (picture, *on), at, own),
            Mark::Like(liked, on) => heart(dc, glyph, (*liked, *on), at),
        }
    }
}

/// A song's like: an empty heart, or a full one in the green players have for it.
pub(in crate::bar) fn heart(dc: &Context, glyph: &Text, (liked, on): (bool, bool), at: Shape) -> Result<()> {
    let colour = if liked { LIKED } else { glyph.colour() };
    centred(dc, &glyph.tinted(Color { A: if on { colour.A } else { IDLE }, ..colour }), if liked { '\u{EB52}' } else { '\u{EB51}' }, at)
}

/// An app's picture in the middle of its place, as our signs are: that big, and of their `ink` if it is of a single colour.
fn own_face(dc: &Context, ink: Color, (of, on): (&Picture, bool), at: Shape, side: f32) -> Result<()> {
    let part = side / of.w.max(of.h) as f32;
    let (w, h) = ((of.w as f32 * part).round().max(1.0), (of.h as f32 * part).round().max(1.0));
    let ink = [ink.R, ink.G, ink.B, if on { ink.A } else { IDLE }];
    picture(dc, &inked(of, ink), (of.w, of.h), (at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round()), (w, h))
}

/// A sign that can turn into another.
struct Sign {
    surface: Surface,
    what: Mark,
    at: Shape,
    /// How big an app's picture is.
    own: f32,
}

impl Sign {
    fn new(painter: &Painter, glyph: &Text, on: &Surface, what: Mark, at: Shape, own: f32) -> Result<Self> {
        let surface = Surface::new(painter, at.w as u32, at.h as u32)?;
        surface.paint(|dc| what.paint(dc, glyph, Shape { x: 0.0, y: 0.0, ..at }, own))?;
        surface.place(at.x, at.y)?;
        on.visual().Children()?.InsertAtTop(surface.visual())?;
        Ok(Sign { surface, what, at, own })
    }

    /// It says `what`; if that is another, what it said, going.
    fn say(&mut self, painter: &Painter, glyph: &Text, on: &Surface, what: Mark) -> Result<Option<Surface>> {
        if what == self.what {
            return Ok(None);
        }
        let old = std::mem::replace(self, Sign::new(painter, glyph, on, what, self.at, self.own)?).surface;
        self.surface.enter(0.0, 0.0)?;
        old.leave()?;
        Ok(Some(old))
    }
}

fn centred(dc: &Context, glyph: &Text, what: char, at: Shape) -> Result<()> {
    let mut letters = [0; 4];
    let what = &*what.encode_utf8(&mut letters);
    let (w, h) = glyph.measure(what)?;
    glyph.draw(dc, what, at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), f32::MAX)
}

/// What is painted on a strip. Another of these is another strip.
#[derive(Clone, Default, PartialEq)]
struct Key {
    /// The ids of its app's own buttons, in the place of the player's.
    own: Vec<u32>,
    /// Which of the player's buttons would do something, if it has them.
    plays: Option<(bool, bool)>,
    /// Whether it has the volume.
    sounds: bool,
}

struct Strip {
    key: Key,
    at: Shape,
    all: Vec<(Control, Shape)>,
    ground: Surface,
    /// Under the pointer, and on what.
    light: Plate,
    hot: Option<Control>,
    play: Option<Sign>,
    own: Vec<(Button, Sign)>,
    /// The sign, and how full its slider is, if there is room for one.
    speaker: Option<(Sign, Option<Plate>)>,
}

/// A card's controls.
pub(in crate::bar) struct Card {
    /// Nothing is painted on it but Windows 8.1's red: it holds the red and, over it, the mark.
    cross: Surface,
    red: Plate,
    _mark: Surface,
    strip: Option<Strip>,
    shown: bool,
    /// The pointer is on the cross.
    warm: bool,
}

/// How far they slide to come and go: the cross down from the top, the strip up from the foot.
const WAY: f32 = 6.0;
/// And further when the wheel brings them, with the pointer away from them: they have to be noticed.
const FAR: f32 = 18.0;

impl Card {
    /// They come in, or go.
    fn show(&mut self, on: bool, way: f32) -> Result<()> {
        if on == std::mem::replace(&mut self.shown, on) {
            return Ok(());
        }
        let parts = [(Some(&self.cross), -way), (self.strip.as_ref().map(|s| &s.ground), way)];
        parts.into_iter().filter_map(|(s, way)| Some((s?, way))).try_for_each(|(s, way)| if on { s.enter(0.0, way) } else { s.exit(0.0, way) })
    }

    /// The pointer is on that one of them.
    fn point(&mut self, on: Option<Control>) -> Result<()> {
        let warm = on == Some(Control::Close);
        if warm != std::mem::replace(&mut self.warm, warm) {
            self.red.fade(if warm { 1.0 } else { 0.0 })?;
        }
        let Some(strip) = &mut self.strip else { return Ok(()) };
        // (The slider shows by itself that it follows the pointer; and an app's button that does nothing, that it doesn't.)
        let dead = |what: Control| what == Control::Level || strip.own.iter().any(|(b, _)| what == Control::Own(b.id) && !b.answers);
        let on = strip.all.iter().find(|(what, _)| Some(*what) == on && !dead(*what)).copied();
        if on.map(|o| o.0) == strip.hot {
            return Ok(());
        }
        if let Some((_, at)) = on {
            // (It was out: it appears there.)
            let at = Shape { r: at.r.min(strip.at.r), ..at };
            if strip.hot.is_some() { strip.light.go(at)? } else { strip.light.put(at)? }
        }
        if on.is_some() != strip.hot.is_some() {
            strip.light.fade(if on.is_some() { 1.0 } else { 0.0 })?;
        }
        strip.hot = on.map(|o| o.0);
        Ok(())
    }

    /// Their card is at `x`, `y` now.
    pub(in crate::bar) fn go(&self, x: f32, y: f32, cross: Shape) -> Result<()> {
        self.cross.slide(x + cross.x, y + cross.y)?;
        self.strip.iter().try_for_each(|s| s.ground.slide(x + s.at.x, y + s.at.y))
    }

    pub(in crate::bar) fn leave(&self) -> Result<()> {
        self.cross.leave()?;
        self.strip.iter().try_for_each(|s| s.ground.leave())
    }
}

impl Bar {
    /// How high the band of a card's title is.
    fn title(&self) -> f32 {
        self.px(self.skin().map_or(NAME, |s| s.title))
    }

    /// Where the card in that place is in the previews' glass.
    pub(in crate::bar) fn card_place(&self, i: usize) -> (f32, f32) {
        let (card, around) = self.cards();
        (around + card.0 * (i % 4) as f32, around + card.1 * (i / 4) as f32)
    }

    /// How much of a card's title band its cross takes, always: the title doesn't change as the pointer comes.
    pub(in crate::bar) fn cross_room(&self) -> f32 {
        self.px(CROSS)
    }

    /// The controls of `n` cards, out of sight, over what `glass` already holds.
    pub(in crate::bar) fn new_cards(&self, painter: &Painter, glass: &Glass, n: usize) -> Result<Vec<Card>> {
        if n == 0 {
            return Ok(Vec::new());
        }
        let size = self.px(MARK);
        let glyph = if self.flat() { Text::named(painter, flat::ICONS, size, 400, WHITE)? } else { Text::glyphs(painter, size, WHITE)? };
        let at = cross(self.cards().0, self.title(), |v| self.px(v));
        let own = Shape { x: 0.0, y: 0.0, r: if self.windows81() { 0.0 } else { self.corner(at.r) }, ..at };
        (0..n)
            .map(|i| {
                let (cross, mark) = (Surface::new(painter, at.w as u32, at.h as u32)?, Surface::new(painter, at.w as u32, at.h as u32)?);
                // (Windows 8.1's is red before the pointer is on it.)
                let own_red = self.windows81().then_some(marks81::CROSS);
                // (And on a picture it has a ground, as the strip.)
                let ground = own_red.map(|red| red[0]).or((self.title() < at.h).then_some(GROUND));
                cross.paint(|dc| ground.map_or(Ok(()), |tint| fill(dc, own, tint)))?;
                mark.paint(|dc| centred(dc, &glyph, '\u{E711}', own))?;
                let red = Plate::new(painter, own, own_red.map_or(RED, |red| red[1]))?;
                red.visual().SetOpacity(0.0)?;
                cross.visual().SetOpacity(0.0)?;
                cross.visual().Children()?.InsertAtTop(red.visual())?;
                cross.visual().Children()?.InsertAtTop(mark.visual())?;
                let (x, y) = self.card_place(i);
                cross.place(x + at.x, y + at.y)?;
                glass.hold(cross.visual())?;
                Ok(Card { cross, red, _mark: mark, strip: None, shown: false, warm: false })
            })
            .collect()
    }

    /// The previews that are out show this: the player their app has, if it is who plays, and the sound of the windows
    /// that have one, and the buttons their app put on them. A slider that follows the pointer (`at_once`) is there now; else it
    /// goes there.
    pub fn controls(&mut self, painter: &Painter, player: Option<Player>, sounds: &[(isize, Heard)], own: &[(isize, Vec<Button>)], at_once: bool) -> Result<()> {
        let Some(mut peek) = self.peek.take() else { return Ok(()) };
        let done = self.control(painter, &mut peek, player, sounds, own, at_once);
        self.peek = Some(peek);
        done
    }

    fn control(&mut self, painter: &Painter, peek: &mut Peek, player: Option<Player>, sounds: &[(isize, Heard)], own: &[(isize, Vec<Button>)], at_once: bool) -> Result<()> {
        let (size, way) = (self.cards().0, self.px(WAY));
        for (i, (window, card)) in peek.windows.iter().zip(&mut peek.held.cards).enumerate() {
            let heard = sounds.iter().find(|s| s.0 == *window).map(|s| s.1);
            let own = own.iter().find(|o| o.0 == *window).map_or(&[][..], |o| &o.1);
            // (One row: what the app put does for its player too.)
            let player = player.filter(|_| own.is_empty());
            let key = Key { own: own.iter().map(|b| b.id).collect(), plays: player.map(|p| (p.previous, p.next)), sounds: heard.is_some() };
            let wanted = key != Key::default();
            let mut new = false;
            if card.strip.as_ref().map(|s| &s.key) != wanted.then_some(&key) {
                if let Some(old) = card.strip.take() {
                    if card.shown {
                        old.ground.exit(0.0, 0.0)?;
                    }
                    self.bin(old);
                }
                if wanted {
                    card.strip = Some(self.new_strip(painter, &peek.glass, size, self.card_place(i), key, own, player, heard)?);
                    new = true;
                }
            }
            let Some(strip) = &mut card.strip else { continue };
            let mut gone = Vec::new();
            if let (Some(sign), Some(player)) = (&mut strip.play, player) {
                gone.extend(sign.say(painter, &self.glyph, &strip.ground, Mark::Ours(play_sign(player)))?);
            }
            for ((was, sign), now) in strip.own.iter_mut().zip(own) {
                if let Some(mark) = Mark::of(now) {
                    gone.extend(sign.say(painter, &self.glyph, &strip.ground, mark)?);
                }
                was.clone_from(now);
            }
            if let (Some((sign, fill)), Some(heard)) = (&mut strip.speaker, heard) {
                gone.extend(sign.say(painter, &self.glyph, &strip.ground, Mark::Ours(speaker_sign(heard)))?);
                let line = strip.all.iter().find(|(what, _)| *what == Control::Level).map(|(_, at)| *at);
                if let (Some(fill), Some(line)) = (fill, line) {
                    let to = Shape { r: self.corner(line.r), ..filled(line, heard.level) };
                    if at_once || new { fill.put(to)? } else if to != fill.to() { fill.go(to)? }
                }
            }
            if new && card.shown {
                strip.ground.enter(0.0, way)?;
            }
            if !gone.is_empty() {
                self.bin(gone);
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn new_strip(&self, painter: &Painter, glass: &Glass, size: (f32, f32), place: (f32, f32), key: Key, own: &[Button], player: Option<Player>, heard: Option<Heard>) -> Result<Strip> {
        let keys: Vec<Control> = key.own.iter().map(|id| Control::Own(*id)).chain(key.plays.iter().flat_map(|_| PLAYS)).collect();
        let (at, all) = strip(size, &keys, key.sounds, |v| self.px(v));
        let find = |what: Control| all.iter().find(|(w, _)| *w == what).map(|(_, at)| *at);
        let (ground, idle) = (Surface::new(painter, at.w as u32, at.h as u32)?, self.glyph.tinted(Color { A: IDLE, ..WHITE }));
        ground.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, r: self.corner(at.r), ..at }, GROUND)?;
            let able = key.plays.unwrap_or_default();
            for (what, sign, able) in [(Control::Previous, '\u{E892}', able.0), (Control::Next, '\u{E893}', able.1)] {
                if let Some(at) = find(what) {
                    centred(dc, if able { &self.glyph } else { &idle }, sign, at)?;
                }
            }
            find(Control::Level).map_or(Ok(()), |line| fill(dc, Shape { r: self.corner(line.r), ..line }, Color { A: 56, ..WHITE }))
        })?;
        ground.visual().SetOpacity(0.0)?;
        let inside = ground.visual().Children()?;
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, Color { A: 30, ..WHITE })?;
        light.visual().SetOpacity(0.0)?;
        inside.InsertAtTop(light.visual())?;
        let sign = |what: Mark, at: Shape| Sign::new(painter, &self.glyph, &ground, what, at, self.px(OWN));
        let play = match (find(Control::Play), player) {
            (Some(at), Some(player)) => Some(sign(Mark::Ours(play_sign(player)), at)?),
            _ => None,
        };
        let own = own.iter().filter_map(|b| Some((b, Mark::of(b)?, find(Control::Own(b.id))?)));
        let own = own.map(|(b, mark, at)| Ok((b.clone(), sign(mark, at)?))).collect::<Result<Vec<_>>>()?;
        let speaker = match (find(Control::Mute), heard) {
            (Some(at), Some(heard)) => {
                let level = find(Control::Level).map(|line| Plate::new(painter, Shape { r: self.corner(line.r), ..filled(line, heard.level) }, self.lit(false))).transpose()?;
                level.iter().try_for_each(|level| inside.InsertAtTop(level.visual()))?;
                Some((sign(Mark::Ours(speaker_sign(heard)), at)?, level))
            }
            _ => None,
        };
        ground.place(place.0 + at.x, place.1 + at.y)?;
        glass.hold(ground.visual())?;
        // (On a flat bar every corner is square: the light takes the strip's.)
        Ok(Strip { key, at: Shape { r: self.corner(at.r), ..at }, all, ground, light, hot: None, play, own, speaker })
    }

    /// The pointer is there, or gone: the controls of the card it is on come in, and the one under it lights.
    pub(in crate::bar) fn point_controls(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let (on, way) = (at.and_then(|(x, y)| self.control_at(x, y)).map(|(_, what)| what), if self.peek.as_ref().is_some_and(|p| p.hot.is_none()) { self.px(FAR) } else { self.px(WAY) });
        let Some(peek) = &mut self.peek else { return Ok(()) };
        if peek.hot.is_some() {
            peek.turned = None;
        }
        let hot = peek.hot.or(peek.turned);
        for (i, card) in peek.held.cards.iter_mut().enumerate() {
            let here = hot == Some(i);
            card.show(here, way)?;
            card.point(on.filter(|_| here))?;
        }
        Ok(())
    }

    /// The wheel moved the volume of `window` from its app's icon: its card's slider is there to see it, until
    /// [`rest_controls`](Self::rest_controls).
    pub fn turned(&mut self, window: isize) -> Result<()> {
        let Some(peek) = self.peek.as_mut().filter(|p| p.hot.is_none()) else { return Ok(()) };
        peek.turned = peek.windows.iter().position(|w| *w == window);
        self.point_controls(None)
    }

    /// The wheel has been still for a while: what it brought goes.
    pub fn rest_controls(&mut self) -> Result<()> {
        if self.peek.as_mut().is_some_and(|peek| peek.turned.take().is_some()) { self.point_controls(None) } else { Ok(()) }
    }

    /// The control at that point of the screen's window, and whose it is.
    pub fn control_at(&self, x: f32, y: f32) -> Option<(isize, Control)> {
        let Some(Hit::Peek(n)) = self.hit(x, y) else { return None };
        let peek = self.peek.as_ref()?;
        let (window, card) = (*peek.windows.get(n)?, peek.held.cards.get(n)?);
        let (left, top) = self.card_place(n);
        let (x, y) = (x - peek.at.x - left, y - peek.at.y - top);
        let within = |s: Shape| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h;
        if within(cross(self.cards().0, self.title(), |v| self.px(v))) {
            return Some((window, Control::Close));
        }
        let strip = card.strip.as_ref().filter(|s| within(s.at))?;
        across(&strip.all, x - strip.at.x).map(|what| (window, what))
    }

    /// Where its app's own button is beside what plays, in the screen's window.
    pub(in crate::bar) fn own_place(&self) -> Option<Shape> {
        let on = self.panel_at(Panel::Home);
        let there = || self.spots.iter().find(|s| s.1 == Spot::Own).map(|(at, _)| Shape { x: on.x + at.x, y: on.y + at.y, ..*at });
        self.block_spot(Spot::Own).or_else(there)
    }

    /// The window whose card the pointer is on, as last heard.
    pub fn card_pointed(&self) -> Option<isize> {
        let peek = self.peek.as_ref()?;
        peek.windows.get(peek.hot?).copied()
    }

    /// Where the controls of `window` are in the screen's window, as they will be once all has arrived.
    pub fn controls_of(&self, window: isize) -> Vec<(Control, Shape)> {
        let find = || {
            let peek = self.peek.as_ref()?;
            let n = peek.windows.iter().position(|w| *w == window)?;
            let (x, y) = self.card_place(n);
            let (x, y) = (x + peek.at.x, y + peek.at.y);
            let moved = |s: Shape, x: f32, y: f32| Shape { x: s.x + x, y: s.y + y, ..s };
            let mut all = vec![(Control::Close, moved(cross(self.cards().0, self.title(), |v| self.px(v)), x, y))];
            if let Some(strip) = &peek.held.cards.get(n)?.strip {
                all.extend(strip.all.iter().map(|(what, at)| (*what, moved(*at, x + strip.at.x, y + strip.at.y))));
            }
            Some(all)
        };
        find().unwrap_or_default()
    }

    /// How loud the pointer at `x` says on the slider of `window`, 0 to 1. None: it has none any more.
    pub fn level_at(&self, window: isize, x: f32) -> Option<f32> {
        self.controls_of(window).into_iter().find(|(what, _)| *what == Control::Level).map(|(_, line)| along(line, x))
    }

    /// Of the previews that are out only `left` are still open, some at least: the others fade and these close in, on
    /// springs, and the glass with them. Nothing is painted.
    pub fn close_in(&mut self, left: &[isize]) -> Result<()> {
        let Some(mut peek) = self.peek.take() else { return Ok(()) };
        let ((size, around), title) = (self.cards(), self.title());
        let (inset, at) = (self.px(INSET), cross(size, title, |v| self.px(v)));
        let (mut windows, mut words, mut cards) = (Vec::new(), Vec::new(), Vec::new());
        for ((window, word), mut card) in std::mem::take(&mut peek.windows).into_iter().zip(std::mem::take(&mut peek.held.words)).zip(std::mem::take(&mut peek.held.cards)) {
            if left.contains(&window) {
                let (x, y) = self.card_place(windows.len());
                word.slide(x, y)?;
                card.go(x, y, at)?;
                // (A window that is going too may have no size to tell any more: its picture stays where it was.)
                if let Some(p) = peek.held.pictures.iter().find(|p| p.of() == window) {
                    _ = p.go(Shape { x: x + inset, y: y + title, w: size.0 - 2.0 * inset, h: size.1 - title - inset, r: self.round(9.0) });
                }
                windows.push(window);
                words.push(word);
                cards.push(card);
            } else {
                word.leave()?;
                card.show(false, 0.0)?;
                self.bin((word, card));
                if let Some(n) = peek.held.pictures.iter().position(|p| p.of() == window) {
                    let picture = peek.held.pictures.remove(n);
                    picture.fade(None, 0.0)?;
                    self.bin(picture);
                }
            }
        }
        // Another is under the pointer now, if any: the next move says which.
        peek.turned = None;
        if peek.hot.take().is_some() {
            peek.held.light.fade(0.0)?;
        }
        cards.iter_mut().try_for_each(|card| card.show(false, 0.0).and_then(|()| card.point(None)))?;
        // As wide and high as those left ask, in the place one of that size has for the app.
        let n = windows.len();
        peek.at = self.peek_at(peek.on, (2.0 * around + size.0 * n.min(4) as f32, 2.0 * around + size.1 * n.div_ceil(4) as f32, peek.at.r));
        peek.glass.go(peek.at)?;
        (peek.windows, peek.held.words, peek.held.cards) = (windows, words, cards);
        self.peek = Some(peek);
        self.lay()
    }
}

fn play_sign(player: Player) -> char {
    if player.playing { '\u{E769}' } else { '\u{E768}' }
}

fn speaker_sign(heard: Heard) -> char {
    status::sound_glyph(&status::Sound { volume: heard.level, muted: heard.muted })
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{Seen, looked_at};
    use super::*;
    use crate::trial::calls::{drawn, like};
    use lumbak_core::settings::Look;

    fn button(id: u32, picture: Arc<Picture>, on: bool) -> Button {
        Button { id, tip: String::new(), picture: Some(picture), on, answers: on, dismisses: false, like: None }
    }

    /// On the smallest card (Windows 10's) with everything on it, at several scales: all fits, in order, with a slider
    /// long enough to aim with, and the slider goes from nothing to all.
    #[test]
    fn a_strip_with_everything_fits() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let px = |v: f32| (v * scale).round();
            let card = (px(flat::CARD.0), px(flat::CARD.1));
            let (at, all) = strip(card, &PLAYS, true, px);
            assert!(at.x >= px(INSET) && at.x + at.w <= card.0 - px(INSET), "{at:?}");
            assert_eq!(all.len(), 5);
            assert!(all.windows(2).all(|two| two[0].1.x + two[0].1.w <= two[1].1.x));
            let line = all[4].1;
            assert!(line.w >= px(50.0) && line.x + line.w <= at.w, "{line:?}");
            assert_eq!([along(line, line.x), along(line, line.x + line.w)], [0.0, 1.0]);
        }
    }

    #[test]
    fn all_of_a_strip_is_something() {
        let (at, all) = strip((230.0, 170.0), &PLAYS, true, |v| v);
        let what = |x| across(&all, x);
        assert_eq!([what(0.0), what(at.w - 1.0)], [Some(Control::Previous), Some(Control::Level)]);
        let (_, all) = strip((230.0, 170.0), &[], true, |v| v);
        assert_eq!(across(&all, 0.0), Some(Control::Mute));
    }

    #[test]
    fn a_player_alone_is_in_the_middle() {
        let (at, all) = strip((230.0, 170.0), &PLAYS, false, |v| v);
        assert_eq!((all.len(), at.x + at.w / 2.0), (3, 115.0));
    }

    /// In each look: a window's own buttons take the place of the player's, one that is drawn otherwise is painted alone, one that
    /// can't be used doesn't light, and a window with none has the player's.
    #[test]
    fn an_apps_own_take_the_place_of_the_players() -> Result<()> {
        for look in [Look::Windows11, Look::Windows10, Look::Windows81, Look::Windows7, Look::Islands, Look::Base] {
            let mut t = Seen::new(look, false, 1.0)?;
            t.bar.peek(&t.engine, &t.painter, Some((Hit::App(3), "Made up")), &[(4, "A made-up window"), (5, "Another one")])?;
            let (player, sounds) = (Some(Player { playing: true, previous: true, next: true }), [(4, Heard { level: 0.6, muted: false }), (5, Heard { level: 0.3, muted: false })]);
            let own = |liked| [(4, vec![Button { like: Some(liked), ..button(11, like(liked), true) }, button(12, drawn(), false), button(13, drawn(), true), button(14, like(true), true)])];
            t.bar.controls(&t.painter, player, &sounds, &own(false), false)?;
            let offers = |t: &Seen, w| t.bar.controls_of(w).into_iter().map(|c| c.0).collect::<Vec<_>>();
            assert_eq!(offers(&t, 4), [Control::Close, Control::Own(11), Control::Own(12), Control::Own(13), Control::Own(14), Control::Mute, Control::Level], "{look:?}");
            assert_eq!(offers(&t, 5), [Control::Close, Control::Previous, Control::Play, Control::Next, Control::Mute, Control::Level], "{look:?}");
            let mid = |t: &Seen, what| t.bar.controls_of(4).into_iter().find(|c| c.0 == what).map(|(_, s)| (s.x + s.w / 2.0, s.y + s.h / 2.0));
            let lit = |t: &Seen| t.bar.peek.as_ref().and_then(|p| p.held.cards[0].strip.as_ref()?.hot);
            let first = mid(&t, Control::Own(11)).unwrap();
            assert!(t.bar.control_at(first.0, first.1) == Some((4, Control::Own(11))));
            t.bar.point(mid(&t, Control::Own(12)))?;
            assert!(lit(&t).is_none());
            t.bar.point(Some(first))?;
            assert!(lit(&t) == Some(Control::Own(11)));
            looked_at(&t, &format!("own-{look:?}"))?;
            let painted = lumbak_compose::PAINTS.load(Relaxed);
            t.bar.controls(&t.painter, player, &sounds, &own(false), false)?;
            assert!(!t.bar.peek.as_ref().is_some_and(|p| p.held.cards[0].strip.as_ref().is_some_and(|s| s.own[0].1.what != Mark::Like(false, true))));
            t.bar.controls(&t.painter, player, &sounds, &own(true), false)?;
            assert!(lit(&t) == Some(Control::Own(11)) && lumbak_compose::PAINTS.load(Relaxed) > painted, "the same strip, and its light");
            t.bar.controls(&t.painter, player, &sounds, &[], false)?;
            assert_eq!(offers(&t, 4), offers(&t, 5));
        }
        Ok(())
    }

    /// As many as an app can have, with a sound or none, on the card of each look: all in the strip, none on another and wide enough
    /// to be aimed at; and with a player's four there is the slider too.
    #[test]
    fn an_apps_own_fit() {
        for (scale, card, sounds) in [1.0, 1.25, 1.5, 2.0].into_iter().flat_map(|s| [CARD, flat::CARD, (229.0, 158.0), (217.0, 180.0)].map(|c| (s, c))).flat_map(|(s, c)| [(s, c, true), (s, c, false)]) {
            let px = |v: f32| (v * scale).round();
            let card = (px(card.0), px(card.1));
            for n in 1..=lumbak_core::buttons::MOST as u32 {
                let keys: Vec<Control> = (0..n).map(Control::Own).collect();
                let (at, all) = strip(card, &keys, sounds, px);
                assert!(at.x >= px(INSET) && at.x + at.w <= card.0 - px(INSET), "{n} {at:?}");
                assert!((at.x + at.w / 2.0 - card.0 / 2.0).abs() <= 1.0, "in the middle");
                assert!(all.windows(2).all(|two| two[0].1.x + two[0].1.w <= two[1].1.x) && all.last().is_some_and(|(_, l)| l.x + l.w <= at.w), "{n} {all:?}");
                assert!(all.iter().all(|(_, s)| s.w >= px(20.0)), "{n} {all:?}");
                assert_eq!(all.iter().any(|(what, _)| *what == Control::Level), sounds && n <= 4, "{n} {card:?}");
            }
        }
    }
}
