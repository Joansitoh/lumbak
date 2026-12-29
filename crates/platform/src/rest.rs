//! Windows' own Start and search go on behind ours, and nothing turns them off: ended, Windows starts them again within seconds. They
//! can rest: what they hold and don't use goes back to Windows, and is there again if somebody opens them.
use crate::{flyouts, wins};
use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA};
use windows::core::Owned;

/// Off the loop: it goes through all the processes. Not while one of them is open.
pub fn windows_start() {
    if flyouts::in_front().is_some() { return }
    let all = wins::processes();
    for id in family(all.iter().map(|p| (p.id, p.parent, p.name.as_str())), |id| wins::process_exe(id).unwrap_or_default()) {
        // (One that can't be asked stays as it is.)
        let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA, false, id).map(|h| Owned::new(h)) }) else { continue };
        _ = unsafe { K32EmptyWorkingSet(*process) };
    }
}

/// Start and search, where Windows has its own apps, and the browser they hold. (No other: a number may be of another by now.)
fn family<'a>(all: impl Iterator<Item = (u32, u32, &'a str)>, exe: impl Fn(u32) -> String) -> Vec<u32> {
    let all: Vec<_> = all.collect();
    let is = |name: &str, of: &[&str]| of.iter().any(|of| name.eq_ignore_ascii_case(of));
    let mut found: Vec<u32> = all.iter().filter(|p| is(p.2, &["StartMenuExperienceHost.exe", "SearchHost.exe"]) && exe(p.0).to_lowercase().contains(r"\windows\systemapps\")).map(|p| p.0).collect();
    let mut n = 0;
    while let Some(&parent) = found.get(n) {
        let more: Vec<u32> = all.iter().filter(|p| p.1 == parent && is(p.2, &["msedgewebview2.exe"]) && !found.contains(&p.0)).map(|p| p.0).collect();
        found.extend(more);
        n += 1;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_windows_own_and_what_they_started() {
        let all = [(1, 0, "svchost.exe"), (2, 1, "SearchHost.exe"), (3, 2, "msedgewebview2.exe"), (4, 3, "msedgewebview2.exe"), (5, 1, "msedgewebview2.exe"), (6, 1, "StartMenuExperienceHost.exe"), (7, 1, "SearchHost.exe"), (8, 2, "game.exe")];
        let exe = |id| if id == 7 { r"C:\Users\a\SearchHost.exe".to_string() } else { r"C:\Windows\SystemApps\a\b.exe".into() };
        assert_eq!(family(all.into_iter(), exe), [2, 6, 3, 4]);
    }
}
