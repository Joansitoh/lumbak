//! A bar at a side of the screen. It is the same bar: all is laid out as if it lay on the bottom, "along" and "deep",
//! and turned to its edge at the end (`lumbak_core::edge`). Here is what the rest of the bar asks to do that, and what
//! can't be turned and is said in another way in a pill as narrow as an app's tile: the faces of the pill and the clock.
//! (What the widgets say there is in `widget/standing.rs`, and the song in `music.rs`.)
use crate::bar::*;
use lumbak_core::settings::StartPlace;
use lumbak_core::timer::Kind;

/// How wide the pills are: the least in which "12:34", "100%" and "26 Dec" are written as big as on a bar that lies, with
/// an app's icon as big as there.
const WIDE: f32 = 44.0;
/// From the ends of a short pill to what it says: less than lying, where the round ends cut into words that go across.
const ENDS: f32 = 14.0;
/// The small letters: the date, the seconds, a rate.
pub(in crate::bar) const LITTLE: f32 = 10.5;
/// From the ends of a face to what it says.
const PAD: f32 = 13.0;
/// A notification's sender.
const SENDER: f32 = 24.0;
/// How much closer than their boxes two lines are, which have air of their own.
const CLOSER: f32 = 3.0;
/// Each of the two lines of a flat bar's clock.
const FLAT_LINE: f32 = 18.0;

/// What a bar has across it, in logical px: how high it is or, at a side, how wide.
pub(in crate::bar) fn high(flat: Option<&skin::Skin>, base: bool, stands: bool) -> f32 {
    match (flat, stands) {
        (None, false) if base => base::HEIGHT,
        (None, false) => HEIGHT,
        (None, true) => WIDE,
        (Some(skin), false) => skin.sizes.high,
        (Some(_), true) => flat::WIDE,
    }
}

/// From the ends of a short pill to what it says, in logical px.
pub(in crate::bar) fn air(stands: bool) -> f32 {
    if stands { ENDS } else { crate::bar::ENDS }
}

/// What a bar at a side writes with, besides the rest.
pub(in crate::bar) struct Pens {
    /// Small and dim, and small.
    pub little: Text,
    pub small: Text,
}

impl Pens {
    pub fn new(small: Text) -> Self {
        Pens { little: small.tinted(Color { A: 168, ..WHITE }), small }
    }
}

/// Where something of `size` goes that stands on `foot` (how deep that is) with its middle at `middle` along the bar,
/// and no closer than `air` to the ends of a screen that is `long` along the bar and `deep` from its edge.
pub(in crate::bar) fn on_foot(edge: Edge, (long, deep): (f32, f32), foot: f32, middle: f32, size: (f32, f32), air: f32) -> Shape {
    let (along, high) = edge.pair(size);
    let x = (middle - along / 2.0).round().clamp(air, (long - along - air).max(air));
    let [x, y, w, h] = edge.turn([x, foot - high, along, high], deep);
    Shape { x, y, w, h, r: 0.0 }
}

/// The time and the day as `clock` in `run/clock.rs` writes them, in lines: the hour and the minute; the seconds, if there are
/// any; and the day, if there is one.
fn lines(text: &str) -> [&str; 3] {
    let (day, time) = text.split_once("   ").unwrap_or(("", text));
    // (What a day in halves has after its time goes under it too.)
    let minutes = time.match_indices([':', ' ', '\u{202F}', '\u{A0}']).find(|(n, sign)| *sign != ":" || time[..*n].contains(':')).map_or(time.len(), |(n, _)| n);
    [&time[..minutes], time[minutes..].trim_start_matches([':', ' ', '\u{202F}', '\u{A0}']), day]
}

impl Bar {
    /// This bar is at a side of the screen.
    pub(in crate::bar) fn stands(&self) -> bool {
        self.screen.edge.stands()
    }

    /// What it has along the bar and across it, as x and y; or the other way round.
    pub(in crate::bar) fn pair<T>(&self, both: (T, T)) -> (T, T) {
        self.screen.edge.pair(both)
    }

    /// How far along the bar that point of the screen's window is.
    pub fn along_at(&self, x: f32, y: f32) -> f32 {
        self.pair((x, y)).0
    }

    /// The stretch of the bar that box takes: where it starts, and how long it is.
    pub(in crate::bar) fn run(&self, at: Shape) -> (f32, f32) {
        (self.pair((at.x, at.y)).0, self.pair((at.w, at.h)).0)
    }

    /// That box with another stretch of the bar.
    pub(in crate::bar) fn with_run(&self, at: Shape, (from, long): (f32, f32)) -> Shape {
        if self.stands() { Shape { y: from, h: long, ..at } } else { Shape { x: from, w: long, ..at } }
    }

    /// It shuts into its middle, along the bar.
    pub(in crate::bar) fn shut(&self, at: Shape) -> Shape {
        let (from, long) = self.run(at);
        self.with_run(at, (from + long / 2.0, 0.0))
    }

    /// Where a box goes that was laid out in a pill of this bar with the edge under it. (On a bar that lies, there: what a
    /// pill holds is not turned over at the top.)
    pub(in crate::bar) fn stood(&self, at: Shape) -> Shape {
        if !self.stands() {
            return at;
        }
        let [x, y, w, h] = self.screen.edge.turn([at.x, at.y, at.w, at.h], self.px(self.high()));
        Shape { x, y, w, h, r: at.r }
    }

    /// Something in a pill goes there along the bar, `across` px from its side.
    pub(in crate::bar) fn glide(&self, what: &Surface, along: f32, across: f32) -> Result<()> {
        if self.stands() { what.slide(across, along) } else { what.glide(along) }
    }

    /// Where something goes that comes out of `from`, `gap` from it and away from the edge, with its middle at `middle`
    /// along the bar and no closer than `air` to the ends of the screen.
    pub(in crate::bar) fn beside(&self, from: Shape, gap: f32, middle: f32, size: (f32, f32), air: f32) -> Shape {
        self.on_foot(self.screen.lay(from).y - gap, middle, size, air)
    }

    pub(in crate::bar) fn on_foot(&self, foot: f32, middle: f32, size: (f32, f32), air: f32) -> Shape {
        on_foot(self.screen.edge, (self.screen.long(), self.screen.deep()), foot, middle, size, air)
    }

    /// How deep what stands over the apps has its foot, with the bar in its place (it may be out of the way: it comes back
    /// for that).
    pub(in crate::bar) fn floor(&self) -> f32 {
        if self.is_tab() {
            return self.screen.deep() - self.px(self.high()) - self.above();
        }
        self.screen.lay(self.shapes()[2]).y - self.sunk() - self.above()
    }

    /// How high what comes out of the bar may be, px: what is left of the screen over the bar and, at a side, all of it.
    pub(in crate::bar) fn tallest(&self) -> f32 {
        if let Some(most) = self.most_afloat() {
            return most;
        }
        let air = self.px(if self.flat() { 0.0 } else { GAP });
        if self.stands() {
            return self.screen.size().1 - 2.0 * air;
        }
        // (A panel that isn't a pill grown stands over the bar.)
        let under = match self.base {
            Some(_) => self.px(self.high()) + self.above() + air,
            None if self.flat() => self.px(self.high()),
            None => air,
        };
        self.screen.deep() - self.px(self.lift) - under
    }

    /// Of a flat bar, `at` before it has come up, `by` logical px (`Bar::way`).
    pub(in crate::bar) fn low(&self, at: Shape, by: f32) -> Shape {
        flat::low(&self.screen, at, self.way(by))
    }

    /// How many of the tray's icons and of the system's signs are beside each other, across the bar.
    pub(in crate::bar) fn abreast(&self) -> usize {
        if self.flat() && self.stands() { 2 } else { 1 }
    }

    /// The middle of the cell in place `n` of a run of them that starts at `from` along the bar, in a bar whose near side
    /// is at `side`: one after another, so many abreast.
    pub(in crate::bar) fn cell_middle(&self, n: usize, from: f32, side: f32) -> (f32, f32) {
        let (abreast, cell) = (self.abreast(), self.px(self.cell()));
        let across = self.px(self.high()) / abreast as f32;
        self.pair((from + cell * ((n / abreast) as f32 + 0.5), side + across * ((n % abreast) as f32 + 0.5)))
    }

    /// From the ends of a short pill to what it says, with nothing given up.
    pub(in crate::bar) fn end_air(&self) -> f32 {
        if self.is_menu() { crate::bar::looks::mac::ENDS } else { air(self.stands()) }
    }

    /// The Start menu in the main pill opens in the middle of the screen, over the bar, and the pill stays in its row (`stem.rs`). (What
    /// else opens out of that pill stays by it: the day, asked for as such, and the big player, which goes off from there and comes back.)
    pub(in crate::bar) fn centred(&self) -> bool {
        self.start_in_pill() && self.chosen.start_place == StartPlace::Middle && !self.plain && !self.playing()
    }

    /// Where along the bar the middle of that panel goes, if there is room: that of the part it is of, which is `at`; or the screen's.
    pub(in crate::bar) fn over_part(&self, panel: Option<Panel>, at: Shape) -> f32 {
        let (from, long) = self.run(at);
        if panel == Some(Panel::Home) && self.centred() { self.screen.long() / 2.0 } else { from + long / 2.0 }
    }

    /// How high the main pill's panel may be.
    pub(in crate::bar) fn home_tall(&self) -> f32 {
        // (Over a row, and not grown out of its foot.)
        self.tallest() - if self.is_row() && self.centred() { self.px(self.high()) + self.above() } else { 0.0 }
    }

    /// Where the main pill was in its row, while it is a panel out of it: a click there puts that away, as it brought it.
    pub(in crate::bar) fn hole(&self) -> Option<Shape> {
        // (What is hooked has its panel there.)
        let out = !self.is_tab() && self.open == Some(Panel::Home) && self.panel_of_row().is_some_and(|(part, _)| part == Part::Pill);
        out.then(|| self.in_row()[Part::Pill as usize])
    }

    /// The pill that is open out of the row, at a side, and how big its panel is.
    pub(in crate::bar) fn panel_of_row(&self) -> Option<(Part, (f32, f32))> {
        if let Some(size) = self.notice_size().filter(|_| self.stands() && !self.apart()) {
            return Some((Part::Pill, size));
        }
        match self.open.filter(|panel| self.stands() && !self.own_glass(*panel))? {
            Panel::Home => Some((Part::Pill, self.home_size())),
            Panel::Quick => Some((Part::Status, self.quick_size())),
            Panel::Month => Some((self.part_of(Panel::Month), self.dates_size())),
            Panel::Widget(widget) if self.has(widget.part()) => Some((widget.part(), self.widgets[widget as usize].size)),
            _ => None,
        }
    }

    /// The row with what is open out of it: beside the bar, over the place it had. (At a side a pill is no wider
    /// than an icon: a panel that stayed in its place would push the rest off the screen.)
    pub(in crate::bar) fn beside_row(&self, mut row: Row) -> Row {
        let Some((part, size)) = self.panel_of_row() else { return row };
        let from = row[part as usize];
        let spare = self.open.map_or(0.0, |panel| self.month_spare(panel));
        let (more, up) = self.open.map_or((0.0, 0.0), |panel| self.stretched(panel));
        if let Some(at) = self.tab_panel(part, size) {
            row[part as usize] = at;
            return row;
        }
        let air = self.px(AROUND);
        let at = self.beside(from, self.above(), self.over_part(self.open, from), (size.0, size.1 + spare - more), air);
        row[part as usize] = Shape { y: self.grown_up(at, (more, up), size.1, air), h: size.1, r: self.corner(self.px(28.0)), ..at };
        row
    }

    /// The top of a panel beside a bar at a side, `at` that place without what it has grown, and `h` high with it: never out of the screen.
    pub(in crate::bar) fn grown_up(&self, at: Shape, (more, up): (f32, f32), h: f32, air: f32) -> f32 {
        if more > 0.0 { (at.y - up).min(self.screen.size().1 - h - air).max(air) } else { at.y }
    }

    // ---- What is said in another way

    pub(in crate::bar) fn pens(&self) -> (&Text, &Text) {
        self.pens.as_ref().map_or((&self.dim, &self.face), |p| (&p.little, &p.small))
    }

    /// The pill's face, down a pill as narrow as an app's tile: the sender's icon of a notification, and
    /// what is left of a timer. (A volume is `loud.rs`'.) (With nothing to say, the dot alone.)
    pub(in crate::bar) fn say_standing(&self, face: &Face, icons: &mut Icons) -> Result<()> {
        let wide = self.px(self.high());
        let pad = self.px(PAD);
        let centred = |w: f32| ((wide - w) / 2.0).round();
        let paint = |high: f32, draw: &dyn Fn(&Context) -> Result<()>| {
            self.faces[0].resize(wide as u32, high as u32)?;
            self.faces[0].paint(draw)
        };
        match face {
            Face::Idle(_) => {
                let dot = self.px(7.0);
                paint(wide, &|dc| fill(dc, Shape { x: centred(dot), y: centred(dot), w: dot, h: dot, r: dot / 2.0 }, self.tint))
            }
            Face::Notification(n) => {
                let side = self.px(SENDER);
                let icon = icons.get(&n.sender, side as u32);
                paint(wide, &|dc| match icon {
                    Some(p) => {
                        let scale = (side / p.w.max(p.h) as f32).min(1.0);
                        let (w, h) = ((p.w as f32 * scale).round(), (p.h as f32 * scale).round());
                        picture(dc, &p.bgra, (p.w, p.h), (centred(w), centred(h)), (w, h))
                    }
                    None => {
                        let (w, h) = self.glyph.measure("\u{EA8F}")?;
                        self.glyph.draw(dc, "\u{EA8F}", centred(w), centred(h), f32::MAX)
                    }
                })
            }
            Face::Timer { kind, left, paused, .. } => {
                // (What a longer pill says in words: paused, or of the focus.)
                let glyph = match (paused, kind) {
                    (true, _) => "\u{E769}",
                    (_, Kind::Focus) => "\u{E708}",
                    _ => "\u{E916}",
                };
                let (text, (gw, gh)) = (timer::label(*left), self.glyph.measure(glyph)?);
                let pen = if self.face.measure(&text)?.0 > wide - self.px(6.0) { self.pens().1 } else { &self.face };
                let (tw, th) = pen.measure(&text)?;
                paint(pad + gh + self.px(5.0) + th + pad, &|dc| {
                    self.glyph.draw(dc, glyph, centred(gw), pad, f32::MAX)?;
                    pen.draw(dc, &text, centred(tw), pad + gh + self.px(5.0), wide)
                })
            }
            Face::Media(_) | Face::Volume(_) | Face::App(..) | Face::Resume(_) | Face::Code(_) => Ok(()), // (`track` has the first, `say_loud` the next, and `resume` the last two.)
        }
    }

    /// The clock says `text`: the hour, the seconds and the day, one under another.
    pub(in crate::bar) fn tell_standing(&mut self, text: &str) -> Result<()> {
        let (wide, little) = (self.px(self.high()), self.pens().0);
        let mut said = Vec::new();
        let mut y = 0.0;
        for (line, pen) in lines(text).into_iter().zip([&self.face, little, little]).filter(|(line, _)| !line.is_empty()) {
            let (w, h) = pen.measure(line)?;
            said.push((line, pen, ((wide - w) / 2.0).round().max(0.0), y));
            y += h - self.px(CLOSER);
        }
        let high = (y + self.px(CLOSER)).ceil();
        let grows = self.time.size() != (wide as u32, high as u32);
        if grows {
            self.time.resize(wide as u32, high as u32)?;
        }
        self.time.paint(|dc| said.iter().try_for_each(|(line, pen, x, y)| pen.draw(dc, line, *x, *y, wide)))?;
        if grows { self.lay().and_then(|()| self.set_day(true)) } else { Ok(()) }
    }

    /// The same on a flat bar: the time and the day under it, as `Bar::tell_flat`.
    pub(in crate::bar) fn tell_flat_standing(&mut self, now: [String; 2]) -> Result<()> {
        let (wide, line, space) = (self.px(flat::WIDE), self.px(FLAT_LINE), self.px(lumbak_core::flat::BESIDE));
        let Some(f) = &mut self.flat else { return Ok(()) };
        if now == f.says {
            return Ok(());
        }
        let long = 2.0 * line;
        let first = f.clock != long;
        if first {
            f.clock = long;
            self.time.resize(wide as u32, long as u32)?;
            self.time.place(0.0, space)?;
        }
        let small = self.pens.as_ref().map_or(&f.word, |p| &p.small);
        self.time.paint(|dc| {
            now.iter().enumerate().try_for_each(|(n, text)| {
                // (A day of eight figures is a little wider than the bar in letters as big as the rest.)
                let pen = if f.word.measure(text)?.0 > wide - 2.0 { small } else { &f.word };
                let (w, h) = pen.measure(text)?;
                pen.draw(dc, text, ((wide - w) / 2.0).round().max(0.0), line * n as f32 + ((line - h) / 2.0).round(), wide)
            })
        })?;
        f.says = now;
        if first { self.lay() } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::row::fit::tests::Trial;
    use super::*;
    use lumbak_core::pill::{Greeting, Volume};
    use lumbak_core::settings::{Look, Settings};

    const SIDES: [Edge; 2] = [Edge::Left, Edge::Right];

    fn trial(position: Edge, look: Look) -> Result<Trial> {
        let mut trial = Trial::with(Settings { position, look, ..Settings::default() })?;
        trial.apps(6, 0)?;
        trial.bar.sign(&trial.painter, Default::default(), "\u{E701}\u{E995}\u{E83F}")?;
        Ok(trial)
    }

    /// Whatever a pill says, it is as wide as the bar and grows only down it.
    #[test]
    fn every_pill_is_as_narrow_as_the_bar() -> Result<()> {
        for edge in SIDES {
            let mut t = trial(edge, Look::Islands)?;
            t.bar.tell("26 Dec   12:34:56")?;
            for face in [Face::Idle(Greeting::Morning), Face::Volume(Volume { level: 100, muted: false }), Face::Timer { kind: Kind::Focus, left: std::time::Duration::from_secs(5999), fraction: 0.5, paused: false }] {
                t.bar.say(&face, &mut t.icons, None)?;
                let row = t.bar.shapes();
                let at = if edge == Edge::Left { 10.0 } else { 1920.0 - 10.0 - WIDE };
                assert!(row.iter().all(|s| (s.x, s.w) == (at, WIDE) && t.seen(*s)), "{edge:?}");
                let mut runs = row.map(|s| t.bar.run(s));
                runs.sort_by(|a, b| a.0.total_cmp(&b.0));
                assert!(runs.windows(2).all(|two| two[0].0 + two[0].1 < two[1].0), "{runs:?}");
            }
        }
        Ok(())
    }

    /// A panel is beside the bar and whole on the screen, and the rest of the row stays where it was.
    #[test]
    fn a_panel_opens_beside_the_bar_and_moves_nothing() -> Result<()> {
        for edge in SIDES {
            let mut t = trial(edge, Look::Islands)?;
            t.bar.history(&t.painter, &crate::feeds::load::Loads::made_up(|_| {}).history)?;
            let shut = t.bar.shapes();
            t.bar.open(Some(Panel::Widget(Widget::Load)))?;
            let open = t.bar.shapes();
            for (n, (was, is)) in shut.into_iter().zip(open).enumerate() {
                if n != Part::Load as usize {
                    assert_eq!((was.x, was.y, was.w, was.h), (is.x, is.y, is.w, is.h), "{edge:?} {n}");
                    continue;
                }
                assert!(t.seen(is) && is.w > 300.0 && is.h > 300.0, "{is:?}");
                assert!(if edge == Edge::Left { is.x > was.x + was.w } else { is.x + is.w < was.x }, "{edge:?}");
            }
            t.bar.open(None)?;
            assert_eq!(t.bar.shapes().map(|s| s.y), shut.map(|s| s.y));
        }
        Ok(())
    }

    /// What floats by itself comes out beside the bar, and is whole on the screen even from the bar's ends: names,
    /// previews, menus, the drawer and an open folder.
    #[test]
    fn what_floats_is_beside_the_bar_too() -> Result<()> {
        for (edge, look) in SIDES.into_iter().flat_map(|e| [(e, Look::Islands), (e, Look::Windows10)]) {
            let mut t = trial(edge, look)?;
            let sign = |n: u8| Sign { key: format!("icon {n}"), icon: std::sync::Arc::new(Icon { w: 16, h: 16, bgra: vec![255; 1024] }) };
            t.bar.sign(&t.painter, [vec![sign(0)], (1..6).map(sign).collect(), Vec::new()], "\u{E701}\u{E995}\u{E83F}")?;
            let bar = t.bar.shapes()[2];
            let beside = |at: Shape| if edge == Edge::Left { at.x >= bar.x + bar.w } else { at.x + at.w <= bar.x };
            let off = |t: &Trial, at: Shape, what: &str| assert!(at.w > 1.0 && t.seen(at) && beside(at), "{edge:?} {look:?} {what}: {at:?}");
            for on in [Hit::App(0), Hit::Clock] {
                t.bar.peek(&t.engine, &t.painter, Some((on, "What it is called")), &[])?;
                off(&t, t.bar.peek.as_ref().unwrap().at, "a name");
            }
            t.bar.peek(&t.engine, &t.painter, Some((Hit::App(3), "An app")), &[(1, "A window"), (2, "Another")])?;
            off(&t, t.bar.peek.as_ref().unwrap().at, "the previews");
            t.bar.peek(&t.engine, &t.painter, None, &[])?;
            for on in [Hit::App(0), Hit::Clock] {
                let at = t.bar.point_of(on).unwrap();
                t.bar.menu(&t.engine, &t.painter, at, None)?;
                assert!(!t.bar.acts().is_empty());
                t.bar.acts().into_iter().for_each(|(_, at)| off(&t, at, "a menu"));
                t.bar.menu_away()?;
            }
            t.bar.drawer(&t.engine, &t.painter)?;
            off(&t, t.bar.tray.at().unwrap(), "the drawer");
            t.bar.open(None)?;
            let buttons = [Button { app: "folder:C:\\Made up\\0.exe\nC:\\Made up\\1.exe".into(), windows: Vec::new(), recent: 0 }];
            t.bar.show(&t.painter, &mut t.icons, &buttons, 0)?;
            t.bar.folder_open(&t.engine, &t.painter, &mut t.icons, 0, &buttons)?;
            let folder = t.bar.folder_at().unwrap();
            off(&t, folder, "a folder");
            t.bar.peek(&t.engine, &t.painter, Some((Hit::Inside(1), "An app")), &[(1, "A window"), (2, "Another")])?;
            let at = t.bar.peek.as_ref().unwrap().at;
            off(&t, at, "the previews of an app of a folder");
            assert!(if edge == Edge::Left { at.x >= folder.x + folder.w } else { at.x + at.w <= folder.x }, "{at:?} {folder:?}");
        }
        Ok(())
    }

    /// Up and down the bar an app is dragged to another place.
    #[test]
    fn an_app_is_dragged_down_the_bar() -> Result<()> {
        for look in [Look::Islands, Look::Windows10] {
            let mut t = trial(Edge::Left, look)?;
            let (x, y) = (t.bar.shapes()[2].x + 8.0, t.bar.middle(Hit::App(1)));
            t.bar.grasp(x, y);
            // (A little past the place: right over another app they would become a folder.)
            let two = 2.0 * (t.bar.middle(Hit::App(2)) - y) + 22.0;
            // (Across the bar it goes nowhere.)
            assert_eq!(t.bar.haul(&t.painter, t.bar.along_at(x + 90.0, y))?, None, "{look:?}");
            assert_eq!(t.bar.haul(&t.painter, t.bar.along_at(x, y + two))?, Some((1, 3)), "{look:?}");
        }
        Ok(())
    }

    /// Out of the way it is past its edge, all of it; and what calls it is that edge, from end to end.
    #[test]
    fn hidden_it_is_past_its_edge() -> Result<()> {
        for (edge, look) in SIDES.into_iter().flat_map(|e| [(e, Look::Islands), (e, Look::Windows10)]) {
            let mut t = trial(edge, look)?;
            let past = |s: &Shape| if edge == Edge::Left { s.x + s.w <= 0.0 } else { s.x >= 1920.0 };
            assert!(!t.bar.shapes().iter().any(past));
            let wide = if look == Look::Islands { WIDE } else { flat::WIDE };
            assert!(t.bar.thickness() as f32 >= wide);
            t.bar.away.over = true;
            assert!(t.bar.shapes().iter().all(past), "{edge:?} {look:?}");
            t.bar.hides(true, false);
            assert_eq!(t.bar.thickness(), 0);
        }
        Ok(())
    }

    /// The compositor's own picture of the whole screen: there is something of the bar where its pills are, and nothing
    /// anywhere else.
    #[test]
    fn it_is_drawn_where_it_says_it_is() -> Result<()> {
        for edge in SIDES {
            let t = trial(edge, Look::Islands)?;
            let wall = Color { A: 255, R: 40, G: 70, B: 110 };
            let sheet = Surface::new(&t.painter, 1920, 1080)?;
            sheet.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0, r: 0.0 }, wall))?;
            t.bar.screen.under(sheet.visual())?;
            let seen = lumbak_compose::shot(&t.bar.screen, 2500)?;
            let bare = |x: f32, y: f32| {
                let px = seen.at(x as i32, y as i32);
                [(px[0], wall.B), (px[1], wall.G), (px[2], wall.R)].into_iter().all(|(is, was)| is.abs_diff(was) < 3)
            };
            for s in t.bar.shapes() {
                assert!(!bare(s.x + 5.0, s.y + s.h / 2.0) && !bare(s.x + s.w - 5.0, s.y + s.h / 2.0), "{edge:?} {s:?}");
                assert!(bare(s.x - 4.0, s.y + s.h / 2.0) && bare(s.x + s.w + 4.0, s.y + s.h / 2.0), "{edge:?} {s:?}");
            }
            assert!((0..1080).step_by(40).all(|y| bare(960.0, y as f32)));
        }
        Ok(())
    }

    #[test]
    fn the_clock_is_told_in_lines() {
        assert_eq!(lines("12:34"), ["12:34", "", ""]);
        assert_eq!(lines("12:34:56"), ["12:34", "56", ""]);
        assert_eq!(lines("26 Dec   12:34"), ["12:34", "", "26 Dec"]);
        assert_eq!(lines("3:07 PM"), ["3:07", "PM", ""]);
        assert_eq!(lines("26 Dec   3:07:56 PM"), ["3:07", "56 PM", "26 Dec"]);
    }

    #[test]
    fn a_day_in_halves_has_room_for_its_letters() -> Result<()> {
        crate::lang::count(lumbak_core::settings::Hours::Twelve);
        for (look, position) in [(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Left), (Look::Base, Edge::Bottom), (Look::Windows10, Edge::Bottom), (Look::Windows10, Edge::Left), (Look::Windows7, Edge::Left)] {
            let mut t = crate::bar::seen::Seen::with(Settings { look, position, clock_seconds: true, ..Settings::default() }, 1.5)?;
            t.bar.tell("26 Dec   3:07:56 PM")?;
            crate::bar::seen::looked_at(&t, &format!("hours-{look:?}-{position:?}"))?;
        }
        crate::lang::count(lumbak_core::settings::Hours::Windows);
        Ok(())
    }

    #[test]
    fn and_with_its_seconds() {
        assert_eq!(lines("26 dic   12:34:56"), ["12:34", "56", "26 dic"]);
    }

    /// The same thing from each edge: as far from the bar, over the middle of what it came from, and whole on the screen.
    #[test]
    fn what_comes_out_of_a_bar_is_beside_it() {
        // (The bar takes 56 px of its edge, and what comes out of it stands 10 from it.)
        let at = |edge: Edge, middle| {
            let (long, deep) = edge.pair((1920.0, 1080.0));
            let s = on_foot(edge, (long, deep), deep - 66.0, middle, (300.0, 400.0), 8.0);
            (s.x, s.y, s.w, s.h)
        };
        assert_eq!(at(Edge::Bottom, 960.0), (810.0, 614.0, 300.0, 400.0));
        assert_eq!(at(Edge::Top, 960.0), (810.0, 66.0, 300.0, 400.0));
        assert_eq!(at(Edge::Left, 540.0), (66.0, 340.0, 300.0, 400.0));
        assert_eq!(at(Edge::Right, 540.0), (1554.0, 340.0, 300.0, 400.0));
        assert_eq!([at(Edge::Left, 0.0).1, at(Edge::Left, 1080.0).1], [8.0, 672.0]);
        assert_eq!([at(Edge::Bottom, 0.0).0, at(Edge::Top, 1920.0).0], [8.0, 1612.0]);
    }
}
