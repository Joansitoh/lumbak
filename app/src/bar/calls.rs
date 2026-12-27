//! What the apps say on their buttons (`lumbak_core::calls`): a badge at the icon's corner, how far something has got, and
//! that one asks for the user. Each look has its own way.
//!
//! All of it hangs from the app's tile: over it as its children, or under it (`lumbak_compose::Under`), so it goes wherever
//! that goes, on springs, in the hand or to another pill, and nobody else has to know. A badge is painted when what it says
//! is another; the rest are plates. What goes on without an end, or lights up some times, is the compositor's; it is gone when it
//! ends, and at rest nothing runs.
use super::*;
use lumbak_compose::Under;
use lumbak_core::calls::{self as said, Badge, Calls, Kind, Progress};
use lumbak_platform::calls;

/// A badge: its red, how high it is and how big what it says; from its ends to that. And how far past the icon's corner it goes.
const RED: Color = Color { A: 255, R: 217, G: 48, B: 54 };
const HIGH: f32 = 14.0;
const WORDS: f32 = 10.0;
const ENDS: f32 = 3.5;
const OUT: f32 = 5.0;
/// One that says nothing, and a picture.
const DOT: f32 = 8.0;
const PICTURE: f32 = 14.0;
/// How long a badge takes to say something else, ms.
const TURN: u32 = 200;

/// The line that says how far it is, in the place of the marks: how long, how high, and what it lies on.
const LONG: f32 = 22.0;
const TALL: f32 = 3.0;
const TRACK: Color = Color { A: 64, ..WHITE };
/// What is paused, and what went wrong.
const PAUSED: Color = Color { A: 255, R: 245, G: 196, B: 40 };
const FAILED: Color = Color { A: 255, R: 240, G: 72, B: 72 };

/// The light under an app that asks for the user: how much of it stays, and how many times it lights up first.
const ASKS: Color = Color { A: 220, R: 255, G: 136, B: 32 };
const STAYS: f32 = 0.55;
const TIMES: u32 = 3;
const QUICK: i64 = 160;

/// What an app of the bar wears.
pub(super) struct Worn {
    app: String,
    /// The tile it hangs from.
    tile: windows::UI::Composition::SpriteVisual,
    says: Calls,
    asks: bool,
    badge: Option<Surface>,
    line: Option<Line>,
    under: Option<Under>,
    light: Option<Plate>,
}

/// How far something is: all there is to go, and what is done of it.
struct Line {
    track: Plate,
    done: Plate,
    now: Progress,
}

/// What that button of the bar says: an app, or a folder with all of its apps.
fn heard(button: &Button) -> Calls {
    let of = |app: &str, inside: bool| {
        let windows: Vec<isize> = button.windows.iter().filter(|w| !inside || wins::same_key(&w.app, app)).map(|w| w.hwnd).collect();
        calls::of(app, &windows)
    };
    if folding::is(&button.app) { said::folder(folding::inside(&button.app).map(|app| of(app, true))) } else { of(&button.app, false) }
}

/// How much of `track` is done: from its left, or on one that stands from its foot.
fn part(track: Shape, done: u8) -> Shape {
    let much = |long: f32| (long * f32::from(done) / 100.0).round();
    if track.h > track.w { Shape { y: track.y + track.h - much(track.h), h: much(track.h), ..track } } else { Shape { w: much(track.w), ..track } }
}

impl Bar {
    /// The apps are these (one without windows is a pin), and `front` is the window in front; and what each of them says.
    pub fn show(&mut self, painter: &Painter, icons: &mut Icons, apps: &[Button], front: isize) -> Result<()> {
        self.show_apps(painter, icons, apps, front)?;
        self.wear(painter, apps.iter().map(heard).collect())?;
        self.folder_badges(painter, apps)
    }

    /// The apps of an open folder have theirs, at the corner of their icons there.
    pub(super) fn folder_badges(&mut self, painter: &Painter, apps: &[Button]) -> Result<()> {
        for n in 0.. {
            let Some(cell) = self.folder_app(n).map(str::to_string) else { return Ok(()) };
            let windows: Vec<isize> = apps.iter().flat_map(|b| &b.windows).filter(|w| wins::same_key(&w.app, &cell)).map(|w| w.hwnd).collect();
            let now = calls::of(&cell, &windows).badge;
            let made = now.as_ref().map(|now| self.badge_of(painter, now, self.folder_icon(), self.px(folders::PICTURE))).transpose()?;
            let old = self.folder_badge(n, now, made)?;
            old.into_iter().for_each(|old| self.bin(old));
        }
        Ok(())
    }

    /// Where an app's icon is in its tile. (Over the pills' marks it is a px higher; a folder's plate, which is bigger,
    /// another.)
    pub(super) fn icon_at(&self, app: &str) -> (f32, f32) {
        let (icon, (tw, th)) = (self.px(self.icon()), self.pair((self.px(self.button()), self.px(self.high()))));
        let up = if self.flat() { 0.0 } else if folding::is(app) { self.px(2.0) } else { self.px(1.0) };
        let at = ((tw - icon) / 2.0, (th - icon) / 2.0);
        if self.stands() { (at.0 + self.screen.edge.towards(-up).0, at.1) } else { (at.0, at.1 - up) }
    }

    /// The marks under that app make room for how far it is.
    pub(super) fn underway(&self, app: &str) -> bool {
        !self.flat() && self.worn.iter().any(|w| w.app == app && w.says.progress.is_some())
    }

    /// The apps of the bar, in their order, say that; and those with a window that asks (`shown`) are lit.
    pub(super) fn wear(&mut self, painter: &Painter, says: Vec<Calls>) -> Result<()> {
        let (mut before, mut turned) = (std::mem::take(&mut self.worn), false);
        for (n, says) in says.into_iter().enumerate() {
            let (Some((app, marks)), Some(tile)) = (self.shown.get(n), self.tiles.get(n)) else { break };
            let (app, asks) = (app.clone(), marks.asks);
            let had = before.iter().position(|w| w.app == app).map(|n| before.swap_remove(n));
            turned |= had.as_ref().is_some_and(|w| w.says.progress.is_some()) != says.progress.is_some();
            // (Its icon came, and its tile is another: what it wore was seen already, and is there at once on that one.)
            let new = |was: Option<&Worn>| Worn { app, tile: tile.visual().clone(), says: Calls::default(), asks: was.is_some_and(|w| w.asks), badge: None, line: None, under: None, light: None };
            let (mut worn, old) = match had {
                Some(w) if w.tile == *tile.visual() => (w, None),
                had => (new(had.as_ref()), had),
            };
            self.badge(painter, n, &mut worn, says.badge.as_ref(), old.as_ref().is_some_and(|w| w.says.badge.is_some()))?;
            self.go_on(painter, &mut worn, says.progress)?;
            self.ask(painter, &mut worn, n, asks)?;
            if let Some(under) = &worn.under {
                under.follow(&self.tiles[n])?;
            }
            worn.says = says;
            before.extend(old);
            self.worn.push(worn);
        }
        // (They hang from tiles that are going.)
        if !before.is_empty() {
            self.bin(before);
        }
        if turned && !self.flat() {
            self.mark(painter, &self.shown.clone())?;
        }
        Ok(())
    }

    /// The badge of app `n` is that from now on. `there`: it was seen already, on another tile.
    fn badge(&mut self, painter: &Painter, n: usize, worn: &mut Worn, now: Option<&Badge>, there: bool) -> Result<()> {
        if worn.says.badge.as_ref() == now {
            return Ok(());
        }
        let old = worn.badge.take();
        if let Some(now) = now {
            let (new, (x, y)) = self.badge_of(painter, now, self.icon_at(&worn.app), self.px(self.icon()))?;
            let end = self.tiles[n].size().0 as f32 - new.size().0 as f32;
            // (Away from the marks, on a bar at the right. And in the tile, or the next app's would be over it.)
            let at = (if self.screen.edge == Edge::Right { end - x } else { x }, y);
            new.place(at.0.clamp(0.0, end), at.1.max(0.0))?;
            worn.tile.Children()?.InsertAtTop(new.visual())?;
            match &old {
                Some(old) => new.cross(old, TURN)?,
                None if !there => new.pop()?,
                None => {}
            }
            worn.badge = Some(new);
        } else if let Some(old) = &old {
            old.shrink()?;
        }
        if let Some(old) = old {
            self.bin(old);
        }
        Ok(())
    }

    /// A badge painted, and where its corner goes: at the top right of an icon of `side` px whose corner is there.
    fn badge_of(&self, painter: &Painter, badge: &Badge, (x, y): (f32, f32), side: f32) -> Result<(Surface, (f32, f32))> {
        let (right, whole) = (x + side, |w: f32, h: f32| Shape { x: 0.0, y: 0.0, w, h, r: w.min(h) / 2.0 });
        if badge.number.is_empty() {
            let side = self.px(if badge.picture.is_some() { PICTURE } else { DOT });
            let on = Surface::new(painter, side as u32, side as u32)?;
            on.paint(|dc| match &badge.picture {
                Some(p) => {
                    let part = side / p.w.max(p.h).max(1) as f32;
                    let (w, h) = (p.w as f32 * part, p.h as f32 * part);
                    picture(dc, &p.bgra, (p.w, p.h), ((side - w) / 2.0, (side - h) / 2.0), (w, h))
                }
                None => fill(dc, whole(side, side), RED),
            })?;
            let out = self.px(if badge.picture.is_some() { OUT - 1.0 } else { 2.0 });
            return Ok((on, (right + out - side, y - self.px(if badge.picture.is_some() { 4.0 } else { 1.0 }))));
        }
        // (Half a px would do at 125 %, but what is painted between two px blurs.)
        let pen = Text::new(painter, WORDS * self.screen.scale, 700, WHITE)?;
        let ((tw, th), high) = (pen.measure(&badge.number)?, self.px(HIGH));
        let wide = (tw + 2.0 * self.px(ENDS)).max(high);
        let on = Surface::new(painter, wide as u32, high as u32)?;
        on.paint(|dc| {
            fill(dc, whole(wide, high), RED)?;
            pen.draw(dc, &badge.number, ((wide - tw) / 2.0).round(), ((high - th) / 2.0).round(), f32::MAX)
        })?;
        Ok((on, (right + self.px(OUT) - high + ((wide - high) / 2.0).round(), y - self.px(OUT))))
    }

    /// Where the line of an app is in its tile.
    fn line_at(&self) -> Shape {
        let (long, tall) = (self.px(LONG), self.px(TALL));
        self.stood(Shape { x: ((self.px(SLOT) - long) / 2.0).round(), y: self.px(self.high()) - self.px(7.0), w: long, h: tall, r: tall / 2.0 })
    }

    /// It is that far.
    fn go_on(&mut self, painter: &Painter, worn: &mut Worn, now: Option<Progress>) -> Result<()> {
        if self.flat() || worn.line.as_ref().map(|l| l.now) == now {
            return Ok(());
        }
        let Some(now) = now else {
            if let Some(line) = worn.line.take() {
                for plate in [&line.track, &line.done] {
                    plate.show(0.0, QUICK)?;
                }
                line.track.go(self.shut(line.track.to()))?;
                self.bin(line);
            }
            return Ok(());
        };
        let at = self.line_at();
        if worn.line.is_none() {
            // (From the middle, as the marks go into theirs.)
            let track = Plate::new(painter, self.shut(at), TRACK)?.hidden()?;
            let done = Plate::new(painter, part(at, 0), self.tint_of(now.kind))?.hidden()?;
            for plate in [&track, &done] {
                worn.tile.Children()?.InsertAtTop(plate.visual())?;
                plate.show(1.0, QUICK)?;
            }
            track.go(at)?;
            // (Neither is there yet: it goes to where it is as any other time.)
            worn.line = Some(Line { track, done, now: Progress { kind: now.kind, done: 0 } });
            if now.kind == Kind::Unsure {
                worn.line.iter().try_for_each(|line| line.done.sweep(at))?;
            }
        }
        let Some(line) = &mut worn.line else { return Ok(()) };
        if line.now.kind != now.kind {
            // Another colour, or another way: one fades into the other.
            let done = Plate::new(painter, part(at, line.now.done), self.tint_of(now.kind))?.hidden()?;
            worn.tile.Children()?.InsertAtTop(done.visual())?;
            if now.kind == Kind::Unsure {
                done.sweep(at)?;
            }
            done.show(1.0, QUICK)?;
            let old = std::mem::replace(&mut line.done, done);
            old.show(0.0, QUICK)?;
            self.gone.push(Box::new(old));
            tidy_soon();
        }
        if now.kind != Kind::Unsure {
            line.done.go(part(at, now.done))?;
        }
        line.now = now;
        Ok(())
    }

    fn tint_of(&self, kind: Kind) -> Tint {
        match kind {
            Kind::Normal | Kind::Unsure => self.lit(true),
            Kind::Paused => PAUSED.into(),
            Kind::Failed => FAILED.into(),
        }
    }

    /// App `n` asks for the user, or no more: some pulses of light, that then stays until it is looked at.
    fn ask(&mut self, painter: &Painter, worn: &mut Worn, n: usize, asks: bool) -> Result<()> {
        if self.flat() || asks == worn.light.is_some() {
            return Ok(());
        }
        if !asks {
            if let Some(light) = worn.light.take() {
                light.show(0.0, QUICK)?;
                self.bin(light);
            }
            worn.asks = false;
            return Ok(());
        }
        let (wide, high) = self.pair((self.px(self.button()), self.px(self.high())));
        let air = self.pair((self.px(2.0), self.px(3.0)));
        let at = Shape { x: air.0, y: air.1, w: wide - 2.0 * air.0, h: high - 2.0 * air.1, r: self.corner(self.px(10.0)) };
        let light = Plate::new(painter, at, ASKS)?.hidden()?;
        if worn.under.is_none() {
            worn.under = Some(Under::new(painter, &self.tiles[n])?);
        }
        if let Some(under) = &worn.under {
            under.hold(light.visual())?;
        }
        if std::mem::replace(&mut worn.asks, true) { light.show(STAYS, QUICK)? } else { light.pulse(TIMES, STAYS)? }
        worn.light = Some(light);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::seen::Seen;
    use super::*;
    use lumbak_compose::Shot;
    use lumbak_core::calls::Picture;
    use lumbak_core::settings::{Look, Settings};
    use windows::core::Interface;

    fn number(n: &str) -> Calls {
        Calls { badge: Some(Badge { number: n.into(), picture: None }), progress: None }
    }

    fn going(kind: Kind, done: u8) -> Calls {
        Calls { badge: None, progress: Some(Progress { kind, done }) }
    }

    /// A made-up app's own: a green square.
    fn drawn() -> Calls {
        let picture = Picture { w: 16, h: 16, bgra: [60, 200, 60, 255].repeat(256) };
        Calls { badge: Some(Badge { number: String::new(), picture: Some(Arc::new(picture)) }), progress: None }
    }

    /// Green, red and blue of the px `x`, `y` from the corner of the tile of app `n`.
    fn at(trial: &Seen, seen: &Shot, n: usize, (x, y): (f32, f32)) -> [i32; 3] {
        let (tile, scale) = (trial.bar.tile_box(n), trial.bar.screen.scale);
        let [b, g, r, _] = seen.at((tile.0 + x * scale) as i32, (tile.1 + y * scale) as i32);
        [r.into(), g.into(), b.into()]
    }

    impl Bar {
        /// The corner of a tile, in the screen's window.
        fn tile_box(&self, n: usize) -> (f32, f32) {
            let (tile, size) = (self.tile(n), self.pair((self.px(self.button()), self.px(self.high()))));
            (tile.0 - size.0 / 2.0, tile.1 - size.1 / 2.0)
        }
    }

    const LOOKS: [(Look, &str); 2] = [(Look::Islands, "islands"), (Look::Base, "base")];

    /// Each kind of badge, on all sides and at all scales, is over the corner of its icon and in its own tile.
    #[test]
    fn badges_are_at_the_corner_of_the_icon() -> Result<()> {
        for ((look, name), edge, scale) in [(LOOKS[0], Edge::Bottom, 1.0), (LOOKS[0], Edge::Left, 1.25), (LOOKS[0], Edge::Right, 1.5), (LOOKS[0], Edge::Bottom, 2.0), (LOOKS[1], Edge::Bottom, 1.0), (LOOKS[1], Edge::Top, 1.75)] {
            let mut trial = Seen::with(Settings { look, position: edge, ..Settings::default() }, scale)?;
            trial.bar.wear(&trial.painter, vec![number("4"), number("99+"), drawn(), Calls { badge: Some(Badge::default()), progress: None }, number("12")])?;
            for worn in &trial.bar.worn {
                let (Some(badge), size) = (&worn.badge, trial.bar.tiles[0].size()) else { panic!("no badge") };
                let at = badge.visual().Offset()?;
                assert!(at.X >= 0.0 && at.Y >= 0.0 && at.X + badge.size().0 as f32 <= size.0 as f32, "{name} {scale}: {at:?}");
            }
            let seen = trial.seen(&format!("calls-{name}-{edge:?}-{}", scale * 100.0))?;
            let (x, y) = trial.bar.icon_at(&Seen::app(0));
            let across = if edge == Edge::Right { trial.bar.high() - x / scale - ICON - OUT + HIGH / 2.0 } else { x / scale + ICON + OUT - HIGH / 2.0 };
            let corner = (across, y / scale - OUT + 2.5);
            let [r, g, b] = at(&trial, &seen, 0, corner);
            assert!(r > 150 && r > g + 80 && r > b + 80, "{name} {edge:?} {scale}: {:?}", [r, g, b]);
        }
        Ok(())
    }

    #[test]
    fn how_far_it_is_takes_the_place_of_the_marks_and_gives_it_back() -> Result<()> {
        for (edge, scale) in [(Edge::Bottom, 1.0), (Edge::Left, 1.5)] {
            let mut trial = Seen::with(Settings { position: edge, ..Settings::default() }, scale)?;
            trial.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
            let marks = trial.bar.marks[3].len();
            assert!(marks > 0);
            trial.bar.wear(&trial.painter, vec![going(Kind::Normal, 50), going(Kind::Paused, 70), going(Kind::Failed, 100), going(Kind::Normal, 100), going(Kind::Unsure, 0)])?;
            assert!(trial.bar.marks.iter().all(Vec::is_empty));
            let line = |trial: &Seen, n: usize| trial.bar.worn[n].line.as_ref().map(|l| (l.track.to(), l.done.to()));
            let (track, done) = line(&trial, 0).unwrap();
            assert!(trial.bar.run(done).1 == (trial.bar.run(track).1 / 2.0).round() && line(&trial, 3).unwrap().0 == line(&trial, 3).unwrap().1);
            trial.seen(&format!("calls-progress-{edge:?}"))?;
            trial.bar.wear(&trial.painter, vec![going(Kind::Normal, 80), going(Kind::Normal, 70)])?;
            assert!(trial.bar.run(line(&trial, 0).unwrap().1).1 > trial.bar.run(done).1);
            trial.bar.wear(&trial.painter, vec![Calls::default(); 5])?;
            assert!(trial.bar.marks[3].len() == marks && trial.bar.worn.iter().all(|w| w.line.is_none()));
        }
        Ok(())
    }

    #[test]
    fn one_that_asks_is_lit_under_its_icon_until_it_does_not() -> Result<()> {
        for (look, name) in LOOKS {
            let mut trial = Seen::with(Settings { look, ..Settings::default() }, 1.0)?;
            let still = trial.seen(&format!("calls-still-{name}"))?;
            trial.bar.shown[1].1.asks = true;
            trial.bar.wear(&trial.painter, vec![Calls::default(); 5])?;
            std::thread::sleep(std::time::Duration::from_millis(100));
            let lit = lumbak_compose::shot(&trial.bar.screen, 3000)?;
            lit.keep(&format!("calls-asks-{name}")).map_err(windows::core::Error::from)?;
            let warm = |seen: &Shot, n| at(&trial, seen, n, (5.0, 18.0)).into_iter().zip([1, 0, -1]).map(|(v, by)| v * by).sum::<i32>();
            assert!(warm(&lit, 1) > warm(&still, 1) + 60, "{name}: {} {}", warm(&lit, 1), warm(&still, 1));
            assert!((warm(&lit, 2) - warm(&still, 2)).abs() < 10);
            let parent = trial.bar.worn[1].under.as_ref().map(|u| u.visual().and_then(|v| v.Parent())).unwrap()?;
            assert!(parent == trial.bar.tiles[1].visual().Parent()?);
            trial.bar.shown[1].1.asks = false;
            trial.bar.wear(&trial.painter, vec![Calls::default(); 5])?;
            assert!(trial.bar.worn[1].light.is_none());
        }
        Ok(())
    }

    /// A folder has the numbers of its apps together, and open, each has its own.
    #[test]
    fn a_folder_has_its_apps_numbers() -> Result<()> {
        let mut trial = Seen::new(Look::Islands, false, 1.0)?;
        let window = |n: usize| lumbak_platform::wins::Win { hwnd: 90_000 + n as isize, title: String::new(), app: Seen::app(n), minimized: false };
        let folder = lumbak_core::folders::Folder { id: 1, name: "Made up".into(), sign: None, apps: vec![Seen::app(0), Seen::app(1)] };
        let apps = [Button { app: Seen::app(2), windows: vec![window(2)], recent: 0 }, Button { app: folder.key(), windows: vec![window(0), window(1)], recent: 0 }];
        calls::pretend_number(90_000, "4");
        calls::pretend_number(90_001, "5");
        let mut icons = Icons::new();
        trial.bar.show(&trial.painter, &mut icons, &apps, 0)?;
        assert!(trial.bar.worn[0].badge.is_none() && trial.bar.worn[1].says.badge.as_ref().is_some_and(|b| b.number == "9"));
        trial.bar.folder_open(&trial.engine, &trial.painter, &mut icons, 1, &apps)?;
        trial.seen("calls-folder")?;
        calls::pretend_number(90_000, "");
        trial.bar.show(&trial.painter, &mut icons, &apps, 0)?;
        assert!(trial.bar.worn[1].says.badge.as_ref().is_some_and(|b| b.number == "5"));
        calls::pretend_number(90_001, "");
        Ok(())
    }

    /// What an app wears goes with it: to another place, with its tile painted again, and out.
    #[test]
    fn it_goes_with_its_app() -> Result<()> {
        let mut trial = Seen::new(Look::Islands, false, 1.0)?;
        let says = || vec![number("4"), number("5"), going(Kind::Normal, 40), Calls::default(), Calls::default()];
        trial.bar.wear(&trial.painter, says())?;
        // Painted again: the badges are on the new tiles.
        trial.bar.shown.iter_mut().for_each(|t| t.0.clear());
        trial.show(3)?;
        trial.bar.wear(&trial.painter, says())?;
        let of = |trial: &Seen, n: usize| trial.bar.worn[n].badge.as_ref().map(|b| b.visual().Parent());
        assert!(of(&trial, 0) == Some(trial.bar.tiles[0].visual().cast()) && of(&trial, 1) == Some(trial.bar.tiles[1].visual().cast()));
        assert!(trial.bar.worn.iter().map(|w| &w.app).eq(trial.bar.shown.iter().map(|s| &s.0)));
        Ok(())
    }
}
