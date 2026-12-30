//! The copy of a vault on this PC, in one file of a folder that is given.
//!
//! What the server answered is kept as it came: its secrets are encrypted already, by the account's own keys. But not how many there are, nor
//! the email, nor what signs in to the server, so it is all sealed again, whole, with Windows' key for this user (DPAPI). Any program of the same
//! user can undo that second one: it is for a disk that is stolen and a folder that is copied, and the first is what keeps the secrets.
use lumbak_core::store;
use lumbak_core::vault::ciphers::Raw;
use lumbak_core::vault::{Fail, Secret, Server, wipe};
use std::io::{self, ErrorKind, Read};
use std::path::Path;
use std::{fs, ptr, slice};
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData};

const FILE: &str = "vault";
/// How it starts. The last one is the version: it goes up with any change of what comes after.
const HEAD: &[u8] = b"lumbak vault\x01";
/// More than any vault: a file that is longer isn't read, nor written.
const MOST: usize = 64 << 20;

/// All that is kept of a vault. The master password isn't, and must never get a place here.
pub struct Kept {
    pub server: Server,
    pub email: Secret,
    /// What makes a key of the master password, in numbers: which one, rounds, memory and lanes. They are only kept here; whether they
    /// are enough is said by who uses them.
    pub kdf: [u32; 4],
    /// When it was brought, s since 1970.
    pub as_of: u64,
    /// What the server answered, exactly.
    pub sync: Secret,
    /// What signs in to the server (its token or the API key, and this PC's number), written as whoever uses it wants. None: the user has to sign in again.
    pub session: Option<Secret>,
    /// What `hello::start` gave.
    pub hello: Option<Vec<u8>>,
}

/// Whether there is one in that folder, opens or not.
pub fn there(dir: &Path) -> bool {
    dir.join(FILE).exists()
}

/// The copy in that folder. None: there is none. [`Fail::Broken`]: it doesn't open, and was set aside if it could be read at all.
pub fn read(dir: &Path) -> Result<Option<Kept>, Fail> {
    let Some(bytes) = bytes(dir).map_err(|_| Fail::Broken)? else { return Ok(None) };
    let kept = opened(&bytes);
    if kept.is_none() {
        _ = aside(dir);
    }
    kept.map(Some).ok_or(Fail::Broken)
}

/// That one in place of the one there was, whole or not at all. One that is there and doesn't open is set aside first; if it can't even be
/// read, nothing is written.
pub fn write(dir: &Path, kept: &Kept) -> io::Result<()> {
    let sealed = sealed(kept).filter(|sealed| sealed.len() <= MOST).ok_or(ErrorKind::InvalidData)?;
    if bytes(dir)?.is_some_and(|old| opened(&old).is_none()) {
        aside(dir)?;
    }
    store::replace(&dir.join(FILE), &sealed)
}

/// Nothing of the vault is left in that folder, set aside or half written included; nor the folder, if there was nothing else in it. (Hello's
/// key is forgotten by `hello::forget`.)
pub fn forget(dir: &Path) -> io::Result<()> {
    let files = match fs::read_dir(dir) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        files => files?,
    };
    for file in files {
        let file = file?;
        if file.file_name().to_string_lossy().split('.').next() == Some(FILE) {
            fs::remove_file(file.path())?;
        }
    }
    _ = fs::remove_dir(dir);
    Ok(())
}

fn bytes(dir: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::File::open(dir.join(FILE)) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        file => {
            let mut bytes = Vec::new();
            // (One more than there may be: that is how it is told from one that fits.)
            file?.take(MOST as u64 + 1).read_to_end(&mut bytes)?;
            Ok(Some(bytes))
        }
    }
}

/// Never over another that was set aside before.
fn aside(dir: &Path) -> io::Result<()> {
    let free = (1..100).map(|n| dir.join(format!("{FILE}.{n}.bad"))).find(|to| !to.exists()).ok_or(ErrorKind::AlreadyExists)?;
    fs::rename(dir.join(FILE), free)
}

// ---- What is in it: each part after how long it is

fn sealed(kept: &Kept) -> Option<Vec<u8>> {
    let server = match &kept.server {
        Server::Com => "com".into(),
        Server::Eu => "eu".into(),
        Server::Own(host) => format!("own:{host}"),
    };
    let numbers = kept.kdf.map(u32::to_le_bytes).concat();
    let as_of = kept.as_of.to_le_bytes();
    let parts = [
        server.as_bytes(),
        kept.email.text().as_bytes(),
        &numbers,
        &as_of,
        kept.sync.text().as_bytes(),
        kept.session.as_ref().map_or(&[][..], |session| session.text().as_bytes()),
        kept.hello.as_deref().unwrap_or_default(),
    ];
    // (Made as long as it will be: growing, it would leave pieces of itself behind.)
    let mut plain = Raw::new(Vec::with_capacity(parts.iter().map(|part| 4 + part.len()).sum()));
    for part in parts {
        plain.add(&u32::try_from(part.len()).ok()?.to_le_bytes());
        plain.add(part);
    }
    Some([HEAD, &windows_seals(&plain)?[..]].concat())
}

fn opened(file: &[u8]) -> Option<Kept> {
    let plain = windows_opens(file.strip_prefix(HEAD).filter(|_| file.len() <= MOST)?)?;
    let mut rest = &plain[..];
    let mut part = || {
        let (long, after) = rest.split_first_chunk::<4>()?;
        let (part, after) = after.split_at_checked(u32::from_le_bytes(*long) as usize)?;
        rest = after;
        Some(part)
    };
    let text = |part: &[u8]| Some(Secret::new(str::from_utf8(part).ok()?.to_string()));
    let server = match str::from_utf8(part()?).ok()? {
        "com" => Server::Com,
        "eu" => Server::Eu,
        other => Server::Own(other.strip_prefix("own:")?.to_string()),
    };
    let email = text(part()?)?;
    let (numbers, []) = part()?.as_chunks::<4>() else { return None };
    let kdf = <[[u8; 4]; 4]>::try_from(numbers).ok()?.map(u32::from_le_bytes);
    let as_of = u64::from_le_bytes(part()?.try_into().ok()?);
    let sync = text(part()?)?;
    let session = Some(part()?).filter(|session| !session.is_empty());
    let session = if let Some(session) = session { Some(text(session)?) } else { None };
    let hello = Some(part()?.to_vec()).filter(|hello| !hello.is_empty());
    rest.is_empty().then_some(Kept { server, email, kdf, as_of, sync, session, hello })
}

// ---- Windows' key for this user

fn windows_seals(plain: &[u8]) -> Option<Raw> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    // (What it is called would be written in clear: it has no name.)
    unsafe { CryptProtectData(&blob(plain)?, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }.ok()?;
    Some(taken(out))
}

fn windows_opens(sealed: &[u8]) -> Option<Raw> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe { CryptUnprotectData(&blob(sealed)?, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }.ok()?;
    Some(taken(out))
}

/// (Only read, whatever its type says.)
fn blob(of: &[u8]) -> Option<CRYPT_INTEGER_BLOB> {
    Some(CRYPT_INTEGER_BLOB { cbData: of.len().try_into().ok()?, pbData: of.as_ptr().cast_mut() })
}

/// What Windows gave, that is left clear and given back.
fn taken(out: CRYPT_INTEGER_BLOB) -> Raw {
    if out.pbData.is_null() {
        return Raw::default();
    }
    unsafe {
        let bytes = slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let key = Raw::new(bytes.to_vec());
        wipe(bytes);
        LocalFree(Some(HLOCAL(ptr::from_mut(bytes).cast())));
        key
    }
}

#[cfg(test)]
mod tests;
