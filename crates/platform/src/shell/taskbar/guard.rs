//! The guard: the same program in another process, which puts Windows' taskbar back if ours falls, and starts ours again.

use super::*;

pub(super) const GUARD: &str = "--guard";

#[derive(Debug, PartialEq)]
pub(super) struct GuardArgs {
    pub(super) pid: u32,
    pub(super) dir: PathBuf,
}

/// The arguments after the exe's name. `Ok(None)`: not a guard's. `Err`: meant to be, and wrong.
pub(super) fn parse_guard(args: &[OsString]) -> Result<Option<GuardArgs>, &'static str> {
    if args.first().is_none_or(|a| a != GUARD) {
        return Ok(None);
    }
    let [_, pid, dir] = args else { return Err("expected a process id and a folder") };
    let pid = pid.to_str().and_then(|p| p.parse().ok()).filter(|&p| p != 0).ok_or("not a process id")?;
    let dir = PathBuf::from(dir);
    if !dir.is_absolute() {
        return Err("the folder must be absolute");
    }
    Ok(Some(GuardArgs { pid, dir }))
}

/// The first line of `main`, before anything else: if this process was started to be the guard, do
/// its job and give the exit code to leave with. None: this is lumbak.
pub fn guard_main() -> Option<i32> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let done = match parse_guard(&args) {
        Ok(None) => return None,
        Ok(Some(g)) => guard(g.pid, &g.dir),
        Err(_) => false,
    };
    Some(if done { 0 } else { 1 })
}

/// Before `hide`: a guard for this process. It is our child, so that Task Manager shows the two as one program: ended there, both
/// go, and Windows' taskbar is left hiding itself: it comes at the edge or with the Windows key. If only we end, it is still there to put it back.
pub fn spawn_guard(state_dir: &Path) -> io::Result<()> {
    start(GUARD, std::process::id(), &std::path::absolute(state_dir)?).map(drop)
}

/// Another process of this exe, in that role (`crate::update` has one too).
pub(crate) fn start(role: &str, pid: u32, dir: &Path) -> io::Result<Child> {
    apart(Command::new(std::env::current_exe()?).arg(role).arg(pid.to_string()).arg(dir))
}

/// It outlives us, and has none of our output.
pub(super) fn apart(command: &mut Command) -> io::Result<Child> {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut run = |flags: u32| command.creation_flags(flags).spawn();
    // Out of the job we may be in as well (a terminal's, an installer's), which would take the guard
    // down with us. Not every job allows it.
    run(DETACHED_PROCESS.0 | CREATE_BREAKAWAY_FROM_JOB.0).or_else(|_| run(DETACHED_PROCESS.0))
}

/// Wait for process `pid` to end, for whatever reason, and put back what it left. With Explorer down
/// at that moment, keep trying for ten minutes; after that the file stays for the next start. The same for
/// the banners it turned off. A taskbar that fell is started again (`again`). True: nothing left to put back.
pub fn guard(pid: u32, state_dir: &Path) -> bool {
    // Can't be opened: it has already ended. Held to the end, so no other process gets its id.
    let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid).map(|h| Owned::new(h)) };
    let (began, mut code) = (Instant::now(), 0);
    if let Ok(p) = &process {
        unsafe {
            WaitForSingleObject(**p, INFINITE);
            _ = GetExitCodeProcess(**p, &mut code);
        }
    }
    let lived = began.elapsed();
    let until = Instant::now() + Duration::from_secs(600);
    loop {
        // (The banners don't wait for Explorer to be there.)
        let banners = crate::banners::left_by(state_dir, pid);
        if put_back(state_dir, Some(pid)) && banners {
            // (One with a folder of its own is a trial.)
            if state_dir == lumbak_core::store::default_dir() {
                again(code, lived);
            }
            return true;
        }
        if Instant::now() > until {
            return false;
        }
        // ponytail: a look a second, ten minutes at most, only with Explorer down. The event would be
        // `TaskbarCreated`, which needs a window and a message loop here.
        thread::sleep(Duration::from_secs(1));
    }
}

/// The exit code of a lumbak that couldn't go on.
pub const FELL: u32 = 70;

/// How many times in a row it has fallen: each guard has it from the lumbak it guards.
pub(super) const FALLS: &str = "LUMBAK_FALLS";
pub(super) const MOST_FALLS: u32 = 20;

/// How many times in a row the one before this fell, for this one to be here. 0: it wasn't started for that.
pub fn falls() -> u32 {
    std::env::var(FALLS).ok().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// How long before starting it again after so many falls: what brought it down may not be over. A user with no taskbar is worse off
/// than one whose taskbar comes late: it goes on trying for two hours.
pub(super) fn rest(falls: u32) -> Duration {
    Duration::from_secs(match falls {
        ..=4 => falls.into(),
        5..=10 => 60,
        _ => 600,
    })
}

/// Whether an exit code is a fall: ours, a panic's, or what Windows ends a crashed program with. Quitting is 0, and
/// who ends a program from outside (Task Manager, a script) leaves 1 or -1: those meant it.
pub(super) fn fell(code: u32) -> bool {
    const CTRL_C: u32 = 0xC000_013A;
    matches!(code, FELL | 101 | 0xC000_0000..=0xCFFF_FFFF | 0xE06D_7363) && code != CTRL_C
}

/// The falls in a row with this one, or None: it isn't started again. One that lasted a minute starts the count.
pub(super) fn count(code: u32, before: u32, lived: Duration) -> Option<u32> {
    let falls = if lived < Duration::from_secs(60) { before + 1 } else { 1 };
    (fell(code) && falls <= MOST_FALLS).then_some(falls)
}

/// The taskbar ended with that code: if it fell, another. It is looked after until its own guard surely does.
pub(super) fn again(mut code: u32, mut lived: Duration) {
    let mut falls = falls();
    while let Some(n) = count(code, falls, lived) {
        falls = n;
        thread::sleep(rest(n));
        let Ok(exe) = std::env::current_exe() else { return };
        let Ok(mut child) = apart(Command::new(exe).arg("--take").env(FALLS, n.to_string())) else { return };
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(10) && matches!(child.try_wait(), Ok(None)) {
            thread::sleep(Duration::from_millis(500));
        }
        let Ok(Some(ended)) = child.try_wait() else { return };
        (code, lived) = (ended.code().unwrap_or(0) as u32, began.elapsed());
    }
}

// ---------------------------------------------------------------------------------------------
// The reserved strip
// ---------------------------------------------------------------------------------------------
