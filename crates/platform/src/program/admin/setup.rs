//! Putting the helper in its place, and taking it away. This runs as an administrator, with the user's consent, for a moment.
//!
//! What it leaves behind runs as one every day, so none of it can be anything the user's other programs can change: the file is a copy
//! in a folder only administrators write in, of this very process' own file and no other; and the task is theirs too.
use super::programs_folder;
use crate::install::linked;
use crate::update::{patiently, rename};
use crate::{autostart, wins};
use lumbak_core::admin::{EXE, PLACE, Sid, folder, is_theirs, task, task_rights, task_xml};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::path::Path;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, GENERIC_WRITE, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows::Win32::Security::{DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, SetFileSecurityW};
use windows::Win32::Storage::FileSystem::{CREATE_NEW, CreateDirectoryW, CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_NONE, FILE_SHARE_READ, GetFinalPathNameByHandleW, VOLUME_NAME_NT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::K32GetMappedFileNameW;
use windows::Win32::System::TaskScheduler::{TASK_CREATE, TASK_LOGON_INTERACTIVE_TOKEN};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, HSTRING};

/// (An error is the step that went wrong, for `last.log`: nobody hears what this process says.)
pub(super) fn on(user: &Sid) -> Result<(), i32> {
    let programs = programs_folder().map_err(|_| 10)?;
    let me = std::env::current_exe().and_then(|exe| itself(&exe)).map_err(|_| 11)?;
    off(user)?;
    let done = put(&programs, user, &me, PLACE).map_err(|_| 12).and_then(|_| {
        let exe = folder(&programs, user).join(EXE);
        register(&exe, user).map_err(|_| 13).and_then(|theirs| if theirs { Ok(()) } else { Err(14) })
    });
    // Half of it is worse than none.
    done.inspect_err(|_| _ = off(user))
}

pub(super) fn off(user: &Sid) -> Result<(), i32> {
    let name = BSTR::from(task(user));
    // (The helper that runs ends with it. No task there is as it should be.)
    let gone = autostart::in_tasks(|root| unsafe {
        if let Ok(task) = root.GetTask(&name) {
            _ = task.Stop(0);
        }
        root.DeleteTask(&name, 0).or_else(|e| if e.code() == ERROR_FILE_NOT_FOUND.to_hresult() { Ok(()) } else { Err(e) })
    });
    let programs = programs_folder().map_err(|_| 10)?;
    take(&programs, user).map_err(|_| 20).and(gone.map_err(|_| 21))
}

/// The task as it is to be, and whether it is the administrators'.
fn register(exe: &Path, user: &Sid) -> windows::core::Result<bool> {
    let (name, xml, rights) = (BSTR::from(task(user)), BSTR::from(task_xml(exe, user)), VARIANT::from(task_rights(user).as_str()));
    let none = VARIANT::default();
    // (Only a new one: one that somebody put there meanwhile would be theirs to change.)
    autostart::in_tasks(|root| unsafe {
        let made = root.RegisterTask(&name, &xml, TASK_CREATE.0, &none, &none, TASK_LOGON_INTERACTIVE_TOKEN, &rights)?;
        Ok(is_theirs(&made.GetSecurityDescriptor((OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION).0 as i32)?.to_string()))
    })
}

/// What this process runs, read from its own file. By its path alone it could be another by now: that folder is the user's, and
/// one of their programs may have changed the file between their yes and this. So the file is held, that nobody moves it
/// nor puts another there, and then Windows is asked for the name of what this process runs: only one file can have it.
fn itself(exe: &Path) -> io::Result<Vec<u8>> {
    let mut file = fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ.0).open(exe)?;
    let (mut held, mut runs) = ([0u16; 1024], [0u16; 1024]);
    let (held, runs) = unsafe {
        let n = GetFinalPathNameByHandleW(HANDLE(file.as_raw_handle()), &mut held, VOLUME_NAME_NT) as usize;
        let long = K32GetMappedFileNameW(GetCurrentProcess(), GetModuleHandleW(None)?.0, &mut runs) as usize;
        (held.get(..n).unwrap_or_default(), &runs[..long])
    };
    let name = |wide: &[u16]| String::from_utf16_lossy(wide).to_lowercase();
    if held.is_empty() || name(held) != name(runs) {
        return Err(io::Error::other("it isn't the file this process runs"));
    }
    let mut all = Vec::new();
    file.read_to_end(&mut all)?;
    Ok(all)
}

/// Who may do what, as Windows takes it.
pub(super) struct Rights(PSECURITY_DESCRIPTOR);

impl Rights {
    pub(super) fn of(text: &str) -> windows::core::Result<Rights> {
        let mut rights = PSECURITY_DESCRIPTOR::default();
        unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(&HSTRING::from(text), SDDL_REVISION_1, &mut rights, None)? };
        Ok(Rights(rights))
    }

    /// (Only good while this lives.)
    pub(super) fn given(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: self.0.0, bInheritHandle: false.into() }
    }
}

impl Drop for Rights {
    fn drop(&mut self) {
        unsafe { _ = LocalFree(Some(HLOCAL(self.0.0))) };
    }
}

/// `program` in the user's folder, with nothing else there, and nobody's to change but who `rights` says, from the moment each thing exists.
fn put(programs: &Path, user: &Sid, program: &[u8], rights: &str) -> io::Result<()> {
    let rights = Rights::of(rights)?;
    let given = rights.given();
    let (of_user, new) = (folder(programs, user), folder(programs, user).join(EXE).with_added_extension("new"));
    let of_all = of_user.parent().ok_or_else(|| io::Error::other("no folder"))?;
    unsafe {
        if of_all.exists() {
            // (Another user's helper may be in it.)
            if linked(of_all) {
                return Err(io::Error::other("the folder is a link to another place"));
            }
            SetFileSecurityW(&HSTRING::from(of_all.as_os_str()), OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION, rights.0).ok()?;
        } else {
            CreateDirectoryW(&HSTRING::from(of_all.as_os_str()), Some(&given))?;
        }
        // (It fails if it is there: `off` has just taken it away.)
        CreateDirectoryW(&HSTRING::from(of_user.as_os_str()), Some(&given))?;
        let file = CreateFileW(&HSTRING::from(new.as_os_str()), GENERIC_WRITE.0, FILE_SHARE_NONE, Some(&given), CREATE_NEW, FILE_ATTRIBUTE_NORMAL, None)?;
        let mut file = File::from_raw_handle(file.0);
        file.write_all(program)?;
        file.sync_all()?;
    }
    if fs::read(&new)? != program {
        return Err(io::Error::other("it isn't what was written"));
    }
    rename(&new, &of_user.join(EXE))
}

/// The user's folder goes, with what we put in it and nothing else; and the one above, if nobody else has any there.
fn take(programs: &Path, user: &Sid) -> io::Result<()> {
    let of_user = folder(programs, user);
    let Some(of_all) = of_user.parent().filter(|_| of_user.exists()) else { return Ok(()) };
    if linked(of_all) || linked(&of_user) {
        return Err(io::Error::other("the folder is a link to another place"));
    }
    let exe = of_user.join(EXE);
    for file in [exe.with_added_extension("new"), exe] {
        // (Told to end, the helper takes a moment to let go of its own.)
        patiently(|| fs::remove_file(&file)).or_else(|e| if e.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(e) })?;
    }
    fs::remove_dir(&of_user)?;
    _ = fs::remove_dir(of_all);
    Ok(())
}

/// The helper that runs is the copy in its place, and not this file started by hand from anywhere.
pub(super) fn in_place(user: &Sid) -> bool {
    let place = programs_folder().map(|programs| folder(&programs, user).join(EXE));
    place.is_ok_and(|place| wins::process_exe(std::process::id()).is_some_and(|me| place.to_str().is_some_and(|place| me.eq_ignore_ascii_case(place))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::path::PathBuf;

    /// A folder of one test in place of that of the programs, which goes with it.
    struct Bench(PathBuf);

    impl Bench {
        fn new(test: &str) -> Bench {
            let dir = env::temp_dir().join(format!("lumbak-admin-{}-{test}", std::process::id()));
            _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Bench(dir)
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    fn user(last: u32) -> Sid {
        Sid::parse(&format!("S-1-5-21-1-2-3-{last}")).unwrap()
    }

    /// The same rights with the tests' own user in the administrators' place, who they are not.
    fn mine() -> String {
        let me = crate::programs::sid().unwrap();
        PLACE.replace("O:BAG:BA", &format!("O:{me}G:{me}")).replace(";;;BA)", &format!(";;;{me})"))
    }

    #[test]
    fn put_and_taken_it_leaves_nothing_and_not_another_users() {
        let bench = Bench::new("round");
        let (one, two) = (user(1001), user(1002));
        put(&bench.0, &one, b"one", &mine()).unwrap();
        put(&bench.0, &two, b"two", &mine()).unwrap();
        assert_eq!(fs::read(folder(&bench.0, &one).join(EXE)).unwrap(), b"one");
        assert_eq!(fs::read_dir(folder(&bench.0, &one)).unwrap().count(), 1);
        take(&bench.0, &one).unwrap();
        assert!(!folder(&bench.0, &one).exists() && folder(&bench.0, &two).join(EXE).exists());
        take(&bench.0, &two).unwrap();
        assert_eq!(fs::read_dir(&bench.0).unwrap().count(), 0);
        assert!(take(&bench.0, &two).is_ok());
    }

    /// Nothing is written over what is there: it is taken away first.
    #[test]
    fn it_is_only_put_where_there_is_none() {
        let bench = Bench::new("twice");
        put(&bench.0, &user(1001), b"one", &mine()).unwrap();
        assert!(put(&bench.0, &user(1001), b"two", &mine()).is_err());
        assert_eq!(fs::read(folder(&bench.0, &user(1001)).join(EXE)).unwrap(), b"one");
    }

    /// (With nothing in the rights for who writes it, not even its own maker can change it afterwards.)
    #[test]
    fn the_rights_are_there_from_the_first_moment() {
        let bench = Bench::new("rights");
        put(&bench.0, &user(1001), b"one", &mine().replace("FA;;;S-1-5-21", "GRGXSD;;;S-1-5-21")).unwrap_err();
        assert!(fs::write(folder(&bench.0, &user(1001)).join("another.dll"), b"x").is_err());
    }

    #[test]
    fn what_somebody_else_left_there_is_not_deleted() {
        let bench = Bench::new("others");
        put(&bench.0, &user(1001), b"one", &mine()).unwrap();
        let theirs = folder(&bench.0, &user(1001)).join("theirs.txt");
        fs::write(&theirs, b"x").unwrap();
        assert!(take(&bench.0, &user(1001)).is_err() && theirs.exists());
    }

    /// A junction, which needs no permission to be made. (By Windows' `cmd`: only here, with a path of the test's.)
    #[test]
    fn nothing_goes_through_a_link() {
        let bench = Bench::new("link");
        let real = bench.0.join("real");
        fs::create_dir_all(real.join(user(1001).to_string())).unwrap();
        fs::write(real.join(user(1001).to_string()).join(EXE), b"somebody's").unwrap();
        let link = folder(&bench.0, &user(1001)).parent().unwrap().to_path_buf();
        let made = std::process::Command::new(Path::new(&env::var_os("SystemRoot").unwrap()).join(r"System32\cmd.exe")).args(["/d", "/c", "mklink", "/J"]).arg(&link).arg(&real).output().unwrap();
        assert!(made.status.success() && linked(&link));
        assert!(put(&bench.0, &user(1002), b"one", &mine()).is_err() && take(&bench.0, &user(1001)).is_err());
        assert_eq!(fs::read(real.join(user(1001).to_string()).join(EXE)).unwrap(), b"somebody's");
        fs::remove_dir(&link).unwrap();
    }

    #[test]
    fn only_its_own_file_is_what_it_copies() {
        let bench = Bench::new("itself");
        let me = env::current_exe().unwrap();
        assert!(itself(&me).unwrap() == fs::read(&me).unwrap());
        let copy = bench.0.join("copy.exe");
        fs::copy(&me, &copy).unwrap();
        assert!(itself(&copy).is_err());
    }

    #[test]
    fn windows_understands_the_rights() {
        let user = user(1001);
        for rights in [PLACE.to_string(), task_rights(&user), lumbak_core::admin::pipe_rights(&user)] {
            assert!(Rights::of(&rights).is_ok(), "{rights}");
        }
    }
}
