//! Our look Base: what the islands have, on one bar of the same glass as long as its edge of the screen and flush against
//! it. There is a single sheet of glass, the ground, and the pills are boxes over it that hold what they always do
//! ([`Glass::bare`]). Under the one the pointer is on there is a light: one plate, that goes from part to part.
//!
//! A part has no glass of its own to grow into its panel, so that is another one, as on a flat bar (`Bar::turn_boards`):
//! it comes out of the part, which stays where it was. Where the parts go is `lumbak_core::order`'s.
use crate::bar::*;
use std::cell::Cell;

/// How high it is.
pub(in crate::bar) const HEIGHT: f32 = 40.0;
/// How far the ground goes past the screen's edge and past the two ends of that: its line and the curve of the liquid look
/// are only seen on its inner side.
const PAST: f32 = 24.0;
/// The light, with the button down; and how much of it there is with it up (and, of the light under an app, down).
const WASH: Color = Color { A: 44, ..WHITE };
const RESTING: f32 = 0.68;
/// From the sides of a part to its light, along the bar and across it.
const INSET: (f32, f32) = (2.0, 4.0);

pub(in crate::bar) struct Base {
    pub ground: Glass,
    wash: Plate,
    /// The part under the pointer, and whether the button is down.
    on: Option<Part>,
    down: bool,
    /// The one the button last went down on, with the pointer still there; and the one the main pill's panel comes out of,
    /// which is that if it is the clock.
    pressed: Option<Part>,
    home: Part,
    /// What the light is under, and whether it is pressed.
    pub(in crate::bar) lit: Cell<Option<(Part, bool)>>,
}

impl Base {
    /// Under the edge of the screen: it comes up from there. (`lined`: with a line of light where it ends.)
    pub fn new(engine: &Engine, painter: &Painter, screen: &Screen, lined: bool) -> Result<Base> {
        let px = |v: f32| (v * screen.scale).round();
        let below = screen.turn(Shape { x: -px(PAST), y: screen.deep() + px(8.0), w: screen.long() + 2.0 * px(PAST), h: px(standing::high(None, true, screen.edge.stands()) + PAST), r: 0.0 });
        let ground = Glass::new(engine, screen, below, TINT)?.steady();
        let ground = if lined { ground } else { ground.unlined()? };
        let wash = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, WASH)?.hidden()?;
        ground.hold(wash.visual())?;
        Ok(Base { ground, wash, on: None, down: false, pressed: None, home: Part::Pill, lit: Cell::new(None) })
    }
}

impl Bar {
    /// Its panels are glasses of their own, and not a pill that has grown.
    pub(in crate::bar) fn apart(&self) -> bool {
        self.flat() || self.base.is_some()
    }

    /// The part a panel is of.
    pub(in crate::bar) fn part_of(&self, panel: Panel) -> Part {
        match panel {
            Panel::Quick => Part::Status,
            Panel::Month => if self.joined() { Part::Status } else { Part::Clock },
            Panel::Widget(widget) => widget.part(),
            _ => self.base.as_ref().map_or(Part::Pill, |b| b.home),
        }
    }

    /// That panel is about to open: over the clock, if that is what was clicked, for it may be far from the pill.
    pub(in crate::bar) fn comes_from(&mut self, panel: Panel) -> Result<()> {
        let menu = self.is_menu();
        if let Some(b) = &mut self.base {
            let from = b.pressed.take();
            if panel == Panel::Home {
                b.home = match from {
                    Some(Part::Clock) => Part::Clock,
                    // (The menu bar has our mark for it, and its pill only while that says something.)
                    from if menu && from != Some(Part::Pill) => Part::Apps,
                    _ => Part::Pill,
                };
            }
        }
        if panel == Panel::Home { self.settle_home() } else { Ok(()) }
    }

    /// The ground goes to its place, and the light stays under its part: the one in the hand, the one under the pointer, or
    /// the one whose panel is open.
    pub(in crate::bar) fn lay_base(&self) -> Result<()> {
        let Some(b) = &self.base else { return Ok(()) };
        // (A trial's floats, and has its foot in sight.)
        let (at, past) = (self.screen.lay(self.ground()), self.px(PAST));
        let ground = self.screen.turn(Shape { x: -past, w: at.w + 2.0 * past, h: at.h + if self.lift > 0.0 { 1.0 } else { past }, r: 0.0, ..at });
        b.ground.go(ground)?;

        // (Off the row it has a glass of its own.)
        let hand = self.held_part().filter(|part| !self.is_free(*part));
        let lit = hand.map(|part| (part, true)).or(b.on.map(|part| (part, b.down))).or(self.board().map(|panel| (self.part_of(panel), false)));
        let was = b.lit.replace(lit);
        if let Some((part, _)) = lit {
            // (In a menu bar, the word of a menu.)
            let place = self.word_over().filter(|_| part == Part::Apps).or_else(|| self.seek_over().filter(|_| part == Part::Status)).unwrap_or(self.shapes()[part as usize]);
            let (at, (x, y)) = (self.lifted(part as usize, place).unwrap_or(place), self.pair((self.px(INSET.0), self.px(INSET.1))));
            let at = Shape { x: at.x - ground.x + x, y: at.y - ground.y + y, w: at.w - 2.0 * x, h: at.h - 2.0 * y, r: self.corner(self.px(16.0)) };
            // (Out, it appears there; in the hand it goes with the pointer.)
            if was.is_some() && hand.is_none() { b.wash.go(at)? } else { b.wash.put(at)? }
        }
        let bright = |lit: Option<(Part, bool)>| lit.map_or(0.0, |(_, down)| if down { 1.0 } else { RESTING });
        if bright(lit) != bright(was) { b.wash.fade(bright(lit)) } else { Ok(()) }
    }

    /// The pointer is there, or gone. (The apps have a light of their own.)
    pub(in crate::bar) fn point_base(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let word = at.and_then(|(x, y)| self.word_at(x, y));
        let on = at.and_then(|(x, y)| self.part_at(x, y)).filter(|part| *part != Part::Apps || self.is_menu());
        let on = on.filter(|part| *part != Part::Apps || word.is_some());
        let seek = at.is_some_and(|(x, y)| self.on_seek(x, y));
        let other = self.word_lit(word) | self.seek_lit(seek);
        let Some(b) = self.base.as_mut().filter(|b| b.on != on || other) else { return Ok(()) };
        (b.on, b.pressed) = (on, None);
        self.lay_base()
    }

    /// The button went down, or came up: what is lit under the pointer is brighter while it is down, or an app's less.
    pub(in crate::bar) fn press_base(&mut self, down: bool) -> Result<()> {
        let Some(b) = self.base.as_mut().filter(|b| b.down != down) else { return Ok(()) };
        b.down = down;
        if down {
            b.pressed = b.on;
        }
        if self.hot.is_some() {
            self.light.fade(if down { RESTING } else { 1.0 })?;
        }
        self.lay_base()
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{SIZE, Seen};
    use super::*;
    use lumbak_core::pill::{Greeting, Track};
    use lumbak_core::settings::{Look, Settings};

    fn seen(position: Edge, scale: f32) -> Result<Seen> {
        let mut seen = Seen::with(Settings { look: Look::Base, position, ..Settings::default() }, scale)?;
        seen.bar.busy(&seen.painter, &crate::feeds::load::Loads::made_up(|_| {}).history, &[])?;
        seen.bar.say(&Face::Idle(Greeting::Morning), &mut Icons::new(), None)?;
        Ok(seen)
    }

    /// What the pill's panel and the status one's have, made up, before they open.
    fn told(t: &mut Seen) -> Result<()> {
        let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:00", today: lumbak_core::month::Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M"; 7], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
        t.bar.head(&t.painter, &home, &mut Icons::new())?;
        let network = status::Network { kind: status::NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
        let state = lumbak_core::quick::State { wifi: Some(true), quiet: Some(false), dark: Some(true), sound: true, ..Default::default() };
        t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &[("a", "Speakers", true)], apps: None, screens: &[], state, network: &network, devices: &[], battery: None, known: true, leaving: false })
    }

    fn middle(at: Shape) -> (f32, f32) {
        (at.x + at.w / 2.0, at.y + at.h / 2.0)
    }

    /// The bar takes all of its edge and leaves nothing under it; the apps are in the middle, what the order has before them
    /// at one end and the rest at the other; and the strip is as deep as the bar.
    #[test]
    fn it_is_flush_with_its_edge_from_end_to_end() -> Result<()> {
        for edge in Edge::ALL {
            let mut t = seen(edge, 1.0)?;
            let (long, deep) = edge.pair((SIZE.0 as f32, SIZE.1 as f32));
            let high = if edge.stands() { 44.0 } else { HEIGHT };
            let at = t.bar.screen.lay(t.bar.ground());
            assert_eq!((at.x, at.y, at.w, at.h), (0.0, deep - high, long, high), "{edge:?}");
            assert_eq!(t.bar.thickness(), high as i32);
            let runs = |t: &Seen| t.bar.shapes().map(|s| t.bar.run(s));
            let [load, pill, apps, status, clock, ..] = runs(&t);
            assert!(load.0 == 0.0 && load.0 + load.1 < pill.0 && pill.0 + pill.1 < apps.0, "{edge:?}");
            assert!((apps.0 + apps.1 / 2.0 - long / 2.0).abs() <= 1.0, "{edge:?}");
            assert!(apps.0 + apps.1 < status.0 && status.0 + status.1 < clock.0 && clock.0 + clock.1 == long, "{edge:?}");
            // (And the corners of the screen are of what is there.)
            for (along, part) in [(0.0, Part::Load), (long - 1.0, Part::Clock)] {
                let at = t.bar.screen.turn(Shape { x: along, y: deep - 1.0, w: 1.0, h: 1.0, r: 0.0 });
                assert_eq!(t.bar.part_at(at.x, at.y), Some(part), "{edge:?}");
            }
            // In another order, at the other ends.
            let mut chosen = t.bar.chosen().clone();
            chosen.order.reverse();
            t.bar.set(&chosen)?;
            let now = runs(&t);
            assert_eq!((now[Part::Clock as usize].0, now[Part::Apps as usize]), (0.0, apps), "{edge:?}");
        }
        Ok(())
    }

    /// Each panel is over what it is of, beside the bar and whole on the screen; nothing on the bar moves for it, and both
    /// answer to the pointer.
    #[test]
    fn a_panel_comes_out_over_its_part_and_moves_nothing() -> Result<()> {
        for edge in Edge::ALL {
            let mut t = seen(edge, 1.0)?;
            t.bar.history(&t.painter, &crate::feeds::load::Loads::made_up(|_| {}).history)?;
            for (panel, part, hit) in [(Panel::Widget(Widget::Load), Part::Load, Hit::Widget(Widget::Load)), (Panel::Quick, Part::Status, Hit::System), (Panel::Home, Part::Pill, Hit::Pill)] {
                let shut = t.bar.shapes();
                told(&mut t)?;
                t.bar.open(Some(panel))?;
                assert!(t.bar.shapes() == shut, "{edge:?}");
                let at = t.bar.panel_at(panel);
                let (over, bar) = (t.bar.screen.lay(at), t.bar.screen.lay(t.bar.ground()));
                assert_eq!(over.y + over.h, bar.y - ABOVE, "{edge:?}");
                assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32, "{edge:?} {at:?}");
                assert!(t.bar.glass_of(panel).to() == at);
                let (inside, on) = ((at.x + 3.0, at.y + at.h / 2.0), middle(shut[part as usize]));
                assert!(t.bar.beneath(inside.0, inside.1) == Some(hit), "{edge:?} {part:?}");
                assert!(!t.bar.on_row(inside) && t.bar.on_row(on), "{edge:?} {part:?}");
                t.bar.open(None)?;
                assert!(t.bar.beneath(inside.0, inside.1).is_none());
            }
        }
        Ok(())
    }

    /// Clicked on the clock, the pill's panel comes out of there; asked for with a key, out of the pill.
    #[test]
    fn the_clock_has_the_panel_over_it() -> Result<()> {
        let mut t = seen(Edge::Bottom, 1.0)?;
        told(&mut t)?;
        let wide = t.bar.home_size().0;
        let clock = middle(t.bar.shapes()[Part::Clock as usize]);
        t.bar.point(Some(clock))?;
        t.bar.press(Some(clock))?;
        t.bar.press(None)?;
        t.bar.open(Some(Panel::Home))?;
        assert_eq!(t.bar.panel_at(Panel::Home).x, SIZE.0 as f32 - wide - ABOVE);
        t.bar.open(None)?;
        t.bar.open(Some(Panel::Home))?;
        // (As near to its middle as the side of the screen lets it.)
        let pill = middle(t.bar.shapes()[Part::Pill as usize]).0;
        assert_eq!(t.bar.panel_at(Panel::Home).x, (pill - wide / 2.0).round().max(ABOVE));
        Ok(())
    }

    /// The light goes with the pointer from part to part, stays under one whose panel is open, and leaves the apps to theirs.
    #[test]
    fn what_the_pointer_is_on_is_lit() -> Result<()> {
        let mut t = seen(Edge::Bottom, 1.0)?;
        let lit = |t: &Seen| t.bar.base.as_ref().unwrap().lit.get();
        let row = t.bar.shapes();
        for part in [Part::Clock, Part::Status, Part::Load] {
            let at = middle(row[part as usize]);
            t.bar.point(Some(at))?;
            assert_eq!(lit(&t), Some((part, false)));
            t.bar.press(Some(at))?;
            assert_eq!(lit(&t), Some((part, true)));
            t.bar.press(None)?;
        }
        t.bar.open(Some(Panel::Quick))?;
        t.bar.point(None)?;
        assert_eq!(lit(&t), Some((Part::Status, false)));
        t.bar.open(None)?;
        assert_eq!(lit(&t), None);
        t.bar.point(Some((t.bar.middle(Hit::App(1)), row[2].y + 20.0)))?;
        assert_eq!((lit(&t), t.bar.hot), (None, Some(2)));
        Ok(())
    }

    /// A part is taken to the other end along the bar, never out of it, and its light goes with it.
    #[test]
    fn a_part_is_dragged_to_the_other_end() -> Result<()> {
        for edge in Edge::ALL {
            let mut t = seen(edge, 1.0)?;
            let (x, y) = middle(t.bar.shapes()[Part::Clock as usize]);
            t.bar.grasp(x, y);
            for along in [t.bar.along_at(x, y), 40.0, 0.0] {
                t.bar.haul(&t.painter, along)?;
            }
            let (held, ground) = (t.bar.clock.to(), t.bar.ground());
            assert_eq!(t.bar.run(held).0, 0.0, "{edge:?}");
            assert_eq!((t.bar.screen.lay(held).y, t.bar.base.as_ref().unwrap().lit.get()), (t.bar.screen.lay(ground).y, Some((Part::Clock, true))), "{edge:?}");
            assert!(matches!(t.bar.let_go()?, Some(Dropped::Part(order, _)) if order[0] == Part::Clock), "{edge:?}");
            assert_eq!(t.bar.run(t.bar.shapes()[Part::Clock as usize]).0, 0.0, "{edge:?}");
        }
        Ok(())
    }

    /// Out of the way there is nothing of it on the screen, its glass included.
    #[test]
    fn hidden_all_of_it_is_past_its_edge() -> Result<()> {
        for edge in Edge::ALL {
            let mut t = seen(edge, 1.0)?;
            t.bar.sink()?;
            let ground = t.bar.base.as_ref().unwrap().ground.to();
            assert!(t.bar.screen.lay(ground).y > t.bar.screen.deep(), "{edge:?}");
            assert!(t.bar.shapes().into_iter().all(|s| t.bar.screen.lay(s).y > t.bar.screen.deep()), "{edge:?}");
        }
        Ok(())
    }

    /// The compositor's own picture: the glass is there between the parts and at the very edge, with its line on the inner
    /// side, and the desktop is as it was next to it.
    #[test]
    fn it_is_one_glass_with_a_line_on_its_inner_side() -> Result<()> {
        for edge in Edge::ALL {
            let t = seen(edge, 1.0)?;
            let picture = t.seen(&format!("base-{edge:?}"))?;
            let (long, deep) = edge.pair(SIZE);
            // (So far along the bar, and that deep in the screen.)
            let px = |along: i32, from: i32| {
                let at = t.bar.screen.turn(Shape { x: along as f32, y: (deep - 1 - from) as f32, w: 1.0, h: 1.0, r: 0.0 });
                picture.at(at.x as i32, at.y as i32)
            };
            let light = |[b, g, r, _]: [u8; 4]| b as i32 + g as i32 + r as i32;
            let high = t.bar.px(t.bar.high()) as i32;
            for along in [1, 3, long - 2] {
                assert!(light(px(along, high)) > light(px(along, high - 4)) + 60, "{edge:?}: the desktop is not the bar");
                assert!(light(px(along, high - 1)) > light(px(along, high - 4)) + 15, "{edge:?}: its line");
                assert!((light(px(along, 0)) - light(px(along, 5))).abs() < 12, "{edge:?}: and none at the screen's edge");
            }
        }
        Ok(())
    }

    /// The bar and what comes out of it are of the one colour chosen, whether they were there or come after; and with nothing seen
    /// through them, of that very colour. (`LUMBAK_SHOTS` keeps these, and more of them.)
    #[test]
    fn the_colour_chosen_is_that_of_all_there_is() -> Result<()> {
        use lumbak_core::icon_look::Tint;
        let kept = std::env::var_os("LUMBAK_SHOTS").is_some();
        let all = [("solid", Tint::Fixed([16, 38, 92]), 100), ("auto", Tint::Own, 50), ("clear", Tint::Own, 0), ("black", Tint::Fixed([0; 3]), 85), ("wine", Tint::Fixed([88, 22, 40]), 60), ("accent", Tint::Accent, 100), ("yellow", Tint::Fixed([255, 230, 0]), 75)];
        for (n, (name, bar_tint, bar_tint_strength)) in all.into_iter().enumerate().take(if kept { all.len() } else { 1 }) {
            for look in [Look::Islands, Look::Base].into_iter().filter(|look| !kept || n == 0 || (n % 2 == 0) == (*look == Look::Islands)) {
                let chosen = Settings { look, bar_tint, bar_tint_strength, ..Settings::default() };
                let mut t = Seen::with(chosen.clone(), 1.0)?;
                t.bar.say(&Face::Idle(Greeting::Morning), &mut Icons::new(), None)?;
                told(&mut t)?;
                // (The bar is there already; the panel's glass, in Base, and the menu are made after.)
                crate::accent::tell(&t.painter, &chosen, true)?;
                t.bar.open(Some(Panel::Quick))?;
                let ground = t.bar.ground();
                t.bar.menu(&t.engine, &t.painter, (t.bar.middle(Hit::App(1)), ground.y + 20.0), None)?;
                let shot = t.seen(&format!("ground-{name}-{look:?}"))?;
                if n > 0 {
                    continue;
                }
                let (panel, menu) = (t.bar.panel_at(Panel::Quick), t.bar.menu.as_ref().unwrap().at);
                let pill = t.bar.shapes()[Part::Apps as usize];
                for (what, x, y) in [("the bar", pill.x + pill.w / 2.0, pill.y + 2.0), ("the panel", panel.x + panel.w / 2.0, panel.y + 5.0), ("the menu", menu.x + menu.w / 2.0, menu.y + 3.0)] {
                    assert_eq!(shot.at(x as i32, y as i32), [92, 38, 16, 255], "{look:?}: {what}");
                }
            }
        }
        Ok(())
    }

    /// The wheel over the volume: the words that are up follow it, on the same glass.
    #[test]
    fn the_words_that_are_up_say_what_is_so_now() -> Result<()> {
        let mut t = seen(Edge::Bottom, 1.0)?;
        t.bar.reword("nothing is up")?;
        assert!(t.bar.peeked().is_none());
        t.bar.peek(&t.engine, &t.painter, Some((Hit::System, "Volume 46%")), &[])?;
        let was = t.bar.peek.as_ref().unwrap().at;
        let words = "Volume 100%, and louder it can't be";
        t.bar.reword(words)?;
        let now = t.bar.peek.as_ref().unwrap().at;
        assert!(now.w > was.w);
        t.seen("base-reworded")?;
        // Where they would be if they had come so.
        t.bar.peek(&t.engine, &t.painter, Some((Hit::System, words)), &[])?;
        let anew = t.bar.peek.as_ref().unwrap().at;
        assert_eq!((now.x, now.y, now.w, now.h, now.r), (anew.x, anew.y, anew.w, anew.h, anew.r));
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): a song, what is lit, the names, a menu and the panels.
    #[test]
    fn what_comes_out_of_it() -> Result<()> {
        let mut t = seen(Edge::Bottom, 1.0)?;
        let track = Track { title: "A made-up song".into(), artist: "Nobody".into(), app: String::new(), playing: true };
        t.bar.say(&Face::Media(track), &mut Icons::new(), None)?;
        let row = t.bar.shapes();
        t.bar.point(Some(middle(row[Part::Clock as usize])))?;
        t.bar.peek(&t.engine, &t.painter, Some((Hit::App(2), "An app")), &[])?;
        let shot = t.seen("base-song")?;
        // The light is on the clock's end, not between it and the status.
        let clock = row[Part::Clock as usize];
        let light = |x: f32| shot.at(x as i32, clock.y as i32 + 8)[0] as i32;
        assert!(light(clock.x + 14.0) > light(clock.x - 4.0) + 8, "{} {}", light(clock.x + 14.0), light(clock.x - 4.0));
        t.bar.peek(&t.engine, &t.painter, None, &[])?;

        t.bar.history(&t.painter, &crate::feeds::load::Loads::made_up(|_| {}).history)?;
        t.bar.open(Some(Panel::Widget(Widget::Load)))?;
        let at = t.bar.panel_at(Panel::Widget(Widget::Load));
        let shot = t.seen("base-load")?;
        assert!(shot.at(at.x as i32 + 20, at.y as i32 + 40)[0] < 160, "there is a glass");
        told(&mut t)?;
        t.bar.open(Some(Panel::Quick))?;
        t.seen("base-quick")?;
        let mut start = Start::of_nobody();
        t.bar.start_room(&mut start, &[]);
        told(&mut t)?;
        t.bar.open(Some(Panel::Home))?;
        t.bar.start(&t.engine, &t.painter, &mut start, &[])?;
        assert!(t.bar.start_at() == Some(t.bar.panel_at(Panel::Home)));
        t.seen("base-home")?;
        t.bar.open(None)?;
        let at = (t.bar.middle(Hit::App(2)), row[2].y + 20.0);
        t.bar.menu(&t.engine, &t.painter, at, None)?;
        t.seen("base-menu")?;
        t.bar.menu_away()?;
        Ok(())
    }
}
