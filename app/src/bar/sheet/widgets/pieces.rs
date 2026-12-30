//! What the cards are made of: tiles side by side, buttons, and lines to type in.
use super::*;

/// A thing among others side by side, to turn on or choose.
pub(super) struct Tile {
    pub(super) emblem: Emblem,
    pub(super) name: Cow<'static, str>,
    /// It is on: its plate is lit. And those that aren't are quiet, where it is what they are that counts.
    pub(super) lit: bool,
    pub(super) quiet: bool,
    pub(super) act: Act,
    /// At its end, a button of its own: whether the bar has it too, and what a click there does (none: it stays so).
    pub(super) bar: Option<(bool, Option<Act>)>,
}

/// The bar, as its page has it.
pub(super) const BAR: &str = "\u{E90E}";

/// What the box that adds a provider is known by, among the card's parts.
pub(in crate::bar::sheet) const BOX: &str = "box";

impl Plan<'_> {
    /// The line over a row.
    pub(in crate::bar::sheet) fn rule(&mut self, w: f32) {
        let pad = self.px(18.0);
        self.fill(Shape { x: pad, y: 0.0, w: w - 2.0 * pad, h: 1.0, r: 0.0 }, Color { A: 20, ..WHITE });
    }

    /// A button with a word, ending at `right`, and what it asks for: nothing, and it sleeps. Where it starts.
    pub(super) fn button(&mut self, what: &str, act: Option<Act>, right: f32, y: f32) -> Result<f32> {
        let at = self.segments(&[what], if act.is_some() { Pen::Face } else { Pen::Faint }, right, y)?[0];
        self.spots.extend(act.map(|act| (at, act)));
        Ok(at.x)
    }

    /// One with a glyph. (Asleep it isn't there: it would say nothing.)
    pub(in crate::bar::sheet) fn tool(&mut self, sign: &str, act: Option<Act>, right: f32, y: f32) -> Result<f32> {
        let side = self.px(30.0);
        let at = Shape { x: right - side, y: y - side / 2.0, w: side, h: side, r: self.px(10.0) };
        if let Some(act) = act {
            self.word(Pen::Glyph, sign, at.x + ((side - self.wide(Pen::Glyph, sign)?) / 2.0).round(), y, f32::MAX)?;
            self.spots.push((at, act));
        }
        Ok(at.x)
    }

    /// The names of the user's accounts, as many as fit in `room`, and how many more there are.
    pub(super) fn names(&self, chosen: &Settings, room: f32) -> Result<String> {
        let all = &chosen.ai_providers;
        if all.is_empty() { return Ok(crate::say("None yet.", "Aún no hay ninguna.").into()) }
        let mut said = String::new();
        for many in (1..=all.len()).rev() {
            let (names, more) = (all[..many].iter().map(|ai| chosen.ai_told(*ai)).collect::<Vec<_>>().join(", "), all.len() - many);
            said = if more == 0 { names } else { crate::say(format!("{names} and {more} more"), format!("{names} y {more} más")) };
            if self.wide(Pen::Dim, &said)? <= room { break }
        }
        Ok(said)
    }

    /// The head of what there is to choose from, and at its right what narrows it.
    pub(super) fn finder(&mut self, w: f32, head: &str, filter: &str, takes: bool, on: bool) -> Result<f32> {
        let (pad, mid) = (self.px(18.0), self.px(30.0));
        self.rule(w);
        let left = self.filter(filter, takes, on, w - pad, mid)?;
        self.word(if on { Pen::Face } else { Pen::Faint }, head, pad, mid, left - pad - self.px(14.0))?;
        Ok(self.px(56.0))
    }

    /// What narrows a list, ending at `right`: what is typed goes there, with no click. Where it starts.
    pub(super) fn filter(&mut self, filter: &str, takes: bool, on: bool, right: f32, mid: f32) -> Result<f32> {
        let (wide, h) = (self.px(210.0), self.px(30.0));
        let (face, dim) = if on { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) };
        let at = Shape { x: right - wide, y: mid - h / 2.0, w: wide, h, r: h / 2.0 };
        self.fill(at, RAISED);
        let (x, room) = (at.x + self.px(14.0), wide - self.px(28.0));
        if filter.is_empty() {
            self.word(dim, crate::say("Type to filter", "Escribe para filtrar"), x + self.px(5.0), mid, room)?;
        } else {
            self.word(face, filter, x, mid, room)?;
        }
        if on && takes {
            let end = if filter.is_empty() { 0.0 } else { self.wide(face, filter)?.min(room) };
            self.caret(x + end + 1.0, mid);
        }
        Ok(at.x)
    }

    /// Where the next letter goes.
    pub(super) fn caret(&mut self, x: f32, y: f32) {
        let high = self.px(16.0);
        self.over.push((Shape { x: x.round(), y: (y - high / 2.0).round(), w: self.px(1.5).max(1.0), h: high, r: 0.0 }, Color { A: 200, ..WHITE }));
    }

    /// The place of the one `n` of the things there are to add in a row of them, `w` across.
    pub(in crate::bar::sheet) fn beside(&self, n: usize, w: f32) -> Shape {
        let (pad, gap) = (self.px(18.0), self.px(GAP));
        let wide = ((w - 2.0 * pad - gap * (ACROSS - 1) as f32) / ACROSS as f32).floor();
        Shape { x: pad + n as f32 * (wide + gap), y: 0.0, w: wide, h: self.px(TILE), r: self.px(10.0) }
    }

    /// Some things side by side: the providers there are to add, the values a pill can tell.
    pub(super) fn tiles(&mut self, row: impl Iterator<Item = Tile>, w: f32, on: bool) -> Result<f32> {
        let (pad, gap, high, side) = (self.px(18.0), self.px(GAP), self.px(TILE), self.px(BRAND.1));
        let wide = ((w - 2.0 * pad - gap * (ACROSS - 1) as f32) / ACROSS as f32).floor();
        for (n, Tile { emblem, name, lit, quiet, act, bar }) in row.enumerate() {
            let at = Shape { x: pad + n as f32 * (wide + gap), y: 0.0, w: wide, h: high, r: self.px(10.0) };
            self.fill(at, if lit { Color { A: 40, ..WHITE } } else { RAISED });
            let (pen, seen) = match (on, quiet) {
                (true, false) => (Pen::Face, 1.0),
                (true, true) => (Pen::Dim, 0.6),
                (false, false) => (Pen::Faint, ASLEEP),
                (false, true) => (Pen::FaintDim, ASLEEP),
            };
            self.name(&name, "", 0.0, high);
            let x = at.x + self.px(12.0);
            self.logos.push((emblem, (x, ((high - side) / 2.0).round()), side, seen));
            let start = x + side + self.px(10.0);
            let mut end = at.x + wide - self.px(8.0);
            if let Some((is, turns)) = bar {
                let (h, sign) = (self.px(30.0), self.px(16.0));
                let button = Shape { x: at.x + wide - self.px(5.0) - h, y: ((high - h) / 2.0).round(), w: h, h, r: self.px(8.0) };
                if is {
                    self.fill(button, Color { A: 36, ..WHITE });
                }
                self.logos.push((Emblem::Glyph(BAR), (button.x + ((h - sign) / 2.0).round(), ((high - sign) / 2.0).round()), sign, if !on { ASLEEP } else if is { 1.0 } else { 0.35 }));
                if on {
                    self.tips.push((button, match (is, turns.is_some()) {
                        (true, true) => crate::say("Take off the bar", "Quitar de la barra"),
                        (true, false) => crate::say("The only one on the bar", "El único que hay en la barra"),
                        (false, _) => crate::say("Show on the bar", "Mostrar en la barra"),
                    }.into()));
                }
                // (Before its tile's own, which is under it.)
                self.spots.extend(turns.filter(|_| on).map(|act| (button, act)));
                end = button.x;
            }
            // (One that is cut says the rest over it.)
            if on && self.wide(pen, &name)? > end - start { self.tips.push((at, name.to_string())); }
            self.word(pen, &name, start, high / 2.0, end - start)?;
            if on {
                self.spots.push((at, act));
            }
        }
        Ok(high + gap)
    }

    /// Where a key is pasted, seen as dots. (`takes`: it is one of two lines, and whether what is typed goes there.) Where it ends.
    pub(super) fn paste(&mut self, x: f32, y: f32, inner: f32, key: &str, takes: Option<bool>) -> Result<f32> {
        let at = Shape { x, y, w: inner, h: self.px(PASTED), r: self.px(10.0) };
        self.entry(at, &"•".repeat(key.chars().count().min(DOTS)), "Ctrl + V", takes.unwrap_or(true))?;
        if takes.is_some() { self.spots.push((at, Act::Ai(Ask::Line(false)))); }
        Ok(y + at.h + self.px(12.0))
    }

    /// A line that is typed in, with a hint while there is nothing, and the caret if it `takes` what is typed.
    pub(super) fn entry(&mut self, at: Shape, text: &str, hint: &str, takes: bool) -> Result<()> {
        self.fill(at, Color { A: 90, R: 0, G: 0, B: 0 });
        let (mid, start, room) = (at.y + at.h / 2.0, at.x + self.px(12.0), at.w - self.px(24.0));
        if text.is_empty() {
            self.word(Pen::Dim, hint, start + self.px(5.0), mid, room - self.px(5.0))?;
        } else {
            self.word(Pen::Face, text, start, mid, room)?;
        }
        if takes {
            let end = if text.is_empty() { 0.0 } else { self.wide(Pen::Face, text)?.min(room) };
            self.caret(start + end + 1.0, mid);
        }
        Ok(())
    }

    /// Its cards, for whoever looks for something in them: each's head and parts, by the parts' names.
    pub(in crate::bar::sheet) fn in_cards(&mut self) -> impl Iterator<Item = (Of, Option<String>, Vec<seek::Named>)> {
        self.widgets.iter_mut().flat_map(|card| {
            let (of, head) = (card.of, std::mem::take(&mut card.head.named));
            std::iter::once((of, None, head)).chain(card.rows.iter_mut().flatten().map(move |part| (of, Some(part.key.clone()), std::mem::take(&mut part.plan.named))))
        })
    }

    /// What the page holds, from `y` down. Where it ends.
    pub(in crate::bar::sheet) fn widgets(&mut self, x: f32, mut y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        for (n, widget) in Widget::OFFERED.into_iter().enumerate() {
            if n > 0 {
                y += self.px(14.0);
            }
            y = self.card(Of::Widget(widget), x, y, w, chosen)?;
        }
        Ok(y)
    }

    /// Lumbi's page: whether it is on, how it is called, and who thinks for it.
    pub(in crate::bar::sheet) fn lumbi(&mut self, x: f32, mut y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        for of in [Of::Widget(Widget::Lumbi), Of::Voice, Of::Mind] {
            y = self.card(of, x, y, w, chosen)? + self.px(14.0);
        }
        Ok(y - self.px(14.0))
    }

    /// A card. Where it ends.
    pub(in crate::bar::sheet) fn card(&mut self, of: Of, x: f32, y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        let title = self.px(TITLE);
        let mut head = Plan { doing: self.doing, ..Plan::new(self.texts, self.scale) };
        head.title(of, w, chosen)?;
        let (mut h, mut rows) = (title, None);
        if of.open() || self.doing.is_some_and(|doing| doing.unfolded == Some(of)) {
            let parts = self.options(of, w, chosen)?;
            h += parts.last().map_or(0.0, |part| part.y + part.h);
            rows = Some(parts);
        }
        // What is clicked goes by its place in the page.
        let under = rows.iter_mut().flatten().map(|part| (&mut part.plan, y + title + part.y));
        for (plan, top) in std::iter::once((&mut head, y)).chain(under) {
            let spots = plan.spots.drain(..);
            self.spots.extend(spots.map(|(at, act)| (Shape { x: at.x + x, y: at.y + top, ..at }, act)));
            self.tips.extend(plan.tips.drain(..).map(|(at, says)| (Shape { x: at.x + x, y: at.y + top, ..at }, says)));
        }
        self.widgets.push(Laid { of, at: Shape { x, y, w, h, r: self.px(16.0) }, head, rows });
        Ok(y + h)
    }

    /// The head of a card, from the card's corner.
    pub(super) fn title(&mut self, of: Of, w: f32, chosen: &Settings) -> Result<()> {
        let (sign, mut name, mut about) = head(of);
        // (With none yet, the first card says it and the second is where one starts.)
        match of {
            Of::Connected if chosen.ai_providers.is_empty() => about = crate::say("None yet: choose the first one below.", "Aún no hay ninguna: elige la primera más abajo."),
            Of::Connect if chosen.ai_providers.is_empty() => name = connect(),
            _ => {}
        }
        if let Of::Widget(widget) = of && chosen.has(widget) && let Some(lacks) = lacks(widget, chosen, out) { about = lacks; }
        let (pad, side, high) = (self.px(18.0), self.px(SQUARE), self.px(TITLE));
        let mid = high / 2.0;
        self.fill(Shape { x: pad, y: mid - side / 2.0, w: side, h: side, r: self.px(10.0) }, Color { A: 28, ..WHITE });
        if of == Of::Widget(Widget::Lumbi) {
            let wide = self.px(20.0);
            self.logos.push((Emblem::Lumbi, (pad + ((side - wide) / 2.0).round(), (mid - wide / 2.0).round()), wide, 1.0));
        } else {
            self.word(Pen::Glyph, sign, pad + ((side - self.wide(Pen::Glyph, sign)?) / 2.0).round(), mid, f32::MAX)?;
        }
        let mut left = w - pad - if of.fixed() { 0.0 } else { self.px(ARROW + 12.0) };
        if let Of::Widget(widget) = of {
            let mut to = chosen.clone();
            to.turn(widget);
            left = self.switch(chosen.has(widget), Some(Act::Become(to)), left, mid, true)?;
        }
        if of == Of::Connect {
            let (typed, takes) = self.doing.map_or(("", true), |doing| (doing.filter.text(), doing.adding.or(doing.naming).is_none()));
            left = self.filter(typed, takes, true, left, mid)?;
        }
        // (After the switch, which is over it: the first that holds the pointer takes the click.)
        if !of.fixed() { self.spots.push((Shape { x: 0.0, y: 0.0, w, h: high, r: self.px(16.0) }, Act::Fold(of))); }
        let start = pad + side + self.px(14.0);
        let room = left - self.px(14.0) - start;
        self.name(name, about, 0.0, high);
        self.word(Pen::Face, name, start, mid - self.px(9.0), room)?;
        self.word(Pen::Dim, about, start, mid + self.px(10.0), room)
    }

    pub(super) fn ai_rows(&mut self, w: f32, chosen: &Settings) -> Result<f32> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Ai));
        let looks = looks([ValueLook::Numbers, ValueLook::Rings], chosen.ai_look, |to| with(chosen, |s| s.ai_look = to));
        let which = words(chosen, |s| &mut s.ai_shows, &[(say("Used", "Usado"), AiShows::Used), (say("Left", "Lo que queda"), AiShows::Left)]);
        let shows = (say("Shows", "Muestra"), say("How much of each limit is used, or is left.", "Cuánto se ha usado de cada límite, o cuánto queda."), Control::Words(&which), on);
        let pace = switch(chosen, |s| &mut s.ai_pace, say("Pace mark", "Marca de ritmo"),
            say("Marks how much you should have used by now. Amber: you will run out.", "Marca cuánto deberías llevar gastado. En ámbar, no te llegará."), on);
        self.lines(0.0, 0.0, w, &[shown_as(&looks, say("The number, or a ring that fills up.", "El número, o un anillo que se llena."), on), shows, pace], true)
    }
}
