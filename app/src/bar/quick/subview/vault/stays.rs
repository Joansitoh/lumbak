//! Signing in takes the user somewhere else: to the browser, to the mail, to the phone. So the panel may close at any step of it, and opened again it is at that step.
//!
//! What stays meanwhile is here, **in memory and for a while**: which page it was, and the server and the address as they were written. **Never a master password, a code
//! nor a key** (docs/PASSWORDS.md, rule 12). Windows' lock and a sleep take it all away. Who is waited for (the browser, a code) is whoever holds the vaults, and not the page.
use super::*;
use lumbak_core::vault::company;

struct Waits {
    page: Page,
    signs: u32,
    again: bool,
    server: usize,
    own: String,
    email: String,
    /// Something was asked for by then: with nobody signing in any more, it is over.
    asked: bool,
    until: Instant,
    locks: usize,
}

thread_local! {
    static WAITS: RefCell<Option<Waits>> = const { RefCell::new(None) };
}

/// For how long yet. What had its time, or was there as Windows locked, is gone.
pub(super) fn left() -> Option<Duration> {
    WAITS.with_borrow_mut(|waits| {
        let left = waits.as_ref().filter(|one| one.locks == locked()).map(|one| one.until.saturating_duration_since(Instant::now())).filter(|left| !left.is_zero());
        if left.is_none() {
            *waits = None;
        }
        left
    })
}

/// It is on the page again.
pub(super) fn over() {
    WAITS.set(None);
}

impl Desk {
    /// The panel closes, at whatever page.
    pub(super) fn waits(&mut self) {
        let stage = self.vault(self.signs).map(|one| one.stage);
        let waits = self.page.connects().then(|| Waits {
            page: self.page,
            signs: self.signs,
            again: self.again,
            server: self.form.server,
            own: self.form.own.text().into(),
            email: self.form.email.text().into(),
            asked: stage.is_some_and(|stage| stage != Stage::Nothing),
            until: Instant::now() + Duration::from_secs(company::WAITS),
            locks: self.locks,
        });
        WAITS.set(waits);
    }

    /// And it is open again. (What came meanwhile is heard right after: `Desk::hear`.)
    pub(super) fn waited(&mut self) {
        if left().is_none() {
            return;
        }
        WAITS.with_borrow(|waits| {
            let Some(was) = waits else { return };
            (self.page, self.signs, self.again, self.asked_for) = (was.page, was.signs, was.again, was.asked);
            self.form = Form { server: was.server, ..Form::default() };
            self.form.own.paste(&was.own);
            self.form.email.paste(&was.email);
            self.form.on = Slot::Master;
        });
    }

    /// Only through its company is it signed in to again: there is no password to write.
    pub(super) fn by_company(&self, id: u32) -> bool {
        self.again && self.vault(id).is_some_and(|one| one.company)
    }

    /// What went wrong on the company's way, where both ways are: it is said by that one, and not by the password.
    pub(super) fn company_fails(&self) -> Option<Fail> {
        let by = self.page == Page::Enter && self.vault(0).is_some_and(|one| one.company);
        self.fails().filter(|fail| by && *fail != Fail::Company)
    }

    /// The server and the address that are written, if they are.
    pub(super) fn who(&mut self) -> Option<(Server, String)> {
        let form = &mut self.form;
        let server = match form.server {
            0 => Ok(Server::Com),
            1 => Ok(Server::Eu),
            _ => server(form.own.text()).map(Server::Own).ok_or(Slot::Server),
        };
        let email = form.email.text().trim().to_string();
        let whole = email.split_once('@').is_some_and(|(name, of)| !name.is_empty() && !of.is_empty());
        match server.and_then(|server| if whole { Ok((server, email)) } else { Err(Slot::Email) }) {
            Ok(who) => Some(who),
            Err(slot) => {
                (form.fail, form.on, self.hushed) = (Some(Fail::Address), slot, false);
                None
            }
        }
    }

    /// Who signs in, and where, as it was written. None: it was before now.
    pub(super) fn whose(&self) -> Option<String> {
        let form = &self.form;
        let of = match form.server {
            0 => "bitwarden.com".into(),
            1 => "bitwarden.eu".into(),
            _ => server(form.own.text()).unwrap_or_default(),
        };
        Some(form.email.text().trim()).filter(|email| !email.is_empty()).map(|email| format!("{email}, {of}"))
    }

    /// In through the user's company: of the address that is written, or of the vault there is.
    pub(super) fn goes_by_company(&mut self, vaults: &mut dyn Holds) {
        let (id, what) = match self.page {
            _ if self.works() => return,
            Page::Unlock(id) => (id, Ask::Company(None)),
            _ => match self.who() {
                Some(who) => (0, Ask::Company(Some(who))),
                None => return,
            },
        };
        self.form.master.clear();
        (self.form.fail, self.hushed) = (None, false);
        vaults.asks(id, what, None);
    }
}
