//! What is being done among the cards: which is unfolded, and what is typed.
use super::*;

/// What is being done in the page, which no setting says.
pub(in crate::bar) struct Doing {
    /// Whose card is unfolded.
    pub unfolded: Option<Of>,
    /// What the search of the settings found.
    pub(in crate::bar::sheet) found: Vec<seek::Found>,
    /// What narrows the list of providers.
    pub(super) filter: Field,
    /// The account whose box is open, to be added; the key given for it; and whether Windows didn't keep it.
    pub(super) adding: Option<Ai>,
    pub(super) key: Field,
    pub(super) lost: bool,
    /// What the user calls that account, or the one of theirs whose name is being changed; and whether what is typed in the box goes there.
    pub(super) name: Field,
    pub(super) on_name: bool,
    pub(super) naming: Option<Ai>,
    /// The one that leaves if the user says so again: its key goes with it.
    pub(super) leaving: Option<Ai>,
    /// Who may think for Lumbi, whose box is open.
    pub(super) mind: Option<&'static lumbak_core::lumbi::Maker>,
}

impl Doing {
    pub fn new() -> Doing {
        Doing { unfolded: None, found: Vec::new(), filter: Field::default(), adding: None, key: Field::secret(told_of::KEY), lost: false, name: Field::long(told_of::CALLED), on_name: false, naming: None, leaving: None, mind: None }
    }

    /// That card is unfolded from now on, or none, with nothing begun in it.
    pub fn unfold(&mut self, of: Option<Of>) {
        if self.unfolded != of {
            *self = Doing { unfolded: of, ..Doing::new() };
        }
    }

    /// That page is the one shown from now on.
    pub fn begin(&mut self, tab: usize, chosen: &Settings) {
        match tab {
            Sheet::LUMBI => self.lumbi(chosen),
            Sheet::ACCOUNTS => self.accounts(chosen),
            _ => {}
        }
    }

    pub(super) fn lumbi(&mut self, chosen: &Settings) {
        self.unfold(Some(Of::Mind));
        // (With Lumbi off too: it is turned on in this very page.)
        crate::thinks::look_around(chosen, || crate::post(crate::lumbi::MODELS));
        if chosen.has(Widget::Lumbi) { crate::lumbi::models(chosen); }
    }

    /// The box of that one opens, or the one that was open shuts.
    pub fn offer(&mut self, ai: Option<Ai>) {
        if self.adding.is_some_and(Ai::signs_in) { crate::feeds::ai::over(); }
        let Doing { unfolded, found, filter, .. } = std::mem::replace(self, Doing::new());
        *self = Doing { unfolded, found, filter, adding: ai, ..Doing::new() };
    }

    /// Esc: the last thing begun is as if it hadn't been. False if there was none.
    pub fn undo(&mut self) -> bool {
        if self.adding.is_some_and(accounts::waits) {
            crate::feeds::ai::cancel();
            return true;
        }
        let begun = self.adding.is_some() || self.naming.is_some() || self.leaving.is_some() || self.mind.is_some();
        self.offer(None);
        begun || self.filter.clear()
    }

    /// Where what is typed goes, if anything takes it: a line of the box, a name that is being changed, or else what narrows the list.
    pub fn line(&mut self, chosen: &Settings) -> Option<&mut Field> {
        if self.unfolded == Some(Of::Mind) && chosen.has(Widget::Lumbi) {
            return match self.mind {
                // (With one that isn't connected there is no list of its models to narrow.)
                None => (!thinks::lacking(chosen)).then_some(&mut self.filter),
                Some(maker) if maker.page().is_some() => {
                    self.lost = false;
                    Some(&mut self.key)
                }
                Some(_) => None,
            };
        }
        match self.adding {
            _ if self.unfolded != Some(Of::Connect) => None,
            None if self.naming.is_some() => Some(&mut self.name),
            None => Some(&mut self.filter),
            Some(ai) if self.names(ai, chosen) => Some(&mut self.name),
            Some(ai) if ai.by_key() || accounts::codes(ai) => {
                self.lost = false;
                Some(&mut self.key)
            }
            Some(_) => None,
        }
    }

    /// The box has all it needs: a key, given now or kept from before. (Of one that is signed in to from here, it is of its program's
    /// own account.)
    pub(super) fn ready(&self, ai: Ai, chosen: &Settings) -> bool {
        if ai.signs_in() { return accounts::here(ai, chosen) && !accounts::waits(ai) }
        !ai.by_key() || told_of::pasted(self.key.text()).is_some() || self.key.text().is_empty() && crate::feeds::ai::known(ai).is_some_and(|k| k.fail.is_none())
    }

    /// Whose box is open, or whose name is being changed; and whether it is a name that is typed.
    pub(in crate::bar::sheet) fn adding(&self) -> Line {
        let of = self.adding.or(self.naming).map(|ai| (ai.id(), self.on_name || self.naming.is_some()));
        of.or(self.mind.map(|maker| (maker.id.to_string(), false)))
    }

    /// What Enter does with it.
    pub(in crate::bar::sheet) fn enter(&self, chosen: &Settings) -> Act {
        match self.adding {
            _ if self.mind.is_some() => Act::Mind(Mind::Use),
            _ if self.naming.is_some() => Act::Ai(Ask::Call),
            Some(ai) if accounts::codes(ai) => Act::Ai(Ask::Give),
            Some(ai) if self.names(ai, chosen) && ai.signs_in() => Act::Ai(Ask::SignIn),
            _ => Act::Ai(Ask::Add),
        }
    }

    /// The settings without that one. Nothing yet, of one with a key the user gave or signed in from here: the row asks first.
    pub fn remove(&mut self, ai: Ai, chosen: &Settings) -> Option<Settings> {
        if (ai.by_key() || ai.number() > 1) && self.leaving != Some(ai) {
            self.offer(None);
            self.leaving = Some(ai);
            return None;
        }
        self.leaving = None;
        crate::feeds::ai::forget(ai);
        let mut to = chosen.clone();
        to.ai_remove(ai);
        Some(to)
    }

    /// The settings with the one whose box is open added, and its key kept, if it can be. (Of one that is signed in to from here, its
    /// program's own: another is added once somebody is in, by [`crate::ai::Ais::came`].)
    pub fn add(&mut self, chosen: &Settings) -> Option<Settings> {
        let ai = self.adding.filter(|ai| self.ready(*ai, chosen)).map(|ai| if ai.signs_in() { ai.first() } else { ai })?;
        if let Some(key) = told_of::pasted(self.key.text())
            && ai.by_key()
            && !crate::feeds::ai::keep(ai, key)
        {
            self.lost = true;
            return None;
        }
        let mut to = chosen.clone();
        to.ai_add(ai);
        if ai.by_key() { to.ai_call(ai, self.name.text()); }
        self.offer(None);
        self.filter.clear();
        Some(to)
    }
}
