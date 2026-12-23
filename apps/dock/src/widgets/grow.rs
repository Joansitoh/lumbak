//! A widget's bubble growing into its panel, and back (the Islands design, `Settings::islands`).
//!
//! The panel's window opens behind the bar's at its final size, over the bubble too: what grows is
//! the box drawn in it (mod.slint `WidgetPop`), from the bubble to the whole window. The card stays
//! the bar's, on top and in its place; its bubble's glass fades over the panel, and the others make
//! room (bar/layout.rs `part`, bar/dock.rs `Dock::part`). Both windows draw from one progress,
//! [`Grown::t`]; nothing runs once it arrives. Where it can't (a panel too big for the room, the
//! flat look, Windows' animations off, an edge-to-edge or vertical bar) the panel opens as usual.
use super::{Anchor, POP_EDGE, POP_PAD_X, POP_PAD_Y, WidgetPop};
use lumbak_core::settings::Position;
use slint::Color;
use std::time::Instant;
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};

/// The panel's corner at most (logical px); the bubble's own if it's less round.
const CORNER: f32 = 18.0;
/// Between the bubble and the content, besides its padding: the bar's window keeps the pointer for
/// itself that near the bar (its reserved strip).
const LIFT: f32 = 4.0;
/// Around the content on its other sides, besides its padding: the corners are rounder than an
/// ordinary panel's.
pub(super) const RIM: f32 = 7.0;
const OPEN: f32 = 0.18;
const CLOSE: f32 = 0.14;

/// The bubble a panel grows out of.
#[derive(Clone, Copy, PartialEq)]
pub struct Origin {
    pub dock: HWND,
    /// Where it rests, screen px.
    pub rect: RECT,
    /// Its corner (logical px).
    pub radius: f32,
    /// The panel's background (glass.rs `surface`).
    pub bg: Color,
}

impl Origin {
    /// The part of the window beside the content: the bubble and [`LIFT`] (logical px).
    fn head(&self, k: f32) -> f32 {
        (self.rect.bottom - self.rect.top) as f32 / k + LIFT
    }

    /// Where the content's box starts, down the window (logical px).
    pub(super) fn top(&self, a: &Anchor) -> f32 {
        if a.edge == Position::Top { self.head(a.scale) } else { RIM }
    }

    /// The window of a panel whose content is `w` x `h` (logical px): over the bubble, centred on it
    /// and towards the inside of the screen, [`POP_EDGE`] from the monitor's sides (or as near as the
    /// bubble is). None: it doesn't fit.
    pub(super) fn window(&self, a: &Anchor, (w, h): (f32, f32)) -> Option<RECT> {
        let px = |v: f32| (v * a.scale).round() as i32;
        let (b, m, edge) = (self.rect, a.mon, px(POP_EDGE));
        let cx = px(w + 2.0 * (POP_PAD_X + RIM)).max(b.right - b.left);
        let cy = px(h + 2.0 * POP_PAD_Y + RIM + self.head(a.scale));
        let (lo, hi) = (b.left.min(m.left + edge), b.right.max(m.right - edge));
        let (top, bottom) = if a.edge == Position::Top { (b.top, b.top + cy) } else { (b.bottom - cy, b.bottom) };
        let fits = if a.edge == Position::Top { bottom <= m.bottom - edge } else { top >= m.top + edge };
        if cx > hi - lo || !fits {
            return None;
        }
        let left = ((b.left + b.right - cx) / 2).clamp(lo, hi - cx);
        Some(RECT { left, top, right: left + cx, bottom })
    }
}

/// A bubble grown into its panel, or on the way.
pub struct Grown {
    pub slot: usize,
    pub dock: HWND,
    /// The panel's left and right on screen.
    pub ends: (i32, i32),
    /// 0 the bubble, 1 the panel.
    pub t: f32,
    pub(super) hz: u32,
    /// The bubble as the bar draws it now, making room for another too (screen px).
    pub(super) bubble: RECT,
    /// From where to where `t` goes, and since when (None: from the next frame).
    way: (f32, f32),
    since: Option<Instant>,
    /// Its window is drawn for the first time, the slowest frame: before starting.
    fresh: bool,
}

impl Grown {
    pub(super) fn new(slot: usize, o: &Origin, hz: u32) -> Self {
        Grown { slot, dock: o.dock, ends: (o.rect.left, o.rect.right), t: 0.0, hz, bubble: o.rect, way: (0.0, 1.0), since: None, fresh: true }
    }

    /// Go to `to` (0 or 1) from wherever it is.
    pub(super) fn head(&mut self, to: f32) {
        if self.way.1 != to {
            self.way = (self.t, to);
            self.since = None;
        }
    }

    pub(super) fn moving(&self) -> bool {
        self.t != self.way.1
    }

    /// Back in its bubble: nothing left of it.
    pub(super) fn gone(&self) -> bool {
        self.t == 0.0 && self.way.1 == 0.0
    }

    pub(super) fn step(&mut self, now: Instant) {
        if std::mem::take(&mut self.fresh) || !self.moving() {
            return;
        }
        let (from, to) = self.way;
        let x = (now - *self.since.get_or_insert(now)).as_secs_f32() / if to > from { OPEN } else { CLOSE };
        self.t = if x >= 1.0 { to } else { from + (to - from) * (1.0 - (1.0 - x).powi(3)) }; // ease-out
    }
}

/// Give `ui` what doesn't change while it grows: the part beside the content, the look.
pub(super) fn dress(ui: &WidgetPop, o: &Origin, a: &Anchor) {
    use slint::ComponentHandle;
    ui.set_grow(true);
    ui.set_shown(true); // no fade of its own
    ui.set_content_y(o.top(a));
    let p = ui.global::<crate::ui::Panel>();
    p.set_bg(o.bg);
    p.set_rim(RIM);
    p.set_radius(0.0); // the box's corners cut what reaches them
}

/// Draw `ui`, in a window at `pos` of `size`, at progress `t` from `bubble` (screen px).
pub(super) fn shape(ui: &WidgetPop, o: &Origin, k: f32, (pos, size): (POINT, SIZE), t: f32, bubble: RECT) {
    let mix = |a: i32, b: i32| ((a as f32 + (b - a) as f32 * t).round()) / k; // whole pixels
    let (l, r) = (mix(bubble.left - pos.x, 0), mix(bubble.right - pos.x, size.cx));
    let (u, d) = (mix(bubble.top - pos.y, 0), mix(bubble.bottom - pos.y, size.cy));
    ui.set_gx(l);
    ui.set_gy(u);
    ui.set_gw(r - l);
    ui.set_gh(d - u);
    ui.set_gr(o.radius + (o.radius.min(CORNER) - o.radius) * t);
    ui.set_reveal(((t - 0.3) / 0.7).clamp(0.0, 1.0));
}

#[cfg(test)]
mod tests {
    use super::super::{Entry, Registry, TYPES, WIn, card_key};
    use super::*;
    use crate::bar::dock::{Dock, Monitor};
    use crate::platform::Button;
    use lumbak_core::settings::{Place, Settings, WidgetInstance};
    use slint::ComponentHandle;
    use std::time::Duration;

    /// An Islands bar on a `w` x `h` monitor with widgets `kinds` and their sample data, in memory.
    fn bar(kinds: &[&str], (w, h): (i32, i32), scale: f32) -> (Dock, Registry) {
        crate::settings_app::headless::in_memory();
        let mut s = lumbak_core::presets::apply(&Settings::default(), lumbak_core::presets::template("islands").unwrap());
        let mut r = Registry { seen: Some(true), accent: crate::widgets::util::accent(&s), ..Default::default() };
        for (rank, &kind) in kinds.iter().enumerate() {
            let inst = WidgetInstance { id: kind.into(), kind: kind.into(), place: Place::Bubble, group: None, opts: Default::default() };
            let mut w = (TYPES.iter().find(|t| t.kind == kind).unwrap().demo)(&inst);
            w.configure(&inst, &s);
            r.list.push(Entry { id: kind.into(), kind: kind.into(), place: Place::Bubble, card: card_key(&inst), rank, pop: true, click: true, sys: None, warned: false, w });
            s.widgets.push(inst);
        }
        r.data.set_vec(r.list.iter().map(|e| r.row(e)).collect::<Vec<_>>());
        r.relay();
        let mon = Monitor { rect: RECT { left: 0, top: 0, right: w, bottom: h }, key: "main".into(), device: String::new(), scale, hz: 144 };
        let mut d = Dock::headless(mon, &s);
        r.apply(&d.ui);
        d.set_widgets(r.layout());
        // Any glass, for what it costs to draw (without this PC's wallpaper).
        let size = d.ui.window().size();
        let mut glass = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(size.width, size.height);
        glass.make_mut_slice().fill(slint::Rgba8Pixel { r: 30, g: 40, b: 80, a: 255 });
        d.ui.set_glass_image(slint::Image::from_rgba8_premultiplied(glass));
        d.ui.set_tint(Color::from_argb_u8(0, 0, 0, 0));
        (d, r)
    }

    /// What app.rs does in a frame.
    fn frame(d: &mut Dock, r: &mut Registry, now: Instant) {
        r.grow(now);
        d.part(r.grown(d.hwnd()));
        d.step(0.007, None);
        r.follow(d);
        slint::platform::update_timers_and_animations();
        r.frame();
        d.render();
    }

    fn click(d: &Dock, r: &mut Registry, slot: usize) {
        for ev in [WIn::Move(20.0, 5.0), WIn::Down(Button::Left, 20.0, 5.0), WIn::Up(Button::Left, 20.0, 5.0)] {
            r.input(d.hwnd(), Some(slot), d.widget_anchor(slot), ev);
        }
    }

    #[test]
    fn a_bubble_grows_the_others_make_room_and_come_back() {
        let (mut d, mut r) = bar(&["clock", "ai", "media"], (1920, 1080), 1.0);
        let t0 = Instant::now();
        let mut n = 0;
        let mut run = |d: &mut Dock, r: &mut Registry, frames: usize| {
            for _ in 0..frames {
                n += 7;
                frame(d, r, t0 + Duration::from_millis(n));
            }
        };
        run(&mut d, &mut r, 60);
        let rest: Vec<_> = (0..3).map(|i| d.bubble(i).unwrap().1).collect();
        let free = |d: &Dock, a: usize, by: (i32, i32)| {
            let b = d.bubble(a).unwrap().0;
            b.right + 8 <= by.0 || b.left >= by.1 + 8
        };
        click(&d, &mut r, 1);
        assert!(r.held() && r.grown_up() && r.animating().is_some());
        run(&mut d, &mut r, 10);
        let g = &r.grown[0];
        assert!(g.t > 0.0 && g.t < 1.0, "on its way");
        run(&mut d, &mut r, 40);
        let ends = r.grown[0].ends;
        assert!(r.grown[0].t == 1.0 && ends.1 - ends.0 > rest[1].right - rest[1].left);
        assert!(free(&d, 0, ends) && free(&d, 2, ends) && d.bubble(1).unwrap().0 == rest[1]);
        assert!(r.animating().is_none(), "nothing runs once it's open");
        // Straight to another's: that one opens while this one closes, and only one is left.
        click(&d, &mut r, 2);
        assert!(r.pop.as_ref().is_some_and(|p| p.slot == 2) && r.closing.is_some());
        run(&mut d, &mut r, 60);
        assert!(r.grown.len() == 1 && r.closing.is_none());
        assert!(free(&d, 0, r.grown[0].ends) && free(&d, 1, r.grown[0].ends));
        // Closed: every bubble where it was, nothing left.
        click(&d, &mut r, 2);
        run(&mut d, &mut r, 60);
        assert!(r.pop.is_none() && r.closing.is_none() && r.grown.is_empty() && r.animating().is_none());
        assert!((0..3).all(|i| d.bubble(i).unwrap() == (rest[i], rest[i])));
    }

    /// Run by hand, in an optimized build: the time each frame takes to lay out and draw both
    /// windows (sending them to the screen isn't in it, nor are the apps' icons).
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_frame_takes() {
        for (name, size, scale) in [("1080p", (1920, 1080), 1.0), ("4K", (3840, 2160), 2.0)] {
            std::thread::spawn(move || {
                let kinds = ["clock", "ai", "media", "weather", "system"];
                let (mut d, mut r) = bar(&kinds, size, scale);
                let mut now = Instant::now();
                for (slot, kind) in kinds.iter().enumerate() {
                    let (mut first, mut all) = (vec![], vec![]);
                    for i in 0..40 {
                        let mut t = Instant::now();
                        click(&d, &mut r, slot); // opens, closes
                        for f in 0..32 {
                            now += Duration::from_micros(6944);
                            if f > 0 {
                                t = Instant::now();
                            }
                            frame(&mut d, &mut r, now);
                            let ms = t.elapsed().as_secs_f32() * 1000.0;
                            if f == 0 && i % 2 == 0 {
                                first.push(ms);
                            } else if r.grown.iter().any(|g| g.moving()) {
                                all.push(ms);
                            }
                        }
                    }
                    let p = |v: &mut Vec<f32>, q: f32| {
                        v.sort_by(f32::total_cmp);
                        v[((v.len() - 1) as f32 * q) as usize]
                    };
                    println!("{name} {kind:8} {} frames: median {:.2} ms, 95 % {:.2} ms, worst {:.2} ms; before it moves (its window made and drawn) {:.2} ms", all.len(), p(&mut all, 0.5), p(&mut all, 0.95), p(&mut all, 1.0), p(&mut first, 0.5));
                }
            })
            .join()
            .unwrap();
        }
    }

    fn at(left: i32, w: i32, edge: Position) -> (Origin, Anchor) {
        let (top, bottom) = if edge == Position::Top { (10, 62) } else { (1018, 1070) };
        let rect = RECT { left, top, right: left + w, bottom };
        let mon = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        (Origin { dock: HWND::default(), rect, radius: 22.0, bg: Color::default() }, Anchor { card: rect, mon, scale: 1.0, edge, hz: 60, grow: None })
    }

    #[test]
    fn the_panel_covers_its_bubble_and_stays_on_the_monitor() {
        let win = |left, w, edge, size| {
            let (o, a) = at(left, w, edge);
            o.window(&a, size).map(|r| (r.left, r.top, r.right, r.bottom))
        };
        // Centred on its bubble, up from a bar at the bottom, down from one at the top.
        let size = (272.0, 293.0);
        assert_eq!(win(900, 100, Position::Bottom, size), Some((800, 1070 - 368, 1100, 1070)));
        assert_eq!(win(900, 100, Position::Top, size), Some((800, 10, 1100, 378)));
        // Near a side: 8 px from it, the bubble inside.
        assert_eq!(win(1800, 100, Position::Bottom, size).map(|r| (r.0, r.2)), Some((1612, 1912)));
        assert_eq!(win(2, 100, Position::Bottom, size).map(|r| (r.0, r.2)), Some((2, 302)));
        // A bubble wider than its panel: as wide as it.
        assert_eq!(win(700, 500, Position::Bottom, size).map(|r| (r.0, r.2)), Some((700, 1200)));
        // Taller or wider than the screen: an ordinary panel.
        assert!(win(900, 100, Position::Bottom, (272.0, 1100.0)).is_none() && win(900, 100, Position::Top, (1950.0, 300.0)).is_none());
    }

    #[test]
    fn it_turns_back_halfway_without_a_jump() {
        let (o, _) = at(900, 100, Position::Bottom);
        let t0 = Instant::now();
        let ms = |n: u64| t0 + Duration::from_millis(n);
        let mut g = Grown::new(0, &o, 60);
        g.step(ms(0)); // its window's first frame: at rest
        g.step(ms(50));
        assert!(g.t == 0.0 && g.moving() && !g.gone());
        g.step(ms(110));
        let half = g.t;
        assert!(half > 0.3 && half < 1.0);
        // Closed on the way: from there, always down.
        g.head(0.0);
        g.step(ms(120));
        assert_eq!(g.t, half);
        g.step(ms(160));
        let low = g.t;
        assert!(low < half && low > 0.0);
        // And opened again.
        g.head(1.0);
        g.step(ms(170));
        assert_eq!(g.t, low);
        g.step(ms(171));
        assert!(g.t > low && g.t < half);
        g.step(ms(400));
        assert!(g.t == 1.0 && !g.moving());
        g.head(0.0);
        g.step(ms(400));
        g.step(ms(600));
        assert!(g.gone() && !g.moving());
    }
}
