//! Asking the providers of AI how much is used: by the sign-in a program of theirs keeps on this PC, or by the key the
//! user gave. Which there are, where each keeps its sign-in and how it is asked is `lumbak_core::ai`'s table; here are the
//! files, the vault and the network.
//!
//! **Read only.** The sign-ins are other programs' and open the user's accounts: they are read, and never written, moved nor
//! renewed. What is read goes to the provider's own address for this and nowhere else, neither to a log: what fails is
//! said by its kind (`Fail`), with nothing of what was read. No program is run to ask, but Claude's (`crate::claude`) and, for the
//! accounts that are signed in to from here, Antigravity's (`crate::antigravity`).
//!
//! Everything here blocks: on a thread of its own.
use crate::claude::{Ended, Program, Stop};
use crate::{antigravity, claude, http, vault, vscdb};
use lumbak_core::ai::{self, Account, Ai, Call, Fail, Key, Net, Place, Sign, Usage};
use lumbak_core::json::Json;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};

/// The answers are some hundreds of bytes.
const ANSWER: usize = 1 << 20;
const WITHIN: Duration = Duration::from_secs(20);
/// And the files, some thousands.
const FILE: u64 = 8 << 20;

/// The PC, as far as this looks at it. (The tests have one of their own.)
struct Pc<'a> {
    variable: &'a dyn Fn(&str) -> Option<OsString>,
    vault: &'a dyn Fn(&str) -> Option<(String, String)>,
}

const THIS: Pc = Pc { variable: &|name| std::env::var_os(name), vault: &vault::read };

impl Pc<'_> {
    fn folder(&self, variable: &str, or: &str) -> PathBuf {
        let of = |name: &str| (self.variable)(name).filter(|folder| !folder.is_empty()).map(PathBuf::from);
        of(variable).unwrap_or_else(|| of("USERPROFILE").unwrap_or_default().join(or))
    }

    /// What is kept there. None: nothing is, or not where it is looked for. Err: it can't be read now.
    fn read(&self, place: &Place) -> Result<Option<String>, Fail> {
        let roaming = || self.folder("APPDATA", "AppData/Roaming");
        match *place {
            Place::File(variable, or, file) => read(&self.folder(variable, or).join(file)),
            Place::Vscode(app, key) => Ok(vscdb::get(&roaming().join(app).join("User/globalStorage/state.vscdb"), key)),
            Place::Vault(name) => Ok((self.vault)(name).map(|(user, secret)| format!("{user} {secret}"))),
            Place::Newest(folders, file) => {
                let all = folders.iter().flat_map(|of| fs::read_dir(roaming().join(of))).flatten().flatten().map(|folder| folder.path().join(file));
                let newest = all.filter_map(|file| Some((file.metadata().ok()?.modified().ok()?, file))).max();
                newest.map_or(Ok(None), |(_, file)| read(&file))
            }
        }
    }

    /// Whose the sign-in is, and what the provider is asked with.
    fn sign_in(&self, ai: Ai, now: i64) -> (Account, Result<Key, Fail>) {
        match &ai.source().sign {
            Sign::App { places, read, .. } => match places.iter().map(|place| self.read(place)).collect::<Result<Vec<_>, _>>() {
                Ok(files) => read(&files, now),
                Err(fail) => (Account::default(), Err(fail)),
            },
            Sign::Key { kept, .. } => match self.key(ai, kept) {
                Some(token) => (Account { name: ai::tail(&token), plan: String::new() }, Ok(Key { token, of: None })),
                None => (Account::default(), Err(Fail::SignedOut)),
            },
        }
    }

    /// The key the user gave, or else the one a program of the provider's keeps.
    fn key(&self, ai: Ai, kept: &Option<(Place, [&str; 2])>) -> Option<String> {
        let own = (self.vault)(&vault::ours(&ai.id())).map(|c| c.1);
        own.or_else(|| {
            // (There is one there: it is the first account's.)
            let (place, path) = kept.as_ref().filter(|_| ai.number() == 1)?;
            Json::of(&self.read(place).ok()??)?.at(path)?.text()
        }).filter(|key| ai::pasted(key).is_some())
    }

    fn ask(&self, ai: Ai, net: &Net) -> Usage {
        let (account, key) = self.sign_in(ai, net.now);
        match key.and_then(|key| ai.ask(&key, net)) {
            Ok(limits) => Usage { account, limits, fail: None },
            Err(fail) => Usage::failed(account, fail),
        }
    }
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64)
}

/// Where lumbak keeps the sign-ins that are made from here: before anything else, once.
pub fn keeps_in(data: &Path) {
    claude::keeps_in(data);
    antigravity::keeps_in(data);
}

/// The program that is run for that provider's accounts, on this PC.
pub fn program(ai: Ai) -> Program {
    match ai.is_claude() {
        true => claude::program(),
        // (It isn't asked which it is: for that alone it isn't run.)
        false if antigravity::there() => Program::Ready(String::new()),
        false => Program::Missing,
    }
}

/// Sign in to that account of lumbak's in the user's browser. `opened`: its page gives a code, which is waited for ([`Stop::give`]).
pub fn sign_in(ai: Ai, stop: &Stop, opened: &dyn Fn()) -> Result<Account, Ended> {
    match ai.is_claude() {
        true => claude::sign_in(ai.number(), stop),
        // (Whose it is only the program knows.)
        false => antigravity::sign_in(ai.number(), stop, opened).map(|()| Account::default()),
    }
}

/// That account of lumbak's is signed out, and its folder is gone. False if something of it is left.
pub fn sign_out(ai: Ai) -> bool {
    if ai.is_claude() { claude::sign_out(ai.number()) } else { antigravity::sign_out(ai.number()) }
}

/// Which of the user's accounts Lumbi goes by, where it can only be one of lumbak's.
pub fn lumbis(chosen: &[Ai]) {
    antigravity::lumbis(chosen.iter().find(|ai| ai.ours() && !ai.is_claude()).map(|ai| ai.number()));
}

/// Whose the sign-in on this PC is, or why there is none to ask with. Nobody is asked.
pub fn signed(ai: Ai) -> (Account, Option<Fail>) {
    if ai.is_claude() {
        return claude::signed(ai.number());
    }
    if ai.ours() {
        return (Account::default(), antigravity::signed(ai.number()));
    }
    let (account, key) = THIS.sign_in(ai, now());
    (account, key.err())
}

/// Ask how much of that is used: the PC, and the provider if there is something to ask it with.
pub fn ask(ai: Ai) -> Usage {
    if ai.is_claude() {
        return claude::ask(ai.number());
    }
    if ai.ours() {
        return antigravity::ask(ai.number());
    }
    THIS.ask(ai, &Net { now: now(), ask: &|call: Call| answered(http::ask(call.url, call.headers, call.body, ANSWER, WITHIN)) })
}

/// A file of another program's, whole.
fn read(file: &Path) -> Result<Option<String>, Fail> {
    match fs::metadata(file).and_then(|of| if of.len() > FILE { Err(io::ErrorKind::FileTooLarge.into()) } else { fs::read_to_string(file) }) {
        Ok(text) => Ok(Some(text)),
        Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => Ok(None),
        Err(_) => Err(Fail::Unexpected),
    }
}

fn answered(came: Result<Vec<u8>, http::Fail>) -> Result<String, Fail> {
    let body = came.map_err(|fail| match fail {
        http::Fail::Answer(401 | 403) => Fail::Rejected,
        http::Fail::Answer(429) => Fail::Busy,
        http::Fail::Answer(status) => Fail::Answer(status),
        http::Fail::Unreachable => Fail::Offline,
        http::Fail::Wrong | http::Fail::TooBig => Fail::Unexpected,
    })?;
    String::from_utf8(body).map_err(|_| Fail::Unexpected)
}

/// (All made up, in folders of the tests' own. None asks anything of the network, nor looks at the user's files or vault.)
#[cfg(test)]
mod tests;
