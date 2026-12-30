//! Microsoft's mailboxes: the user signs in on Microsoft's page, in their own browser ([`sign`]), and what is kept in Windows' vault is not a password
//! but a token, which gets others that open the mailbox for an hour or so ([`token`]). Those are only in memory. What is asked and what is answered are
//! `lumbak_core::mail::oauth`'s.
//!
//! **Asked of nobody but `login.microsoftonline.com`**, and the tokens go there and to the mail server. While somebody signs in there is a port open, only to this
//! PC, which goes with its thread; otherwise nothing runs here but what a reading asks for.
use super::{WITHIN, lock, name};
use crate::back::Port;
use crate::{cng, http, vault, wins};
use lumbak_core::mail::oauth::{self, Tokens, Trip};
use lumbak_core::mail::{Fail, Mailbox, Secret};
use lumbak_core::vault::ciphers::Raw;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// How long the user has for it.
const SIGNS: Duration = Duration::from_secs(5 * 60);
/// More than an answer with tokens has.
const ANSWER: usize = 64 << 10;
/// A token is renewed so long before it ends.
const EARLY: Duration = Duration::from_secs(5 * 60);

/// The user signs in to that mailbox on Microsoft's page, which opens in their browser: what it gives, to be tried and kept. `left`: nobody waits for it any more.
/// `tells`: what the browser says at the end, if it went well and if it didn't.
pub fn sign(of: &Mailbox, left: &AtomicBool, tells: [&str; 2]) -> Result<Secret, Fail> {
    let client = oauth::client().filter(|_| of.is_microsoft()).ok_or(Fail::Microsoft)?;
    let port = Port::any().ok_or(Fail::Unexpected)?;
    let trip = Trip::new(port.number, cng::random).ok_or(Fail::Unexpected)?;
    wins::launch(&trip.page(client, of.address(), cng::sha256).ok_or(Fail::Unexpected)?);
    let code = port.waits(|said| trip.hears(said), || !left.load(Relaxed), SIGNS, tells).unwrap_or(Err(Fail::SignIn));
    drop(port);
    let tokens = asked(&trip.asks(client, &code?))?;
    Ok(oauth::given(&tokens.access, tokens.refresh.as_ref().ok_or(Fail::Unexpected)?))
}

/// Microsoft is asked for tokens, and for nothing else.
fn asked(body: &Secret) -> Result<Tokens, Fail> {
    let headers = [("Content-Type", "application/x-www-form-urlencoded"), ("Accept", "application/json")];
    let (status, said) = http::said("POST", oauth::TOKEN, &headers, Some(body.text()), ANSWER, WITHIN).map_err(|why| if why == http::Fail::Unreachable { Fail::Offline } else { Fail::Unexpected })?;
    oauth::answer(status, &said)
}

// ---- The tokens of the mailboxes there are

/// What opens a mailbox, until then.
struct Held {
    address: String,
    access: Secret,
    until: Instant,
}

/// Whoever has it may look at the tokens in memory and at those in the vault, and changes both. (Never for longer than that: the bars ask for it too.)
static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());
/// And whoever has this one asks for a new one.
// ponytail: one renewal at a time for all the mailboxes together, so one that takes its 30 s holds the others'. One for each, if it is felt.
static RENEWS: Mutex<()> = Mutex::new(());

fn held() -> MutexGuard<'static, Vec<Held>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What opens that mailbox now, and whether it is new: another is asked for if the one there was is ending, or is the one that was `refused`.
pub(super) fn token(of: &Mailbox, refused: Option<&Secret>) -> Result<(Secret, bool), Fail> {
    let client = oauth::client().ok_or(Fail::Microsoft)?;
    let _one = RENEWS.lock().unwrap_or_else(PoisonError::into_inner);
    let good = |one: &&Held| of.is(&one.address) && one.until > Instant::now() && refused.is_none_or(|refused| refused.text() != one.access.text());
    if let Some(one) = held().iter().find(good) {
        return Ok((Secret::new(one.access.text().into()), false));
    }
    let was = kept(of).ok_or(Fail::SignIn)?;
    let new = asked(&oauth::renews(client, &was))?;
    let mut held = held();
    // (Taken away or signed in to again meanwhile, what it has now isn't this one's to change.)
    if kept(of).is_some_and(|now| now.text() == was.text()) {
        if let Some(refresh) = new.refresh.as_ref().filter(|refresh| refresh.text() != was.text()) {
            // (Not kept, the one before still is, and is good for its time.)
            _ = write(of, refresh.text());
        }
        held.retain(|one| !of.is(&one.address));
        held.push(Held { address: of.address().into(), access: Secret::new(new.access.text().into()), until: Instant::now() + new.lasts.saturating_sub(EARLY) });
    }
    Ok((new.access, true))
}

pub(super) fn keep(of: &Mailbox, refresh: &str) -> bool {
    let mut held = held();
    held.retain(|one| !of.is(&one.address));
    write(of, refresh)
}

pub(super) fn forget(of: &Mailbox) -> bool {
    let mut held = held();
    held.retain(|one| !of.is(&one.address));
    (0..ENTRIES).fold(true, |gone, n| vault::forget(&entry(of, n)).is_ok() && gone)
}

// ---- In Windows' vault

/// The most that Windows keeps in an entry (CRED_MAX_CREDENTIAL_BLOB_SIZE): the token of a company's account may be longer, and goes in several. And how
/// many of them: more than the longest token that is taken.
const ENTRY: usize = 5 * 512;
const ENTRIES: usize = 10;

/// The first is where a password would be. (No address has a colon.)
fn entry(of: &Mailbox, n: usize) -> String {
    if n == 0 { name(of) } else { format!("{}:{}", name(of), n + 1) }
}

fn kept(of: &Mailbox) -> Option<Secret> {
    whole(of).and_then(|kept| lock::opens(&name(of), kept)).and_then(|kept| oauth::from_vault(kept.text()))
}

fn whole(of: &Mailbox) -> Option<Secret> { joined(|n| vault::key(&entry(of, n)).map(Secret::new)) }

/// What is kept of it is written again, sealed or not as it goes now. False: it couldn't be.
pub(super) fn again(of: &Mailbox) -> bool {
    let _held = held();
    whole(of).is_none() || kept(of).is_some_and(|refresh| write(of, refresh.text()))
}

/// Nothing of any is left in memory.
pub(super) fn let_go() { held().clear(); }

/// In place of what there was, of which nothing is left behind.
fn write(of: &Mailbox, refresh: &str) -> bool {
    let Some(whole) = lock::seals(&name(of), oauth::to_vault(refresh).text()) else { return false };
    let parts = parts(whole.text());
    let written = parts.len() <= ENTRIES && parts.iter().enumerate().all(|(n, part)| vault::keep(&entry(of, n), part).is_ok());
    (parts.len()..ENTRIES).for_each(|n| _ = vault::forget(&entry(of, n)));
    written
}

/// (All of them plain letters, so any place is good to cut at.)
fn parts(text: &str) -> Vec<&str> {
    text.as_bytes().chunks(ENTRY).filter_map(|part| std::str::from_utf8(part).ok()).collect()
}

/// They end at the first that isn't full.
fn joined(read: impl Fn(usize) -> Option<Secret>) -> Option<Secret> {
    let mut all = Raw::default();
    for part in (0..ENTRIES).map_while(read) {
        all.grow(part.text().as_bytes());
        if part.text().len() < ENTRY {
            break;
        }
    }
    all.text().filter(|all| !all.text().is_empty())
}

/// (Nobody is asked, no browser opens and the vault isn't looked at.)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_verifier_goes_as_its_sha_256() {
        // RFC 7636, appendix B.
        let bytes = [116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212, 37, 77, 105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121];
        let random = |out: &mut [u8]| {
            out.copy_from_slice(&bytes);
            true
        };
        let page = Trip::new(1, random).unwrap().page("made-up", "a@example.com", cng::sha256).unwrap();
        assert!(page.contains("&code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM&"));
    }

    #[test]
    fn a_long_token_goes_in_several_entries_and_comes_back() {
        for long in [1, 900, ENTRY - 12, ENTRY - 11, ENTRY - 10, 6000, 16 << 10] {
            let whole = oauth::to_vault(&"t".repeat(long));
            let parts = parts(whole.text());
            assert!(parts.len() <= ENTRIES && parts.iter().all(|part| (1..=ENTRY).contains(&part.len())));
            let back = joined(|n| parts.get(n).map(|part| Secret::new((*part).into()))).unwrap();
            let back = oauth::from_vault(back.text()).unwrap();
            assert_eq!(back.text().len(), long);
        }
        // What is no token isn't taken for one.
        assert!(joined(|_| None).is_none() && joined(|n| (n == 0).then(|| Secret::new("a password".into()))).is_some_and(|kept| oauth::from_vault(kept.text()).is_none()));
    }

    #[test]
    fn each_entry_has_its_name() {
        let of = Mailbox::of("a@example.com", "mail.example.com").unwrap();
        assert_eq!([0, 1, 7].map(|n| entry(&of, n)), ["mail:a@example.com", "mail:a@example.com:2", "mail:a@example.com:8"]);
    }
}
