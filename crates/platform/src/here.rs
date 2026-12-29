//! What is said, written down on this PC while it is said (`lumbak_core::lumbi::here`): what it takes is brought when the person asks for it,
//! looked at before anything of it is used, and deleted by a click. Who writes is this program again, on its own: it runs only while a
//! conversation is open, its memory goes with it, and if it falls over the taskbar doesn't. It is told and tells nothing but what is being said.
use crate::brain::{Halt, start};
use crate::cng::sha256;
use crate::http;
use crate::install::linked;
use lumbak_core::lumbi::here::{self, ALL, Brought};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use tinyasr::{Event, Files, Models, Options, Session, Word};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Missing,
    /// So much of a hundred.
    Coming(u8),
    /// It didn't come whole, or it can't be written down.
    Lost,
    There,
}

/// The lumbak's data folder.
static DATA: OnceLock<PathBuf> = OnceLock::new();
/// What is being brought, or that it was lost; and which time it is: another number stops the one before.
static COMING: Mutex<Option<State>> = Mutex::new(None);
static TURN: AtomicU32 = AtomicU32::new(0);

pub fn keep_in(data: &Path) { _ = DATA.set(data.into()); }

fn folder() -> Option<PathBuf> { DATA.get().map(|data| here::folder(data)) }
fn coming() -> MutexGuard<'static, Option<State>> { COMING.lock().unwrap_or_else(PoisonError::into_inner) }

pub fn state() -> State {
    if let Some(state) = *coming() { return state }
    if folder().is_some_and(|folder| !linked(&folder) && ALL.iter().all(|one| whole(&folder, one))) { State::There } else { State::Missing }
}

/// (Each takes its name only once it was looked at.)
fn whole(folder: &Path, one: &Brought) -> bool { fs::metadata(folder.join(one.file)).is_ok_and(|m| m.is_file() && m.len() == one.long) }

/// Bring it, unless it is coming. `tell` is called on another thread as it comes.
pub fn bring(tell: fn()) {
    let Some(folder) = folder() else { return };
    if matches!(state(), State::Coming(_) | State::There) { return }
    let turn = TURN.fetch_add(1, SeqCst) + 1;
    *coming() = Some(State::Coming(0));
    let went = std::thread::Builder::new().name("hears".into()).spawn(move || {
        let live = || TURN.load(SeqCst) == turn;
        let told = |all: u64| {
            let now = State::Coming((all * 100 / ALL.iter().map(|one| one.size).sum::<u64>()).min(99) as u8);
            if live() && coming().replace(now) != Some(now) { tell(); }
        };
        let came = fetch(&folder, &live, &told);
        // (Stopped by hand, whoever did it said how it is.)
        if live() { *coming() = came.is_err().then_some(State::Lost); }
        tell();
    });
    if went.is_err() { *coming() = Some(State::Lost); }
}

/// It isn't wanted: what is coming stops, and what came is deleted.
pub fn forget() {
    TURN.fetch_add(1, SeqCst);
    *coming() = None;
    let Some(folder) = folder().filter(|f| !linked(f)) else { return };
    // (Who reads them may be ending still.)
    for _ in 0..20 {
        let left = here::files().filter(|name| fs::remove_file(folder.join(name)).is_err_and(|e| e.kind() != io::ErrorKind::NotFound)).count();
        if left == 0 { break }
        std::thread::sleep(Duration::from_millis(50));
    }
    _ = fs::remove_dir(&folder);
}

fn fetch(folder: &Path, live: &dyn Fn() -> bool, told: &dyn Fn(u64)) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    if linked(folder) { return Err(io::Error::other("it leads elsewhere")) }
    let mut before = 0;
    for one in &ALL {
        if !whole(folder, one) {
            let (all, new) = (bytes(one, live, &|all| told(before + all))?, folder.join(format!("{}.new", one.file)));
            let kept = here::unwrap(&all, one.long as usize).ok_or(io::ErrorKind::InvalidData.into()).and_then(|all| fs::write(&new, all)).and_then(|()| if live() { fs::rename(&new, folder.join(one.file)) } else { Err(io::ErrorKind::Interrupted.into()) });
            if kept.is_err() { _ = fs::remove_file(&new); }
            kept?;
        }
        before += one.size;
    }
    Ok(())
}

/// How much of it is asked for at once: what some have between them and the network, as an antivirus, lets nothing longer than 10 MB go by. And how many times each.
const AT_ONCE: u64 = 4 << 20;
const TIMES: usize = 3;

/// That, whole and as it should be.
fn bytes(what: &Brought, live: &dyn Fn() -> bool, told: &dyn Fn(u64)) -> io::Result<Vec<u8>> {
    let mut all: Vec<u8> = Vec::with_capacity(what.size as usize);
    while (all.len() as u64) < what.size {
        let end = (all.len() as u64 / AT_ONCE + 1).saturating_mul(AT_ONCE).min(what.size);
        // (Each time it goes on from where it was.)
        for _ in 0..TIMES {
            let from = all.len() as u64;
            _ = http::part(what.url, from..end, Duration::from_secs(600), &mut |piece| {
                if !live() || (all.len() + piece.len()) as u64 > end { return false }
                all.extend_from_slice(piece);
                told(all.len() as u64);
                true
            });
            if all.len() as u64 == end || !live() { break }
            std::thread::sleep(Duration::from_millis(500));
        }
        if all.len() as u64 != end { return Err(io::Error::other("it doesn't come")) }
    }
    let good = sha256(&all).is_some_and(|h| h.iter().map(|b| format!("{b:02x}")).collect::<String>() == what.hash);
    if good { Ok(all) } else { Err(io::Error::other("not what it should be")) }
}

/// What it is given: sound as it comes, that what was being said is over, or that it isn't for anybody.
pub(crate) enum Flow { Sound(Vec<i16>), Over, Lost }

/// What it tells: that it can hear, what was said so far, all that was said (one for each `Over`; empty, if it was no word), or that it is gone.
pub(crate) enum Wrote { Ready, So(String), Whole(String), Gone }

/// Who writes it down, while it runs.
pub(crate) struct Writer { halt: Halt, sound: Sender<Flow> }

impl Drop for Writer {
    fn drop(&mut self) { self.halt.stop(); }
}

/// How this program is told to be the one that writes, with the folder and the language after it.
const WRITES: &str = "--writes-down";

impl Writer {
    /// It is there in some 0.2 s; what it is given before waits for it. `tell` is called from another thread, and only leaves word.
    pub fn new(spanish: bool, tell: impl Fn(Wrote) + Send + 'static) -> Option<Self> {
        let halt = Halt::new().ok()?;
        let mut command = Command::new(std::env::current_exe().ok()?);
        command.arg(WRITES).arg(folder()?).arg(if spanish { "es" } else { "en" }).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0);
        let mut child = start(&mut command, &halt)?;
        let ((sound, given), mut to, from) = (channel::<Flow>(), child.stdin.take()?, child.stdout.take()?);
        // (Each ends by itself when it does.)
        std::thread::Builder::new().spawn(move || while let Ok(flow) = given.recv() { if to.write_all(&sent(&flow)).is_err() { break } }).ok()?;
        std::thread::Builder::new().spawn(move || {
            for text in BufReader::new(from).lines() {
                let Ok(text) = text else { break };
                tell(match text.split_at_checked(1) { Some(("?", so)) => Wrote::So(here::read(so)), Some(("=", all)) => Wrote::Whole(here::read(all)), _ => Wrote::Ready });
            }
            tell(Wrote::Gone);
        }).ok()?;
        Some(Self { halt, sound })
    }

    pub fn takes(&self, flow: Flow) { _ = self.sound.send(flow); }
}

/// How long the sound is in bytes, and the sound; nothing, when it is over.
fn sent(flow: &Flow) -> Vec<u8> {
    match flow {
        Flow::Sound(samples) => (samples.len() as u32 * 2).to_le_bytes().into_iter().chain(samples.iter().flat_map(|s| s.to_le_bytes())).collect(),
        Flow::Over => vec![0; 4],
        Flow::Lost => vec![0xff; 4],
    }
}

/// This program is the one that writes, if it was started to be.
pub fn main() -> Option<i32> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [what, folder, language] = &args[..] else { return None };
    if what != WRITES { return None }
    let language = if language == "es" { "es" } else { "en" };
    Some(i32::from(writes(folder.as_ref(), language, &mut io::stdin().lock(), &mut io::stdout().lock()).is_err()))
}

/// Until nobody gives it anything: then `from` ends, as an error.
fn writes(folder: &Path, language: &str, from: &mut dyn Read, to: &mut dyn Write) -> io::Result<()> {
    let read = |n: usize| fs::read(folder.join(ALL[n].file));
    let models = Models::load(Files { vad: &read(0)?, asr: &read(1)? }).map_err(io::Error::other)?;
    let (since, mut now, mut told) = (Instant::now(), None::<(Session, Vec<Word>)>, String::new());
    let begun = || Session::new(&models, &[language], Options { clock: Some(Box::new(move || since.elapsed().as_secs_f64())), ..Options::default() });
    writeln!(to, "!")?;
    to.flush()?;
    loop {
        let mut long = [0; 4];
        from.read_exact(&mut long)?;
        let (mark, said) = match u32::from_le_bytes(long) {
            u32::MAX => { (now, told) = (None, String::new()); continue }
            0 => {
                let mut all = now.take().map(|(mut session, mut all)| { let last = session.finish(); so(last, &mut all); all }).unwrap_or_default();
                told.clear();
                ('=', text(&std::mem::take(&mut all)))
            }
            // (A second is a lot for one piece.)
            long if long > 64_000 => return Err(io::ErrorKind::InvalidData.into()),
            long => {
                let mut sound = vec![0; long as usize];
                from.read_exact(&mut sound)?;
                let sound: Vec<f32> = sound.as_chunks().0.iter().map(|s| f32::from(i16::from_le_bytes(*s)) / 32768.0).collect();
                let (session, all) = now.get_or_insert_with(|| (begun(), Vec::new()));
                let heard = session.push(&sound);
                let Some(open) = so(heard, all) else { continue };
                let said = text(&[&all[..], &open].concat());
                if said == told { continue }
                told.clone_from(&said);
                ('?', said)
            }
        };
        writeln!(to, "{mark}{said}")?;
        to.flush()?;
    }
}

/// What came is added to what is sure; and what isn't yet, if anything changed.
fn so(heard: Vec<Event>, sure: &mut Vec<Word>) -> Option<Vec<Word>> {
    let mut open = None;
    for event in heard {
        match event {
            Event::Commit(words) => { sure.extend(words); open = Some(Vec::new()); }
            Event::Partial { open: words, tail } => open = Some([words, tail].concat()),
            _ => {}
        }
    }
    open
}

fn text(words: &[Word]) -> String {
    let mut all = String::new();
    for word in words {
        if !word.join && !all.is_empty() { all.push(' '); }
        all += &word.text.replace(['\r', '\n'], " ");
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real thing: `LUMBAK_HEARS` is a folder with what is brought, and some `*.wav`. Nothing is downloaded.
    #[test]
    #[ignore = "wants what is downloaded"]
    fn it_writes_down_what_a_file_says() {
        let folder = PathBuf::from(std::env::var_os("LUMBAK_HEARS").unwrap());
        for one in &ALL {
            let wrapped = fs::read(folder.join(one.url.rsplit('/').next().unwrap())).unwrap();
            let since = Instant::now();
            let all = here::unwrap(&wrapped, one.long as usize).unwrap();
            println!("{}: unwrapped in {:?}", one.file, since.elapsed());
            fs::write(folder.join(one.file), all).unwrap();
        }
        let mut given = Vec::new();
        for file in fs::read_dir(&folder).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "wav")) {
            let (rate, samples) = lumbak_core::lumbi::live::unwav(&fs::read(&file).unwrap()).unwrap();
            assert_eq!(rate, lumbak_core::lumbi::live::HEARS);
            for piece in samples.chunks(480) { given.extend(sent(&Flow::Sound(piece.to_vec()))); }
            given.extend(sent(&Flow::Over));
        }
        // (Nothing said, and something that isn't for anybody.)
        for flow in [Flow::Sound(vec![3; 16_000]), Flow::Lost, Flow::Over, Flow::Sound(vec![0; 16_000]), Flow::Over] { given.extend(sent(&flow)); }
        let (since, mut out) = (Instant::now(), Vec::new());
        assert_eq!(writes(&folder, "es", &mut &given[..], &mut out).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        let out = String::from_utf8(out).unwrap();
        println!("{out}{:?}", since.elapsed());
        assert!(out.starts_with("!\n?") && out.ends_with("\n=\n=\n"));
    }

    #[test]
    fn a_folder_with_less_than_all_is_not_there() {
        let folder = std::env::temp_dir().join(format!("lumbak-hears-less-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        for one in &ALL { fs::write(folder.join(one.file), "x").unwrap(); }
        assert!(!whole(&folder, &ALL[0]) && writes(&folder, "es", &mut &[][..], &mut Vec::new()).is_err());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn what_is_sent_says_how_long_it_is() {
        assert_eq!(sent(&Flow::Sound(vec![1, -1])), [4, 0, 0, 0, 1, 0, 0xff, 0xff]);
        assert_eq!((sent(&Flow::Over), sent(&Flow::Lost)), (vec![0; 4], vec![0xff; 4]));
    }
}
