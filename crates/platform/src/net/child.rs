//! The official programs of others that lumbak runs for the accounts it made: where they are, and how one ends, with all it started.
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::*;
use windows::core::{BOOL, Owned, PCWSTR};

/// What there is to end, from any thread.
pub(crate) struct Halt { over: AtomicBool, pub(crate) job: Owned<HANDLE> }
unsafe impl Send for Halt {}
unsafe impl Sync for Halt {}

impl Halt {
    /// Whatever is in the job ends with its last handle: also if we are gone.
    pub(crate) fn new() -> windows::core::Result<Self> {
        unsafe {
            let job = Owned::new(CreateJobObjectW(None, PCWSTR::null())?);
            let mut how = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            how.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(*job, JobObjectExtendedLimitInformation, (&raw const how).cast(), size_of_val(&how) as u32)?;
            Ok(Self { over: AtomicBool::new(false), job })
        }
    }

    pub(crate) fn live(&self) -> bool { !self.over.load(Ordering::Acquire) }

    /// Nothing more is started in it.
    pub(crate) fn close(&self) { self.over.store(true, Ordering::Release); }

    pub(crate) fn stop(&self) {
        self.close();
        unsafe { _ = TerminateJobObject(*self.job, 1) };
    }

    pub(crate) fn has(&self, process: HANDLE) -> bool {
        let mut is = BOOL(0);
        unsafe { IsProcessInJob(process, Some(*self.job), &mut is) }.is_ok() && is.as_bool()
    }
}

/// That program, where the person's `PATH` has it. (Not where we are run from: only there.)
pub fn find(exe: &str) -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    // (Where some put themselves, and a `PATH` read before they were installed doesn't say.)
    let more = home.iter().flat_map(|h| [h.join(r".local\bin"), h.join(r"AppData\Roaming\npm"), h.join(r"AppData\Local\agy\bin")]);
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).chain(more).filter(|d| d.is_absolute()).flat_map(|d| [d.join(format!("{exe}.exe")), d.join(format!("{exe}.cmd"))]).find(|p| p.is_file())
}

pub(crate) fn start(command: &mut Command, halt: &Halt) -> Option<Child> {
    let child = command.spawn().ok()?;
    // ponytail: in the job right after it starts, not from birth; by STARTUPINFOEX if one ever gets to start another before.
    let kept = unsafe { AssignProcessToJobObject(*halt.job, HANDLE(child.as_raw_handle())) }.is_ok();
    if !kept || !halt.live() {
        let mut child = child;
        _ = child.kill();
        return None
    }
    Some(child)
}
