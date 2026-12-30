//! What the user's keyboard types: which sign a key has on it, and whether one with Ctrl and Alt (AltGr) types something.
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, MAPVK_VK_TO_CHAR, MAPVK_VK_TO_VSC, MapVirtualKeyExW, ToUnicodeEx};

/// The sign on that key, by its virtual key code, in the layout in use. None, if it has none.
pub fn on_key(key: u16) -> Option<char> {
    let sign = unsafe { MapVirtualKeyExW(key.into(), MAPVK_VK_TO_CHAR, Some(GetKeyboardLayout(0))) };
    // (The top bit says that it waits for the next one, as an accent.)
    char::from_u32(sign & 0xFFFF).filter(|sign| !sign.is_control())
}

/// What that key types with Ctrl and Alt down (which is AltGr) and maybe Shift, in the layout in use, if anything: in a Spanish one an E is €.
/// An accent that waits for its letter is typed too.
pub fn with_alt_gr(key: u16, shift: bool) -> Option<char> {
    const DOWN: u8 = 0x80;
    /// What is asked changes nothing of what the user is typing.
    const LEFT_AS_IT_IS: u32 = 4;
    let (mut state, mut typed) = ([0u8; 256], [0u16; 8]);
    // (Ctrl and Alt, and the ones AltGr is made of.)
    [0x11, 0x12, 0xA2, 0xA5].into_iter().chain(shift.then_some(0x10)).for_each(|held| state[held] = DOWN);
    *state.get_mut(usize::from(key))? = DOWN;
    let many = unsafe {
        let layout = GetKeyboardLayout(0);
        ToUnicodeEx(key.into(), MapVirtualKeyExW(key.into(), MAPVK_VK_TO_VSC, Some(layout)), &state, &mut typed, LEFT_AS_IT_IS, Some(layout))
    };
    let long = many.unsigned_abs() as usize;
    char::decode_utf16(typed.into_iter().take(long)).next()?.ok().filter(|sign| !sign.is_control())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the layout is here: any key is answered, never with what can't be shown, and asking twice says the same (an accent doesn't
    /// stay waiting).
    #[test]
    fn every_key_is_answered_and_nothing_is_left_waiting() {
        let all = || (0..=0x1FF).map(|key| (on_key(key), with_alt_gr(key, false), with_alt_gr(key, true))).collect::<Vec<_>>();
        let once = all();
        assert_eq!(once, all());
        assert!(once.iter().flat_map(|(a, b, c)| [a, b, c]).flatten().all(|sign| !sign.is_control()));
        assert_eq!((on_key(0x4D), with_alt_gr(0x1FF, true)), (Some('M'), None));
    }
}