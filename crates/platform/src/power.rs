//! Lock, sleep, restart, shut down, sign out. From v1's `shell/apps.rs`.
//!
//! - Restart, shut down and sign out start Windows' own `shutdown.exe`, which takes the privilege it needs for itself.
//!   Directly and with no console, never through `cmd.exe`: v1 had false alarms from Defender.
//! - Sleep needs `SeShutdownPrivilege` in this process, taken for that call only and given back after it.
//! - Lock needs none.
//!
//! None is forced: a program with unsaved work can still object, as from Start.

use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
    TOKEN_QUERY,
};
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::{CREATE_NO_WINDOW, GetCurrentProcess, OpenProcessToken};
use windows::core::{PCWSTR, Result};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Lock,
    Sleep,
    Restart,
    ShutDown,
    SignOut,
}

/// Do it, now and without asking. False: Windows refused, or `shutdown.exe` didn't start. True is only "accepted": all but
/// sleep happen after this returns, and what `shutdown.exe` answers isn't waited for.
///
/// Call it from a worker thread: sleep may not return until the PC wakes, and the last three start a program.
pub fn run(action: Action) -> bool {
    match action {
        Action::Lock => unsafe { LockWorkStation() }.is_ok(),
        // ponytail: with hibernation on this may hibernate instead (v1's note), and on a PC with Modern Standby (no S3) it
        // is reported to fail. If that bites, look at the PC's sleep states first (`GetPwrCapabilities`).
        Action::Sleep => with_shutdown_privilege(|| unsafe { SetSuspendState(false, false, false) }).unwrap_or(false),
        Action::Restart => shutdown(&RESTART),
        Action::ShutDown => shutdown(&SHUT_DOWN),
        Action::SignOut => shutdown(&SIGN_OUT),
    }
}

/// `/t 0`: a longer wait would imply `/f`, which closes programs without asking them.
const RESTART: [&str; 3] = ["/r", "/t", "0"];
const SHUT_DOWN: [&str; 3] = ["/s", "/t", "0"];
const SIGN_OUT: [&str; 1] = ["/l"];

fn shutdown(args: &[&str]) -> bool {
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    Command::new(format!(r"{windows}\System32\shutdown.exe")).args(args).creation_flags(CREATE_NO_WINDOW.0).spawn().is_ok()
}

/// `call` with the privilege on, then as it was before. A user who doesn't have it at all is no error here: Windows
/// refuses `call`.
fn with_shutdown_privilege<T>(call: impl FnOnce() -> T) -> Result<T> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token)?;
        let took = || -> Result<TOKEN_PRIVILEGES> {
            let mut on = TOKEN_PRIVILEGES { PrivilegeCount: 1, ..Default::default() };
            on.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
            LookupPrivilegeValueW(PCWSTR::null(), SE_SHUTDOWN_NAME, &mut on.Privileges[0].Luid)?;
            // Only what this changes is written here: nothing, if it was on already.
            let (mut before, mut size) = (TOKEN_PRIVILEGES::default(), 0);
            AdjustTokenPrivileges(token, false, Some(&on), size_of_val(&before) as u32, Some(&mut before), Some(&mut size))?;
            Ok(before)
        };
        let result = took().map(|before| {
            let result = call();
            _ = AdjustTokenPrivileges(token, false, Some(&before), 0, None, None);
            result
        });
        _ = CloseHandle(token);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only what would be asked is looked at: nothing here may call `run`.
    #[test]
    fn never_forced() {
        for args in [&RESTART[..], &SHUT_DOWN, &SIGN_OUT] {
            assert!(!args.contains(&"/f"));
            // A wait over 0 forces too.
            assert!(args.iter().position(|a| *a == "/t").is_none_or(|i| args[i + 1] == "0"));
        }
    }
}
