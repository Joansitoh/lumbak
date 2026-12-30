//! A newer version of the program: fetching it, trusting it and putting it in place of the one there is.
//! What is decided about it is `lumbak_core::update`; when, and what the user is told, is the app's.
//!
//! **What is fetched runs as the user's taskbar**, so nothing of it is believed. [`verify`] is the only door:
//! the file is the one the feed names (SHA-256), who has our private key signed that (ECDSA P-256, by
//! Windows' own CNG; with no key to trust, the feed is GitHub's own list of our releases, asked over https, and its hash is all),
//! Windows' own CNG), and the file itself says it is that version, so that an old release of ours can't be
//! passed off as a new one. It is asked before the file is written down and again just before it is run.
//!
//! Everything here blocks: on a thread of its own, or in the process that swaps.
use crate::cng::sha256;
use crate::{http, taskbar};
use lumbak_core::settings::Channel;
use lumbak_core::update::{Feed, Step, Version, bytes, decide, kept, listed};
use std::ffi::OsString;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, io, thread};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Security::Cryptography::{
    BCRYPT_ECCPUBLIC_BLOB, BCRYPT_ECDSA_P256_ALG_HANDLE, BCRYPT_ECDSA_PUBLIC_P256_MAGIC, BCRYPT_FLAGS, BCRYPT_KEY_HANDLE, BCryptImportKeyPair,
    BCryptVerifySignature,
};
use windows::Win32::System::Threading::{DETACHED_PROCESS, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};
use windows::core::Owned;

/// Why there is no telling, or no having it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// No network, no such server, no answer in time, a certificate that is not good.
    Unreachable,
    /// The server said something else than 200.
    Answer(u32),
    /// What came is not a feed.
    Feed,
    /// The file is not the one that was signed, or it is too big to be.
    File,
    /// It could not be written down, or what puts it in place could not be started.
    Disk,
}

// ---- Trust

/// An exe of ours has this in it, then its version and a `;`.
pub const MARK: &str = "lumbak-version:";

/// Whether who has the private half of `key` (x and y in hexadecimal, one after the other) signed this hash.
fn signed(hash: &[u8; 32], signature: &[u8; 64], key: &str) -> bool {
    let Some(point) = bytes::<64>(key) else { return false };
    // (A `BCRYPT_ECCKEY_BLOB`: what it is, how long each coordinate is, and the two.)
    let mut blob = Vec::with_capacity(72);
    blob.extend(BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
    blob.extend(32u32.to_le_bytes());
    blob.extend(point);
    let mut public = BCRYPT_KEY_HANDLE::default();
    unsafe {
        if BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut public, &blob, 0).is_err() {
            return false;
        }
        let public = Owned::new(public);
        // (By name: a success of another kind, as a warning's, is not this one.)
        BCryptVerifySignature(*public, None, hash, signature, BCRYPT_FLAGS(0)).0 == 0
    }
}

/// Whether `file` may be run: it is what `feed` says, signed with our key, and the version it says. With no key there
/// is no signature to ask for: the feed is then what GitHub lists (`find`), never a file of somebody's.
pub fn verify(file: &[u8], feed: &Feed, key: &str) -> bool {
    let mark = format!("{MARK}{};", feed.version);
    sha256(file) == Some(feed.sha256) && (key.is_empty() || signed(&feed.sha256, &feed.signature, key)) && file.windows(mark.len()).any(|at| at == mark.as_bytes())
}

// ---- Finding one

/// Who asks: its version, the key it trusts, the user's channel, the last version put in place here, and
/// whether the user asked for this.
pub struct Asker<'a> {
    pub mine: Version,
    pub key: &'a str,
    /// With no key: where a release's file has to be, the beginning of its address.
    pub from: &'a str,
    pub channel: Channel,
    pub tried: &'a str,
    pub by_hand: bool,
}

pub enum Found {
    Nothing,
    Refused(Version),
    /// Verified: the version, the feed as it came, and the file.
    New(Version, String, Vec<u8>),
}

const FEED_MOST: usize = 16 << 10;
/// GitHub's list of thirty releases, with their notes.
const LIST_MOST: usize = 2 << 20;
/// Six times what the program may weigh.
const FILE_MOST: usize = 32 << 20;

/// What the channel at `base` has for `who`. `get` brings what is at an address, of so many bytes at most, and is told the version if
/// it is its file; one already there at `had` is not brought again if it is the one.
pub fn find(who: &Asker, base: &str, had: &Path, get: impl Fn(&str, usize, Option<Version>) -> Result<Vec<u8>, Trouble>) -> Result<Found, Trouble> {
    // With no key `base` is GitHub's list of our releases, which tells each file's hash; with one, where our signed feeds are.
    let (feed, text) = if who.key.is_empty() {
        let list = String::from_utf8(get(base, LIST_MOST, None)?).map_err(|_| Trouble::Feed)?;
        let Some(feed) = listed(&list, who.from, who.channel).ok_or(Trouble::Feed)? else { return Ok(Found::Nothing) };
        let text = feed.written();
        (feed, text)
    } else {
        let text = String::from_utf8(get(&format!("{base}/{}.toml", who.channel.name()), FEED_MOST, None)?).map_err(|_| Trouble::Feed)?;
        (Feed::parse(&text).ok_or(Trouble::Feed)?, text)
    };
    match decide(who.mine, &feed, who.channel, who.tried, who.by_hand) {
        Step::Stay => Ok(Found::Nothing),
        Step::Refuse => Ok(Found::Refused(feed.version)),
        Step::Take => {
            let good = |file: &Vec<u8>| verify(file, &feed, who.key);
            let file = match fs::read(had).ok().filter(good) {
                Some(file) => file,
                None => Some(get(&feed.url, FILE_MOST, Some(feed.version))?).filter(good).ok_or(Trouble::File)?,
            };
            Ok(Found::New(feed.version, text, file))
        }
    }
}

/// What is at `url`, all of it: `most` bytes at most, and no longer than `within`. `came` hears how many there are so far, and of how
/// many, if that is known.
pub fn fetch(url: &str, most: usize, within: Duration, came: &dyn Fn(usize, Option<usize>)) -> Result<Vec<u8>, Trouble> {
    match http::told("GET", url, &[], None, (most, within), came) {
        Ok((200, all)) => Ok(all.bare()),
        Ok((status, _)) | Err(http::Fail::Answer(status)) => Err(Trouble::Answer(status)),
        Err(http::Fail::Wrong) => Err(Trouble::Feed),
        Err(http::Fail::Unreachable) => Err(Trouble::Unreachable),
        Err(http::Fail::TooBig) => Err(Trouble::File),
    }
}

// ---- Keeping it until it is put in place

/// The program and what stands beside it.
pub struct Files {
    pub exe: PathBuf,
    /// The one to put in place: only ever written whole, and verified.
    pub new: PathBuf,
    /// The one there was, until the new one has run well.
    pub old: PathBuf,
    /// The feed that came with the new one, in the data folder.
    feed: PathBuf,
}

impl Files {
    pub fn of(exe: &Path, data: &Path) -> Files {
        Files { exe: exe.to_path_buf(), new: exe.with_added_extension("new"), old: exe.with_added_extension("old"), feed: data.join("update.toml") }
    }

    /// The new one is there to be put in place, also after a restart.
    pub fn keep(&self, feed: &str, file: &[u8]) -> io::Result<()> {
        // (The feed last: with none of it, or that of another file, the file is nothing.)
        fs::write(&self.new, file)?;
        fs::write(&self.feed, feed)
    }

    /// The version waiting to be put in place, if there is one for `who`: all of it looked at anew.
    pub fn waiting(&self, who: &Asker) -> Option<Version> {
        let feed = Feed::parse(&fs::read_to_string(&self.feed).ok()?)?;
        let take = decide(who.mine, &feed, who.channel, who.tried, who.by_hand) == Step::Take;
        (take && verify(&fs::read(&self.new).ok()?, &feed, who.key)).then_some(feed.version)
    }

    /// Nothing waits any more.
    pub fn forget(&self) {
        _ = fs::remove_file(&self.feed);
        _ = fs::remove_file(&self.new);
    }
}

// ---- Putting it in place

/// The process that does it: another one of the same exe, as the guard is.
const SWAP: &str = "--update-swap";

/// Start the process that puts what waits in place once this one has ended. It runs already when this returns.
pub fn spawn_swap(data: &Path) -> io::Result<()> {
    taskbar::start(SWAP, std::process::id(), &std::path::absolute(data)?).map(|_| ())
}

/// And the one that only starts it again.
const RESTART: &str = "--restart-after";

pub fn spawn_restart(data: &Path) -> io::Result<()> {
    taskbar::start(RESTART, std::process::id(), &std::path::absolute(data)?).map(|_| ())
}

/// Whether this process was started by `spawn_restart`: the process to wait for.
pub fn restart_args() -> Option<u32> {
    parse_role(RESTART, std::env::args_os().skip(1).collect()).map(|(pid, _)| pid)
}

/// Whether this process was started by `spawn_swap`: the process to wait for, and the data folder.
pub fn swap_args() -> Option<(u32, PathBuf)> {
    parse_swap(std::env::args_os().skip(1).collect())
}

fn parse_swap(args: Vec<OsString>) -> Option<(u32, PathBuf)> {
    parse_role(SWAP, args)
}

fn parse_role(what: &str, args: Vec<OsString>) -> Option<(u32, PathBuf)> {
    let [role, pid, data] = &args[..] else { return None };
    (role == what).then(|| Some((pid.to_str()?.parse().ok()?, PathBuf::from(data))))?
}

/// Until process `pid` ends.
pub fn wait_for(pid: u32) {
    // (It can't be opened: it has ended.)
    if let Ok(process) = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        unsafe { WaitForSingleObject(*Owned::new(process), INFINITE) };
    }
}

/// What [`warm`] starts a program with: it ends at once.
pub const READY: &str = "--ready";

/// The file that waits is run once, to do nothing. An antivirus holds a program that nobody knows the first time it is started, for
/// seconds at times: better now, with a bar on the screen, than between the old one and the new one. (Only ever one of ours, verified.)
pub fn warm(new: &Path) {
    if let Ok(child) = Command::new(new).arg(READY).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(DETACHED_PROCESS.0).spawn() {
        _ = ended(child, Duration::from_secs(30));
    }
}

/// The taskbar, started with nothing of ours in its hands, and in its own folder: one opened from a USB stick would
/// keep that from being taken out.
pub fn run(exe: &Path) -> io::Result<Child> {
    Command::new(exe).arg("--take").current_dir(exe.parent().unwrap_or(exe)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(DETACHED_PROCESS.0).spawn()
}

/// The new file takes the name of the one there is, which must have ended (a guard may still run from it: a file
/// that runs can be renamed, not written), and is started and watched for `watch`. If it doesn't keep running the
/// one there was is put back, and started. Whether the new one is there in the end.
pub fn swap(files: &Files, watch: Duration, start: impl Fn(&Path) -> io::Result<Child>) -> bool {
    // ponytail: two renames, with no exe by that name in between. The power going right then leaves Windows' own
    // taskbar and `.old`; Windows' transactions if that ever happens to somebody.
    if rename(&files.exe, &files.old).is_err() {
        _ = start(&files.exe);
        return false;
    }
    let good = rename(&files.new, &files.exe).is_ok() && start(&files.exe).is_ok_and(|child| kept(ended(child, watch)));
    if !good {
        // Out of the way (its own guard may still run from it), and the one that worked back in.
        _ = rename(&files.exe, &files.new);
        _ = rename(&files.old, &files.exe);
        _ = start(&files.exe);
    }
    good
}

/// How long after its start it ended, and how, if it did before `watch` was over.
pub(crate) fn ended(mut child: Child, watch: Duration) -> Option<(Duration, i32)> {
    let since = Instant::now();
    unsafe { WaitForSingleObject(HANDLE(child.as_raw_handle()), watch.as_millis() as u32) };
    let status = child.try_wait().ok()??;
    // (Everything ends when Windows does.)
    // ponytail: one that hangs with nothing on the screen passes for one that runs. To ask for its window if a
    // release ever does that.
    (unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } == 0).then(|| (since.elapsed(), status.code().unwrap_or(1)))
}

pub(crate) fn rename(from: &Path, to: &Path) -> io::Result<()> {
    patiently(|| fs::rename(from, to))
}

/// An antivirus may hold a file that is just there: it is asked again for two seconds.
pub(crate) fn patiently(act: impl Fn() -> io::Result<()>) -> io::Result<()> {
    for _ in 0..10 {
        match act() {
            Err(e) if e.kind() != io::ErrorKind::NotFound => thread::sleep(Duration::from_millis(200)),
            done => return done,
        }
    }
    act()
}

#[cfg(test)]
mod tests;
