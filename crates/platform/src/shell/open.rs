//! Opening an app, a file or a page as a double click on it does, by Explorer's own hand: what a program opens itself is its child for
//! Windows, so Task Manager had a game under lumbak and counted its memory as lumbak's.
use windows::Win32::System::Com::{CLSCTX_ALL, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoAllowSetForegroundWindow, CoCreateInstance, CoInitializeEx, IDispatch, IServiceProvider};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    AO_NONE, ApplicationActivationManager, IApplicationActivationManager, IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellWindows, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, SID_STopLevelBrowser, SVGIO_BACKGROUND, SWC_DESKTOP, SWFO_NEEDDISPATCH, ShellExecuteExW,
    ShellWindows,
};
use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, GetPropW, GetShellWindow, GetWindowThreadProcessId, SW_SHOWNORMAL};
use windows::core::{BSTR, HSTRING, Interface, PCWSTR, Result, w};

/// Open `what`, started in `folder` (empty: where it says itself), off the calling thread: the shell may read a slow disk or wait for the
/// app. What can't be opened, Windows says.
pub(crate) fn open(what: &str, folder: &str) {
    let (what, folder) = (what.to_string(), folder.to_string());
    lumbak_core::aside::spawn(move || {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if what.starts_with("ms-settings:") && by_shell(&what).is_some() {
            return;
        }
        // (With no Explorer, or with one that doesn't answer, it is ours to open.)
        if by_explorer(&what, &folder).is_err() {
            by_us(&what, &folder);
        }
    });
}

/// A shell in Explorer's place that says it opens Windows' own settings: without Explorer they start with no window, and who asked for
/// them waits for ever. It says so with this property on the shell's window, and is asked with `<its program> /app <link>`.
pub(crate) fn shell_opens() -> Option<String> {
    let shell = unsafe { GetShellWindow() };
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(shell, Some(&mut id)) };
    crate::wins::process_exe(id).filter(|_| !unsafe { GetPropW(shell, w!("shell-opens-links")) }.is_invalid())
}

fn by_shell(link: &str) -> Option<()> {
    std::process::Command::new(shell_opens()?).args(["/app", link]).spawn().ok().map(drop)
}

/// The documented way to Explorer: the desktop is one of its windows, and what automates a window of its opens things.
fn by_explorer(what: &str, folder: &str) -> Result<()> {
    unsafe {
        let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        let (desktop, none, mut hwnd) = (VARIANT::from(0), VARIANT::default(), 0);
        let found = windows.FindWindowSW(&desktop, &none, SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)?;
        let browser: IShellBrowser = found.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let view: IDispatch = browser.QueryActiveShellView()?.GetItemObject(SVGIO_BACKGROUND)?;
        let shell: IShellDispatch2 = view.cast::<IShellFolderViewDual>()?.Application()?.cast()?;
        // (The click was ours, and with it the right to come to the front: it is handed on.)
        let mut explorer = 0;
        GetWindowThreadProcessId(GetShellWindow(), Some(&mut explorer));
        _ = AllowSetForegroundWindow(explorer);
        shell.ShellExecute(&BSTR::from(what), &none, &VARIANT::from(BSTR::from(folder)), &none, &VARIANT::from(SW_SHOWNORMAL.0))
    }
}

/// A Store app, by its id.
fn start_app(id: &str) -> Result<u32> {
    unsafe {
        let manager: IApplicationActivationManager = CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_ALL)?;
        _ = CoAllowSetForegroundWindow(&manager, None);
        manager.ActivateApplication(&HSTRING::from(id), None, AO_NONE)
    }
}

fn by_us(what: &str, folder: &str) {
    // (Without Explorer the Apps folder opens no Store app, and Windows shows an error instead.)
    if let Some(app) = what.strip_prefix(r"shell:AppsFolder\").filter(|app| app.contains('!'))
        && start_app(app).is_ok()
    {
        return;
    }
    let (file, folder) = (HSTRING::from(what), HSTRING::from(folder));
    let mut asked = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC,
        lpFile: PCWSTR(file.as_ptr()),
        lpDirectory: PCWSTR(folder.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    _ = unsafe { ShellExecuteExW(&mut asked) };
}
