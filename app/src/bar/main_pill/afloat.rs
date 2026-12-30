//! The big player off its bar: free on the screen, over everything, for as long as the user wants it there. It is the same
//! player (`player.rs`) and not another like it: what holds it is a bar of its own that has nothing else, on a pair of
//! windows of its own, and the player's pieces go from one bar to the other as they are. So all that knows of the player
//! (what is under the pointer, its lines and its seconds, its lyrics) is told nothing.
//!
//! It fades out where it was and comes in where it will be, as the panels do. When it goes it is pressed together into the pill it came from.
//!
//! When it goes and when it comes, what drags it and what is remembered is the loop's (`crate::float`).
//!
//! The passwords can be off their bar in the same way (`Moored`; `crate::pinned`): a card as those of the panels, that the bigger view grows from.
use crate::bar::*;
use lumbak_compose::{Shade, Swing};

/// From the edges of its screen, at least.
pub const AIR: f32 = 8.0;
/// Its shadow: how far, and how dark.
const SHADOW: (f32, f32) = (26.0, 0.42);
/// How far over its bar it comes the first time; and how far under its place it begins to come, and how slowly.
const APART: f32 = 44.0;
const UNDER: f32 = 18.0;
const COMES: f32 = 0.04;

/// Of a bar that has only the big player, or the passwords.
pub(in crate::bar) struct Afloat {
    /// Where that is, in its screen's window. (Of the passwords, the top right corner is what counts: where the user has it, though what they show may
    /// be too big to be seen there. See `Bar::at`.)
    pub(in crate::bar) at: Shape,
    /// It is being pressed together, to go: nothing lays it any more.
    packs: bool,
    /// It is faded out: a full-screen app has the monitor.
    out: bool,
    /// (What its shadow is painted with.)
    _shade: Option<Shade>,
    /// It has the passwords.
    moored: Option<Moored>,
}

/// What a card with the passwords goes by: what there is of its monitor for it, and the options and the accent it is painted with.
struct Moored {
    sea: Shape,
    /// The most it can be high, wherever it is: what it holds is made for that.
    tall: f32,
    of: lumbak_core::settings::Settings,
    accent: Color,
}

/// Whatever a bar is like, one with nothing on it is laid as the plainest. (The passwords as what hangs from the top: it is their foot that moves as
/// they show more or less, and what they hold counts from what stays.)
fn plainest(chosen: &lumbak_core::settings::Settings, position: Edge) -> lumbak_core::settings::Settings {
    lumbak_core::settings::Settings { look: lumbak_core::settings::Look::Islands, corners: lumbak_core::mac::corners(chosen), position, hide_automatically: false, ..chosen.clone() }
}

impl Bar {
    fn bare(engine: &Engine, painter: &Painter, sound: &Sound, on: &Bar, edge: Edge) -> Result<Bar> {
        let mut screen = on.screen.another(engine)?;
        screen.edge = edge;
        let mut bar = Bar::new(engine, painter, sound, screen, on.lift, &plainest(&on.chosen, edge))?;
        if let Some(slide) = &bar.slide {
            slide.hide()?;
        }
        bar.chosen = plainest(&on.chosen, edge);
        Ok(bar)
    }

    /// A bar with nothing on it, on the monitor of `on`, for the player to be at `at`. Its windows are there once it is told to
    /// [`rise`](Bar::rise).
    pub fn free(engine: &Engine, painter: &Painter, sound: &Sound, on: &Bar, at: Shape) -> Result<Bar> {
        let mut bar = Bar::bare(engine, painter, sound, on, Edge::Bottom)?;
        let tint = on.player.as_ref().map_or(player::shade(None), |player| player.shade);
        let shade = Shade::new(painter, bar.px(SHADOW.0), SHADOW.1, at.r)?;
        let glass = Glass::solid(engine, &bar.screen, at, tint, &shade)?;
        bar.home.stand.on(&glass)?;
        bar.pill = glass;
        bar.open = Some(Panel::Home);
        bar.afloat = Some(Afloat { at, packs: false, out: false, _shade: Some(shade), moored: None });
        bar.lay()?;
        Ok(bar)
    }

    /// The same, for the passwords, with their top right corner at that of `at`. They are told while it is still shut, for all of it to be there at
    /// once, and as big as what they show; and then it [opens](Bar::opens_view).
    pub fn free_view(engine: &Engine, painter: &Painter, sound: &Sound, on: &Bar, at: Shape) -> Result<Bar> {
        let mut bar = Bar::bare(engine, painter, sound, on, Edge::Top)?;
        let glass = Glass::new(engine, &bar.screen, at, TINT)?;
        glass.look(&bar.screen, on.look)?;
        bar.quick.stand.on(&glass)?;
        bar.quick.stand.visual().SetOpacity(1.0)?;
        (bar.status, bar.look) = (glass, on.look);
        let ((w, h), tall) = (on.card_size(), on.tallest());
        let at = Shape { x: at.x + at.w - w, w, h, ..at };
        bar.afloat = Some(Afloat { at, packs: false, out: false, _shade: None, moored: Some(Moored { sea: on.sea(), tall, of: on.chosen.clone(), accent: accent::now() }) });
        Ok(bar)
    }

    /// The card has what it had to be told: it is open, and its window is in no capture from before it is seen.
    pub fn opens_view(&mut self) -> Result<()> {
        self.open = Some(Panel::Quick);
        self.vault_veils();
        // (As it is from the first frame, in the place of a panel that was all there: only its glass fades.)
        self.free_glass().be(self.at())?;
        self.ground_comes(0)
    }

    /// There is that of its monitor for the card now.
    pub fn moors(&mut self, sea: Shape) {
        if let Some(moored) = self.afloat.as_mut().and_then(|free| free.moored.as_mut()) {
            moored.sea = sea;
        }
    }

    /// All of its monitor is for it, while it is in the place of a panel of the bar.
    pub fn docks(&mut self) {
        self.moors(Shape { x: 0.0, y: 0.0, w: self.screen.size().0, h: self.screen.size().1, r: 0.0 });
    }

    /// Out of sight, it is for `at` now, off its bar. It is shut: to be told again, and [opened](Bar::opens_view).
    pub fn unmoors(&mut self, sea: Shape, at: Shape) -> Result<()> {
        self.moors(sea);
        self.open = None;
        self.float_to(at, None)
    }

    /// The most one that is free can be high.
    pub(in crate::bar) fn most_afloat(&self) -> Option<f32> {
        let free = self.afloat.as_ref()?;
        Some(free.moored.as_ref().map_or(free.at.h, |moored| moored.tall))
    }

    /// The same, if this is one.
    pub(in crate::bar) fn moored(&self) -> Option<Shape> {
        Some(self.afloat.as_ref()?.moored.as_ref()?.sea)
    }

    /// The options, the accent and the glass are those of that bar from now on. True: the card is to be told again.
    pub fn follows(&mut self, on: &Bar) -> Result<bool> {
        if self.look != on.look {
            self.look = on.look;
            self.status.look(&self.screen, on.look)?;
        }
        let (now, round) = (accent::now(), self.round_player());
        let Some(moored) = self.afloat.as_mut().and_then(|free| free.moored.as_mut()) else { return Ok(false) };
        if moored.of == on.chosen && moored.accent == now {
            return Ok(false);
        }
        (moored.of, moored.accent, self.chosen) = (on.chosen.clone(), now, plainest(&on.chosen, Edge::Top));
        if self.round_player() != round {
            self.float_to(Shape { r: self.round_player(), ..self.small_at() }, Some(Swing::alone()))?;
        }
        Ok(true)
    }

    /// The glass that is free: the player's, or the card's.
    fn free_glass(&self) -> &Glass {
        if self.moored().is_some() { &self.status } else { &self.pill }
    }

    /// Which part of a bar it is.
    pub(in crate::bar) fn free_part(&self) -> Part {
        if self.moored().is_some() { Part::Status } else { Part::Pill }
    }

    /// Where the free one is whatever it shows: what is remembered.
    pub fn small_at(&self) -> Shape {
        self.afloat.as_ref().map_or_else(|| self.at(), |free| free.at)
    }

    /// Its windows, seen from now on; not over a full-screen app.
    pub fn rise(&mut self) -> Result<()> {
        self.born(false, false);
        if !self.out() {
            self.screen.show(true);
            self.screen.listen(true);
        }
        self.lay()
    }

    /// It has only the player, or the passwords, free on the screen.
    pub fn floats(&self) -> bool {
        self.afloat.is_some()
    }

    /// Where the free one is. (The passwords are as big as what they show. They grow to the left from their corner and down, as far as there is screen,
    /// and only then to the right and up: what was pressed is mostly at that corner, and smaller again they are where they were.)
    pub fn at(&self) -> Shape {
        let Some(free) = &self.afloat else { return self.pill.to() };
        let Some(Moored { sea, .. }) = &free.moored else { return free.at };
        let (w, h) = (self.quick_size().0.max(free.at.w), self.quick_size().1);
        let within = |v: f32, long: f32, from: f32, room: f32| v.clamp(from, (from + room - long).max(from));
        Shape { x: within(free.at.x + free.at.w - w, w, sea.x, sea.w), y: within(free.at.y, h, sea.y, sea.h), w, h, ..free.at }
    }

    /// The free one goes there, as `swing` says; or is there, following the pointer.
    pub fn float_to(&mut self, at: Shape, swing: Option<Swing>) -> Result<()> {
        if let Some(free) = &mut self.afloat {
            free.packs = false;
            free.at = if free.moored.is_some() { Shape { x: at.x + at.w - free.at.w, y: at.y, r: at.r, ..free.at } } else { at };
        }
        let at = self.at();
        match swing {
            Some(swing) => self.free_glass().go_as(at, swing)?,
            None => self.free_glass().be(at)?,
        }
        self.reach_afloat();
        Ok(())
    }

    fn reach_afloat(&self) {
        let of = |at: Shape| RECT { left: at.x as i32, top: at.y as i32, right: (at.x + at.w).ceil() as i32, bottom: (at.y + at.h).ceil() as i32 };
        // (And the menu of an entry, wherever it has had room.)
        let all: Vec<RECT> = [Some(self.at()), self.menu.as_ref().map(|menu| menu.at)].into_iter().flatten().map(of).collect();
        self.screen.reach(&all);
    }

    /// [`Bar::lay`] of one that has only the player: it stays where it is, faded out while its monitor is somebody else's.
    pub(in crate::bar) fn lay_afloat(&mut self) -> Result<()> {
        let out = self.out();
        if self.afloat.as_ref().is_some_and(|free| free.packs) {
            return Ok(());
        }
        if let Some(free) = self.afloat.as_mut().filter(|free| free.out != out) {
            free.out = out;
            self.fade_player(!out)?;
        }
        self.free_glass().go(self.at())?;
        self.reach_afloat();
        Ok(())
    }

    /// What shows the free one fades, all of it: it goes, or comes where nothing hides it.
    pub fn fade_player(&self, on: bool) -> Result<()> {
        if on {
            // (It may have been on its way out: `packs`.)
            lumbak_compose::stay(self.free_stand().visual())?;
        }
        if self.moored().is_some() {
            return if on { self.status.appear() } else { self.status.fade(0.0) };
        }
        if on {
            self.pill.lift(true, 1)?;
            self.pill.appear()
        } else {
            self.pill.fade(0.0)
        }
    }

    /// What the free one shows.
    fn free_stand(&self) -> &lumbak_compose::Stand {
        if self.moored().is_some() { &self.quick.stand } else { &self.home.stand }
    }

    /// The free one goes: it isn't seen to fade where it is, but pressed together into the pill it is of on that bar, or, with none, into its own
    /// middle. What it shows is gone at once. It takes [`lumbak_compose::PACKS`].
    pub fn packs(&mut self, on: Option<&Bar>) -> Result<()> {
        if !lumbak_compose::moves() {
            return self.fade_player(false);
        }
        let (at, part) = (self.at(), self.free_part() as usize);
        let small = self.px(24.0);
        let middle = Shape { x: at.x + (at.w - small) / 2.0, y: at.y + (at.h - small) / 2.0, w: small, h: small, r: small / 2.0 };
        let to = on.map(|bar| bar.shapes()[part]).filter(|to| to.w >= 1.0 && to.h >= 1.0).unwrap_or(middle);
        if let Some(free) = &mut self.afloat {
            free.packs = true;
        }
        lumbak_compose::leave_in(self.free_stand().visual(), 90)?;
        self.free_glass().pack(to)
    }

    /// The free one, out of sight, comes in at `at`: it fades in as it goes up the last bit.
    pub fn comes_at(&mut self, at: Shape) -> Result<()> {
        self.float_to(at, None)?;
        if self.out() {
            return Ok(());
        }
        if lumbak_compose::moves() {
            let at = self.at();
            self.free_glass().be(Shape { y: at.y + self.px(UNDER), ..at })?;
            self.free_glass().go_as(at, Swing::slow(COMES))?;
        }
        self.fade_player(true)
    }

    /// The free player shows where it is, to whoever asked for it.
    pub fn nudge(&self, still: bool) -> Result<()> {
        self.screen.place();
        self.free_glass().nudge(still)
    }

    /// The options are these now, as far as the free player goes.
    pub fn as_chosen(&mut self, chosen: &lumbak_core::settings::Settings) -> Result<()> {
        let corners = lumbak_core::mac::corners(chosen);
        if self.chosen.corners != corners {
            self.chosen.corners = corners;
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
    pub(in crate::bar) fn tint_afloat(&self, to: Color) -> Result<()> {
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
    pub(in crate::bar) fn is_row(&self) -> bool {
        !self.stands() && !self.apart()
    }

    /// Nothing of it is seen from now on, in the same frame as what takes its place: to be kept until that has come.
    pub fn vanish(&self) -> Result<()> {
        self.screen.listen(false);
        self.free_glass().hide()
    }

    /// Where the free player rests over this bar, which it has left or goes back to, so big: over its pill.
    pub fn rests_at(&mut self, size: (f32, f32)) -> Shape {
        let at = self.home_from(size);
        let laid = self.screen.lay(at);
        let deep = self.screen.lay(if self.apart() { self.ground() } else { self.shapes()[1] }).y;
        let apart = self.px(APART).min(deep - laid.h - self.px(AIR)).max(self.px(12.0));
        self.screen.turn(Shape { y: deep - apart - laid.h, ..laid })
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

    /// The free player, out of sight, is this bar's panel again, which opens as any does.
    pub fn takes_in(&mut self, free: &mut Bar) -> Result<()> {
        self.take_player(free)?;
        self.open(Some(Panel::Home))?;
        let glass = self.glass_of(Panel::Home);
        // (On one bar that is another than when the player left: the panel's own pieces wait in it.)
        self.player.iter().try_for_each(|player| player.aside.stand.on(glass))
    }

    /// This bar's panel shuts, and the player or the passwords have gone off with all it had: it isn't seen to go under what has taken its place. Its
    /// pill is a pill from the first frame on; on one bar that panel is a glass of its own.
    pub fn emptied(&mut self) -> Result<()> {
        let Some(panel) = self.open else { return Ok(()) };
        if !self.apart() {
            // (Before it shuts: a spring begun and then put an end to in one frame is seen for the next one or two.)
            self.open = None;
            let row = self.shapes();
            self.open = Some(panel);
            self.glass_of(panel).put(row[self.part_of(panel) as usize])?;
            // (The clock may be in that pill, with a glass that goes along.)
            if panel == Panel::Quick && self.joined() {
                self.clock.put(row[Part::Clock as usize])?;
            }
        }
        let quick = panel == Panel::Quick;
        (if quick { &self.quick.stand } else { &self.home.stand }).visual().SetOpacity(0.0)?;
        self.open(None)?;
        if self.apart() {
            // (The panel's own pieces would go with what holds them.)
            if quick { self.quick.stand.on(&self.status)? } else { self.home.stand.on(&self.pill)? }
            if let Some(n) = flat::BOARDS.iter().position(|p| *p == panel) {
                self.boards[n] = None;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::Seen;
    use super::*;
    use crate::trial::player::{FIRST, lyrics, picture, playing};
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
        let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today, shown: (2026, 12), month: "December 2026", days: ["M"; 7], track: Some(&track), cover: None, own: None, played, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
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
    fn off(t: &mut Seen) -> Result<Bar> {
        let sound = Sound::new(&t.painter)?;
        let mut free = Bar::free(&t.engine, &t.painter, &sound, &t.bar, t.bar.big_at())?;
        free.take_player(&mut t.bar)?;
        t.bar.emptied()?;
        let at = t.bar.rests_at(t.bar.player_size());
        free.comes_at(at)?;
        told(&mut free, &t.painter, None)?;
        Ok(free)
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
            let mut free = off(&mut t)?;
            assert!(!t.bar.playing() && t.bar.opened().is_none() && free.playing() && free.floats(), "{look:?} {edge:?}");
            // (Its two buttons are others.)
            assert_eq!(free.home.parts.iter().filter(|p| p.new).count(), 2, "{look:?} {edge:?}");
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

            t.bar.takes_in(&mut free)?;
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
}
