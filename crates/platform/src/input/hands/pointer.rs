//! The mouse and the keyboard, by Windows' own way to send them. Each key that goes down comes up in the same go; the button is held
//! for as long as a finger does, or for a drag, and is let go of whatever happens.
use super::*;
use lumbak_core::route;

pub(super) type Sends<'a> = &'a mut dyn FnMut(&[INPUT]) -> bool;

/// The person holds nothing down that would make another thing of it.
pub(super) fn free() -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_LBUTTON, VK_RBUTTON].iter().all(|k| unsafe { GetAsyncKeyState(i32::from(k.0)) } >= 0)
}

/// A button of theirs is down.
pub(super) fn pressing() -> bool { [VK_LBUTTON, VK_RBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(i32::from(k.0)) } < 0) }

pub(super) fn tap(key: VIRTUAL_KEY, unit: u16, up: bool) -> INPUT {
    let mut flags = if key.0 == 0 { KEYEVENTF_UNICODE } else if matches!(key, VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_DELETE) { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) };
    if up { flags |= KEYEVENTF_KEYUP; }
    // (Some pages go by which key it is on the keyboard.)
    let unit = if key.0 == 0 { unit } else { unsafe { MapVirtualKeyW(key.0.into(), MAPVK_VK_TO_VSC) as u16 } };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: key, wScan: unit, dwFlags: flags, time: 0, dwExtraInfo: wins::SENT } } }
}

fn mouse((dx, dy): (i32, i32), flags: MOUSE_EVENT_FLAGS, data: i32) -> INPUT {
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: wins::SENT } } }
}

/// To a point of the screen, as `SendInput` wants it.
pub(super) fn to(at: POINT) -> INPUT {
    let get = |what| unsafe { GetSystemMetrics(what) };
    let along = |v: i32, from: i32, long: i32| ((i64::from(v - from) * 65535 + i64::from(long) / 2) / i64::from((long - 1).max(1))) as i32;
    mouse((along(at.x, get(SM_XVIRTUALSCREEN), get(SM_CXVIRTUALSCREEN)), along(at.y, get(SM_YVIRTUALSCREEN), get(SM_CYVIRTUALSCREEN))), MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK, 0)
}

pub(super) fn code(key: Key) -> VIRTUAL_KEY {
    match key {
        Key::Tab => VK_TAB, Key::Enter => VK_RETURN, Key::Escape => VK_ESCAPE, Key::Up => VK_UP, Key::Down => VK_DOWN, Key::Left => VK_LEFT, Key::Right => VK_RIGHT,
        Key::Backspace => VK_BACK, Key::Delete => VK_DELETE, Key::PageUp => VK_PRIOR, Key::PageDown => VK_NEXT, Key::Home => VK_HOME, Key::End => VK_END,
    }
}

/// What is held, and the key.
pub(super) fn shortcut(chord: Chord) -> (&'static [VIRTUAL_KEY], VIRTUAL_KEY) {
    const CTRL: &[VIRTUAL_KEY] = &[VK_CONTROL];
    const ALT: &[VIRTUAL_KEY] = &[VK_MENU];
    match chord {
        Chord::All => (CTRL, VK_A), Chord::Copy => (CTRL, VK_C), Chord::Cut => (CTRL, VK_X), Chord::Paste => (CTRL, VK_V), Chord::Undo => (CTRL, VK_Z),
        Chord::Find => (CTRL, VK_F), Chord::Search => (CTRL, VK_K), Chord::Address => (CTRL, VK_L), Chord::NewTab => (CTRL, VK_T),
        Chord::NextTab => (CTRL, VK_TAB), Chord::PreviousTab => (&[VK_CONTROL, VK_SHIFT], VK_TAB),
        Chord::Back => (ALT, VK_LEFT), Chord::Forward => (ALT, VK_RIGHT), Chord::ZoomIn => (CTRL, VK_ADD), Chord::ZoomOut => (CTRL, VK_SUBTRACT),
    }
}

/// All of it down and up in one go; and if Windows took only a part of it, up once more.
pub(super) fn held(mods: &[VIRTUAL_KEY], key: VIRTUAL_KEY, live: &dyn Fn() -> bool, send: Sends) -> bool {
    let ups: Vec<INPUT> = std::iter::once(key).chain(mods.iter().rev().copied()).map(|k| tap(k, 0, true)).collect();
    let mut all: Vec<INPUT> = mods.iter().copied().chain([key]).map(|k| tap(k, 0, false)).collect();
    all.extend_from_slice(&ups);
    if !live() { return false }
    let whole = send(&all);
    if !whole { send(&ups); }
    whole
}

pub(super) fn here() -> POINT {
    let mut at = POINT::default();
    _ = unsafe { GetCursorPos(&mut at) };
    at
}

/// The real pointer goes there, as a hand would take it: only with something in it, for what it goes over to see it come.
fn glide(from: POINT, at: POINT, lasts: Duration, live: &dyn Fn() -> bool, send: Sends) -> bool {
    let (since, ends) = (Instant::now(), |p: POINT| (p.x as f32, p.y as f32));
    loop {
        let part = since.elapsed().as_secs_f32() / lasts.as_secs_f32().max(0.001);
        let (x, y) = route::at(ends(from), ends(at), part);
        if !live() || !send(&[to(if part < 1.0 { POINT { x: x.round() as i32, y: y.round() as i32 } } else { at })]) { return false }
        if part >= 1.0 { return true }
        std::thread::sleep(Duration::from_millis(8));
    }
}

/// A hair to a side and back: what only shows while the pointer moves over it comes.
pub(super) fn nudge(at: POINT, live: &dyn Fn() -> bool, send: Sends) {
    if live() && send(&[to(POINT { x: at.x + 2, ..at })]) {
        std::thread::sleep(Duration::from_millis(16));
        send(&[to(at)]);
    }
}

/// How long the button is down: some pages take no click that lasts nothing.
const DOWN: Duration = Duration::from_millis(50);

/// There, and down and up, whatever happens between: the button is never left down. (With the buttons swapped, Windows swaps what is sent too.)
pub(super) fn click(at: POINT, how: How, over: &dyn Fn(POINT) -> bool, live: &dyn Fn() -> bool, send: Sends) -> bool {
    if !(live() && send(&[to(at)]) && over(at)) { return false }
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let (down, up) = if (how == How::Right) != swapped { (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP) } else { (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP) };
    let mut once = || {
        // (There in the same go: the person may be moving the mouse.)
        let took = live() && send(&[to(at), mouse((0, 0), down, 0)]);
        if took { std::thread::sleep(DOWN); }
        took && send(&[to(at), mouse((0, 0), up, 0)])
    };
    match how {
        How::Rest => true,
        How::Twice => once() && once(),
        _ => once(),
    }
}

/// From where the pointer already is to there with the button down: which comes up at the end, or as soon as it is cut short.
pub(super) fn drag(from: POINT, at: POINT, over: &dyn Fn(POINT) -> bool, live: &dyn Fn() -> bool, send: Sends) -> bool {
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let (down, up) = if swapped { (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP) } else { (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP) };
    if !(live() && send(&[to(from)]) && over(from) && live()) { return false }
    let took = send(&[mouse((0, 0), down, 0)]);
    let ends = |p: POINT| (p.x as f32, p.y as f32);
    let came = took && glide(from, at, route::lasts(ends(from), ends(at)).max(Duration::from_millis(400)), live, send);
    // (What it goes over needs a moment to see it come.)
    if came { std::thread::sleep(Duration::from_millis(80)); }
    let let_go = send(&[mouse((0, 0), up, 0)]);
    came && let_go
}

pub(super) fn wheel(by: i8, live: &dyn Fn() -> bool, send: Sends) -> bool { live() && send(&[mouse((0, 0), MOUSEEVENTF_WHEEL, -i32::from(by) * WHEEL_DELTA as i32)]) }

/// Between two letters: some pages lose those that come all at once.
const BETWEEN: Duration = Duration::from_millis(4);

/// A letter at a time, down and up in one go, each with its look at whether to go on. A line's end is Enter with Shift. What is left of it,
/// if it was cut short.
pub(super) fn write<'a>(text: &'a str, live: &dyn Fn() -> bool, send: Sends) -> &'a str {
    let mut units = [0; 2];
    let end = text.char_indices().find(|&(at, c)| {
        if at > 0 { std::thread::sleep(BETWEEN); }
        if c == '\n' { return !held(&[VK_SHIFT], VK_RETURN, live, send) }
        let all: Vec<INPUT> = c.encode_utf16(&mut units).iter().flat_map(|u| [tap(VIRTUAL_KEY(0), *u, false), tap(VIRTUAL_KEY(0), *u, true)]).collect();
        !(live() && send(&all))
    });
    &text[end.map_or(text.len(), |e| e.0)..]
}

/// The key of a letter or a figure alone: a player's or a page's own shortcut, that text that comes from no key doesn't reach.
pub(super) fn letter(text: &str) -> Option<VIRTUAL_KEY> {
    let &[c] = text.as_bytes() else { return None };
    let key = c.is_ascii_alphanumeric().then(|| unsafe { VkKeyScanW(c.to_ascii_lowercase().into()) })?;
    (0..256).contains(&key).then_some(VIRTUAL_KEY(key as u16))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn keys(inputs: &[INPUT]) -> Vec<(u16, bool)> { inputs.iter().map(|i| unsafe { (i.Anonymous.ki.wVk.0, i.Anonymous.ki.dwFlags.contains(KEYEVENTF_KEYUP)) }).collect() }

    /// With a made-up keyboard: each letter goes down and up in one go, and after a stop there isn't another.
    #[test]
    fn a_stop_ends_what_is_typed_at_that_letter() {
        let (left, mut sent) = (Cell::new(5), Vec::new());
        let live = || { left.set(left.get() - 1); left.get() >= 0 };
        assert_eq!(write("hola 😀 mundo", &live, &mut |inputs| { sent.push(inputs.iter().map(|i| unsafe { (i.Anonymous.ki.wScan, i.Anonymous.ki.dwFlags.contains(KEYEVENTF_KEYUP)) }).collect::<Vec<_>>()); true }), "😀 mundo");
        assert_eq!(sent.len(), 5);
        assert!(sent.iter().all(|one| one.chunks(2).all(|two| two[0].0 == two[1].0 && !two[0].1 && two[1].1)));
        let mut units = Vec::new();
        assert!("" == write("ñ😀", &|| true, &mut |inputs| { units.extend(inputs.iter().step_by(2).map(|i| unsafe { i.Anonymous.ki.wScan })); true }));
        assert_eq!(units, "ñ😀".encode_utf16().collect::<Vec<_>>());
    }

    #[test]
    fn a_ticket_that_went_moves_nothing() {
        let (mut sent, at) = (0, POINT { x: 5, y: 5 });
        let mut send = |_: &[INPUT]| { sent += 1; true };
        assert!(!click(at, How::Once, &|_| true, &|| false, &mut send) && !drag(at, at, &|_| true, &|| false, &mut send) && !glide(at, at, Duration::ZERO, &|| false, &mut send));
        assert!(write("a\n", &|| false, &mut send) == "a\n" && !held(&[VK_CONTROL], VK_A, &|| false, &mut send) && !wheel(1, &|| false, &mut send) && sent == 0);
    }

    /// A new line, and any shortcut, is all down and all up in one go; and if Windows took only some of it, nothing stays down.
    #[test]
    fn nothing_is_left_held_by_a_shortcut() {
        let mut sent = Vec::new();
        assert!("" == write("a\nb", &|| true, &mut |inputs| { sent.push(keys(inputs)); true }));
        assert_eq!(sent[1], [(VK_SHIFT.0, false), (VK_RETURN.0, false), (VK_RETURN.0, true), (VK_SHIFT.0, true)]);
        let mut sent = Vec::new();
        let (mods, key) = shortcut(Chord::PreviousTab);
        assert!(!held(mods, key, &|| true, &mut |inputs| { sent.push(keys(inputs)); false }));
        assert_eq!(sent[1], [(VK_TAB.0, true), (VK_SHIFT.0, true), (VK_CONTROL.0, true)]);
        // (None has Windows' key; and Alt goes only with the two arrows.)
        for chord in [Chord::All, Chord::Copy, Chord::Cut, Chord::Paste, Chord::Undo, Chord::Find, Chord::Search, Chord::Address, Chord::NewTab, Chord::NextTab, Chord::PreviousTab, Chord::Back, Chord::Forward, Chord::ZoomIn, Chord::ZoomOut] {
            let (mods, key) = shortcut(chord);
            assert!(!mods.contains(&VK_LWIN) && (!mods.contains(&VK_MENU) || mods.len() == 1 && matches!(key, VK_LEFT | VK_RIGHT)), "{chord:?}");
        }
    }

    /// A stop while the button is down lets go of it, and there isn't a second click.
    #[test]
    fn a_click_always_lets_go() {
        let at = POINT { x: 5, y: 5 };
        for (how, lives, clicks) in [(How::Once, 9, 1), (How::Once, 2, 1), (How::Twice, 9, 2), (How::Twice, 2, 1), (How::Rest, 9, 0)] {
            let (left, mut buttons) = (Cell::new(lives), 0);
            click(at, how, &|_| true, &|| { left.set(left.get() - 1); left.get() >= 0 }, &mut |inputs| { buttons += inputs.iter().filter(|i| !unsafe { i.Anonymous.mi.dwFlags }.contains(MOUSEEVENTF_MOVE)).count(); true });
            assert_eq!(buttons, 2 * clicks, "{how:?} {lives}");
        }
        assert!(letter("f") == Some(VK_F) && letter("M") == Some(VK_M) && ["", "fa", "ñ", " "].iter().all(|t| letter(t).is_none()));
    }

    /// Cut short at any moment, the button that went down comes up, and it is the last thing sent.
    #[test]
    fn a_drag_cut_short_lets_go() {
        let (from, at) = (POINT { x: 0, y: 0 }, POINT { x: 300, y: 0 });
        for lives in 0..12 {
            let (left, mut buttons) = (Cell::new(lives), Vec::new());
            let live = || { left.set(left.get() - 1); left.get() >= 0 };
            assert!(!drag(from, at, &|_| true, &live, &mut |inputs| { buttons.extend(inputs.iter().map(|i| unsafe { i.Anonymous.mi.dwFlags }).filter(|f| !f.contains(MOUSEEVENTF_MOVE))); true }));
            assert!(buttons.is_empty() && lives < 2 || buttons.len() == 2, "{lives}: {}", buttons.len());
        }
        let mut last = MOUSE_EVENT_FLAGS(0);
        assert!(drag(from, at, &|_| true, &|| true, &mut |inputs| { last = unsafe { inputs[inputs.len() - 1].Anonymous.mi.dwFlags }; true }));
        assert!(matches!(last, MOUSEEVENTF_LEFTUP | MOUSEEVENTF_RIGHTUP));
    }
}
