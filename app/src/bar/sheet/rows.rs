//! The rows of a page, and what each has at its right to choose with.
use super::*;

/// What a row has at its right.
pub(super) enum Control<'a> {
    /// Words to choose one of: each with what a click on it makes and whether it is the one chosen.
    Words(&'a [(&'a str, Settings, bool)]),
    /// With no settings to become, it isn't built yet.
    Switch(bool, Option<Settings>),
    /// The marks of the Start menu's tile, one to choose.
    /// Marks of the Start button; the first is that look's own, if it is one of Windows'.
    Marks(&'a [((StartIcon, Option<settings::Look>), Act, bool)]),
    /// Colours, one to choose.
    Swatches(&'a [(Swatch, Act, bool)]),
    /// The signs of a folder, one to choose, and none of them.
    Signs(&'a [(Option<char>, Act, bool)]),
    /// A slider, and the value it is at.
    Slider(Dial, u8),
    /// A switch of something that isn't in the settings: what a click asks for.
    Turn(bool, own_icons::Ask),
    /// The switch of `Act::Admin`.
    Admin(bool),
    /// A button. (Nothing to do: there is nothing for it to do now.)
    Button(&'a str, Option<Act>),
    /// Buttons side by side, each with what it asks for (nothing: not now).
    Icons(&'a [(&'a str, Option<own_icons::Ask>)]),
    /// The language chosen, on a button that brings all of them.
    Language(Language),
    /// Only something to read.
    Said(&'a str),
}

/// A row: its name, what it is about, its control, and whether it has a say as the rest is.
pub(super) type Row<'a> = (&'a str, &'a str, Control<'a>, bool);

impl Plan<'_> {
    /// Things to choose one of, side by side in one raised pill that ends at `right`, as `segments` has words: each
    /// `wide` across and drawn by `draw`. Where it starts.
    pub(super) fn choices<T: Copy>(&mut self, wide: f32, all: &[(T, Act, bool)], (right, y): (f32, f32), draw: fn(&mut Self, T, Shape) -> Result<()>, awake: bool) -> Result<f32> {
        let (w, h, seen) = (self.px(wide), self.px(30.0), if awake { 1.0 } else { ASLEEP });
        let left = right - w * all.len() as f32;
        self.fill(Shape { x: left, y: y - h / 2.0, w: right - left, h, r: h / 2.0 }, RAISED);
        let place = |n: usize| Shape { x: left + w * n as f32, y: y - h / 2.0, w, h, r: h / 2.0 };
        let (first, dots) = (self.over.len(), self.dots.len());
        for (n, (what, to, _)) in all.iter().enumerate() {
            draw(self, *what, place(n))?;
            if awake {
                self.spots.push((place(n), to.clone()));
            }
        }
        self.over[first..].iter_mut().for_each(|(_, tint)| tint.A = (tint.A as f32 * seen) as u8);
        self.dots[dots..].iter_mut().for_each(|dot| dot.opacity *= seen);
        // (None of them, for a value that only the file can have: the plate is there, out of sight.)
        let lit = all.iter().position(|a| a.2);
        self.moving.push(Moving { at: place(lit.unwrap_or(0)), opacity: if lit.is_some() { seen } else { 0.0 }, knob: false });
        Ok(left)
    }

    /// A mark of the Start menu's tile in the middle of its place.
    pub(super) fn mark(&mut self, (icon, flat): (StartIcon, Option<settings::Look>), at: Shape) -> Result<()> {
        let side = self.px(GLYPH);
        if icon == StartIcon::Own {
            let sign = "\u{E8B9}"; // a picture
            let w = self.wide(Pen::Glyph, sign)?;
            return self.word(Pen::Glyph, sign, at.x + ((at.w - w) / 2.0).round(), at.y + at.h / 2.0, f32::MAX);
        }
        // (Windows 7's and Vista's own is a ball with the panes in it.)
        let ball = matches!((icon, flat), (StartIcon::Tiles, Some(settings::Look::Windows7 | settings::Look::WindowsVista)));
        if ball {
            let r = (side * 0.62).round();
            self.over.push((Shape { x: at.x + (at.w / 2.0).round() - r, y: at.y + (at.h / 2.0).round() - r, w: 2.0 * r, h: 2.0 * r, r }, Color { A: 255, R: 0x1C, G: 0x6E, B: 0xA4 }));
        }
        let side = if ball { (side * 0.6).round() } else { side };
        let icon = if icon == StartIcon::Tiles && flat.is_some() { StartIcon::Windows } else { icon };
        self.over.extend(start::mark(icon, at.x + ((at.w - side) / 2.0).round(), at.y + ((at.h - side) / 2.0).round(), side, self.scale));
        Ok(())
    }

    /// A switch ending at `right`, its middle at `y`. With nothing for a click to do, it isn't built yet.
    pub(super) fn switch(&mut self, on: bool, to: Option<Act>, right: f32, y: f32, awake: bool) -> Result<f32> {
        let (w, h, seen) = (self.px(44.0), self.px(24.0), if awake { 1.0 } else { ASLEEP });
        let at = Shape { x: right - w, y: y - h / 2.0, w, h, r: h / 2.0 };
        self.fill(at, Color { A: if on && to.is_none() { 70 } else { 36 }, ..WHITE });
        let Some(to) = to else {
            self.fill(knob(at, on, self.scale), Color { A: 120, ..WHITE });
            return self.soon(at.x - self.px(10.0), y);
        };
        self.moving.push(Moving { at, opacity: if on { seen } else { 0.0 }, knob: false });
        self.moving.push(Moving { at: knob(at, on, self.scale), opacity: seen, knob: true });
        if awake {
            self.spots.push((at, to));
        }
        Ok(at.x)
    }

    /// "Soon", ending at `right` with its middle at `y`. Where it starts.
    pub(super) fn soon(&mut self, right: f32, y: f32) -> Result<f32> {
        let what = crate::say("Soon", "Pronto");
        let (w, h) = (self.wide(Pen::Dim, what)? + self.px(16.0), self.px(22.0));
        self.fill(Shape { x: right - w, y: y - h / 2.0, w, h, r: h / 2.0 }, RAISED);
        self.word(Pen::Dim, what, right - w + self.px(8.0), y, f32::MAX)?;
        Ok(right - w)
    }

    /// Words side by side in one raised pill that ends at `right`, its middle at `y`: where each is.
    pub(super) fn segments(&mut self, words: &[&str], pen: Pen, right: f32, y: f32) -> Result<Vec<Shape>> {
        let (h, pad) = (self.px(30.0), self.px(14.0));
        let wides = words.iter().map(|word| Ok(self.wide(pen, word)? + 2.0 * pad)).collect::<Result<Vec<f32>>>()?;
        let mut x = right - wides.iter().sum::<f32>();
        self.fill(Shape { x, y: y - h / 2.0, w: right - x, h, r: h / 2.0 }, RAISED);
        let mut places = Vec::new();
        for (word, w) in words.iter().zip(wides) {
            self.word(pen, word, x + pad, y, f32::MAX)?;
            places.push(Shape { x, y: y - h / 2.0, w, h, r: h / 2.0 });
            x += w;
        }
        Ok(places)
    }

    /// A control ending at `right`, its middle at `y`, and whether it has a say. Where it starts.
    pub(super) fn control(&mut self, control: &Control, right: f32, y: f32, awake: bool) -> Result<f32> {
        // One with no say shows how it is, dimly, and takes no click.
        let (pen, seen) = if awake { (Pen::Face, 1.0) } else { (Pen::Faint, ASLEEP) };
        let first = |places: &[Shape]| places.first().map_or(right, |at| at.x);
        match control {
            Control::Words(words) => {
                let places = self.segments(&words.iter().map(|w| w.0).collect::<Vec<_>>(), pen, right, y)?;
                for ((_, to, lit), at) in words.iter().zip(&places) {
                    if *lit {
                        self.moving.push(Moving { at: *at, opacity: seen, knob: false });
                    }
                    if awake {
                        self.spots.push((*at, Act::Become(to.clone())));
                    }
                }
                Ok(first(&places))
            }
            Control::Switch(on, to) => self.switch(*on, to.clone().map(Act::Become), right, y, awake),
            Control::Turn(on, ask) => self.switch(*on, Some(Act::Icons(ask.clone())), right, y, awake),
            Control::Admin(on) => self.switch(*on, Some(Act::Admin), right, y, awake),
            Control::Marks(marks) => {
                let boxes = self.over.len();
                let left = self.choices(38.0, marks, (right, y), Self::mark, awake)?;
                if awake {
                    let (w, h) = (self.px(38.0), self.px(30.0));
                    self.tips.extend(marks.iter().enumerate().map(|(n, ((icon, flat), ..))| (Shape { x: left + w * n as f32, y: y - h / 2.0, w, h, r: 0.0 }, start::called(*icon, flat.is_some()).to_string())));
                }
                self.ink_over(boxes);
                Ok(left)
            }
            Control::Swatches(swatches) => self.choices(30.0, swatches, (right, y), Self::swatch, awake),
            Control::Signs(signs) => {
                let boxes = self.over.len();
                let left = self.choices(26.0, signs, (right, y), Self::sign, awake)?;
                self.ink_over(boxes);
                Ok(left)
            }
            Control::Slider(dial, value) => {
                let (least, most, _) = dial.range();
                let part = (value - least) as f32 / (most - least) as f32;
                let (w, high, side) = (self.px(190.0), self.px(4.0), self.px(KNOB));
                let track = Shape { x: right - w, y: (y - high / 2.0).round(), w, h: high, r: high / 2.0 };
                self.fill(track, Color { A: 46, ..WHITE });
                let x = (track.x + (w - side) * part).round();
                self.moving.push(Moving { at: Shape { w: x - track.x + side / 2.0, ..track }, opacity: seen, knob: false });
                self.moving.push(Moving { at: Shape { x, y: y - side / 2.0, w: side, h: side, r: side / 2.0 }, opacity: seen, knob: true });
                if awake {
                    self.spots.push((Shape { x: track.x, y: y - self.px(15.0), w, h: self.px(30.0), r: 0.0 }, Act::Slide(*dial)));
                }
                // The number has the room of its widest.
                let (_, th) = self.texts[Pen::Face as usize].measure("0")?;
                let left = track.x - self.px(12.0) - self.wide(Pen::Face, &dial.said(most))?;
                self.numbers.push((left, (y - th / 2.0).round(), seen, dial.said(*value)));
                Ok(left)
            }
            Control::Button(what, to) => {
                let at = self.segments(&[what], if to.is_some() { Pen::Face } else { Pen::Faint }, right, y)?;
                if let (Some(at), Some(to)) = (at.first(), to) {
                    self.spots.push((*at, to.clone()));
                }
                Ok(first(&at))
            }
            Control::Icons(buttons) => {
                let mut left = right;
                for (what, ask) in buttons.iter().rev() {
                    let at = self.segments(&[what], if ask.is_some() { Pen::Face } else { Pen::Faint }, left, y)?[0];
                    if let Some(ask) = ask {
                        self.spots.push((at, Act::Icons(ask.clone())));
                    }
                    left = at.x - self.px(8.0);
                }
                Ok(left + self.px(8.0))
            }
            Control::Language(language) => self.language(*language, right, y),
            Control::Said(what) => {
                let w = self.wide(Pen::Dim, what)?;
                self.word(Pen::Dim, what, right - w, y, f32::MAX)?;
                Ok(right - w)
            }
        }
    }

    /// Rows on one raised card from `y` down, each with its name, what it is about and its control.
    /// Where the card ends.
    pub(super) fn rows(&mut self, x: f32, y: f32, w: f32, rows: &[Row]) -> Result<f32> {
        let there = rows.iter().filter(|row| row.3 || !self.mac).count();
        if there == 0 {
            return Ok(y);
        }
        self.fill(Shape { x, y, w, h: self.row * there as f32, r: self.px(if self.mac { 12.0 } else { 16.0 }) }, RAISED);
        self.lines(x, y, w, rows, false)
    }

    /// The rows by themselves, on a card there is already. `under`: something of it is over the first. Where they end.
    pub(super) fn lines(&mut self, x: f32, y: f32, w: f32, rows: &[Row], under: bool) -> Result<f32> {
        let (row, pad) = (self.row, self.px(18.0));
        let mac = self.mac;
        let there = || rows.iter().filter(|row| row.3 || !mac);
        for (n, (name, about, control, awake)) in there().enumerate() {
            let top = y + row * n as f32;
            self.name(name, about, top, top + row);
            if n > 0 || under {
                self.fill(Shape { x: x + pad, y: top, w: w - 2.0 * pad, h: 1.0, r: 0.0 }, Color { A: 20, ..WHITE });
            }
            let left = self.control(control, x + w - pad, top + row / 2.0, *awake)?;
            let room = left - self.px(14.0) - x - pad;
            let pens = if *awake { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) };
            // (With nothing more to say of it, the name has the middle.)
            self.word(pens.0, name, x + pad, top + row / 2.0 - if about.is_empty() { 0.0 } else { self.px(9.0) }, room)?;
            if !about.is_empty() {
                self.word(pens.1, about, x + pad, top + row / 2.0 + self.px(10.0), room)?;
            }
        }
        Ok(y + row * there().count() as f32)
    }
}

/// Where a switch's knob is in its track.
pub(in crate::bar) fn knob(track: Shape, on: bool, scale: f32) -> Shape {
    let (side, pad) = ((16.0 * scale).round(), (4.0 * scale).round());
    Shape { x: if on { track.x + track.w - side - pad } else { track.x + pad }, y: track.y + (track.h - side) / 2.0, w: side, h: side, r: side / 2.0 }
}
