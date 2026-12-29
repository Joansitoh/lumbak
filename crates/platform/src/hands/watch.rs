//! The person's own hands on the mouse and the keyboard.
use super::*;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError};
use windows::Win32::Foundation::{HANDLE, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::*;
use windows::core::w;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Felt { Escape, Hands }

/// Hears the person's mouse and keyboard while Lumbi uses them: at the first click or key outside our own windows the ticket is
/// revoked, there and then. (The mouse alone moves by a knock on the desk, or on its way to our panel.) Esc is told of wherever it is
/// pressed, and with no ticket too.
/// What a program sends, ours too, comes from no device. (Nothing of what is pressed is kept or told but that.)
pub struct Watch { thread: u32, held: Arc<Mutex<Held>>, felt: Receiver<Felt> }

#[derive(Default)]
struct Held {
    ticket: Option<Ticket>,
    /// Something was pressed since it was last asked ([`Watch::touched`]).
    touched: bool,
}

impl Drop for Watch {
    fn drop(&mut self) { unsafe { _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) }; }
}

impl Watch {
    /// None: they can't be heard, and so nothing is to be done with them.
    pub fn new(tell: fn()) -> Option<Self> {
        let held = Arc::new(Mutex::new(Held::default()));
        let ((ready, is), (send, felt), own) = (channel(), channel(), held.clone());
        std::thread::Builder::new().spawn(move || unsafe {
            let Ok(window) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None) else { return };
            let device = |usage, flags, to| RAWINPUTDEVICE { usUsagePage: 1, usUsage: usage, dwFlags: flags, hwndTarget: to };
            let size = size_of::<RAWINPUTDEVICE>() as u32;
            if RegisterRawInputDevices(&[2, 6].map(|usage| device(usage, RIDEV_INPUTSINK, window)), size).is_ok() && ready.send(GetCurrentThreadId()).is_ok() {
                let mut m = MSG::default();
                while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                    if m.message == WM_INPUT && let Some(raw) = read(HRAWINPUT(m.lParam.0 as _)) {
                        let what = feels(raw).filter(|what| *what == Felt::Escape || !ours(raw));
                        let mut held = own.lock().unwrap_or_else(PoisonError::into_inner);
                        held.touched |= what.is_some();
                        if let Some(what) = what.filter(|what| *what == Felt::Escape || held.ticket.is_some()) {
                            // (Told before it is revoked, so that it is known for what it is.)
                            _ = send.send(what);
                            tell();
                            if let Some(ticket) = held.ticket.take() { ticket.revoke(); }
                        }
                    }
                    DispatchMessageW(&m);
                }
                _ = RegisterRawInputDevices(&[2, 6].map(|usage| device(usage, RIDEV_REMOVE, HWND::default())), size);
            }
            _ = DestroyWindow(window);
        }).ok()?;
        let thread = is.recv_timeout(Duration::from_secs(1)).ok()?;
        Some(Self { thread, held, felt })
    }

    /// That one is revoked at the first touch; none, and nothing is.
    pub fn hold(&self, ticket: Option<Ticket>) { self.held.lock().unwrap_or_else(PoisonError::into_inner).ticket = ticket; }

    /// The person has pressed a key or a button of theirs since this was last asked, in a window that isn't ours.
    pub fn touched(&self) -> bool { std::mem::take(&mut self.held.lock().unwrap_or_else(PoisonError::into_inner).touched) }

    pub fn felt(&self) -> Option<Felt> { self.felt.try_recv().ok() }
}

/// What came of a device, in a few figures.
#[derive(Clone, Copy)]
enum Raw { Key { code: u16, down: bool }, Mouse { buttons: bool } }

fn read(from: HRAWINPUT) -> Option<Raw> {
    unsafe {
        let (mut raw, mut size) = (RAWINPUT::default(), size_of::<RAWINPUT>() as u32);
        if GetRawInputData(from, RID_INPUT, Some((&raw mut raw).cast()), &mut size, size_of::<RAWINPUTHEADER>() as u32) == u32::MAX { return None }
        if raw.header.hDevice == HANDLE::default() { return None }
        Some(if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
            let k = raw.data.keyboard;
            Raw::Key { code: k.VKey, down: u32::from(k.Flags) & RI_KEY_BREAK == 0 }
        } else if raw.header.dwType == RIM_TYPEMOUSE.0 {
            Raw::Mouse { buttons: raw.data.mouse.Anonymous.Anonymous.usButtonFlags != 0 }
        } else { return None })
    }
}

/// It goes to a window of ours: something said to Lumbi, or its keys.
fn ours(raw: Raw) -> bool {
    let to = unsafe { if matches!(raw, Raw::Key { .. }) { GetForegroundWindow() } else { WindowFromPoint(pointer::here()) } };
    wins::pid_of(to) == std::process::id()
}

fn feels(raw: Raw) -> Option<Felt> {
    match raw {
        Raw::Key { code, down: true } => Some(if code == VK_ESCAPE.0 { Felt::Escape } else { Felt::Hands }),
        Raw::Mouse { buttons: true } => Some(Felt::Hands),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key or a button, and not the mouse that only moves nor what comes up.
    #[test]
    fn the_persons_hands_are_felt() {
        assert_eq!(feels(Raw::Mouse { buttons: false }), None);
        assert_eq!(feels(Raw::Mouse { buttons: true }), Some(Felt::Hands));
        assert_eq!(feels(Raw::Key { code: VK_ESCAPE.0, down: true }), Some(Felt::Escape));
        assert_eq!(feels(Raw::Key { code: 65, down: true }), Some(Felt::Hands));
        assert_eq!(feels(Raw::Key { code: 65, down: false }), None);
    }
}
