//! The list of the files in the folders the user added to the search: who writes it, and keeps it as they are.
//!
//! It is one file in lumbak's folder (`lumbak_core::listing` says how it is written), and nothing of it is in memory: whoever
//! looks for something maps it, reads it where it lies and lets go of it ([`View`]). A thread in Windows' background mode, whose
//! work and disk wait for everybody else's, writes it, and then sleeps until Windows tells of a name that came or changed in
//! those folders: what is new is added at the end. What is gone is not taken out, for whoever finds something looks whether
//! it is there. Once a lot was added, or if Windows lost count, all of it is written again, to a file that takes the place of the old one.
//!
//! With no folder there is neither thread nor file. The names in it are the user's: they are never said anywhere.
use lumbak_core::line_up::LineUp;
use crate::recent::far;
use lumbak_core::files::{LeaveOut, Search, within};
use lumbak_core::listing;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufWriter, Write};
use std::os::windows::fs::MetadataExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ACTION_ADDED, FILE_ACTION_RENAMED_NEW_NAME, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_SYSTEM, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY, FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_INFORMATION, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    FIND_FIRST_EX_LARGE_FETCH, FindClose, FindExInfoBasic, FindExSearchNameMatch, FindFirstFileExW, FindNextFileW, GetDriveTypeW, OPEN_EXISTING, ReadDirectoryChangesW, WIN32_FIND_DATAW,
};
use windows::Win32::System::IO::{CancelIoEx, DeviceIoControl, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Ioctl::{IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY, StorageDeviceProperty};
use windows::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, PAGE_READONLY, PrefetchVirtualMemory, UnmapViewOfFile, WIN32_MEMORY_RANGE_ENTRY};
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, GetCurrentThread, INFINITE, SetEvent, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN, THREAD_MODE_BACKGROUND_END, WaitForMultipleObjects, WaitForSingleObject, ResetEvent,
};
use windows::Win32::System::WindowsProgramming::DRIVE_REMOVABLE;
use windows::core::{HSTRING, Owned};

const NAME: &str = "files.list";
/// Written so many hours ago, it is written again when lumbak starts: what came while it wasn't there nobody told.
const OLD: u32 = 24;
/// The same, when somebody looks for something, if there is a folder whose changes nobody tells.
const DEAF: u32 = 1;
/// After what Windows tells, it isn't heard again for this long: files that come and go all the time wake nobody all the time.
const CALM: Duration = Duration::from_millis(if cfg!(test) { 50 } else { 3000 });
/// From one time that all is written to the next, at least this, and so many times what it took.
const APART: (Duration, u32) = (Duration::from_secs(60), 20);
/// So many names that came, untold, are too many to go one by one.
const MANY: usize = 20_000;
/// What Windows keeps for us of what it has to tell, in bytes, for each folder.
const ROOM: usize = 64 << 10;
/// So many folders at most tell of their changes: a thread waits for 64 things.
const EARS: usize = 60;

/// While there is one, the list is written and kept.
pub struct Keeper(Arc<Calls>);

/// What the thread is told: to go, and that somebody looks for something.
struct Calls {
    stop: Owned<HANDLE>,
    looked: Owned<HANDLE>,
}
// SAFETY: they are events, which any thread may set or wait for.
unsafe impl Send for Calls {}
unsafe impl Sync for Calls {}

impl Keeper {
    /// None if there is no folder: then neither is there a file.
    pub fn new(data: &Path, places: &Search) -> Option<Keeper> {
        let file = data.join(NAME);
        if places.folders.is_empty() {
            let _held = MAPPED.lock().unwrap_or_else(PoisonError::into_inner);
            _ = fs::remove_file(file);
            return None;
        }
        let event = |stays| unsafe { Some(Owned::new(CreateEventW(None, stays, false, None).ok()?)) };
        let calls = Arc::new(Calls { stop: event(true)?, looked: event(false)? });
        let (its, places) = (calls.clone(), places.clone());
        std::thread::spawn(move || {
            unsafe { _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
            _ = fs::create_dir_all(file.parent().unwrap_or(Path::new("")));
            keep(&file, &places, &its);
        });
        Some(Keeper(calls))
    }

    /// Somebody begins to look for something. (Only then is what nobody tells of looked at again, if it is time.)
    pub fn looked(&self) {
        unsafe { _ = SetEvent(*self.0.looked) };
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        unsafe { _ = SetEvent(*self.0.stop) };
    }
}

// ---- Reading it

/// Held by who has the file mapped, for then no other can take its place.
static MAPPED: Mutex<()> = Mutex::new(());

/// The list, mapped: none of it is this process's own. While there is one, what is new is added to the list, but another
/// doesn't take its place: it is for as long as somebody types, on the thread that looks.
pub struct View {
    at: MEMORY_MAPPED_VIEW_ADDRESS,
    long: usize,
    file: File,
    _held: MutexGuard<'static, ()>,
}

impl View {
    /// None if there is no list.
    pub fn open(data: &Path) -> Option<View> {
        let held = MAPPED.lock().unwrap_or_else(PoisonError::into_inner);
        let file = File::open(data.join(NAME)).ok()?;
        let long = usize::try_from(file.metadata().ok()?.len()).ok().filter(|long| *long > 0)?;
        unsafe {
            let map = Owned::new(CreateFileMappingW(HANDLE(file.as_raw_handle()), None, PAGE_READONLY, 0, 0, None).ok()?);
            let at = MapViewOfFile(*map, FILE_MAP_READ, 0, 0, long);
            if at.Value.is_null() {
                return None;
            }
            // (Read at one go, if it has to come from the disk.)
            _ = PrefetchVirtualMemory(GetCurrentProcess(), &[WIN32_MEMORY_RANGE_ENTRY { VirtualAddress: at.Value, NumberOfBytes: long }], 0);
            Some(View { at, long, file, _held: held })
        }
    }

    /// Whether there is more in it than when it was opened.
    pub fn grown(&self) -> bool {
        self.file.metadata().is_ok_and(|about| about.len() != self.long as u64)
    }
}

impl std::ops::Deref for View {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // SAFETY: a view of `long` bytes, there until it is dropped. The file is only added to.
        unsafe { std::slice::from_raw_parts(self.at.Value.cast(), self.long) }
    }
}

impl Drop for View {
    fn drop(&mut self) {
        unsafe { _ = UnmapViewOfFile(self.at) };
    }
}

// ---- Writing it

/// Whether nobody wants it any more.
fn over(stop: HANDLE) -> bool {
    unsafe { WaitForSingleObject(stop, 0) == WAIT_OBJECT_0 }
}

fn hours(since: SystemTime) -> u32 {
    since.duration_since(UNIX_EPOCH).map_or(0, |t| (t.as_secs() / 3600) as u32)
}

/// The folders, none inside another of them.
fn apart(folders: &[String]) -> Vec<String> {
    let plain = |f: &String| f.trim().trim_end_matches('\\').to_string();
    let mut all: Vec<String> = folders.iter().map(plain).filter(|f| !f.is_empty()).collect();
    all.line_up_by_key(|f| f.to_lowercase());
    // (A folder comes right before what is in it, but for what only starts as it does.)
    let mut kept: Vec<String> = Vec::new();
    for folder in all {
        if !kept.iter().any(|over| within(&folder, over)) {
            kept.push(folder);
        }
    }
    kept
}

/// What is in a folder.
struct Entry {
    name: String,
    folder: bool,
    /// A folder that isn't gone into: it only leads to another, and may lead back.
    link: bool,
    hours: u32,
}

const NAMELESS: u32 = 0x2000_0000; // (`IsReparseTagNameSurrogate`: a link to another place, not one of a cloud's)

/// Every name in `folder`, but for those of the system's if they are not wanted.
fn list(folder: &str, hidden: bool, mut each: impl FnMut(Entry)) {
    // (`\\?\`: however long it is.)
    let all = HSTRING::from(folder.strip_prefix(r"\\").map_or_else(|| format!(r"\\?\{folder}\*"), |far| format!(r"\\?\UNC\{far}\*")));
    let mut one = WIN32_FIND_DATAW::default();
    unsafe {
        let Ok(search) = FindFirstFileExW(&all, FindExInfoBasic, (&raw mut one).cast(), FindExSearchNameMatch, None, FIND_FIRST_EX_LARGE_FETCH) else { return };
        loop {
            let name = &one.cFileName[..one.cFileName.iter().position(|unit| *unit == 0).unwrap_or(one.cFileName.len())];
            let is = |what: u32| one.dwFileAttributes & what != 0;
            if name != [46] && name != [46, 46] && (hidden || !is(FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0)) {
                let time = u64::from(one.ftLastWriteTime.dwHighDateTime) << 32 | u64::from(one.ftLastWriteTime.dwLowDateTime);
                each(Entry {
                    name: String::from_utf16_lossy(name),
                    folder: is(FILE_ATTRIBUTE_DIRECTORY.0),
                    link: is(FILE_ATTRIBUTE_REPARSE_POINT.0) && one.dwReserved0 & NAMELESS != 0,
                    // (From 1601, in tenths of a µs.)
                    hours: (time / 36_000_000_000).saturating_sub(3_234_576) as u32,
                });
            }
            if FindNextFileW(search, &mut one).is_err() {
                break;
            }
        }
        _ = FindClose(search);
    }
}

/// Write all that is in those folders, going into each. `each` is asked before every one: false, and it is left there.
fn walk(folders: Vec<String>, places: &Search, out: &LeaveOut, to: &mut impl Write, mut each: impl FnMut() -> bool) -> io::Result<bool> {
    let (mut todo, mut lines) = (folders, Vec::new());
    todo.reverse();
    while let Some(folder) = todo.pop() {
        if !each() {
            return Ok(false);
        }
        lines.clear();
        listing::write_folder(&mut lines, &folder);
        let empty = lines.len();
        list(&folder, places.hidden, |entry| {
            let path = || format!("{folder}\\{}", entry.name);
            if out.has(&entry.name, entry.folder, path) {
                return;
            }
            listing::write_name(&mut lines, &entry.name, entry.folder, entry.hours);
            if entry.folder && !entry.link {
                todo.push(path());
            }
        });
        if lines.len() > empty {
            to.write_all(&lines)?;
        }
    }
    Ok(true)
}

/// The thread: until `stop`.
fn keep(file: &Path, places: &Search, calls: &Calls) {
    let stop = *calls.stop;
    let (folders, out) = (apart(&places.folders), LeaveOut::new(&places.leave_out));
    let mut hash = DefaultHasher::new();
    (&places.folders, &places.leave_out, places.hidden).hash(&mut hash);
    let of = hash.finish();
    let mut ears: Vec<Ear> = Vec::new();
    listen(&mut ears, &folders);
    let mut news = News::default();
    let now = || hours(SystemTime::now());
    let mut head = [0; 64];
    let read = File::open(file).and_then(|mut f| io::Read::read(&mut f, &mut head)).unwrap_or(0);
    let mut made = listing::read_head(&head[..read]).filter(|(_, was)| *was == of).map_or(0, |head| head.0);
    news.lost = now().saturating_sub(made) >= OLD;
    // How long it was when all was written last, and when that may be again.
    let mut whole = fs::metadata(file).map_or(0, |about| about.len());
    let mut next = Instant::now();
    loop {
        if news.lost && Instant::now() >= next {
            let begun = Instant::now();
            news.lost = false;
            listen(&mut ears, &folders);
            // (Two may be at it for a moment, the one before being told to stop: each has its own.)
            static TURN: AtomicU32 = AtomicU32::new(0);
            let new = file.with_extension(format!("{}.new", TURN.fetch_add(1, Relaxed)));
            let mut n = 0u32;
            let written = File::create(&new).and_then(|to| {
                let mut to = BufWriter::with_capacity(256 << 10, to);
                to.write_all(listing::head(now(), of).as_bytes())?;
                let all = walk(folders.clone(), places, &out, &mut to, || {
                    n += 1;
                    if n % 256 == 0 {
                        ears.iter_mut().for_each(|ear| ear.hear(&mut news));
                    }
                    !over(stop)
                })?;
                to.flush()?;
                Ok(all)
            });
            if matches!(written, Ok(true)) {
                replace(&new, file, stop);
                made = now();
            }
            _ = fs::remove_file(&new); // (it is still there only if it wasn't of use)
            whole = fs::metadata(file).map_or(0, |about| about.len());
            next = Instant::now() + APART.0.max(begun.elapsed() * APART.1);
        }
        if !news.came.is_empty() {
            let mut lines = Vec::new();
            added(&std::mem::take(&mut news.came), &folders, places, &out, &mut lines, || !over(stop));
            // (Under a folder of their own, whatever the last line is.)
            if lines.len() > 1 && !over(stop) {
                _ = File::options().append(true).open(file).and_then(|mut to| to.write_all(&lines));
            }
            let long = fs::metadata(file).map_or(0, |about| about.len());
            if long > whole + (whole / 4).max(1 << 20) {
                news.lost = true;
                next = next.max(Instant::now() + Duration::from_secs(600));
            }
        }
        let long = if news.lost { next.saturating_duration_since(Instant::now()).as_millis().min(1 << 30) as u32 + 1 } else { INFINITE };
        // What changes meanwhile gathers.
        if unsafe { WaitForSingleObject(stop, CALM.as_millis() as u32) } == WAIT_OBJECT_0 {
            return;
        }
        let events: Vec<HANDLE> = [stop, *calls.looked].into_iter().chain(ears.iter().map(|ear| *ear.event)).collect();
        let woke = unsafe { WaitForMultipleObjects(&events, false, long) };
        if woke == WAIT_OBJECT_0 {
            return;
        }
        if woke.0 == WAIT_OBJECT_0.0 + 1 {
            news.lost |= ears.iter().filter(|ear| ear.asked).count() < folders.len() && now().saturating_sub(made) >= DEAF;
        }
        ears.iter_mut().for_each(|ear| ear.hear(&mut news));
    }
}

/// One for each folder that can be watched and has none, or whose own has nothing more to tell: it was taken away, and may be back.
fn listen(ears: &mut Vec<Ear>, folders: &[String]) {
    ears.retain(|ear| ear.asked);
    for folder in folders.iter().filter(|f| watched(f)) {
        if ears.len() < EARS && !ears.iter().any(|ear| ear.folder == *folder) {
            ears.extend(Ear::new(folder));
        }
    }
}

/// The new list takes the place of the one there was: not while somebody looks through that.
fn replace(new: &Path, file: &Path, stop: HANDLE) {
    // (They wait for us then: no longer behind everybody.)
    unsafe { _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_END) };
    let held = MAPPED.lock().unwrap_or_else(PoisonError::into_inner);
    if !over(stop) {
        _ = fs::rename(new, file);
    }
    drop(held);
    unsafe { _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
}

/// The lines of those that came, each whole path under one of `folders`, if they are there and are wanted; and of all that is in
/// the folders among them, as one that is moved in comes alone.
fn added(came: &HashSet<String>, folders: &[String], places: &Search, out: &LeaveOut, lines: &mut Vec<u8>, mut each: impl FnMut() -> bool) {
    let unseen = FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0;
    let mut wanted: HashMap<String, bool> = HashMap::new();
    let mut by_folder: BTreeMap<&str, Vec<(&str, bool, u32)>> = BTreeMap::new();
    let mut whole: Vec<String> = Vec::new();
    for path in came {
        let Some(root) = folders.iter().find(|root| within(path, root)) else { continue };
        let Some((folder, name)) = path.rsplit_once('\\').filter(|_| each()) else { continue };
        // Each folder down to it, asked for once.
        let mut inside = true;
        for (end, _) in folder.match_indices('\\').chain([(folder.len(), "")]).filter(|(end, _)| *end > root.len()) {
            let up = &folder[..end];
            inside = inside && *wanted.entry(up.to_lowercase()).or_insert_with(|| {
                !out.has(up.rsplit('\\').next().unwrap_or_default(), true, || up.to_string()) && (places.hidden || fs::symlink_metadata(up).is_ok_and(|about| about.file_attributes() & unseen == 0))
            });
        }
        let Some(about) = inside.then(|| fs::symlink_metadata(path).ok()).flatten() else { continue };
        if out.has(name, about.is_dir(), || path.clone()) || !places.hidden && about.file_attributes() & unseen != 0 {
            continue;
        }
        let folder_too = about.file_attributes() & FILE_ATTRIBUTE_DIRECTORY.0 != 0;
        if folder_too && !about.is_symlink() {
            whole.push(path.clone());
        }
        by_folder.entry(folder).or_default().push((name, folder_too, about.modified().map_or(0, hours)));
    }
    lines.push(b'\n');
    for (folder, names) in by_folder {
        listing::write_folder(lines, folder);
        names.into_iter().for_each(|(name, folder, hours)| listing::write_name(lines, name, folder, hours));
    }
    _ = walk(apart(&whole), places, out, lines, each);
}

// ---- What Windows tells

/// What came since the last time it was written, whole paths; and whether some of it was lost.
#[derive(Default)]
struct News {
    came: HashSet<String>,
    lost: bool,
}

/// Whether Windows is asked to tell of what changes there. Not on what can be taken out, which it would hold in its place.
fn watched(folder: &str) -> bool {
    let Some(drive) = folder.get(..2).filter(|d| d.ends_with(':')) else { return true };
    if unsafe { GetDriveTypeW(&HSTRING::from(format!("{drive}\\"))) } == DRIVE_REMOVABLE {
        return false;
    }
    if far(folder) {
        return true;
    }
    // (A disk by USB says it is as fixed as any: it is its cable that tells.)
    unsafe {
        let Ok(disk) = CreateFileW(&HSTRING::from(format!(r"\\.\{drive}")), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None) else { return true };
        let disk = Owned::new(disk);
        let ask = STORAGE_PROPERTY_QUERY { PropertyId: StorageDeviceProperty, QueryType: PropertyStandardQuery, ..Default::default() };
        let mut about = STORAGE_DEVICE_DESCRIPTOR::default();
        let told = DeviceIoControl(*disk, IOCTL_STORAGE_QUERY_PROPERTY, Some((&raw const ask).cast()), size_of_val(&ask) as u32, Some((&raw mut about).cast()), size_of_val(&about) as u32, None, None);
        const USB: i32 = 7;
        told.is_err() || about.BusType.0 != USB
    }
}

/// Who is told of the names that change in a folder, and in all of those in it.
struct Ear {
    folder: String,
    handle: HANDLE,
    event: Owned<HANDLE>,
    /// Where Windows writes, from when it is asked until it answers: they are not to move.
    waits: Box<OVERLAPPED>,
    told: Box<[u32]>,
    /// It was asked: it will answer. If not, the folder is gone.
    asked: bool,
}

impl Ear {
    fn new(folder: &str) -> Option<Ear> {
        let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
        unsafe {
            let event = Owned::new(CreateEventW(None, true, false, None).ok()?);
            let handle = CreateFileW(&HSTRING::from(format!("{folder}\\")), FILE_LIST_DIRECTORY.0, share, None, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED, None).ok()?;
            let waits = Box::new(OVERLAPPED { hEvent: *event, ..Default::default() });
            let mut ear = Ear { folder: folder.to_string(), handle, event, waits, told: vec![0; ROOM / 4].into(), asked: false };
            ear.ask();
            ear.asked.then_some(ear)
        }
    }

    fn ask(&mut self) {
        let what = FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME;
        self.asked = unsafe { ReadDirectoryChangesW(self.handle, self.told.as_mut_ptr().cast(), ROOM as u32, true, what, None, Some(&mut *self.waits), None) }.is_ok();
        // (Asking puts the event out. If it can't be, nobody would.)
        if !self.asked {
            unsafe { _ = ResetEvent(*self.event) };
        }
    }

    /// Take in what there is to tell, if there is something, and ask for more.
    fn hear(&mut self, news: &mut News) {
        let mut long = 0;
        if !self.asked || unsafe { WaitForSingleObject(*self.event, 0) } != WAIT_OBJECT_0 {
            return;
        }
        let told = unsafe { GetOverlappedResult(self.handle, &*self.waits, &mut long, false) };
        if told.is_ok() {
            // (Nothing at all: it was more than there is room for.)
            news.lost |= long == 0;
            let mut at = 0;
            while (at as u32) < long {
                // SAFETY: Windows wrote `long` bytes of these, one after another, each where the one before says.
                let (action, name, next) = unsafe {
                    let one = self.told.as_ptr().cast::<u8>().add(at).cast::<FILE_NOTIFY_INFORMATION>();
                    let name = std::slice::from_raw_parts((&raw const (*one).FileName).cast::<u16>(), (*one).FileNameLength as usize / 2);
                    ((*one).Action, String::from_utf16_lossy(name), (*one).NextEntryOffset as usize)
                };
                if action == FILE_ACTION_ADDED || action == FILE_ACTION_RENAMED_NEW_NAME {
                    news.came.insert(format!("{}\\{name}", self.folder));
                }
                if next == 0 {
                    break;
                }
                at += next;
            }
        }
        if news.came.len() > MANY {
            (news.came, news.lost) = (HashSet::new(), true);
        }
        self.ask();
    }
}

impl Drop for Ear {
    fn drop(&mut self) {
        unsafe {
            // (What it writes on is let go of only once it has left it.)
            if self.asked && CancelIoEx(self.handle, Some(&*self.waits)).is_ok() {
                _ = GetOverlappedResult(self.handle, &*self.waits, &mut 0, true);
            }
            _ = CloseHandle(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::listing::find;
    use std::path::PathBuf;

    /// A folder of its own, that goes with it.
    struct Made(PathBuf);

    impl Made {
        fn new(name: &str) -> Made {
            let top = std::env::temp_dir().join(format!("lumbak-keeper-{name}-{}", std::process::id()));
            _ = fs::remove_dir_all(&top);
            fs::create_dir_all(top.join("data")).unwrap();
            Made(top)
        }

        fn file(&self, path: &str) {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }

        fn at(&self, path: &str) -> String {
            self.0.join(path).to_string_lossy().into_owned()
        }

        /// What is found for that in the list, from this folder on, by name.
        fn found(&self, typed: &str) -> Vec<String> {
            let top = format!("{}\\", self.0.display());
            let all = View::open(&self.0.join("data")).map(|list| find(&list, typed, 99, &|| false)).unwrap_or_default();
            let mut all: Vec<String> = all.into_iter().map(|p| p.path.replace(&top, "")).collect();
            all.sort();
            all
        }

        /// Wait for that to be what is found.
        fn until(&self, typed: &str, there: &[&str]) {
            for _ in 0..200 {
                if self.found(typed) == there {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            panic!("for {typed}: {:?}, not {there:?}", self.found(typed));
        }
    }

    impl Drop for Made {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn what_is_in_the_folders_is_listed_and_no_more() {
        let made = Made::new("walk");
        for path in ["a\\note.txt", "a\\deep\\er\\note 2.txt", "a\\node_modules\\note 3.txt", "a\\note.dll", "a\\out\\note 4.txt", "a\\seen\\note.bak", "b\\note 5.txt", "c\\note 6.txt", "a\\hid\\note 7.txt"] {
            made.file(path);
        }
        // A link to another folder is there, and what is in that one isn't gone into.
        let linked = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).args([made.at("a\\note link"), made.at("c")]).stdout(std::process::Stdio::null()).status();
        assert!(linked.unwrap().success());
        unsafe { windows::Win32::Storage::FileSystem::SetFileAttributesW(&HSTRING::from(made.at("a\\hid")), FILE_ATTRIBUTE_HIDDEN).unwrap() };
        let mut places = Search { folders: vec![made.at("a"), made.at("a\\deep"), made.at("gone")], leave_out: vec![made.at("a\\out"), "*.bak".into()], ..Search::default() };
        let data = made.0.join("data");
        let keeper = Keeper::new(&data, &places);
        made.until("note", &["a\\deep\\er\\note 2.txt", "a\\note link", "a\\note.txt"]);
        drop(keeper);
        // Asked for other things, it is written again.
        (places.hidden, places.leave_out) = (true, Vec::new());
        places.folders.push(made.at("b"));
        let keeper = Keeper::new(&data, &places);
        made.until("note", &["a\\deep\\er\\note 2.txt", "a\\hid\\note 7.txt", "a\\note link", "a\\note.txt", "a\\out\\note 4.txt", "a\\seen\\note.bak", "b\\note 5.txt"]);
        drop(keeper);
        // And with no folder there is no list.
        assert!(Keeper::new(&data, &Search::default()).is_none());
        assert!(View::open(&data).is_none());
    }

    #[test]
    fn what_comes_later_is_added() {
        let made = Made::new("news");
        made.file("a\\note.txt");
        made.file("b\\dir\\note 9.txt");
        let places = Search { folders: vec![made.at("a")], ..Search::default() };
        let _keeper = Keeper::new(&made.0.join("data"), &places);
        made.until("note", &["a\\note.txt"]);
        // One made, one with another name, one that isn't wanted; and a whole folder that is moved in.
        made.file("a\\sub\\note 2.txt");
        made.file("a\\.git\\note 3.txt");
        fs::rename(made.at("a\\note.txt"), made.at("a\\noted.txt")).unwrap();
        fs::rename(made.at("b\\dir"), made.at("a\\dir")).unwrap();
        // (The old name is in it until all is written again: who finds it sees that it is gone.)
        made.until("note", &["a\\dir\\note 9.txt", "a\\note.txt", "a\\noted.txt", "a\\sub\\note 2.txt"]);
        // While somebody looks through it nothing is lost of what comes.
        let view = View::open(&made.0.join("data")).unwrap();
        assert!(!view.grown());
        made.file("a\\note 4.txt");
        while !view.grown() {
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(view);
        made.until("note 4", &["a\\note 4.txt"]);
    }

    #[test]
    fn a_folder_inside_another_is_listed_once() {
        let folders = ["D:\\", r"C:\Work\Old", r"c:\work", r"C:\Workshop\", " "].map(String::from);
        assert_eq!(apart(&folders), [r"c:\work", r"C:\Workshop", "D:"]);
    }
}
