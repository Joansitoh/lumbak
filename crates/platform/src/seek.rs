//! What the Start menu finds besides the apps and the pages of Windows' settings: files and folders, from the list of
//! those in the user's folders ([`crate::keeper`]) and from the index Windows keeps for its own search; and the settings inside those pages.
//!
//! It is looked for on a thread that lives while somebody types and has all that needs: the list of settings, the way to
//! Windows' index. It sleeps between one key and the next, the newest is always what it goes for, and with the
//! [`Seeker`] it all goes away. Nothing of it is kept, and what it finds is the user's: neither written down nor said.
use lumbak_core::line_up::LineUp;
use crate::keeper::View;
use crate::programs::{self, taken};
use crate::recent::far;
use lumbak_core::files::{self, LeaveOut, Search, within};
use lumbak_core::listing::{self, Place};
use lumbak_core::search::{self, Entry, Hit, Index, Item, Kind, Started};
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::mem::ManuallyDrop;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, FILE_ATTRIBUTE_RECALL_ON_OPEN, GetLogicalDrives};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoFreeUnusedLibrariesEx, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Search::{
    DBACCESSOR_ROWDATA, DBBINDING, DBMEMOWNER_CLIENTOWNED, DBPARAMIO_NOTPARAM, DBPART_STATUS, DBPART_VALUE, DBTYPE_WSTR, HACCESSOR, IAccessor, ICommandText, IDBCreateCommand,
    IDBCreateSession, IDBInitialize, IRowset,
};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_Profile, FOLDERID_Videos, IShellItem, KF_FLAG_DEFAULT, SHCreateItemFromParsingName,
    SHGetKnownFolderItem, SIGDN_FILESYSPATH, SIGDN_NORMALDISPLAY,
};
use windows::core::{GUID, HSTRING, Interface, Result};

/// What is typed before the words that are to be looked for inside the files, not in their names.
pub const INSIDE: char = '>';
/// How many of each are answered: more than any menu shows.
const MOST: usize = 24;
/// The files that are read for what is inside them: the last changed, and none longer than this.
const READ: usize = 20_000;
const LONG: u64 = 10 << 20;
/// The list of the user's folders is at hand from a key to the next, but no longer than this.
const HELD: Duration = Duration::from_secs(1);

/// Where to look.
#[derive(Clone, Default, PartialEq)]
pub struct Options {
    pub search: Search,
    /// The folder where the list of the user's own is.
    pub data: PathBuf,
}

/// What was found for what was typed, the best first.
pub struct Found {
    pub typed: String,
    /// The settings inside a page and those out of them.
    pub settings: Vec<(Hit, Entry)>,
    pub files: Vec<(Hit, Entry)>,
    /// Not all has been looked at: there is another answer to come.
    pub more: bool,
}

#[derive(Default)]
struct Asked {
    typed: Option<String>,
    over: bool,
}

struct Shared {
    asked: Mutex<Asked>,
    wake: Condvar,
    found: Mutex<Option<Found>>,
}

impl Shared {
    fn asked(&self) -> std::sync::MutexGuard<'_, Asked> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What is being looked for is no longer wanted.
    fn stale(&self) -> bool {
        let asked = self.asked();
        asked.over || asked.typed.is_some()
    }
}

/// Whoever looks, while there is one.
pub struct Seeker(Arc<Shared>);

impl Seeker {
    /// `started`: what goes up for having been started before. `tell` is called from the thread, with each answer.
    pub fn new(options: Options, started: Started, tell: fn()) -> Seeker {
        let shared = Arc::new(Shared { asked: Mutex::default(), wake: Condvar::new(), found: Mutex::new(None) });
        let its = shared.clone();
        std::thread::spawn(move || {
            unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            seek(&its, &options, &started, tell);
            unsafe {
                CoUninitialize();
                CoFreeUnusedLibrariesEx(0, None);
            }
        });
        Seeker(shared)
    }

    /// Look for that, and no longer for what was asked before.
    pub fn ask(&self, typed: &str) {
        self.0.asked().typed = Some(typed.to_string());
        self.0.wake.notify_one();
    }

    /// The last answer, if there is one nobody has had.
    pub fn found(&self) -> Option<Found> {
        self.0.found.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

impl Drop for Seeker {
    fn drop(&mut self) {
        self.0.asked().over = true;
        self.0.wake.notify_one();
    }
}

/// The thread.
fn seek(shared: &Shared, options: &Options, started: &Started, tell: fn()) {
    let settings = Index::new(programs::settings(true));
    let mut places: Option<Vec<Item>> = None;
    let mut windows: Option<Windows> = None;
    let (own, out) = (!options.search.folders.is_empty(), LeaveOut::new(&options.search.leave_out));
    // (The list may be of the folders there were, for a moment.)
    let ours = |path: &str| options.search.folders.iter().any(|folder| within(path, folder));
    let mut list: Option<View> = None;
    loop {
        let typed = {
            let mut asked = shared.asked();
            loop {
                if asked.over {
                    return;
                }
                if let Some(typed) = asked.typed.take() {
                    break typed;
                }
                asked = if list.is_none() {
                    shared.wake.wait(asked).unwrap_or_else(PoisonError::into_inner)
                } else {
                    let (asked, waited) = shared.wake.wait_timeout(asked, HELD).unwrap_or_else(PoisonError::into_inner);
                    list = list.filter(|_| !waited.timed_out());
                    asked
                }
            }
        };
        let answer = |settings, files, more| {
            if !shared.stale() {
                *shared.found.lock().unwrap_or_else(PoisonError::into_inner) = Some(Found { typed: typed.clone(), settings, files, more });
                tell();
            }
        };
        let (words, inside) = match typed.trim_start().strip_prefix(INSIDE) {
            Some(rest) => (rest.trim(), true),
            None => (typed.trim(), false),
        };
        let parts = || {
            if inside {
                return Vec::new();
            }
            let copy = |e: &Entry| Entry::from(Item { name: e.name.to_string(), key: e.key.to_string(), sign: e.sign, ..Item::default() });
            settings.ranked(words, started, MOST).into_iter().map(|hit| (hit, copy(&settings.entries()[hit.at]))).collect()
        };
        let mut seen = Seen::default();
        if !inside {
            for place in places.get_or_insert_with(named_places) {
                seen.take(place.clone(), None);
            }
        }
        let files = |seen: &Seen| {
            // (What is found inside a file is so whatever its name.)
            let found = search::best(words, seen.newest_first(), started, MOST, inside);
            found.into_iter().map(|(hit, item)| (hit, Entry::from(item))).collect::<Vec<_>>()
        };
        if own {
            list = list.filter(|list| !list.grown()).or_else(|| View::open(&options.data));
        }
        if let Some(list) = list.as_ref().filter(|_| !inside) {
            let places = listing::find(list, words, 64, &|| shared.stale());
            places.into_iter().filter(|place| ours(&place.path)).for_each(|place| seen.place(place));
        }
        let read = own && inside && words.len() > 1;
        if !options.search.windows && !read {
            answer(parts(), files(&seen), false);
            continue;
        }
        answer(parts(), files(&seen), true);
        if shared.stale() {
            continue;
        }
        if options.search.windows && windows.is_none() {
            windows = Windows::open().ok();
        }
        if let Some(windows) = &windows {
            for (what, most) in [(What::Folders, 12), (if inside { What::Inside } else { What::Names }, 40)] {
                if inside && matches!(what, What::Folders) || shared.stale() {
                    continue;
                }
                for path in sql(words, most, what).and_then(|sql| windows.ask(&sql).ok()).unwrap_or_default() {
                    if !out.holds(&path) {
                        seen.path(path);
                    }
                }
            }
        }
        if read {
            answer(Vec::new(), files(&seen), true);
            let words = words.to_lowercase();
            let words: Vec<&str> = words.split_whitespace().collect();
            // (Reading them may take long: not with the list held.)
            let places = list.take().map(|list| listing::newest(&list, &files::TEXT, READ, &|| shared.stale())).unwrap_or_default();
            let (mut text, mut said, mut news) = (Vec::new(), Instant::now(), false);
            for place in places {
                if shared.stale() || seen.all.len() >= 2 * MOST {
                    break;
                }
                if ours(&place.path) && holds(&place.path, &words, &mut text) {
                    seen.place(place);
                    news = true;
                }
                // (What there is so far, now and then.)
                if news && said.elapsed() > Duration::from_millis(150) {
                    (said, news) = (Instant::now(), false);
                    answer(Vec::new(), files(&seen), true);
                }
            }
        }
        answer(parts(), files(&seen), false);
    }
}

/// Whether those words are in that file's text. What a cloud would have to bring first is let be, and so is what is no text.
// ponytail: text of one byte or UTF-8, as nearly all is; what is in UTF-16 has zeros and is taken for no text.
fn holds(path: &str, words: &[&str], text: &mut Vec<u8>) -> bool {
    let away = (FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS | FILE_ATTRIBUTE_RECALL_ON_OPEN).0;
    text.clear();
    std::fs::metadata(path).is_ok_and(|about| about.file_attributes() & away == 0 && about.len() <= LONG)
        && File::open(path).and_then(|file| file.take(LONG).read_to_end(text)).is_ok()
        && !text[..text.len().min(4096)].contains(&0)
        && listing::inside(text, words)
}

/// What has been found so far, each path once.
#[derive(Default)]
struct Seen {
    paths: HashSet<String>,
    all: Vec<(Option<SystemTime>, Item)>,
}

impl Seen {
    fn take(&mut self, item: Item, when: Option<SystemTime>) {
        if self.paths.insert(item.key.to_lowercase()) {
            self.all.push((when, item));
        }
    }

    /// That file or folder, if it is there. (One on another PC isn't asked for: it may take long to say.)
    fn path(&mut self, path: String) {
        let (when, folder) = if far(&path) {
            (None, false)
        } else {
            let Ok(about) = std::fs::metadata(Path::new(&path)) else { return };
            (about.modified().ok(), about.is_dir())
        };
        self.take(item(path, folder), when);
    }

    /// One from the list, which says what it is.
    fn place(&mut self, place: Place) {
        if far(&place.path) {
            self.take(item(place.path, place.folder), Some(UNIX_EPOCH + Duration::from_secs(u64::from(place.hours) * 3600)));
        } else {
            self.path(place.path);
        }
    }

    fn newest_first(&self) -> Vec<Item> {
        let mut all: Vec<&(Option<SystemTime>, Item)> = self.all.iter().collect();
        all.line_up_by_key(|one| std::cmp::Reverse(one.0));
        all.into_iter().map(|one| one.1.clone()).collect()
    }
}

fn item(path: String, folder: bool) -> Item {
    Item { name: files::title(&path).to_string(), folder: files::place(&path), key: path, kind: if folder { Kind::Folder } else { Kind::File }, ..Item::default() }
}

/// The user's own folders and the drives, by the names Explorer shows ("Descargas", "Data (D:)"): on the disk they have others.
fn named_places() -> Vec<Item> {
    let named = |item: IShellItem| {
        let text = |how| taken(unsafe { item.GetDisplayName(how) });
        let path = text(SIGDN_FILESYSPATH)?;
        Some(Item { name: text(SIGDN_NORMALDISPLAY)?, ..self::item(path, true) })
    };
    let known = [FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Pictures, FOLDERID_Music, FOLDERID_Videos, FOLDERID_Profile];
    let folders = known.iter().filter_map(|id| unsafe { SHGetKnownFolderItem(id, KF_FLAG_DEFAULT, None) }.ok());
    let there = unsafe { GetLogicalDrives() };
    let drives = (0..26u8).filter(|n| there >> n & 1 != 0).map(|n| format!("{}:\\", char::from(b'A' + n))).filter(|drive| !far(drive));
    folders.chain(drives.filter_map(|drive| unsafe { SHCreateItemFromParsingName(&HSTRING::from(drive), None) }.ok())).filter_map(named).collect()
}

// ---- Windows' index

/// CLSID_CollatorDataSource, and the only dialect it has. (Not in the `windows` crate.)
const COLLATOR: GUID = GUID::from_u128(0x9E175B8B_F52A_11D8_B9A5_505054503030);
const SQL: GUID = GUID::from_u128(0xC8B521FB_5CF3_11CE_ADE5_00AA0044773D);

#[derive(Clone, Copy)]
enum What {
    Names,
    Folders,
    Inside,
}

/// The question to the index: the last changed `most` with a word that starts with each of those typed. None of the
/// apps' own files, nor of the Start menu's shortcuts, which are the apps. No letter of what was typed can end the text
/// it is in. (Folders are left out by their `SCOPE`, which the index knows of its own: by their address it reads every one, and
/// takes seconds.)
fn sql(typed: &str, most: usize, what: What) -> Option<String> {
    let words = typed.split_whitespace().map(|w| w.chars().filter(|c| c.is_alphanumeric() || "-_.".contains(*c)).collect::<String>());
    let words = words.filter(|w| w.chars().any(char::is_alphanumeric)).map(|w| format!("\"{w}*\"")).collect::<Vec<_>>().join(" AND ");
    if words.is_empty() {
        return None;
    }
    let of = |name: &str, or: &str| std::env::var(name).unwrap_or_else(|_| or.into()).replace('\\', "/").replace('\'', "''");
    let (home, data) = (of("USERPROFILE", "C:/Users/Default"), of("ProgramData", "C:/ProgramData"));
    let users = home.rsplit_once('/').map_or("C:/Users", |h| h.0);
    let property = if matches!(what, What::Inside) { "System.Search.Contents" } else { "System.FileName" };
    let folders = if matches!(what, What::Folders) { " AND System.ItemType = 'Directory'" } else { "" };
    Some(format!(
        "SELECT TOP {most} System.ItemUrl FROM SystemIndex WHERE SCOPE='file:' AND CONTAINS({property}, '{words}') \
         AND NOT SCOPE='file:{home}/AppData' AND NOT SCOPE='file:{data}/Microsoft/Windows/Start Menu' AND NOT SCOPE='file:{users}/Default'\
         {folders} ORDER BY System.DateModified DESC"
    ))
}

/// The way to Windows' index, open.
struct Windows(IDBCreateCommand);

impl Windows {
    fn open() -> Result<Windows> {
        unsafe {
            let source: IDBInitialize = CoCreateInstance(&COLLATOR, None, CLSCTX_INPROC_SERVER)?;
            source.Initialize()?;
            Ok(Windows(source.cast::<IDBCreateSession>()?.CreateSession(None, &IDBCreateCommand::IID)?.cast()?))
        }
    }

    /// The paths it answers with, but for what nobody looks for. Blocks, 10 to 150 ms.
    fn ask(&self, sql: &str) -> Result<Vec<String>> {
        /// How long a path may be; a longer one is cut, and isn't there.
        const LONG: usize = 1024;
        /// A row, as it is asked for: how its path came, and the path.
        #[repr(C)]
        struct Row {
            status: u32,
            path: [u16; LONG],
        }
        let binding = DBBINDING {
            iOrdinal: 1,
            obValue: std::mem::offset_of!(Row, path),
            obLength: 0,
            obStatus: std::mem::offset_of!(Row, status),
            pTypeInfo: ManuallyDrop::new(None),
            pObject: std::ptr::null_mut(),
            pBindExt: std::ptr::null_mut(),
            dwPart: (DBPART_VALUE.0 | DBPART_STATUS.0) as u32,
            dwMemOwner: DBMEMOWNER_CLIENTOWNED.0 as u32,
            eParamIO: DBPARAMIO_NOTPARAM.0 as u32,
            cbMaxLen: LONG * 2,
            dwFlags: 0,
            wType: DBTYPE_WSTR.0 as u16,
            bPrecision: 0,
            bScale: 0,
        };
        let mut paths = Vec::new();
        unsafe {
            let command: ICommandText = self.0.CreateCommand(None, &ICommandText::IID)?.cast()?;
            command.SetCommandText(&SQL, &HSTRING::from(sql))?;
            let mut rows = None;
            command.Execute(None, &IRowset::IID, None, None, Some(&mut rows))?;
            let Some(rows) = rows else { return Ok(paths) };
            let rows: IRowset = rows.cast()?;
            let access: IAccessor = rows.cast()?;
            let mut accessor = HACCESSOR::default();
            access.CreateAccessor(DBACCESSOR_ROWDATA.0 as u32, 1, &binding, size_of::<Row>(), &mut accessor, None)?;
            let mut row = Row { status: 1, path: [0; LONG] };
            loop {
                let (mut some, mut got) = ([0usize; 32], 0usize);
                let mut at = some.as_mut_ptr();
                // (By its table: the crate's own passes the rows where a pointer to them goes.)
                let more = (Interface::vtable(&rows).GetNextRows)(rows.as_raw(), 0, 0, some.len() as isize, &mut got, &mut at);
                for one in &some[..got] {
                    if rows.GetData(*one, accessor, (&raw mut row).cast()).is_ok() && row.status == 0 {
                        let long = row.path.iter().position(|unit| *unit == 0).unwrap_or(LONG);
                        let path = String::from_utf16_lossy(&row.path[..long]);
                        paths.extend(path.strip_prefix("file:").map(|path| path.replace('/', "\\")).filter(|path| !files::junk(path)));
                    }
                }
                if got > 0 {
                    _ = rows.ReleaseRows(got, some.as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
                }
                if more.0 != 0 || got < some.len() {
                    break;
                }
            }
            _ = access.ReleaseAccessor(accessor, None);
        }
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_stays_inside_its_quotes() {
        assert!(sql("  ", 5, What::Names).is_none() && sql("'\" -", 5, What::Names).is_none());
        let asked = sql("in'forme \"2024*) OR", 8, What::Names).unwrap();
        assert!(asked.starts_with("SELECT TOP 8 ") && asked.contains(r#"CONTAINS(System.FileName, '"informe*" AND "2024*" AND "OR*"') AND NOT"#), "{asked}");
        assert!(sql("a", 8, What::Folders).unwrap().contains("'Directory'") && sql("a", 8, What::Inside).unwrap().contains("System.Search.Contents"));
    }

    #[test]
    fn what_is_gone_is_not_found_and_nothing_twice() {
        let top = std::env::temp_dir().join(format!("lumbak-seek-{}", std::process::id()));
        std::fs::create_dir_all(top.join("Notes")).unwrap();
        std::fs::write(top.join("notes.txt"), "").unwrap();
        let at = |name: &str| top.join(name).to_string_lossy().into_owned();
        let mut seen = Seen::default();
        for path in [at("notes.txt"), at("NOTES.TXT"), at("gone.txt"), at("Notes")] {
            seen.path(path);
        }
        std::fs::remove_dir_all(&top).unwrap();
        assert_eq!(seen.all.iter().map(|one| (&*one.1.name, one.1.kind)).collect::<Vec<_>>(), [("notes.txt", Kind::File), ("Notes", Kind::Folder)]);
    }

    #[test]
    fn what_is_in_the_users_folders_is_found_by_its_name_and_by_what_is_in_it() {
        static TOLD: Condvar = Condvar::new();
        let top = std::env::temp_dir().join(format!("lumbak-own-{}", std::process::id()));
        std::fs::create_dir_all(top.join("things")).unwrap();
        let folder = top.join("things").to_string_lossy().into_owned();
        for (name, text) in [("a quokka.txt", "nothing"), ("b.md", "Some QUOKKAS eat Hojas"), ("c.txt", "quokka\0"), ("d.png", "quokka hojas")] {
            std::fs::write(Path::new(&folder).join(name), text).unwrap();
        }
        let options = Options { search: Search { folders: vec![folder.clone()], windows: false, ..Search::default() }, data: top.join("data") };
        let _keeper = crate::keeper::Keeper::new(&options.data, &options.search);
        while View::open(&options.data).is_none() {
            std::thread::sleep(Duration::from_millis(20));
        }
        let seeker = Seeker::new(options, Started::default(), || TOLD.notify_all());
        let found = |typed: &str| {
            seeker.ask(typed);
            let held = Mutex::new(());
            loop {
                if let Some(found) = seeker.found().filter(|found| found.typed == typed && !found.more) {
                    return found.files.into_iter().map(|one| one.1.name.to_string()).collect::<Vec<_>>();
                }
                _ = TOLD.wait_timeout(held.lock().unwrap(), Duration::from_millis(50)).unwrap();
            }
        };
        assert_eq!([found("quokka"), found("> quokka hojas"), found(">quokka")], [["a quokka.txt"], ["b.md"], ["b.md"]]);
        drop(seeker);
        std::fs::remove_dir_all(&top).unwrap();
    }
}
