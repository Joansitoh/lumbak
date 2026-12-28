//! Windows' own dialog for a file or a folder.
use crate::keys;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PICKFOLDERS, FileOpenDialog, FileSaveDialog, IFileDialog, SIGDN_FILESYSPATH};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, KillTimer, SetTimer};
use windows::core::{HSTRING, PCWSTR};

/// The file the user picks, of those `kinds` says (their name, and `*.png;*.ico`); with no kinds, a folder. None:
/// they thought better of it. Over `owner`, which waits for it; 0 is no window: then it comes to the front by itself.
///
/// Blocks for as long as the user takes: a thread of its own, and nothing else on it.
// ponytail: in our own process, where the dialog leaves some of the shell loaded. A process of its own to ask in, if
// the budget ever shows it.
pub fn pick(owner: isize, title: &str, kinds: Option<(&str, &str)>) -> Option<String> {
    run(owner, title, kinds, None)
}

/// Where the user wants a file of that kind (its name, and `*.toml`) saved, called `name` if they don't say otherwise. Windows has asked
/// already whether one that is there is to be written over. Blocks, as [`pick`].
pub fn save(owner: isize, title: &str, kind: (&str, &str), name: &str) -> Option<String> {
    run(owner, title, Some(kind), Some(name))
}

fn run(owner: isize, title: &str, kinds: Option<(&str, &str)>, save: Option<&str>) -> Option<String> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().ok()?;
        let picked = ask(owner, title, kinds, save);
        CoUninitialize();
        picked
    }
}

unsafe fn ask(owner: isize, title: &str, kinds: Option<(&str, &str)>, save: Option<&str>) -> Option<String> {
    unsafe {
        let dialog: IFileDialog = CoCreateInstance(if save.is_some() { &FileSaveDialog } else { &FileOpenDialog }, None, CLSCTX_INPROC_SERVER).ok()?;
        dialog.SetTitle(&HSTRING::from(title)).ok()?;
        let more = match (kinds, save) {
            (_, Some(_)) => Default::default(),
            (Some(_), None) => FOS_FILEMUSTEXIST,
            (None, None) => FOS_PICKFOLDERS,
        };
        dialog.SetOptions(dialog.GetOptions().ok()? | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | more).ok()?;
        if let Some(name) = save {
            dialog.SetFileName(&HSTRING::from(name)).ok()?;
            dialog.SetDefaultExtension(&HSTRING::from(name.rsplit('.').next().unwrap_or_default())).ok()?;
        }
        if let Some((name, which)) = kinds {
            let (name, which) = (HSTRING::from(name), HSTRING::from(which));
            dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: PCWSTR(name.as_ptr()), pszSpec: PCWSTR(which.as_ptr()) }]).ok()?;
        }
        let timer = if owner == 0 { SetTimer(None, 0, 150, Some(come)) } else { 0 };
        let shown = dialog.Show(Some(HWND(owner as _)));
        if timer != 0 {
            _ = KillTimer(None, timer);
        }
        shown.ok()?; // (an error when it is cancelled)
        let path = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as _));
        text
    }
}

/// The bar never is the window in front, so Windows may leave behind what it opens. The dialog's own loop
/// calls this until the dialog is there.
unsafe extern "system" fn come(_: HWND, _: u32, timer: usize, _: u32) {
    unsafe {
        let dialog = GetActiveWindow();
        if dialog.is_invalid() {
            return;
        }
        _ = KillTimer(None, timer);
        if GetForegroundWindow() != dialog {
            keys::insist(dialog);
        }
    }
}
