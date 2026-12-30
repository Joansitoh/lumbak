//! The mail locked with Windows Hello, if the user wants it.
//!
//! What opens the mailboxes is kept in Windows' vault, which any program of the same user can read. With the lock on, all of it is there sealed with one key
//! of ours, and that key only as Hello seals it (`crate::hello`): it takes the user's face, finger or PIN to have it back. While the mail is open the key is in memory, so
//! that what is renewed or added is sealed too; it goes as the mail is locked, or with the program.
//!
//! **What it is good for, and what not**: whoever reads Windows' vault, the disk or a backup has nothing. A program that is already running as the user while the mail
//! is open could still read lumbak's memory: nothing that runs as the same user can be kept from that.
use super::{Mailbox, Secret, microsoft, name};
use crate::hello::{self, Click, Refused};
use crate::{cng, vault};
use lumbak_core::lumbi::wire::base64;
use lumbak_core::mail::header;
use lumbak_core::vault::ciphers::Raw;
use lumbak_core::vault::lock::Real;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Where the key is in Windows' vault, sealed. (No provider is called so.)
const LOCK: &str = "mail-lock";
/// What a secret that is sealed begins with: no password of a server's does, nor any token.
const SEALED: &str = "lumbak-sealed:";
const LONG: usize = 64;

/// How what is written goes, and what opens what is read.
#[derive(Default)]
struct Safe {
    /// None: it isn't known yet whether there is a lock.
    on: Option<bool>,
    key: Option<Raw>,
}

static SAFE: Mutex<Safe> = Mutex::new(Safe { on: None, key: None });

fn safe() -> MutexGuard<'static, Safe> {
    let mut safe = SAFE.lock().unwrap_or_else(PoisonError::into_inner);
    safe.on.get_or_insert_with(|| vault::key(LOCK).is_some());
    safe
}

impl Safe {
    /// As it is to be kept. None: it is locked, and nothing can be sealed.
    fn seals(&self, name: &str, secret: &str) -> Option<Secret> {
        if self.on != Some(true) {
            return Some(Secret::new(secret.into()));
        }
        let sealed = hello::shut(self.key.as_ref()?, name, secret.as_bytes())?;
        Some(Secret::new(format!("{SEALED}{}", base64(&sealed))))
    }

    /// What was kept so. None: it is locked, or it was sealed with another key. (One that isn't sealed is what it is.)
    fn opens(&self, name: &str, kept: Secret) -> Option<Secret> {
        let Some(sealed) = kept.text().strip_prefix(SEALED) else { return Some(kept) };
        hello::unshut(self.key.as_ref()?, name, &header::base64(sealed.as_bytes()))?.text()
    }
}

pub(super) fn seals(name: &str, secret: &str) -> Option<Secret> { safe().seals(name, secret) }
pub(super) fn opens(name: &str, kept: Secret) -> Option<Secret> { safe().opens(name, kept) }

/// The lock is on. (It reads Windows' vault the first time.)
pub fn is_on() -> bool { safe().on == Some(true) }

/// All that is kept of those is written again, as it goes now. False: some couldn't be.
fn again(boxes: &[Mailbox]) -> bool {
    boxes.iter().fold(true, |all, of| {
        let done = if of.is_microsoft() { microsoft::again(of) } else { vault::key(&name(of)).is_none_or(|_| super::key(of).is_some_and(|password| super::keep(of, &password))) };
        all && done
    })
}

/// From now on the mail opens with Windows Hello, and it is open. **Only right after a click of the user's**; blocks until they answer.
pub fn start(real: &Real, boxes: &[Mailbox], click: Click) -> Result<(), Refused> {
    let mut key = Raw::new(vec![0; LONG]);
    if !cng::random(key.whole()) {
        return Err(Refused::Unable);
    }
    let sealed = hello::start(real, hello::MAIL, &|| Some(Raw::new(key.to_vec())), click)?;
    if vault::keep(LOCK, &base64(&sealed)).is_err() {
        hello::forget(real, hello::MAIL);
        return Err(Refused::Unable);
    }
    *safe() = Safe { on: Some(true), key: Some(key) };
    // (One that couldn't be written is as it was, and is tried again each time the mail is opened.)
    again(boxes);
    Ok(())
}

/// The mail is opened, the same way.
pub fn open(real: &Real, boxes: &[Mailbox], click: Click) -> Result<(), Refused> {
    let sealed = vault::key(LOCK).ok_or(Refused::Gone)?;
    let key = hello::open(real, hello::MAIL, &header::base64(sealed.as_bytes()), click)?;
    *safe() = Safe { on: Some(true), key: Some(key) };
    again(boxes);
    Ok(())
}

/// It is locked again: nothing that opens a mailbox is left in memory here.
pub fn shut() {
    safe().key = None;
    microsoft::let_go();
}

/// The lock is taken off, with the mail open. False: something couldn't be written as it was before, and it stays.
pub fn stop(real: &Real, boxes: &[Mailbox]) -> bool {
    if safe().key.is_none() {
        return !is_on();
    }
    // (Each is still opened with the key, and written without.)
    safe().on = Some(false);
    if !again(boxes) || vault::forget(LOCK).is_err() {
        safe().on = Some(true);
        again(boxes);
        return false;
    }
    safe().key = None;
    hello::forget(real, hello::MAIL);
    true
}

/// Hello can't open it any more: the lock goes with all it had sealed, and the user signs in to each mailbox again.
pub fn lose(real: &Real, boxes: &[Mailbox]) -> bool {
    let gone = boxes.iter().fold(true, |gone, of| super::forget(of) && gone) && vault::forget(LOCK).is_ok();
    if gone {
        *safe() = Safe { on: Some(false), key: None };
        hello::forget(real, hello::MAIL);
    }
    gone
}

/// (With a safe of its own: neither Windows' vault nor Hello is asked for anything.)
#[cfg(test)]
mod tests {
    use super::*;

    fn with(on: bool, key: Option<u8>) -> Safe { Safe { on: Some(on), key: key.map(|b| Raw::new(vec![b; LONG])) } }

    #[test]
    fn what_is_kept_is_only_opened_with_its_key() {
        let open = with(true, Some(7));
        let kept = open.seals("mail:a@example.com", "a password").unwrap();
        assert!(kept.text().starts_with(SEALED) && !kept.text().contains("password"));
        let text = |safe: &Safe, name: &str| safe.opens(name, Secret::new(kept.text().into())).map(|s| s.text().to_string());
        assert_eq!(text(&open, "mail:a@example.com").as_deref(), Some("a password"));
        assert_eq!(text(&open, "mail:b@example.com"), None, "of another mailbox");
        assert_eq!(text(&with(true, Some(8)), "mail:a@example.com"), None, "with another key");
        assert_eq!(text(&with(true, None), "mail:a@example.com"), None, "locked");
        // As the lock is taken off, the key still opens.
        assert_eq!(text(&with(false, Some(7)), "mail:a@example.com").as_deref(), Some("a password"));
        // No two are alike, though they say the same.
        assert!(open.seals("mail:a@example.com", "a password").unwrap().text() != kept.text());
    }

    #[test]
    fn locked_nothing_is_kept_in_the_clear() {
        assert!(with(true, None).seals("mail:a@example.com", "a password").is_none());
        assert_eq!(with(false, None).seals("mail:a@example.com", "a password").unwrap().text(), "a password");
    }

    #[test]
    fn what_was_never_sealed_is_as_it_was() {
        assert_eq!(with(true, None).opens("mail:a@example.com", Secret::new("a password".into())).unwrap().text(), "a password");
    }
}
