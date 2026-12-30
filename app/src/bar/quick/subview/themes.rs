//! The theme of the panel, chosen in it, out of its edit mode: a picture of the one there is with the next ones at its sides, its name
//! and the dots of them all; and under it its colour and how dark it is. The panel's own ground is already that of the theme.
//!
//! What it is written with stays lumbak's own, whatever the theme: nothing but the ground, the pictures and the names changes.
use super::*;
use crate::bar::apps::carousel::{Carousel, On, Sizes, Told};
use crate::bar::quick::style::{picture, worn};
use lumbak_core::icon_look::{Rgb, Tint as Hue};
use lumbak_core::settings::Settings;

/// The card with the pictures.
const STAGE: Sizes = Sizes { high: 326.0, picture: (170.0, 226.0), step: 186.0, top: 14.0, name: 249.0, said: 273.0, dots: 297.0 };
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

pub(super) struct Board {
    pub stand: Stand,
    pub parts: Vec<Part>,
    row: Carousel,
    paint: Option<Paint>,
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

impl Board {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Board { stand: Stand::new(painter, wide)?, parts: Vec::new(), row: Carousel::default(), paint: None, hues: None })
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
        let (all, now, spanish, mac) = (theme::all(), self.theme_now(), crate::lang::spanish(), self.is_menu());
        let (chosen, mut gone): (&Settings, Vec<Box<dyn std::any::Any>>) = (&self.chosen, Vec::new());
        let paint = (chosen.quick_accent, chosen.quick_black, accent::rgb());
        let middle = |of: f32, in_: f32| ((in_ - of) / 2.0).round();

        // The pictures.
        let first = board.row.card().is_none();
        let all_of: Vec<usize> = (0..all.len()).collect();
        let drawn = |dc: &Context, theme: usize, at: Shape| {
            let line = px(1.0);
            fill(dc, Shape { r: 26.0 * at.w / WIDE, ..at }, Color { A: 46, ..WHITE })?;
            let within = Shape { x: line, y: line, w: at.w - 2.0 * line, h: at.h - 2.0 * line, r: 0.0 };
            picture(worn(&all[theme], mac), (paint.0, paint.1), paint.2, within).into_iter().try_for_each(|(at, tint)| fill(dc, at, tint))
        };
        let told = Told { sizes: &STAGE, wide: inner, swing: None, all: &all_of, now, words: [&all[now].name[spanish as usize], &all[now].about[spanish as usize]], anew: board.paint.is_some_and(|was| was != paint), paint: &drawn };
        let on = self.tell_carousel(Some(painter), &board.stand, &mut board.row, &told, &mut gone)?;
        board.paint = Some(paint);
        if let Some(card) = board.row.card().filter(|_| first) {
            card.put(edge, 0.0)?;
        }
        let mut spots: Vec<(Shape, Spot)> = on.into_iter().filter(|(_, on)| *on != On::Picture(now)).map(|(at, on)| (Shape { x: at.x + edge, ..at }, match on {
            On::Turn(right) => Spot::Turn(right),
            On::Picture(n) | On::Dot(n) => Spot::Theme(n),
        })).collect();
        let mut y = px(STAGE.high) + px(GAP);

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
        let rail = Rail { bar, sign: (px(11.0), middle), count: (line.w, middle), middle: false };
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
            assert_eq!((board.row.painted(), t.bar.theme_now()), (3, (n + 1) % many));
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
