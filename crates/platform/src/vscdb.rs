//! One value of the small database a program made from VS Code keeps, read with the SQLite that Windows brings
//! (`winsqlite3.dll`): it is loaded when somebody asks, and only then.
//!
//! **Read only, to the letter.** The program may be running: nothing is written, not even the file by which SQLite shares
//! a database among several (`readonly_shm`); and one that has a log (its "WAL") and isn't open is read as it lies
//! (`immutable`), or SQLite would make that log.
use std::ffi::{CString, c_char, c_int, c_void};
use std::io::Read;
use std::path::Path;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{PCSTR, s, w};

type Open = unsafe extern "system" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
type Prepare = unsafe extern "system" fn(*mut c_void, *const c_char, c_int, *mut *mut c_void, *mut *const c_char) -> c_int;
type Bind = unsafe extern "system" fn(*mut c_void, c_int, *const c_char, c_int, isize) -> c_int;
type Column = unsafe extern "system" fn(*mut c_void, c_int) -> *const u8;
type Bytes = unsafe extern "system" fn(*mut c_void, c_int) -> c_int;
type Of = unsafe extern "system" fn(*mut c_void) -> c_int;

struct Sqlite {
    open: Open,
    prepare: Prepare,
    bind: Bind,
    step: Of,
    column: Column,
    bytes: Bytes,
    finalize: Of,
    close: Of,
}

const READ_ONLY: c_int = 1;
const BY_ADDRESS: c_int = 0x40;
const ROW: c_int = 100;
/// It takes a copy of the text it is given.
const COPY: isize = -1;

impl Sqlite {
    fn load() -> Option<Sqlite> {
        // (Never unloaded: whoever asks once asks again in five minutes.)
        let dll = unsafe { LoadLibraryExW(w!("winsqlite3.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }.ok()?;
        let of = |name: PCSTR| unsafe { GetProcAddress(dll, name) };
        // SAFETY: each is the function of that name, as SQLite declares it.
        unsafe {
            Some(Sqlite {
                open: std::mem::transmute::<unsafe extern "system" fn() -> isize, Open>(of(s!("sqlite3_open_v2"))?),
                prepare: std::mem::transmute::<unsafe extern "system" fn() -> isize, Prepare>(of(s!("sqlite3_prepare_v2"))?),
                bind: std::mem::transmute::<unsafe extern "system" fn() -> isize, Bind>(of(s!("sqlite3_bind_text"))?),
                step: std::mem::transmute::<unsafe extern "system" fn() -> isize, Of>(of(s!("sqlite3_step"))?),
                column: std::mem::transmute::<unsafe extern "system" fn() -> isize, Column>(of(s!("sqlite3_column_blob"))?),
                bytes: std::mem::transmute::<unsafe extern "system" fn() -> isize, Bytes>(of(s!("sqlite3_column_bytes"))?),
                finalize: std::mem::transmute::<unsafe extern "system" fn() -> isize, Of>(of(s!("sqlite3_finalize"))?),
                close: std::mem::transmute::<unsafe extern "system" fn() -> isize, Of>(of(s!("sqlite3_close"))?),
            })
        }
    }

    fn read(&self, address: &str, key: &str) -> Option<Vec<u8>> {
        let (address, key) = (CString::new(address).ok()?, CString::new(key).ok()?);
        unsafe {
            let (mut db, mut asked) = (std::ptr::null_mut(), std::ptr::null_mut());
            let mut found = None;
            if (self.open)(address.as_ptr(), &mut db, READ_ONLY | BY_ADDRESS, std::ptr::null()) == 0
                && (self.prepare)(db, c"SELECT value FROM ItemTable WHERE key = ?1 LIMIT 1".as_ptr(), -1, &mut asked, std::ptr::null_mut()) == 0
                && (self.bind)(asked, 1, key.as_ptr(), -1, COPY) == 0
                && (self.step)(asked) == ROW
            {
                let (at, long) = ((self.column)(asked, 0), (self.bytes)(asked, 0));
                found = (!at.is_null()).then(|| std::slice::from_raw_parts(at, long.max(0) as usize).to_vec());
            }
            (self.finalize)(asked);
            (self.close)(db);
            found
        }
    }
}

/// Where a file is, as SQLite takes addresses.
fn address(file: &Path, how: &str) -> Option<String> {
    let mut address = String::from("file:///");
    for b in file.to_str()?.bytes() {
        match b {
            b'\\' => address.push('/'),
            b if b.is_ascii_alphanumeric() || b"/:._-".contains(&b) => address.push(b.into()),
            b => address += &format!("%{b:02X}"),
        }
    }
    Some(address + how)
}

/// What the program keeps by that name. (Some versions keep it in letters of 16 bits: what is asked for has only plain
/// ones, and it reads the same without the halves that are 0.)
pub fn get(file: &Path, key: &str) -> Option<String> {
    // (What says that it has a log is the 19th byte of the file.)
    let mut head = [0; 19];
    std::fs::File::open(file).and_then(|mut f| f.read_exact(&mut head)).ok()?;
    let beside = |end: &str| {
        let mut name = file.as_os_str().to_owned();
        name.push(end);
        Path::new(&name).exists()
    };
    let shut = head[18] == 2 && !(beside("-wal") && beside("-shm"));
    let how = if shut { "?immutable=1" } else { "?mode=ro&readonly_shm=1" };
    let found = Sqlite::load()?.read(&address(file, how)?, key)?;
    String::from_utf8(found).ok().map(|text| text.replace('\0', ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    type Exec = unsafe extern "system" fn(*mut c_void, *const c_char, *const c_void, *const c_void, *const c_void) -> c_int;

    /// A database made by the test, in a folder of its own whose name has what an address can't have.
    fn made(name: &str, say: &str, check: impl FnOnce(&Path)) {
        let folder = std::env::temp_dir().join(format!("lumbak2 100% #ñ {}-{name}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("state.vscdb");
        let sqlite = Sqlite::load().unwrap();
        unsafe {
            let dll = LoadLibraryExW(w!("winsqlite3.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).unwrap();
            let exec = std::mem::transmute::<unsafe extern "system" fn() -> isize, Exec>(GetProcAddress(dll, s!("sqlite3_exec")).unwrap());
            let (mut db, path, say) = (std::ptr::null_mut(), CString::new(file.to_str().unwrap()).unwrap(), CString::new(say).unwrap());
            assert_eq!((sqlite.open)(path.as_ptr(), &mut db, 2 | 4, std::ptr::null()), 0);
            assert_eq!(exec(db, say.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null()), 0);
            check(&file);
            (sqlite.close)(db);
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    const TABLE: &str = "CREATE TABLE ItemTable (key TEXT UNIQUE, value BLOB); INSERT INTO ItemTable VALUES ('a/b', 'made-up'), ('wide', x'7B007D00');";

    #[test]
    fn a_value_is_read_by_its_name_while_the_program_has_it_open() {
        made("plain", TABLE, |file| {
            assert_eq!([get(file, "a/b").as_deref(), get(file, "wide").as_deref(), get(file, "c").as_deref()], [Some("made-up"), Some("{}"), None]);
        });
    }

    /// (As the program that has it open would leave it, in another folder: in one process all share what one may write.)
    #[test]
    fn nothing_is_written_beside_one_that_keeps_a_log() {
        made("log", &format!("PRAGMA journal_mode = WAL; {TABLE}"), |file| {
            let other = file.with_file_name("other");
            std::fs::create_dir(&other).unwrap();
            for name in ["state.vscdb", "state.vscdb-wal", "state.vscdb-shm"] {
                std::fs::write(other.join(name), std::fs::read(file.with_file_name(name)).unwrap()).unwrap();
            }
            let there = || {
                let mut all: Vec<_> = std::fs::read_dir(&other).unwrap().map(|e| e.unwrap().path()).map(|p| (std::fs::read(&p).unwrap(), p)).collect();
                all.sort();
                all
            };
            let before = there();
            // (It is in the log alone yet.)
            assert_eq!(get(&other.join("state.vscdb"), "a/b").as_deref(), Some("made-up"));
            assert!(before == there() && before.len() == 3);
            // With no log beside it, it is read as it lies, and none is made.
            for name in ["state.vscdb-wal", "state.vscdb-shm"] {
                std::fs::remove_file(other.join(name)).unwrap();
            }
            _ = get(&other.join("state.vscdb"), "a/b");
            assert_eq!(there().len(), 1);
        });
    }

    #[test]
    fn what_is_no_database_has_nothing() {
        let file = std::env::temp_dir().join(format!("lumbak2-no-{}.vscdb", std::process::id()));
        assert_eq!(get(&file, "a"), None);
        std::fs::write(&file, "no").unwrap();
        assert_eq!(get(&file, "a"), None);
        std::fs::remove_file(&file).unwrap();
    }
}
