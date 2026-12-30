//! Starting with Windows: a task "at log on" for this user, which starts the bar with the session.
//! Not a value under Run: Explorer starts those late, ten to thirty seconds after the desktop, and
//! Windows' own taskbar would be there meanwhile.
//!
//! Through the Task Scheduler's own interface, never schtasks.exe: a program that runs schtasks with
//! an XML it wrote is what malware does, and antivirus flags it. It talks to a service: not on the
//! thread that draws.
use lumbak_core::names::ID;
use std::path::Path;
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows::Win32::System::TaskScheduler::{ITaskFolder, ITaskService, TASK_CREATE_OR_UPDATE, TASK_LOGON_INTERACTIVE_TOKEN, TaskScheduler};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Result};

/// What the task starts the bar with: as the taskbar.
const ARGUMENTS: &str = "--take";

fn user(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

/// The task's name. They are for the whole PC: one for each user.
pub fn name() -> String {
    format!("{ID} ({})", user("USERNAME"))
}

/// The task is there and starts `exe`, or it is not there: as `on` says.
pub fn set(exe: &Path, on: bool) -> Result<()> {
    put(&name(), on.then_some(exe))
}

/// The task called `name` starts that program, or there is none.
pub(crate) fn put(name: &str, exe: Option<&Path>) -> Result<()> {
    let (name, none) = (BSTR::from(name), VARIANT::default());
    in_tasks(|root| unsafe {
        let Some(exe) = exe else {
            // (Not there: that is what was asked.)
            return root.DeleteTask(&name, 0).or_else(|e| if e.code() == ERROR_FILE_NOT_FOUND.to_hresult() { Ok(()) } else { Err(e) });
        };
        // Naming the user is what lets somebody who is no administrator make a task at log on.
        let xml = xml(&exe.display().to_string(), &format!("{}\\{}", user("USERDOMAIN"), user("USERNAME")));
        root.RegisterTask(&name, &BSTR::from(xml), TASK_CREATE_OR_UPDATE.0, &none, &none, TASK_LOGON_INTERACTIVE_TOKEN, &none).map(|_| ())
    })
}

/// With the folder the tasks are in.
pub(crate) fn in_tasks<T>(act: impl FnOnce(&ITaskFolder) -> Result<T>) -> Result<T> {
    unsafe {
        // (Ours to undo only if this thread had none. With another kind already there, that one does.)
        let ours = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let done = (|| {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let none = VARIANT::default();
            service.Connect(&none, &none, &none, &none)?;
            act(&service.GetFolder(&BSTR::from(r"\"))?)
        })();
        if ours {
            CoUninitialize();
        }
        done
    }
}

/// Priority 4 is normal: a task's own (7) is below it, with slow disk and memory too, for as long as
/// the bar lives. No time limit (a task's own stops it after three days), and the battery is nothing to it.
fn xml(exe: &str, user: &str) -> String {
    let safe = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let (exe, user) = (safe(exe), safe(user));
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Starts lumbak with your session. Its settings, System, Start with Windows.</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>"{exe}"</Command><Arguments>{ARGUMENTS}</Arguments></Exec></Actions>
</Task>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_task_names_the_user_twice_and_the_program_safely() {
        let x = xml(r"C:\a&b\lumbak.exe", r"AzureAD\Somebody");
        assert!(x.contains(r#"<Command>"C:\a&amp;b\lumbak.exe"</Command><Arguments>--take</Arguments>"#));
        assert_eq!(x.matches(r"<UserId>AzureAD\Somebody</UserId>").count(), 2);
    }
}
