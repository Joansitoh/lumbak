//! What a vault takes a while in, each on its thread: signing in, bringing it, opening it, and its copy on the disk. It is over as soon as the vault is
//! locked ([`Turn`]): between one thing and the next it is looked at, nothing more is asked, and nothing is written.
use super::{Outside, Safe, Said, Turn, held, proof};
use lumbak_core::vault::write::{self, Write};
use lumbak_core::json::Json;
use lumbak_core::vault::bitwarden::{Kdf, Key, Lock, Master};
use lumbak_core::vault::ciphers::Raw;
use lumbak_core::vault::door::{self, Entry, Request, Session, Tokens, Want, Way};
use lumbak_core::vault::item::Opened;
use lumbak_core::vault::{Fail, Id, Secret, Server, Step};
use lumbak_platform::cng::Cng;
use lumbak_platform::hello::{Click, Refused};
use lumbak_platform::vault_file::{self, Kept};
use lumbak_platform::{ai, vaults as asked};
use std::path::PathBuf;
use std::sync::{Arc, Weak};
use std::time::Duration;

/// Who is signing in, while the second step is waited for. The master password isn't here: only what was made of it.
pub(super) struct Pending {
    server: Server,
    email: Secret,
    salt: Secret,
    kdf: Kdf,
    /// What opens the vault, and what signs in. They go with the turn.
    keys: Arc<Safe<(Master, Secret)>>,
    device: String,
}

pub(super) struct Work {
    pub outside: Arc<dyn Outside>,
    pub turn: Arc<Turn>,
    pub dir: PathBuf,
    pub id: u32,
    /// Windows told of its lock already when this began.
    pub hears: bool,
}

/// What is said of what was locked meanwhile. (Nobody hears it.)
const OVER: Fail = Fail::Offline;

fn now() -> u64 {
    ai::now() as u64
}

fn session(kept: &Kept) -> Option<Session> {
    Session::read(kept.session.as_ref()?.text())
}

/// What opens a vault with its password, out of what the server sent.
fn lock_of(sync: &Secret) -> Result<Lock, Fail> {
    Lock::read(Json::of(sync.text()).ok_or(Fail::Broken)?)
}

impl Work {
    fn ask<T>(&self, server: &Server, want: &Want, means: impl FnOnce(u32, Raw) -> Result<T, Fail>) -> Result<T, Fail> {
        self.carry(&want.of(server)?, means)
    }

    fn carry<T>(&self, request: &Request, means: impl FnOnce(u32, Raw) -> Result<T, Fail>) -> Result<T, Fail> {
        self.on()?;
        let (status, answer) = self.outside.carry(request)?;
        self.on()?;
        means(status, answer)
    }

    fn on(&self) -> Result<(), Fail> {
        if self.turn.over() { Err(OVER) } else { Ok(()) }
    }

    fn copy(&self) -> Result<Option<Kept>, Fail> {
        let _alone = held(&self.turn.watch.disk);
        vault_file::read(&self.dir)
    }

    /// The copy with something changed, unless it was locked or forgotten meanwhile.
    fn keep(&self, change: impl FnOnce(Option<Kept>) -> Option<Kept>) -> Result<(), Fail> {
        let _alone = held(&self.turn.watch.disk);
        self.on()?;
        let Some(kept) = change(vault_file::read(&self.dir).unwrap_or(None)) else { return Ok(()) };
        vault_file::write(&self.dir, &kept).map_err(|_| Fail::Broken)
    }

    fn heard(&self) -> Result<(), Fail> {
        if self.hears { Ok(()) } else { Err(Fail::Unheard) }
    }

    /// The vault, open, unless it was locked meanwhile, or nobody would say that it is to be. `had`: as it was, open with that same key.
    fn open(&self, sync: &Secret, key: Key, had: Option<&Opened>) -> Result<Arc<Opened>, Fail> {
        self.heard()?;
        let opened = self.turn.has(Opened::after(&Cng, sync.text(), key, had)?).ok_or(OVER)?;
        *held(&self.turn.last) = Arc::downgrade(&opened);
        Ok(opened)
    }

    /// The vault as it is by now. `asked`: as it was when this was asked.
    fn current(&self, asked: &Weak<Opened>) -> Option<Arc<Opened>> {
        let last = held(&self.turn.last).upgrade();
        last.or_else(|| asked.upgrade())
    }

    pub fn find(&self) -> Said {
        Said::Found(self.copy().map(|kept| kept.map(|kept| kept.hello.is_some())))
    }

    // ---- Signing in

    pub fn connect(&self, server: Server, email: &Secret, password: Secret, weaker: bool) -> Said {
        match self.begin(server, email, password, weaker) {
            Ok(pending) => self.enter(Box::new(pending), None),
            Err(fail) => Said::No(fail),
        }
    }

    /// In the account whose copy it is.
    pub fn again(&self, password: Secret, weaker: bool) -> Said {
        match self.copy() {
            Ok(Some(Kept { server, email, .. })) => self.connect(server, &email, password, weaker),
            _ => Said::No(Fail::Broken),
        }
    }

    /// Another vault of here is of that account.
    fn twice(&self, server: &Server, email: &Secret) -> bool {
        let _alone = held(&self.turn.watch.disk);
        let all = self.dir.parent().and_then(|all| std::fs::read_dir(all).ok()).into_iter().flatten().flatten().map(|one| one.path());
        let others = all.filter(|dir| *dir != self.dir && dir.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.parse::<u32>().is_ok()));
        others.filter_map(|dir| vault_file::read(&dir).ok().flatten()).any(|kept| kept.server == *server && kept.email.text() == email.text())
    }

    /// Up to where the password isn't needed any more.
    fn begin(&self, server: Server, email: &Secret, password: Secret, weaker: bool) -> Result<Pending, Fail> {
        self.heard()?;
        let email = door::address(email.text())?;
        // (One that doesn't open was set aside.)
        let had = self.copy().unwrap_or(None);
        if had.as_ref().is_some_and(|had| had.server != server || had.email.text() != email.text()) {
            return Err(Fail::Address);
        }
        // (A new one would have no numbers to compare the server's with.)
        if had.is_none() && self.twice(&server, &email) {
            return Err(Fail::Here);
        }
        // (It is here for as long as the server takes to answer: locked meanwhile, it is gone.)
        let password = self.turn.key(password).ok_or(OVER)?;
        let numbers = |old| self.ask(&server, &Want::Prelogin { email: email.text(), old }, |status, answer| door::prelogin(status, &answer, email.text()));
        // (A server of somebody's own may not have the new one yet. And with neither, it is something else.)
        let said = numbers(false)?.map_or_else(|| numbers(true), |said| Ok(Some(said)))?;
        let (kdf, salt) = said.ok_or(if matches!(server, Server::Own(_)) { Fail::Address } else { Fail::Changed })?;
        let otherwise = |had: &Kept| Kdf::of(had.kdf).is_ok_and(|had| kdf.worse(had)) || lock_of(&had.sync).is_ok_and(|had| *had.salt != *salt.text());
        if !weaker && had.as_ref().is_some_and(otherwise) {
            return Err(Fail::Weaker);
        }
        let device = had.as_ref().and_then(session).map(|session| session.device).or_else(asked::new_device).ok_or(Fail::Broken)?;
        let password = password.taken().ok_or(OVER)?;
        let master = Master::new(&Cng, kdf, salt.text(), &password)?;
        let hash = master.login_hash(&Cng, &password)?;
        let keys = self.turn.key((master, hash)).ok_or(OVER)?;
        Ok(Pending { server, email, salt, kdf, keys, device })
    }

    /// With the password's hash and, if it was asked for, what the second step wants.
    pub fn enter(&self, pending: Box<Pending>, second: Option<(Step, Secret)>) -> Said {
        let made = pending.keys.with(|(_, hash)| {
            Want::Password { email: pending.email.text(), hash, device: &pending.device, second: second.as_ref().map(|(step, code)| (*step, code)) }.of(&pending.server)
        });
        let asked = made.unwrap_or(Err(OVER)).and_then(|request| self.carry(&request, |status, answer| door::token(status, &answer)));
        let step = second.map(|(step, _)| step);
        match (asked, step) {
            (Ok(Entry::In(tokens)), _) => self.finish(&pending, &tokens.access, tokens.refresh.map_or(Way::Over, Way::Refresh)),
            // (The same one again: it wasn't that code.)
            (Ok(Entry::Needs(next)), _) => Said::Needs(next, pending, (step == Some(next)).then_some(Fail::Wrong)),
            (Err(fail), Some(step)) => Said::Needs(step, pending, Some(fail)),
            (Err(fail), None) => Said::No(fail),
        }
    }

    /// In place of the step it is at.
    pub fn api_key(&self, step: Step, pending: Box<Pending>, id: &Secret, secret: &Secret) -> Said {
        let [id, secret] = [id, secret].map(|text| Secret::new(text.text().trim().to_owned()));
        match self.ask(&pending.server, &Want::ApiKey { id: &id, secret: &secret, device: &pending.device }, |status, answer| door::token(status, &answer)) {
            Ok(Entry::In(tokens)) => self.finish(&pending, &tokens.access, Way::ApiKey { id, secret }),
            Ok(Entry::Needs(_)) => Said::Needs(step, pending, Some(Fail::Wrong)),
            Err(fail) => Said::Needs(step, pending, Some(fail)),
        }
    }

    /// Signed in: the vault is brought, opened and kept.
    fn finish(&self, pending: &Pending, access: &Secret, way: Way) -> Said {
        let sign_in = matches!(way, Way::Over);
        let done = || {
            let (revision, sync) = self.bring(&pending.server, access)?;
            let lock = lock_of(&sync)?;
            if (lock.kdf, &*lock.salt) != (pending.kdf, pending.salt.text()) {
                return Err(Fail::Changed);
            }
            let key = pending.keys.with(|(master, _)| master.unlock(&Cng, &lock.wrapped)).ok_or(OVER)??;
            // (Hello's stays, if it is the same key that it opens.)
            let had = self.copy().unwrap_or(None).filter(|had| had.hello.is_some());
            let hello = had.as_ref().filter(|had| Opened::fits(&Cng, had.sync.text(), &key).is_ok()).and_then(|had| had.hello.clone());
            let opened = self.open(&sync, key, None)?;
            if had.is_some() && hello.is_none() {
                self.outside.unname(self.id);
            }
            let (uses, as_of) = (hello.is_some(), now());
            let session = Session { device: pending.device.clone(), revision: Some(revision), way };
            let kept = Kept {
                server: pending.server.clone(),
                email: Secret::new(pending.email.text().to_owned()),
                kdf: pending.kdf.numbers(),
                as_of,
                sync,
                session: Some(session.write()),
                hello,
            };
            // (Not being able to keep it is told, and it is open all the same.)
            let fail = self.keep(|_| Some(kept)).err();
            Ok(Said::Open { opened, as_of, sign_in, hello: uses, known: true, fail })
        };
        done().unwrap_or_else(Said::No)
    }

    /// When it last changed, and all of it. (In that order: what changes in between is brought the next time.)
    fn bring(&self, server: &Server, access: &Secret) -> Result<(i64, Secret), Fail> {
        let revision = self.ask(server, &Want::Revision { access }, |status, answer| door::revision(status, &answer))?;
        Ok((revision, self.ask(server, &Want::Sync { access }, door::sync)?))
    }

    // ---- Opening the copy

    pub fn unlock(&self, password: Secret) -> Said {
        let Ok(Some(kept)) = self.copy() else { return Said::No(Fail::Broken) };
        match lock_of(&kept.sync).and_then(|lock| lock.open(&Cng, &password)) {
            Ok(key) => self.opens(&kept, key, true),
            // It may be the new one, of a password that was changed elsewhere: that ended the session. (With one that goes on, what is wrong isn't sent anywhere.)
            Err(Fail::Wrong) if is_over(&kept) => self.connect(kept.server, &kept.email, password, false),
            Err(fail) => Said::No(fail),
        }
    }

    fn opens(&self, kept: &Kept, key: Key, known: bool) -> Said {
        match self.open(&kept.sync, key, None) {
            Ok(opened) => Said::Open { opened, as_of: kept.as_of, sign_in: is_over(kept), hello: kept.hello.is_some(), known, fail: None },
            Err(fail) => Said::No(fail),
        }
    }

    /// Windows asks the user. The key isn't used here: whether it may be is said by who holds the vault.
    pub fn hello(&self, click: Click) -> Said {
        if let Err(fail) = self.heard() {
            return Said::No(fail);
        }
        let Ok(Some(kept)) = self.copy() else { return Said::No(Fail::Broken) };
        match kept.hello.as_ref().map_or(Err(Refused::Gone), |sealed| self.outside.unseal(self.id, sealed, click)) {
            Ok(key) => self.turn.key(key).map_or(Said::No(OVER), Said::Key),
            Err(Refused::Gone) => self.hello_gone(),
            Err(Refused::Closed | Refused::Unable) => Said::No(Fail::Hello),
        }
    }

    /// With the key that Hello gave.
    pub fn open_with(&self, key: &Safe<Raw>) -> Said {
        let Ok(Some(kept)) = self.copy() else { return Said::No(Fail::Broken) };
        match key.with(|key| Key::back(key)).flatten().filter(|key| Opened::fits(&Cng, kept.sync.text(), key).is_ok()) {
            Some(key) => self.opens(&kept, key, false),
            None => self.hello_gone(),
        }
    }

    fn hello_gone(&self) -> Said {
        _ = self.no_hello();
        Said::HelloGone
    }

    /// The master password once more.
    pub fn check(&self, password: Secret) -> Result<(), Fail> {
        let kept = self.copy()?.ok_or(Fail::Broken)?;
        lock_of(&kept.sync).and_then(|lock| lock.open(&Cng, &password)).map(|_| ())
    }

    pub fn use_hello(&self, opened: &Weak<Opened>, click: Click) -> Said {
        let Ok(sealed) = self.outside.seal(self.id, &|| opened.upgrade()?.key(), click) else { return Said::UsesHello(Err(Fail::Hello)) };
        let kept = self.keep(|kept| kept.map(|kept| Kept { hello: Some(sealed), ..kept }));
        if kept.is_err() {
            self.outside.unname(self.id);
        }
        Said::UsesHello(kept.map(|()| true))
    }

    pub fn no_hello(&self) -> Said {
        let kept = self.keep(|kept| kept.map(|kept| Kept { hello: None, ..kept }));
        self.outside.unname(self.id);
        Said::UsesHello(kept.map(|()| false))
    }

    // ---- Bringing it again

    pub fn sync(&self, opened: &Weak<Opened>) -> Said {
        self.synced(opened, false).unwrap_or_else(Said::NotSynced)
    }

    /// The server doesn't know this one any more: the user has to sign in again.
    fn over(&self) -> Result<(), Fail> {
        self.keep(|kept| {
            kept.map(|kept| {
                let session = session(&kept).map(|session| Session { way: Way::Over, ..session }.write());
                Kept { session, ..kept }
            })
        })
    }

    /// What is kept to ask the server again, and what opens it for a while. None: it doesn't open any more.
    fn tokens(&self, kept: &Kept) -> Result<Option<(Session, Tokens)>, Fail> {
        let over = || self.over().map(|()| None);
        let Some(mut session) = session(kept) else { return over() };
        let entry = match &session.way {
            Way::Over => return Ok(None),
            Way::Refresh(token) => self.ask(&kept.server, &Want::Refresh { token }, |status, answer| door::token(status, &answer)),
            Way::ApiKey { id, secret } => self.ask(&kept.server, &Want::ApiKey { id, secret, device: &session.device }, |status, answer| door::token(status, &answer)),
        };
        let tokens = match entry {
            Ok(Entry::In(tokens)) => tokens,
            Ok(Entry::Needs(_)) | Err(Fail::Wrong) => return over(),
            Err(fail) => return Err(fail),
        };
        let Tokens { access, refresh } = tokens;
        // (Another token in place of the one there was is kept first of all: the old one may not go any more.)
        if let (Way::Refresh(had), Some(new)) = (&session.way, refresh)
            && had.text() != new.text()
        {
            session.way = Way::Refresh(new);
            let written = session.write();
            self.keep(|kept| kept.map(|kept| Kept { session: Some(written), ..kept }))?;
        }
        Ok(Some((session, Tokens { access, refresh: None })))
    }

    /// `whole`: whenever it last changed.
    fn synced(&self, opened: &Weak<Opened>, whole: bool) -> Result<Said, Fail> {
        let Some(kept) = self.copy()? else { return Err(Fail::Broken) };
        let over = || self.over().map(|()| Said::Over);
        let Some((mut session, tokens)) = self.tokens(&kept)? else { return Ok(Said::Over) };
        let as_of = now();
        let revision = match self.ask(&kept.server, &Want::Revision { access: &tokens.access }, |status, answer| door::revision(status, &answer)) {
            Err(Fail::Wrong) => return over(),
            other => other?,
        };
        if session.revision == Some(revision) && !whole {
            self.keep(|kept| kept.map(|kept| Kept { as_of, ..kept }))?;
            return Ok(Said::Synced(None, as_of));
        }
        let sync = self.ask(&kept.server, &Want::Sync { access: &tokens.access }, door::sync)?;
        // (The copy there is opens. Another takes its place only if it will too.)
        let lock = lock_of(&sync)?;
        let had = self.current(opened).ok_or(OVER)?;
        let key = had.key().and_then(|key| Key::back(&key)).ok_or(OVER)?;
        let same = match Opened::fits(&Cng, sync.text(), &key) {
            Ok(()) => true,
            Err(Fail::Wrong) if lock_of(&kept.sync).is_ok_and(|had| had.wrapped != lock.wrapped) => false,
            Err(Fail::Wrong) => return Err(Fail::Changed),
            Err(fail) => return Err(fail),
        };
        let opened = if same { Some(self.open(&sync, key, Some(&had))?) } else { None };
        session.revision = Some(revision);
        let written = session.write();
        self.keep(|had| {
            had.map(|had| Kept {
                // (Numbers that got worse don't take the place of the better ones by themselves: signing in, the user is asked.)
                kdf: if Kdf::of(had.kdf).is_ok_and(|had| lock.kdf.worse(had)) { had.kdf } else { lock.kdf.numbers() },
                as_of,
                sync,
                session: Some(written),
                hello: had.hello.filter(|_| same),
                ..had
            })
        })?;
        if !same {
            self.outside.unname(self.id);
            return Ok(Said::Another);
        }
        Ok(Said::Synced(opened, as_of))
    }

    // ---- Changing something in it

    /// One thing the user asked for, sent once. `before`: what there was before a new one of which it was never known whether it got there: it is looked for first.
    ///
    /// **Nothing is sent twice by itself.** With no answer the vault is brought whole, and what it says is what happened.
    pub fn write(&self, opened: &Weak<Opened>, what: &Safe<Write>, before: Option<Vec<Id>>) -> Said {
        let mut after = None;
        let (proof, new) = what.with(|what| (proof(what), what.of().is_none())).unwrap_or_default();
        match self.written(opened, what, before, &mut after) {
            Ok(done) => Said::Wrote { opened: after, done, proof, new },
            Err(other) => *other,
        }
    }

    /// Err: something else that came of it, that isn't only of what was asked. `new`: the vault as it is after it, also where it failed.
    fn written(&self, opened: &Weak<Opened>, what: &Safe<Write>, before: Option<Vec<Id>>, new: &mut Option<Arc<Opened>>) -> Result<Result<Id, Fail>, Box<Said>> {
        // Of what fails before anything is sent, or with a no, there is nothing more to do.
        macro_rules! or_no {
            ($what:expr) => {
                match $what {
                    Ok(is) => is,
                    Err(fail) => return Ok(Err(fail)),
                }
            };
        }
        let mut known = or_no!(self.current(opened).ok_or(OVER)).ids();
        if let Some(before) = before {
            known = before;
            or_no!(self.settled(opened, new)?);
            if let Some(id) = new.as_ref().and_then(|new| what.with(|what| new.there(what, &known))).flatten() {
                return Ok(Ok(id));
            }
        }
        let kept = or_no!(self.copy().and_then(|kept| kept.ok_or(Fail::Broken)));
        let Some((_, Tokens { access, .. })) = or_no!(self.tokens(&kept)) else { return Ok(Err(Fail::SignIn)) };
        let now = Duration::from_secs(now());
        // The item as it is there now, and not as it was here.
        let looks = or_no!(what.with(|what| what.looks().cloned()).ok_or(OVER));
        let mut fresh = String::new();
        if let Some(id) = &looks {
            match self.ask(&kept.server, &Want::Item { access: &access, id }, |status, answer| door::item(status, &answer).map(str::to_owned)) {
                Ok(item) => fresh = item,
                Err(Fail::Gone) => {
                    *new = self.changed(opened, |sync| write::without(sync, id)).or(new.take());
                    return Ok(Err(Fail::Gone));
                }
                Err(fail) => return Ok(Err(self.no(fail))),
            }
        }
        let request = {
            let Some(opened) = new.clone().or_else(|| self.current(opened)) else { return Ok(Err(OVER)) };
            let made = what.with(|what| {
                let sent = opened.sent(what, &fresh, now)?;
                sent.map(|sent| Want::Write { access: &access, write: what, sent: &sent }.of(&kept.server)).transpose()
            });
            made.unwrap_or(Err(OVER))
        };
        // (What was read is what there is, whatever comes of it.)
        let request = match request {
            Ok(Some(request)) => request,
            other => {
                if looks.is_some() {
                    *new = self.changed(opened, |sync| write::seen(sync, &fresh)).or(new.take());
                }
                return Ok(other.and(looks.ok_or(Fail::Broken)));
            }
        };
        // From here on it may be there, whatever is heard of it.
        or_no!(self.on());
        let (status, answer) = self.outside.carry(&request).unwrap_or_default();
        let meant = match status {
            0 => Err(Fail::Offline),
            _ => what.with(|what| door::written(status, &answer, what).map(str::to_owned)).unwrap_or(Err(OVER)),
        };
        let done = match meant {
            Ok(answer) => {
                let mut of = None;
                let after = self.changed(opened, |sync| {
                    let (sync, id) = what.with(|what| write::done(sync, what, &answer, now)).flatten()?;
                    of = Some(id);
                    Some(sync)
                });
                after.zip(of)
            }
            Err(Fail::Offline) => None,
            Err(fail) => {
                // (Changed or gone since it was read, a moment ago: what there is now is brought.)
                if matches!(fail, Fail::Conflict | Fail::Gone) {
                    _ = self.settled(opened, new)?;
                }
                return Ok(Err(self.no(fail)));
            }
        };
        if let Some((after, id)) = done {
            let same = what.with(|what| !matches!(what, Write::Save(_)) || after.there(what, &known).is_some());
            *new = Some(after);
            // (The server has something else than what was sent. It is kept as it is, and it is said.)
            return Ok(if same == Some(false) { Err(Fail::Changed) } else { Ok(id) });
        }
        match self.settled(opened, new)? {
            Ok(()) => Ok(new.as_ref().and_then(|new| what.with(|what| new.there(what, &known))).flatten().ok_or(Fail::Offline)),
            Err(_) => Ok(Err(Fail::Unsure)),
        }
    }

    /// (The session went while it was being used: it is over for all the rest too.)
    fn no(&self, fail: Fail) -> Fail {
        if fail == Fail::SignIn {
            _ = self.over();
        }
        fail
    }

    /// The vault brought whole: what is there is what counts.
    fn settled(&self, opened: &Weak<Opened>, new: &mut Option<Arc<Opened>>) -> Result<Result<(), Fail>, Box<Said>> {
        match self.synced(opened, true) {
            Ok(Said::Synced(Some(opened), _)) => {
                *new = Some(opened);
                Ok(Ok(()))
            }
            Ok(Said::Over) => Ok(Err(Fail::SignIn)),
            Ok(other) => Err(Box::new(other)),
            Err(fail) => Ok(Err(fail)),
        }
    }

    /// The copy with that changed in it, open; and what is there isn't taken for the last there is, so that the next time it is brought whole. None: it can't be done.
    fn changed(&self, opened: &Weak<Opened>, change: impl FnOnce(&str) -> Option<String>) -> Option<Arc<Opened>> {
        let had = self.current(opened)?;
        let key = had.key().and_then(|key| Key::back(&key))?;
        let mut new = None;
        // (Not being able to write it down doesn't undo what the server did: it is open so, and it is brought again.)
        _ = self.keep(|kept| {
            let kept = kept?;
            let sync = Secret::new(change(kept.sync.text())?);
            new = Some(self.open(&sync, key, Some(&had)).ok()?);
            let session = session(&kept).map(|session| Session { revision: None, ..session }.write());
            Some(Kept { sync, session, ..kept })
        });
        new
    }

    /// Nothing of it is left. (What was being asked of it is over: it writes nothing any more.)
    pub fn forget(&self) -> Said {
        let gone = {
            let _alone = held(&self.turn.watch.disk);
            let gone = vault_file::forget(&self.dir).is_ok();
            // (The folder they are all in, with the last one.)
            _ = self.dir.parent().map(std::fs::remove_dir);
            gone
        };
        Said::Forgotten(self.outside.unname(self.id) && gone)
    }
}

fn is_over(kept: &Kept) -> bool {
    session(kept).is_none_or(|session| matches!(session.way, Way::Over))
}
