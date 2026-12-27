//! The old lumbak (v1) as a program: whether it is installed, having it gone, and its start with Windows. What is done with it and
//! when is `lumbak_core::install`'s; its settings, `crate::migrate`; the whole of it, `docs/MIGRATE.md`.
use crate::autostart;
use crate::install::{held, linked};
use lumbak_core::install::{self as plan, Old, OldRoots, Roots};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, io, thread};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, WIN32_ERROR};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW};
use windows::core::HSTRING;

/// Where v1 is on this PC, as its installer and its source have it.
pub(crate) fn roots(local: &Path) -> OldRoots {
    OldRoots {
        place: local.join("lumbak"),
        key: r"Software\lumbak\lumbak".into(),
        one: r"Local\lumbak-dock".into(),
        run: r"Software\Microsoft\Windows\CurrentVersion\Run".into(),
        approved: r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run".into(),
        value: "lumbak".into(),
        task: Some(format!("lumbak ({})", env::var("USERNAME").unwrap_or_default())),
    }
}

/// A text of a key of the user's, and what Windows said.
fn text(key: &str, value: &str) -> (WIN32_ERROR, Option<String>) {
    let (mut buf, mut bytes) = ([0u16; 1024], 2048);
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(value), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut bytes)) };
    (read, read.is_ok().then(|| String::from_utf16_lossy(&buf[..(bytes as usize / 2).saturating_sub(1)])))
}

/// How what has our name among the installed apps is uninstalled, if there is any.
pub(crate) fn entry(roots: &Roots) -> Option<String> {
    text(&roots.entry, "UninstallString").1
}

/// The old one, and whether it can be taken away.
pub fn found(roots: &Roots) -> Old {
    let folder = text(&roots.old.key, "").1.filter(|chosen| !chosen.is_empty()).map_or_else(|| roots.old.place.clone(), PathBuf::from);
    match plan::old(entry(roots).as_deref(), &folder) {
        Old::Goes { uninstaller, .. } if linked(&folder) || linked(&uninstaller) || !uninstaller.is_file() => Old::Stays,
        old => old,
    }
}

/// Whether its bar runs.
pub fn runs(roots: &Roots) -> bool {
    held(&roots.old.one)
}

/// How long it has to go: it closes its bar (5 s), and puts back in Windows all that it had changed.
const MOST: Duration = Duration::from_secs(120);

/// Run its uninstaller, which asks nothing with `/S` and keeps the settings, and wait until it has done. That program copies itself
/// among the temporary files and ends at once; what the copy deletes last is the entry, after the shortcuts and the start with Windows,
/// which have the names of ours. Whether it is all gone.
pub(crate) fn away(uninstaller: &Path, roots: &Roots) -> bool {
    // (Not in its folder, which it is to delete.)
    let begun = Command::new(uninstaller).arg("/S").current_dir(env::temp_dir()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    let Ok(mut child) = begun else { return false };
    let until = Instant::now() + MOST;
    while entry(roots).is_some() || runs(roots) {
        if Instant::now() > until || child.try_wait().is_ok_and(|end| end.is_some_and(|how| !how.success())) {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
    true
}

// ---- Its start with Windows

/// Whether it starts with Windows; and whether the value that says so is there, and is its.
fn started(at: &OldRoots) -> io::Result<(bool, bool)> {
    let (read, command) = text(&at.run, &at.value);
    if read == ERROR_FILE_NOT_FOUND || read == ERROR_PATH_NOT_FOUND {
        return Ok((false, false));
    }
    read.ok()?;
    let its = command.unwrap_or_default().to_ascii_lowercase().ends_with(r#"\lumbak.exe" --autostart"#);
    let (mut mark, mut bytes) = ([0u8; 16], 16);
    let marked = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(&at.approved), &HSTRING::from(&at.value), RRF_RT_REG_BINARY, None, Some(mark.as_mut_ptr().cast()), Some(&mut bytes)) }.is_ok();
    // (An odd first number is off.)
    Ok((its && !(marked && mark[0] & 1 == 1), its))
}

/// Whether it starts with Windows, to go on so with this one.
pub fn starts(roots: &Roots) -> bool {
    started(&roots.old).is_ok_and(|(on, _)| on)
}

/// It no longer starts with Windows; it goes on running if it does. A value of that name that isn't v1's is left, with the task.
/// (Its uninstaller does this by itself: it is for when that can't be run.)
pub(crate) fn stop_starting(at: &OldRoots) -> io::Result<()> {
    let (_, its) = started(at)?;
    if its {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(&at.run), &HSTRING::from(&at.value)) }.ok()?;
        if let Some(task) = &at.task {
            autostart::put(task, None)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Registry::{REG_BINARY, REG_SZ, RegDeleteKeyW, RegSetKeyValueW};
    use windows::core::w;

    /// A key of one test, under `HKCU\Software\lumbak-tests`, in place of both of Windows'. (And no task: it is the PC's.)
    struct Keys(OldRoots);

    impl Keys {
        fn new(test: &str) -> Keys {
            let key = format!(r"Software\lumbak-tests\{}-{test}", std::process::id());
            Keys(OldRoots { run: format!(r"{key}\run"), approved: format!(r"{key}\approved"), task: None, ..roots(Path::new("nowhere")) })
        }

        fn command(&self, text: &str) {
            let bytes: Vec<u8> = text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(&self.0.run), w!("lumbak"), REG_SZ.0, Some(bytes.as_ptr().cast()), bytes.len() as u32) }.ok().unwrap();
        }

        fn mark(&self, first: u8) {
            let mark = [first, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8];
            unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(&self.0.approved), w!("lumbak"), REG_BINARY.0, Some(mark.as_ptr().cast()), 12) }.ok().unwrap();
        }

        fn there(&self) -> bool {
            text(&self.0.run, "lumbak").1.is_some()
        }
    }

    impl Drop for Keys {
        fn drop(&mut self) {
            let above = self.0.run.trim_end_matches(r"\run").to_string();
            // (`lumbak-tests` stays, empty: another test may be making its own key in it, which fails while that is deleted.)
            for key in [&self.0.run, &self.0.approved, &above] {
                _ = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(key)) };
            }
        }
    }

    const V1: &str = r#""C:\Users\Some one\AppData\Local\lumbak\lumbak.exe" --autostart"#;

    #[test]
    fn it_starts_with_windows_no_more() {
        let keys = Keys::new("on");
        stop_starting(&keys.0).unwrap();
        keys.command(V1);
        assert_eq!(started(&keys.0).unwrap(), (true, true));
        stop_starting(&keys.0).unwrap();
        assert!(!keys.there() && started(&keys.0).unwrap() == (false, false));
    }

    #[test]
    fn one_turned_off_in_windows_was_off() {
        let keys = Keys::new("off");
        keys.command(V1);
        for (mark, on) in [(3, false), (2, true)] {
            keys.mark(mark);
            assert_eq!(started(&keys.0).unwrap(), (on, true));
        }
    }

    #[test]
    fn something_else_of_that_name_is_left() {
        let keys = Keys::new("other");
        keys.command(r#""C:\other\notlumbak.exe" --autostart"#);
        stop_starting(&keys.0).unwrap();
        assert!(keys.there());
    }
}
