//! What somebody who comes from the old lumbak sees first: their old bar, as it was, becomes the new one. A window that is
//! a small screen, a few seconds of film, and it rests.
//!
//! The old bar is a likeness made here from a few of its settings ([`Old`]): nothing of the user's screen is ever looked
//! at. The same icons leave their edge, bunch up under the character and fan out when it jumps. The old glass itself
//! winds up under the apps. Between beats only the compositor runs.
//!
//! Once it rests it asks whether to bring the old settings or start fresh; closed without an answer, it is for another day.
//! From the settings it is seen again, and asks nothing.
use super::tour::{self, Frame, Lookout, Mood};
use super::welcome::{Held, turn};
use super::*;
use lumbak_compose::{Berth, Foothold, Mote, PAINTS, Puppet, Swing, ball};
use lumbak_core::edge::Edge;
use std::time::Instant;

/// The window: a screen's shape.
const SIZE: (f32, f32) = (960.0, 560.0);
/// The least there is at the sides of a bar.
const AIR: f32 = 48.0;
/// The middle of the gathered icons, and where the new bar rests.
const HEART: f32 = 262.0;
const REST: f32 = 178.0;
/// How high the gathered old glass is, and how high when it is stepped on.
const HEAP: f32 = 148.0;
const PRESSED: f32 = 116.0;
/// Where the part of the window with the words begins, and the middle of what is in it.
const UNDER: f32 = 228.0;
const WORDS: f32 = 369.0;
/// As many lines as the list has, at most: with more, the last says how many.
const LINES: usize = 6;
/// More apps than these are not shown.
const MOST: usize = 10;
/// How wide the new bar's pills are but the apps': the main one, the status and the clock.
const WIDE: [f32; 3] = [130.0, 92.0, 78.0];
/// How much bigger than on a screen the new bar is, if there is room: its icons are then as big as the old one's.
const BIG: f32 = 28.0 / ICON;
/// How wide the character is.
const FIGURE: f32 = 132.0;

/// What the old bar looked like: as much of its settings as its likeness takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Old {
    pub edge: Edge,
    /// It floated, a pill in the middle; or was against its edge, from side to side and square.
    pub floating: bool,
    /// Logical px.
    pub icon: f32,
    pub corners: f32,
    pub accent: icon_look::Rgb,
    pub pins: usize,
}

/// As it came.
impl Default for Old {
    fn default() -> Self {
        Old { edge: Edge::Bottom, floating: true, icon: 28.0, corners: 22.0, accent: [79, 157, 255], pins: 7 }
    }
}

impl Old {
    /// What can be drawn, whatever a file said.
    fn sane(self) -> Old {
        let within = |v: f32, least: f32, most: f32| if v.is_finite() { v.clamp(least, most) } else { least };
        Old { icon: within(self.icon, 16.0, 64.0), corners: within(self.corners, 0.0, 64.0), pins: self.pins.clamp(1, MOST), ..self }
    }
}

/// What a button asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// The old settings, brought here.
    Bring,
    /// None of them.
    Fresh,
    /// Nothing: it is closed.
    Leave,
}

impl Plan<'_> {
    /// What is said under the bar, `w` px across and `side` px from its sides: with `lines` (what would come along) the
    /// question, and without them that this is it.
    fn asks(&mut self, lines: Option<&[String]>, side: f32, w: f32) -> Result<()> {
        let say = crate::say::<&'static str>;
        let (mid, listed) = (self.px(WORDS - UNDER), lines.filter(|lines| !lines.is_empty()));
        let (line, buttons): (_, &[_]) = if lines.is_some() {
            (
                say("Bring your old settings along? If not, they are deleted.", "¿Traemos tus ajustes de antes? Si no, se borran."),
                &[(say("Bring my settings", "Traer mis ajustes"), Ask::Bring), (say("Start fresh", "Empezar de cero"), Ask::Fresh)],
            )
        } else {
            (say("Your old bar opened up, and became this one.", "Tu barra de antes se abrió, y es esta."), &[(say("Done", "Listo"), Ask::Leave)])
        };
        // (Beside the list it is all from the bar's own side; alone, in the middle.)
        let list = (w * 0.54).round();
        let room = if listed.is_some() { list - side - self.px(24.0) } else { w - 2.0 * side };
        let from = |wide: f32| if listed.is_some() { side } else { ((w - wide) / 2.0).round() };
        for (pen, what, y) in [(Pen::Title, say("This is the new lumbak", "Este es el nuevo lumbak"), -45.0), (Pen::Dim, line, -11.0)] {
            let wide = self.wide(pen, what)?;
            self.word(pen, what, from(wide), mid + self.px(y), room)?;
        }
        let (gap, high, y) = (self.px(10.0), self.px(36.0), mid + self.px(41.0));
        let wides = buttons.iter().map(|(what, _)| Ok((self.wide(Pen::Face, what)? + self.px(44.0)).max(self.px(104.0)))).collect::<Result<Vec<_>>>()?;
        let mut x = from(wides.iter().sum::<f32>() + gap * (wides.len() - 1) as f32);
        for (n, ((what, ask), wide)) in buttons.iter().zip(wides).enumerate() {
            let at = Shape { x, y: y - high / 2.0, w: wide, h: high, r: high / 2.0 };
            if n == 0 { self.moving.push(Moving { at, opacity: 1.0, knob: false }) } else { self.fill(at, RAISED) }
            let word = self.wide(Pen::Face, what)?;
            self.word(Pen::Face, what, x + ((wide - word) / 2.0).round(), y, f32::MAX)?;
            self.spots.push((at, Act::Scene(*ask)));
            x += wide + gap;
        }
        let Some(lines) = listed else { return Ok(()) };
        let shown = if lines.len() > LINES { LINES - 1 } else { lines.len() };
        let (each, pad) = (self.px(36.0), self.px(8.0));
        let rows = shown + (shown < lines.len()) as usize;
        let card = Shape { x: list, y: mid - (each * rows as f32 / 2.0).round() - pad, w: w - side - list, h: each * rows as f32 + 2.0 * pad, r: self.px(16.0) };
        self.fill(card, RAISED);
        let (sign, text) = (card.x + self.px(18.0), card.x + self.px(46.0));
        let room = card.x + card.w - self.px(16.0) - text;
        let row = |n: usize| card.y + pad + each * (n as f32 + 0.5);
        for (n, line) in lines[..shown].iter().enumerate() {
            self.word(Pen::Glyph, "\u{E73E}", sign, row(n), f32::MAX)?;
            self.word(Pen::Face, line, text, row(n), room)?;
        }
        if rows > shown {
            let more = say("and {many} more", "y {many} más").replace("{many}", &(lines.len() - shown).to_string());
            self.word(Pen::Dim, &more, text, row(shown), room)?;
        }
        Ok(())
    }
}

/// What there is to click: the offer, and the cross. By their number in `Stage::leaves`.
const PARTS: usize = 2;
const OFFER: usize = 0;

/// Where that part is in the window.
fn part_at(n: usize, scale: f32, (w, h): (f32, f32)) -> Shape {
    let px = |v: f32| (v * scale).round();
    match n {
        OFFER => Shape { x: 0.0, y: px(UNDER), w, h: h - px(UNDER), r: 0.0 },
        _ => Shape { x: w - px(CORNER + TOP.0), y: px(CORNER), w: px(TOP.0), h: px(TOP.1), r: px(10.0) },
    }
}

fn plan<'a>(n: usize, lines: Option<&[String]>, side: f32, texts: &'a [Text; 7], scale: f32, size: (f32, f32)) -> Result<Plan<'a>> {
    let (mut plan, at) = (Plan::new(texts, scale), part_at(n, scale, size));
    if n == OFFER {
        plan.asks(lines, side, at.w)?;
    } else {
        let sign = "\u{E711}";
        let wide = plan.wide(Pen::Glyph, sign)?;
        plan.word(Pen::Glyph, sign, ((at.w - wide) / 2.0).round(), at.h / 2.0, f32::MAX)?;
        plan.spots.push((Shape { x: 0.0, y: 0.0, ..at }, Act::Scene(Ask::Leave)));
    }
    Ok(plan)
}

/// A moment of the film.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Beat {
    /// The old bar leaves its edge and gathers its icons in the middle.
    Gather,
    /// Lumbak wakes on the old glass.
    Wake,
    /// It crouches and squeezes the glass under it.
    Press,
    /// Its leap sends the icons out to the new bar.
    Give,
    /// All four pills rise together.
    Rest,
    Offer,
}

impl Beat {
    fn says(self) -> &'static str {
        match self {
            Beat::Gather => "the icons gather",
            Beat::Wake => "lumbak wakes",
            Beat::Press => "the glass gives under it",
            Beat::Give => "the icons fan out",
            Beat::Rest => "the bar rises",
            Beat::Offer => "the offer comes in",
        }
    }
}

/// One wake-up per change of direction, and none for the film once the offer is there.
const FILM: [(Beat, u32); 6] = [
    (Beat::Gather, 680), (Beat::Wake, 560), (Beat::Press, 660),
    (Beat::Give, 240), (Beat::Rest, 660), (Beat::Offer, 320),
];

type Point = (f32, f32);

/// The old bar in a window of `size`, all in its px.
struct Strip {
    at: Shape,
    icon: f32,
    /// The button of Start, and the pins.
    icons: Vec<Point>,
    /// Its line, and the marks under the open apps.
    boxes: Vec<(Shape, Color)>,
    signs: [Point; 3],
    clock: Point,
    /// What a logical px of it is.
    k: f32,
}

fn strip(old: &Old, size: (f32, f32), scale: f32) -> Strip {
    // (Laid out as if at the bottom, and turned to its edge.)
    let (long, deep) = old.edge.pair(size);
    let (slot, pad) = (old.icon + 14.0, 14.0);
    let (apps, end) = (slot * (old.pins + 1) as f32 + 13.0, 3.0 * 32.0 + 52.0);
    let all = 2.0 * pad + apps + end;
    let k = scale * ((long / scale - 2.0 * AIR) / all).min(1.0);
    let px = |v: f32| (v * k).round();
    let high = px(old.icon + 24.0);
    let (x, w, off) = if old.floating { (((long - px(all)) / 2.0).round(), px(all), px(10.0)) } else { (0.0, long, 0.0) };
    let y = deep - high - off;
    let turn = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        let [x, y, w, h] = old.edge.turn([x, y, w, h], deep);
        Shape { x, y, w, h, r }
    };
    let point = |x: f32, y: f32| {
        let at = turn(x, y, 0.0, 0.0, 0.0);
        (at.x.round(), at.y.round())
    };
    // (Docked, its apps are in the middle, or as near it as what is at its end lets them.)
    let tail = x + w - px(pad + end);
    let (mid, first) = (y + high / 2.0, if old.floating { x + px(pad) } else { ((long - px(apps)) / 2.0).round().min(tail - px(apps)) });
    let slot_at = |n: usize| first + px(slot * (n as f32 + 0.5) + if n > 0 { 13.0 } else { 0.0 });
    let icons = (0..=old.pins).map(|n| point(slot_at(n), mid)).collect();
    let mut boxes = vec![(turn(first + px(slot + 6.0), mid - px(9.0), px(1.0).max(1.0), px(18.0), 0.0), Color { A: 56, ..WHITE })];
    // (The first is the one in front.)
    for (n, wide, tint) in [(1, 14.0, accent::colour(old.accent)), (2, 5.0, Color { A: 128, ..WHITE }), (4, 5.0, Color { A: 128, ..WHITE })].into_iter().filter(|mark| mark.0 <= old.pins) {
        boxes.push((turn(slot_at(n) - px(wide / 2.0), y + high - px(7.0), px(wide), px(4.0), px(2.0)), tint));
    }
    let signs = [0.5, 1.5, 2.5].map(|n| point(tail + px(32.0 * n), mid));
    Strip { at: turn(x, y, w, high, if old.floating { px(old.corners).min(high / 2.0) } else { 0.0 }), icon: px(old.icon), icons, boxes, signs, clock: point(tail + px(96.0 + 26.0), mid), k }
}

/// The new bar, its middle `mid` px down the window.
struct Row {
    /// The main one, the apps, the status and the clock.
    pills: [Shape; 4],
    icon: f32,
    icons: Vec<Point>,
    k: f32,
}

/// Which of them is the apps'.
const APPS: usize = 1;

fn row(pins: usize, wide: f32, mid: f32, scale: f32) -> Row {
    let apps = 2.0 * PAD + SLOT * (pins + 1) as f32;
    let all = WIDE.iter().sum::<f32>() + apps + 3.0 * GAP;
    let k = scale * ((wide / scale - 2.0 * AIR) / all).min(BIG);
    let px = |v: f32| (v * k).round();
    let mut x = ((wide - px(all)) / 2.0).round();
    let high = px(HEIGHT);
    let pills = [WIDE[0], apps, WIDE[1], WIDE[2]].map(|w| {
        let at = Shape { x, y: (mid - high / 2.0).round(), w: px(w), h: high, r: high / 2.0 };
        x += at.w + px(GAP);
        at
    });
    let icons = (0..=pins).map(|n| ((pills[APPS].x + px(PAD + SLOT * (n as f32 + 0.5))).round(), mid)).collect();
    Row { pills, icon: px(ICON), icons, k }
}

/// `n` things in two rows around `mid`, `apart` px from one to the next.
fn heap(n: usize, mid: Point, apart: f32) -> Vec<Point> {
    let first = n.div_ceil(2);
    let place = |i: usize| {
        let (row, i, of) = if i < first { (0.0, i, first) } else { (1.0, i - first, n - first) };
        (mid.0 + (i as f32 - (of as f32 - 1.0) / 2.0) * apart, mid.1 + (row - 0.5) * apart)
    };
    (0..n).map(place).collect()
}

/// A glass around `mid`.
fn around(mid: Point, (w, h): (f32, f32)) -> Shape {
    Shape { x: (mid.0 - w / 2.0).round(), y: (mid.1 - h / 2.0).round(), w, h, r: h / 2.0 }
}

fn middle(at: Shape) -> Point {
    (at.x + at.w / 2.0, at.y + at.h / 2.0)
}

/// The apps are nobody's: a sign each.
const SIGNS: [&str; MOST] = ["\u{E8B7}", "\u{E774}", "\u{E715}", "\u{E8D6}", "\u{E943}", "\u{E8BD}", "\u{E91B}", "\u{E787}", "\u{E719}", "\u{E722}"];
/// The network, the sound and the battery.
const STATUS: [&str; 3] = ["\u{E701}", "\u{E767}", "\u{E83F}"];

/// What the old bar's glass was over what is behind.
const PALE: Color = Color { A: 20, ..WHITE };
/// From light to the bar's own glass, by way of the accent.
const COOLS: u32 = 850;

fn draw_mid(dc: &Context, text: &Text, what: &str, (x, y): Point) -> Result<()> {
    let (w, h) = text.measure(what)?;
    text.draw(dc, what, x - w / 2.0, y - h / 2.0, f32::MAX)
}

/// All that is seen in the window, in its places of before or, if it `rests`, of after.
struct Stage {
    /// What holds the rest; and in it, what holds the glasses.
    all: Surface,
    row: Surface,
    /// The light behind, in the old accent and in the new one; and the one that crosses the window.
    halos: [Mote; 2],
    flare: Mote,
    /// The old bar, which is the apps' pill after.
    bar: Glass,
    pills: Vec<Glass>,
    /// All the old bar has but its icons.
    face: Mote,
    icons: Vec<Mote>,
    /// What each pill says.
    told: [Surface; 4],
    puppet: Option<Puppet>,
    /// What there is to click, and whether it is there yet: it is painted before the film begins.
    leaves: [Frame; PARTS],
    _card: Option<Plate>,
    offered: bool,
    /// Where everything goes.
    size: (f32, f32),
    scale: f32,
    new: Row,
    rest: Row,
}

impl Stage {
    fn new(painter: &Painter, window: &Window, old: &Old, lines: Option<&[String]>, rests: bool) -> Result<Stage> {
        let (size, on) = (window.fit(SIZE.0, SIZE.1), window.scale());
        let scale = on * (size.0 / (SIZE.0 * on)).min(size.1 / (SIZE.1 * on)).min(1.0);
        let px = |v: f32| (v * scale).round();
        let (was, new, rest) = (strip(old, size, scale), row(old.pins, size.0, px(HEART), scale), row(old.pins, size.0, px(REST), scale));
        let (all, there) = (Surface::new(painter, 1, 1)?, Surface::new(painter, 1, 1)?);
        let over = all.visual().Children()?;

        // The lights: one small picture each, which only gets bigger.
        let light = |tint: Color, at: Berth| {
            let clear = |part: u8| Color { A: part, ..tint };
            let side = 256.0;
            let mote = Mote::new(painter, (side, side), at, |dc| {
                ball(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: 0.0 }, (0.5, 0.5), &[(0.0, clear(200)), (0.25, clear(130)), (0.55, clear(44)), (0.8, clear(10)), (1.0, clear(0))])
            })?;
            mote.visual().SetOpacity(0.0)?;
            over.InsertAtTop(mote.visual())?;
            Ok::<_, windows::core::Error>(mote)
        };
        let old_light = Berth { mid: middle(was.at), size: (was.at.w.max(px(200.0)) * 1.5, was.at.h.max(px(200.0)) * 1.5) };
        let halos = [light(accent::colour(old.accent), old_light)?, light(accent::now(), if rests { glow(&rest, size) } else { Berth { mid: (size.0 / 2.0, px(HEART)), size: (px(400.0), px(300.0)) } })?];
        halos[rests as usize].visual().SetOpacity(if rests { DUSK } else { DAWN })?;
        over.InsertAtTop(there.visual())?;
        let flare = light(WHITE, Berth { mid: (size.0 / 2.0, px(HEART)), size: (px(260.0), px(120.0)) })?;

        let (at, tint) = if rests { (rest.pills[APPS], painter.dyed(TINT)) } else { (was.at, PALE) };
        let bar = Glass::within(painter, there.visual(), scale, at, tint)?;

        let ink = |size: f32, weight, tint| Text::new(painter, size, weight, tint);
        let (small, sign) = (ink((13.0 * was.k).round(), 500, WHITE)?, Text::glyphs(painter, (16.0 * was.k).round(), WHITE)?);
        let clock = crate::clock(false, false).0;
        let face = Mote::new(painter, (was.at.w, was.at.h), Berth { mid: middle(was.at), size: (was.at.w, was.at.h) }, |dc| {
            let (x, y) = (was.at.x, was.at.y);
            was.boxes.iter().try_for_each(|(at, tint)| fill(dc, Shape { x: at.x - x, y: at.y - y, ..*at }, *tint))?;
            STATUS.iter().zip(was.signs).try_for_each(|(what, at)| draw_mid(dc, &sign, what, (at.0 - x, at.1 - y)))?;
            draw_mid(dc, &small, &clock, (was.clock.0 - x, was.clock.1 - y))
        })?;
        over.InsertAtTop(face.visual())?;
        if rests {
            face.visual().SetOpacity(0.0)?;
        }

        // Painted as big as they are ever seen: at the end, or as they were if they were bigger.
        let side = was.icon.max(new.icon);
        let mark = Text::glyphs(painter, (side * 0.56).round(), Color { A: 255, R: 30, G: 34, B: 44 })?;
        let icons = (0..=old.pins).map(|n| {
            let (from, to) = (Berth::square(was.icons[n], was.icon), Berth::square(rest.icons[n], rest.icon));
            let mote = Mote::new(painter, (side, side), if rests { to } else { from }, |dc| {
                if n == 0 {
                    return four(dc, side);
                }
                fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side * 0.24 }, Color { A: 236, ..WHITE })?;
                draw_mid(dc, &mark, SIGNS[n - 1], (side / 2.0, side / 2.0))
            })?;
            over.InsertAtTop(mote.visual())?;
            Ok(mote)
        });
        let icons = icons.collect::<Result<Vec<_>>>()?;

        let told = says(painter, &new, old.pins, &clock)?;
        let (texts, side) = (pens(painter, scale, 24.0)?, rest.pills[0].x.min(px(64.0)));
        let at = part_at(OFFER, scale, size);
        let mut words = plan(OFFER, lines, side, &texts, scale, size)?;
        let card = if lines.is_some_and(|l| !l.is_empty()) {
            words.fills.pop().map(|(at, tint)| Plate::new(painter, at, tint)).transpose()?
        } else { None };
        let left = |y: f32, h| Shape { x: 0.0, y: px(WORDS - UNDER) + px(y), w: card.as_ref().map_or(at.w, |card| card.to().x), h: px(h), r: 0.0 };
        let mut areas = vec![left(-65.0, 40.0), left(-25.0, 32.0)];
        areas.extend(words.spots.iter().map(|(at, _)| *at));
        if let Some(card) = &card {
            let at = card.to();
            for i in 0..lines.map_or(0, |l| l.len().min(LINES)) {
                areas.push(Shape { y: at.y + px(8.0) + px(36.0) * i as f32, h: px(36.0), ..at });
            }
        }
        let offer = Frame::new(painter, words, at, &areas)?;
        if let Some(card) = &card {
            offer.back.visual().Children()?.InsertAtBottom(card.visual())?;
        }
        let at = part_at(1, scale, size);
        let close = Frame::new(painter, plan(1, lines, side, &texts, scale, size)?, at, &[Shape { x: 0.0, y: 0.0, ..at }])?;
        let leaves = [offer, close];
        leaves[OFFER].back.visual().SetOpacity(if rests { 1.0 } else { 0.0 })?;
        for leaf in &leaves {
            over.InsertAtTop(leaf.back.visual())?;
        }
        let mut stage = Stage { all, row: there, halos, flare, bar, pills: Vec::new(), face, icons, told, puppet: None, leaves, _card: card, offered: rests, size, scale, new, rest };
        stage.bar.rest(stage.told[APPS].visual())?;
        stage.bar.hold(stage.told[APPS].visual())?;
        if rests {
            stage.part(painter, None, painter.dyed(TINT))?;
            stage.puppet = Some(tour::character(painter, stage.px(FIGURE), stage.stands(), false)?);
            stage.show_puppet()?;
        } else {
            stage.told.iter().try_for_each(|said| said.visual().SetOpacity(0.0))?;
        }
        window.hold(stage.all.visual())?;
        Ok(stage)
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// The pills but the apps', all where that is now (`from`) or each in its last place.
    fn part(&mut self, painter: &Painter, from: Option<Shape>, tint: Color) -> Result<()> {
        for n in (0..4).filter(|n| *n != APPS) {
            let pill = Glass::within(painter, self.row.visual(), self.scale, from.unwrap_or(self.rest.pills[n]), tint)?;
            pill.rest(self.told[n].visual())?;
            pill.hold(self.told[n].visual())?;
            self.pills.push(pill);
        }
        Ok(())
    }

    /// Where the character stands: on the main pill.
    fn stands(&self) -> Foothold {
        let on = self.rest.pills[0];
        Foothold { mid: on.x + on.w / 2.0, foot: on.y, side: self.px(FIGURE) }
    }

    fn show_puppet(&self) -> Result<()> {
        self.puppet.iter().try_for_each(|puppet| self.all.visual().Children()?.InsertAtTop(puppet.visual()))
    }

    /// The four glasses go to their places in `row`, and the icons with theirs.
    fn settle(&self, row: &Row, swing: Swing) -> Result<()> {
        let others = [0, 2, 3].map(|n| row.pills[n]);
        self.bar.go_as(row.pills[APPS], swing)?;
        self.pills.iter().zip(others).try_for_each(|(pill, at)| pill.go_as(at, swing))?;
        self.icons.iter().zip(&row.icons).try_for_each(|(icon, at)| icon.go(Berth::square(*at, row.icon), swing))
    }

    fn beat(&mut self, painter: &Painter, beat: Beat) -> Result<()> {
        let heart = (self.size.0 / 2.0, self.px(HEART));
        let (n, side) = (self.icons.len(), self.new.icon);
        // As wide as its icons in two rows are, and some air.
        let hold = (n.div_ceil(2) as f32 * self.px(44.0) + self.px(84.0), self.px(HEAP));
        let gather = |swing, times: f32, apart: f32| {
            self.icons.iter().zip(heap(n, heart, apart)).try_for_each(|(icon, at)| icon.go(Berth::square(at, side * times), swing))
        };
        match beat {
            Beat::Gather => {
                let swing = Swing::slow(0.082);
                self.bar.go_as(around(heart, hold), swing)?;
                self.face.go(Berth { mid: heart, size: (hold.0 * 0.6, hold.1 * 0.3) }, swing)?;
                self.face.show(0.0, 260)?;
                gather(swing, 0.9, self.px(38.0))?;
                for (i, icon) in self.icons.iter().enumerate() {
                    let bend = if i < n.div_ceil(2) { -30.0 } else { 30.0 };
                    icon.arc(self.px(bend), 350 + 16 * i as u32)?;
                }
                self.halos[0].go(Berth { mid: heart, size: (self.px(560.0), self.px(420.0)) }, swing)?;
                self.halos[0].show(0.7, 700)
            }
            Beat::Wake => {
                let on = Foothold { mid: heart.0, foot: heart.1 - hold.1 / 2.0, side: self.px(FIGURE) };
                let puppet = tour::character(painter, on.side, Foothold { side: 1.0, ..on }, true)?;
                puppet.hop(&[on], 0)?;
                Mood::Wake.say(&puppet, 0)?;
                self.puppet = Some(puppet);
                self.show_puppet()
            }
            Beat::Press => {
                let swing = Swing::slow(0.039);
                let low = around(heart, (hold.0 * 1.2, self.px(PRESSED)));
                self.bar.go_as(low, swing)?;
                self.bar.cool(&[(1.0, accent::now())], 220)?;
                gather(swing, 0.8, self.px(32.0))?;
                if let Some(puppet) = &self.puppet {
                    puppet.ride(Foothold { mid: heart.0, foot: low.y, side: self.px(FIGURE) }, swing)?;
                    Mood::Nod.say(puppet, 0)?;
                }
                self.halos[0].show(0.92, 220)?;
                self.flare.show(0.38, 220)
            }
            Beat::Give => {
                self.part(painter, Some(self.bar.now()), accent::now())?;
                self.settle(&self.new, Swing::grows())?;
                for (i, icon) in self.icons.iter().enumerate() {
                    let spread = (i as f32 - (n - 1) as f32 * 0.5).abs();
                    icon.arc(self.px(-18.0 - spread * 8.0), 380 + 24 * i as u32)?;
                }
                if let Some(puppet) = &self.puppet {
                    puppet.hop(&[Foothold { foot: self.new.pills[0].y, ..self.stands() }], 0)?;
                }
                let cools = [(0.22, accent::now()), (0.50, Color { A: 166, ..accent::now() }), (1.0, painter.dyed(TINT))];
                self.pills.iter().chain([&self.bar]).try_for_each(|pill| pill.cool(&cools, COOLS))?;
                for (i, said) in self.told.iter().enumerate() {
                    said.fade_after(340 + i as u32 * 45, 1.0)?;
                }
                let slow = Swing::slow(0.10);
                self.flare.go(Berth { mid: heart, size: (self.size.0 * 1.8, self.px(20.0)) }, slow)?;
                self.flare.show(0.0, 460)?;
                self.halos[0].show(0.0, 420)?;
                self.halos[1].go(glow(&self.new, self.size), slow)?;
                self.halos[1].show(0.7, 240)
            }
            Beat::Rest => {
                self.settle(&self.rest, Swing::alone())?;
                self.halos[1].go(glow(&self.rest, self.size), Swing::alone())?;
                // (It goes up on its pill, as the pill goes: in a hop of its own it was over the pill's words for a moment.)
                if let Some(puppet) = &self.puppet {
                    puppet.ride(self.stands(), Swing::alone())?;
                    Mood::Delight.say(puppet, 200)?;
                }
                self.halos[1].show(DUSK, 650)
            }
            Beat::Offer => {
                self.offered = true;
                self.leaves[OFFER].back.fade(1.0)?;
                self.leaves[OFFER].enter(self.scale, 0)
            }
        }
    }

    /// Skipping retargets the same glasses and icons from wherever Windows has them.
    fn finish(&mut self, painter: &Painter) -> Result<()> {
        if self.pills.is_empty() {
            self.part(painter, Some(self.bar.now()), PALE)?;
        }
        self.face.show(0.0, 100)?;
        self.flare.show(0.0, 100)?;
        self.halos[0].show(0.0, 150)?;
        for icon in &self.icons {
            icon.arc(0.0, 160)?;
        }
        for glass in self.pills.iter().chain([&self.bar]) {
            glass.cool(&[(1.0, painter.dyed(TINT))], 240)?;
        }
        for text in &self.told {
            text.fade_after(180, 1.0)?;
        }
        if self.puppet.is_none() {
            let at = self.stands();
            self.puppet = Some(tour::character(painter, at.side, Foothold { side: 1.0, ..at }, true)?);
            self.show_puppet()?;
        }
        self.beat(painter, Beat::Rest)?;
        self.beat(painter, Beat::Offer)
    }

    /// What can be clicked at that point: the part, and which of its spots.
    fn under(&self, (x, y): Point) -> Option<(usize, usize)> {
        (0..PARTS).rev().filter(|&n| n != OFFER || self.offered).find_map(|n| {
            let at = part_at(n, self.scale, self.size);
            self.leaves[n].spots.iter().position(|(spot, _)| inside(spot, x - at.x, y - at.y)).map(|i| (n, i))
        })
    }
}

/// How much is seen of the light behind the old bar, and of the one the new bar keeps.
const DAWN: f32 = 0.4;
const DUSK: f32 = 0.42;

/// The light behind the new bar: from side to side, and low.
fn glow(row: &Row, size: (f32, f32)) -> Berth {
    Berth { mid: (size.0 / 2.0, row.icons[0].1), size: (size.0 * 1.3, size.1 * 0.62) }
}

/// The old button of Start, which the new one has too: four squares.
fn four(dc: &Context, side: f32) -> Result<()> {
    let u = side * 0.88 / 24.0;
    let at = |n: f32| side * 0.06 + (3.0 + n * 10.0) * u;
    [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].into_iter().try_for_each(|(x, y)| fill(dc, Shape { x: at(x), y: at(y), w: 8.0 * u, h: 8.0 * u, r: 2.2 * u }, Color { A: 235, ..WHITE }))
}

/// What the pills say, each as big as its pill.
fn says(painter: &Painter, new: &Row, pins: usize, clock: &str) -> Result<[Surface; 4]> {
    let px = |v: f32| (v * new.k).round();
    let (text, sign) = (Text::new(painter, px(13.0), 600, WHITE)?, Text::glyphs(painter, px(GLYPH), WHITE)?);
    let paint = |n: usize| {
        let (w, h) = (new.pills[n].w, new.pills[n].h);
        let there = Surface::new(painter, w as u32, h as u32)?;
        there.paint(|dc| match n {
            0 => draw_mid(dc, &text, crate::greeting_now(), (w / 2.0, h / 2.0)),
            APPS => [(1, 14.0, accent::now()), (2, 5.0, Color { A: 153, ..WHITE }), (4, 5.0, Color { A: 153, ..WHITE })].into_iter().filter(|mark| mark.0 <= pins).try_for_each(|(n, wide, tint)| {
                let mid = new.icons[n].0 - new.pills[APPS].x;
                fill(dc, Shape { x: mid - (px(wide) / 2.0).round(), y: h - px(5.5), w: px(wide), h: px(3.0), r: px(1.5) }, tint)
            }),
            2 => STATUS.iter().enumerate().try_for_each(|(n, what)| draw_mid(dc, &sign, what, (w / 2.0 + (n as f32 - 1.0) * px(SIGN), h / 2.0))),
            _ => draw_mid(dc, &text, clock, (w / 2.0, h / 2.0)),
        })?;
        Ok::<_, windows::core::Error>(there)
    };
    Ok([paint(0)?, paint(1)?, paint(2)?, paint(3)?])
}

fn title() -> &'static str {
    crate::say("The new lumbak", "El nuevo lumbak")
}

/// The window, while it is there. Dropped, nothing of it is left.
pub struct Scene {
    old: Old,
    /// What would come along, if that is asked.
    lines: Option<Vec<String>>,
    held: Option<Held>,
    /// What the light is on, and whether the keys put it there.
    hot: Option<(usize, usize)>,
    keyed: bool,
    /// The monitor's scale it is painted for.
    on: f32,
    stage: Stage,
    /// The beats still to come, and the timer of the first of them (0: it rests).
    film: &'static [(Beat, u32)],
    timer: usize,
    began: Instant,
    moves: bool,
    pointer: Option<Point>,
    lookout: Lookout,
    /// How many clicks there have been on the character.
    pats: usize,
    window: Window,
}

impl Scene {
    /// It begins, in the middle of `monitor`; or, if it is there, it comes to the front. With `lines`, a few words each,
    /// it asks at its end whether to bring what they say; without them it is only to be seen.
    pub fn open(open: &mut Option<Scene>, engine: &Engine, painter: &Painter, old: Old, lines: Option<Vec<String>>, monitor: RECT) -> Result<()> {
        if open.is_none() {
            *open = Some(Scene::new(engine, painter, old, lines, monitor, welcome::moves())?);
        }
        open.iter().for_each(|open| front(open.window.hwnd()));
        Ok(())
    }

    /// Not shown yet.
    fn new(engine: &Engine, painter: &Painter, old: Old, lines: Option<Vec<String>>, monitor: RECT, moves: bool) -> Result<Scene> {
        let (window, old) = (Window::new(engine, Some(heard), title(), monitor, PANE)?, old.sane());
        let stage = Stage::new(painter, &window, &old, lines.as_deref(), !moves)?;
        let mut scene = Scene { old, lines, held: None, hot: None, keyed: false, on: window.scale(), stage, film: if moves { &FILM } else { &[] }, timer: 0, began: Instant::now(), moves, pointer: None, lookout: Lookout::default(), pats: 0, window };
        scene.tell(if moves { "the old bar at its edge, whole" } else { "the offer" });
        scene.wait();
        Ok(scene)
    }

    pub fn leave(&mut self) {
        self.still();
        self.lookout.keep(false);
        self.window.leave();
    }

    pub fn is(&self, h: HWND) -> bool {
        self.window.hwnd() == h
    }

    /// In a trial, what is on screen from now on (and how much has been painted: from its start to its rest, nothing).
    fn tell(&self, what: &str) {
        if TRIAL.load(Relaxed) {
            eprintln!("moved at {} ms: {what} ({} paints so far)", self.began.elapsed().as_millis(), PAINTS.load(Relaxed));
        }
    }

    fn wait(&mut self) {
        self.timer = self.film.first().map_or(0, |(_, ms)| unsafe { SetTimer(None, 0, *ms, None) });
    }

    fn still(&mut self) {
        if self.timer != 0 {
            unsafe { _ = KillTimer(None, self.timer) };
            self.timer = 0;
        }
    }

    pub fn ticks(&self, timer: usize) -> bool {
        self.timer == timer && timer != 0
    }

    /// The character looks at the pointer wherever it is. Asked at every turn of the loop.
    pub fn watch(&mut self) -> Result<()> {
        let there = self.moves && self.stage.puppet.is_some() && self.pointer.is_none();
        self.lookout.keep(there && !unsafe { IsIconic(self.window.hwnd()) }.as_bool());
        if let (Some(at), Some(puppet)) = (self.lookout.sees(&self.window), &self.stage.puppet) {
            puppet.watch(Some(at))?;
        }
        Ok(())
    }

    /// The next beat.
    pub fn tick(&mut self, painter: &Painter) -> Result<()> {
        self.still();
        let Some(((beat, _), rest)) = self.film.split_first() else { return Ok(()) };
        self.film = rest;
        self.tell(beat.says());
        self.stage.beat(painter, *beat)?;
        if *beat == Beat::Wake && let Some(puppet) = &self.stage.puppet {
            puppet.watch(self.pointer)?;
        }
        self.wait();
        Ok(())
    }

    /// All of it painted anew, as it is at its end: another scale, another language, or the painting device was lost.
    pub fn renew(&mut self, painter: &Painter) -> Result<()> {
        unsafe { _ = SetWindowTextW(self.window.hwnd(), &windows::core::HSTRING::from(title())) };
        self.still();
        (self.film, self.held, self.hot, self.keyed) = (&[], None, None, false);
        self.on = self.window.scale();
        self.stage = Stage::new(painter, &self.window, &self.old, self.lines.as_deref(), true)?;
        if self.moves {
            let at = self.stage.stands();
            let puppet = tour::character(painter, at.side, at, true)?;
            puppet.watch(self.pointer)?;
            self.stage.puppet = Some(puppet);
            self.stage.show_puppet()?;
        }
        Ok(())
    }

    fn skip(&mut self, painter: &Painter) -> Result<()> {
        self.still();
        self.film = &[];
        self.stage.finish(painter)?;
        self.point(self.pointer)
    }

    fn light(&mut self) -> Result<()> {
        let pressed = self.hot.is_some_and(|hot| self.held == Some(Held::Thing(hot)));
        for (n, leaf) in self.stage.leaves.iter_mut().enumerate() {
            let on = self.hot.filter(|hot| hot.0 == n).map(|hot| (leaf.spots[hot.1].0, pressed));
            leaf.light(on, self.stage.scale, self.moves)?;
        }
        Ok(())
    }

    fn point(&mut self, at: Option<Point>) -> Result<()> {
        self.pointer = at;
        if self.moves && let Some(puppet) = &self.stage.puppet {
            puppet.watch(at)?;
        }
        (self.hot, self.keyed) = (at.and_then(|at| self.stage.under(at)), false);
        self.light()
    }

    /// A click on that, or Enter.
    fn press(&self, (n, i): (usize, usize)) -> Said {
        match self.stage.leaves[n].spots.get(i) {
            Some((_, Act::Scene(Ask::Leave))) => Said::Close,
            Some((_, Act::Scene(ask))) => Said::Scene(*ask),
            _ => Said::Nothing,
        }
    }

    /// A key or click that brings up the offer must never also answer it.
    pub fn hear(&mut self, e: &Event, painter: &Painter) -> Result<Said> {
        // (In a trial the clicks are posted: Windows holds no pointer for them.)
        let (h, trial) = (self.window.hwnd(), cfg!(test) || TRIAL.load(Relaxed));
        match *e {
            Event::Move(..) if self.held.is_some() && !trial && unsafe { GetCapture() } != h => self.let_go(painter)?,
            Event::Move(_, x, y) => {
                if let Some(Held::Window(from_x, from_y)) = self.held {
                    let at = self.window.at();
                    self.window.put(at.left + (x - from_x) as i32, at.top + (y - from_y) as i32);
                } else {
                    self.point(Some((x, y)))?;
                }
            }
            Event::Out(_) if !trial => self.point(None)?,
            Event::Press(_, x, y) => {
                self.point(Some((x, y)))?;
                if self.moves && self.hot.is_none() && self.on_character(x, y) && let Some(puppet) = &self.stage.puppet {
                    Mood::patted(self.pats).say(puppet, 0)?;
                    self.pats += 1;
                }
                self.held = Some(self.hot.map_or(Held::Window(x, y), Held::Thing));
                if !trial {
                    unsafe { SetCapture(h) };
                }
                self.light()?;
            }
            Event::Click(_, x, y) => {
                let held = self.held;
                if !trial {
                    unsafe { _ = ReleaseCapture() };
                }
                self.let_go(painter)?;
                self.point(Some((x, y)))?;
                if !self.stage.offered && let Some(Held::Window(a, b)) = held && (a - x).abs() + (b - y).abs() < 3.0 && !self.on_character(x, y) {
                    self.skip(painter)?;
                    return Ok(Said::Nothing);
                }
                if let (Some(Held::Thing(down)), Some(up)) = (held, self.hot)
                    && down == up
                {
                    return Ok(self.press(up));
                }
            }
            Event::Key(_, ESC | CLOSE) => return Ok(Said::Close),
            Event::Key(_, 0x0D | 0x20 | 0x09 | 0x25..=0x28) if !self.stage.offered => self.skip(painter)?,
            Event::Key(_, code) if self.stage.offered => {
                let lit = self.hot.filter(|_| self.keyed);
                match code {
                    // (With nothing lit, Enter is the lit button.)
                    0x0D => return Ok(self.press(lit.unwrap_or((OFFER, 0)))),
                    0x20 => return Ok(lit.map_or(Said::Nothing, |hot| self.press(hot))),
                    0x09 | 0x25..=0x28 => {
                        let back = matches!(code, 0x25 | 0x26) || code == 0x09 && shifted();
                        (self.hot, self.keyed) = (Some(turn(&self.stage.leaves, lit, back)), true);
                        if self.moves && let Some((n, i)) = self.hot && let Some(puppet) = &self.stage.puppet {
                            let at = part_at(n, self.stage.scale, self.stage.size);
                            let (x, y) = middle(self.stage.leaves[n].spots[i].0);
                            puppet.watch(Some((x + at.x, y + at.y)))?;
                            Mood::Nod.say(puppet, 0)?;
                        }
                        self.light()?;
                    }
                    _ => {}
                }
            }
            Event::Display(_) if self.held.is_none() && self.window.scale() != self.on => self.renew(painter)?,
            _ => {}
        }
        Ok(Said::Nothing)
    }

    fn on_character(&self, x: f32, y: f32) -> bool {
        let at = match self.film.first().map(|b| b.0) {
            Some(Beat::Press | Beat::Give) => Foothold { mid: self.stage.size.0 / 2.0, foot: self.stage.px(HEART - HEAP / 2.0), ..self.stage.stands() },
            Some(Beat::Rest) => Foothold { foot: self.stage.new.pills[0].y, ..self.stage.stands() },
            _ => self.stage.stands(),
        };
        self.stage.puppet.is_some() && tour::near(at, x, y)
    }

    /// The button came up, or the pointer is somebody else's.
    fn let_go(&mut self, painter: &Painter) -> Result<()> {
        // (Carried to a monitor of another scale, it takes its size there only now.)
        if matches!(self.held.take(), Some(Held::Window(..))) && self.window.scale() != self.on {
            return self.renew(painter);
        }
        self.light()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        self.still();
    }
}

// ---- The made-up run

/// What the made-up hand does: a key, a click on the lit button, away with the tour, the film again as from the settings,
/// and it all ends.
#[derive(Clone, Copy)]
pub enum Hand {
    Move(f32, f32),
    Pat,
    Key(usize),
    Click,
    Shut,
    See,
    End,
}

/// How long it waits before each, ms.
const PLAY: &[(u64, &str, Hand)] = &[
    (1360, "look left", Hand::Move(90.0, 180.0)),
    (420, "look right", Hand::Move(850.0, 120.0)),
    (1900, "look up", Hand::Move(70.0, 25.0)),
    (420, "look down", Hand::Move(420.0, 480.0)),
    (420, "a pat", Hand::Pat),
    (1180, "Tab: the light is on Bring my settings", Hand::Key(0x09)),
    (700, "Tab: and on Start fresh", Hand::Key(0x09)),
    (700, "up: back on Bring my settings", Hand::Key(0x26)),
    (900, "a click on Bring my settings: the film's window goes, the made-up settings are the bar's, and the welcome tour comes", Hand::Click),
    (2500, "the tour is closed", Hand::Shut),
    (800, "the film again, as from the settings: it begins anew, and asks nothing at its end", Hand::See),
    (3700, "the eyes follow", Hand::Move(40.0, 140.0)),
    (450, "and back", Hand::Move(850.0, 380.0)),
    (600, "Enter: Done, and its window goes", Hand::Key(0x0D)),
    (700, "the end", Hand::End),
];

/// What was found of a made-up old lumbak.
pub fn made_up() -> Vec<String> {
    ["The bar at the bottom, floating", "Its accent color and its corners", "7 pinned apps, in their order", "2 icons of your own", "The clock with its seconds", "3 keys of the keyboard", "It starts with Windows"].map(String::from).to_vec()
}

/// `--fake-moved`: what it does by itself, once open.
pub fn pretend() {
    std::thread::spawn(|| {
        let from = Instant::now();
        for (n, (wait, said, _)) in PLAY.iter().enumerate() {
            std::thread::sleep(std::time::Duration::from_millis(*wait));
            eprintln!("moved, by hand, {} ms since it all began: {said}", from.elapsed().as_millis());
            crate::play_moved(n);
        }
    });
}

pub fn hand(n: usize) -> Hand {
    PLAY.get(n).map_or(Hand::End, |step| step.2)
}

impl Scene {
    /// What the made-up hand does in this window, by the way of the real one.
    pub fn play(&self, hand: Hand) {
        let h = self.window.hwnd();
        let (at, spot) = (part_at(OFFER, self.stage.scale, self.stage.size), self.stage.leaves[OFFER].spots[0].0);
        let (x, y) = (at.x + spot.x + spot.w / 2.0, at.y + spot.y + spot.h / 2.0);
        crate::EVENTS.with_borrow_mut(|q| match hand {
            Hand::Move(x, y) => q.push(Event::Move(h, self.stage.px(x), self.stage.px(y))),
            Hand::Pat => {
                let at = self.stage.stands();
                let (x, y) = (at.mid, at.foot - at.side * 0.25);
                q.extend([Event::Press(h, x, y), Event::Click(h, x, y)]);
            }
            Hand::Key(key) => q.push(Event::Key(h, key)),
            Hand::Click => q.extend([Event::Press(h, x, y), Event::Click(h, x, y)]),
            _ => {}
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_compose::shot_of;

    const MONITOR: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };

    fn painter(engine: &Engine) -> Result<Painter> {
        let painter = Painter::new(engine)?;
        painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
        Ok(painter)
    }

    fn olds() -> Vec<Old> {
        let old = Old::default();
        let mut all: Vec<Old> = Edge::ALL.into_iter().flat_map(|edge| [true, false].map(|floating| Old { edge, floating, ..old })).collect();
        all.extend([Old { pins: 0, ..old }, Old { pins: 90, icon: 64.0, ..old }, Old { icon: f32::NAN, corners: -4.0, ..old }]);
        all.into_iter().map(Old::sane).collect()
    }

    /// Whatever the old bar was, it is whole in the window, with all it has in it; and so is the new one.
    #[test]
    fn both_bars_fit_with_all_they_have() {
        for (old, scale) in olds().into_iter().flat_map(|old| [1.0, 1.5].map(|scale| (old, scale))) {
            let size = (SIZE.0 * scale, SIZE.1 * scale);
            let was = strip(&old, size, scale);
            let at = was.at;
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= size.0 && at.y + at.h <= size.1, "{old:?}: {at:?}");
            let holds = |at: &Shape, (x, y): Point, half: f32| x - half >= at.x && x + half <= at.x + at.w && y - half >= at.y && y + half <= at.y + at.h;
            assert!(was.icons.iter().all(|icon| holds(&at, *icon, was.icon / 2.0)) && was.signs.iter().chain([&was.clock]).all(|sign| holds(&at, *sign, 8.0)), "{old:?}");
            let run: Vec<f32> = was.icons.iter().chain(&was.signs).chain([&was.clock]).map(|p| old.edge.pair(*p).0).collect();
            // (An icon and what comes after it are never one over the other.)
            assert!(run.windows(2).enumerate().all(|(n, two)| two[1] - two[0] >= if n <= old.pins { was.icon / 2.0 + 8.0 * was.k } else { 16.0 * was.k }), "{old:?}: {run:?}");
            assert_eq!(old.edge.stands(), at.h > at.w, "{old:?}");
            let new = row(old.pins, size.0, REST * scale, scale);
            assert!(new.pills[0].x >= AIR * scale - 2.0 && new.pills[3].x + new.pills[3].w <= size.0 - AIR * scale + 2.0, "{old:?}");
            assert!(new.pills.windows(2).all(|two| two[0].x + two[0].w < two[1].x));
            assert!(new.icons.len() == old.pins + 1 && new.icons.iter().all(|icon| holds(&new.pills[APPS], *icon, new.icon / 2.0)), "{old:?}");
        }
    }

    /// The icons are as big in one bar as in the other, as it came: they are painted once, and sharp in both.
    #[test]
    fn its_icons_are_the_same_ones() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let old = Old::default();
            assert_eq!(strip(&old, (SIZE.0 * scale, SIZE.1 * scale), scale).icon, row(old.pins, SIZE.0 * scale, 0.0, scale).icon);
        }
    }

    fn keep(scene: &Scene, name: &str, ms: u64) -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_some() {
            shot_of(&scene.window, ms)?.keep(name).map_err(windows::core::Error::from)?;
        }
        Ok(())
    }

    /// The window itself, never shown: beat by beat, with nothing painted after it began, and at rest with no timer. With
    /// `LUMBAK_SHOTS`, a picture of each.
    #[test]
    fn the_old_bar_becomes_the_new_one() -> Result<()> {
        let engine = Engine::new()?;
        let painter = painter(&engine)?;
        let mut scene = Scene::new(&engine, &painter, Old::default(), Some(made_up()), MONITOR, true)?;
        let (was, mut beats) = (scene.stage.bar.to(), Vec::new());
        keep(&scene, "moved-0-old", 100)?;
        while scene.timer != 0 {
            let timer = scene.timer;
            assert!(scene.ticks(timer));
            beats.push(scene.film[0].0);
            // (Until it is there to be seen nothing can be chosen, by the keys or by the pointer.)
            let bring = middle(scene.stage.leaves[OFFER].spots[0].0);
            assert!(scene.stage.under((bring.0, bring.1 + UNDER)).is_none());
            scene.tick(&painter)?;
            let name = format!("moved-{}-{:?}", beats.len(), beats[beats.len() - 1]);
            for ms in [90, 200, 480] {
                keep(&scene, &format!("{name}-{ms}"), if ms == 90 { 90 } else { ms - 90 })?;
            }
        }
        assert_eq!(beats, [Beat::Gather, Beat::Wake, Beat::Press, Beat::Give, Beat::Rest, Beat::Offer]);
        let stage = &scene.stage;
        assert_ne!(stage.bar.to(), was);
        assert_eq!([stage.pills[0].to(), stage.bar.to(), stage.pills[1].to(), stage.pills[2].to()], stage.rest.pills);
        assert!(stage.puppet.is_some() && stage.offered && !scene.ticks(0));
        keep(&scene, "moved-6-rest", 540)?;
        let at = scene.stage.stands();
        let h = scene.window.hwnd();
        for event in [Event::Move(h, 35.0, 80.0), Event::Press(h, at.mid, at.foot - 24.0), Event::Click(h, at.mid, at.foot - 24.0)] {
            assert!(matches!(scene.hear(&event, &painter)?, Said::Nothing));
        }
        keep(&scene, "moved-pat", 420)?;
        Ok(())
    }

    #[test]
    fn skipping_at_any_beat_never_answers_the_offer() -> Result<()> {
        let engine = Engine::new()?;
        let painter = painter(&engine)?;
        for (i, code) in [0x0D, 0x20, 0x09, 0x25, 0x27, 0x28].into_iter().enumerate() {
            let mut scene = Scene::new(&engine, &painter, Old::default(), Some(made_up()), MONITOR, true)?;
            for _ in 0..i {
                scene.tick(&painter)?;
            }
            let h = scene.window.hwnd();
            assert!(matches!(scene.hear(&Event::Key(h, ESC), &painter)?, Said::Close));
            assert!(matches!(scene.hear(&Event::Key(h, code), &painter)?, Said::Nothing));
            assert!(scene.stage.offered && scene.timer == 0 && scene.film.is_empty());
            assert_eq!(scene.stage.bar.to(), scene.stage.rest.pills[APPS]);
            assert!(matches!(scene.hear(&Event::Key(h, ESC), &painter)?, Said::Close));
        }
        Ok(())
    }

    #[test]
    fn the_jump_stays_above_the_offer_and_clear_of_the_cross() {
        for old in olds() {
            for s in [0.8, 1.0, 1.25, 1.5, 1.75, 2.0] {
                let size = (s * SIZE.0, s * SIZE.1);
                let last = row(old.pins, size.0, s * REST, s).pills[0];
                assert!(last.y > s * FIGURE * 0.7 && middle(last).0 > s * FIGURE * 0.46);
                assert!(size.0 / 2.0 + s * FIGURE * 0.46 < part_at(1, s, size).x);
                assert!(last.y < part_at(OFFER, s, size).y);
            }
        }
    }

    /// With Windows' animations off the complete offer is there at once.
    #[test]
    fn with_animations_off_nothing_moves() -> Result<()> {
        let engine = Engine::new()?;
        let painter = painter(&engine)?;
        let mut scene = Scene::new(&engine, &painter, Old::default(), Some(made_up()), MONITOR, false)?;
        assert_eq!((scene.timer, scene.film.len(), scene.stage.offered), (0, 0, true));
        let there = |scene: &Scene| (scene.stage.bar.now(), scene.stage.icons.iter().map(Mote::to).collect::<Vec<_>>());
        let now = there(&scene);
        assert_eq!(now.0, scene.stage.rest.pills[APPS]);
        keep(&scene, "moved-still", 700)?;
        assert_eq!(there(&scene), now);
        // Painted anew it is the same.
        scene.renew(&painter)?;
        assert_eq!(there(&scene), now);
        Ok(())
    }

    /// What is chosen at its end is what it says: by the keys, by the pointer, and Escape at any time is for another day.
    #[test]
    fn it_asks_and_hears_the_answer() -> Result<()> {
        let engine = Engine::new()?;
        let painter = painter(&engine)?;
        const ENTER: usize = 0x0D;
        const TAB: usize = 0x09;
        let open = |lines| -> Result<Scene> {
            let mut scene = Scene::new(&engine, &painter, Old::default(), lines, MONITOR, false)?;
            assert!(matches!(scene.hear(&Event::Key(scene.window.hwnd(), ESC), &painter)?, Said::Close));
            scene.tick(&painter)?;
            Ok(scene)
        };
        let press = |scene: &mut Scene, keys: &[usize]| -> Result<Said> {
            let (last, before) = keys.split_last().expect("a key");
            for key in before {
                assert!(matches!(scene.hear(&Event::Key(scene.window.hwnd(), *key), &painter)?, Said::Nothing));
            }
            scene.hear(&Event::Key(scene.window.hwnd(), *last), &painter)
        };
        let mut scene = open(Some(made_up()))?;
        assert!(matches!(press(&mut scene, &[0x20, ENTER])?, Said::Scene(Ask::Bring)));
        assert!(matches!(press(&mut scene, &[TAB, 0x20])?, Said::Scene(Ask::Bring)));
        assert!(matches!(press(&mut scene, &[TAB, ENTER])?, Said::Scene(Ask::Fresh)));
        keep(&scene, "moved-lit", 300)?;
        assert!(matches!(press(&mut scene, &[TAB, ENTER])?, Said::Close));
        assert!(matches!(press(&mut scene, &[TAB, 0x26, 0x26, ENTER])?, Said::Scene(Ask::Fresh)));
        assert!(matches!(press(&mut scene, &[ESC])?, Said::Close));
        // By the pointer: down and up on the same thing, or it is nothing.
        let h = scene.window.hwnd();
        let spot = |scene: &Scene, n: usize| {
            let (x, y) = middle(scene.stage.leaves[OFFER].spots[n].0);
            (x, y + part_at(OFFER, scene.stage.scale, scene.stage.size).y)
        };
        let (bring, fresh) = (spot(&scene, 0), spot(&scene, 1));
        scene.hear(&Event::Press(h, fresh.0, fresh.1), &painter)?;
        assert!(matches!(scene.hear(&Event::Click(h, fresh.0, fresh.1), &painter)?, Said::Scene(Ask::Fresh)));
        scene.hear(&Event::Press(h, fresh.0, fresh.1), &painter)?;
        assert!(matches!(scene.hear(&Event::Click(h, bring.0, bring.1), &painter)?, Said::Nothing));
        // Seen again it asks nothing: there is only being done with it, and the cross.
        let mut again = open(None)?;
        keep(&again, "moved-again", 700)?;
        assert_eq!(again.stage.leaves.iter().map(|leaf| leaf.spots.len()).collect::<Vec<_>>(), [1, 1]);
        assert!(matches!(press(&mut again, &[ENTER])?, Said::Close));
        Ok(())
    }

    /// In every language, with a list, a long one, an empty one and none: no text is cut nor over another, and all is inside.
    #[test]
    fn all_it_says_has_its_room() -> Result<()> {
        let engine = Engine::new()?;
        let painter = painter(&engine)?;
        let texts = pens(&painter, 1.0, 24.0)?;
        let many = |n: usize| Some(made_up().into_iter().cycle().take(n).collect::<Vec<_>>());
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            // (And what may be found of a real one, all of it, a few lines at a time.)
            let found = crate::program::migrate::tests::all_lines();
            let found = found.chunks(LINES).map(|lines| Some(lines.to_vec()));
            for (lines, n) in [None, many(0), many(1), many(LINES), many(LINES + 1), many(40)].into_iter().chain(found).collect::<Vec<_>>().iter().flat_map(|lines| (0..PARTS).map(move |n| (lines, n))) {
                let (plan, at) = (plan(n, lines.as_deref(), 61.0, &texts, 1.0, SIZE)?, part_at(n, 1.0, SIZE));
                let mut words = Vec::<Shape>::new();
                for (pen, what, x, y, room) in &plan.words {
                    let (wide, high) = texts[*pen as usize].measure(what)?;
                    assert!(crate::lang::fits(what, wide, room.min(at.w - x)) && *x >= 0.0 && *y >= 0.0 && y + high <= at.h, "{language:?}: {what}");
                    let word = Shape { x: *x, y: *y, w: wide, h: high, r: 0.0 };
                    assert!(words.iter().all(|b| word.x + word.w <= b.x || b.x + b.w <= word.x || word.y + word.h <= b.y || b.y + b.h <= word.y), "{language:?}: {what} is over another");
                    words.push(word);
                }
                for shape in plan.fills.iter().map(|f| f.0).chain(plan.spots.iter().map(|s| s.0)) {
                    assert!(shape.x >= 0.0 && shape.y >= 0.0 && shape.x + shape.w <= at.w && shape.y + shape.h <= at.h - if n == OFFER { 48.0 } else { 0.0 }, "{language:?}: {shape:?}");
                }
                assert!(plan.words.iter().filter(|word| word.0 == Pen::Glyph).count() <= LINES);
                if n == OFFER && lines.as_ref().is_some_and(|lines| lines.len() == 40) {
                    assert!(plan.words.iter().any(|word| word.1.contains("35")), "{language:?}: it says how many more");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn every_old_bar_is_drawn() -> Result<()> {
        let engine = Engine::new()?;
        let painter = painter(&engine)?;
        for (n, old) in olds().into_iter().enumerate() {
            let scene = Scene::new(&engine, &painter, old, None, MONITOR, true)?;
            keep(&scene, &format!("moved-old-{n}"), 60)?;
        }
        Ok(())
    }
}
