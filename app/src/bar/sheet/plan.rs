//! A part of the window laid out and not painted: a [`Plan`], which costs some measuring and no paint. Each thing that can be clicked carries
//! what a click on it does ([`Act`]).
use super::*;

/// What a click on something in a page does.
#[derive(Clone, PartialEq)]
pub(super) enum Act {
    /// The settings are these from now on.
    Become(Settings),
    /// A slider: it goes to the pointer.
    Slide(Dial),
    /// That colour is picked by hand from now on.
    Free(Hue),
    /// That app is the one chosen among the icons.
    Pick(String),
    /// That card unfolds, or folds if it is the one that is.
    Fold(widgets::Of),
    /// Something of the user's own icons, which aren't all in the settings (`own_icons`).
    Icons(own_icons::Ask),
    /// The list of the languages comes out.
    Languages,
    /// Something among the AI accounts, which aren't all in the settings; or the way to them.
    Ai(widgets::Ask),
    /// Who thinks for Lumbi, which isn't either.
    Mind(widgets::Mind),
    /// The updater's button: what it does is what it says (`crate::update`).
    Update,
    /// What the version that waits changes, in the browser.
    Notes,
    /// lumbak ends and starts again.
    Restart,
    /// The status panel opens where its theme is chosen.
    Themes,
    /// Working with administrators' windows, or no more: Windows is asked, not the settings (`crate::admin`).
    Admin,
    /// The configuration out to a file, in from one, or as it was before (`crate::carry`).
    Carry(carry::Ask),
    /// To that one of the search's results.
    Go(usize),
    /// Something of the welcome tour.
    Tour(welcome::Ask),
    /// Something of the film for who comes from the old lumbak.
    Scene(moved::Ask),
    /// Something of the window with what is new.
    Latest(latest::Ask),
}

/// A way of writing.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Pen {
    Title,
    Face,
    Dim,
    Glyph,
    /// A group's name.
    Small,
    /// `Face` and `Dim` for what has no say now: as wide, so that nothing shifts when it goes dim.
    Faint,
    FaintDim,
}

/// What a row or a tile is known by.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Emblem {
    Brand(lumbak_core::ai::Ai),
    /// Its little head.
    Lumbi,
    Glyph(&'static str),
}

/// A plate that shows a choice: where it is, how much of it is seen, and whether it is a knob (white, over
/// the words) or what lights the word or the switch (under them).
#[derive(Clone, Copy)]
pub(super) struct Moving {
    pub(super) at: Shape,
    pub(super) opacity: f32,
    pub(super) knob: bool,
}

/// A plate over the words that is of the colour chosen, whatever it is, or of the accent: none is painted when it is another.
#[derive(Clone, Copy)]
pub(super) struct Dot {
    pub(super) at: Shape,
    pub(super) tint: Tint,
    pub(super) opacity: f32,
}

pub(super) fn inside(at: &Shape, x: f32, y: f32) -> bool {
    (at.x..at.x + at.w).contains(&x) && (at.y..at.y + at.h).contains(&y)
}

/// A part of the window laid out, not painted: boxes, words, where a click lands, and what moves.
pub(super) struct Plan<'a> {
    /// In the order of `Pen`.
    pub(super) texts: &'a [Text; 7],
    pub(super) scale: f32,
    pub(super) fills: Vec<(Shape, Color)>,
    /// The small screens ([`desks`]).
    pub(super) desks: Vec<desks::Laid>,
    /// How, what, its top left corner and the room it has.
    pub(super) words: Vec<(Pen, String, f32, f32, f32)>,
    /// Flags, by their languages. (`Leaf` doesn't keep them: beside each goes its name.)
    pub(super) flags: Vec<(Shape, &'static str)>,
    /// Boxes over the plates, as the words are. (`Leaf` doesn't keep them: they change only when the words of
    /// their row do.)
    pub(super) over: Vec<(Shape, Color)>,
    /// The logos of the AI's providers, and the glyphs that can go dim as they do: where each is, how wide, and how much of
    /// it is seen.
    pub(super) logos: Vec<(Emblem, (f32, f32), f32, f32)>,
    pub(super) spots: Vec<(Shape, Act)>,
    /// What has no words of its own, and what it says when the pointer rests on it ([`hint`]).
    pub(super) tips: Vec<(Shape, String)>,
    pub(super) moving: Vec<Moving>,
    pub(super) dots: Vec<Dot>,
    /// On a light accent, the plates what is written on is dark ([`Plan::ink`]).
    pub(super) inked: Vec<Shape>,
    /// The sliders' numbers, which change without a paint: where, how much of it is seen, and what it says.
    pub(super) numbers: Vec<(f32, f32, f32, String)>,
    /// A row that says what passes outside the settings: where it is, and what is on it, from its own corner. It has
    /// a surface of its own, so that nothing else is painted when it changes.
    pub(super) news: Option<(Shape, Box<Plan<'a>>)>,
    /// The updater's card, which says what passes outside them too.
    pub(super) update: Option<updates::Laid>,
    /// The Performance page's numbers and lines, which change while one looks.
    pub(super) usage: Option<usage::Places>,
    /// Where the Icons page has the icons themselves; and the app chosen in it.
    pub(super) icons: Option<icons::Places>,
    pub(super) picked: Option<String>,
    /// What there is to be found in it, and the part of the page being laid out.
    pub(super) named: Vec<seek::Named>,
    pub(super) section: String,
    /// Its cards; and which colour is being picked.
    pub(super) cards: Vec<icons::Laid<'a>>,
    pub(super) free: Option<Hue>,
    /// In macOS' look what doesn't apply isn't there: one who has a Mac would look for no such thing.
    pub(super) mac: bool,
    /// How high a row is.
    pub(super) row: f32,
    /// The cards that unfold: the Widgets page's, and one in the Content page. And what is being done in them.
    pub(super) widgets: Vec<widgets::Laid<'a>>,
    pub(super) doing: Option<&'a Doing>,
}

impl<'a> Plan<'a> {
    pub(super) fn new(texts: &'a [Text; 7], scale: f32) -> Self {
        Plan { texts, scale, fills: Vec::new(), desks: Vec::new(), words: Vec::new(), flags: Vec::new(), over: Vec::new(), logos: Vec::new(), spots: Vec::new(), tips: Vec::new(), moving: Vec::new(), dots: Vec::new(), inked: Vec::new(), numbers: Vec::new(), news: None, update: None, usage: None, icons: None, picked: None, named: Vec::new(), section: String::new(), cards: Vec::new(), free: None, mac: false, row: (ROW * scale).round(), widgets: Vec::new(), doing: None }
    }
}

impl Plan<'_> {
    pub(super) fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    pub(super) fn fill(&mut self, at: Shape, tint: Color) {
        self.fills.push((at, tint));
    }

    pub(super) fn wide(&self, pen: Pen, what: &str) -> Result<f32> {
        // (With no scale it is only to hear what there is in it, `seek::known`: to measure it all is nearly all of the time it takes.)
        if self.scale == 0.0 { Ok(0.0) } else { Ok(self.texts[pen as usize].measure(what)?.0) }
    }

    /// A line of `what`, its middle at the height of `y`.
    pub(super) fn word(&mut self, pen: Pen, what: &str, x: f32, y: f32, room: f32) -> Result<()> {
        let h = if self.scale == 0.0 { return Ok(()) } else { self.texts[pen as usize].measure(what)?.1 };
        self.words.push((pen, what.to_string(), x, (y - h / 2.0).round(), room));
        Ok(())
    }

    pub(super) fn paint_fills(&self, dc: &Context) -> Result<()> {
        self.fills.iter().try_for_each(|(at, tint)| fill(dc, *at, *tint))
    }

    /// On a light accent white is lost: what is on a plate that is all lit is to be dark. (Before the plates are sent
    /// back to where they were: it is where they go that counts.)
    pub(super) fn ink(&mut self) {
        if accent::is_light() {
            let lit = self.moving.iter().filter(|m| !m.knob && m.opacity == 1.0).map(|m| m.at);
            self.inked.extend(lit.filter(|at| self.words.iter().any(|(_, _, x, y, _)| at.has(*x, *y))));
        }
    }

    /// The same of the boxes drawn from the `first` on, on the plate just laid.
    pub(super) fn ink_over(&mut self, first: usize) {
        if let Some(lit) = self.moving.last().filter(|m| accent::is_light() && m.opacity == 1.0) {
            self.over[first..].iter_mut().filter(|(box_, _)| lit.at.has(box_.x, box_.y)).for_each(|(_, tint)| *tint = accent::ink(accent::now(), accent::WORDS));
            self.inked.push(lit.at);
        }
    }

    pub(super) fn paint_words(&self, dc: &Context) -> Result<()> {
        self.words.iter().try_for_each(|(pen, what, x, y, room)| {
            let pen = &self.texts[*pen as usize];
            if self.inked.iter().any(|at| at.has(*x, *y)) {
                return pen.tinted(accent::ink(accent::now(), accent::WORDS)).draw(dc, what, *x, *y, *room);
            }
            pen.draw(dc, what, *x, *y, *room)
        })?;
        for (at, language) in &self.flags {
            // (A language without one, and Windows' own whichever it is, have a globe.)
            if !flag(dc, language, *at)? {
                let (globe, pen) = ("\u{E774}", &self.texts[Pen::Glyph as usize]);
                let (w, h) = pen.measure(globe)?;
                pen.draw(dc, globe, at.x + (at.w - w) / 2.0, at.y + (at.h - h) / 2.0, f32::MAX)?;
            }
        }
        self.logos.iter().try_for_each(|(what, at, wide, seen)| match what {
            Emblem::Brand(ai) => brand(dc, *ai, *at, *wide, *seen),
            Emblem::Lumbi => lumbak_compose::logo(dc, lumbak_compose::HEAD, *at, *wide, Color { A: (seen * 255.0) as u8, ..WHITE }),
            Emblem::Glyph(sign) => {
                let pen = self.texts[Pen::Glyph as usize].tinted(Color { A: (seen * 255.0) as u8, ..WHITE });
                let (w, h) = pen.measure(sign)?;
                pen.draw(dc, sign, at.0 + ((wide - w) / 2.0).round(), at.1 + ((wide - h) / 2.0).round(), f32::MAX)
            }
        })?;
        self.over.iter().try_for_each(|(at, tint)| fill(dc, *at, *tint))
    }
}
