//! Bringing what the old lumbak (v1) had: its two files are read, and ours written from them. What goes over and what doesn't
//! is `lumbak_core::migrate`'s; the whole of it, `docs/MIGRATE.md`.
//!
//! The old folder is only read, until the user has answered what to bring: then [`forget`] deletes it. The folders come from who
//! calls, so the tests have theirs. No name, path or text of the user's is in what is answered here: only kinds, and how many.
use crate::install::linked;
use lumbak_core::migrate::{LARGEST, LINKS, Old, Report, is_its_folder, onto, read, rehome};
use lumbak_core::settings::Settings;
use lumbak_core::state::State;
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs, thread};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT};

/// The user's folder of programs' settings: `%APPDATA%`.
pub fn roaming() -> Option<PathBuf> {
    env::var_os("APPDATA").map(PathBuf::from).filter(|p| p.is_absolute())
}

/// Where v1 keeps its own on this PC: `%APPDATA%\lumbak`.
pub fn old_folder() -> Option<PathBuf> {
    roaming().map(|p| p.join("lumbak"))
}

/// What the old lumbak of that folder had, over the settings there are `here`. None: there is none. (An error: there is, and it
/// can't be read now.)
pub fn found(old: &Path, here: &Settings) -> io::Result<Option<Old>> {
    let (settings, state) = (text(&old.join("settings.json"))?, text(&old.join("state.json"))?);
    Ok((settings.is_some() || state.is_some()).then(|| read(settings.as_deref(), state.as_deref(), here)))
}

/// Write what the old one had to `new`, our data folder. With settings there already it is an error (`AlreadyExists`) and nothing
/// is touched, unless `over`; what was arranged there on the bar stays, after what comes. Nothing there to bring is `NotFound`.
///
/// For when no lumbak runs with that folder: one that does has [`bring_onto`].
pub fn bring(old: &Path, new: &Path, over: bool) -> io::Result<Report> {
    if !over && Settings::are_there(new) {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "there are settings already"));
    }
    bring_onto(old, new, &Settings::load(new), &State::load(new)).map(|had| had.report)
}

/// No shortcut is so big, by far.
const LINK_MOST: u64 = 1 << 20;

/// The same for the lumbak that runs with `new`, over the settings and the state it has in its memory. Written, and answered: they
/// are the ones it has from now on, and what to bring isn't asked again. If it fails they are as they were, on the disk too.
pub fn bring_onto(old: &Path, new: &Path, settings: &Settings, state: &State) -> io::Result<Old> {
    // (Windows takes a path in any case.)
    let whole = |p: &Path| std::path::absolute(p).map(|p| PathBuf::from(p.to_string_lossy().to_lowercase()));
    if whole(new)?.starts_with(whole(old)?) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "the new folder is the old one"));
    }
    let had = found(old, settings)?.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "there is no old lumbak"))?;
    // What a pin has in the old folder comes too: that one is going to be deleted.
    let (old, new, mut brought) = (std::path::absolute(old)?, &std::path::absolute(new)?, had.state);
    let there = !linked(&old.join(LINKS));
    let copies = rehome(&mut brought, &old, new, |link| there && fs::symlink_metadata(link).is_ok_and(|file| file.is_file() && file.len() <= LINK_MOST));
    if !copies.is_empty() {
        fs::create_dir_all(new.join(LINKS))?;
    }
    for (from, to) in copies {
        fs::write(to, fs::read(from)?)?;
    }
    let had = Old { state: onto(brought, State { moved: true, ..state.clone() }), ..had };
    // (The settings last: once they are there it is done, and until then it can be asked for again.)
    had.state.save(new)?;
    had.settings.save(new).inspect_err(|_| _ = state.save(new))?;
    Ok(had)
}

// ---- The old folder goes

/// What there is in the old folder, and itself, in the order it can be deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gone {
    File(PathBuf),
    /// Or a link to one: the link goes, and what it leads to isn't looked at.
    Folder(PathBuf),
}

/// All that would be deleted with that folder. Nothing, if it isn't there.
pub fn all_of(old: &Path) -> Vec<Gone> {
    fn look(at: PathBuf, all: &mut Vec<Gone>) {
        let Ok(what) = fs::symlink_metadata(&at) else { return };
        if what.file_attributes() & FILE_ATTRIBUTE_DIRECTORY.0 == 0 {
            return all.push(Gone::File(at));
        }
        // (Whatever kind of link it is, or a folder that is really somewhere else.)
        if what.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0 {
            fs::read_dir(&at).into_iter().flatten().flatten().for_each(|inside| look(inside.path(), all));
        }
        all.push(Gone::Folder(at));
    }
    let mut all = Vec::new();
    look(old.to_path_buf(), &mut all);
    all
}

/// Delete the folder of the old one's settings, with all that is in it: what to bring from it was answered. `old` is refused if it isn't
/// `lumbak` right in `roaming`. What can't be deleted stays, and the rest goes; answered is how many stay. Not on the thread that draws.
pub fn forget(old: &Path, roaming: &Path) -> io::Result<usize> {
    if !is_its_folder(old, roaming) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "that is not the old lumbak's folder"));
    }
    let gone = |one: &Gone| {
        let (Gone::File(at) | Gone::Folder(at)) = one;
        // (Looked at again: nothing is deleted through a link.)
        if at != old && at.parent().is_none_or(linked) {
            return false;
        }
        let done = if matches!(one, Gone::File(_)) { fs::remove_file(at) } else { fs::remove_dir(at) };
        done.is_ok() || fs::symlink_metadata(at).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    };
    let mut all = all_of(old);
    // (An antivirus may have one open for a moment.)
    for again in 0..5 {
        if again > 0 {
            thread::sleep(Duration::from_millis(200));
        }
        all.retain(|one| !gone(one));
        if all.is_empty() {
            break;
        }
    }
    Ok(all.len())
}

/// All of a file of v1's; None if it isn't there. One that is busy (v1 saving, an antivirus) is tried again for a moment.
fn text(path: &Path) -> io::Result<Option<String>> {
    let mut tries = 0;
    loop {
        // (None of v1's is so big: one that is counts as one that makes no sense.)
        match fs::metadata(path).and_then(|file| if file.len() > LARGEST { Ok(Vec::new()) } else { fs::read(path) }) {
            Ok(all) => return Ok(Some(String::from_utf8_lossy(&all).into_owned())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) if tries == 9 => return Err(e),
            Err(_) => tries += 1,
        }
        thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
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
}
