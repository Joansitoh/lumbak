//! What is open of the vaults, and what is being looked for, copied and asked.
use super::*;

/// What the subview has, while it is open.
pub(in crate::bar) struct Desk {
    pub(super) page: Page,
    pub(super) told: Vec<Vault>,
    /// It has been told of them since it opened.
    pub(super) heard: bool,
    pub(super) index: Index,
    pub(super) query: Line,
    pub(super) found: Vec<(Group, At)>,
    pub(super) chosen: usize,
    pub(super) form: Form,
    /// Something was written since what was asked for failed: it isn't said any more.
    pub(super) hushed: bool,
    /// The line that shakes its head, the next time it is laid.
    pub(super) shakes: Option<Slot>,
    pub(super) open: Option<Opened>,
    pub(super) shown: Option<Shown>,
    pub(super) copied: Option<Copied>,
    /// The vault just connected, which could be opened with Windows Hello.
    pub(super) offers: Option<u32>,
    pub(super) armed: Option<u32>,
    /// Whose second step is asked for: 0, the one being connected; or one there is, that signs in again.
    pub(super) signs: u32,
    /// The page to unlock one is for that, though it is open; and that one would now protect the password less: the user has to say that it was them.
    pub(super) again: bool,
    pub(super) weaker: Option<u32>,
    /// The second step was left for the page before: that one goes no further.
    pub(super) leaves: Option<u32>,
    /// The page is as it was when the panel closed, with something asked for by then ([`stays`]).
    pub(super) asked_for: bool,
    /// What was made, while its page is open; what of the user's it is made of, never written down; and how high it has been, px.
    pub(super) made: Option<(Secret, u32)>,
    pub(super) address: Line,
    pub(super) domain: Line,
    pub(super) room: Cell<f32>,
    /// How many times something was shown, copied or made; and how many the vaults were told anew: what was painted of before is of another.
    pub(super) n: u32,
    pub(super) epoch: u64,
    /// [`LOCKS`], when they were last told; and the vaults are others since a menu came up.
    pub(super) locks: usize,
    pub(super) moved: bool,
    pub(super) laid: Option<Laid>,
    /// How far down the list was when an entry was opened, and how high the panel has been with it, px.
    pub(super) at: f32,
    pub(super) tall: f32,
    /// The list goes to its top, or to where the chosen one is seen; it only rolls; and where it has been in the last moment, px.
    pub(super) tops: bool,
    pub(super) seeks: bool,
    pub(super) rolls: bool,
    pub(super) trail: Option<(page::Span, f32, Instant)>,
    /// The circle and the name of the entry that was left, on their way to its row; gone a moment after (`Bar::tidy`).
    pub(super) homing: Vec<Part>,
    /// The user wants it bigger; how high it was then, px; the columns there are; whether the one of the page is being laid, and what is known
    /// of the one that isn't.
    pub(super) wide: bool,
    pub(in crate::bar::quick::subview) high: f32,
    pub(in crate::bar::quick::subview) cols: Cols,
    pub(super) side: bool,
    pub(super) other: Strip,
    /// What the list has; and all it could.
    pub(super) only: Only,
    pub(super) shelves: Vec<Shelf>,
    /// The entry that is being written; what is to be sent for it, or for another, as soon as the loop has the vaults at hand; what else was asked for;
    /// and what became of that.
    pub(super) edit: Option<Edit>,
    pub(super) sends: Option<(u32, Write)>,
    pub(super) asks: Option<Asks>,
    pub(super) notice: Option<Notice>,
    /// What is being moved; the folder that is being called something, and what; which one the arrows are at; and the vault new things go to.
    pub(super) moves: Option<At>,
    pub(super) naming: Naming,
    pub(super) folder: Line,
    pub(super) picked: usize,
    pub(super) into: u32,
    /// How much there is over the keys at the foot, px at 100 %; and a vault is about to lock.
    pub(super) grown: f32,
    pub(super) locks_soon: bool,
    /// How they all are, for the tile, which says it with the page shut too: none, before anybody has told.
    pub(in crate::bar::quick) lock: Option<Locked>,
    /// What the pill offers, which is of use though the page is shut: the entry whose password was copied, and its digits.
    pub(super) offer: Option<At>,
    pub pill: Option<Secret>,
    /// No capture has the window it is on; and until when, once there is nothing secret there.
    pub(super) veiled: bool,
    pub(super) fades: Option<Instant>,
    /// In a test, what time it is.
    #[cfg(test)]
    pub(super) time: Option<Duration>,
}

impl Default for Desk {
    fn default() -> Self {
        Desk {
            page: Page::List,
            told: Vec::new(),
            heard: false,
            index: Index::default(),
            query: Line::long(LONG),
            found: Vec::new(),
            chosen: 0,
            form: Form::default(),
            hushed: false,
            shakes: None,
            open: None,
            shown: None,
            copied: None,
            offers: None,
            armed: None,
            signs: 0,
            again: false,
            weaker: None,
            leaves: None,
            asked_for: false,
            made: None,
            address: Line::long(LONG),
            domain: Line::long(LONG),
            room: Cell::new(0.0),
            n: 0,
            epoch: 0,
            locks: locked(),
            moved: false,
            laid: None,
            at: 0.0,
            tall: 0.0,
            tops: false,
            seeks: false,
            rolls: false,
            trail: None,
            homing: Vec::new(),
            wide: false,
            high: 0.0,
            cols: Cols::One,
            side: false,
            other: Strip::default(),
            only: Only::All,
            shelves: Vec::new(),
            edit: None,
            sends: None,
            asks: None,
            notice: None,
            moves: None,
            naming: None,
            folder: Line::of("", SHORT, false),
            picked: usize::MAX,
            into: 0,
            grown: 0.0,
            locks_soon: false,
            lock: None,
            offer: None,
            pill: None,
            veiled: false,
            fades: None,
            #[cfg(test)]
            time: None,
        }
    }
}

impl Desk {
    pub(super) fn now(&self) -> Duration {
        #[cfg(test)]
        if let Some(time) = self.time {
            return time;
        }
        now()
    }

    /// The subview opens: at the list, and at what is there of it once it is told.
    pub fn opens(&mut self) {
        if self.told.is_empty() {
            self.page = Page::List;
            self.waited();
        }
    }

    /// It is gone, and all that was in it. (Not what the pill offers, nor what the user wrote of an entry and isn't saved: that is there while its vault is open.)
    pub fn shut(&mut self) {
        if !self.heard && self.told.is_empty() && self.laid.is_none() {
            return;
        }
        self.waits();
        let edit = self.edit_stays();
        *self = Desk { edit, epoch: self.epoch, n: self.n, offer: self.offer, pill: self.pill.take(), homing: std::mem::take(&mut self.homing), lock: self.lock, veiled: self.veiled, fades: self.fades, #[cfg(test)] time: self.time, ..Desk::default() };
    }

    /// What was going back to its row has got there.
    pub fn tidies(&mut self) {
        self.homing.clear();
        self.other.homing.clear();
    }

    /// The user's own: not the one that is being connected.
    pub(super) fn mine(&self) -> impl Iterator<Item = &Vault> {
        self.told.iter().filter(|one| one.id != 0)
    }

    pub(super) fn vault(&self, id: u32) -> Option<&Vault> {
        self.told.iter().find(|one| one.id == id)
    }

    pub(super) fn held(&self, id: u32) -> Option<&(dyn Held + Send + Sync)> {
        self.vault(id)?.held.as_deref()
    }

    pub(super) fn entry(&self, at: At) -> Option<&Item> {
        self.held(at.vault)?.entries().get(at.entry)
    }

    /// Of which vault is what the page asks for.
    pub(super) fn asked(&self) -> u32 {
        match self.page {
            Page::Unlock(id) => id,
            Page::Item => self.edit.as_ref().map(|edit| edit.vault).or(self.open.map(|open| open.at.vault)).unwrap_or(0),
            page if page.begun() => self.signs,
            _ => 0,
        }
    }

    /// That one is thinking.
    pub(super) fn works(&self) -> bool {
        if let Some(edit) = self.edit.as_ref().filter(|_| self.edits()) {
            return edit.busy != edit::Busy::No;
        }
        if self.page == Page::Folders {
            return self.asks.is_some();
        }
        self.vault(self.asked()).is_some_and(|one| one.stage == Stage::Working) && (self.page != Page::Item || self.open.is_some_and(|open| open.asks))
    }

    /// Why what the page asked for didn't go.
    pub(super) fn fails(&self) -> Option<Fail> {
        self.form.fail.or_else(|| self.vault(self.asked()).and_then(|one| one.fail)).filter(|_| !self.hushed)
    }

    /// The page before, if there is one.
    pub(in crate::bar::quick::subview) fn before(&self) -> bool {
        self.goes_to().is_some()
    }

    fn goes_to(&self) -> Option<Page> {
        let several = self.mine().count() > 1;
        Some(match self.page {
            Page::Unlock(id) if several || self.held(id).is_some() => Page::List,
            Page::Folders if self.open.is_some() => Page::Item,
            Page::Folders if self.moves.is_none() => Page::New,
            Page::Item | Page::Make | Page::Vaults | Page::New | Page::Folders => Page::List,
            // (In the small view the bin is a page of its own.)
            Page::List if self.only == Only::Trash && self.cols == Cols::One => Page::List,
            Page::Choose if self.mine().next().is_some() => Page::Vaults,
            Page::Connect => Page::Choose,
            Page::Enter => Page::Connect,
            Page::Away | Page::Step | Page::Key | Page::Master if self.signs != 0 => Page::Unlock(self.signs),
            Page::Away | Page::Step | Page::Key | Page::Master => Page::Enter,
            Page::Unlock(_) | Page::List | Page::Choose => return None,
        })
    }

    /// There is something to keep on the screen: a vault of the user's, open or not.
    pub(in crate::bar::quick::subview) fn pins(&self) -> bool {
        self.mine().next().is_some()
    }

    /// To the page before. False: there is none.
    pub fn back(&mut self) -> bool {
        if self.naming.take().is_some() || self.edit_back() {
            self.place();
            return true;
        }
        (self.shown, self.armed, self.made) = (None, None, None);
        let Some(to) = self.goes_to() else { return false };
        if self.page.connects() {
            self.leaves = Some(self.signs);
            let told = std::mem::take(&mut self.told);
            self.told = self.left(told);
        }
        if self.page == Page::List {
            self.looks_at(Only::All);
        }
        self.turn(to);
        true
    }

    /// Without what was left half way, that whoever holds them hasn't been told of yet.
    pub(super) fn left(&self, mut told: Vec<Vault>) -> Vec<Vault> {
        if let Some(id) = self.leaves {
            told.retain(|one| one.id != id || id != 0);
            for one in told.iter_mut().filter(|one| one.id == id) {
                // (One that was open is so still.)
                one.stage = if one.held.is_some() { Stage::Open { as_of: now().as_secs(), sign_in: true } } else { Stage::Locked { hello: one.hello == Some(true) } };
            }
        }
        told
    }

    /// To that page, with nothing of the one before written in it.
    pub(super) fn turn(&mut self, to: Page) {
        let keeps = self.page.connects() && to.connects();
        self.edit_goes();
        if !matches!(to, Page::Item | Page::Folders) && self.edit.is_none() {
            self.open = None;
        }
        if to != Page::Folders {
            (self.moves, self.naming) = (None, None);
        }
        // (The first one is where the arrows begin, once they are used.)
        self.picked = usize::MAX;
        if to != Page::Make {
            self.made = None;
        }
        let was = std::mem::take(&mut self.form);
        if keeps {
            self.form = Form { server: was.server, own: was.own, email: was.email, ..Form::default() };
        }
        (self.page, self.hushed) = (to, true);
        self.place();
        if self.page == Page::Item {
            self.edit_returns();
        }
    }

    /// The page there can be with the vaults there are, and the line of it that has the keyboard.
    pub(super) fn place(&mut self) {
        let stage = |id: u32| self.vault(id).map(|one| one.stage);
        // (One there is may have to sign in again, with its second step.)
        match self.page {
            Page::Unlock(id) if matches!(stage(id), Some(Stage::Needs(_) | Stage::Browser)) => (self.signs, self.page) = (id, Page::Step),
            page if page.begun() && self.signs != 0 && !matches!(stage(self.signs), Some(Stage::Needs(_) | Stage::Browser | Stage::Working)) => self.page = Page::Unlock(self.signs),
            _ => {}
        }
        let coming = self.vault(self.signs).map(|one| one.stage);
        self.page = match (self.page, coming) {
            (page, Some(Stage::Browser)) if page.connects() => Page::Away,
            (page, Some(Stage::Needs(step))) if page.connects() => match step {
                Step::NotHere => Page::Key,
                Step::Master => Page::Master,
                _ => Page::Step,
            },
            // (With nobody's address there is nothing to go on with.)
            (page, Some(Stage::Nothing) | None) if page > Page::Connect => if self.form.email.text().is_empty() { Page::Connect } else { Page::Enter },
            (page, _) if page >= Page::Choose => page,
            _ if !self.heard => self.page,
            _ if self.mine().next().is_none() => Page::Choose,
            (Page::Unlock(id), _) if self.vault(id).is_none_or(|one| matches!(one.stage, Stage::Open { .. }) && !self.again) => Page::List,
            (Page::Item, _) if self.edit.is_none() && self.open.is_none_or(|open| self.entry(open.at).is_none()) => Page::List,
            (Page::New | Page::Folders, _) if self.mine().all(|one| one.held.is_none()) => Page::List,
            (page, _) => page,
        };
        // (With only one, and locked, there is nothing to list.)
        if let (Page::List, [id]) = (self.page, &self.mine().filter(|_| self.heard).map(|one| one.id).collect::<Vec<_>>()[..])
            && self.held(*id).is_none()
        {
            self.page = Page::Unlock(*id);
        }
        // (What is being written is what there is, until it is saved or let go of.)
        if self.page == Page::List && self.edit.is_some() && self.heard {
            self.page = Page::Item;
        }
        if self.page != Page::Item {
            self.open = self.open.filter(|_| self.edit.is_some() || self.page == Page::Folders);
            self.shown = None;
        }
        if !self.page.begun() {
            self.signs = 0;
            if !matches!(self.page, Page::Unlock(_)) {
                (self.again, self.weaker) = (false, None);
            }
        }
        let slots = self.slots();
        if !slots.contains(&self.form.on) {
            self.form.on = slots.first().copied().unwrap_or(Slot::Search);
        }
    }

    /// The lines the page has, down it.
    pub(super) fn slots(&self) -> Vec<Slot> {
        match self.page {
            Page::List if self.over() > 0.0 => vec![Slot::Search],
            Page::Unlock(id) if self.by_company(id) => Vec::new(),
            Page::Unlock(_) | Page::Enter | Page::Master => vec![Slot::Master],
            Page::Item if self.barred() => vec![Slot::Master],
            Page::Item => self.edit.as_ref().map_or(Vec::new(), Edit::stops),
            Page::Folders if self.naming.is_some() => vec![Slot::Folder],
            Page::Connect if self.form.server == 2 => vec![Slot::Server, Slot::Email],
            Page::Connect => vec![Slot::Email],
            Page::Step => vec![Slot::Step],
            Page::Key => vec![Slot::Id, Slot::Key],
            Page::Make => self.makes_of().into_iter().collect(),
            _ => Vec::new(),
        }
    }

    pub(super) fn line(&self, slot: Slot) -> &Line {
        match slot {
            Slot::Search => &self.query,
            Slot::Server => &self.form.own,
            Slot::Email => &self.form.email,
            Slot::Master => &self.form.master,
            Slot::Step => &self.form.step,
            Slot::Id => &self.form.id,
            Slot::Key => &self.form.key,
            Slot::Address => &self.address,
            Slot::Domain => &self.domain,
            Slot::Folder => &self.folder,
            // (What is pressed says nothing.)
            _ => self.edit.as_ref().and_then(|edit| edit.line(slot)).unwrap_or(&self.query),
        }
    }

    /// The line that has the keyboard, if anything can be written now: what failed isn't said any more.
    pub(super) fn writes(&mut self) -> Option<&mut Line> {
        if self.slots().is_empty() || self.works() || self.edit.as_ref().is_some_and(|edit| edit.leaves.is_some()) {
            return None;
        }
        (self.hushed, self.form.fail) = (true, None);
        Some(match self.form.on {
            Slot::Search => &mut self.query,
            Slot::Server => &mut self.form.own,
            Slot::Email => &mut self.form.email,
            Slot::Master => &mut self.form.master,
            Slot::Step => &mut self.form.step,
            Slot::Id => &mut self.form.id,
            Slot::Key => &mut self.form.key,
            Slot::Address => &mut self.address,
            Slot::Domain => &mut self.domain,
            Slot::Folder => &mut self.folder,
            slot => self.edit.as_mut()?.line_mut(slot)?,
        })
    }

    /// The open entry wants the master password first.
    pub(super) fn barred(&self) -> bool {
        self.open.is_some_and(|open| !open.passed && self.entry(open.at).is_some_and(|entry| entry.again))
    }

    /// What is searched for is found again. (Only then does the order change: one just used goes to the top the next time, not from
    /// under the pointer.)
    pub(super) fn search(&mut self) {
        self.found = LATELY.with_borrow(|lately| self.index.find(self.query.text(), lately, self.only));
        self.chosen = self.chosen.min(self.found.len().saturating_sub(1));
    }

    /// How the vaults are now.
    pub fn hear(&mut self, told: Vec<Vault>) {
        let told = self.left(told);
        if LOST.swap(false, Relaxed) {
            self.copied = None;
        }
        let was = std::mem::replace(&mut self.told, told);
        let before = |id: u32| was.iter().find(|one| one.id == id);
        let same = |a: &Vault, b: &Vault| a.id == b.id && match (&a.held, &b.held) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        // (What was typed or made goes with the first that is locked: it may be on the screen, and nobody at the PC.)
        let locks = locked();
        let all = std::mem::replace(&mut self.locks, locks) != locks;
        if all || was.iter().any(|old| old.held.is_some() && self.held(old.id).is_none()) {
            self.empties();
            // (And who was signing in.)
            if all && self.page.connects() {
                (self.form, self.page) = (Form::default(), if self.signs == 0 { Page::Connect } else { Page::Unlock(self.signs) });
            }
        }
        // (The panel is open again: it ended while nobody saw it, or it is still waited for.)
        if !self.heard {
            stays::over();
        }
        if !self.heard && std::mem::take(&mut self.asked_for) && self.vault(self.signs).is_none() {
            self.page = Page::List;
        }
        if let Some(one) = self.told.iter().find(|one| !self.heard && !self.page.connects() && matches!(one.stage, Stage::Browser | Stage::Needs(_))) {
            (self.signs, self.page) = (one.id, Page::Away);
        }
        // (With none open there is no list for the panel to be as high as.)
        if self.told.iter().all(|one| one.held.is_none()) {
            self.tall = 0.0;
        }
        let others = was.len() != self.told.len() || !was.iter().zip(&self.told).all(|(a, b)| same(a, b));
        // What was asked for has come to something.
        let (asked, connects) = (self.asked(), self.page >= Page::Choose);
        let goes = |one: &Vault| matches!(one.stage, Stage::Working | Stage::Browser);
        let settled = |one: &&Vault| !goes(one) && before(one.id).is_none_or(goes);
        if let Some(fail) = self.told.iter().filter(settled).find(|one| one.id == asked).and_then(|one| one.fail) {
            self.hushed = false;
            self.shakes = (fail == Fail::Wrong).then_some(self.form.on);
            if fail == Fail::Weaker {
                self.weaker = Some(asked);
            }
        } else if self.told.iter().filter(settled).any(|one| one.id == asked && one.held.is_some()) {
            self.again = false;
        } else if self.page == Page::Connect && self.told.iter().filter(settled).any(|one| one.id == 0 && one.stage == Stage::Nothing) {
            // (Its server doesn't say how that account comes in: the user does.)
            self.turn(Page::Enter);
        }
        if let Some(new) = self.told.iter().find(|one| self.heard && connects && one.held.is_some() && before(one.id).is_none_or(|old| old.held.is_none())) {
            (self.page, self.offers) = (Page::List, (new.hello == Some(false)).then_some(new.id));
        } else if connects && before(0).is_some() && self.vault(0).is_none() {
            // (It was there already, and has signed in again.)
            self.page = Page::List;
        }
        let checked = self.vault(asked).filter(|one| one.stage != Stage::Working).map(|one| one.checked);
        let mut wanted = None;
        if let (Some(open), Some(passed)) = (self.open.as_mut().filter(|open| open.asks), checked) {
            (open.asks, open.passed) = (false, passed);
            wanted = open.wants.take_if(|_| passed);
        }
        let before_all = std::mem::replace(&mut self.heard, true);
        if others {
            // (What is left of one that is locked goes here: its index, and what was found in it.)
            let open: Vec<find::Open> = self.told.iter().filter_map(|one| one.held.as_ref().map(|held| (one.id, held.entries(), held.places()))).collect();
            self.index = Index::new(&open, &SEED);
            self.shelves = find::shelves(&open, &self.index, &SEED);
            let many = self.binned();
            if many > 0 {
                self.shelves.push(Shelf { only: Only::Trash, at: None, many });
            }
            if !self.shelves.iter().any(|shelf| shelf.only == self.only) {
                self.only = Only::All;
            }
            (self.epoch, self.moved) = (self.epoch.wrapping_add(1), true);
            self.tidies();
            self.search();
            let index = &self.index;
            self.open = self.open.and_then(|open| Some(Opened { at: index.still(open.at)?, ..open }));
            self.moves = self.moves.and_then(|at| index.still(at));
            self.copied = self.copied.filter(|copied| copied.tag.is_none_or(|tag| index.tagged(tag).is_some()));
            self.shown = self.shown.filter(|_| self.open.is_some());
        }
        self.offers = self.offers.filter(|id| self.vault(*id).is_some_and(|one| one.hello == Some(false) && one.held.is_some()));
        self.armed = self.armed.filter(|id| self.vault(*id).is_some());
        // (The panel is open again, with what was being written when it went.)
        if let Some(edit) = self.edit.as_ref().filter(|_| !before_all) {
            self.open = edit.at.map(|at| Opened { at, passed: false, wants: None, asks: false });
            self.edit_returns();
        }
        self.edit_hears();
        self.order_hears();
        self.place();
        match wanted {
            Some(Act::Edit) => _ = self.open.map(|open| self.begins(open.at)),
            Some(Act::Trash(at)) => self.bins(at),
            Some(Act::Copy(field)) => self.copy(field),
            Some(Act::Eye(field)) => self.show(field),
            _ => {}
        }
    }

    /// Nothing the user typed is left, nor what was made for them.
    pub(super) fn empties(&mut self) {
        self.form = Form { server: self.form.server, ..Form::default() };
        (self.query, self.address, self.domain) = (Line::long(LONG), Line::long(LONG), Line::long(LONG));
        (self.made, self.chosen) = (None, 0);
        (self.edit, self.sends, self.asks, self.notice, self.moves, self.naming) = (None, None, None, None, None, None);
        self.folder = Line::of("", SHORT, false);
        if matches!(self.page, Page::Make | Page::New | Page::Folders) {
            self.page = Page::List;
        }
        self.search();
    }

    /// What the head says.
    pub fn title(&self) -> String {
        let say = crate::say::<&'static str>;
        let of = |id: u32| self.vault(id).map_or(String::new(), |one| one.name.clone());
        match self.page {
            Page::Item if self.edit.is_some() && !self.barred() => match self.edit.as_ref().filter(|edit| edit.draft.id().is_none()).map(|edit| edit.draft.kind()) {
                None => say("Edit", "Editar"),
                Some(Of::Card) => say("New card", "Tarjeta nueva"),
                Some(Of::Identity) => say("New identity", "Identidad nueva"),
                Some(Of::Note) => say("New note", "Nota nueva"),
                Some(_) => say("New login", "Cuenta nueva"),
            }.into(),
            Page::List if self.only == Only::Trash && self.cols == Cols::One => say("Bin", "Papelera").into(),
            Page::New => say("New", "Nueva").into(),
            Page::Folders if self.edit.is_some() || self.moves.is_some() => say("Move to a folder", "Mover a una carpeta").into(),
            Page::Folders => say("Folders", "Carpetas").into(),
            Page::List | Page::Item | Page::Choose => say("Passwords", "Contraseñas").into(),
            Page::Unlock(id) => of(id),
            Page::Make => say("Make a new one", "Crear una nueva").into(),
            Page::Vaults => say("Your managers", "Tus gestores").into(),
            Page::Connect | Page::Enter | Page::Away | Page::Step | Page::Master => BITWARDEN.into(),
            Page::Key => say("API key", "Clave de API").into(),
        }
    }

    /// How high the search is, which doesn't roll.
    pub fn over(&self) -> f32 {
        if self.lays() == Page::List && !self.side && self.told.iter().any(|one| one.held.is_some()) { page::SEARCH } else { 0.0 }
    }

    /// And what stays at the foot, once there is a vault.
    pub fn strip(&self) -> f32 {
        let there = self.cols != Cols::One || matches!(self.page, Page::List | Page::Unlock(_) | Page::Item | Page::Make | Page::Vaults | Page::New | Page::Folders) && self.mine().next().is_some();
        if there { page::STRIP + self.grown } else { 0.0 }
    }

    /// What is copied of the open entry; or first the master password, if it is one that asks for it.
    pub(super) fn copy(&mut self, field: Field) {
        let Some(open) = self.open else { return };
        if self.barred() && field != Field::User {
            self.open = Some(Opened { wants: Some(Act::Copy(field)), ..open });
            return;
        }
        self.copy_of(open.at, field);
    }

    pub(super) fn copy_of(&mut self, at: At, field: Field) {
        let Some((held, entry)) = self.held(at.vault).zip(self.entry(at)) else { return };
        let what = match field {
            Field::User => Some(Secret::new(entry.user.clone())).filter(|user| !user.text().is_empty()),
            Field::Code => held.open(at.entry, field).and_then(|key| digits(&key, self.now().as_secs())).map(|code| code.0),
            _ => held.open(at.entry, field),
        };
        let hides = match field {
            Field::User => false,
            Field::Extra(n) => entry.extras.get(n).is_none_or(|extra| extra.1),
            _ => true,
        };
        let coded = field == Field::Password && entry.code;
        let Some(what) = what else { return };
        copies(what, hides);
        self.said(Some(at.tag), field, hides);
        LATELY.with_borrow_mut(|lately| {
            lately.retain(|tag| *tag != at.tag);
            lately.insert(0, at.tag);
            lately.truncate(50);
        });
        if coded {
            self.offer = Some(at);
        }
    }

    pub(super) fn said(&mut self, tag: Option<u64>, field: Field, hides: bool) {
        self.n += 1;
        self.copied = Some(Copied { tag, field, hides, until: Instant::now() + if hides { Duration::from_secs(COPIED) } else { SAID }, n: self.n });
    }

    /// That one is seen, and no other; or not any more.
    pub(super) fn show(&mut self, field: Field) {
        if self.barred() {
            self.open = self.open.map(|open| Opened { wants: Some(Act::Eye(field)), ..open });
            return;
        }
        self.n += 1;
        self.shown = if self.shown.is_some_and(|shown| shown.field == field) { None } else { Some(Shown { field, until: Instant::now() + SHOWN, n: self.n }) };
    }


    /// When something here changes by itself, if it does: a code, what is shown, what was copied.
    pub(super) fn due(&self) -> Option<Duration> {
        let at = Instant::now();
        let code = self.open.filter(|_| self.page == Page::Item && !self.barred() && self.edit.is_none()).and_then(|open| {
            let key = self.held(open.at.vault).filter(|_| self.entry(open.at).is_some_and(|entry| entry.code))?.open(open.at.entry, Field::Code)?;
            Some(turns(self.now(), &key))
        });
        let ends = [self.shown.map(|shown| shown.until), self.copied.map(|copied| copied.until), self.notice.as_ref().map(|notice| notice.until)].into_iter().flatten().map(|until| until.saturating_duration_since(at));
        ends.chain(code.flatten()).min()
    }

    /// What had its time and is over.
    pub(super) fn ends(&mut self) {
        let at = Instant::now();
        self.shown = self.shown.filter(|shown| shown.until > at);
        self.copied = self.copied.filter(|copied| copied.until > at);
        self.notice.take_if(|notice| notice.until <= at);
    }

    /// On with what is written, of the page that asks for something.
    pub(super) fn goes(&mut self, vaults: &mut dyn Holds) {
        if self.works() {
            return;
        }
        // (The first line with nothing in it is the next one to write.)
        if let Some(empty) = self.slots().iter().find(|slot| self.line(**slot).text().trim().is_empty()) {
            self.form.on = *empty;
            return;
        }
        if let Page::Unlock(id) = self.page
            && self.by_company(id)
        {
            return self.goes_by_company(vaults);
        }
        let form = &mut self.form;
        let (id, what) = match self.page {
            Page::Connect | Page::Enter => {
                let Some((server, email)) = self.who() else { return };
                (0, if self.page == Page::Connect { Ask::Look { server, email } } else { Ask::Connect { server, email, password: taken(&mut self.form.master) } })
            }
            Page::Away => (self.signs, Ask::Page),
            Page::Step => (self.signs, Ask::Step(taken(&mut form.step))),
            Page::Master if self.weaker == Some(self.signs) => (self.signs, Ask::Weaker(taken(&mut form.master))),
            Page::Master => (self.signs, Ask::Step(taken(&mut form.master))),
            Page::Key => (self.signs, Ask::ApiKey { id: form.id.text().trim().into(), secret: taken(&mut form.key) }),
            Page::Unlock(id) if self.weaker == Some(id) => (id, Ask::Weaker(taken(&mut form.master))),
            Page::Unlock(id) => (id, Ask::Unlock(taken(&mut form.master))),
            Page::Item => {
                let Some(open) = self.open.as_mut() else { return };
                open.asks = true;
                (open.at.vault, Ask::Check(taken(&mut form.master)))
            }
            _ => return,
        };
        (self.form.fail, self.hushed) = (None, false);
        vaults.asks(id, what, None);
    }
}

impl Desk {
    /// What is searched for is another.
    pub(super) fn typed(&mut self) {
        if self.form.on == Slot::Search && self.page == Page::List {
            (self.chosen, self.tops) = (0, true);
            self.search();
        }
        if self.page == Page::Make {
            self.makes();
        }
        if self.edits() {
            self.edit_typed();
        }
    }
}

/// What is written there, which is let go of.
pub(super) fn taken(line: &mut Line) -> Secret {
    let mut all = String::with_capacity(line.text().len());
    all.push_str(line.text());
    line.clear();
    Secret::new(all)
}

/// How long until the code of that key is another, or is in its last seconds.
pub(super) fn turns(now: Duration, key: &Secret) -> Option<Duration> {
    let (_, left, _) = digits(key, now.as_secs())?;
    let left = if left > LAST { left - LAST } else { left };
    Some(Duration::from_secs(now.as_secs() + left).saturating_sub(now))
}
