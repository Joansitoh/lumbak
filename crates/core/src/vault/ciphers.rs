//! What a vault asks of the system's cryptography. This crate has no Windows in it: `lumbak_platform::cng::Cng` is who answers.
//! All that comes out of it is wiped when let go of.
use super::{Secret, wipe};
use std::ops::Deref;

/// Bytes that are nobody's business: a key, or what one opened. (With no `Debug` and no `Clone`.)
#[derive(Default)]
pub struct Raw(Vec<u8>);

impl Raw {
    /// It takes them as they are, with no copy. (They must have had room from the start: what grows leaves a copy behind.)
    pub fn new(bytes: Vec<u8>) -> Raw {
        Raw(bytes)
    }

    /// More of them. (Into the room it was made with.)
    pub fn add(&mut self, more: &[u8]) {
        debug_assert!(self.0.len() + more.len() <= self.0.capacity());
        self.0.extend_from_slice(more);
    }

    /// More of them, with no room made for them before: what it moves from is wiped.
    pub fn grow(&mut self, more: &[u8]) {
        let long = self.0.len() + more.len();
        if long > self.0.capacity() {
            let mut other = Vec::with_capacity(long.max(self.0.capacity() * 2));
            other.extend_from_slice(&self.0);
            wipe(&mut std::mem::replace(&mut self.0, other));
        }
        self.0.extend_from_slice(more);
    }

    /// All of them, to be written over.
    pub fn whole(&mut self) -> &mut [u8] {
        &mut self.0
    }

    /// Only the first `long` are left.
    pub fn cut(&mut self, long: usize) {
        if let Some(rest) = self.0.get_mut(long..) {
            wipe(rest);
            self.0.truncate(long);
        }
    }

    /// The same bytes, if they are text.
    pub fn text(mut self) -> Option<Secret> {
        match String::from_utf8(std::mem::take(&mut self.0)) {
            Ok(text) => Some(Secret::new(text)),
            Err(not) => {
                wipe(&mut not.into_bytes());
                None
            }
        }
    }

    /// The same bytes as any others, that nobody wipes: for what turned out to be no secret.
    pub fn bare(mut self) -> Vec<u8> {
        std::mem::take(&mut self.0)
    }

    fn clear(&mut self) {
        wipe(&mut self.0);
        self.0.clear();
    }
}

impl Deref for Raw {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        self.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hash {
    Sha1,
    Sha256,
    Sha512,
}

/// None, of any of them: the sizes aren't the cipher's, it isn't what was sealed, or the system wouldn't.
pub trait Ciphers: Sync {
    fn sha256(&self, of: &[u8]) -> Option<[u8; 32]>;
    /// As long as the hash.
    fn hmac(&self, hash: Hash, key: &[u8], of: &[u8]) -> Option<Raw>;
    /// PBKDF2 with HMAC-SHA-256: 32 bytes.
    fn pbkdf2(&self, password: &[u8], salt: &[u8], rounds: u32) -> Option<Raw>;
    /// HKDF-Expand with SHA-256: 32 bytes.
    fn expand(&self, key: &[u8], info: &[u8]) -> Option<Raw>;
    /// AES-256-CBC with PKCS #7. **It checks nothing**: whoever calls it has looked at the MAC before.
    fn cbc(&self, key: &[u8], iv: &[u8], sealed: &[u8]) -> Option<Raw>;
    /// AES-256-GCM, with its tag at the end of `sealed`.
    fn gcm(&self, key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Option<Raw>;
    /// XAES-256-GCM, the same with a nonce of 24 bytes.
    fn xaes(&self, key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Option<Raw>;
    /// RSA-OAEP, with a private key in PKCS #8.
    fn oaep(&self, hash: Hash, private: &[u8], sealed: &[u8]) -> Option<Raw>;
    /// Filled with what nobody can guess, another each time. False: there is none, and nothing is to be sealed.
    fn random(&self, _: &mut [u8]) -> bool {
        false
    }
    /// The way back of [`Ciphers::cbc`]. **It signs nothing**: whoever calls it does.
    fn cbc_seals(&self, _key: &[u8], _iv: &[u8], _plain: &[u8]) -> Option<Vec<u8>> {
        None
    }
    /// Those bytes aren't to be written in the page file, if the system will have it so.
    fn stays(&self, _: &[u8]) {}
}

/// Whether they are the same, in as long whatever they have. (How long they are is no secret.)
pub fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && std::hint::black_box(a.iter().zip(b).fold(0, |not, (a, b)| std::hint::black_box(not | (a ^ b)))) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_let_go_of_is_wiped_first() {
        let mut raw = Raw::new(b"a made up key".to_vec());
        let (at, long) = (raw.0.as_ptr(), raw.0.len());
        raw.clear();
        // (The memory is still ours: it was emptied, not given back.)
        assert!(raw.0.capacity() >= long && raw.0.as_ptr() == at);
        assert_eq!(unsafe { std::slice::from_raw_parts(at, long) }, vec![0; long]);
    }

    #[test]
    fn what_grows_is_all_there() {
        let (mut raw, all) = (Raw::default(), (0..=255).collect::<Vec<u8>>());
        all.chunks(7).for_each(|part| raw.grow(part));
        assert!(raw[..] == all[..]);
    }

    #[test]
    fn what_is_cut_off_is_wiped() {
        let mut raw = Raw::new(b"key and padding".to_vec());
        let at = raw.0.as_ptr();
        raw.cut(3);
        raw.cut(9);
        assert_eq!((&raw[..], unsafe { std::slice::from_raw_parts(at.add(3), 12) }), (&b"key"[..], &[0; 12][..]));
    }

    /// Rule 4. If one of them could be printed, there would be two `f` to choose from, and this wouldn't compile.
    #[test]
    fn nothing_that_is_secret_can_be_printed() {
        trait Printed<How> {
            fn f() {}
        }
        struct Debugs;
        struct Displays;
        impl<T> Printed<()> for T {}
        impl<T: std::fmt::Debug> Printed<Debugs> for T {}
        impl<T: std::fmt::Display> Printed<Displays> for T {}
        macro_rules! none { ($($what:ty),*) => { $(<$what as Printed<_>>::f();)* } }
        use crate::vault::{Entry, bitwarden, cbor, company, door, draft, item, totp, write};
        none!(Raw, Secret, Entry, bitwarden::Master, bitwarden::Lock, bitwarden::Key, item::Opened, totp::Codes, totp::Now, cbor::Cbor, cbor::Sealed, cbor::Plain, crate::json::Json, draft::Draft, draft::Line, draft::Site, draft::Own, write::Write, write::Sent, company::Trip, door::Request, door::Tokens, door::Session);
    }

    #[test]
    fn only_what_is_all_the_same_is_the_same() {
        assert!(same(b"", b"") && same(b"abc", b"abc") && !same(b"abc", b"abcd") && !same(b"abc", b"xbc") && !same(b"abc", b"abx"));
    }

    #[test]
    fn what_is_no_text_is_no_secret() {
        assert!(Raw::new(vec![0xff, 0xfe]).text().is_none());
        assert!(Raw::new("ñ".into()).text().is_some_and(|t| t.text() == "ñ"));
    }
}
