//! What a toast carries besides its text, and pressing it. From v1's `sources/toast.rs`.
//!
//! - **Reading** ([`extras`]): the listener of `notes` hands out only the text, but Windows keeps each toast's whole XML
//!   in a database of its own (`wpndatabase.db`, SQLite) under the same number. It is opened to read only, with Windows'
//!   own SQLite (`winsqlite3.dll`, looked up at run time), and the XML is read with Windows' own reader. None of it is
//!   documented: whatever is missing or isn't as expected leaves that toast with its text alone.
//! - **Pressing** ([`press`]) does what Windows does: a link is opened with the same `Launcher`; the rest is handed to the
//!   app's toast activator, a COM class it registers (`INotificationActivationCallback`): in its package's manifest,
//!   under `AppUserModelId\<id>` in the registry, or on its shortcut in Start. An app with none (a UWP app: only Windows
//!   can start it so) keeps those parts in Windows' own panel, and here has only its links.
//!
//! A toast is private, and written by another program: nothing of it is ever logged, nothing in it is opened before the
//! user presses it, and one longer than a toast can be isn't read.
// ponytail: its pictures are left out (they would have to be read, scaled and kept for each card). v1 reads the local
// ones: bring that if the panel is to have them.

use crate::{icons, programs};
use lumbak_core::toast::{Element, Extra, Go, read};
use std::collections::HashMap;
use std::ffi::{CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use windows::Data::Xml::Dom::{XmlDocument, XmlElement};
use windows::Foundation::Uri;
use windows::System::Launcher;
use windows::Win32::Storage::EnhancedStorage::{PKEY_AppUserModel_ID, PKEY_AppUserModel_ToastActivatorCLSID};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, CoAllowSetForegroundWindow, CoCreateInstance, IPersistFile, STGM_READ};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::Registry::{HKEY_CLASSES_ROOT, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::Notifications::{INotificationActivationCallback, NOTIFICATION_USER_INPUT_DATA};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::ShellLink;
use windows::core::{GUID, HSTRING, Interface, PCWSTR, Result, s, w};

/// The longest toast that is read, in bytes. (Windows takes some 5 KB from an app.)
const LONG: usize = 64 << 10;

/// The extras of these toasts, each by its number and with the id of its app. Each is read once, and kept while it is
/// among those asked for. Blocks (files, and the first time every shortcut in Start): on a worker thread.
pub fn extras(held: &[(u32, &str)]) -> HashMap<u32, Arc<Extra>> {
    static KEPT: Mutex<Option<HashMap<u32, Arc<Extra>>>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let kept = kept.get_or_insert_default();
    kept.retain(|id, _| held.iter().any(|h| h.0 == *id));
    let new: Vec<&(u32, &str)> = held.iter().filter(|h| !kept.contains_key(&h.0)).collect();
    if let (false, Some(file)) = (new.is_empty(), database()) {
        let ids: Vec<u32> = new.iter().map(|h| h.0).collect();
        // (One that isn't written down yet, for it has just come, is looked for again the next time.)
        for (id, xml) in payloads(&file, &ids) {
            let app = new.iter().find(|h| h.0 == id).map_or("", |h| h.1);
            let extra = elements(&xml).map(|all| read(&all, activator(app).is_some())).unwrap_or_default();
            kept.insert(id, Arc::new(extra));
        }
    }
    kept.clone()
}

/// Do what pressing `go` on a toast of `app` does, with what was typed in its box. False: nobody took it. Blocks until
/// the app has: on a worker thread.
pub fn press(app: &str, extra: &Extra, go: &Go, typed: Option<&str>) -> bool {
    crate::status::com();
    match go {
        Go::Dismiss => true,
        Go::Link(link) => Uri::CreateUri(&HSTRING::from(link)).and_then(|uri| Launcher::LaunchUriAsync(&uri)?.join()).unwrap_or(false),
        Go::App(words) => activator(app).is_some_and(|class| activate(class, app, words, &extra.values(typed)).is_ok()),
    }
}

/// Windows' own call. The app may come to the front, as the shell lets it.
fn activate(class: GUID, app: &str, words: &str, values: &[(&str, &str)]) -> Result<()> {
    let values: Vec<(HSTRING, HSTRING)> = values.iter().map(|(id, value)| (HSTRING::from(*id), HSTRING::from(*value))).collect();
    let data: Vec<NOTIFICATION_USER_INPUT_DATA> = values.iter().map(|(id, value)| NOTIFICATION_USER_INPUT_DATA { Key: PCWSTR(id.as_ptr()), Value: PCWSTR(value.as_ptr()) }).collect();
    unsafe {
        let taker: INotificationActivationCallback = CoCreateInstance(&class, None, CLSCTX_LOCAL_SERVER)?;
        _ = CoAllowSetForegroundWindow(&taker, None);
        taker.Activate(&HSTRING::from(app), &HSTRING::from(words), &data)
    }
}

// ---- Who takes it

/// The class that takes what is pressed on that app's toasts. Only those found are kept: an app may be installed later.
fn activator(app: &str) -> Option<GUID> {
    static KNOWN: Mutex<Option<HashMap<String, GUID>>> = Mutex::new(None);
    if app.is_empty() {
        return None;
    }
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let known = known.get_or_insert_default();
    if let Some(class) = known.get(app) {
        return Some(*class);
    }
    let class = registered(app).or_else(|| packaged(app)).or_else(|| on_a_shortcut(app))?;
    known.insert(app.to_string(), class);
    Some(class)
}

/// With braces or without.
fn class(text: &str) -> Option<GUID> {
    GUID::try_from(text.trim().trim_start_matches('{').trim_end_matches('}')).ok().filter(|id| *id != GUID::zeroed())
}

fn registered(app: &str) -> Option<GUID> {
    let key = HSTRING::from(format!(r"AppUserModelId\{app}"));
    let mut buf = [0u16; 64];
    let mut bytes = size_of_val(&buf) as u32;
    unsafe { RegGetValueW(HKEY_CLASSES_ROOT, &key, w!("CustomActivator"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut bytes)) }.ok().ok()?;
    class(&String::from_utf16_lossy(&buf[..(bytes as usize / 2).saturating_sub(1)]))
}

/// A packaged app's (`<family>!<app>`).
fn packaged(app: &str) -> Option<GUID> {
    let (family, app) = app.split_once('!')?;
    icons::packages(family).iter().find_map(|(_, folder)| in_manifest(&std::fs::read_to_string(folder.join("AppxManifest.xml")).ok()?, app))
}

/// `ToastActivatorCLSID` of the manifest's `<Application>` whose `Id` is `app`.
fn in_manifest(xml: &str, app: &str) -> Option<GUID> {
    let own = xml.split("<Application").find(|a| a.split('>').next().is_some_and(|tag| tag.contains(&format!(" Id=\"{app}\""))))?;
    class(own.split_once("ToastActivatorCLSID=\"")?.1.split('"').next()?)
}

/// A desktop app's, on its shortcut in Start. They are all read at once, and again when something in Start changed.
fn on_a_shortcut(app: &str) -> Option<GUID> {
    static READ: Mutex<Option<(u64, HashMap<String, GUID>)>> = Mutex::new(None);
    let mut read = READ.lock().unwrap_or_else(PoisonError::into_inner);
    let now = programs::stamp();
    if read.as_ref().is_none_or(|(then, _)| *then != now) {
        *read = Some((now, programs::shortcuts().iter().filter_map(|link| written_on(link)).collect()));
    }
    read.as_ref()?.1.get(app).copied()
}

/// Read those now, for the first toast of a desktop app not to wait for it (0.7 s for 138 shortcuts). Blocks, and
/// does nothing from the second time on.
pub fn warm() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        crate::status::com();
        on_a_shortcut("");
    });
}

/// The app's id and its class, if the shortcut says both. (Read by itself: through the shell's folders it is ten times
/// slower.)
fn written_on(link: &Path) -> Option<(String, GUID)> {
    unsafe {
        let file: IPersistFile = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        file.Load(&HSTRING::from(link.as_os_str()), STGM_READ).ok()?;
        let store: IPropertyStore = file.cast().ok()?;
        let class = class(&store.GetValue(&PKEY_AppUserModel_ToastActivatorCLSID).ok()?.to_string())?;
        let app = store.GetValue(&PKEY_AppUserModel_ID).ok()?.to_string();
        (!app.is_empty()).then_some((app, class))
    }
}

// ---- The toast's XML

/// The elements that say what a toast does. None: it isn't XML.
fn elements(xml: &str) -> Option<Vec<Element>> {
    const SAID: [&str; 10] = ["id", "type", "launch", "content", "arguments", "activationType", "placement", "placeHolderContent", "defaultInput", "scenario"];
    const HINTS: [&str; 3] = ["hint-inputId", "hint-toolTip", "hint-buttonStyle"];
    let document = XmlDocument::new().ok()?;
    // (Windows' reader takes no DTD unless it is told to: nothing outside the toast is asked for.)
    document.LoadXml(&HSTRING::from(xml)).ok()?;
    let mut all = Vec::new();
    for tag in ["toast", "input", "action"] {
        let found = document.GetElementsByTagName(&HSTRING::from(tag)).ok()?;
        // (Far more than there may be of any.)
        for i in 0..found.Length().ok()?.min(32) {
            let Ok(element) = found.Item(i).and_then(|node| node.cast::<XmlElement>()) else { continue };
            let attribute = |name: &&str| Some((name.to_string(), element.GetAttribute(&HSTRING::from(*name)).ok().filter(|v| !v.is_empty())?.to_string()));
            all.push(Element { tag: tag.into(), attributes: SAID.iter().chain(&HINTS).filter_map(attribute).collect() });
        }
    }
    Some(all)
}

// ---- Windows' database of them

fn database() -> Option<PathBuf> {
    let file = Path::new(&std::env::var_os("LOCALAPPDATA")?).join(r"Microsoft\Windows\Notifications\wpndatabase.db");
    file.is_file().then_some(file)
}

/// What is used of SQLite.
struct Sqlite {
    open: unsafe extern "system" fn(file: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int,
    timeout: unsafe extern "system" fn(db: *mut c_void, ms: c_int) -> c_int,
    prepare: unsafe extern "system" fn(db: *mut c_void, sql: *const c_char, bytes: c_int, query: *mut *mut c_void, rest: *mut *const c_char) -> c_int,
    bind: unsafe extern "system" fn(query: *mut c_void, at: c_int, value: i64) -> c_int,
    step: unsafe extern "system" fn(query: *mut c_void) -> c_int,
    reset: unsafe extern "system" fn(query: *mut c_void) -> c_int,
    blob: unsafe extern "system" fn(query: *mut c_void, column: c_int) -> *const c_void,
    bytes: unsafe extern "system" fn(query: *mut c_void, column: c_int) -> c_int,
    finalize: unsafe extern "system" fn(query: *mut c_void) -> c_int,
    close: unsafe extern "system" fn(db: *mut c_void) -> c_int,
}

/// Windows' own, from System32 and nowhere else. None: this Windows hasn't it.
#[expect(clippy::missing_transmute_annotations, reason = "each goes to the type of its field")]
fn sqlite() -> Option<&'static Sqlite> {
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

/// The XML of those toasts that the database has. Nothing, if it isn't as it was when this was written.
fn payloads(file: &Path, ids: &[u32]) -> Vec<(u32, String)> {
    const READ_ONLY: c_int = 1;
    const ROW: c_int = 100;
    let mut found = Vec::new();
    let (Some(sql), Some(file)) = (sqlite(), file.to_str().and_then(|f| CString::new(f).ok())) else { return found };
    unsafe {
        let (mut db, mut query) = (std::ptr::null_mut(), std::ptr::null_mut());
        // (Windows may be writing in it: it is waited for a moment, and no more.)
        if (sql.open)(file.as_ptr(), &mut db, READ_ONLY, std::ptr::null()) == 0
            && (sql.timeout)(db, 250) == 0
            && (sql.prepare)(db, c"SELECT Payload FROM Notification WHERE Id = ? AND Type = 'toast'".as_ptr(), -1, &mut query, std::ptr::null_mut()) == 0
        {
            for id in ids {
                if (sql.bind)(query, 1, i64::from(*id)) == 0 && (sql.step)(query) == ROW {
                    let (at, long) = ((sql.blob)(query, 0), (sql.bytes)(query, 0).max(0) as usize);
                    if !at.is_null() && long <= LONG {
                        // (Its bytes are there until the next step.)
                        found.push((*id, String::from_utf8_lossy(std::slice::from_raw_parts(at.cast(), long)).into_owned()));
                    }
                }
                (sql.reset)(query);
            }
        }
        // (Both take a null, which is what one that failed leaves; the database may be there even so.)
        (sql.finalize)(query);
        (sql.close)(db);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::toast::Button;

    const CLASS: GUID = GUID::from_u128(0xbebd6a5e_1b14_4a57_a195_c772d28b6d15);

    const CHAT: &str = r#"<toast launch="open&amp;key=1"><visual><binding template="ToastGeneric"><text>Ann</text></binding></visual>
        <actions><input id="box" type="text" placeHolderContent="Type a reply"/>
        <action content="Send" arguments="send" activationType="background" hint-inputId="box"/>
        <action content="Edit" arguments="made-up:edit?a=1&amp;b=2" activationType="protocol"/></actions></toast>"#;

    /// A database of its own, gone when dropped.
    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str, sql: &str) -> Self {
            let file = std::env::temp_dir().join(format!("lumbak2-toast-{}-{name}.db", std::process::id()));
            _ = std::fs::remove_file(&file);
            type Exec = unsafe extern "system" fn(*mut c_void, *const c_char, *const c_void, *const c_void, *const c_void) -> c_int;
            let lite = sqlite().unwrap();
            let (path, sql, mut db) = (CString::new(file.to_str().unwrap()).unwrap(), CString::new(sql).unwrap(), std::ptr::null_mut());
            unsafe {
                let library = LoadLibraryExW(w!("winsqlite3.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).unwrap();
                let exec: Exec = std::mem::transmute(GetProcAddress(library, s!("sqlite3_exec")).unwrap());
                assert_eq!((lite.open)(path.as_ptr(), &mut db, 2 | 4 /* write, create */, std::ptr::null()), 0);
                assert_eq!(exec(db, sql.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null()), 0);
                (lite.close)(db);
            }
            Temp(file)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn a_toast_is_found_by_its_number() {
        let rows = "INSERT INTO Notification VALUES (7, 'toast', '<toast launch=\"ñ\"/>'), (8, 'tile', '<tile/>'), (4000000000, 'toast', 'x');";
        let db = Temp::new("found", &format!("CREATE TABLE Notification (Id INTEGER, Type TEXT, Payload BLOB); {rows}"));
        let found = payloads(&db.0, &[9, 7, 8, 4_000_000_000]);
        assert_eq!(found, [(7, "<toast launch=\"ñ\"/>".to_string()), (4_000_000_000, "x".to_string())]);
    }

    #[test]
    fn one_longer_than_a_toast_can_be_is_not_read() {
        let db = Temp::new("long", "CREATE TABLE Notification (Id INTEGER, Type TEXT, Payload BLOB); INSERT INTO Notification VALUES (1, 'toast', zeroblob(70000)), (2, 'toast', NULL);");
        assert!(payloads(&db.0, &[1, 2]).is_empty());
    }

    #[test]
    fn a_database_that_is_another_or_is_not_there_has_none() {
        let db = Temp::new("other", "CREATE TABLE Something (Id INTEGER);");
        assert!(payloads(&db.0, &[1]).is_empty());
        assert!(payloads(Path::new(r"C:\nowhere\none.db"), &[1]).is_empty());
    }

    #[test]
    fn the_xml_says_what_a_toast_does() {
        let extra = read(&elements(CHAT).unwrap(), true);
        assert_eq!(extra.launch, Some(Go::App("open&key=1".into())));
        assert_eq!(extra.reply.map(|r| (r.input, r.hint, r.go)), Some(("box".into(), "Type a reply".into(), Go::App("send".into()))));
        assert_eq!(extra.buttons, [Button { label: "Edit".into(), go: Go::Link("made-up:edit?a=1&b=2".into()), tone: Default::default() }]);
    }

    #[test]
    fn what_is_not_xml_or_asks_for_more_is_nothing() {
        assert!(elements("<toast").is_none() && elements("").is_none());
        assert!(elements(r#"<!DOCTYPE toast [<!ENTITY e SYSTEM "file:///C:/Windows/win.ini">]><toast launch="a">&e;</toast>"#).is_none());
    }

    #[test]
    fn a_manifest_says_who_takes_them_app_by_app() {
        let other = "{6d809377-6af0-444b-8957-a3773f02200e}";
        let app = |id: &str, class: &str| format!(r#"<Application Id="{id}" Executable="a.exe"><x:ToastNotificationActivation ToastActivatorCLSID="{class}" /></Application>"#);
        let xml = format!("<Package><Applications>{}{}<Application Id=\"None\"/></Applications></Package>", app("Other", other), app("App", "BEBD6A5E-1B14-4A57-A195-C772D28B6D15"));
        assert_eq!(in_manifest(&xml, "App"), Some(CLASS));
        assert_eq!((in_manifest(&xml, "None"), in_manifest(&xml, "Nobody")), (None, None));
    }

    #[test]
    fn a_class_may_have_braces() {
        assert_eq!((class("{BEBD6A5E-1B14-4A57-A195-C772D28B6D15}"), class("nope"), class("{00000000-0000-0000-0000-000000000000}")), (Some(CLASS), None, None));
    }

    #[test]
    fn what_nobody_takes_is_said() {
        // (No app has this id, so nothing is started.)
        assert!(!press("lumbak2.made.up", &Extra::default(), &Go::App("x".into()), None));
        assert!(!press("", &Extra::default(), &Go::Link("not a link".into()), None));
    }
}
