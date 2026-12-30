//! A question in a dialog of Windows' own (`TaskDialogIndirect`), for when there is no bar to ask on: installing and
//! removing.
//!
//! That function is only in the sixth version of Windows' controls, which a program gets by asking for it in a manifest.
//! Ours does not ask for it, which would change every start for the sake of this: it is asked for here, for as long as the
//! dialog is up, with the manifest that Windows' own shell32 carries. And looked up by name: were it among the
//! program's imports, the program would not start.
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::ApplicationInstallationAndServicing::{ACTCTXW, ActivateActCtx, CreateActCtxW, DeactivateActCtx, ReleaseActCtx};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOGCONFIG, TASKDIALOGCONFIG_0, TDF_ALLOW_DIALOG_CANCELLATION, TDF_SIZE_TO_CONTENT, TDF_VERIFICATION_FLAG_CHECKED,
};
use windows::core::{BOOL, HRESULT, HSTRING, PCWSTR, Result, s, w};

pub struct Question<'a> {
    pub title: &'a str,
    pub main: &'a str,
    pub text: &'a str,
    /// The button that does it, and whether Enter is that one. None: there is only something to read.
    pub yes: Option<(&'a str, bool)>,
    pub no: &'a str,
    /// A box to tick, and how it begins.
    pub check: Option<(&'a str, bool)>,
}

const YES: i32 = 100;
/// `IDCANCEL`: also what Escape and the cross answer.
const NO: i32 = 2;
/// Of ours (`app/lumbak.rc`): the program's icon.
const ICON: usize = 1;
/// Where shell32 keeps the manifest that asks for the sixth version.
const MANIFEST: usize = 124;

/// `TaskDialogIndirect`.
type Show = unsafe extern "system" fn(*const TASKDIALOGCONFIG, *mut i32, *mut i32, *mut BOOL) -> HRESULT;

/// Whether the answer was yes, and then how the box was left. Blocks until it is answered.
pub fn ask(question: &Question) -> Result<Option<bool>> {
    let wide = |text: &str| HSTRING::from(text);
    let (title, main, text, no) = (wide(question.title), wide(question.main), wide(question.text), wide(question.no));
    let yes = question.yes.map(|(yes, _)| wide(yes));
    let check = question.check.map(|(check, _)| wide(check));
    let mut buttons = Vec::with_capacity(2);
    if let Some(yes) = &yes {
        buttons.push(TASKDIALOG_BUTTON { nButtonID: YES, pszButtonText: PCWSTR(yes.as_ptr()) });
    }
    buttons.push(TASKDIALOG_BUTTON { nButtonID: NO, pszButtonText: PCWSTR(no.as_ptr()) });
    let ticked = question.check.is_some_and(|(_, on)| on);
    let config = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hInstance: unsafe { GetModuleHandleW(None)? }.into(),
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT | if ticked { TDF_VERIFICATION_FLAG_CHECKED } else { Default::default() },
        pszWindowTitle: PCWSTR(title.as_ptr()),
        Anonymous1: TASKDIALOGCONFIG_0 { pszMainIcon: PCWSTR(ICON as _) },
        pszMainInstruction: PCWSTR(main.as_ptr()),
        pszContent: PCWSTR(text.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: if question.yes.is_some_and(|(_, first)| first) { YES } else { NO },
        pszVerificationText: check.as_ref().map_or(PCWSTR::null(), |check| PCWSTR(check.as_ptr())),
        ..Default::default()
    };
    with_new_controls(|show| {
        let (mut pressed, mut box_) = (0, BOOL::default());
        // SAFETY: every text and the buttons live until this returns, and the sizes are theirs.
        unsafe { show(&config, &mut pressed, std::ptr::null_mut(), &mut box_) }.ok()?;
        Ok((pressed == YES).then(|| box_.as_bool()))
    })
}

/// `act` with the dialog's function, from the sixth version of the controls.
fn with_new_controls<T>(act: impl FnOnce(Show) -> Result<T>) -> Result<T> {
    /// What asks for it, until it goes.
    struct Asked(HANDLE, usize);
    impl Drop for Asked {
        fn drop(&mut self) {
            unsafe {
                _ = DeactivateActCtx(0, self.1);
                ReleaseActCtx(self.0);
            }
        }
    }
    unsafe {
        let mut folder = [0; 260];
        let n = GetSystemDirectoryW(Some(&mut folder)) as usize;
        let shell = HSTRING::from(format!(r"{}\shell32.dll", String::from_utf16_lossy(&folder[..n])));
        /// `ACTCTX_FLAG_RESOURCE_NAME_VALID`.
        const BY_NAME: u32 = 8;
        let context = CreateActCtxW(&ACTCTXW {
            cbSize: size_of::<ACTCTXW>() as u32,
            dwFlags: BY_NAME,
            lpSource: PCWSTR(shell.as_ptr()),
            lpResourceName: PCWSTR(MANIFEST as _),
            ..Default::default()
        })?;
        let mut cookie = 0;
        if let Err(e) = ActivateActCtx(Some(context), &mut cookie) {
            ReleaseActCtx(context);
            return Err(e);
        }
        let _asked = Asked(context, cookie);
        // (Its place comes from the manifest, never from the folder the program was opened in. It stays loaded.)
        let controls = LoadLibraryW(w!("comctl32.dll"))?;
        let show = GetProcAddress(controls, s!("TaskDialogIndirect")).ok_or_else(windows::core::Error::from_thread)?;
        act(std::mem::transmute::<unsafe extern "system" fn() -> isize, Show>(show))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only that it is there: it is never shown.
    #[test]
    fn windows_has_the_dialog_for_a_program_that_never_asked_for_it() {
        assert!(with_new_controls(|_| Ok(())).is_ok());
    }
}
