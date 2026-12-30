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
