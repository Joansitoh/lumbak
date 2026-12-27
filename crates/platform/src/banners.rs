//! Windows' own notification banners, off while the pill tells of the notifications. From v1's
//! `popups/banners.rs`; what to turn off and what to give back is decided in `lumbak_core::banners`.
//!
//! The switch is each app's "Show notification banners" in Windows' settings: the value `ShowBanner` (a DWORD, 0
//! is off, none is on) of `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\<its id>`. The
//! notifications still reach the notification center. Windows makes that key as an app notifies for the first
//! time: that banner is Windows', and then it is off.
//!
//! **What is turned off is on disk before** (`banners.toml` in the folder the app gives), and whoever finds it
//! can give it back: this process on its way out ([`restore`]), the guard ([`left_by`]), the next start, or
//! `--restore`, even with lumbak running (which then turns no more off until the option is chosen again).
//! No key is ever made or removed, only that one value: v1 did both, and it took the empty keys that were left
//! for apps, whose value nobody gave back.
//!
//! **All of an app's**, from the menu of one of its notifications ([`hush`]), are another switch of the same key: `Enabled` (a DWORD, 0 is off),
//! the first of its page in Windows' settings. Only by the user's click, and it is theirs from then on: nothing of it is written down.
//!
//! None of this waits on Explorer: some ms of registry and a small file. Any thread.

use crate::taskbar::Turn;
use lumbak_core::banners::{App, Plan, Record, Switch};
use std::io::{self, ErrorKind};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;
use windows::Win32::Foundation::{ERROR_NO_MORE_ITEMS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_DWORD, REG_SAM_FLAGS, RRF_RT_REG_DWORD, RegDeleteValueW, RegEnumKeyExW,
    RegGetValueW, RegOpenKeyExW, RegQueryInfoKeyW, RegSetValueExW,
};
use windows::core::{HSTRING, Owned, PCWSTR, PWSTR, w};

/// Under `HKEY_CURRENT_USER`. (The tests have one of their own: they never see a real app's.)
const SETTINGS: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";

/// This process has turned banners off, and nobody has given them back that it knows of.
static GOING: AtomicBool = AtomicBool::new(false);
/// It is on its way out: no more are turned off.
static CLOSED: AtomicBool = AtomicBool::new(false);

/// Turn off the banners of every app the pill hears of, but the ones the user has a say in. Again, after each
/// notification: an app may have notified for the first time, or the user changed a switch. It answers what it did.
pub fn take(dir: &Path) -> io::Result<Plan> {
    let _turn = turn()?;
    if CLOSED.load(SeqCst) {
        return Ok(Plan::default());
    }
    let plan = take_in(SETTINGS, dir, std::process::id(), GOING.load(SeqCst))?;
    GOING.store(true, SeqCst);
    Ok(plan)
}

/// Give them back and go on running. `forget`: the option went off, so the next time it is chosen starts anew.
pub fn give_back(dir: &Path, forget: bool) -> io::Result<Plan> {
    let _turn = turn()?;
    GOING.store(false, SeqCst);
    give_back_in(SETTINGS, dir, forget, None)
}

/// Give them back and turn no more off: on exit, from the panic hook, `--restore`. Any number of times. False:
/// not all of it; the file stays, for the guard or the next start.
pub fn restore(dir: &Path) -> bool {
    CLOSED.store(true, SeqCst);
    turn().and_then(|_turn| give_back_in(SETTINGS, dir, false, None)).is_ok()
}

/// `restore` for the guard of process `pid`: only what that one left behind.
pub(crate) fn left_by(dir: &Path, pid: u32) -> bool {
    turn().and_then(|_turn| give_back_in(SETTINGS, dir, false, Some(pid))).is_ok()
}

/// What [`take`] would turn off with nothing written down. Changes nothing.
pub fn rehearse() -> io::Result<Vec<String>> {
    Ok(Record::default().take(0, &apps(SETTINGS)?).off)
}

/// No notification of the app with that id comes any more. What its switch said before, for [`unhush`] to put it back (none: nothing). An
/// error, and nothing written, where the id isn't one key's name or Windows has no settings for it: none is made.
pub fn hush(id: &str) -> io::Result<Option<u32>> {
    hush_in(SETTINGS, id)
}

/// They come again, as before.
pub fn unhush(id: &str, was: Option<u32>) -> io::Result<()> {
    unhush_in(SETTINGS, id, was)
}

fn own_key(root: &str, id: &str) -> io::Result<Owned<HKEY>> {
    if !lumbak_core::banners::one_key(id) {
        return Err(ErrorKind::InvalidInput.into());
    }
    open(HKEY_CURRENT_USER, &format!(r"{root}\{id}"), KEY_READ | KEY_SET_VALUE)
}

fn hush_in(root: &str, id: &str) -> io::Result<Option<u32>> {
    let key = own_key(root, id)?;
    let was = number(*key, w!("Enabled"))?;
    ok(unsafe { RegSetValueExW(*key, w!("Enabled"), None, REG_DWORD, Some(&0u32.to_le_bytes())) })?;
    Ok(was)
}

fn unhush_in(root: &str, id: &str, was: Option<u32>) -> io::Result<()> {
    let key = own_key(root, id)?;
    match was {
        Some(v) => ok(unsafe { RegSetValueExW(*key, w!("Enabled"), None, REG_DWORD, Some(&v.to_le_bytes())) }),
        None => there(ok(unsafe { RegDeleteValueW(*key, w!("Enabled")) })).map(|_| ()),
    }
}

/// Between threads and between processes: an old lumbak's guard gives back while a new one takes.
fn turn() -> io::Result<Turn> {
    Turn::take(w!(r"Local\lumbak2-banners"), Duration::from_secs(1)).ok_or_else(|| ErrorKind::TimedOut.into())
}

fn take_in(root: &str, dir: &Path, owner: u32, going: bool) -> io::Result<Plan> {
    let found = Record::load(dir)?;
    // Somebody (`--restore`) gave back what we had turned off: that stands.
    if going && found.as_ref().is_none_or(|r| r.owner != owner) {
        return Ok(Plan::default());
    }
    let record = found.unwrap_or_default();
    let mut apps = apps(root)?;
    // One removed while they are listed can hide another: those written down are asked for by name.
    for id in record.ours.iter().map(|(id, _)| id).chain(&record.theirs) {
        if !apps.iter().any(|a| a.id == *id) {
            apps.extend(look(root, id)?);
        }
    }
    carry_out(root, dir, &record, record.take(owner, &apps))
}

/// `of`: only if that process turned them off.
fn give_back_in(root: &str, dir: &Path, forget: bool, of: Option<u32>) -> io::Result<Plan> {
    let Some(record) = Record::load(dir)?.filter(|r| of.is_none_or(|pid| r.owner == pid)) else { return Ok(Plan::default()) };
    // One that can't be read is tried all the same, and stays written down if it can't be written either.
    let now = |id: &str| look(root, id).map_or(Some(Switch::Off), |app| app.map(|a| a.switch));
    carry_out(root, dir, &record, record.give_back(forget, now))
}

/// The order is what makes it safe (see `Plan`).
fn carry_out(root: &str, dir: &Path, was: &Record, mut plan: Plan) -> io::Result<Plan> {
    let mut failed = None;
    for (id, switch) in std::mem::take(&mut plan.back) {
        match put(root, &id, switch) {
            Ok(()) => plan.back.push((id, switch)),
            // Still ours to give back, and whoever answers for it stays the same.
            Err(e) => {
                plan.record.owner = was.owner;
                plan.record.ours.push((id, switch));
                failed = Some(e);
            }
        }
    }
    if plan.record != *was {
        plan.record.save(dir)?;
    }
    for id in &plan.off {
        if let Err(e) = put(root, id, Switch::Off) {
            failed = Some(e);
        }
    }
    failed.map_or(Ok(plan), Err)
}

// ---- Windows' switches

fn ok(e: WIN32_ERROR) -> io::Result<()> {
    if e.is_ok() { Ok(()) } else { Err(io::Error::from_raw_os_error(e.0 as i32)) }
}

/// None: there is no such thing.
fn there<T>(r: io::Result<T>) -> io::Result<Option<T>> {
    match r {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        r => r.map(Some),
    }
}

fn open(under: HKEY, path: &str, to: REG_SAM_FLAGS) -> io::Result<Owned<HKEY>> {
    let mut key = HKEY::default();
    ok(unsafe { RegOpenKeyExW(under, &HSTRING::from(path), None, to, &mut key) })?;
    Ok(unsafe { Owned::new(key) })
}

/// Every app with settings of its own.
fn apps(root: &str) -> io::Result<Vec<App>> {
    let mut all = Vec::new();
    walk(&*open(HKEY_CURRENT_USER, root, KEY_READ)?, "", &mut all)?;
    Ok(all)
}

/// An id with backslashes (a program's path) is keys inside keys, so an app is a key that holds values.
fn walk(key: &HKEY, id: &str, all: &mut Vec<App>) -> io::Result<()> {
    let mut values = 0;
    ok(unsafe { RegQueryInfoKeyW(*key, None, None, None, None, None, None, Some(&mut values), None, None, None, None) })?;
    if !id.is_empty() && values > 0 {
        all.push(read(*key, id));
    }
    for i in 0.. {
        let mut name = [0u16; 256]; // (a key's name has 255 at most)
        let mut n = name.len() as u32;
        match unsafe { RegEnumKeyExW(*key, i, Some(PWSTR(name.as_mut_ptr())), &mut n, None, None, None, None) } {
            ERROR_NO_MORE_ITEMS => break,
            e => ok(e)?,
        }
        let name = String::from_utf16_lossy(&name[..n as usize]);
        // (One that goes meanwhile is left out.)
        if let Some(sub) = there(open(*key, &name, KEY_READ))? {
            walk(&sub, &if id.is_empty() { name } else { format!(r"{id}\{name}") }, all)?;
        }
    }
    Ok(())
}

/// None: Windows has no settings for it (any more).
fn look(root: &str, id: &str) -> io::Result<Option<App>> {
    Ok(there(open(HKEY_CURRENT_USER, &format!(r"{root}\{id}"), KEY_READ))?.map(|key| read(*key, id)))
}

/// None: it isn't there.
fn number(key: HKEY, name: PCWSTR) -> io::Result<Option<u32>> {
    let (mut v, mut size) = (0u32, 4);
    there(ok(unsafe { RegGetValueW(key, None, name, RRF_RT_REG_DWORD, None, Some((&raw mut v).cast()), Some(&mut size)) })).map(|r| r.map(|()| v))
}

fn read(key: HKEY, id: &str) -> App {
    let number = |name| number(key, name);
    let off = |name| matches!(number(name), Ok(Some(0)));
    let (switch, known) = match number(w!("ShowBanner")) {
        Ok(None) => (Switch::Unset, true),
        Ok(Some(0)) => (Switch::Off, true),
        Ok(Some(_)) => (Switch::On, true),
        // No number: whatever it is, it isn't ours to write over.
        Err(_) => (Switch::On, false),
    };
    // Its switches for "notifications" at all and for "in the notification center".
    App { id: id.into(), switch, told: known && !off(w!("Enabled")) && !off(w!("ShowInActionCenter")) }
}

/// Only where Windows has settings for the app: one that is gone gets nothing, and that is no error.
fn put(root: &str, id: &str, switch: Switch) -> io::Result<()> {
    let Some(key) = there(open(HKEY_CURRENT_USER, &format!(r"{root}\{id}"), KEY_SET_VALUE))? else { return Ok(()) };
    let name = w!("ShowBanner");
    let set = |v: u32| ok(unsafe { RegSetValueExW(*key, name, None, REG_DWORD, Some(&v.to_le_bytes())) });
    match switch {
        Switch::Unset => there(ok(unsafe { RegDeleteValueW(*key, name) })).map(|_| ()),
        Switch::On => set(1),
        Switch::Off => set(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use windows::Win32::System::Registry::{RegDeleteTreeW, RegSetKeyValueW};

    /// All of an app's go off and come back as they were; nothing else of it is touched, and no key is made nor reached that isn't an app's.
    #[test]
    fn an_app_is_hushed_and_heard_again_as_it_was() {
        struct Gone(String);
        impl Drop for Gone {
            fn drop(&mut self) {
                _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(&self.0)) };
            }
        }
        let b = Gone(format!(r"Software\lumbak-tests\hush-{}", std::process::id()));
        let write = |id: &str, name: PCWSTR, v: u32| ok(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(format!(r"{}\{id}", b.0)), name, REG_DWORD.0, Some((&raw const v).cast()), 4) }).unwrap();
        let read = |id: &str, name: PCWSTR| number(*open(HKEY_CURRENT_USER, &format!(r"{}\{id}", b.0), KEY_READ).unwrap(), name).unwrap();
        write("Acme.Chat!App", w!("ShowBanner"), 1);
        write("on", w!("Enabled"), 1);
        write(PATH, w!("ShowBanner"), 1);
        for (id, was) in [("Acme.Chat!App", None), ("on", Some(1))] {
            assert_eq!(hush_in(&b.0, id).unwrap(), was);
            assert_eq!(read(id, w!("Enabled")), Some(0));
            unhush_in(&b.0, id, was).unwrap();
            assert_eq!(read(id, w!("Enabled")), was);
        }
        assert_eq!(read("Acme.Chat!App", w!("ShowBanner")), Some(1));
        assert!(hush_in(&b.0, "nobody").is_err() && open(HKEY_CURRENT_USER, &format!(r"{}\nobody", b.0), KEY_READ).is_err());
        assert!(["", PATH, r"..\on"].into_iter().all(|id| hush_in(&b.0, id).is_err()));
        assert_eq!(read(PATH, w!("Enabled")), None);
    }

    /// A made-up settings key and a folder, of one test; both go with it.
    struct Bench(String, PathBuf);

    impl Bench {
        fn new(test: &str) -> Bench {
            let name = format!("lumbak2-tests-{}-{test}", std::process::id());
            let dir = std::env::temp_dir().join(&name);
            _ = std::fs::create_dir_all(&dir);
            Bench(format!(r"Software\{name}"), dir)
        }

        fn write(&self, id: &str, name: PCWSTR, v: u32) {
            let key = HSTRING::from(format!(r"{}\{id}", self.0));
            ok(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &key, name, REG_DWORD.0, Some((&raw const v).cast()), 4) }).unwrap();
        }

        /// An app that has notified.
        fn app(&self, id: &str) {
            self.write(id, w!("PeriodicNotificationCount"), 1);
        }

        fn switch(&self, id: &str) -> Option<Switch> {
            look(&self.0, id).unwrap().map(|a| a.switch)
        }

        fn take(&self, owner: u32, going: bool) -> Vec<String> {
            take_in(&self.0, &self.1, owner, going).unwrap().off
        }

        fn give_back(&self, forget: bool, of: Option<u32>) {
            give_back_in(&self.0, &self.1, forget, of).unwrap();
        }

        fn file(&self) -> bool {
            self.1.join("banners.toml").exists()
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(&self.0)) };
            _ = std::fs::remove_dir_all(&self.1);
        }
    }

    const PATH: &str = r"{1}\Acme\acme.exe";

    #[test]
    fn off_and_back_as_each_was() {
        let b = Bench::new("round");
        b.app(PATH);
        b.write("on", w!("ShowBanner"), 1);
        b.write("off", w!("ShowBanner"), 0);
        assert_eq!(b.take(7, false), ["on", PATH]);
        assert_eq!([b.switch(PATH), b.switch("on"), b.switch("off")], [Some(Switch::Off); 3]);
        b.give_back(true, None);
        assert_eq!([b.switch(PATH), b.switch("on"), b.switch("off")], [Some(Switch::Unset), Some(Switch::On), Some(Switch::Off)]);
        assert!(!b.file());
    }

    #[test]
    fn a_key_that_only_holds_others_is_no_app() {
        let b = Bench::new("path");
        b.app(PATH);
        assert_eq!(apps(&b.0).unwrap().iter().map(|a| &a.id[..]).collect::<Vec<_>>(), [PATH]);
    }

    #[test]
    fn one_the_pill_does_not_hear_of_is_left() {
        let b = Bench::new("unheard");
        b.write("center", w!("ShowInActionCenter"), 0);
        b.write("all", w!("Enabled"), 0);
        assert!(b.take(7, false).is_empty());
    }

    #[test]
    fn the_guard_gives_back_only_its_own() {
        let b = Bench::new("guard");
        b.app("a");
        b.take(7, false);
        b.give_back(false, Some(8));
        assert_eq!(b.switch("a"), Some(Switch::Off));
        b.give_back(false, Some(7));
        assert_eq!(b.switch("a"), Some(Switch::Unset));
        assert!(!b.file());
    }

    #[test]
    fn given_back_by_somebody_else_it_stands() {
        let b = Bench::new("restored");
        b.app("a");
        b.take(7, false);
        b.give_back(false, None); // `--restore`, in another process
        assert!(b.take(7, true).is_empty());
        assert_eq!(b.switch("a"), Some(Switch::Unset));
    }

    #[test]
    fn an_app_gone_meanwhile_is_not_made_again() {
        let b = Bench::new("gone");
        b.app("a");
        b.app("b");
        b.take(7, false);
        ok(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(format!(r"{}\a", b.0))) }).unwrap();
        b.give_back(false, None);
        assert_eq!([b.switch("a"), b.switch("b")], [None, Some(Switch::Unset)]);
    }

    #[test]
    fn what_cannot_be_written_down_is_not_turned_off() {
        let b = Bench::new("unwritten");
        b.app("a");
        let file = b.1.join("not-a-folder");
        std::fs::write(&file, "").unwrap();
        assert!(take_in(&b.0, &file, 7, false).is_err());
        assert_eq!(b.switch("a"), Some(Switch::Unset));
    }
}
