//! What is asked for on the cards that unfold (the widgets', the AI accounts', Lumbi's), and what is typed in them.
use super::*;

/// Whose line is typed in, by the account's id, and whether it is its name (`Doing::adding`).
pub(super) type Line = Option<(String, bool)>;
/// What was copied, read off the loop, and the line it was asked for.
static PASTED: Mutex<Option<(Line, String)>> = Mutex::new(None);

impl Sheet {
    /// The Widgets page, with that one's card unfolded and in sight; or Lumbi's own.
    pub fn widget(&mut self, painter: &Painter, chosen: &Settings, widget: Widget) -> Result<()> {
        if widget == Widget::Lumbi { return self.turn(painter, chosen, Self::LUMBI) }
        self.unfold(painter, chosen, Of::Widget(widget))
    }

    /// And the clock's page, with that of the status pill's panel.
    pub fn quick(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.unfold(painter, chosen, Of::Quick)
    }

    pub(super) fn unfold(&mut self, painter: &Painter, chosen: &Settings, of: Of) -> Result<()> {
        self.doing.unfold(Some(of));
        if of == Of::Widget(Widget::Ai) {
            crate::feeds::ai::look(chosen.ai_providers.clone(), || crate::post(crate::WM_AI)); // who is signed in may be others
        }
        let tab = if of == Of::Quick { Self::CLOCK } else { Self::WIDGETS };
        if self.tab == tab { self.tell(painter, chosen)? } else { self.turn(painter, chosen, tab)? }
        // (With the air over the page's first: in sight, a card isn't cut by the page's name.)
        let (air, card) = (self.body.px(4.0), self.body.page.leaf.widgets.iter().find(|card| card.of == of));
        let place = card.map(|card| card.ground.to()).map(|at| (at.y - air, at.y + at.h));
        place.map_or(Ok(()), |place| self.bring_in_sight(place))
    }

    /// A click on the head of that card, or Enter: it unfolds, and the one that was folds; or it folds.
    pub(super) fn fold(&mut self, painter: &Painter, chosen: &Settings, of: Of) -> Result<()> {
        let pointed = self.pointer.is_some_and(|(x, y)| self.body.at(x, y) == self.hot);
        match widgets::after(self.doing.unfolded, of) {
            Some(of) => self.unfold(painter, chosen, of)?,
            None => {
                self.doing.unfold(None);
                self.tell(painter, chosen)?;
            }
        }
        // The light stays on that head for the keys, and under the pointer for the pointer.
        if pointed {
            return self.point(self.pointer);
        }
        self.hot = self.body.page.leaf.spots.iter().position(|(_, act)| *act == Act::Fold(of)).map(Place::Page);
        self.light()
    }

    /// Among the AI accounts, the box to add that one opens, in sight; or the one open shuts.
    pub fn offer(&mut self, painter: &Painter, chosen: &Settings, ai: Option<Ai>) -> Result<()> {
        self.doing.offer(ai);
        if let Some(ai) = ai {
            // (Of one that is signed in to from here it is its program's own that is looked for: there is nobody in another yet.)
            crate::feeds::ai::look(vec![if ai.signs_in() { ai.first() } else { ai }], || crate::post(crate::WM_AI));
        }
        self.shows_box(painter, chosen)
    }

    /// The box that is open shows, in sight.
    pub(super) fn shows_box(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.tell(painter, chosen)?;
        let place = self.body.page.leaf.widgets.iter().find_map(|card| card.place(widgets::BOX));
        place.map_or(Ok(()), |place| self.bring_in_sight(place))
    }

    /// The page shown is one where something is typed.
    pub(super) fn typing(&self) -> bool { matches!(self.tab, Self::ACCOUNTS | Self::LUMBI) }

    /// That is typed, as the keyboard would.
    pub fn write(&mut self, painter: &Painter, chosen: &Settings, text: &str) -> Result<()> {
        text.encode_utf16().try_for_each(|unit| self.typed(painter, chosen, unit))
    }

    /// A letter, or what Windows makes of a key with Ctrl: it goes to the line there is in the page, if there is one.
    pub(super) fn typed(&mut self, painter: &Painter, chosen: &Settings, unit: u16) -> Result<()> {
        const PASTE: u16 = 0x16;
        let adding = self.doing.adding();
        let line = self.doing.line(chosen);
        let changed = line.is_some_and(|line| match unit {
            // (What the user has copied isn't read in a trial. And whoever has it may take its time to say it.)
            PASTE if !TRIAL.load(Relaxed) => {
                lumbak_core::aside::spawn(move || {
                    *PASTED.lock().unwrap_or_else(PoisonError::into_inner) = clipboard::text(lumbak_core::ai::KEY).map(|text| (adding, text));
                    crate::post(crate::WM_PASTED);
                });
                false
            }
            _ => line.typed(unit),
        });
        if changed { self.tell(painter, chosen) } else { Ok(()) }
    }

    /// What was copied came: into the line it was asked for, if that is still there. (A key must not end where letters are
    /// seen.)
    pub fn pasted(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        let came = PASTED.lock().unwrap_or_else(PoisonError::into_inner).take();
        // (It may be a key, or a code: it is cleared once it is in its line.)
        let Some((adding, text)) = came.map(|(adding, text)| (adding, lumbak_core::mail::Secret::new(text))) else { return Ok(()) };
        if adding == self.doing.adding() && self.doing.line(chosen).is_some_and(|line| line.paste(text.text())) { self.tell(painter, chosen) } else { Ok(()) }
    }

    /// What a click on who thinks for Lumbi asked for.
    pub(super) fn mind(&mut self, painter: &Painter, chosen: &Settings, ask: widgets::Mind) -> Result<Said> {
        use widgets::Mind;
        match ask {
            Mind::Open(id) => {
                self.doing.consider(id);
                // (What it lacked may be there by now.)
                if id.is_some() { crate::thinks::look_around(chosen, || crate::post(crate::lumbi::MODELS)); }
                self.shows_box(painter, chosen)?;
            }
            Mind::Use => match self.doing.mind(chosen) {
                Some(to) => {
                    crate::lumbi::models(&to);
                    return Ok(Said::Chosen(to, true));
                }
                None => self.tell(painter, chosen)?,
            },
            Mind::Off => return Ok(Said::Chosen(self.doing.unmind(chosen), true)),
            Mind::Bring(yes) => {
                if yes { crate::thinks::bring_here(); } else { crate::thinks::forget_here(); }
                self.tell(painter, chosen)?;
            }
        }
        Ok(Said::Nothing)
    }

    /// What a click among the AI accounts, or on the way to them, asked for.
    pub(super) fn ai(&mut self, painter: &Painter, chosen: &Settings, ask: widgets::Ask) -> Result<Said> {
        use widgets::Ask;
        match ask {
            Ask::Accounts => self.look(painter, chosen, Self::ACCOUNTS)?,
            Ask::Offer(ai) => self.offer(painter, chosen, ai)?,
            Ask::Connect(ai) => {
                self.look(painter, chosen, Self::ACCOUNTS)?;
                if let Some(ai) = widgets::to_connect(ai, chosen) {
                    self.offer(painter, chosen, Some(ai))?;
                    // (Antigravity's begins at once: they have just asked for it.)
                    if self.doing.sign_in_for_lumbi() { self.shows_box(painter, chosen)?; }
                }
            }
            Ask::Page(page) => return Ok(Said::Page(page)),
            Ask::Add => match self.doing.add(chosen) {
                Some(to) => return Ok(Said::Chosen(to, true)),
                None => self.tell(painter, chosen)?,
            },
            Ask::Call => return Ok(self.doing.call(chosen).map_or(Said::Nothing, |to| Said::Chosen(to, true))),
            Ask::Stay | Ask::SignIn | Ask::Give | Ask::Cancel | Ask::Line(_) | Ask::Rename(_) => {
                match ask {
                    Ask::SignIn => self.doing.sign_in(),
                    Ask::Give => self.doing.give(),
                    Ask::Cancel => crate::feeds::ai::cancel(), // (its end is heard as any other)
                    Ask::Line(name) => self.doing.go_to(name),
                    Ask::Rename(ai) => self.doing.rename(ai, chosen),
                    _ => self.doing.offer(None),
                }
                self.tell(painter, chosen)?;
            }
            Ask::Remove(ai) => match self.doing.remove(ai, chosen) {
                Some(to) => return Ok(Said::Chosen(to, true)),
                None => self.tell(painter, chosen)?,
            },
        }
        Ok(Said::Nothing)
    }
}
