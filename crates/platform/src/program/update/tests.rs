use super::*;
use std::cell::RefCell;
use windows::Win32::Security::Cryptography::{BCryptExportKey, BCryptFinalizeKeyPair, BCryptGenerateKeyPair, BCryptSignHash};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// A pair of keys that lives as long as a test, and its public half as the program has it.
struct Pair(Owned<BCRYPT_KEY_HANDLE>, String);

impl Pair {
    fn new() -> Pair {
        let (mut key, mut blob, mut size) = (BCRYPT_KEY_HANDLE::default(), [0u8; 72], 0);
        unsafe {
            BCryptGenerateKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, &mut key, 256, 0).ok().unwrap();
            BCryptFinalizeKeyPair(key, 0).ok().unwrap();
            BCryptExportKey(key, None, BCRYPT_ECCPUBLIC_BLOB, Some(&mut blob), &mut size, 0).ok().unwrap();
            Pair(Owned::new(key), hex(&blob[8..]))
        }
    }

    /// What this key's owner would publish for `file`.
    fn feed(&self, version: &str, file: &[u8]) -> Feed {
        let (sha256, mut signature, mut size) = (sha256(file).unwrap(), [0; 64], 0);
        unsafe { BCryptSignHash(*self.0, None, &sha256, Some(&mut signature), &mut size, BCRYPT_FLAGS(0)) }.ok().unwrap();
        Feed { version: Version::parse(version).unwrap(), url: "https://nowhere.invalid/lumbak.exe".into(), sha256, signature }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn file(version: &str) -> Vec<u8> {
    format!("a program {MARK}{version}; and more").into_bytes()
}

fn text(feed: &Feed) -> String {
    format!("version = \"{}\"\nurl = \"{}\"\nsha256 = \"{}\"\nsignature = \"{}\"\n", feed.version, feed.url, hex(&feed.sha256), hex(&feed.signature))
}

fn who<'a>(key: &'a str, channel: Channel) -> Asker<'a> {
    Asker { mine: Version::parse("1.0.0").unwrap(), key, from: "", channel, tried: "", by_hand: false }
}

/// An empty folder that goes with the test.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("lumbak2-update-{}-{name}", std::process::id()));
        _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }
    fn files(&self) -> Files {
        Files::of(&self.0.join("lumbak.exe"), &self.0)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn what_we_signed_passes() {
    let (pair, file) = (Pair::new(), file("1.2.3"));
    assert!(verify(&file, &pair.feed("1.2.3", &file), &pair.1));
}

/// Signed by PowerShell 7 as `docs/UPDATES.md` says (that key was never kept).
#[test]
fn what_powershell_signs_passes() {
    let key = "86930c3377b46d76e91486a78ca15c0309ce4dfe10d6bcbda24a6d37140ea1a66a3524d2badc966ba5c755151128caa8d629ac5d9d77b6e385525f8a491df49e";
    let feed = Feed {
        version: Version::parse("1.2.3").unwrap(),
        url: "https://a/b".into(),
        sha256: bytes("bea9f83190acbbe32b321f3d26ed18fc1d7350a2a771ce7026edc693f19df0e9").unwrap(),
        signature: bytes("082f74df32af988e0f860d371901c21ec14bde7bd2705a31b57996bd49689eaefaf45fd48ecd7bad7f2ec6433da25c45df02a6d7810a0a5554aa5932286d173f").unwrap(),
    };
    assert!(verify(b"a file; lumbak-version:1.2.3;", &feed, key));
}

#[test]
fn a_changed_file_fails() {
    let (pair, mut file) = (Pair::new(), file("1.2.3"));
    let feed = pair.feed("1.2.3", &file);
    file[0] ^= 1;
    assert!(!verify(&file, &feed, &pair.1));
    assert!(!verify(&file[..file.len() - 1], &feed, &pair.1));
}

#[test]
fn a_changed_file_with_its_own_hash_fails() {
    let pair = Pair::new();
    let (good, bad) = (file("1.2.3"), [file("1.2.3"), b"!".to_vec()].concat());
    let feed = Feed { sha256: sha256(&bad).unwrap(), ..pair.feed("1.2.3", &good) };
    assert!(!verify(&bad, &feed, &pair.1));
}

#[test]
fn another_key_fails() {
    let file = file("1.2.3");
    assert!(!verify(&file, &Pair::new().feed("1.2.3", &file), &Pair::new().1));
}

#[test]
fn a_key_that_is_none_fails() {
    let (pair, file) = (Pair::new(), file("1.2.3"));
    for key in ["00", &"00".repeat(64), &"ff".repeat(64), &pair.1[2..]] {
        assert!(!verify(&file, &pair.feed("1.2.3", &file), key), "{key:?}");
    }
}

/// GitHub's list has no signature: the hash it tells and the version the file says are still asked for.
#[test]
fn with_no_key_the_hash_and_the_version_are_all() {
    let file = file("1.2.3");
    let feed = |version: &str, of: &[u8]| Feed { version: Version::parse(version).unwrap(), url: "https://a/b-setup.exe".into(), sha256: sha256(of).unwrap(), signature: [0; 64] };
    assert!(verify(&file, &feed("1.2.3", &file), ""));
    assert!(!verify(&file, &feed("1.2.3", b"another"), ""));
    assert!(!verify(&file, &feed("9.0.0", &file), ""));
}

#[test]
fn with_no_key_the_newest_release_of_the_list_is_fetched_from_our_downloads_only() {
    let (file, from) = (file("1.2.3"), "https://github.com/us/it/releases/download/");
    let list = |url: &str| format!(r#"[{{"tag_name": "v1.2.3", "draft": false, "prerelease": false, "assets": [{{"browser_download_url": "{url}", "digest": "sha256:{}"}}]}}]"#, hex(&sha256(&file).unwrap()));
    let who = Asker { mine: Version::parse("1.0.0").unwrap(), key: "", from, channel: Channel::Stable, tried: "", by_hand: false };
    let found = |url: &str| {
        let list = list(url);
        find(&who, "https://list", Path::new("nothing.new"), |at, _, _| if at == "https://list" { Ok(list.clone().into_bytes()) } else { Ok(file.clone()) })
    };
    assert!(matches!(found(&format!("{from}v1.2.3/lumbak_1.2.3_x64-setup.exe")), Ok(Found::New(version, _, _)) if version.to_string() == "1.2.3"));
    assert!(matches!(found("https://elsewhere/v1.2.3/lumbak_1.2.3_x64-setup.exe"), Ok(Found::Nothing)));
    assert!(matches!(find(&who, "https://list", Path::new("nothing.new"), |_, _, _| Ok(b"{}".to_vec())), Err(Trouble::Feed)));
}

#[test]
fn a_signature_of_zeros_fails() {

    let (pair, file) = (Pair::new(), file("1.2.3"));
    assert!(!verify(&file, &Feed { signature: [0; 64], ..pair.feed("1.2.3", &file) }, &pair.1));
}

#[test]
fn an_old_release_can_not_pass_for_a_new_one() {
    let (pair, old) = (Pair::new(), file("1.2.3"));
    assert!(!verify(&old, &pair.feed("9.0.0", &old), &pair.1));
    assert!(!verify(&old, &pair.feed("1.2.3-nightly.4", &old), &pair.1));
}

#[test]
fn a_new_one_is_found_and_waits() {
    let (pair, file, temp) = (Pair::new(), file("1.2.3"), Temp::new("found"));
    let (feed, files, who) = (text(&pair.feed("1.2.3", &file)), temp.files(), who(&pair.1, Channel::Stable));
    let get = |url: &str, _: usize, of: Option<Version>| match url {
        "https://base/stable.toml" => Ok(feed.clone().into_bytes()),
        // (Whoever fetches it knows of which version it is, to say so.)
        "https://nowhere.invalid/lumbak.exe" if of == Version::parse("1.2.3") => Ok(file.clone()),
        _ => Err(Trouble::Answer(404)),
    };
    let Ok(Found::New(version, text, bytes)) = find(&who, "https://base", &files.new, get) else { panic!("not found") };
    assert_eq!((version.to_string().as_str(), &bytes), ("1.2.3", &file));
    assert_eq!(files.waiting(&who), None);
    files.keep(&text, &bytes).unwrap();
    assert_eq!(files.waiting(&who), Some(version));
    // There already: only the feed is asked for.
    let only_feed = |url: &str, most: usize, of: Option<Version>| if url.ends_with(".toml") { get(url, most, of) } else { panic!("fetched again") };
    assert!(matches!(find(&who, "https://base", &files.new, only_feed), Ok(Found::New(..))));
    // Touched while it waited.
    fs::write(&files.new, b"something else").unwrap();
    assert_eq!(files.waiting(&who), None);
}

#[test]
fn what_is_not_as_signed_is_not_found() {
    let (pair, file, temp) = (Pair::new(), file("1.2.3"), Temp::new("bad"));
    let feed = text(&pair.feed("1.2.3", &file));
    let get = |url: &str, _: usize, _: Option<Version>| Ok(if url.ends_with(".toml") { feed.clone().into_bytes() } else { b"something else".to_vec() });
    assert_eq!(find(&who(&pair.1, Channel::Stable), "https://base", &temp.files().new, get).err(), Some(Trouble::File));
}

#[test]
fn a_nightly_that_waits_is_not_for_who_went_back_to_stable() {
    let (pair, file, temp) = (Pair::new(), file("1.2.3-nightly.4"), Temp::new("channel"));
    temp.files().keep(&text(&pair.feed("1.2.3-nightly.4", &file)), &file).unwrap();
    assert!(temp.files().waiting(&who(&pair.1, Channel::Nightly)).is_some());
    assert_eq!(temp.files().waiting(&who(&pair.1, Channel::Stable)), None);
}

#[test]
fn the_swap_has_its_own_arguments() {
    let parse = |args: &[&str]| parse_swap(args.iter().map(OsString::from).collect());
    assert_eq!(parse(&[SWAP, "42", r"C:\Some one"]), Some((42, r"C:\Some one".into())));
    for bad in [&[][..], &["--take"], &[SWAP], &[SWAP, "x", "d"], &["--guard", "42", "d"], &[SWAP, "42", "d", "more"]] {
        assert_eq!(parse(bad), None, "{bad:?}");
    }
}

/// Windows' own `cmd` in place of the program: it does `what` and ends, or waits for what is never typed.
fn stand_in(exe: &Path, what: &str) -> io::Result<Child> {
    Command::new(exe).args(["/d", "/c", what]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).spawn()
}

/// The folder with "old" in place and "new" waiting: both can run, and end in their own bytes.
fn stand(name: &str) -> (Temp, Files) {
    let (temp, cmd) = (Temp::new(name), fs::read(Path::new(&std::env::var_os("SystemRoot").unwrap()).join(r"System32\cmd.exe")).unwrap());
    let files = temp.files();
    fs::write(&files.exe, [&cmd[..], b"old"].concat()).unwrap();
    fs::write(&files.new, [&cmd[..], b"new"].concat()).unwrap();
    (temp, files)
}

fn is(at: &Path, what: &[u8]) -> bool {
    fs::read(at).is_ok_and(|bytes| bytes.ends_with(what))
}

#[test]
fn one_that_runs_stays_also_with_a_guard_still_in_the_old_file() {
    let (_temp, files) = stand("runs");
    let mut guard = stand_in(&files.exe, "set /p x=").unwrap();
    let good = swap(&files, Duration::from_millis(300), |exe| stand_in(exe, "set /p x="));
    assert!(good && is(&files.exe, b"new") && is(&files.old, b"old") && !files.new.exists());
    _ = guard.kill();
    _ = guard.wait();
}

#[test]
fn one_that_ends_at_once_goes_and_the_old_one_is_started_again() {
    let (_temp, files) = stand("ends");
    let started = RefCell::new(Vec::new());
    let good = swap(&files, Duration::from_secs(20), |exe| {
        started.borrow_mut().push(fs::read(exe)?.ends_with(b"new"));
        stand_in(exe, "exit 0")
    });
    assert!(!good && is(&files.exe, b"old") && !files.old.exists());
    assert_eq!(*started.borrow(), [true, false]);
}

#[test]
fn one_that_is_no_program_goes_too() {
    let (_temp, files) = stand("junk");
    fs::write(&files.new, b"junk").unwrap();
    assert!(!swap(&files, Duration::from_secs(20), |exe| stand_in(exe, "exit 0")));
    assert!(is(&files.exe, b"old"));
}

#[test]
fn with_no_new_one_the_old_one_stays() {
    let (_temp, files) = stand("none");
    fs::remove_file(&files.new).unwrap();
    assert!(!swap(&files, Duration::from_secs(20), |exe| stand_in(exe, "exit 0")));
    assert!(is(&files.exe, b"old"));
}
