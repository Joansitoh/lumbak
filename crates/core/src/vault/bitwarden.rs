//! Bitwarden's keys, from the master password to the last of them. `docs/PASSWORDS.md` tells how they go.
//!
//! None of this is Bitwarden's code: it is written from what they publish of the format (their security paper, their decision on
//! COSE, the pages of their SDK's interface) and from the RFCs.
//!
//! A string says what it was sealed with, and **isn't believed**: what a key opens is said by the key. So nobody can pass off as a
//! newer key's what was sealed in an older way, nor what has no MAC as what has one.
use super::argon::{Cost, argon2id};
use super::cbor::{self, Content, GCM, Sealed, XAES};
use super::ciphers::{Ciphers, Hash, Raw, same};
use super::{Fail, Secret};
use crate::json::Json;
use crate::lumbi::wire;
use crate::mail::header;

/// No string of a vault is longer. (Notes have 10,000 characters at most, and a whole item is some of them.)
const LONG: usize = 4 << 20;

/// What the master password goes through. Only with numbers that make sense: there is no other way to have one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kdf(Of);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    Pbkdf2 { rounds: u32 },
    /// `memory`: MiB.
    Argon { rounds: u32, memory: u32, lanes: u32 },
}

impl Kdf {
    /// `kind` 0 is PBKDF2 and 1 is Argon2id. Numbers below the floor are a server that wants a hash it can break: refused. And above
    /// the ceiling, one that wants this PC to stop.
    pub fn new(kind: u32, rounds: u32, memory: u32, lanes: u32) -> Result<Kdf, Fail> {
        match kind {
            0 if (5_000..=5_000_000).contains(&rounds) => Ok(Kdf(Of::Pbkdf2 { rounds })),
            1 if (2..=20).contains(&rounds) && (16..=1024).contains(&memory) && (1..=16).contains(&lanes) => Ok(Kdf(Of::Argon { rounds, memory, lanes })),
            _ => Err(Fail::Changed),
        }
    }

    /// Back from [`Kdf::numbers`], and looked at again.
    pub fn of([kind, rounds, memory, lanes]: [u32; 4]) -> Result<Kdf, Fail> {
        Kdf::new(kind, rounds, memory, lanes)
    }

    /// As they are kept: which one, rounds, memory and lanes.
    pub fn numbers(self) -> [u32; 4] {
        match self.0 {
            Of::Pbkdf2 { rounds } => [0, rounds, 0, 0],
            Of::Argon { rounds, memory, lanes } => [1, rounds, memory, lanes],
        }
    }

    /// As the server says it: before signing in (`kdf`, `kdfIterations`…) or in a sync (`kdfType`, `iterations`…).
    pub fn read(json: Json) -> Result<Kdf, Fail> {
        let number = |names: [&str; 2]| names.iter().find_map(|name| json.get(name)?.number()).filter(|n| n.fract() == 0.0 && (0.0..1e9).contains(n)).map(|n| n as u32);
        let must = |names| number(names).ok_or(Fail::Changed);
        Kdf::new(must(["kdfType", "kdf"])?, must(["iterations", "kdfIterations"])?, number(["memory", "kdfMemory"]).unwrap_or(0), number(["parallelism", "kdfParallelism"]).unwrap_or(0))
    }

    /// For an account that is known: whether these are easier to break than those it had. (The user is asked before going on.)
    pub fn worse(self, than: Kdf) -> bool {
        match (self.0, than.0) {
            (Of::Pbkdf2 { rounds }, Of::Pbkdf2 { rounds: had }) => rounds < had,
            (Of::Argon { rounds, memory, .. }, Of::Argon { rounds: r, memory: m, .. }) => memory < m || rounds * memory < r * m,
            (now, _) => matches!(now, Of::Pbkdf2 { .. }),
        }
    }
}

/// What an account's password is mixed with: what the server says and, if it says nothing, its address.
pub fn salt(given: Option<&str>, email: &str) -> String {
    given.filter(|s| !s.is_empty()).map_or_else(|| email.trim().to_lowercase(), str::to_owned)
}

/// What the master password becomes. It takes a while, on purpose: not for the thread that paints.
pub struct Master(Raw);

impl Master {
    pub fn new(with: &dyn Ciphers, kdf: Kdf, salt: &str, password: &Secret) -> Result<Master, Fail> {
        let password = password.text().as_bytes();
        match kdf.0 {
            Of::Pbkdf2 { rounds } => with.pbkdf2(password, salt.as_bytes(), rounds),
            Of::Argon { rounds, memory, lanes } => with.sha256(salt.as_bytes()).and_then(|salt| {
                let mut out = vec![0; 32];
                let done = argon2id(&mut out, password, &salt, Cost { memory: memory * 1024, rounds, lanes });
                let out = Raw::new(out);
                done.then_some(out)
            }),
        }
        .map(Master)
        .ok_or(Fail::Broken)
    }

    /// What signs in, in place of the password: the one thing of it that is ever sent.
    pub fn login_hash(&self, with: &dyn Ciphers, password: &Secret) -> Result<Secret, Fail> {
        with.pbkdf2(&self.0, password.text().as_bytes(), 1).map(|hash| Secret::new(wire::base64(&hash))).ok_or(Fail::Broken)
    }

    /// The account's own key. `Fail::Wrong`: it isn't that password.
    pub fn unlock(&self, with: &dyn Ciphers, wrapped: &str) -> Result<Key, Fail> {
        let half = |info| with.expand(&self.0, info).ok_or(Fail::Broken);
        Key::old(&[&half(b"enc")?, &half(b"mac")?])?.key(with, wrapped)
    }
}

/// What opens a vault with the master password: the server says it in every sync, so the copy on this PC opens with no network.
/// (With no `Debug`: the salt is whose it is.)
#[derive(Clone)]
pub struct Lock {
    pub kdf: Kdf,
    pub salt: String,
    pub wrapped: String,
}

impl Lock {
    /// `Fail::NoPassword`: an account with no master password.
    pub fn read(sync: Json) -> Result<Lock, Fail> {
        let said = sync.get("userDecryption").ok_or(Fail::Changed)?.get("masterPasswordUnlock").filter(|s| !s.is_null()).ok_or(Fail::NoPassword)?;
        let text = |name: &str| said.get(name).and_then(Json::text);
        Ok(Lock {
            kdf: Kdf::read(said.get("kdf").ok_or(Fail::Changed)?)?,
            salt: salt(text("salt").as_deref(), &sync.at(&["profile", "email"]).and_then(Json::text).unwrap_or_default()),
            wrapped: text("masterKeyEncryptedUserKey").ok_or(Fail::Changed)?,
        })
    }

    pub fn open(&self, with: &dyn Ciphers, password: &Secret) -> Result<Key, Fail> {
        Master::new(with, self.kdf, &self.salt, password)?.unlock(with, &self.wrapped)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// AES-256-CBC with HMAC-SHA-256: the cipher's 32 bytes, and the MAC's.
    Old,
    Xaes,
    /// For one item and no more.
    Gcm,
}

/// A key: the user's, an organisation's or an item's. (With no `Debug` nor `Clone`; and wiped when it goes, by its [`Raw`].)
pub struct Key {
    way: Way,
    /// What it is called, of those that have a name.
    id: Option<[u8; 16]>,
    raw: Raw,
}

impl Key {
    fn old(parts: &[&[u8]]) -> Result<Key, Fail> {
        let raw = Raw::new(parts.concat());
        if raw.len() == 64 { Ok(Key { way: Way::Old, id: None, raw }) } else { Err(Fail::Broken) }
    }

    fn cose(bytes: &[u8]) -> Result<Key, Fail> {
        let cbor::Plain { how, id, raw } = cbor::key(bytes).ok_or(Fail::Broken)?;
        let way = match how {
            XAES => Way::Xaes,
            GCM => Way::Gcm,
            _ => return Err(Fail::Changed),
        };
        if raw.len() != 32 {
            return Err(Fail::Broken);
        }
        Ok(Key { way, id: id.and_then(|id| id.try_into().ok()), raw: Raw::new(raw.to_vec()) })
    }

    /// Of bytes that don't say what they are: 64 are one of the old, and more are one of COSE's, filled up. (Those of 32 are the ones with no MAC.)
    fn bytes(bytes: &[u8]) -> Result<Key, Fail> {
        match bytes.len() {
            64 => Key::old(&[bytes]),
            65.. => Key::cose(bytes),
            _ => Err(Fail::Changed),
        }
    }

    /// As it can be kept, sealed by something else: with Windows Hello.
    pub fn out(&self) -> Raw {
        Raw::new([self.id.as_ref().map_or(&[][..], |id| id), &self.raw].concat())
    }

    /// Kept out of the page file, if the system will.
    pub(super) fn stays(&self, with: &dyn Ciphers) {
        with.stays(&self.raw);
    }

    /// Back from [`Key::out`]. It is always a user's.
    pub fn back(kept: &[u8]) -> Option<Key> {
        match kept.len() {
            64 => Key::old(&[kept]).ok(),
            48 => Some(Key { way: Way::Xaes, id: kept[..16].try_into().ok(), raw: Raw::new(kept[16..].to_vec()) }),
            _ => None,
        }
    }

    /// The text that is in one of its strings.
    pub fn text(&self, with: &dyn Ciphers, sealed: &str) -> Result<Secret, Fail> {
        let (mut raw, content) = self.open(with, sealed, None)?;
        match content {
            None => {}
            Some(Content::Text) => {
                let long = filled(&raw).ok_or(Fail::Broken)?;
                raw.cut(long);
            }
            Some(_) => return Err(Fail::Changed),
        }
        raw.text().ok_or(Fail::Broken)
    }

    /// Whether it can seal: only those of the first format do. (How Bitwarden writes the second is known from its documents and not from a vault of
    /// theirs, and what is written wrong there nobody opens again.)
    pub fn seals(&self) -> bool {
        self.way == Way::Old
    }

    /// That text in a string of the first format, with an IV of its own, encrypted and then signed. **It is opened again before it is given**, and has to say the same.
    pub fn seal(&self, with: &dyn Ciphers, text: &str) -> Result<String, Fail> {
        if !self.seals() {
            return Err(Fail::Fixed);
        }
        let (cipher, signer) = self.raw.split_at(32);
        let mut iv = [0; 16];
        let sealed = with.random(&mut iv).then(|| with.cbc_seals(cipher, &iv, text.as_bytes())).flatten().ok_or(Fail::Broken)?;
        let mac = with.hmac(Hash::Sha256, signer, &[&iv[..], &sealed].concat()).ok_or(Fail::Broken)?;
        let out = format!("2.{}|{}|{}", wire::base64(&iv), wire::base64(&sealed), wire::base64(&mac));
        if self.text(with, &out)?.text() == text { Ok(out) } else { Err(Fail::Broken) }
    }

    /// The key that is in one of its strings.
    pub fn key(&self, with: &dyn Ciphers, sealed: &str) -> Result<Key, Fail> {
        match self.open(with, sealed, Some(THING_KEY))? {
            (raw, None | Some(Content::OldKey | Content::Bytes)) => Key::bytes(&raw),
            (raw, Some(Content::Key)) => Key::cose(&raw),
            _ => Err(Fail::Changed),
        }
    }

    /// The private key that is in one of its strings, in PKCS #8.
    pub fn private(&self, with: &dyn Ciphers, sealed: &str) -> Result<Raw, Fail> {
        match self.open(with, sealed, None)? {
            (raw, None | Some(Content::Pkcs8 | Content::Bytes)) => Ok(raw),
            _ => Err(Fail::Changed),
        }
    }

    /// What is in one of its strings, and what that says it is. `thing`: the only kind it may say to be, if it says one.
    fn open(&self, with: &dyn Ciphers, sealed: &str, thing: Option<i64>) -> Result<(Raw, Option<Content>), Fail> {
        // (With no number it is of the post-quantum ones, or of the first years.)
        let (kind, rest) = sealed.split_once('.').filter(|_| sealed.len() <= LONG).ok_or(Fail::Changed)?;
        match (kind, self.way) {
            ("2", Way::Old) => Ok((self.open_old(with, rest)?, None)),
            ("7", Way::Xaes) => self.open_cose(with, &header::base64(rest.as_bytes()), thing, None).map(|(raw, content)| (raw, Some(content))),
            // One of the two, and not this key's.
            ("2" | "7", _) => Err(Fail::Wrong),
            // (`0.` too: with no MAC, it can't be told from one that somebody made.)
            _ => Err(Fail::Changed),
        }
    }

    /// `iv|sealed|mac`. The MAC is looked at first, and nothing says which of the two it was that failed.
    fn open_old(&self, with: &dyn Ciphers, text: &str) -> Result<Raw, Fail> {
        let mut parts = text.split('|').map(|part| header::base64(part.as_bytes()));
        let (Some(mut all), Some(sealed), Some(mac), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else { return Err(Fail::Broken) };
        if all.len() != 16 {
            return Err(Fail::Broken);
        }
        all.extend(sealed);
        let (cipher, signer) = self.raw.split_at(32);
        let good = with.hmac(Hash::Sha256, signer, &all).ok_or(Fail::Broken)?;
        if !same(&good, &mac) {
            return Err(Fail::Wrong);
        }
        with.cbc(cipher, &all[..16], &all[16..]).ok_or(Fail::Wrong)
    }

    fn open_cose(&self, with: &dyn Ciphers, bytes: &[u8], thing: Option<i64>, purpose: Option<i64>) -> Result<(Raw, Content), Fail> {
        let read = Sealed::read(bytes).ok_or(Fail::Broken)?;
        // (What it is for may not be said: Bitwarden's own didn't always. Said, it has to be this.)
        if read.thing.is_some_and(|t| Some(t) != thing) || purpose.is_some_and(|p| read.purpose.is_some_and(|said| said != p)) {
            return Err(Fail::Changed);
        }
        if read.key.zip(self.id).is_some_and(|(said, id)| said != id) {
            return Err(Fail::Wrong);
        }
        let raw = match (self.way, read.how) {
            (Way::Xaes, XAES) => with.xaes(&self.raw, read.nonce, &read.aad(), read.sealed),
            (Way::Gcm, GCM) => with.gcm(&self.raw, read.nonce, &read.aad(), read.sealed),
            _ => return Err(Fail::Changed),
        };
        raw.map(|raw| (raw, read.content)).ok_or(Fail::Wrong)
    }

    /// A whole item, sealed with a key of its own that this one opens: its CBOR.
    pub fn item(&self, with: &dyn Ciphers, wrapped: &str, envelope: &str) -> Result<Raw, Fail> {
        if envelope.len() > LONG {
            return Err(Fail::Broken);
        }
        match self.key(with, wrapped)?.open_cose(with, &header::base64(envelope.as_bytes()), Some(THING_ITEM), Some(1))? {
            (raw, Content::Item) => Ok(raw),
            _ => Err(Fail::Changed),
        }
    }

    /// An organisation's key, that somebody of it sealed for this user's private one.
    pub fn shared(with: &dyn Ciphers, private: &[u8], sealed: &str) -> Result<Key, Fail> {
        let hash = match sealed.split_once('.') {
            Some(("4", rest)) => (Hash::Sha1, rest),
            Some(("3", rest)) => (Hash::Sha256, rest),
            _ => return Err(Fail::Changed),
        };
        // (Of 4096 bits at most.)
        let bytes = Some(hash.1).filter(|text| text.len() <= 684 && !text.contains('|')).map(|text| header::base64(text.as_bytes())).ok_or(Fail::Broken)?;
        Key::bytes(&with.oaep(hash.0, private, &bytes).ok_or(Fail::Wrong)?)
    }
}

/// What Bitwarden numbers its things as: a data envelope, and a key in one of its own.
const THING_ITEM: i64 = 2;
const THING_KEY: i64 = 3;

/// How long what is in `bytes` is, that were filled up with as many as the last one says, all like it.
fn filled(bytes: &[u8]) -> Option<usize> {
    let many = *bytes.last()?;
    let long = bytes.len().checked_sub(usize::from(many)).filter(|_| many > 0)?;
    bytes[long..].iter().all(|b| *b == many).then_some(long)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_too_low_or_too_high_are_refused() {
        for (kind, rounds, memory, lanes) in [(0, 4_999, 0, 0), (0, 0, 0, 0), (0, 5_000_001, 0, 0), (1, 1, 64, 4), (1, 21, 64, 4), (1, 3, 15, 4), (1, 3, 1025, 4), (1, 3, 64, 0), (1, 3, 64, 17), (2, 600_000, 64, 4)] {
            assert_eq!(Kdf::new(kind, rounds, memory, lanes), Err(Fail::Changed), "{kind} {rounds} {memory} {lanes}");
        }
        for (kind, rounds, memory, lanes) in [(0, 5_000, 0, 0), (0, 600_000, 0, 0), (0, 2_000_000, 0, 0), (1, 2, 16, 1), (1, 6, 32, 4), (1, 10, 1024, 16)] {
            assert_eq!(Kdf::new(kind, rounds, memory, lanes).map(Kdf::numbers), Ok([kind, rounds, memory, lanes]));
        }
    }

    #[test]
    fn the_server_says_them_in_two_ways() {
        let read = |text: &str| Kdf::read(Json::of(text).unwrap());
        assert_eq!(read(r#"{"kdf":0,"kdfIterations":600000,"kdfMemory":null}"#), Kdf::new(0, 600_000, 0, 0));
        assert_eq!(read(r#"{"kdfType":1,"iterations":6,"memory":32,"parallelism":4}"#), Kdf::new(1, 6, 32, 4));
        for bad in ["{}", r#"{"kdfType":1,"iterations":6}"#, r#"{"kdfType":0,"iterations":-600000}"#, r#"{"kdfType":0,"iterations":600000.5}"#, r#"{"kdfType":0,"iterations":4295567296}"#, r#"{"kdfType":"0","iterations":600000}"#] {
            assert_eq!(read(bad), Err(Fail::Changed), "{bad}");
        }
    }

    #[test]
    fn what_got_worse_is_told() {
        let of = |kind, rounds, memory| Kdf::new(kind, rounds, memory, 4).unwrap();
        assert!(of(0, 100_000, 0).worse(of(0, 600_000, 0)) && of(0, 2_000_000, 0).worse(of(1, 3, 64)) && of(1, 3, 32).worse(of(1, 3, 64)) && of(1, 2, 64).worse(of(1, 3, 64)));
        assert!(!of(0, 600_000, 0).worse(of(0, 600_000, 0)) && !of(1, 2, 16).worse(of(0, 600_000, 0)) && !of(1, 3, 64).worse(of(1, 6, 32)));
    }

    #[test]
    fn the_salt_is_the_one_said_and_else_the_address() {
        assert_eq!([salt(Some("Said As It Is"), "a@b.c"), salt(None, " Sam@Example.COM "), salt(Some(""), "A@b.c")], ["Said As It Is", "sam@example.com", "a@b.c"]);
    }

    #[test]
    fn a_sync_says_if_there_is_no_password() {
        let read = |text: &str| Lock::read(Json::of(text).unwrap()).err();
        assert_eq!([read("{}"), read(r#"{"userDecryption":{"masterPasswordUnlock":null}}"#), read(r#"{"userDecryption":{}}"#)], [Some(Fail::Changed), Some(Fail::NoPassword), Some(Fail::NoPassword)]);
        // (A server that asks for a cheap hash: nothing is hashed.)
        let weak = r#"{"userDecryption":{"masterPasswordUnlock":{"kdf":{"kdfType":0,"iterations":1},"salt":"x","masterKeyEncryptedUserKey":"2."}}}"#;
        assert_eq!(read(weak), Some(Fail::Changed));
    }

    #[test]
    fn what_was_filled_up_is_cut_where_it_was() {
        assert_eq!([&b"\0\0\x02\x02"[..], b"\x01", b"abc\x03\x03\x03", b"", b"a\0", b"a\x03", b"ab\x02\x03\x03"].map(filled), [Some(2), Some(0), Some(3), None, None, None, None]);
    }
}
