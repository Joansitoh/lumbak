//! The panel where it is loose, as the control centre of macOS: there is no panel to be seen, and each thing in it has a glass of its own,
//! which is a piece under the one it is of and goes where that goes. And what is playing, which only this one has.
use super::super::main_pill::cover::Art;
use super::*;
use lumbak_core::pill::Track;
use lumbak_platform::icons::Icon;
use std::sync::Arc;

/// What a pane is of: a tile by its place among all there are, a slider by its own, or one of these.
const SLIDES: usize = 100;
const PLAYING: usize = 200;
pub(super) const FEET: usize = 300;
/// The glass of a pane: clearer than a panel's, for there is little to read on each.
const PANE: Color = Color { A: 92, R: 30, G: 34, B: 44 };
/// How much what is behind them is blurred, px.
const BLUR: f32 = 16.0;
/// How round what is playing is, and a slider's.
const ROUND: f32 = 32.0;
/// What is playing: its cover, from the edges to all it has, its buttons, and from the foot to their middle.
const COVER: f32 = 50.0;
const IN: f32 = 18.0;
const KEY: f32 = 36.0;
const KEYS: f32 = 32.0;

/// What plays, as the bar was last told, with what stands for its picture.
pub(in crate::bar) struct Song {
    track: Track,
    art: Art,
    icon: Option<Icon>,
}

/// What is painted of it: its cover, its names and its buttons, each with what it says.
pub(super) struct Disc([Option<(Surface, String)>; 3]);

impl Bar {
    /// Each thing in the panel is by itself now. (Not a subview, nor while the tiles are edited: then there is a panel under them.)
    pub(super) fn is_loose(&self) -> bool {
        self.quick.style.theme.loose && self.quick.view.is_none() && !self.quick.editing
    }

    /// The panel's own glass is there to be seen, or not. (Only once it is the panel's: closed, there may be none yet.)
    pub(in crate::bar) fn unpanel(&self, at_once: bool) -> Result<()> {
        let (glass, loose) = (self.glass_of(Panel::Quick), self.is_loose());
        if self.quick.shed.replace(loose) == loose && !at_once {
            return Ok(());
        }
        glass.shed(loose, at_once)?;
        if loose { Ok(()) } else { glass.look(&self.screen, self.look) }
    }

    /// The glass under what is there. Under all there is, whenever it comes.
    pub(super) fn slab(&self, painter: &Painter, laying: &mut Laying, of: usize, at: Shape) -> Result<()> {
        let stand = laying.stand;
        let part = laying.piece(Key::Pane(of), Shape { w: 1.0, h: 1.0, ..at }, |_| Ok(()))?;
        part.at = at;
        let own = Shape { x: 0.0, y: 0.0, ..at };
        if let Inside::Pane(glass) = &part.inside {
            return if glass.to() == own { Ok(()) } else { glass.go_as(own, Swing::alone()) };
        }
        let visual = part.piece.surface.visual();
        part.inside = Inside::Pane(lumbak_compose::Glass::pane(painter, visual, self.screen.scale, own, PANE, false)?);
        let all = stand.visual().Children()?;
        all.Remove(visual)?;
        all.InsertAtBottom(visual)
    }

    /// What is behind them all is blurred at once, under the lowest, in a panel so high.
    pub(super) fn cloud(&mut self, painter: &Painter, parts: &[Part], high: f32) -> Result<()> {
        let on = self.quick.stand.visual();
        let cloud = match &mut self.quick.cloud {
            Some(cloud) => cloud,
            None if !self.quick.style.theme.loose => return Ok(()),
            none => none.insert(Cloud::new(painter, on, BLUR)?),
        };
        // (They count from the panel's foot.)
        let shapes = parts.iter().filter(|part| matches!(part.inside, Inside::Pane(_))).map(|part| Shape { y: part.at.y - high, ..part.at }).collect();
        if cloud.be(shapes)? { cloud.lowest(on) } else { Ok(()) }
    }

    pub(super) fn slab_of(&self, painter: &Painter, laying: &mut Laying, tile: Tile, at: Shape) -> Result<()> {
        self.slab(painter, laying, Tile::ALL.iter().position(|(one, _)| *one == tile).unwrap_or_default(), at)
    }

    /// A slider of its own: its name over a thin bar, between a small sign and a big one; and, of the sound, the way to where it goes.
    pub(super) fn module(&self, painter: &Painter, laying: &mut Laying, n: usize, (id, name): (&str, &str), (at, shows): (Shape, bool), told: (char, Spot, u8), opens: bool) -> Result<()> {
        let (style, px) = (&*self.quick.style, |v: f32| self.px(v));
        let at = Shape { r: px(ROUND).min(at.h / 2.0) * self.soft(), ..at };
        if self.is_loose() {
            self.slab(painter, laying, SLIDES + n, at)?;
        }
        let side = px(32.0);
        let round = opens.then(|| Shape { x: at.w - px(16.0) - side, y: at.h - px(15.0) - side, w: side, h: side, r: side / 2.0 * self.soft() });
        let rail = style::rail(Slide::Module, (style.scale, style.of.flat), (round.map_or(at.w, |round| round.x + px(6.0)), at.h));
        let look = Shown { form: Slide::Module, rail, tint: style.fill().0, rest: style.rest(), count: &style.count, over: None, glyph: style.slide.clone() };
        let much = if told.1 == Spot::Volume { "\u{E995}" } else { "\u{E706}" };
        self.slider(painter, laying, Key::Slide(id.into(), name.into(), (at.w as u32, at.h as u32)), (at, shows), &look, told, &|dc| {
            style.name.draw(dc, name, px(20.0), px(13.0), at.w - px(40.0))?;
            let (w, h) = style.glyph.measure(much)?;
            style.glyph.draw(dc, much, (rail.count.0 - w / 2.0).round(), (rail.count.1 - h / 2.0).round(), f32::MAX)?;
            let Some(round) = round else { return Ok(()) };
            fill(dc, round, Color { A: 40, ..WHITE })?;
            sign_in(dc, &style.slide, round, "\u{E7F6}")
        })?;
        if let Some(round) = round {
            laying.spots.push((Shape { x: at.x + round.x, y: at.y + round.y, ..round }, Spot::View(Tile::Sound)));
        }
        if told.1 == Spot::Volume {
            laying.spots.push((Shape { x: at.x + rail.sign.0 - px(14.0), y: at.y + rail.sign.1 - px(14.0), w: px(28.0), h: px(28.0), r: px(14.0) }, Spot::Mute));
        }
        Ok(())
    }

    /// What is playing, or that nothing is.
    pub(super) fn disc(&self, painter: &Painter, laying: &mut Laying, at: Shape) -> Result<()> {
        let px = |v: f32| self.px(v);
        let at = Shape { r: px(ROUND) * self.soft(), ..at };
        self.slab(painter, laying, PLAYING, at)?;
        if self.quick.song.is_some() {
            let key = px(KEY);
            for (n, spot) in [Spot::Previous, Spot::Play, Spot::Next].into_iter().enumerate() {
                laying.spots.push((Shape { x: at.x + self.key_at(at.w, n) - key / 2.0, y: at.y + at.h - px(KEYS) - key / 2.0, w: key, h: key, r: key / 2.0 * self.soft() }, spot));
            }
        }
        let part = laying.piece(Key::Playing, Shape { w: 1.0, h: 1.0, ..at }, |_| Ok(()))?;
        part.at = at;
        if !matches!(part.inside, Inside::Disc(_)) {
            part.inside = Inside::Disc(Disc([None, None, None]));
        }
        let gone = self.disc_says(painter, part)?;
        laying.signs.extend(gone);
        Ok(())
    }

    /// The middle of each of its buttons.
    fn key_at(&self, wide: f32, n: usize) -> f32 {
        (wide / 2.0 + (n as f32 - 1.0) * self.px(46.0)).round()
    }

    /// It says what plays now: only what is another is painted, and takes the place of the last, which goes.
    fn disc_says(&self, painter: &Painter, part: &mut Part) -> Result<Vec<Surface>> {
        let mut gone = Vec::new();
        let (style, song, px) = (&*self.quick.style, self.quick.song.as_ref(), |v: f32| self.px(v));
        let (at, edge, side) = (part.at, px(IN), px(COVER));
        let Inside::Disc(Disc(said)) = &mut part.inside else { return Ok(gone) };
        let (title, artist) = song.map_or((crate::say("Not playing", "No suena nada"), ""), |song| (&song.track.title, &song.track.artist));
        let art = song.map_or(&Art::Note, |song| &song.art);
        let paused = song.is_none_or(|song| !song.track.playing);
        let says = [
            match art {
                Art::Picture(picture) => format!("{:p}", Arc::as_ptr(picture)),
                Art::App(app) => app.clone(),
                Art::Note => String::new(),
            },
            format!("{title}\n{artist}"),
            format!("{paused}{}", song.is_some()),
        ];
        let room = at.w - 2.0 * edge;
        let boxes = [(edge, edge, side, side), (edge, edge + side + px(9.0), room, px(36.0)), (0.0, at.h - px(KEYS) - px(16.0), at.w, px(32.0))];
        for (n, ((said, new), (x, y, w, h))) in said.iter_mut().zip(says).zip(boxes).enumerate() {
            if said.as_ref().is_some_and(|(_, was)| *was == new) {
                continue;
            }
            let surface = Surface::new(painter, w as u32, h as u32)?;
            surface.place(x, y)?;
            surface.paint(|dc| match n {
                0 => art.paint(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: px(12.0) * self.soft() }, song.and_then(|song| song.icon.as_ref()), px(30.0), &style.glyph.tinted(PALE)),
                1 => {
                    let high = style.name.measure(title)?.1;
                    style.name.draw(dc, title, 0.0, 0.0, room)?;
                    style.state.draw(dc, artist, 0.0, high, room)
                }
                _ => {
                    let signs = Text::glyphs(painter, px(20.0), Color { A: if song.is_some() { 255 } else { 90 }, ..WHITE })?;
                    for (n, what) in ["\u{EB9E}", if paused { "\u{F5B0}" } else { "\u{F8AE}" }, "\u{EB9D}"].into_iter().enumerate() {
                        let mid = self.key_at(w, n);
                        sign_in(dc, &signs, Shape { x: mid - h / 2.0, y: 0.0, w: h, h, r: 0.0 }, what)?;
                    }
                    Ok(())
                }
            })?;
            part.piece.surface.visual().Children()?.InsertAtTop(surface.visual())?;
            if let Some((old, _)) = said.replace((surface, new)) {
                old.leave()?;
                gone.push(old);
                if let Some((new, _)) = said {
                    new.arrive()?;
                }
            }
        }
        Ok(gone)
    }

    /// This is what plays, if anything does. Open, the panel says it.
    pub fn song(&mut self, painter: &Painter, track: Option<&Track>, cover: Option<&Arc<Icon>>, icons: &mut Icons) -> Result<()> {
        if !self.quick.style.theme.loose {
            return Ok(());
        }
        let song = track.map(|track| {
            let icon = if cover.is_none() { icons.get(&track.app, self.px(30.0) as u32) } else { None };
            (track, Art::of(&track.app, cover, icon.is_some()), icon)
        });
        let same = match (&self.quick.song, &song) {
            (Some(was), Some((track, art, _))) => was.track == **track && was.art == *art,
            (None, None) => true,
            _ => false,
        };
        if same {
            return Ok(());
        }
        self.quick.song = song.map(|(track, art, icon)| Song { track: track.clone(), art, icon: icon.cloned() });
        let mut parts = std::mem::take(&mut self.quick.parts);
        let told = parts.iter_mut().find(|part| part.key == Key::Playing).map_or(Ok(Vec::new()), |part| self.disc_says(painter, part));
        self.quick.parts = parts;
        told?.into_iter().for_each(|old| self.bin(old));
        Ok(())
    }
}

/// A sign in the middle of that box.
fn sign_in(dc: &Context, pen: &Text, at: Shape, what: &str) -> Result<()> {
    let (w, h) = pen.measure(what)?;
    pen.draw(dc, what, (at.x + (at.w - w) / 2.0).round(), (at.y + (at.h - h) / 2.0).round(), f32::MAX)
}
