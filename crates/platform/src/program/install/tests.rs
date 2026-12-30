use super::*;
use lumbak_core::install::{OldRoots, install, remove};
use std::cell::Cell;
use windows::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};
use std::thread;
use windows::Win32::System::Threading::DETACHED_PROCESS;

/// Places of one test, which go with it: a folder of its own among the temporary ones, and a key under
/// `HKCU\Software\lumbak-tests`.
struct Bench {
    dir: PathBuf,
    roots: Roots,
}

impl Bench {
    fn new(test: &str) -> Bench {
        let name = format!("{}-{test}", std::process::id());
        let dir = env::temp_dir().join(format!("lumbak2-install-{name}"));
        _ = fs::remove_dir_all(&dir);
        for folder in ["menu", "data"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        let roots = Roots {
            place: dir.join(r"some place & more\lumbak2"),
            menu: dir.join("menu"),
            data: dir.join("data"),
            entry: format!(r"Software\lumbak-tests\{name}"),
            task: format!("lumbak-tests {name}"),
            old: OldRoots {
                place: dir.join("old one"),
                key: format!(r"Software\lumbak-tests\{name}-old"),
                one: format!(r"Local\lumbak-tests-{name}"),
                run: format!(r"Software\lumbak-tests\{name}-run"),
                approved: format!(r"Software\lumbak-tests\{name}-approved"),
                value: "lumbak".into(),
                task: None,
            },
        };
        Bench { dir, roots }
    }

    fn install(&self, with_windows: Option<bool>, seconds: u32) -> (Result<Done, Trouble>, u32) {
        let (steps, started) = (install(&self.roots, &found(&self.roots), Version::parse("1.2.3").unwrap(), with_windows), Cell::new(0));
        let done = carry_out(&steps, &self.roots, &|_| {
            started.set(started.get() + 1);
            stand_in(seconds)
        });
        (done, started.get())
    }

    /// (Not the task: that is asked of a service of the PC's.)
    fn remove(&self, settings: bool) -> Done {
        let names = names_in(&self.roots.data);
        let steps: Vec<_> = remove(&self.roots, &found(&self.roots), settings.then_some(&names[..])).into_iter().filter(|s| !matches!(s, Step::NoTask(_))).collect();
        carry_out(&steps, &self.roots, &|_| panic!("started while removing")).unwrap()
    }

    /// An old lumbak whose uninstaller is that program of Windows', and which starts with Windows.
    fn old(&self, stand_in: &str) -> PathBuf {
        let (old, set) = (&self.roots.old, |key: &str, name: &str, text: String| {
            let bytes: Vec<u8> = text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            ok(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_SZ.0, Some(bytes.as_ptr().cast()), bytes.len() as u32) }).unwrap();
        });
        let uninstaller = old.place.join("uninstall.exe");
        fs::create_dir_all(&old.place).unwrap();
        fs::copy(system(stand_in), &uninstaller).unwrap();
        fs::write(old.place.join("lumbak.exe"), "the old one").unwrap();
        fs::write(self.roots.shortcut(), "the old one's").unwrap();
        set(&self.roots.entry, "UninstallString", format!("\"{}\"", uninstaller.display()));
        set(&old.run, "lumbak", format!("\"{}\" --autostart", old.place.join("lumbak.exe").display()));
        uninstaller
    }

    fn text(&self, name: &str) -> Option<String> {
        let (mut buf, mut bytes) = ([0u16; 512], 1024);
        let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(&self.roots.entry), &HSTRING::from(name), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut bytes)) };
        read.is_ok().then(|| String::from_utf16_lossy(&buf[..bytes as usize / 2 - 1]))
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        // (The one above stays, empty: another test may be making its own in it, which fails while that is deleted.)
        for key in [&self.roots.entry, &self.roots.old.key, &self.roots.old.run] {
            _ = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(key)) };
        }
        _ = fs::remove_dir_all(&self.dir);
    }
}

fn system(name: &str) -> PathBuf {
    Path::new(&env::var_os("SystemRoot").unwrap()).join("System32").join(name)
}

/// Windows' own `ping` in place of the program: it runs for that long, and ends well.
fn stand_in(seconds: u32) -> io::Result<Child> {
    let count = (seconds + 1).to_string();
    Command::new(system("ping.exe")).args(["-n", &count, "127.0.0.1"]).stdout(Stdio::null()).creation_flags(DETACHED_PROCESS.0).spawn()
}

#[test]
fn installed_and_removed_it_leaves_only_the_settings() {
    let bench = Bench::new("round");
    let roots = &bench.roots;
    let (done, started) = bench.install(Some(false), 8);
    assert!(done.unwrap().left.is_empty() && started == 1);
    assert!(fs::read(roots.exe()).unwrap() == fs::read(env::current_exe().unwrap()).unwrap() && names_in(&roots.place) == [EXE]);
    let link = crate::wins::link(&roots.shortcut().display().to_string()).unwrap();
    assert!(link.args && same(Path::new(&link.target), &roots.exe()));
    assert_eq!(bench.text("UninstallString").unwrap(), format!("\"{}\" --uninstall", roots.exe().display()));
    assert_eq!(bench.text("DisplayVersion").as_deref(), Some("1.2.3"));
    assert!(!Settings::load(&roots.data).start_with_windows && found(roots).entry);

    let done = bench.remove(false);
    assert!(done.left.is_empty() && !done.me, "{done:?}");
    assert!(!roots.place.exists() && names_in(&roots.menu).is_empty() && bench.text("DisplayName").is_none());
    assert_eq!(names_in(&roots.data), ["settings.toml"]);
}

/// Its uninstaller is Windows' `cmd` here, which ends well and does nothing; a thread does what the real one's copy does, in its order,
/// a while after. Whatever has the names of both is ours in the end.
#[test]
fn the_old_one_is_gone_before_ours_has_its_names() {
    let bench = Bench::new("away");
    bench.old("cmd.exe");
    let (roots, exe) = (&bench.roots, bench.roots.old.place.join("lumbak.exe"));
    assert!(matches!(found(roots), Found { entry: false, shortcut: true, old: Old::Goes { .. } }) && old::starts(roots));
    let (done, started) = thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(700));
            fs::remove_file(&exe).unwrap();
            fs::remove_file(roots.shortcut()).unwrap();
            thread::sleep(Duration::from_millis(400));
            ok(unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(&roots.entry)) }).unwrap();
        });
        bench.install(None, 8)
    });
    let done = done.unwrap();
    assert!(done.left.is_empty() && !done.old_stays && started == 1, "{done:?}");
    assert!(matches!(found(roots), Found { entry: true, shortcut: true, old: Old::None }) && bench.text("DisplayVersion").is_some());
    assert_eq!(crate::wins::link(&roots.shortcut().display().to_string()).map(|link| link.args), Some(true));
}

/// (Windows' `where` doesn't know what it is asked, and ends badly.)
#[test]
fn an_old_one_that_does_not_go_stops_it() {
    let bench = Bench::new("stays");
    bench.old("where.exe");
    let (done, started) = bench.install(None, 8);
    assert!(matches!(done, Err(Trouble::Old)) && started == 0 && !bench.roots.place.exists());
    assert!(matches!(found(&bench.roots).old, Old::Goes { .. }) && fs::read(bench.roots.shortcut()).unwrap() == b"the old one's");
}

#[test]
fn an_uninstaller_that_is_not_in_its_place_is_not_run() {
    let bench = Bench::new("elsewhere");
    let uninstaller = bench.old("cmd.exe");
    fs::remove_file(uninstaller).unwrap();
    assert_eq!(found(&bench.roots).old, Old::Stays);
    let (done, started) = bench.install(None, 8);
    assert!(done.unwrap().old_stays && started == 1 && !old::starts(&bench.roots));
    assert!(bench.roots.old.place.join("lumbak.exe").exists() && found(&bench.roots).entry);
}

#[test]
fn a_first_one_that_does_not_run_leaves_nothing() {
    let bench = Bench::new("first");
    let (done, started) = bench.install(None, 0);
    assert!(matches!(done, Err(Trouble::Start(false))) && started == 1);
    assert!(!bench.roots.place.exists() && !found(&bench.roots).entry && !bench.roots.shortcut().exists());
}

#[test]
fn a_new_one_that_does_not_run_leaves_the_one_there_was() {
    let bench = Bench::new("back");
    fs::create_dir_all(&bench.roots.place).unwrap();
    fs::write(bench.roots.exe(), "the one before").unwrap();
    let (done, started) = bench.install(None, 0);
    assert!(matches!(done, Err(Trouble::Start(true))) && started == 2);
    assert!(fs::read(bench.roots.exe()).unwrap() == b"the one before" && names_in(&bench.roots.place) == [EXE]);
}

#[test]
fn a_place_that_can_not_be_written_is_told_before_anything_ends() {
    let bench = Bench::new("closed");
    fs::write(bench.dir.join("some place & more"), "a file where the folder would be").unwrap();
    let (done, started) = bench.install(None, 8);
    assert!(matches!(done, Err(Trouble::Write(..))) && started == 0);
}

#[test]
fn what_is_not_ours_stays_with_its_folder() {
    let bench = Bench::new("others");
    fs::create_dir_all(&bench.roots.place).unwrap();
    fs::create_dir(bench.roots.data.join("links")).unwrap();
    for file in [bench.roots.exe(), bench.roots.place.join("mine.txt"), bench.roots.data.join("mine.txt"), bench.roots.data.join("state.toml"), bench.roots.data.join(r"links\a.lnk")] {
        fs::write(file, "").unwrap();
    }
    let sign_in = bench.roots.data.join(r"claude\2");
    for sign_in in [&sign_in, &bench.roots.data.join(r"antigravity\2")] {
        fs::create_dir_all(sign_in).unwrap();
        fs::write(sign_in.join("a"), "").unwrap();
    }
    fs::create_dir(bench.roots.data.join(r"claude\empty")).unwrap();
    assert!(bench.remove(false).left.is_empty() && sign_in.join("a").exists());
    fs::write(bench.roots.exe(), "").unwrap();
    assert!(bench.remove(true).left.is_empty());
    assert_eq!((names_in(&bench.roots.place), names_in(&bench.roots.data)), (vec!["mine.txt".to_string()], vec!["mine.txt".to_string()]));
}

/// A junction, which needs no permission to be made. (By Windows' `cmd`: only here, with a path of the test's.)
#[test]
fn nothing_is_deleted_nor_written_through_a_link() {
    let bench = Bench::new("link");
    let real = bench.dir.join("real");
    fs::create_dir_all(&real).unwrap();
    fs::write(real.join(EXE), "somebody's").unwrap();
    fs::create_dir_all(bench.roots.place.parent().unwrap()).unwrap();
    let made = Command::new(system("cmd.exe")).args(["/d", "/c", "mklink", "/J"]).arg(&bench.roots.place).arg(&real).stdout(Stdio::null()).creation_flags(DETACHED_PROCESS.0).status().unwrap();
    assert!(made.success() && linked(&bench.roots.place));
    assert!(!bench.remove(false).left.is_empty());
    assert!(matches!(bench.install(None, 8).0, Err(Trouble::Linked(_))));
    assert_eq!((names_in(&real), fs::read(real.join(EXE)).unwrap()), (vec![EXE.to_string()], b"somebody's".to_vec()));
    fs::remove_dir(&bench.roots.place).unwrap();
}

#[test]
fn an_entry_with_something_under_it_is_not_ours_to_delete() {
    let bench = Bench::new("entry");
    let under = HSTRING::from(format!(r"{}\under", bench.roots.entry));
    ok(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &under, w!("a"), REG_DWORD.0, Some([0u8; 4].as_ptr().cast()), 4) }).unwrap();
    assert_eq!(bench.remove(false).left.len(), 1);
    ok(unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &under) }).unwrap();
}

/// The program's file, and a process that has no window to be asked through: it is waited for, and not killed.
#[test]
fn one_that_runs_from_the_place_is_found_by_its_file() {
    let bench = Bench::new("runs");
    fs::create_dir_all(&bench.roots.place).unwrap();
    fs::copy(system("ping.exe"), bench.roots.exe()).unwrap();
    assert!(running(&bench.roots.exe()).is_empty());
    let mut child = Command::new(bench.roots.exe()).args(["-n", "3", "127.0.0.1"]).stdout(Stdio::null()).creation_flags(DETACHED_PROCESS.0).spawn().unwrap();
    assert_eq!(running(&bench.roots.exe()).iter().map(|(pid, _)| *pid).collect::<Vec<_>>(), [child.id()]);
    assert!(end(&bench.roots.exe()).is_ok() && child.try_wait().unwrap().is_some());
}

/// As it goes for real: the copy (Windows' `cmd` here) starts what outlives it, and ends.
#[test]
fn the_copy_that_deletes_goes_after_it_ends() {
    let bench = Bench::new("goes");
    let at = bench.dir.join("goes.exe");
    let ping = system("ping.exe");
    let args: [&OsStr; 9] = ["/d".as_ref(), "/c".as_ref(), "start".as_ref(), "/b".as_ref(), ping.as_ref(), "-n".as_ref(), "4".as_ref(), "127.0.0.1".as_ref(), ">nul".as_ref()];
    let mut child = one_that_goes(&fs::read(system("cmd.exe")).unwrap(), &at, &args).unwrap();
    assert!(child.wait().unwrap().success() && at.exists());
    // (More than its own three seconds: what other tests start meanwhile has it open too.)
    let until = Instant::now() + Duration::from_secs(20);
    while at.exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!at.exists());
}

#[test]
fn the_version_is_read_from_the_file() {
    let version = |file: &[u8]| version_in(file).map(|v| v.to_string());
    assert_eq!(version(b"lumbak-version:lumbak-version:1.2.3-nightly.4; more").as_deref(), Some("1.2.3-nightly.4"));
    assert_eq!(version(b"lumbak-version:; lumbak-version:1.2;"), None);
}

#[test]
fn who_does_the_rest_is_told_only_whom_to_wait_for() {
    let args = |args: &[&str]| rest_args(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
    assert_eq!(args(&[REST, "42"]), Some(42));
    for bad in [&[REST][..], &[REST, "x"], &[REST, "42", r"C:\"], &["--take", "42"]] {
        assert_eq!(args(bad), None);
    }
}
