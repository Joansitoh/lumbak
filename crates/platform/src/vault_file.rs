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
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::{env, process};

    const EMAIL: &str = "octavia@example.com";
    const ORGANISATION: &str = "Made-up Lighthouses";
    const TOKEN: &str = "made-up-refresh-token";
    const PASSWORD: &str = "correct horse battery";
    const HELLO: &[u8] = b"made-up-sealed-key";

    /// A folder of its own for each test, that goes with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let dir = env::temp_dir().join(format!("lumbak-vault-tests-{}", process::id())).join(name);
            _ = fs::remove_dir_all(&dir);
            Folder(dir)
        }
        fn file(&self) -> PathBuf {
            self.0.join(FILE)
        }
        fn names(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(&self.0).map_or(Vec::new(), |all| all.map(|file| file.unwrap().file_name().into_string().unwrap()).collect());
            names.sort();
            names
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
            // (The last one of them takes the folder they are all in.)
            _ = self.0.parent().map(fs::remove_dir);
        }
    }

    fn secret(text: &str) -> Secret {
        Secret::new(text.into())
    }

    fn sync() -> String {
        format!(r#"{{"profile":{{"email":"{EMAIL}","organizations":[{{"name":"{ORGANISATION}"}}]}},"ciphers":[{{"name":"2.AAAA|BBBB|CCCC"}}]}}"#)
    }

    fn made_up() -> Kept {
        Kept {
            server: Server::Own("vault.example.com:8443".into()),
            email: secret(EMAIL),
            kdf: [1, 6, 32, 4],
            as_of: 1_798_400_000,
            sync: secret(&sync()),
            session: Some(secret(TOKEN)),
            hello: Some(HELLO.to_vec()),
        }
    }

    #[test]
    fn what_is_written_is_read_back() {
        let dir = Folder::new("back");
        write(&dir.0, &made_up()).unwrap();
        let read = read(&dir.0).ok().flatten().unwrap();
        assert!(read.server == Server::Own("vault.example.com:8443".into()) && read.email.text() == EMAIL);
        assert_eq!((read.kdf, read.as_of), ([1, 6, 32, 4], 1_798_400_000));
        assert!(read.sync.text() == sync() && read.session.unwrap().text() == TOKEN && read.hello.as_deref() == Some(HELLO));
    }

    #[test]
    fn what_there_is_not_is_not_read_back() {
        let dir = Folder::new("without");
        for server in [Server::Com, Server::Eu] {
            write(&dir.0, &Kept { server: server.clone(), session: None, hello: None, ..made_up() }).unwrap();
            let read = read(&dir.0).ok().flatten().unwrap();
            assert!(read.server == server && read.session.is_none() && read.hello.is_none());
        }
        assert_eq!(dir.names(), [FILE], "nothing half written is left");
    }

    #[test]
    fn with_none_there_is_nothing_to_read() {
        assert!(matches!(read(&Folder::new("none").0), Ok(None)));
    }

    /// Rule 3: not even what the server sends in clear.
    #[test]
    fn nothing_on_the_disk_can_be_read() {
        let dir = Folder::new("clear");
        write(&dir.0, &made_up()).unwrap();
        for name in dir.names() {
            let bytes = fs::read(dir.0.join(name)).unwrap();
            for said in [EMAIL, "octavia", "example", ORGANISATION, "Lighthouses", TOKEN, PASSWORD, "ciphers", "2.AAAA", "made-up-sealed-key"] {
                let wide: Vec<u8> = said.encode_utf16().flat_map(u16::to_le_bytes).collect();
                assert!(![said.as_bytes(), &wide].iter().any(|said| bytes.windows(said.len()).any(|some| some == *said)), "{said}");
            }
        }
    }

    /// Rule 12. A new part of the copy doesn't compile here until somebody has looked at what it is.
    #[test]
    fn the_master_password_has_no_place_in_it() {
        let Kept { server: _, email, kdf: _, as_of: _, sync, session, hello } = &made_up();
        let all = [email.text().as_bytes(), sync.text().as_bytes(), session.as_ref().unwrap().text().as_bytes(), hello.as_ref().unwrap()].concat();
        assert!(!all.windows(PASSWORD.len()).any(|some| some == PASSWORD.as_bytes()));
    }

    #[test]
    fn one_that_does_not_open_is_set_aside_and_told() {
        let dir = Folder::new("aside");
        for (n, bad) in [&b"nonsense"[..], b"", HEAD, b"lumbak vault\x02and what a later one wrote"].iter().enumerate() {
            fs::create_dir_all(&dir.0).unwrap();
            fs::write(dir.file(), bad).unwrap();
            assert!(read(&dir.0).is_err_and(|why| why == Fail::Broken));
            assert!(fs::read(dir.0.join(format!("{FILE}.{}.bad", n + 1))).unwrap() == *bad, "each in a file of its own");
            assert!(matches!(read(&dir.0), Ok(None)));
        }
    }

    #[test]
    fn one_that_does_not_open_is_not_written_over() {
        let dir = Folder::new("over");
        fs::create_dir_all(&dir.0).unwrap();
        fs::write(dir.file(), b"nonsense").unwrap();
        write(&dir.0, &made_up()).unwrap();
        assert_eq!(dir.names(), [FILE, "vault.1.bad"]);
        assert!(fs::read(dir.0.join("vault.1.bad")).unwrap() == b"nonsense");
    }

    #[test]
    fn one_that_cannot_be_read_stays() {
        let dir = Folder::new("unread");
        fs::create_dir_all(dir.file()).unwrap(); // a folder in its place: there, and can't be read
        assert!(read(&dir.0).is_err() && write(&dir.0, &made_up()).is_err());
        assert_eq!(dir.names(), [FILE]);
    }

    #[test]
    fn any_byte_changed_or_missing_is_survived() {
        let good = sealed(&made_up()).unwrap();
        for at in 0..good.len() {
            assert!(opened(&good[..at]).is_none(), "cut at {at}");
            // (Not all of what Windows writes is looked at when it opens it: what counts is that nothing else comes out.)
            let mut other = good.clone();
            other[at] ^= 1;
            assert!(opened(&other).is_none_or(|kept| kept.sync.text() == sync() && kept.email.text() == EMAIL), "byte {at}");
        }
    }

    /// Sealed as it should, by a program of the same user, and with something else inside.
    #[test]
    fn what_is_inside_is_not_believed() {
        let file = |plain: &[u8]| [HEAD, &windows_seals(plain).unwrap()[..]].concat();
        let good = windows_opens(&sealed(&made_up()).unwrap()[HEAD.len()..]).unwrap();
        assert!(opened(&file(&good)).is_some());
        for at in 0..good.len() {
            assert!(opened(&file(&good[..at])).is_none(), "cut at {at}");
        }
        assert!(opened(&file(&[&good[..], &[0]].concat())).is_none(), "something more at the end");
        assert!(opened(&file(&[0xFF; 64])).is_none(), "a part longer than there is");
    }

    #[test]
    fn it_has_a_ceiling() {
        let dir = Folder::new("ceiling");
        write(&dir.0, &made_up()).unwrap();
        assert!(write(&dir.0, &Kept { sync: secret(&"x".repeat(MOST)), ..made_up() }).is_err());
        assert!(read(&dir.0).ok().flatten().is_some(), "the one there was stays");
        fs::File::options().write(true).open(dir.file()).unwrap().set_len(MOST as u64 + 1).unwrap();
        assert!(read(&dir.0).is_err_and(|why| why == Fail::Broken));
    }

    #[test]
    fn forgotten_nothing_is_left() {
        let dir = Folder::new("forgotten");
        write(&dir.0, &made_up()).unwrap();
        for more in ["vault.1.bad", "vault.1234.tmp"] {
            fs::write(dir.0.join(more), b"x").unwrap();
        }
        forget(&dir.0).unwrap();
        assert!(!dir.0.exists() && forget(&dir.0).is_ok());
    }

    #[test]
    fn what_is_not_the_vaults_is_not_forgotten() {
        let dir = Folder::new("others");
        write(&dir.0, &made_up()).unwrap();
        fs::write(dir.0.join("settings.toml"), b"x").unwrap();
        forget(&dir.0).unwrap();
        assert_eq!(dir.names(), ["settings.toml"]);
    }
}
