//! The helper: this program with an administrator's rights, no window, and one thread that sleeps. It does what the bar can't about
//! an administrator's windows, and nothing else: puts one to sleep, back, in front or asks it to close; and hears the bar's keys while
//! one is in front.
//!
//! Any program of the user can write to its pipe, and all of it is taken as hostile: it reads a fixed number of bytes that can only
//! mean one of a few things (`Ask::read`), looks for itself at the window that comes with them, waits for nobody longer than
//! [`SOON`], and opens, starts and writes nothing whatever it is told. It uses no COM, which looks things up where the user can write.
use super::setup::{Rights, in_place};
use super::{WM_KEY, high_window, session_of};
use crate::{keys, wins};
use lumbak_core::admin::{Answer, Ask, Do, REQUEST, Sid, pipe, pipe_rights, told};
use lumbak_core::keys::{Action, Wants};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_PIPE_CONNECTED, HANDLE, HWND, LPARAM, WAIT_FAILED, WPARAM};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED};
use windows::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientProcessId, PIPE_READMODE_MESSAGE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_MESSAGE};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Input::KeyboardAndMouse::{IsWindowEnabled, VK_LWIN, VK_RWIN};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, DispatchMessageW, EVENT_SYSTEM_FOREGROUND, FindWindowExW, GetDesktopWindow, GetForegroundWindow, GetLastActivePopup, GetShellWindow, GetWindowThreadProcessId,
    IsIconic, IsWindow, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, PostThreadMessageW, QS_ALLINPUT, SW_RESTORE, ShowWindowAsync, SwitchToThisWindow, WINEVENT_OUTOFCONTEXT,
};
use windows::core::{HSTRING, Owned, Result, w};

/// Whoever comes says it in this long, and goes in as much. (Milliseconds.)
const SOON: u32 = 200;
/// Started and no bar comes: it ends.
const ALONE: Duration = Duration::from_secs(10);
/// Something is to be looked at again.
const AGAIN: u32 = 50;

/// The bar and the thread of it that is told of its keys.
static BAR: AtomicU32 = AtomicU32::new(0);
static LOOP: AtomicU32 = AtomicU32::new(0);

/// Until the bar ends. False: it isn't what it should be, or can't.
pub(super) fn main(user: &Sid) -> bool {
    let Some(session) = session_of(std::process::id()).filter(|_| in_place(user)) else { return false };
    let Ok(pipe) = Pipe::new(&pipe(user, session), &pipe_rights(user)) else { return false };
    // Another window in front wakes this thread, which then looks.
    unsafe extern "system" fn woken(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {}
    let front = unsafe { SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(woken), 0, 0, WINEVENT_OUTOFCONTEXT) };
    let mut helper = Helper { session, bar: None, until: Instant::now() + ALONE, wants: Wants::default(), hears: false, waited: 0 };
    while pipe.come(|event| helper.wait(event)) {
        pipe.serve(|ask, who| helper.answer(ask, who));
    }
    keys::stop();
    unsafe { _ = UnhookWinEvent(front) };
    true
}

struct Helper {
    session: u32,
    /// Its process: it ends with it.
    bar: Option<Owned<HANDLE>>,
    until: Instant,
    wants: Wants,
    /// The keys' hook is in; and how many times it has been left in, for Win was down.
    hears: bool,
    waited: u32,
}

impl Helper {
    /// Until `event`. False: it is time to end.
    fn wait(&mut self, event: HANDLE) -> bool {
        loop {
            let again = self.follow();
            let left = match self.bar {
                Some(_) => INFINITE,
                None => self.until.saturating_duration_since(Instant::now()).as_millis() as u32,
            };
            if left == 0 {
                return false;
            }
            let all = [event, self.bar.as_ref().map_or(event, |bar| **bar)];
            let all = &all[..1 + self.bar.is_some() as usize];
            let came = unsafe { MsgWaitForMultipleObjects(Some(all), false, if again { left.min(AGAIN) } else { left }, QS_ALLINPUT) };
            if came.0 == 0 {
                return true;
            }
            if came == WAIT_FAILED || (came.0 as usize) < all.len() {
                return false;
            }
            let mut m = MSG::default();
            while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe { DispatchMessageW(&m) };
            }
        }
    }

    /// The keys are heard while an administrator's window is in front, and only then: the rest of the time it is the bar that is
    /// called. True: it is to be looked at again in a moment.
    fn follow(&mut self) -> bool {
        // (With none in front, as when the PC is locked, it is nobody's.)
        let front = unsafe { GetForegroundWindow() };
        let hears = self.bar.is_some() && self.wants != Wants::default() && high_window(front);
        if hears == self.hears {
            self.waited = 0;
            return false;
        }
        if hears {
            // (It greets before it has a window, as it starts.)
            LOOP.store(loop_of(BAR.load(SeqCst)), SeqCst);
            self.hears = keys::start(self.wants, acted).is_ok();
            return false;
        }
        // Win and a number brought another window, and Win is still down: the bar never saw it go down, and wouldn't know that its
        // release is to be hidden from Windows. (Five seconds at the most: Win and L lock the PC, and that release never comes.)
        self.waited += 1;
        if self.waited < 100 && [VK_LWIN, VK_RWIN].iter().any(|vk| keys::down(vk.0 as u32)) {
            return true;
        }
        keys::stop();
        (self.hears, self.waited) = (false, 0);
        false
    }

    /// `who`: the process that asks.
    fn answer(&mut self, ask: Ask, who: u32) -> Answer {
        let done = match ask {
            Ask::Keys(wants, volume) => {
                keys::volume(volume);
                self.listen(wants, who)
            }
            Ask::Act(what, window) => act(what, HWND(window as _), self.session),
        };
        if done { Answer::Done } else { Answer::No }
    }

    /// That process is the bar from now on.
    // ponytail: whoever says so is believed. Its file is where the user's programs can write, so its path would prove nothing; and all
    // there is to win is being told that Win was pressed.
    fn listen(&mut self, wants: Wants, who: u32) -> bool {
        let Some(process) = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, who).map(|p| Owned::new(p)) }.ok().filter(|_| session_of(who) == Some(self.session)) else { return false };
        if self.hears && wants != self.wants {
            keys::stop();
            self.hears = false;
        }
        (self.bar, self.wants) = (Some(process), wants);
        BAR.store(who, SeqCst);
        true
    }
}

/// The thread of the bar's windows. (0: it has none yet, and is told nothing.)
fn loop_of(process: u32) -> u32 {
    let mut last = None;
    while let Ok(window) = unsafe { FindWindowExW(None, last, w!("lumbak2-input"), None) } {
        let mut of = 0;
        let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut of)) };
        if of == process {
            return thread;
        }
        last = Some(window);
    }
    0
}

/// On the hook's thread, inside it. The bar is told what to do and not what was pressed; and as it was this process that Windows gave
/// the key, it is this one that can let the bar come to the front.
fn acted(action: Action) {
    keys::nudge();
    unsafe {
        _ = AllowSetForegroundWindow(BAR.load(SeqCst));
        _ = PostThreadMessageW(LOOP.load(SeqCst), WM_KEY, WPARAM(told(action)), LPARAM(0));
    }
}

/// An app's window, of this session, and an administrator's: what is anybody's the bar can do by itself, and the rest isn't a taskbar's.
fn allowed(h: HWND, session: u32) -> bool {
    let whole = unsafe { IsWindow(Some(h)).as_bool() && h != GetShellWindow() && h != GetDesktopWindow() };
    whole && wins::is_app_window(h) && session_of(wins::pid_of(h)) == Some(session) && high_window(h)
}

fn act(what: Do, h: HWND, session: u32) -> bool {
    if !allowed(h, session) {
        return false;
    }
    match what {
        Do::Minimize => wins::minimize(h.0 as isize),
        Do::Close => wins::close_window(h.0 as isize),
        Do::Bring => bring(h),
    }
    true
}

/// (Not `wins::activate`, which may type an Escape: this process types nothing for anybody.)
fn bring(h: HWND) {
    unsafe {
        let mut h = h;
        if IsIconic(h).as_bool() {
            _ = ShowWindowAsync(h, SW_RESTORE);
            // (Whoever asked waits.)
            for _ in 0..10 {
                if !IsIconic(h).as_bool() {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
        } else if !IsWindowEnabled(h).as_bool() {
            h = GetLastActivePopup(h);
        }
        SwitchToThisWindow(h, true);
    }
}

// ---- The pipe

/// One at a time comes to it, says one thing, is answered and goes.
pub(super) struct Pipe {
    pipe: Owned<HANDLE>,
    /// What was asked of it is done.
    event: Owned<HANDLE>,
}

impl Pipe {
    /// An error if there is one of that name already, whoever made it.
    pub(super) fn new(name: &str, rights: &str) -> Result<Pipe> {
        let rights = Rights::of(rights)?;
        let how = PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_REJECT_REMOTE_CLIENTS;
        unsafe {
            let event = Owned::new(CreateEventW(None, true, false, None)?);
            let pipe = CreateNamedPipeW(&HSTRING::from(name), PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE, how, 1, 64, 64, 0, Some(&rights.given()));
            if pipe.is_invalid() {
                return Err(windows::core::Error::from_thread());
            }
            Ok(Pipe { pipe: Owned::new(pipe), event })
        }
    }

    fn asked(&self) -> OVERLAPPED {
        OVERLAPPED { hEvent: *self.event, ..Default::default() }
    }

    /// Somebody came. `wait` waits for the event, and says whether it is still worth it.
    pub(super) fn come(&self, mut wait: impl FnMut(HANDLE) -> bool) -> bool {
        loop {
            let mut asked = self.asked();
            let Err(e) = (unsafe { ConnectNamedPipe(*self.pipe, Some(&mut asked)) }) else { return true };
            if e.code() == ERROR_PIPE_CONNECTED.to_hresult() {
                return true;
            } else if e.code() == ERROR_NO_DATA.to_hresult() {
                // (Came and went.)
                unsafe { _ = DisconnectNamedPipe(*self.pipe) };
                continue;
            } else if e.code() != ERROR_IO_PENDING.to_hresult() {
                return false;
            }
            let came = wait(*self.event);
            if !came {
                self.take_back(&asked);
            }
            return came;
        }
    }

    /// Windows writes in `asked` until it is done with it.
    fn take_back(&self, asked: &OVERLAPPED) {
        let mut n = 0;
        unsafe {
            _ = CancelIoEx(*self.pipe, Some(asked));
            _ = GetOverlappedResult(*self.pipe, asked, &mut n, true);
        }
    }

    /// How many bytes went or came. None: it wasn't in time, or couldn't be.
    fn within(&self, most: u32, start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> Result<()>) -> Option<usize> {
        let (mut asked, mut n) = (self.asked(), 0);
        if start(*self.pipe, &mut asked).is_err_and(|e| e.code() != ERROR_IO_PENDING.to_hresult()) {
            return None;
        }
        if unsafe { GetOverlappedResultEx(*self.pipe, &asked, &mut n, most, false) }.is_err() {
            self.take_back(&asked);
            return None;
        }
        Some(n as usize)
    }

    /// Who came is heard, answered and sent away.
    pub(super) fn serve(&self, answer: impl FnOnce(Ask, u32) -> Answer) {
        // (One byte more than there can be, to tell what is longer.)
        let (mut asked, mut who) = ([0; REQUEST + 1], 0);
        let read = |to: &mut [u8]| self.within(SOON, |pipe, asked| unsafe { ReadFile(pipe, Some(to), None, Some(asked)) });
        if let Some(n) = read(&mut asked)
            && unsafe { GetNamedPipeClientProcessId(*self.pipe, &mut who) }.is_ok()
        {
            let said = Ask::read(&asked[..n]).map_or_else(|no| no, |ask| answer(ask, who)).bytes();
            if self.within(SOON, |pipe, asked| unsafe { WriteFile(pipe, Some(&said), None, Some(asked)) }).is_some() {
                // Sent away now, it would lose what it hasn't read yet: it goes by itself, or time is up.
                read(&mut [0]);
            }
        }
        unsafe { _ = DisconnectNamedPipe(*self.pipe) };
    }
}

#[cfg(test)]
mod tests {
    use super::super::talk;
    use super::*;
    use std::fs;
    use std::io::{Read, Write};
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    /// A pipe of the test's, served by a thread as the helper does, that says yes to all and keeps what it was asked.
    struct Bench {
        name: String,
        heard: Arc<Mutex<Vec<(Ask, u32)>>>,
        over: Arc<AtomicBool>,
        thread: Option<thread::JoinHandle<()>>,
    }

    impl Bench {
        fn new(test: &str) -> Bench {
            let name = format!(r"\\.\pipe\lumbak-test-{}-{test}", std::process::id());
            let user = Sid::parse(&crate::programs::sid().unwrap()).unwrap();
            let (heard, over) = (Arc::new(Mutex::new(Vec::new())), Arc::new(AtomicBool::new(false)));
            let (to, end, called) = (heard.clone(), over.clone(), name.clone());
            let (made, ready) = std::sync::mpsc::channel();
            let thread = lumbak_core::aside::spawn(move || {
                let pipe = Pipe::new(&called, &pipe_rights(&user)).unwrap();
                made.send(()).unwrap();
                let wait = |event| loop {
                    if unsafe { MsgWaitForMultipleObjects(Some(&[event]), false, 10, QS_ALLINPUT) }.0 == 0 {
                        return true;
                    } else if end.load(SeqCst) {
                        return false;
                    }
                };
                while pipe.come(wait) {
                    pipe.serve(|ask, who| {
                        to.lock().unwrap().push((ask, who));
                        Answer::Done
                    });
                }
            });
            ready.recv().unwrap();
            Bench { name, heard, over, thread: Some(thread) }
        }

        fn raw(&self) -> fs::File {
            for _ in 0..200 {
                if let Ok(pipe) = fs::OpenOptions::new().read(true).write(true).open(&self.name) {
                    return pipe;
                }
                thread::sleep(Duration::from_millis(5));
            }
            panic!("nobody opens");
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            self.over.store(true, SeqCst);
            _ = self.thread.take().unwrap().join();
        }
    }

    #[test]
    fn what_the_bar_asks_is_heard_and_answered() {
        let (bench, me) = (Bench::new("asked"), std::process::id());
        let keys = Ask::Keys(Wants { start: true, ..Default::default() }, true);
        for ask in [keys, Ask::Act(Do::Close, 7), keys] {
            assert_eq!(talk(&bench.name, |server| server == me, ask).unwrap(), Answer::Done);
        }
        assert_eq!(*bench.heard.lock().unwrap(), [(keys, me), (Ask::Act(Do::Close, 7), me), (keys, me)]);
    }

    /// Somebody else's pipe of that name is told nothing.
    #[test]
    fn only_the_helper_itself_is_asked() {
        let bench = Bench::new("other");
        assert!(talk(&bench.name, |_| false, Ask::Act(Do::Close, 7)).is_err());
        assert!(bench.heard.lock().unwrap().is_empty());
    }

    #[test]
    fn what_makes_no_sense_or_never_comes_does_nothing_and_stops_nobody() {
        let bench = Bench::new("hostile");
        for bytes in [&[1u8][..], &[0xFF; REQUEST], &[0; REQUEST + 1], &[7; 60]] {
            let mut pipe = bench.raw();
            _ = pipe.write_all(bytes);
            // (An answer that isn't yes, or none at all.)
            let mut said = Vec::new();
            _ = pipe.read_to_end(&mut said);
            assert!(said.is_empty() || said != Answer::Done.bytes(), "{bytes:?}");
        }
        // It says nothing and doesn't go.
        let silent = bench.raw();
        let since = Instant::now();
        assert_eq!(talk(&bench.name, |_| true, Ask::Act(Do::Bring, 7)).unwrap(), Answer::Done);
        assert!(since.elapsed() < Duration::from_secs(2));
        drop(silent);
        assert_eq!(bench.heard.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_name_that_somebody_has_is_not_shared() {
        let bench = Bench::new("taken");
        let user = Sid::parse(&crate::programs::sid().unwrap()).unwrap();
        assert!(Pipe::new(&bench.name, &pipe_rights(&user)).is_err());
    }

    /// The desktop, no window at all, and one of an ordinary program (this one): none is touched.
    #[test]
    fn only_an_administrators_app_window_is_acted_on() {
        let session = session_of(std::process::id()).unwrap();
        for h in unsafe { [GetShellWindow(), GetDesktopWindow(), HWND(0x7FFF_FFF0 as _), HWND::default()] } {
            for what in [Do::Minimize, Do::Close, Do::Bring] {
                assert!(!act(what, h, session));
            }
        }
    }
}
