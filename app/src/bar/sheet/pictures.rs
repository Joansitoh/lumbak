//! The things chosen by a picture of them: the looks, where the bar is, the window switcher, the Start menu. Each is a small screen.
use super::*;

/// The looks offered, ours first, then macOS's and Windows', each with its name.
pub fn looks() -> [(settings::Look, &'static str); 7] {
    use settings::Look::*;
    [(Islands, crate::say("Islands", "Islas")), (Base, "Base"), (Macos, "macOS"), (Windows10, "Windows 10"), (Windows81, "Windows 8.1"), (Windows7, "Windows 7"), (WindowsVista, "Windows Vista")]
}

/// The edges of the screen, each with its name.
pub fn edges() -> [(Edge, &'static str); 4] {
    let say = crate::say::<&'static str>;
    [(Edge::Bottom, say("Bottom", "Abajo")), (Edge::Top, say("Top", "Arriba")), (Edge::Left, say("Left side", "Izquierda")), (Edge::Right, say("Right side", "Derecha"))]
}

/// What a small screen is drawn with: a box by its corner from that of `at`, its size, its corners and its colour.
pub(super) fn blocks(fills: &mut Vec<(Shape, Color)>, at: Shape) -> impl FnMut(f32, f32, f32, f32, f32, Color) {
    move |x, y, w, h, r, tint| fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint))
}

impl Plan<'_> {
    /// A card for each of `all`, one beside another: its picture, and its name on the plate that goes to the
    /// one chosen. Asleep they are dim and take no click. Where they end.
    pub(super) fn cards<T: Copy>(&mut self, at: (f32, f32, f32), all: &[(T, &str, Settings, bool)], draw: fn(&mut Self, T, Shape), awake: bool) -> Result<f32> {
        let all: Vec<_> = all.iter().map(|(what, said, to, lit)| (*what, *said, Act::Become(to.clone()), *lit)).collect();
        self.cards_that(at, &all, draw, awake)
    }

    /// The same, each with what a click on it does.
    pub(super) fn cards_that<T: Copy>(&mut self, (x, y, wide): (f32, f32, f32), all: &[(T, &str, Act, bool)], draw: fn(&mut Self, T, Shape), awake: bool) -> Result<f32> {
        let (pen, seen) = if awake { (Pen::Face, 1.0) } else { (Pen::Faint, ASLEEP) };
        let (gap, pad, pic, name) = (self.px(12.0), self.px(8.0), self.px(CARD.0), self.px(30.0));
        // (More than four don't fit side by side with their names.)
        let across = if all.len() > 4 { 3 } else { all.len() };
        let w = ((wide - gap * (across - 1) as f32) / across as f32).floor();
        let high = pad + pic + pad + name + pad;
        let top = y;
        for (n, (what, said, to, lit)) in all.iter().enumerate() {
            let y = top + (n / across) as f32 * (high + gap);
            let at = Shape { x: x + (n % across) as f32 * (w + gap), y, w, h: high, r: self.px(14.0) };
            self.fill(at, RAISED);
            self.name(said, "", y, y + high);
            self.desk(seen, Shape { x: at.x + pad, y: y + pad, w: w - 2.0 * pad, h: pic, r: 0.0 }, |plan, at| draw(plan, *what, at));
            let plate = Shape { x: at.x + pad, y: y + pad + pic + pad, w: w - 2.0 * pad, h: name, r: name / 2.0 };
            if *lit {
                self.moving.push(Moving { at: plate, opacity: seen, knob: false });
            }
            let (wide, room) = (self.wide(pen, said)?, plate.w - 2.0 * pad);
            self.word(pen, said, plate.x + ((plate.w - wide.min(room)) / 2.0).round(), plate.y + name / 2.0, room)?;
            if awake {
                self.spots.push((at, to.clone()));
            }
        }
        Ok(top + all.len().div_ceil(across) as f32 * (high + gap) - gap)
    }

    /// The looks offered from `top` down, each with its picture: so many at most on a line, ours first and under them those that are as a system's. Where they end.
    /// With a switch on those that have a pack of icons (`icons`).
    pub(super) fn looks(&mut self, x: f32, mut top: f32, inner: f32, most: usize, chosen: &Settings) -> Result<f32> {
        // What shows is the look in use: one that isn't offered can be in the file, but not on screen.
        let using = looks().into_iter().find(|(look, _)| *look == chosen.look).map_or(settings::Look::Islands, |l| l.0);
        let (gap, (pic, card)) = (self.px(12.0), (self.px(CARD.0), self.px(CARD.1)));
        // (macOS' is beside ours: each heading is over its first.)
        for (named, some) in [(&[("lumbak", 0), ("macOS", 2)][..], &looks()[..3]), (&[("Windows", 0)], &looks()[3..])] {
            let across = some.len().clamp(3, most);
            let w = ((inner - gap * (across - 1) as f32) / across as f32).floor();
            for (name, first) in named {
                self.word(Pen::Dim, name, x + *first as f32 * (w + gap), top + self.px(8.0), f32::MAX)?;
            }
            top += self.px(24.0);
            for (n, (look, name)) in some.iter().enumerate() {
                if n > 0 && n % across == 0 { top += card + gap; }
                let at = Shape { x: x + (n % across) as f32 * (w + gap), y: top, w, h: card, r: self.px(14.0) };
                let lit = *look == using;
                self.name(name, "", top, top + card);
                self.fill(at, if lit { Color { A: 70, ..accent::now() } } else { RAISED });
                self.desk(1.0, Shape { x: at.x + self.px(8.0), y: at.y + self.px(8.0), w: w - self.px(16.0), h: pic, r: 0.0 }, |plan, at| plan.picture(*look, at));
                let mid = at.y + self.px(8.0) + pic + (card - pic - self.px(8.0)) / 2.0;
                self.word(Pen::Face, name, at.x + self.px(12.0), mid, f32::MAX)?;
                if lit {
                    let x = at.x + w - self.px(12.0) - self.wide(Pen::Glyph, "\u{E73E}")?;
                    self.word(Pen::Glyph, "\u{E73E}", x, mid, f32::MAX)?;
                }
                self.spots.push((at, Act::Become(Settings { look: *look, ..chosen.clone() })));
            }
            top += card + self.px(14.0);
        }
        Ok(top - self.px(14.0))
    }

    /// A small screen with the bar as `look` has it.
    pub(super) fn picture(&mut self, look: settings::Look, at: Shape) {
        use settings::Look::*;
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = blocks(&mut self.fills, at);
        // Two windows, the one in front with something in it.
        block((at.w * 0.5).round(), px(18.0), (at.w * 0.36).round(), (at.h * 0.42).round(), px(3.0), Color { A: 34, ..WHITE });
        block(px(14.0), px(10.0), (at.w * 0.44).round(), (at.h * 0.5).round(), px(3.0), Color { A: 72, ..WHITE });
        for (y, wide, a) in [(15.0, 0.14, 190), (23.0, 0.36, 90), (29.0, 0.30, 90), (35.0, 0.20, 90)] {
            block(px(20.0), px(y), (at.w * wide).round(), px(3.0), px(1.5), Color { A: a, ..WHITE });
        }
        let light = Color { A: 215, ..WHITE };
        let span = |n: usize, size: f32| n as f32 * (size + px(3.0)) - px(3.0);
        // Dots for the apps, from `x` on: so many of them, so big and so round.
        macro_rules! dots {
            ($x:expr, $mid:expr, $n:expr, $size:expr, $r:expr) => {
                for i in 0..$n {
                    block($x + i as f32 * ($size + px(3.0)), $mid - $size / 2.0, $size, $size, $r, if i == 1 { accent::now() } else { light });
                }
            };
        }
        match look {
            // Pills that float: the one that changes, the apps, the status and the clock.
            Islands => {
                let (h, gap, wides) = (px(11.0), px(4.0), [px(26.0), px(52.0), px(20.0), px(24.0)]);
                let (y, mut x) = (at.h - px(5.0) - h, ((at.w - wides.iter().sum::<f32>() - 3.0 * gap) / 2.0).round());
                for (n, w) in wides.into_iter().enumerate() {
                    block(x, y, w, h, h / 2.0, DARK);
                    match n {
                        1 => dots!(x + ((w - span(5, px(5.0))) / 2.0).round(), y + h / 2.0, 5, px(5.0), px(2.5)),
                        _ => block(x + px(6.0), y + h / 2.0 - px(1.5), w - px(12.0), px(3.0), px(1.5), Color { A: 120, ..WHITE }),
                    }
                    x += w + gap;
                }
            }
            // One bar of the same glass, against the edge.
            Base | Windows11 => {
                let h = px(13.0);
                block(0.0, at.h - h, at.w, h, px(4.0), DARK);
                dots!(((at.w - span(6, px(5.0))) / 2.0).round(), at.h - h / 2.0, 6, px(5.0), px(2.5));
                block(at.w - px(22.0), at.h - h / 2.0 - px(1.5), px(16.0), px(3.0), px(1.5), Color { A: 120, ..WHITE });
            }
            // The Dock with its icons and the dots under them, and the menu bar over it all.
            Macos => {
                let (bar, h) = (px(7.0), px(14.0));
                block(0.0, 0.0, at.w, bar, px(3.0), Color { A: 90, R: 10, G: 12, B: 18 });
                block(px(5.0), px(2.0), px(3.0), px(3.0), px(1.5), light);
                for (x, w, a) in [(px(11.0), px(14.0), 215), (at.w - px(38.0), px(3.0), 170), (at.w - px(32.0), px(3.0), 170), (at.w - px(26.0), px(3.0), 170), (at.w - px(20.0), px(15.0), 170)] {
                    block(x, bar / 2.0 - px(1.0), w, px(2.0), px(1.0), Color { A: a, ..WHITE });
                }
                let (icon, gap) = (px(8.0), px(3.0));
                let wide = 6.0 * icon + 5.0 * gap + px(7.0);
                let (x, y) = (((at.w - wide) / 2.0).round(), at.h - px(3.0) - h);
                block(x, y, wide, h, px(4.5), Color { A: 120, R: 120, G: 128, B: 150 });
                for n in 0..6 {
                    let x = x + px(3.5) + n as f32 * (icon + gap);
                    block(x, y + px(2.5), icon, icon, px(2.0), if n == 1 { accent::now() } else { light });
                    if n % 2 == 1 {
                        block(x + (icon - px(1.5)) / 2.0, y + h - px(2.5), px(1.5), px(1.5), px(0.75), light);
                    }
                }
            }
            // Flat and square: the button, and the apps from the left.
            Windows10 => {
                let h = px(12.0);
                block(0.0, at.h - h, at.w, h, px(3.0), Color { A: 255, R: 12, G: 12, B: 14 });
                block(px(5.0), at.h - h / 2.0 - px(3.0), px(6.0), px(6.0), 0.0, light);
                dots!(px(18.0), at.h - h / 2.0, 5, px(6.0), 0.0);
                block(at.w - px(22.0), at.h - h / 2.0 - px(1.5), px(16.0), px(3.0), 0.0, Color { A: 120, ..WHITE });
            }
            // Flat too, in the window's colour: the four panes, and a plate under each app that is open.
            Windows81 => {
                let (h, side) = (px(13.0), px(3.0));
                let mid = at.h - (h / 2.0).round();
                block(0.0, at.h - h, at.w, h, px(3.0), Color { A: 255, R: 43, G: 108, B: 158 });
                for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    block(px(5.0) + x * (side + 1.0), mid - side + y * (side + 1.0), side, side, 0.0, light);
                }
                for i in 0..4 {
                    let x = px(17.0) + i as f32 * px(15.0);
                    if i < 2 {
                        block(x, at.h - h + 1.0, px(14.0), h - 2.0, 0.0, Color { A: if i == 0 { 130 } else { 60 }, ..WHITE });
                    }
                    block(x + px(4.0), mid - px(3.0), px(6.0), px(6.0), 0.0, light);
                }
                block(at.w - px(22.0), mid - px(1.5), px(16.0), px(3.0), 0.0, Color { A: 170, ..WHITE });
            }
            // Clear glass with a shine along its top, the round button and a box for each app.
            Windows7 => {
                let h = px(15.0);
                block(0.0, at.h - h, at.w, h, px(3.0), Color { A: 150, R: 150, G: 190, B: 232 });
                block(0.0, at.h - h, at.w, 1.0, 0.0, Color { A: 130, ..WHITE });
                block(px(4.0), at.h - h / 2.0 - px(5.5), px(11.0), px(11.0), px(5.5), Color { A: 255, R: 36, G: 110, B: 206 });
                block(px(7.5), at.h - h / 2.0 - px(2.0), px(4.0), px(4.0), px(2.0), light);
                for i in 0..3 {
                    block(px(20.0) + i as f32 * px(21.0), at.h - h / 2.0 - px(5.0), px(18.0), px(10.0), px(2.0), Color { A: if i == 0 { 120 } else { 60 }, ..WHITE });
                }
                block(at.w - px(22.0), at.h - h / 2.0 - px(1.5), px(16.0), px(3.0), px(1.5), Color { A: 170, ..WHITE });
            }
            // Low and nearly black, lighter in its upper half, with the button out over it and a title in each box.
            WindowsVista => {
                let h = px(11.0);
                block(0.0, at.h - h, at.w, h, px(3.0), Color { A: 250, R: 10, G: 16, B: 22 });
                block(0.0, at.h - h, at.w, (h / 2.0).round(), px(3.0), Color { A: 90, ..WHITE });
                block(px(3.0), at.h - px(13.0), px(13.0), px(13.0), px(6.5), Color { A: 255, R: 20, G: 40, B: 60 });
                block(px(4.0), at.h - px(12.0), px(11.0), px(11.0), px(5.5), Color { A: 255, R: 36, G: 110, B: 206 });
                block(px(7.5), at.h - px(8.5), px(4.0), px(4.0), px(2.0), light);
                for i in 0..2 {
                    let x = px(20.0) + i as f32 * px(33.0);
                    block(x, at.h - h + px(1.5), px(31.0), h - px(3.0), px(1.5), if i == 0 { Color { A: 70, ..WHITE } } else { Color { A: 190, R: 6, G: 8, B: 12 } });
                    block(x + px(3.0), at.h - h / 2.0 - px(2.0), px(4.0), px(4.0), px(1.0), if i == 1 { accent::now() } else { light });
                    block(x + px(9.0), at.h - h / 2.0 - px(1.0), px(17.0), px(2.0), px(1.0), light);
                }
                block(at.w - px(16.0), at.h - h / 2.0 - px(1.0), px(12.0), px(2.0), px(1.0), light);
            }
        }
    }

    /// A small screen with the bar at `edge`: pills that float, one bar of their glass, or one flat bar in Windows 10's look.
    pub(super) fn placed(&mut self, (edge, look): (Edge, settings::Look), at: Shape) {
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let ((long, deep), flat, base) = (edge.pair((at.w, at.h)), look.flat(), look == settings::Look::Base);
        // (As if it lay on the bottom, like the bar itself.)
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| {
            let [x, y, w, h] = edge.turn([x, y, w, h], deep);
            self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        };
        let (h, dot, gap) = (px(11.0), px(5.0), px(3.0));
        let (y, apps, r) = (deep - h - if flat || base { 0.0 } else { px(4.0) }, 3.0 * dot + 2.0 * gap, if flat { 0.0 } else { dot / 2.0 });
        // (macOS': the Dock there, and the menu bar over the screen whatever the edge.)
        if look == settings::Look::Macos {
            let wide = apps + 2.0 * gap;
            let x = ((long - wide) / 2.0).round();
            block(x, y, wide, h, gap, DARK);
            for n in 0..3 {
                block(x + gap + n as f32 * (dot + gap), y + (h - dot) / 2.0, dot, dot, 0.3 * dot, if n == 1 { accent::now() } else { Color { A: 215, ..WHITE } });
            }
            return self.fills.push((Shape { w: at.w, h: px(6.0), r: gap, ..at }, DARK));
        }
        let x = if flat {
            block(0.0, y, long, h, gap, Color { A: 255, R: 12, G: 12, B: 14 });
            px(6.0)
        } else if base {
            block(0.0, y, long, h, gap, DARK);
            ((long - apps) / 2.0).round()
        } else {
            // (The apps' pill, and a short one at each side.)
            let (wide, short) = (apps + 2.0 * gap, px(14.0));
            let x = ((long - wide) / 2.0).round();
            for (x, w) in [(x - gap - short, short), (x, wide), (x + wide + gap, short)] {
                block(x, y, w, h, h / 2.0, DARK);
            }
            x + gap
        };
        for n in 0..3 {
            block(x + n as f32 * (dot + gap), y + (h - dot) / 2.0, dot, dot, r, if n == 1 { accent::now() } else { Color { A: 215, ..WHITE } });
        }
    }

    /// A small screen with the windows' switcher on it, as `style` has it.
    pub(super) fn switcher(&mut self, style: AltTab, at: Shape) {
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = blocks(&mut self.fills, at);
        let window = Color { A: 120, ..WHITE };
        // The panel, in the middle: how big it is, and what is on it.
        let mut panel = |w: f32, h: f32, r: f32, tint: Color| {
            let corner = (((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round());
            block(corner.0, corner.1, w, h, r, tint);
            corner
        };
        match style {
            // Its own grey, and a line around the one chosen.
            AltTab::Windows => {
                let (x, y) = panel(px(108.0), px(48.0), px(5.0), Color { A: 255, R: 58, G: 60, B: 66 });
                block(x + px(38.0), y + px(6.0), px(32.0), px(36.0), px(4.0), Color { A: 230, ..WHITE });
                block(x + px(40.0), y + px(8.0), px(28.0), px(32.0), px(3.0), Color { A: 255, R: 58, G: 60, B: 66 });
                for n in 0..3 {
                    block(x + px(8.0 + 34.0 * n as f32), y + px(16.0), px(24.0), px(22.0), px(1.0), window);
                    block(x + px(8.0 + 34.0 * n as f32), y + px(10.0), px(12.0), px(3.0), 0.0, window);
                }
            }
            AltTab::Pictures => {
                let (x, y) = panel(px(108.0), px(48.0), px(9.0), DARK);
                block(x + px(37.0), y + px(5.0), px(34.0), px(38.0), px(6.0), Color { A: 110, ..accent::now() });
                for n in 0..3 {
                    block(x + px(8.0 + 33.0 * n as f32), y + px(17.0), px(26.0), px(22.0), px(3.0), window);
                    block(x + px(8.0 + 33.0 * n as f32), y + px(9.0), px(4.0), px(4.0), px(1.5), Color { A: 215, ..WHITE });
                    block(x + px(14.0 + 33.0 * n as f32), y + px(9.5), px(14.0), px(3.0), px(1.5), window);
                }
            }
            // No panel: one in front of the others, its name under it, and the dots.
            AltTab::Carousel => {
                let mid = (at.w / 2.0).round();
                let foot = ((at.h - px(62.0)) / 2.0).round();
                for (out, w, h, light) in [(39.0, 24.0, 26.0, 90), (24.0, 32.0, 32.0, 140), (0.0, 48.0, 40.0, 226)] {
                    for side in if out == 0.0 { &[1.0][..] } else { &[-1.0, 1.0] } {
                        block(mid + side * px(out) - (px(w) / 2.0).round(), foot + ((px(40.0) - px(h)) / 2.0).round(), px(w), px(h), px(4.0), Color { A: 255, R: light, G: light + 4, B: light + 16 });
                    }
                }
                block(mid - px(17.0), foot + px(45.0), px(34.0), px(9.0), px(4.5), DARK);
                block(mid - px(13.0), foot + px(47.5), px(4.0), px(4.0), px(1.5), Color { A: 215, ..WHITE });
                block(mid - px(6.0), foot + px(48.0), px(18.0), px(3.0), px(1.5), window);
                for (x, w, tint) in [(-11.0, 3.0, window), (-5.0, 10.0, accent::now()), (8.0, 3.0, window)] {
                    block(mid + px(x), foot + px(58.0), px(w), px(3.0), px(1.5), tint);
                }
            }
            AltTab::Icons => {
                let (x, y) = panel(px(100.0), px(38.0), px(9.0), DARK);
                block(x + px(27.0), y + px(4.0), px(22.0), px(22.0), px(6.0), Color { A: 110, ..accent::now() });
                for n in 0..4 {
                    block(x + px(8.0 + 23.0 * n as f32), y + px(8.0), px(14.0), px(14.0), px(4.0), Color { A: 215, ..WHITE });
                }
                block(x + px(34.0), y + px(29.0), px(32.0), px(3.0), px(1.5), window);
            }
            AltTab::List => {
                let (x, y) = panel(px(108.0), px(56.0), px(9.0), DARK);
                block(x + px(4.0), y + px(15.0), px(46.0), px(12.0), px(4.0), Color { A: 110, ..accent::now() });
                for n in 0..4 {
                    block(x + px(8.0), y + px(7.0 + 12.0 * n as f32), px(5.0), px(5.0), px(1.5), Color { A: 215, ..WHITE });
                    block(x + px(17.0), y + px(8.0 + 12.0 * n as f32), px([28.0, 22.0, 26.0, 18.0][n]), px(3.0), px(1.5), window);
                }
                block(x + px(56.0), y + px(10.0), px(46.0), px(34.0), px(3.0), window);
            }
        }
    }

    /// A small screen with the Start menu open on it, out of where `style` has it come from.
    pub(super) fn starter(&mut self, style: StartMenu, at: Shape) {
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = blocks(&mut self.fills, at);
        let (light, line) = (Color { A: 215, ..WHITE }, Color { A: 120, ..WHITE });
        // The menu: its field and the apps, `mid` its middle.
        let mut menu = |mid: f32, foot: f32, r: f32, tint: Color| {
            let (w, h) = (px(58.0), px(48.0));
            let (x, y) = ((mid - w / 2.0).round(), foot - h);
            block(x, y, w, h, r, tint);
            block(x + px(6.0), y + px(6.0), w - px(12.0), px(6.0), px(3.0), Color { A: 50, ..WHITE });
            for n in 0..8 {
                block(x + px(8.0 + 12.0 * (n % 4) as f32), y + px(18.0 + 13.0 * (n / 4) as f32), px(7.0), px(7.0), px(2.0), light);
            }
        };
        if style == StartMenu::Windows {
            menu(at.w / 2.0, at.h - px(16.0), px(5.0), Color { A: 255, R: 72, G: 75, B: 84 });
            block(0.0, at.h - px(13.0), at.w, px(13.0), px(3.0), Color { A: 255, R: 72, G: 75, B: 84 });
            for n in 0..5 {
                block((at.w / 2.0).round() + px(-19.0 + 8.0 * n as f32), at.h - px(9.0), px(5.0), px(5.0), px(1.5), if n == 0 { accent::now() } else { light });
            }
            return;
        }
        // macOS': in the middle, over the Dock.
        if self.mac {
            let (w, h) = (px(66.0), px(46.0));
            let (x, y, dock) = (((at.w - w) / 2.0).round(), px(7.0), px(74.0));
            block(x, y, w, h, px(8.0), DARK);
            block(x + px(7.0), y + px(6.0), px(26.0), px(3.0), px(1.5), line);
            for n in 0..10 {
                block(x + px(8.0 + 11.0 * (n % 5) as f32), y + px(16.0 + 14.0 * (n / 5) as f32), px(7.0), px(7.0), px(2.2), light);
            }
            block(((at.w - dock) / 2.0).round(), at.h - px(15.0), dock, px(12.0), px(4.0), DARK);
            for n in 0..7 {
                block(((at.w - dock) / 2.0).round() + px(5.0 + 9.5 * n as f32), at.h - px(12.5), px(7.0), px(7.0), px(2.2), if n == 0 { accent::now() } else { light });
            }
            return;
        }
        // Ours: the pill that changes, and the apps with the menu's tile before them (or none).
        let tile = style == StartMenu::Tile;
        let (h, y, pill, apps) = (px(11.0), at.h - px(16.0), px(34.0), px(56.0));
        let x = ((at.w - pill - px(4.0) - apps) / 2.0).round();
        let from = if tile { x + pill + px(4.0) + px(9.0) } else { x + pill / 2.0 };
        menu(from, y - px(3.0), px(9.0), DARK);
        block(x, y, pill, h, h / 2.0, if tile { DARK } else { accent::now() });
        block(x + px(8.0), y + px(4.0), pill - px(16.0), px(3.0), px(1.5), if tile { line } else { light });
        block(x + pill + px(4.0), y, apps, h, h / 2.0, DARK);
        for n in 0..5 {
            block(x + pill + px(4.0) + px(7.0 + 9.0 * n as f32), y + px(3.0), px(5.0), px(5.0), px(if n == 0 && tile { 1.0 } else { 2.5 }), if n == 0 && tile { accent::now() } else { light });
        }
    }
}
