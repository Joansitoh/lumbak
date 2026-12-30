//! The SQLite that Windows brings (`winsqlite3.dll`), from System32 and nowhere else: loaded when somebody asks, and never unloaded.
use std::ffi::{c_char, c_int, c_void};
use std::sync::OnceLock;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{s, w};

/// What `step` says when there is a row.
pub const ROW: c_int = 100;
pub const READ_ONLY: c_int = 1;

/// What is used of it.
pub struct Sqlite {
    pub open: unsafe extern "system" fn(file: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int,
    pub timeout: unsafe extern "system" fn(db: *mut c_void, ms: c_int) -> c_int,
    pub prepare: unsafe extern "system" fn(db: *mut c_void, sql: *const c_char, bytes: c_int, query: *mut *mut c_void, rest: *mut *const c_char) -> c_int,
    pub bind: unsafe extern "system" fn(query: *mut c_void, at: c_int, value: i64) -> c_int,
    /// (`copy`: -1, and it takes a copy of the text.)
    pub bind_text: unsafe extern "system" fn(query: *mut c_void, at: c_int, text: *const c_char, bytes: c_int, copy: isize) -> c_int,
    pub step: unsafe extern "system" fn(query: *mut c_void) -> c_int,
    pub reset: unsafe extern "system" fn(query: *mut c_void) -> c_int,
    pub blob: unsafe extern "system" fn(query: *mut c_void, column: c_int) -> *const c_void,
    pub bytes: unsafe extern "system" fn(query: *mut c_void, column: c_int) -> c_int,
    pub finalize: unsafe extern "system" fn(query: *mut c_void) -> c_int,
    pub close: unsafe extern "system" fn(db: *mut c_void) -> c_int,
}

/// None: this Windows hasn't it.
#[expect(clippy::missing_transmute_annotations, reason = "each goes to the type of its field")]
pub fn sqlite() -> Option<&'static Sqlite> {
    static LOADED: OnceLock<Option<Sqlite>> = OnceLock::new();
    LOADED
        .get_or_init(|| unsafe {
            let library = LoadLibraryExW(w!("winsqlite3.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            macro_rules! function {
                ($name:literal) => {
                    std::mem::transmute(GetProcAddress(library, s!($name))?)
                };
            }
            Some(Sqlite {
                open: function!("sqlite3_open_v2"),
                timeout: function!("sqlite3_busy_timeout"),
                prepare: function!("sqlite3_prepare_v2"),
                bind: function!("sqlite3_bind_int64"),
                bind_text: function!("sqlite3_bind_text"),
                step: function!("sqlite3_step"),
                reset: function!("sqlite3_reset"),
                blob: function!("sqlite3_column_blob"),
                bytes: function!("sqlite3_column_bytes"),
                finalize: function!("sqlite3_finalize"),
                close: function!("sqlite3_close"),
            })
        })
        .as_ref()
}
