//! The theme of the panel, chosen in it, out of its edit mode: a picture of the one there is with the next ones at its sides, its name
//! and the dots of them all; and under it its colour and how dark it is. The panel's own ground is already that of the theme.
//!
//! What it is written with stays lumbak's own, whatever the theme: nothing but the ground, the pictures and the names changes.
use super::*;
use crate::bar::quick::style::picture;
use lumbak_core::icon_look::{Rgb, Tint as Hue};
use lumbak_core::settings::Settings;

/// The card with the pictures; one of them, and from it to the next; its top, and those of its name, of what is said of it and of the dots.
const STAGE: f32 = 326.0;
const PICTURE: (f32, f32) = (170.0, 226.0);
const STEP: f32 = 186.0;
const TOP: f32 = 14.0;
const NAME: f32 = 249.0;
const SAID: f32 = 273.0;
const DOTS: f32 = 297.0;
/// From a dot to the next; and an arrow's circle, and how far it is from the card's side.
const APART: f32 = 15.0;
const ARROW: f32 = 34.0;
const SIDE: f32 = 9.0;
/// How much is seen of those at the sides.
const FAINT: f32 = 0.36;
/// The card of the colours: its row, a swatch, the ring of the one chosen, and where the darkness starts.
const HUES: f32 = 52.0;
const HUE: f32 = 22.0;
const RING: f32 = 32.0;
/// The darkness goes in steps of so many.
pub const NOTCH: u8 = 5;

/// Told apart on every ground, and light enough for a mark in them to be read.
const COLOURS: [Rgb; 6] = [[108, 184, 255], [95, 214, 168], [255, 196, 92], [255, 140, 122], [245, 138, 194], [176, 150, 255]];

/// What a picture is painted with besides its theme.
type Paint = (Hue, u8, Rgb);

struct Slot {
    /// Its place in the row, which has no end; and the theme in it.
    at: i32,
    theme: usize,
    piece: Piece,
    paint: Paint,
}

pub(super) struct Board {
    pub stand: Stand,
    pub parts: Vec<Part>,
    /// The card, what holds the pictures in it, what is over them, and the dot that is lit.
    stage: Option<(Piece, Piece, Piece, Plate)>,
    row: Vec<Slot>,
    now: i32,
    /// The name, and which theme it is of, in what language.
    said: Option<(Piece, String)>,
    /// The card of the colours, the swatches as they are painted, and the ring.
    hues: Option<(Piece, Piece, Vec<Hue>, Rgb, Plate)>,
}

/// The colours there are to choose from, the theme's own first; and one of the user's own if it is none of them.
fn hues(is: Hue) -> Vec<Hue> {
    let mut all = vec![Hue::Own, Hue::Accent];
    all.extend(COLOURS.map(Hue::Fixed));
    if !all.contains(&is) {
        all.push(is);
    }
    all
}

/// From one of so many to another the short way round.
fn short(from: usize, to: usize, many: usize) -> i32 {
    let (many, by) = (many as i32, to as i32 - from as i32);
    (by + many / 2).rem_euclid(many) - many / 2
}

impl Board {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Board { stand: Stand::new(painter, wide)?, parts: Vec::new(), stage: None, row: Vec::new(), now: 0, said: None, hues: None })
    }
}

impl Bar {
    /// The themes are being chosen.
    pub fn choosing(&self) -> bool {
        self.viewing() && self.quick.view == Some(Tile::Theme)
    }

    /// The theme before the one there is, or the next: after the last comes the first.
    pub fn next_theme(&self, on: bool) -> usize {
        let many = theme::all().len();
        (self.theme_now() + if on { 1 } else { many - 1 }) % many
    }

    fn theme_now(&self) -> usize {
        theme::all().iter().position(|one| one.id == self.chosen.quick_theme).unwrap_or(0)
    }

    pub(super) fn tell_themes(&mut self, painter: &Painter, body: &mut Body) -> Result<()> {
        let Content::Themes(board) = &mut body.content else { return Ok(()) };
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (edge, inner, shows) = (px(EDGE), px(WIDE) - 2.0 * px(EDGE), self.open == Some(Panel::Quick));
        let (all, now, spanish) = (theme::all(), self.theme_now(), crate::lang::spanish());
        let (chosen, mut gone): (&Settings, Vec<Box<dyn std::any::Any>>) = (&self.chosen, Vec::new());
        let paint = (chosen.quick_accent, chosen.quick_black, accent::rgb());
        let middle = |of: f32, in_: f32| ((in_ - of) / 2.0).round();
        let mut spots = Vec::new();

        // The card: the dots are on it, and nothing in it goes past its sides.
        let (w, h, high) = (px(PICTURE.0), px(PICTURE.1), px(STAGE));
        let (dot, apart) = (px(5.0), px(APART));
        let from = middle(apart * all.len() as f32, inner);
        let dot_at = |n: usize, w: f32| Shape { x: from + apart * n as f32 + middle(w, apart), y: px(DOTS) + middle(dot, apart), w, h: dot, r: dot / 2.0 };
        let arrow = |right: bool| Shape { x: if right { inner - px(SIDE + ARROW) } else { px(SIDE) }, y: px(TOP) + middle(px(ARROW), h), w: px(ARROW), h: px(ARROW), r: px(ARROW) / 2.0 };
        let first = board.stage.is_none();
        if first {
            let card = board.stand.piece(inner as u32, high as u32)?;
            card.put(edge, 0.0)?;
            card.surface.paint(|dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, w: inner, h: high, r: px(ROUND) }, RAISED)?;
                (0..all.len()).try_for_each(|n| fill(dc, dot_at(n, dot), Color { A: 70, ..WHITE }))
            })?;
            card.surface.cut()?;
            let (holds, over) = (board.stand.within(&card, 1, 1)?, board.stand.within(&card, inner as u32, high as u32)?);
            over.surface.paint(|dc| {
                [(false, "\u{E76B}"), (true, INTO)].into_iter().try_for_each(|(right, what)| {
                    let (at, (gw, gh)) = (arrow(right), self.glyph.measure(what)?);
                    fill(dc, at, Color { A: 225, R: 46, G: 48, B: 56 })?;
                    self.glyph.draw(dc, what, at.x + middle(gw, at.w), at.y + middle(gh, at.h), f32::MAX)
                })
            })?;
            let lit = Plate::new(painter, dot_at(now, 3.0 * dot), WHITE)?;
            card.surface.visual().Children()?.InsertAtTop(lit.visual())?;
            board.stage = Some((card, holds, over, lit));
        }
        let Some((_, holds, _, lit)) = &board.stage else { return Ok(()) };
        lit.go(dot_at(now, 3.0 * dot))?;

        // The pictures: the row goes to the one there is now, and those that come had been waiting further on.
        let was = board.row.iter().find(|slot| slot.at == board.now).map_or(now, |slot| slot.theme);
        let (before, by) = (board.now, short(was, now, all.len()));
        // (One far away is no further than what is seen lets it come: the ones between are not painted for it.)
        board.now += by.clamp(-3, 3);
        let place = |at: i32, now: i32| middle(w, inner) + px(STEP) * (at - now) as f32;
        for slot in std::mem::take(&mut board.row) {
            slot.piece.go(place(slot.at, board.now), -px(TOP), Swing::alone())?;
            if (slot.at - board.now).abs() > 1 {
                slot.piece.surface.fade(0.0)?;
                gone.push(Box::new(slot.piece));
            } else {
                slot.piece.surface.fade(if slot.at == board.now { 1.0 } else { FAINT })?;
                board.row.push(slot);
            }
        }
        for beside in [-1, 1, 0] {
            let at = board.now + beside;
            let theme = (now as i32 + beside).rem_euclid(all.len() as i32) as usize;
            let drawn = |piece: &Piece| {
                piece.surface.paint(|dc| {
                    let line = px(1.0);
                    fill(dc, Shape { x: 0.0, y: 0.0, w, h, r: 26.0 * w / WIDE }, Color { A: 46, ..WHITE })?;
                    let within = Shape { x: line, y: line, w: w - 2.0 * line, h: h - 2.0 * line, r: 0.0 };
                    picture(&all[theme], (paint.0, paint.1), paint.2, within).into_iter().try_for_each(|(at, tint)| fill(dc, at, tint))
                })
            };
            match board.row.iter_mut().find(|slot| slot.at == at) {
                Some(slot) if slot.paint == paint => {}
                Some(slot) => {
                    drawn(&slot.piece)?;
                    slot.paint = paint;
                }
                None => {
                    let piece = board.stand.within(holds, w as u32, h as u32)?;
                    drawn(&piece)?;
                    piece.put(place(at, if first { board.now } else { before }), -px(TOP))?;
                    piece.go(place(at, board.now), -px(TOP), Swing::alone())?;
                    let seen = if beside == 0 { 1.0 } else { FAINT };
                    if first { piece.surface.visual().SetOpacity(seen)? } else {
                        piece.surface.visual().SetOpacity(0.0)?;
                        piece.surface.fade(seen)?;
                    }
                    board.row.push(Slot { at, theme, piece, paint });
                }
            }
        }
        // Its name, and what is said of it, come from the side the pictures do.
        let (name, about) = (&all[now].name[spanish as usize], &all[now].about[spanish as usize]);
        if board.said.as_ref().is_none_or(|(_, was)| was != name) {
            let aside = px(18.0) * by.signum() as f32;
            let piece = board.stand.piece(inner as u32, px(DOTS - NAME) as u32)?;
            piece.surface.paint(|dc| {
                for (pen, what, y) in [(&self.title, name, 0.0), (&self.dim, about, px(SAID - NAME))] {
                    let room = inner - px(20.0);
                    let long = pen.measure(what)?.0.min(room);
                    pen.draw(dc, what, middle(long, inner), y, room)?;
                }
                Ok(())
            })?;
            piece.put(edge, -px(NAME))?;
            if !first {
                piece.surface.enter_after(60, aside, 0.0)?;
            }
            if let Some((old, _)) = board.said.replace((piece, name.clone())) {
                old.surface.exit(-aside, 0.0)?;
                gone.push(Box::new(old));
            }
        }
        spots.extend([false, true].map(|right| (Shape { x: arrow(right).x + edge, ..arrow(right) }, Spot::Turn(right))));
        spots.extend((0..all.len()).map(|n| (Shape { x: edge + from + apart * n as f32, y: px(DOTS), w: apart, h: apart, r: apart / 2.0 }, Spot::Theme(n))));
        let mut y = high + px(GAP);

        // The colours, on the card that the darkness is on too.
        let (offered, own) = (hues(chosen.quick_accent), all[now].accent.unwrap_or(paint.2));
        let step = (inner - px(20.0)) / offered.len() as f32;
        let hue_at = |n: usize, side: f32| Shape { x: (px(10.0) + step * n as f32 + (step - side) / 2.0).round(), y: middle(side, px(HUES)), w: side, h: side, r: side / 2.0 };
        let is = offered.iter().position(|one| *one == chosen.quick_accent).unwrap_or(0);
        let long = px(HUES) + px(MIXED) + px(6.0);
        if board.hues.is_none() {
            let card = board.stand.piece(inner as u32, long as u32)?;
            card.put(edge, -y)?;
            card.surface.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, w: inner, h: long, r: px(ROUND) }, RAISED))?;
            let dots = board.stand.within(&card, inner as u32, px(HUES) as u32)?;
            let ring = Plate::new(painter, hue_at(is, px(RING)), Color { A: 0, ..WHITE })?;
            ring.edge(px(2.0), WHITE)?;
            card.surface.visual().Children()?.InsertAtTop(ring.visual())?;
            board.hues = Some((card, dots, Vec::new(), own, ring));
        }
        if let Some((_, dots, painted, of, ring)) = &mut board.hues {
            if (&*painted, *of) != (&offered, own) {
                dots.surface.paint(|dc| {
                    offered.iter().enumerate().try_for_each(|(n, one)| {
                        let tint = match one {
                            Hue::Own => own,
                            Hue::Accent => paint.2,
                            Hue::Fixed(own) => *own,
                        };
                        fill(dc, hue_at(n, px(HUE)), accent::colour(tint))?;
                        // (The theme's own says so.)
                        if n > 0 { return Ok(()) }
                        let (pen, at) = (self.quick.style.mark.tinted(accent::ink(accent::colour(tint), accent::SIGNS)), hue_at(n, px(HUE)));
                        let (gw, gh) = pen.measure("\u{E790}")?;
                        pen.draw(dc, "\u{E790}", at.x + middle(gw, at.w), at.y + middle(gh, at.h), f32::MAX)
                    })
                })?;
                (*painted, *of) = (offered.clone(), own);
            }
            ring.go(hue_at(is, px(RING)))?;
        }
        spots.extend(offered.iter().enumerate().map(|(n, one)| {
            let at = hue_at(n, px(RING));
            (Shape { x: at.x + edge, y: at.y + y, ..at }, Spot::Hue(*one))
        }));
        y += px(HUES);

        // How dark it is, as an app of the mixer: its name over its slider.
        let line = Shape { x: edge + px(14.0), y, w: inner - px(28.0), h: px(UNDER + ROW), r: 0.0 };
        let middle = px(UNDER) + px(ROW) / 2.0;
        let bar = Shape { x: px(34.0), y: px(UNDER + (ROW - THIN) / 2.0), w: line.w - px(34.0 + 44.0), h: px(THIN), r: px(THIN / 2.0) };
        let rail = Rail { bar, sign: (px(11.0), middle), count: (line.w, middle), middle: false, caption: None };
        let look = Shown { form: Slide::Bar, rail, tint: Color { A: 235, ..WHITE }.into(), rest: Color { A: 31, ..WHITE }, count: &self.face, over: None, glyph: self.glyph.clone() };
        let what = crate::say("Darkness", "Oscuridad");
        let mut laying = Laying { stand: &board.stand, old: std::mem::take(&mut board.parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        self.slider(painter, &mut laying, Key::Slide("black".into(), what.into(), (line.w as u32, 0)), (line, shows), &look, ('\u{E708}', Spot::Black, chosen.quick_black), &|dc| self.dim.draw(dc, what, px(34.0), 0.0, f32::MAX))?;
        let Laying { old, parts, spots: slides, .. } = laying;
        for p in &parts {
            p.piece.put(p.at.x, -p.at.y)?;
        }
        gone.push(Box::new(old));
        board.parts = parts;
        spots.extend(slides);
        (body.spots, body.long) = (spots, y + px(MIXED) + px(6.0));
        self.bin(gone);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{at, has, open, tell};
    use super::*;
    use crate::bar::seen::looked_at;
    use lumbak_core::settings::Look;

    #[test]
    fn the_short_way_round() {
        assert_eq!([(0, 1), (0, 14), (14, 0), (3, 3), (0, 7), (2, 12)].map(|(from, to)| short(from, to, 15)), [1, -1, 1, 0, 7, -5]);
    }

    /// From the edit mode to the themes, through them all, and back: each is seen where it is chosen, and nothing else is painted again.
    #[test]
    fn every_theme_is_chosen_in_the_panel() -> Result<()> {
        let mut chosen = Settings { look: Look::Islands, ..Settings::default() };
        let mut t = open(chosen.clone(), 1.5, (1000, 1300))?;
        t.bar.quick_edit(true);
        tell(&mut t, 3)?;
        assert!(has(&t.bar, Spot::View(Tile::Theme)));
        looked_at(&t, "themes-edited")?;
        t.bar.quick_view(Tile::Theme);
        tell(&mut t, 3)?;
        assert!(t.bar.choosing() && !t.bar.editing());
        for spot in [Spot::Back, Spot::Turn(false), Spot::Turn(true), Spot::Theme(0), Spot::Hue(Hue::Own), Spot::Black] {
            assert!(has(&t.bar, spot), "{spot:?}");
        }
        let many = theme::all().len();
        for n in 0..many {
            chosen.quick_theme = theme::all()[t.bar.next_theme(true)].id;
            t.bar.set(&chosen)?;
            tell(&mut t, 3)?;
            let Some(Content::Themes(board)) = t.bar.quick.body.as_ref().map(|body| &body.content) else { panic!("{n}") };
            assert_eq!((board.row.len(), board.now, t.bar.theme_now()), (3, n as i32 + 1, (n + 1) % many));
            assert!(t.bar.quick.parts.iter().all(|p| !p.new), "{n}");
            t.bar.quick_is_sound(chosen.quick_theme);
            if n % 5 == 3 {
                looked_at(&t, &format!("themes-{}", chosen.quick_theme))?;
            }
        }
        (chosen.quick_accent, chosen.quick_black) = (Hue::Fixed([255, 255, 255]), 60);
        t.bar.set(&chosen)?;
        tell(&mut t, 3)?;
        assert!(has(&t.bar, Spot::Hue(chosen.quick_accent)));
        // How dark it is goes with the pointer, and stays with it as the panel is told again.
        let (x, y) = at(&t.bar, Spot::Black).unwrap();
        let Some((Spot::Black, part)) = t.bar.grab(x, y)? else { panic!("the slider isn't taken") };
        assert!((part - 0.5).abs() < 0.02 && t.bar.holds(Spot::Black), "{part}");
        chosen.quick_black = 50;
        t.bar.set(&chosen)?;
        tell(&mut t, 3)?;
        assert!(t.bar.holds(Spot::Black) && t.bar.drag(x + 2000.0, y)? == Some((Spot::Black, 1.0)) && t.bar.drop_slider()?);
        // Back it is where it was opened from.
        t.bar.quick_back();
        tell(&mut t, 3)?;
        assert!(t.bar.editing() && !t.bar.viewing());
        Ok(())
    }

    /// Every name, and what is said of each, fits in the card.
    #[test]
    fn no_name_of_a_theme_is_cut() -> Result<()> {
        let mut t = open(Settings::default(), 1.0, (1000, 1300))?;
        tell(&mut t, 1)?;
        for one in theme::all() {
            for (pen, both) in [(&t.bar.title, &one.name), (&t.bar.dim, &one.about)] {
                for what in both {
                    assert!(pen.measure(what)?.0 <= WIDE - 2.0 * EDGE - 20.0, "{what}");
                }
            }
        }
        Ok(())
    }
}
