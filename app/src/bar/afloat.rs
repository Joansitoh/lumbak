//! The big player off its bar: free on the screen, over everything, for as long as the user wants it there. It is the same
//! player (`player.rs`) and not another like it: what holds it is a bar of its own that has nothing else, on a pair of
//! windows of its own, and the player's pieces go from one bar to the other as they are. So all that knows of the player
//! (what is under the pointer, its lines and its seconds, its lyrics) is told nothing.
//!
//! It leaves its bar as a drop of water does (`lumbak_core::drop`), and goes back to it so. All of that is told to the
//! compositor once, as it begins. The water is of the player's own colour, which is what its foot is painted on, so that
//! there is no seam at that end; at the other it clears away in the bar's glass, whatever that is made of.
//!
//! When it goes and when it comes, what drags it and what is remembered is the loop's (`crate::float`).
use super::*;
use lumbak_compose::{Neck, Shade, Stain, Swing, stay};
use lumbak_core::drop::{APART, Drop};

/// From the edges of its screen, at least.
pub const AIR: f32 = 8.0;
/// Its shadow: how far, and how dark.
const SHADOW: (f32, f32) = (26.0, 0.42);
/// Off a bar that goes from side to side, how much of it the water takes.
const BAR: f32 = 230.0;
/// The bar's side of it springs back, but for its face, which the water is on: by how much, and how (its damping and its
/// period). And when it was as long as what leaves it, how it goes back to what it is.
const GIVES: f32 = 5.0;
const WOBBLES: (f32, f32) = (0.3, 0.075);
const DRAWS_IN: (f32, f32) = (0.62, 0.07);

/// Of a bar that has only the big player.
pub(super) struct Afloat {
    /// Where that is, in its screen's window.
    pub(super) at: Shape,
    /// It is faded out: a full-screen app has the monitor.
    out: bool,
    /// (What its shadow is painted with.)
    _shade: Shade,
}

/// The water, while it is on its way. Drop it once it has lasted what it does, in seconds.
pub struct Flight {
    _neck: Neck,
    _stains: [Stain; 2],
    pub lasts: f32,
}

/// Where a bar's side of the water is, laid as for the bottom edge.
struct Mouth {
    /// How deep its face is; and the middle of what the water comes out of, how long that is, and how round.
    deep: f32,
    middle: f32,
    long: f32,
    round: f32,
}

impl Bar {
    /// A bar with nothing on it, on the monitor of `on`, for the player to be at `at`. Its windows are there once it is told to
    /// [`rise`](Bar::rise).
    pub fn free(engine: &Engine, painter: &Painter, sound: &Sound, on: &Bar, at: Shape) -> Result<Bar> {
        // (Whatever that bar is like, this one is laid as the plainest.)
        let chosen = lumbak_core::settings::Settings { look: lumbak_core::settings::Look::Islands, position: Edge::Bottom, hide_automatically: false, ..on.chosen.clone() };
        let screen = on.screen.another(engine)?;
        let mut bar = Bar::new(engine, painter, sound, screen, on.lift, &chosen)?;
        if let Some(slide) = &bar.slide {
            slide.hide()?;
        }
        let tint = on.player.as_ref().map_or(player::shade(None), |player| player.shade);
        let shade = Shade::new(painter, bar.px(SHADOW.0), SHADOW.1, at.r)?;
        let glass = Glass::solid(engine, &bar.screen, at, tint, &shade)?;
        bar.home.stand.on(&glass)?;
        bar.pill = glass;
        (bar.chosen, bar.open) = (chosen, Some(Panel::Home));
        bar.afloat = Some(Afloat { at, out: false, _shade: shade });
        bar.lay()?;
        Ok(bar)
    }

    /// Its windows, seen from now on; not over a full-screen app.
    pub fn rise(&mut self) -> Result<()> {
        self.born(false);
        if !self.out() {
            self.screen.show(true);
            self.screen.listen(true);
        }
        self.lay()
    }

    /// It has only the player, free on the screen.
    pub fn floats(&self) -> bool {
        self.afloat.is_some()
    }

    /// Where the free player is.
    pub fn at(&self) -> Shape {
        self.afloat.as_ref().map_or(self.pill.to(), |free| free.at)
    }

    /// The free player goes there, as `swing` says; or is there, following the pointer.
    pub fn float_to(&mut self, at: Shape, swing: Option<Swing>) -> Result<()> {
        if let Some(free) = &mut self.afloat {
            free.at = at;
        }
        match swing {
            Some(swing) => self.pill.go_as(at, swing)?,
            None => self.pill.be(at)?,
        }
        self.reach_afloat();
        Ok(())
    }

    fn reach_afloat(&self) {
        let at = self.at();
        self.screen.reach(&[RECT { left: at.x as i32, top: at.y as i32, right: (at.x + at.w).ceil() as i32, bottom: (at.y + at.h).ceil() as i32 }]);
    }

    /// [`Bar::lay`] of one that has only the player: it stays where it is, faded out while its monitor is somebody else's.
    pub(super) fn lay_afloat(&mut self) -> Result<()> {
        let out = self.out();
        if let Some(free) = self.afloat.as_mut().filter(|free| free.out != out) {
            free.out = out;
            self.fade_player(!out)?;
        }
        self.pill.go(self.at())?;
        self.reach_afloat();
        Ok(())
    }

    /// What shows the player fades, all of it: it goes, or comes where nothing hides it.
    pub fn fade_player(&self, on: bool) -> Result<()> {
        if on {
            self.pill.lift(true, 1)?;
            self.pill.appear()
        } else {
            self.pill.fade(0.0)
        }
    }

    /// The free player shows where it is, to whoever asked for it.
    pub fn nudge(&self, still: bool) -> Result<()> {
        self.screen.place();
        self.pill.nudge(still)
    }

    /// The options are these now, as far as the free player goes.
    pub fn as_chosen(&mut self, chosen: &lumbak_core::settings::Settings) -> Result<()> {
        if self.chosen.corners != chosen.corners {
            self.chosen.corners = chosen.corners;
            let round = self.round_player();
            self.float_to(Shape { r: round, ..self.at() }, Some(Swing::alone()))?;
        }
        Ok(())
    }

    /// The player's corners, as those of any panel.
    pub fn round_player(&self) -> f32 {
        self.corner(self.px(28.0))
    }

    /// The colour the player is on: what the free one's glass is of, for where that shows by itself.
    pub(super) fn tint_afloat(&self, to: Color) -> Result<()> {
        if self.floats() { self.pill.tint(to) } else { Ok(()) }
    }

    /// Where the big player is while it is this bar's panel.
    pub fn big_at(&self) -> Shape {
        self.panel_at(Panel::Home)
    }

    /// The big player comes here from `from`, as it is: nothing of it is painted again. Whoever had it has its panel's own
    /// pieces back, not shown.
    pub fn take_player(&mut self, from: &mut Bar) -> Result<()> {
        let Some(mut player) = from.player.take() else { return Ok(()) };
        self.ungrow();
        std::mem::swap(&mut from.home, &mut player.aside);
        std::mem::swap(&mut self.home, &mut player.aside);
        self.spots = std::mem::take(&mut from.spots);
        self.player = Some(player);
        player::SHOWS.store(true, Relaxed);
        self.home.stand.on(self.glass_of(Panel::Home))
    }

    /// Where the player would be if it were this bar's panel, open: so big.
    fn home_from(&mut self, size: (f32, f32)) -> Shape {
        // (`plain`: by its pill, wherever the Start menu opens.)
        let was = (self.open.replace(Panel::Home), std::mem::replace(&mut self.home.size, size), std::mem::replace(&mut self.plain, true));
        let at = self.panel_at(Panel::Home);
        (self.open, self.home.size, self.plain) = was;
        at
    }

    /// Its pills are beside each other, each a glass: one that grows has the others give way.
    pub(super) fn is_row(&self) -> bool {
        !self.stands() && !self.apart()
    }

    /// The free player isn't coming back after all: its pill is as long as what it says.
    pub fn unswell(&mut self) -> Result<()> {
        if self.swell.take().is_none() {
            return Ok(());
        }
        self.lay()
    }

    /// Nothing of it is seen from now on, in the same frame as what takes its place: to be kept until that has come.
    pub fn vanish(&self) -> Result<()> {
        self.screen.listen(false);
        self.pill.hide()
    }

    fn face(&self) -> Mouth {
        let row = self.shapes();
        if self.apart() {
            let ((from, long), ground) = (self.run(row[self.part_of(Panel::Home) as usize]), self.screen.lay(self.ground()));
            return Mouth { deep: ground.y, middle: from + long / 2.0, long: self.px(BAR), round: 0.0 };
        }
        let at = self.screen.lay(row[1]);
        Mouth { deep: at.y, middle: at.x + at.w / 2.0, long: at.w, round: at.r }
    }

    /// Where the free player rests over this bar, which it has left or goes back to, so big: over its pill.
    pub fn rests_at(&mut self, size: (f32, f32)) -> Shape {
        let (at, face) = (self.home_from(size), self.face());
        let laid = self.screen.lay(at);
        let apart = self.px(APART).min(face.deep - laid.h - self.px(AIR)).max(self.px(12.0));
        self.screen.turn(Shape { y: face.deep - apart - laid.h, ..laid })
    }

    /// How big the player is on this monitor, free or not.
    pub fn player_size(&self) -> (f32, f32) {
        (self.px(player::WIDE), self.px(player::HIGH).min(self.tallest()))
    }

    /// What there is of this monitor for the free player: all but this bar, and some air.
    pub fn sea(&self) -> Shape {
        let (air, deep, bar) = (self.px(AIR), self.screen.deep(), self.thickness() as f32);
        self.screen.turn(Shape { x: air, y: air, w: self.screen.long() - 2.0 * air, h: deep - bar.max(air) - air, r: 0.0 })
    }

    /// The free player leaves `bar` (closed now, and its panel where this is), or, not `out`, goes back into it from over it:
    /// it goes, the water between the two does what water does, and the bar's side gives. `slow` times slower than it is.
    pub fn drips(&mut self, painter: &Painter, bar: &mut Bar, out: bool, slow: f32) -> Result<Flight> {
        let (from, scale) = (self.at(), bar.screen.scale);
        // (Its pill opens up for it, and those beside it give way, as they will for the panel it is about to be.)
        if !out && bar.is_row() {
            bar.swell = Some(from.w);
            bar.lay()?;
        }
        let face = bar.face();
        let to = if out { bar.rests_at((from.w, from.h)) } else { bar.home_from((from.w, from.h)) };
        let gap = |at: Shape| {
            let laid = bar.screen.lay(at);
            face.deep - laid.y - laid.h
        };
        let drop = Drop::new(out, (gap(from), gap(to)), (face.long, face.round), scale, slow);
        self.float_to(to, Some(Swing::like(drop.swing()).after(drop.waits())))?;
        self.pill.lift(out, (300.0 * slow) as u32)?;
        let tint = self.player.as_ref().map_or(player::shade(None), |player| player.shade);
        // (Near a corner of the screen the player isn't over the middle of its pill: the water stays under its foot.)
        let (foot, half) = (bar.run(to), face.long / 2.0);
        let middle = face.middle.max(foot.0 + half.min(foot.1 / 2.0)).min(foot.0 + foot.1 - half.min(foot.1 / 2.0));
        let place = |(along, off): (f32, f32)| {
            let at = bar.screen.turn(Shape { x: middle + along, y: face.deep - off, w: 0.0, h: 0.0, r: 0.0 });
            (at.x, at.y)
        };
        let neck = Neck::new(painter, &self.screen, &drop, place, &self.pill, tint, Glass::rim())?;

        // It melts into both: into the bar's glass, and into the player, whose edge there may be its cover's.
        let glass = bar.base.as_ref().map_or(&bar.pill, |base| &base.ground);
        let seen: &[(f32, f32)] = if out { &[(0.0, 0.0), (0.08, 1.0), (0.5, 1.0), (0.9, 0.0), (1.0, 0.0)] } else { &[(0.0, 0.0), (0.2, 1.0), (0.5, 1.0), (0.95, 0.0), (1.0, 0.0)] };
        let stain = |glass: &Glass, to: Shape, off: f32, wide: f32| {
            let (at, size) = (place((0.0, off)), bar.pair((1.6 * wide, 0.95 * bar.px(bar.high()))));
            Stain::new(painter, glass, (at.0 - to.x, at.1 - to.y), size, tint, seen, drop.lasts())
        };
        let stains = [stain(glass, glass.to(), 0.0, drop.wide()[0])?, stain(&self.pill, to, gap(to), drop.wide()[1])?];
        // The bar's gives a little as it goes.
        if out && !bar.apart() {
            let (at, by) = (bar.screen.lay(bar.shapes()[1]), bar.px(GIVES));
            let (whole, (damping, period)) = if bar.is_row() { (bar.screen.lay(from), DRAWS_IN) } else { (at, WOBBLES) };
            bar.pill.be(bar.screen.turn(Shape { x: whole.x + by, w: whole.w - 2.0 * by, h: at.h - by, ..at }))?;
            bar.pill.go_as(bar.shapes()[1], Swing::like((damping, period * slow)))?;
        }
        Ok(Flight { _neck: neck, _stains: stains, lasts: drop.lasts() })
    }

    /// The player that is where this bar's panel would be is that panel now, `at_once`: nothing is seen to change. Or it
    /// comes there as any panel, from wherever it was.
    pub fn takes_in(&mut self, free: &mut Bar, at_once: bool) -> Result<()> {
        self.take_player(free)?;
        self.open(Some(Panel::Home))?;
        let glass = self.glass_of(Panel::Home);
        // (On one bar that is another than when the player left: the panel's own pieces wait in it.)
        self.player.iter().try_for_each(|player| player.aside.stand.on(glass))?;
        if at_once {
            glass.be(self.panel_at(Panel::Home))?;
            glass.stay()?;
            stay(self.home.stand.visual())?;
        }
        Ok(())
    }

    /// What this bar's panel left as the player went off with it isn't seen to go: on one bar that is a glass of its own.
    pub fn emptied(&mut self) -> Result<()> {
        if self.apart() {
            // (The panel's own pieces would go with what holds them.)
            self.home.stand.on(&self.pill)?;
            if let Some(n) = flat::BOARDS.iter().position(|p| *p == Panel::Home) {
                self.boards[n] = None;
            }
            return Ok(());
        }
        self.pill.be(self.shapes()[1])
    }
}

#[cfg(test)]
mod tests {
    use super::super::seen::Seen;
    use super::*;
    use crate::fake_player::{FIRST, lyrics, picture, playing};
    use lumbak_compose::{Shot, shots};
    use lumbak_core::played::Played;
    use lumbak_core::settings::{Glass as Stuff, Look as Kind, Settings};
    use std::time::{Duration, Instant};

    const SIZE: (i32, i32) = (900, 760);

    fn now(sings: bool) -> player::Now {
        player::Now { cover: picture([236.0, 120.0, 60.0], [90.0, 30.0, 60.0]), previous: true, next: true, shuffle: Some(true), repeat: Some(lumbak_platform::media::Repeat::Off), sound: Some((3, 0.6, false)), lyrics: sings.then(|| lyrics(FIRST)) }
    }

    fn told(bar: &mut Bar, painter: &Painter, now: Option<player::Now>) -> Result<()> {
        let track = playing(FIRST, 72, true);
        let track = pill::Track { title: track.title, artist: track.artist, app: track.app, playing: true };
        let today = lumbak_core::month::Date { year: 2026, month: 12, day: 27 };
        let played = Played::new(Duration::from_secs(72), Instant::now(), Duration::from_secs(214), 1.0, true);
        let home = Home { greeting: "Hello", date: "Today", time: "12:34", today, shown: (2026, 12), month: "December 2026", days: ["M"; 7], track: Some(&track), cover: None, own: None, played, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
        let mut icons = Icons::new();
        match now {
            Some(now) => {
                bar.say(&Face::Media(track.clone()), &mut icons, None)?;
                bar.head(painter, &home, &mut icons)?;
                bar.open(Some(Panel::Home))?;
                bar.play_big(painter, &home, now, &mut icons)
            }
            None => bar.head(painter, &home, &mut icons),
        }
    }

    /// The big player open on a bar that isn't there.
    fn opened(look: Kind, position: Edge, scale: f32) -> Result<Seen> {
        let size = ((SIZE.0 as f32 * scale) as i32, (SIZE.1 as f32 * scale) as i32);
        let mut t = Seen::on(Settings { look, position, islands_glass: Stuff::Blur, ..Settings::default() }, scale, size)?;
        told(&mut t.bar, &t.painter, Some(now(false)))?;
        Ok(t)
    }

    /// What the loop does as its pin is pressed.
    fn off(t: &mut Seen, slow: f32) -> Result<(Bar, Flight)> {
        let sound = Sound::new(&t.painter)?;
        let mut free = Bar::free(&t.engine, &t.painter, &sound, &t.bar, t.bar.big_at())?;
        free.take_player(&mut t.bar)?;
        t.bar.open(None)?;
        t.bar.emptied()?;
        let flight = free.drips(&t.painter, &mut t.bar, true, slow)?;
        told(&mut free, &t.painter, None)?;
        Ok((free, flight))
    }

    fn has(bar: &Bar, spot: Spot) -> bool {
        bar.spots.iter().any(|s| s.1 == spot)
    }

    /// What the open panel has stands in the glass that shows.
    fn in_its_glass(bar: &Bar) -> Result<()> {
        let stand = &bar.home.stand;
        let was = stand.visual().Parent()?;
        stand.on(bar.glass_of(Panel::Home))?;
        assert!(was == stand.visual().Parent()?);
        Ok(())
    }

    /// It is one player, on its bar or free: its pieces go with it, painted once, a click lands where they are seen wherever it
    /// is dragged, and back on its bar it is that one's panel again, with the panel's own pieces still behind.
    #[test]
    fn it_goes_and_comes_back_whole() -> Result<()> {
        for (look, edge) in [Kind::Islands, Kind::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let mut t = opened(look, edge, 1.0)?;
            let docked = t.bar.big_at();
            assert!(has(&t.bar, Spot::Pin) && has(&t.bar, Spot::Back) && !has(&t.bar, Spot::Shut));
            let (mut free, flight) = off(&mut t, 1.0)?;
            assert!(!t.bar.playing() && t.bar.opened().is_none() && free.playing() && free.floats(), "{look:?} {edge:?}");
            // (Its two buttons are others.)
            assert_eq!(free.home.parts.iter().filter(|p| p.new).count(), 2, "{look:?} {edge:?}");
            drop(flight);
            // Its pill is a pill, with the panel it always had.
            t.bar.open(Some(Panel::Home))?;
            told(&mut t.bar, &t.painter, None)?;
            assert!(!t.bar.playing() && has(&t.bar, Spot::Player) && free.playing(), "{look:?} {edge:?}");
            in_its_glass(&t.bar)?;
            t.bar.open(None)?;
            let (sea, over) = (t.bar.sea(), free.at());
            for at in [over, Shape { x: sea.x, y: sea.y, ..over }, Shape { x: sea.x + sea.w - over.w, y: sea.y + sea.h - over.h, ..over }] {
                assert!(at.x >= sea.x && at.y >= sea.y && at.x + at.w <= sea.x + sea.w && at.y + at.h <= sea.y + sea.h, "{look:?} {edge:?} {at:?} in {sea:?}");
                free.float_to(at, None)?;
                for spot in [Spot::Shut, Spot::Pin, Spot::Play, Spot::Lyrics, Spot::Outputs] {
                    let (x, y) = free.middle_of(spot).unwrap_or_else(|| panic!("{spot:?}"));
                    assert!(free.hit(x, y) == Some(Hit::Home(spot)) && x > at.x && x < at.x + at.w && y > at.y && y < at.y + at.h, "{look:?} {edge:?} {spot:?}");
                }
                assert!(free.hit(at.x - 2.0, at.y + 100.0).is_none());
                // What a button is, said in sight.
                let words = free.said_of(Spot::Pin).unwrap();
                free.peek(&t.engine, &t.painter, Some((Hit::Home(Spot::Pin), words)), &[])?;
                let said = free.peek.as_ref().unwrap().glass.to();
                assert!(said.y >= 0.0 && said.x >= 0.0 && said.x + said.w <= SIZE.0 as f32 && said.y + said.h <= SIZE.1 as f32, "{look:?} {edge:?} {said:?}");
                free.peek(&t.engine, &t.painter, None, &[])?;
            }
            // Its lyrics are there too, and from them it goes back to its cover.
            free.sing(true);
            free.hear(now(true));
            told(&mut free, &t.painter, None)?;
            assert!(has(&free, Spot::Verses) && has(&free, Spot::Back) && !has(&free, Spot::Shut) && has(&free, Spot::Pin));
            free.sing(false);

            // (In a row of pills, the one it goes into is as long as it meanwhile, where the panel will be; and not if it is left.)
            let (narrow, row) = (t.bar.shapes(), t.bar.is_row());
            let _flight = free.drips(&t.painter, &mut t.bar, false, 1.0)?;
            assert_eq!(free.at(), docked, "{look:?} {edge:?}");
            let along = |at: Shape| (at.x, at.w);
            assert!(!row || along(t.bar.shapes()[1]) == along(docked) && along(narrow[1]) != along(docked), "{look:?} {edge:?}");
            t.bar.unswell()?;
            assert!(t.bar.shapes() == narrow, "{look:?} {edge:?}");
            t.bar.takes_in(&mut free, true)?;
            told(&mut t.bar, &t.painter, None)?;
            assert!(!free.playing() && t.bar.playing() && t.bar.big_at() == docked && t.bar.glass_of(Panel::Home).to() == docked, "{look:?} {edge:?}");
            assert!(has(&t.bar, Spot::Pin) && has(&t.bar, Spot::Back) && !has(&t.bar, Spot::Shut));
            t.bar.shrink()?;
            told(&mut t.bar, &t.painter, None)?;
            assert!(!t.bar.playing() && has(&t.bar, Spot::Player) && !has(&t.bar, Spot::Pin));
            in_its_glass(&t.bar)?;
        }
        Ok(())
    }

    /// Some of each, side by side, each around `at`.
    fn strip(name: &str, all: &[Shot], (x, y, w, h): (i32, i32, i32, i32)) -> Result<()> {
        let many = all.len() as i32;
        let px = (0..h).flat_map(|row| all.iter().flat_map(move |shot| (0..w).map(move |n| if n == w - 1 { [255; 4] } else { shot.at((x + n).clamp(0, shot.w - 1), (y + row).clamp(0, shot.h - 1)) }))).collect();
        Shot { w: w * many, h, px }.keep(name).map_err(Into::into)
    }

    /// Out of each kind of bar at each edge and back: pictures of its way, for somebody to look at.
    #[test]
    fn it_leaves_as_a_drop_and_goes_back_as_one() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        const SLOW: f32 = 5.0;
        let only = std::env::var("LUMBAK_ONLY").unwrap_or_default();
        for (look, edge) in [Kind::Islands, Kind::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            if !format!("{look:?}-{edge:?}").contains(&only) {
                continue;
            }
            let mut t = opened(look, edge, 1.0)?;
            let docked = t.bar.big_at();
            let settled = shots(&t.painter, &[&t.bar.screen], &[500])?;
            let (mut free, flight) = off(&mut t, SLOW)?;
            let face = t.bar.face();
            let on = t.bar.screen.turn(Shape { x: face.middle, y: face.deep, w: 0.0, h: 0.0, r: 0.0 });
            let part = if edge.stands() { (on.x as i32 - 150, on.y as i32 - 150, 300, 300) } else { (on.x as i32 - 200, on.y as i32 - 130, 400, 200) };
            let times = [0.02, 0.06, 0.1, 0.15, 0.2, 0.25, 0.29, 0.31, 0.34, 0.4, 0.48, 0.6].map(|s| (s * SLOW * 1000.0) as u64);
            let seen = shots(&t.painter, &[&t.bar.screen, &free.screen], &times)?;
            let name = format!("{look:?}-{edge:?}").to_lowercase();
            strip(&format!("{name}-out-a"), &[&settled[..], &seen[..6]].concat(), part)?;
            strip(&format!("{name}-out-b"), &seen[6..], part)?;
            seen[11].keep(&format!("{name}-free"))?;
            drop(flight);
            let _flight = free.drips(&t.painter, &mut t.bar, false, SLOW)?;
            assert_eq!(free.at(), docked);
            let times = [0.03, 0.07, 0.1, 0.13, 0.16, 0.19, 0.22, 0.26, 0.3, 0.36, 0.42, 0.49].map(|s| (s * SLOW * 1000.0) as u64);
            let seen = shots(&t.painter, &[&t.bar.screen, &free.screen], &times)?;
            strip(&format!("{name}-back-a"), &seen[..6], part)?;
            strip(&format!("{name}-back-b"), &seen[6..], part)?;
        }
        Ok(())
    }
}
