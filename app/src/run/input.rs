//! The bars' windows: what Windows tells them is written down as an [`Event`], for the loop to read in its turn.
use crate::*;

/// What a window procedure writes down, and the input window it happened in. The loop reads it:
/// nothing re-enters the program halfway through a change.
pub enum Event {
    /// The pointer is at this point of the window.
    Move(HWND, f32, f32),
    Out(HWND),
    /// The left button went down there.
    Press(HWND, f32, f32),
    Click(HWND, f32, f32),
    /// The same of the middle one.
    Middle(HWND, f32, f32),
    /// The wheel turned with the pointer there: notches, up is more.
    Wheel(HWND, f32, f32, f32),
    /// The other wheel, the one that goes sideways (or two fingers on a touchpad): more is to the right.
    Sideways(HWND, f32, f32, f32),
    /// A right click there.
    Menu(HWND, f32, f32),
    /// The same from the keys: the menu key, or Shift+F10.
    Asked(HWND),
    /// A key went down while the window had the keyboard (it only has it with a panel open).
    Key(HWND, usize),
    /// What it types, as `WM_CHAR` has it.
    Char(HWND, u16),
    /// Another window took the keyboard from this one.
    Away(HWND),
    /// The pointer, which was this window's wherever it went, no longer is.
    Lost(HWND),
    /// A monitor came, went, or changed its size or scale. Every window hears it, often more than once.
    Display(HWND),
    /// The user chose other colours in Windows.
    Colours(HWND),
    /// Explorer moved something around the strips we reserved.
    Areas(HWND),
    /// Explorer made its taskbar again (it restarted, or the scale changed).
    Explorer(HWND),
}

impl Event {
    /// The window it is of.
    pub fn window(&self) -> HWND {
        use Event::*;
        let (Move(h, ..) | Out(h) | Press(h, ..) | Click(h, ..) | Middle(h, ..) | Wheel(h, ..) | Sideways(h, ..) | Menu(h, ..) | Asked(h) | Key(h, _) | Char(h, _) | Away(h) | Lost(h) | Display(h) | Colours(h) | Areas(h) | Explorer(h)) = self;
        *h
    }
}

thread_local! {
    pub static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
}

/// (In the `windows` crate it sits with the common controls, a feature for one number.)
pub const WM_MOUSELEAVE: u32 = 0x02A3;
/// The key the mouse's back button is told as: a keyboard's own.
pub const BACK: usize = 0xA6;
/// `ENDSESSION_CLOSEAPP`: it is not the session that ends.
const CLOSEAPP: isize = 1;
/// What Explorer tells an app bar's window (`taskbar::APPBAR_MSG`'s wParam).
const ABN_POSCHANGED: usize = 1;
const ABN_FULLSCREENAPP: usize = 2;

pub unsafe extern "system" fn input(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || ((l.0 & 0xFFFF) as i16 as f32, (l.0 >> 16 & 0xFFFF) as i16 as f32);
    let note = |e| EVENTS.with_borrow_mut(|q| q.push(e));
    match msg {
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            _ = unsafe { TrackMouseEvent(&mut t) };
            note(Event::Move(h, at().0, at().1));
        }
        WM_MOUSELEAVE => note(Event::Out(h)),
        WM_LBUTTONDOWN => note(Event::Press(h, at().0, at().1)),
        WM_LBUTTONUP => note(Event::Click(h, at().0, at().1)),
        WM_MBUTTONUP => note(Event::Middle(h, at().0, at().1)),
        WM_RBUTTONUP => note(Event::Menu(h, at().0, at().1)),
        // (With a place it would be a right click's, which is told already.)
        WM_CONTEXTMENU if l.0 as i32 == -1 => note(Event::Asked(h)),
        // (This one says where on the desktop, not in the window. The loop knows the difference.)
        WM_MOUSEWHEEL => note(Event::Wheel(h, at().0, at().1, (w.0 >> 16) as i16 as f32 / 120.0)),
        WM_MOUSEHWHEEL => note(Event::Sideways(h, at().0, at().1, (w.0 >> 16) as i16 as f32 / 120.0)),
        // (While the keys of a tile are chosen, all of them: Alt and F10 are of no menu.)
        WM_KEYDOWN | WM_SYSKEYDOWN if shortcuts::choosing() => note(Event::Key(h, w.0)),
        WM_KEYUP | WM_SYSKEYUP if shortcuts::choosing() => note(Event::Key(h, w.0 | bar::keys::UP)),
        WM_CHAR | WM_SYSCHAR if shortcuts::choosing() => {}
        WM_KEYDOWN => note(Event::Key(h, w.0)),
        WM_XBUTTONUP if w.0 >> 16 == XBUTTON1.into() => note(Event::Key(h, BACK)),
        WM_CHAR => note(Event::Char(h, w.0 as u16)),
        // Alt+F4 with a panel open puts it away. (Windows would make of it the `WM_CLOSE` that ends us.)
        WM_SYSKEYDOWN if w.0 == 0x73 => note(Event::Away(h)),
        WM_ACTIVATE if w.0 & 0xFFFF == 0 => note(Event::Away(h)),
        WM_CAPTURECHANGED => note(Event::Lost(h)),
        // (At a side of the Start menu that can be dragged.)
        WM_SETCURSOR if bar::start_widens() || bar::note_beam() => return LRESULT(1),
        // (Only who installs or removes us. Programs that "free memory" ask all they find to close, and the taskbar isn't theirs.)
        WM_CLOSE if w.0 == lumbak_platform::install::END_US => unsafe { PostQuitMessage(0) },
        WM_CLOSE => {}
        WM_DISPLAYCHANGE | WM_DPICHANGED => note(Event::Display(h)),
        // (It names what changed. Not one of ours: whatever it points at is only there while this runs.)
        WM_SETTINGCHANGE if l.0 != 0 && unsafe { windows::core::PCWSTR(l.0 as _).to_string() }.is_ok_and(|what| what == "ImmersiveColorSet") => note(Event::Colours(h)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // (Now, and not in the loop's turn: the PC may be asleep before that.)
        WM_POWERBROADCAST if w.0 as u32 == PBT_APMSUSPEND => {
            vaults::hears(Sign::Sleep);
            return LRESULT(1);
        }
        taskbar::APPBAR_MSG if w.0 == ABN_FULLSCREENAPP => post(WM_FULL),
        taskbar::APPBAR_MSG if w.0 == ABN_POSCHANGED => note(Event::Areas(h)),
        // An installer has whoever uses its files closed, and nobody starts us again: we stay, and hear no more of it.
        WM_QUERYENDSESSION | WM_ENDSESSION if l.0 & CLOSEAPP != 0 => {}
        WM_QUERYENDSESSION => {
            resume::ending(l, false);
            return LRESULT(1);
        }
        // Windows is shutting down and this is the last we hear: there is no loop to go back to.
        // Past 5 s it tells the user that we don't let it shut down.
        WM_ENDSESSION if w.0 != 0 => {
            vaults::hears(Sign::SessionEnds);
            resume::ending(l, true);
            desk::end();
            if let Some(dir) = TAKEN.get() {
                taskbar::within(Duration::from_secs(1), || _ = banners::restore(dir));
                taskbar::within(Duration::from_secs(1), || taskbar::session_end(dir));
            }
        }
        _ if msg == TASKBAR_CREATED.load(Relaxed) && msg != 0 => note(Event::Explorer(h)),
        _ => return unsafe { DefWindowProcW(h, msg, w, l) },
    }
    LRESULT(0)
}
