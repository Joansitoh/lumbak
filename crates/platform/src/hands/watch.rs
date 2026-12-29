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

/// Hears the person's mouse and keyboard while Lumbi uses them: at the first real thing the ticket is revoked, there and then.
/// Esc is told of with no ticket too.
/// What a program sends, ours too, comes from no device. (Nothing of what is pressed is kept or told but that.)
pub struct Watch { thread: u32, held: Arc<Mutex<Held>>, felt: Receiver<Felt> }

#[derive(Default)]
struct Held {
    ticket: Option<Ticket>,
    /// The hand that has just clicked is still on the mouse: until then its moving isn't anything.
    calm: Option<Instant>,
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
                let (mut m, mut hand) = (MSG::default(), Hand::default());
                while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                    if m.message == WM_INPUT && let Some(raw) = read(HRAWINPUT(m.lParam.0 as _)) {
                        let mut held = own.lock().unwrap_or_else(PoisonError::into_inner);
                        held.touched |= matches!(raw, Raw::Key { down: true, .. } | Raw::Mouse { buttons: true, .. });
                        let calm = held.calm.is_some_and(|until| Instant::now() < until);
                        if let Some(what) = hand.feels(&raw, calm).filter(|what| *what == Felt::Escape || held.ticket.is_some()) {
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

    /// The person has just clicked on Lumbi.
    pub fn calm(&self) { self.held.lock().unwrap_or_else(PoisonError::into_inner).calm = Some(Instant::now() + Duration::from_secs(1)); }

    /// The person has pressed a key or a button of theirs since this was last asked, wherever it was.
    pub fn touched(&self) -> bool { std::mem::take(&mut self.held.lock().unwrap_or_else(PoisonError::into_inner).touched) }

    pub fn felt(&self) -> Option<Felt> { self.felt.try_recv().ok() }
}

/// What came of a device, in a few figures.
#[derive(Clone, Copy)]
enum Raw { Key { code: u16, down: bool }, Mouse { x: i32, y: i32, whole: bool, buttons: bool } }

fn read(from: HRAWINPUT) -> Option<Raw> {
    unsafe {
        let (mut raw, mut size) = (RAWINPUT::default(), size_of::<RAWINPUT>() as u32);
        if GetRawInputData(from, RID_INPUT, Some((&raw mut raw).cast()), &mut size, size_of::<RAWINPUTHEADER>() as u32) == u32::MAX { return None }
        if raw.header.hDevice == HANDLE::default() { return None }
        Some(if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
            let k = raw.data.keyboard;
            Raw::Key { code: k.VKey, down: u32::from(k.Flags) & RI_KEY_BREAK == 0 }
        } else if raw.header.dwType == RIM_TYPEMOUSE.0 {
            let m = raw.data.mouse;
            Raw::Mouse { x: m.lLastX, y: m.lLastY, whole: m.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0 != 0, buttons: m.Anonymous.Anonymous.usButtonFlags != 0 }
        } else { return None })
    }
}

/// How far the mouse has gone in the last while: a desk that shakes isn't a hand.
#[derive(Default)]
struct Hand { far: i32, since: Option<Instant>, was: Option<(i32, i32)> }

const FAR: i32 = 12;

impl Hand {
    fn feels(&mut self, raw: &Raw, calm: bool) -> Option<Felt> {
        match *raw {
            Raw::Key { code, down } => down.then_some(if code == VK_ESCAPE.0 { Felt::Escape } else { Felt::Hands }),
            Raw::Mouse { buttons: true, .. } => Some(Felt::Hands),
            Raw::Mouse { x, y, whole, .. } => {
                let (x, y) = if whole { let was = self.was.replace((x, y)).unwrap_or((x, y)); (x - was.0, y - was.1) } else { (x, y) };
                if calm || self.since.is_none_or(|s| s.elapsed() > Duration::from_millis(500)) { (self.far, self.since) = (0, Some(Instant::now())); }
                if calm { return None }
                self.far = self.far.saturating_add(x.saturating_abs()).saturating_add(y.saturating_abs());
                (self.far > FAR).then_some(Felt::Hands)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made-up devices: a key, a button or a hand that goes somewhere; and not a desk that shakes, nor the hand that said yes.
    #[test]
    fn the_persons_hands_are_felt() {
        let (mut hand, go) = (Hand::default(), |x, y| Raw::Mouse { x, y, whole: false, buttons: false });
        assert_eq!(hand.feels(&go(2, 1), false), None);
        assert_eq!(hand.feels(&go(200, 1), true), None, "it has just clicked");
        assert_eq!(hand.feels(&go(9, 9), false), Some(Felt::Hands));
        assert_eq!(hand.feels(&Raw::Mouse { x: 0, y: 0, whole: false, buttons: true }, true), Some(Felt::Hands));
        assert_eq!(hand.feels(&Raw::Key { code: VK_ESCAPE.0, down: true }, true), Some(Felt::Escape));
        assert_eq!(hand.feels(&Raw::Key { code: 65, down: false }, false), None);
        let mut hand = Hand::default();
        assert_eq!(hand.feels(&Raw::Mouse { x: 30000, y: 30000, whole: true, buttons: false }, false), None);
        assert_eq!(hand.feels(&Raw::Mouse { x: 30100, y: 30000, whole: true, buttons: false }, false), Some(Felt::Hands));
    }
}
