use super::*;
use lumbak_core::migrate::{Goes, Stays};
use lumbak_core::settings::Look;
use std::os::windows::fs::OpenOptionsExt;

/// Two folders of one test, which go with it.
struct Bench(PathBuf);

impl Bench {
    fn new(test: &str) -> Bench {
        let dir = env::temp_dir().join(format!("lumbak2-migrate-{}-{test}", std::process::id()));
        _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("old")).unwrap();
        Bench(dir)
    }

    fn old(&self) -> PathBuf {
        self.0.join("old")
    }

    fn new_one(&self) -> PathBuf {
        self.0.join("new")
    }

    /// An old one with a pin, a bar against the edge and a magnifier.
    fn fill(&self) {
        fs::write(self.old().join("settings.json"), r#"{"floating":false,"fullWidth":true,"magnify":true,"updates":"stable","schema":5}"#).unwrap();
        fs::write(self.old().join("state.json"), r#"{"pins":[{"app":"C:\\a.exe","name":"A"}]}"#).unwrap();
    }

    /// The files of the old one, with what they have.
    fn all_old(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let mut all: Vec<_> = fs::read_dir(self.old()).unwrap().flatten().map(|e| (e.path(), fs::read(e.path()).unwrap_or_default())).collect();
        all.sort();
        all
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn what_the_old_one_had_is_ours_and_the_old_one_is_as_it_was() {
    let bench = Bench::new("round");
    bench.fill();
    let before = bench.all_old();
    let report = bring(&bench.old(), &bench.new_one(), false).unwrap();
    assert!(report.brought.contains(&(Goes::Pins, 1)) && report.left == [(Stays::Magnifier, 1)] && !report.damaged);
    assert_eq!((Settings::load(&bench.new_one()).look, State::load(&bench.new_one()).pins), (Look::Base, vec![r"C:\a.exe".to_string()]));
    assert_eq!(bench.all_old(), before);
}

#[test]
fn settings_that_are_there_stay_unless_told_otherwise() {
    let bench = Bench::new("there");
    bench.fill();
    let mine = Settings { look: Look::Windows10, ..Settings::default() };
    mine.save(&bench.new_one()).unwrap();
    State { pins: vec!["mine".into()], update_asked: 7, ..State::default() }.save(&bench.new_one()).unwrap();
    assert_eq!(bring(&bench.old(), &bench.new_one(), false).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
    assert_eq!((Settings::load(&bench.new_one()), State::load(&bench.new_one()).pins), (mine, vec!["mine".to_string()]));
    bring(&bench.old(), &bench.new_one(), true).unwrap();
    let state = State::load(&bench.new_one());
    assert_eq!((Settings::load(&bench.new_one()).look, state.pins, state.update_asked), (Look::Base, vec![r"C:\a.exe".to_string(), "mine".into()], 7));
}

/// A shortcut the old one made is ours before its folder goes; one that isn't there any more is no pin.
#[test]
fn a_pin_to_a_shortcut_of_the_old_one_outlives_its_folder() {
    let bench = Bench::new("links");
    let at = |name: &str| bench.old().join("links").join(name).display().to_string().replace('\\', r"\\");
    fs::create_dir(bench.old().join("links")).unwrap();
    fs::write(bench.old().join(r"links\Work.lnk"), "a shortcut").unwrap();
    fs::write(bench.old().join("state.json"), format!(r#"{{"pins":[{{"app":"{}"}},{{"app":"{}"}},{{"app":"C:\\a.exe"}}]}}"#, at("Work.lnk"), at("gone.lnk"))).unwrap();
    bring(&bench.old(), &bench.new_one(), false).unwrap();
    let ours = bench.new_one().join(r"links\Work.lnk");
    fs::remove_dir_all(bench.old()).unwrap();
    assert_eq!((State::load(&bench.new_one()).pins, fs::read(&ours).unwrap()), (vec![ours.display().to_string(), r"C:\a.exe".into()], b"a shortcut".to_vec()));
}

/// A junction, which needs no permission to be made. (By Windows' `cmd`: only here, with paths of the test's.)
fn junction(at: &Path, to: &Path) {
    let cmd = Path::new(&env::var_os("SystemRoot").unwrap()).join(r"System32\cmd.exe");
    let made = std::process::Command::new(cmd).args(["/d", "/c", "mklink", "/J"]).arg(at).arg(to).stdout(std::process::Stdio::null()).status().unwrap();
    assert!(made.success() && linked(at));
}

#[test]
fn the_old_folder_goes_whole_and_nothing_a_link_in_it_leads_to() {
    let bench = Bench::new("forget");
    let (roaming, other) = (bench.0.join("roaming"), bench.0.join("somebody's"));
    let old = roaming.join("lumbak");
    for folder in [old.join(r"profiles\deep"), roaming.join("lumbak2"), other.clone()] {
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.json"), "{}").unwrap();
    }
    let only_read = old.join("settings.json");
    fs::write(&only_read, "{}").unwrap();
    let mut how = fs::metadata(&only_read).unwrap().permissions();
    how.set_readonly(true);
    fs::set_permissions(&only_read, how).unwrap();
    junction(&old.join("a link"), &other);
    assert_eq!(all_of(&old).iter().filter(|one| matches!(one, Gone::File(_))).count(), 2);
    assert_eq!(forget(&old, &roaming).unwrap(), 0);
    assert!(!old.exists() && other.join("a.json").exists() && roaming.join(r"lumbak2\a.json").exists());
    assert_eq!(forget(&old, &roaming).unwrap(), 0);
    // (And when the folder itself is one.)
    junction(&old, &other);
    assert_eq!(forget(&old, &roaming).unwrap(), 0);
    assert!(!linked(&old) && other.join("a.json").exists());
}

#[test]
fn what_is_in_use_stays_and_the_rest_goes() {
    let bench = Bench::new("in use");
    let old = bench.0.join("lumbak");
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("a"), "").unwrap();
    let held = fs::OpenOptions::new().write(true).create(true).truncate(true).share_mode(0).open(old.join("held")).unwrap();
    assert_eq!(forget(&old, &bench.0).unwrap(), 2); // (it, and its folder)
    drop(held);
    assert!(!old.join("a").exists() && old.join("held").exists());
}

#[test]
fn no_other_folder_is_deleted() {
    let bench = Bench::new("refused");
    bench.fill();
    for (old, roaming) in [(bench.old(), bench.0.clone()), (bench.0.clone(), bench.0.clone()), (bench.old(), bench.old())] {
        assert!(forget(&old, &roaming).is_err());
    }
    assert_eq!(bench.all_old().len(), 2);
}

/// The settings can't be written (there is a folder of their name): the state was, and goes back.
#[test]
fn a_failure_half_way_leaves_all_as_it_was() {
    let bench = Bench::new("half");
    bench.fill();
    fs::create_dir_all(bench.new_one().join("settings.toml")).unwrap();
    let mine = State { pins: vec!["mine".into()], welcomed: true, ..State::default() };
    mine.save(&bench.new_one()).unwrap();
    assert!(bring_onto(&bench.old(), &bench.new_one(), &Settings::default(), &mine).is_err());
    assert_eq!(State::load(&bench.new_one()), mine);
}

#[test]
fn with_no_old_one_nothing_is_written() {
    let bench = Bench::new("none");
    for old in [bench.old(), bench.0.join("not there")] {
        assert!(found(&old, &Settings::default()).unwrap().is_none());
        assert_eq!(bring(&old, &bench.new_one(), true).unwrap_err().kind(), io::ErrorKind::NotFound);
    }
    assert!(!bench.new_one().exists());
}

#[test]
fn one_that_is_there_and_cant_be_read_is_not_taken_for_an_empty_one() {
    let bench = Bench::new("busy");
    bench.fill();
    fs::remove_file(bench.old().join("state.json")).unwrap();
    fs::create_dir(bench.old().join("state.json")).unwrap();
    assert!(found(&bench.old(), &Settings::default()).is_err() && bring(&bench.old(), &bench.new_one(), true).is_err() && !bench.new_one().exists());
}

#[test]
fn a_broken_file_or_one_too_big_brings_what_the_other_has() {
    let bench = Bench::new("broken");
    bench.fill();
    fs::write(bench.old().join("settings.json"), b"\0\xff\0").unwrap();
    let had = found(&bench.old(), &Settings::default()).unwrap().unwrap();
    assert_eq!((had.settings, had.state.pins.len(), had.report.damaged), (Settings::default(), 1, true));
    fs::File::create(bench.old().join("settings.json")).unwrap().set_len(LARGEST + 1).unwrap();
    assert!(bring(&bench.old(), &bench.new_one(), false).unwrap().damaged);
}

#[test]
fn the_old_folder_is_never_the_new_one() {
    let bench = Bench::new("same");
    bench.fill();
    let before = bench.all_old();
    for new in [bench.old(), bench.old().join("in it"), PathBuf::from(bench.old().to_string_lossy().to_uppercase())] {
        assert_eq!(bring(&bench.old(), &new, true).unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }
    assert_eq!(bench.all_old(), before);
}
