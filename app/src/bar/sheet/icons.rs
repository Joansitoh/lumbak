//! The Icons page: the look all the bar's icons are given, and what one app has of its own (`own_icons`). Its rows are
//! laid out as any page's. The icons in it (a row of them as a sample, and the grid to choose an app from) are here:
//! two pictures over the page, each painted again when its icons are others, which comes through the one before.
//!
//! They are read as the bar's are, off the loop, and kept only while the page shows. A slider that is held has them read
//! again one round after another, never two at once: the bar's own wait until it is let go.
//!
//! The look of them all and the one an app has of its own are the same rows ([`Plan::look_rows`]), each on a card. A
//! colour that isn't among those offered is picked on a card over the page (`colour`).
use super::*;
use lumbak_core::icon_look::{Rgb, Tint};
use lumbak_core::tint::ground;
use lumbak_core::own_icons as own;
use lumbak_core::accent::{Accent as Chosen, OWN, PRESETS};
use lumbak_platform::colours;
use lumbak_core::icon_packs::{READY, Ready};
use own_icons::{Ask, Change, Own};

mod swatches;
mod faces;
use swatches::{COLOURS, swatches};
pub(in crate::bar::sheet) use swatches::{Hue, Swatch, accents, grounds, quick_tints, start_tints};
use faces::Board;
pub(in crate::bar::sheet) use faces::{Faces, Places};

/// The sample: its pill, an icon in it, and what is between two.
const SAMPLE: f32 = 72.0;
const BIG: f32 = 40.0;
const APART: f32 = 16.0;
/// How far the rows of an app's own look travel as they come out from under its switch, or go back.
const WAY: f32 = 12.0;
/// The grid: how many tiles go across, an icon in one, what is between two and around them all.
const COLUMNS: usize = 10;
const ICON: f32 = 30.0;
const GAP: f32 = 4.0;
const AROUND: f32 = 12.0;
/// How much is seen of the plate under the tile chosen: the icon is to be told on it.
const CHOSEN: f32 = 0.4;

/// Whose look a control is about: that of them all, or the one the app chosen has of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Whose {
    All,
    App,
}

/// Which of a look's three colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Which {
    Tint,
    Plate,
    Border,
}

impl Which {
    pub fn of(self, look: &IconLook) -> Tint {
        match self {
            Which::Tint => look.tint,
            Which::Plate => look.plate,
            Which::Border => look.border,
        }
    }

    pub fn with(self, to: Tint, look: IconLook) -> IconLook {
        match self {
            Which::Tint => IconLook { tint: to, ..look },
            Which::Plate => IconLook { plate: to, ..look },
            Which::Border => IconLook { border: to, ..look },
        }
    }
}

/// What a slider drives in a look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Part {
    Strength,
    Corners,
    Width,
    Glow,
    Size,
}

impl Part {
    #[cfg(test)]
    const ALL: [Part; 5] = [Part::Strength, Part::Corners, Part::Width, Part::Glow, Part::Size];

    /// The least, the most, and how far a key takes it.
    pub fn range(self) -> (u8, u8, u8) {
        match self {
            Part::Strength => (icon_look::FAINTEST, 100, 5),
            Part::Corners | Part::Glow => (0, 100, 5),
            Part::Width => (icon_look::THIN, icon_look::THICK, 1),
            Part::Size => (icon_look::SMALLEST, 100, 5),
        }
    }

    pub fn of(self, mut look: IconLook) -> u8 {
        *self.at(&mut look)
    }

    pub fn at(self, look: &mut IconLook) -> &mut u8 {
        match self {
            Part::Strength => &mut look.strength,
            Part::Corners => &mut look.round,
            Part::Width => &mut look.thick,
            Part::Glow => &mut look.glow,
            Part::Size => &mut look.scale,
        }
    }
}

/// A card of the page laid out: where it is, and from its own corner what is always on it, how high that is, and what
/// comes out under it, when it is out.
pub(super) struct Laid<'a> {
    at: Shape,
    head: Plan<'a>,
    high: f32,
    rows: Option<Plan<'a>>,
}

/// A card as it shows: each a part of its own, so that a row that wakes or a word that changes repaints its card and
/// nothing else of the page. What comes out from under its head is uncovered by the card as it grows, and what is under
/// it goes down on the same springs.
// ponytail: `widgets::Card` without its arrow and with sliders. One of the two, when a third page has cards.
pub(super) struct Card {
    /// What is under it and holds it all, and cuts what is out of it.
    ground: Plate,
    head: Leaf,
    high: f32,
    rows: Option<Leaf>,
}

impl Card {
    pub fn new(painter: &Painter, laid: Laid, under: &Surface) -> Result<Card> {
        let Laid { at, head, high, rows } = laid;
        let ground = Plate::new(painter, at, RAISED)?;
        let inside = ground.visual();
        inside.SetClip(&inside.Compositor()?.CreateInsetClip()?)?;
        under.visual().Children()?.InsertAtBottom(inside)?;
        let head = Leaf::new(painter, head, at.w, high)?;
        inside.hold(head.back.visual())?;
        let mut card = Card { ground, head, high, rows: None };
        if let Some(rows) = rows {
            card.unfold(painter, rows, at)?;
        }
        Ok(card)
    }

    fn unfold(&mut self, painter: &Painter, rows: Plan, at: Shape) -> Result<&Leaf> {
        let rows = Leaf::new(painter, rows, at.w, at.h - self.high)?;
        rows.back.place(0.0, self.high)?;
        self.ground.visual().Children()?.InsertAtBottom(rows.back.visual())?;
        Ok(self.rows.insert(rows))
    }

    /// It is as laid out from now on, and gets there on its springs. (`held`: as in [`Leaf::tell`].) What leaves.
    pub fn tell(&mut self, painter: &Painter, laid: Laid, held: bool) -> Result<Vec<Box<dyn Any>>> {
        let Laid { at, head, high, rows } = laid;
        let way = (WAY * head.scale).round();
        self.ground.go(at)?;
        let mut gone = self.head.tell(painter, head, high, held)?;
        match (&mut self.rows, rows) {
            (Some(there), Some(rows)) => gone.extend(there.tell(painter, rows, at.h - high, held)?),
            (None, Some(rows)) => self.unfold(painter, rows, at)?.back.enter(0.0, -way)?,
            (there, None) => {
                if let Some(old) = there.take() {
                    old.back.exit(0.0, -way)?;
                    gone.push(Box::new(old));
                }
            }
        }
        Ok(gone)
    }

    /// What comes out from under its head is out.
    pub fn is_out(&self) -> bool {
        self.rows.is_some()
    }

    /// Where its plates are, in the page.
    pub fn plates(&self) -> impl Iterator<Item = Shape> {
        let at = self.ground.to();
        let parts = [Some((&self.head, 0.0)), self.rows.as_ref().map(|rows| (rows, self.high))];
        parts.into_iter().flatten().flat_map(move |(leaf, down)| {
            leaf.plates.iter().map(move |(plate, ..)| {
                let p = plate.to();
                Shape { x: p.x + at.x, y: p.y + at.y + down, ..p }
            })
        })
    }
}

use accent::colour;

/// What the switch under the looks does; or how what it asked for goes.
pub(super) fn with_looks() -> String {
    let say = crate::say::<&'static str>;
    match packs::coming() {
        Some((_, packs::How::Failed)) => say("It couldn't be downloaded. Check the connection and try again.", "No se ha podido descargar. Revisa la conexión y vuelve a intentarlo.").to_string(),
        Some((id, packs::How::Coming(_))) => format!("{} {}", say("Downloading…", "Descargando…"), READY.iter().find(|one| one.id == id).map_or("", |one| one.name)),
        None => say("With macOS or Windows, your apps get that system's icons.", "Con macOS o Windows, tus apps llevan los iconos de ese sistema.").to_string(),
    }
}

impl Plan<'_> {
    /// What a swatch looks like in its place.
    pub(super) fn swatch(&mut self, what: Swatch, at: Shape) -> Result<()> {
        let side = self.px(16.0);
        let (x, y) = at.middle(side, side);
        match what {
            Swatch::Own => {
                let (dot, step) = (self.px(7.0), side - self.px(7.0));
                for (n, tint) in [COLOURS[0], COLOURS[3], COLOURS[1], COLOURS[2]].into_iter().enumerate() {
                    self.over.push((Shape { x: x + step * (n % 2) as f32, y: y + step * (n / 2) as f32, w: dot, h: dot, r: dot / 2.0 }, colour(tint)));
                }
            }
            Swatch::Nothing | Swatch::Auto => {
                if matches!(what, Swatch::Auto) {
                    self.tips.push((at, crate::say("Automatic", "Automático").to_string()));
                }
                let sign = "\u{E733}"; // a circle crossed out
                let w = self.wide(Pen::Glyph, sign)?;
                self.word(Pen::Glyph, sign, at.x + ((at.w - w) / 2.0).round(), at.y + at.h / 2.0, f32::MAX)?;
            }
            Swatch::Paint(tint) => {
                // (With a light edge: a dark one is seen on the pane, and one like the plate of the choice on that.)
                let edge = self.px(1.0);
                self.over.push((Shape { x: x - edge, y: y - edge, w: side + 2.0 * edge, h: side + 2.0 * edge, r: side }, Color { A: 130, ..WHITE }));
                self.over.push((Shape { x, y, w: side, h: side, r: side }, tint));
            }
            Swatch::Live(tint) => {
                let edge = self.px(1.0);
                self.dots.push(Dot { at: Shape { x: x - edge, y: y - edge, w: side + 2.0 * edge, h: side + 2.0 * edge, r: side }, tint, opacity: 1.0 });
            }
            // A place for one, with a plus; and over it the colour, once there is: a plate, for it to follow the hand
            // with nothing painted.
            Swatch::Free(is) => {
                let (long, thin, edge) = (self.px(8.0), self.px(2.0), self.px(1.0));
                self.over.push((Shape { x, y, w: side, h: side, r: side }, Color { A: 46, ..WHITE }));
                for (w, h) in [(long, thin), (thin, long)] {
                    self.over.push((Shape { x: x + ((side - w) / 2.0).round(), y: y + ((side - h) / 2.0).round(), w, h, r: 0.0 }, WHITE));
                }
                let at = Shape { x: x - edge, y: y - edge, w: side + 2.0 * edge, h: side + 2.0 * edge, r: side };
                self.dots.push(Dot { at, tint: is.unwrap_or(WHITE).into(), opacity: if is.is_some() { 1.0 } else { 0.0 } });
            }
        }
        Ok(())
    }

    /// What the page holds, from `y` down, with that of each app in `own`. Where it ends.
    ///
    /// Only the sample's pill, the parts' names and the grid are the page's own. The rows are on cards ([`Card`]) and
    /// the name of the app chosen is the page's news: none of what is chosen here has the page painted again.
    pub(super) fn icons(&mut self, x: f32, y: f32, w: f32, chosen: &Settings, own: &Own) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (between, air) = (self.px(26.0), self.px(14.0));
        let (sample, end) = self.sample(x, y, w, own)?;

        let top = self.part("\u{E7B8}", say("Icon pack", "Paquete de iconos"), x, end + between)?;
        let end = self.packs(x, top, w, chosen)?;

        let top = self.part("\u{E790}", say("Color and design", "Color y diseño"), x, end + between)?;
        let mut rows = Plan { free: self.free, row: self.row, ..Plan::new(self.texts, self.scale) };
        let high = rows.all_rows(w, chosen)?;
        let end = self.card_of(x, top, w, (rows, high), None);
        let mut rows = Plan::new(self.texts, self.scale);
        let high = rows.lines(0.0, 0.0, w, &[
            switch(chosen, |s| &mut s.icons_in_start, say("In the Start menu too", "También en el menú Inicio"), say("This color and design. The pack is always seen there.", "Este color y este diseño. El paquete siempre se ve allí."), true),
        ], false)?;
        let end = self.card_of(x, end + air, w, (rows, high), None);

        let one = end + between;
        let top = self.part("\u{E70F}", say("One app or folder", "Una app o carpeta"), x, one)?;
        let all = own.all();
        // (One is always chosen, the first if no other: the page has the same rows whichever it is.)
        let picked = self.picked.as_deref().and_then(|picked| all.iter().position(|app| own::same(app, picked))).or((!all.is_empty()).then_some(0));
        let (grid, paper) = self.grid(x, top, w, own, &all, picked)?;
        let app = picked.map(|n| all[n].to_string());
        let end = match &app {
            Some(app) => self.about((x, paper + air, w), own, app, &all)?,
            None => paper,
        };
        self.icons = Some(Places { boards: [sample, grid], one: (one, end), rows: (paper + air, end), app, paper });
        Ok(end)
    }

    /// What can be done with the app chosen, from `y` down: its name, a card with its picture, the switch that leaves it
    /// out of the look of all and, out of it, the look of its own; and how many apps have something of their own. Where
    /// they end.
    fn about(&mut self, (x, y, w): (f32, f32, f32), own: &Own, app: &str, all: &[&str]) -> Result<f32> {
        let say = crate::say::<&'static str>;
        // (Its name comes through itself when another is chosen, with nothing else painted.)
        let line = Shape { x, y, w, h: self.px(22.0), r: 0.0 };
        let mut name = Plan::new(self.texts, self.scale);
        name.word(Pen::Face, &own.called(app), self.px(4.0), self.px(11.0), w - self.px(8.0))?;
        self.news = Some((line, Box::new(name)));

        let mut head = Plan::new(self.texts, self.scale);
        let high = head.app_rows(w, own, app)?;
        let rows = if own::is_plain(&own.plain, app) {
            let mut rows = Plan { free: self.free, row: self.row, ..Plan::new(self.texts, self.scale) };
            let to = |look| Act::Icons(Ask::Do(Change::Given(app.into(), look, true)));
            let more = rows.look_rows(w, own::own_look(&own.looks, app), Whose::App, &to, true)?;
            Some((rows, more))
        } else {
            None
        };
        let end = self.card_of(x, y + self.px(30.0), w, (head, high), rows);

        let some = all.iter().filter(|app| own.has(app)).count();
        let about = match some {
            0 => say("None.", "Ninguna.").to_string(),
            1 => say("One.", "Una.").to_string(),
            n => format!("{n}."),
        };
        let mut back = Plan::new(self.texts, self.scale);
        let high = back.lines(0.0, 0.0, w, &[(
            say("Customised apps and folders", "Apps y carpetas personalizadas"),
            &about,
            Control::Icons(&[(say("Put all back", "Devolver todos"), (some > 0).then_some(Ask::Do(Change::AllBack)))]),
            true,
        )], false)?;
        Ok(self.card_of(x, end + self.px(14.0), w, (back, high), None))
    }

    /// The bar's first apps, as many as fit in a row, on a pill as the bar's. Where they are, and where it ends.
    fn sample(&mut self, x: f32, y: f32, w: f32, own: &Own) -> Result<(Board, f32)> {
        let (high, side, apart, pad) = (self.px(SAMPLE), self.px(BIG), self.px(APART), self.px(26.0));
        let fit = ((w - 2.0 * pad + apart) / (side + apart)).floor() as usize;
        let apps = &own.apps[..own.apps.len().min(fit)];
        let none = crate::say("There are no apps on the bar.", "No hay apps en la barra.");
        let wide = if apps.is_empty() { self.wide(Pen::Dim, none)? } else { (side + apart) * apps.len() as f32 - apart } + 2.0 * pad;
        let at = Shape { x: x + ((w - wide) / 2.0).round(), y, w: wide, h: high, r: high / 2.0 };
        self.fill(at, DARK);
        if apps.is_empty() {
            self.word(Pen::Dim, none, at.x + pad, y + high / 2.0, f32::MAX)?;
        }
        let icons = apps.iter().enumerate().map(|(n, app)| (app.clone(), pad + (side + apart) * n as f32, ((high - side) / 2.0).round())).collect();
        Ok((Board { at, side, icons, dots: Vec::new() }, y + high))
    }

    /// The packs there are, each on a card, and where the one in use is from. Where they end.
    fn packs(&mut self, x: f32, y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let using = own_icons::in_use(chosen);
        let ready = packs::of(&using);
        let coming = packs::coming();
        let folder = using.trim_end_matches('\\').rsplit('\\').next().unwrap_or_default();
        let on_its_way = |one: &Ready| coming.as_ref().and_then(|(id, how)| (*id == one.id).then_some(how));
        let names = READY.each_ref().map(|one| match on_its_way(one) {
            Some(packs::How::Coming(part)) => format!("{} · {part} %", one.name),
            _ => one.name.to_string(),
        });
        let mut all = vec![(None, say("Each app's own", "Los de cada app"), Act::Icons(Ask::Do(Change::Pack(None))), using.is_empty())];
        all.extend(READY.iter().zip(&names).map(|(one, name)| (Some(one.id), &name[..], Act::Icons(Ask::Ready(one)), ready == Some(one))));
        all.push((Some(""), if ready.is_none() && !folder.is_empty() { folder } else { say("A folder of yours…", "Una carpeta tuya…") }, Act::Icons(Ask::Pack), ready.is_none() && !folder.is_empty()));
        let end = self.cards_that((x, y, w), &all, Plan::pack, true)?;
        let said = match (&coming, ready) {
            (Some((_, packs::How::Failed)), _) => say("It couldn't be downloaded. Check the connection and try again.", "No se ha podido descargar. Revisa la conexión y vuelve a intentarlo.").to_string(),
            (Some((id, _)), _) => format!("{} {}", say("Downloading…", "Descargando…"), READY.iter().find(|one| one.id == *id).map_or("", |one| one.by)),
            (None, Some(one)) => format!("{} {}", say("Icons by", "Iconos de"), one.by),
            (None, None) if folder.is_empty() => say("They are downloaded when you choose one. An app that isn't in it keeps its own.", "Se descargan al elegir uno. La app que no esté en él conserva el suyo.").to_string(),
            (None, None) => say("A folder with a picture for each app, named like it.", "Una carpeta con una imagen por app, con su mismo nombre.").to_string(),
        };
        self.note(&said, x + self.px(4.0), end, w - self.px(8.0))
    }

    /// Four icons as those of that pack are: none of them is one of its own. (None: each app's; an empty one: a folder.)
    fn pack(&mut self, which: Option<&'static str>, at: Shape) {
        let px = |v: f32| (v * self.scale).round();
        let (side, gap) = (px(24.0), px(10.0));
        let (x, y) = (at.x + ((at.w - 4.0 * side - 3.0 * gap) / 2.0).round(), at.y + ((at.h - side) / 2.0).round());
        let tints = [[255, 185, 0], [16, 137, 62], [0, 120, 215], [232, 17, 35]].map(colour);
        let light = |a| Color { A: a, ..WHITE };
        for (n, tint) in tints.into_iter().enumerate() {
            let x = x + n as f32 * (side + gap);
            let mut put = |dx: f32, dy: f32, w: f32, h: f32, r: f32, tint: Color| self.fills.push((Shape { x: x + px(dx), y: y + px(dy), w: px(w), h: px(h), r: px(r) }, tint));
            match which {
                // Each of its own shape.
                None => match n {
                    0 => put(0.0, 4.0, 24.0, 16.0, 3.0, tint),
                    1 => put(0.0, 0.0, 24.0, 24.0, 12.0, tint),
                    2 => put(2.0, 2.0, 20.0, 20.0, 5.0, tint),
                    _ => put(4.0, 0.0, 16.0, 24.0, 4.0, tint),
                },
                Some("macos") => {
                    put(0.0, 0.0, 24.0, 24.0, 6.5, if n % 2 == 0 { light(240) } else { tint });
                    put(6.0, 6.0, 12.0, 12.0, 6.0, if n % 2 == 0 { tint } else { light(240) });
                }
                Some("windows-10") => match n {
                    0 => {
                        put(0.0, 3.0, 11.0, 6.0, 2.0, Color { A: 255, R: 214, G: 146, B: 0 });
                        put(0.0, 6.0, 24.0, 15.0, 2.0, tint);
                    }
                    1 => {
                        put(0.0, 0.0, 24.0, 24.0, 12.0, tint);
                        put(7.0, 7.0, 10.0, 10.0, 5.0, light(240));
                    }
                    2 => {
                        put(5.0, 1.0, 19.0, 22.0, 2.0, Color { A: 255, R: 80, G: 170, B: 240 });
                        put(0.0, 6.0, 13.0, 13.0, 2.0, tint);
                    }
                    _ => {
                        put(1.0, 1.0, 22.0, 22.0, 3.0, tint);
                        put(5.0, 6.0, 14.0, 2.5, 1.0, light(230));
                        put(5.0, 11.0, 14.0, 2.5, 1.0, light(230));
                    }
                },
                Some("windows-81") => {
                    put(0.0, 0.0, 24.0, 24.0, 0.0, tint);
                    put(7.0, 7.0, 10.0, 10.0, if n % 2 == 0 { 0.0 } else { 5.0 }, light(255));
                }
                Some("windows-7") => {
                    put(0.0, 0.0, 24.0, 24.0, 4.0, Color { A: 255, R: tint.R / 2, G: tint.G / 2, B: tint.B / 2 });
                    put(1.0, 1.0, 22.0, 22.0, 3.0, tint);
                    put(7.0, 7.0, 10.0, 10.0, if n % 2 == 0 { 2.0 } else { 5.0 }, light(245));
                    put(1.0, 1.0, 22.0, 11.0, 3.0, light(95));
                }
                // A folder, with one's own in it.
                _ if n == 0 => {
                    put(34.0, -8.0, 24.0, 12.0, 4.0, light(90));
                    put(34.0, -2.0, 58.0, 36.0, 5.0, light(60));
                    put(44.0, 9.0, 14.0, 14.0, 4.0, light(200));
                    put(66.0, 9.0, 14.0, 14.0, 7.0, light(200));
                }
                _ => {}
            }
        }
    }

    /// The look of them all, from the card's corner. Where they end.
    fn all_rows(&mut self, w: f32, chosen: &Settings) -> Result<f32> {
        let to = |look| Act::Become(Settings { icon_look: look, ..chosen.clone() });
        self.look_rows(w, chosen.icon_look, Whose::All, &to, false)
    }

    /// A look in rows, from the card's corner. `to`: what a click that makes it another does. What would
    /// change nothing now is asleep. Where they end.
    fn look_rows(&mut self, w: f32, look: IconLook, whose: Whose, to: &dyn Fn(IconLook) -> Act, under: bool) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let colours = |which: Which, first, greys: &[Rgb]| swatches(first, greys, which.of(&look), self.free == Some(Hue::Icons(whose, which)), |tint| to(which.with(tint, look)), Act::Free(Hue::Icons(whose, which)));
        let (tints, plates, borders) = (colours(Which::Tint, Swatch::Own, &[[255; 3]]), colours(Which::Plate, Swatch::Nothing, &[icon_look::DARK, icon_look::LIGHT]), colours(Which::Border, Swatch::Nothing, &[[255; 3]]));
        let slider = |part: Part| Control::Slider(Dial::Icons(whose, part), part.of(look));
        let (plate, border) = (look.plate != Tint::Own, look.plate != Tint::Own && look.border != Tint::Own);
        let rows = [
            (say("Color", "Color"), say("Tints the icons with one color.", "Tiñe los iconos de un solo color."), Control::Swatches(&tints), true),
            (say("Strength", "Intensidad"), say("How much the color shows.", "Cuánto se nota el color."), slider(Part::Strength), look.tint != Tint::Own),
            (say("Background", "Fondo"), say("A shape behind the icon.", "Una forma detrás del icono."), Control::Swatches(&plates), true),
            (say("Corners", "Esquinas"), say("How rounded the background is.", "Lo redondeado que es el fondo."), slider(Part::Corners), plate),
            (say("Border", "Borde"), say("A line around the background.", "Una línea alrededor del fondo."), Control::Swatches(&borders), plate),
            (say("Border width", "Grosor del borde"), "", slider(Part::Width), border),
            (say("Outer glow", "Brillo exterior"), say("The border shines like a neon light.", "El borde brilla como un neón."), slider(Part::Glow), border),
            (say("Size", "Tamaño"), "", slider(Part::Size), true),
        ];
        self.lines(0.0, 0.0, w, &rows, under)
    }

    /// A tile for each app of `all`, one of them `picked`, on one card. Where their icons are, and where it ends.
    fn grid(&mut self, x: f32, y: f32, w: f32, own: &Own, all: &[&str], picked: Option<usize>) -> Result<(Board, f32)> {
        let (around, gap, side, dot) = (self.px(AROUND), self.px(GAP), self.px(ICON), self.px(6.0));
        let tile = ((w - 2.0 * around - gap * (COLUMNS - 1) as f32) / COLUMNS as f32).floor();
        let rows = all.len().div_ceil(COLUMNS).max(1) as f32;
        let card = Shape { x, y, w, h: 2.0 * around + (tile + gap) * rows - gap, r: self.px(16.0) };
        self.fill(card, RAISED);
        if all.is_empty() {
            self.word(Pen::Dim, crate::say("There are no apps on the bar.", "No hay apps en la barra."), x + self.px(18.0), y + card.h / 2.0, f32::MAX)?;
        }
        let place = |n: usize| Shape { x: x + around + (tile + gap) * (n % COLUMNS) as f32, y: y + around + (tile + gap) * (n / COLUMNS) as f32, w: tile, h: tile, r: tile * 0.22 };
        let (mut icons, mut dots) = (Vec::new(), Vec::new());
        for (n, app) in all.iter().enumerate() {
            let at = place(n);
            let air = ((tile - side) / 2.0).round();
            icons.push((app.to_string(), at.x - x + air, at.y - y + air));
            if own.has(app) {
                dots.push(Shape { x: at.x - x + tile - 1.5 * dot, y: at.y - y + dot / 2.0, w: dot, h: dot, r: dot / 2.0 });
            }
            self.spots.push((at, Act::Pick(app.to_string())));
        }
        // (Also with none chosen: the plates of a page are always the same ones.)
        if !all.is_empty() {
            self.moving.push(Moving { at: place(picked.unwrap_or(0)), opacity: if picked.is_some() { CHOSEN } else { 0.0 }, knob: false });
        }
        Ok((Board { at: card, side, icons, dots }, y + card.h))
    }

    /// What there always is to do with the app chosen, from the card's corner. Where it ends.
    fn app_rows(&mut self, w: f32, own: &Own, app: &str) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (file, plain, folder) = (own::chosen(&own.chosen, app), own::is_plain(&own.plain, app), folding::is(app));
        let picture = match file {
            None if folder => say("A file, instead of its apps' icons.", "Un archivo, en vez de los iconos de sus apps."),
            None => say("The app's own, or the icon pack's.", "La de la app, o la del paquete de iconos."),
            Some(_) if own::is_plain(&own.gone, app) => say("The one you chose is gone, or can't be read.", "La que elegiste ya no está o no se puede leer."),
            Some(file) => file.rsplit(['\\', '/']).next().unwrap_or(file),
        };
        let to = |change| Some(Ask::Do(change));
        let back = if folder { say("Take away", "Quitar") } else { say("Its own", "La suya") };
        let buttons = [(say("Choose…", "Elegir…"), Some(Ask::App(app.into()))), (back, file.and_then(|_| to(Change::App(app.into(), None))))];
        let is = own.sign(app);
        let signs: Vec<_> = std::iter::once(None).chain(folding::SIGNS.map(Some)).map(|sign| (sign, Act::Icons(Ask::Do(Change::Sign(app.into(), sign))), sign == is && (sign.is_some() || file.is_none()))).collect();
        let mut rows = vec![(say("Picture", "Imagen"), picture, Control::Icons(&buttons), true)];
        if folder {
            rows.push((say("Symbol", "Símbolo"), say("In place of its apps' icons.", "En vez de los iconos de sus apps."), Control::Signs(&signs), true));
        }
        rows.push((
            say("Its own look", "Aspecto propio"),
            say("Changes only this icon, with the options below.", "Cambia solo este icono, con las opciones de abajo."),
            Control::Turn(plain, Ask::Do(Change::Plain(app.into(), !plain))),
            true,
        ));
        let end = self.lines(0.0, 0.0, w, &rows, false)?;
        if folder {
            // (An app has no such row: its plate goes last, for the others to be the same ones.)
            self.moving.rotate_left(1);
        }
        Ok(end)
    }

    /// A sign of a folder in its place; or, for none, four small boxes: its apps.
    pub(super) fn sign(&mut self, sign: Option<char>, at: Shape) -> Result<()> {
        if let Some(sign) = sign {
            let sign = sign.to_string();
            let w = self.wide(Pen::Glyph, &sign)?;
            return self.word(Pen::Glyph, &sign, at.x + ((at.w - w) / 2.0).round(), at.y + at.h / 2.0, f32::MAX);
        }
        let (side, step) = (self.px(5.0), self.px(7.0));
        let (x, y) = (at.x + ((at.w - side - step) / 2.0).round(), at.y + ((at.h - side - step) / 2.0).round());
        self.over.extend((0..4).map(|n| (Shape { x: x + step * (n % 2) as f32, y: y + step * (n / 2) as f32, w: side, h: side, r: self.scale.round() }, WHITE)));
        Ok(())
    }
}

impl<'a> Plan<'a> {
    /// A card with what was laid on it from its own corner, and what comes out from under that. Where it ends.
    pub(super) fn card_of(&mut self, x: f32, y: f32, w: f32, (mut head, high): (Plan<'a>, f32), rows: Option<(Plan<'a>, f32)>) -> f32 {
        let (mut rows, more) = rows.map_or((None, 0.0), |(rows, high)| (Some(rows), high));
        // What is clicked goes by its place in the page.
        for (plan, top) in [(Some(&mut head), y), (rows.as_mut(), y + high)] {
            let spots = plan.into_iter().flat_map(|plan| plan.spots.drain(..));
            self.spots.extend(spots.map(|(at, act)| (Shape { x: at.x + x, y: at.y + top, ..at }, act)));
        }
        // (So is what is said of it with the pointer there.)
        for (plan, top) in [(Some(&mut head), y), (rows.as_mut(), y + high)] {
            let tips = plan.into_iter().flat_map(|plan| plan.tips.drain(..));
            self.tips.extend(tips.map(|(at, says)| (Shape { x: at.x + x, y: at.y + top, ..at }, says)));
        }
        for (plan, top) in [(Some(&mut head), y), (rows.as_mut(), y + high)] {
            for one in plan.into_iter().flat_map(|plan| plan.named.drain(..)) { self.name(&one.name, &one.about, one.at.0 + top, one.at.1 + top); }
        }
        self.cards.push(Laid { at: Shape { x, y, w, h: high + more, r: self.px(16.0) }, head, high, rows });
        y + high + more
    }
}

impl Sheet {
    /// A trial's hand on this page ([`own_icons::Hand`]), by messages to the window itself, as a real one's come.
    pub fn play(&mut self) -> Result<()> {
        for hand in own_icons::hands() {
            let (body, h) = (&self.body, self.window.hwnd());
            let send = |message, what: usize, at: (f32, f32)| crate::trial::send(h, message, what, at);
            // A thing of the page in the window, and so much of the way across something.
            let of = |act: Act| {
                let there = body.page.leaf.spots.iter().find(|spot| spot.1 == act);
                there.map(|(at, _)| Shape { x: at.x + body.px(SIDE), y: at.y + body.px(HEAD) - body.page.roll.to(), ..*at })
            };
            let across = |at: Shape, part: u8| (at.x + at.w * part as f32 / 100.0, at.y + at.h / 2.0);
            let picker = |n: usize| self.picker.as_ref().map(|picker| picker.places()[n]);
            let take = |at: Option<Shape>, part: u8| {
                let message = if self.held.is_some() { WM_MOUSEMOVE } else { WM_LBUTTONDOWN };
                at.into_iter().for_each(|at| send(message, 1, across(at, part)));
            };
            match hand {
                own_icons::Hand::All => {
                    let top = body.page.leaf.cards.first().map_or(0.0, |card| card.ground.to().y);
                    self.body.roll(top)?;
                },
                own_icons::Hand::App => {
                    let rows = body.page.leaf.icons.as_ref().map(|places| places.rows);
                    rows.map_or(Ok(()), |rows| self.bring_in_sight(rows))?;
                }
                own_icons::Hand::Free => {
                    if let Some(at) = of(Act::Free(Hue::Icons(Whose::All, Which::Tint))) {
                        send(WM_LBUTTONDOWN, 1, across(at, 50));
                        send(WM_LBUTTONUP, 0, across(at, 50));
                    }
                }
                own_icons::Hand::Shades(part) => take(picker(0), part),
                own_icons::Hand::Hues(part) => take(picker(1), part),
                own_icons::Hand::Glow(part) => take(of(Act::Slide(Dial::Icons(Whose::App, Part::Glow))), part),
                own_icons::Hand::Up => send(WM_LBUTTONUP, 0, (0.0, 0.0)),
                own_icons::Hand::Type(unit) => send(WM_CHAR, unit as usize, (0.0, 0.0)),
                own_icons::Hand::Esc => send(WM_KEYDOWN, ESC, (0.0, 0.0)),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
