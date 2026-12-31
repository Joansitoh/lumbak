//! What the user writes with: the keyboards and the input methods (a program that makes characters out of what is typed) they have
//! in Windows, which one is in use, and going to another. Windows' own switch is on its taskbar, which ours takes the place of.
//!
//! Everything here asks Windows' text services, which belong to a thread with an apartment of its own: call it off the loop.
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Globalization::{GetLocaleInfoEx, LCIDToLocaleName, LOCALE_SLOCALIZEDDISPLAYNAME, LOCALE_SNATIVELANGNAME};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, GetKeyboardLayoutList};
use windows::Win32::UI::TextServices::{
    CLSID_TF_InputProcessorProfiles, GUID_TFCAT_TIP_KEYBOARD, ITfInputProcessorProfileMgr, ITfInputProcessorProfiles, TF_INPUTPROCESSORPROFILE, TF_IPP_FLAG_ENABLED, TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
    TF_IPPMF_FORSESSION, TF_PROFILETYPE_INPUTPROCESSOR, TF_PROFILETYPE_KEYBOARDLAYOUT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetWindowThreadProcessId, PostMessageW, WM_INPUTLANGCHANGEREQUEST};
use windows::core::{Interface, PCWSTR, Result};

/// One of them.
#[derive(Clone, Copy)]
pub struct Method(TF_INPUTPROCESSORPROFILE);

// SAFETY: names and numbers; the layout's handle is one of these too, good in any thread.
unsafe impl Send for Method {}

/// So many are looked at, at the most.
const MOST: usize = 32;

fn services() -> Result<ITfInputProcessorProfiles> {
    unsafe {
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)
    }
}

/// Those the user has turned on, in Windows' order.
pub fn all() -> Vec<Method> {
    let read = || -> Result<Vec<Method>> {
        let listed = unsafe { services()?.cast::<ITfInputProcessorProfileMgr>()?.EnumProfiles(0) }?;
        let mut all = Vec::new();
        while all.len() < MOST {
            let (mut one, mut got) = ([TF_INPUTPROCESSORPROFILE::default()], 0);
            unsafe { listed.Next(&mut one, &mut got) }?;
            if got == 0 {
                break;
            }
            // (Speech and handwriting are profiles too.)
            let [one] = one;
            if one.dwFlags & TF_IPP_FLAG_ENABLED != 0 && (one.dwProfileType != TF_PROFILETYPE_INPUTPROCESSOR || one.catid == GUID_TFCAT_TIP_KEYBOARD) {
                all.push(Method(one));
            }
        }
        Ok(all)
    };
    read().unwrap_or_default()
}

/// How many keyboards there are: it costs nothing, and says whether the rest is worth asking again.
pub fn many() -> i32 {
    unsafe { GetKeyboardLayoutList(None) }
}

/// The one that window is written in, by its place among those. None: it doesn't say (a console's).
pub fn now(all: &[Method], window: isize) -> Option<usize> {
    let layout = unsafe { GetKeyboardLayout(GetWindowThreadProcessId(HWND(window as _), None)) };
    let mut active = TF_INPUTPROCESSORPROFILE::default();
    let known = services().and_then(|s| s.cast::<ITfInputProcessorProfileMgr>()).and_then(|m| unsafe { m.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut active) });
    pick(&all.iter().map(|m| (m.lang(), m.0.hkl.0 as usize, m.0.guidProfile == active.guidProfile && known.is_ok())).collect::<Vec<_>>(), layout.0 as usize)
}

/// Of those (their language, their layout and whether Windows calls it the active one), the one a window with that layout has.
fn pick(all: &[(u16, usize, bool)], layout: usize) -> Option<usize> {
    let of = |n: &usize| all[*n].0 == layout as u16;
    let mut own = (0..all.len()).filter(of);
    // (An input method has no layout of its own, and several of one language are told apart only by the active one.)
    own.clone().find(|n| all[*n].1 != 0 && all[*n].1 == layout).or_else(|| own.clone().find(|n| all[*n].2)).or_else(|| own.next())
}

impl Method {
    /// None of the user's: for the tests of who shows them.
    #[doc(hidden)]
    pub fn none() -> Self {
        Method(TF_INPUTPROCESSORPROFILE::default())
    }

    fn lang(&self) -> u16 {
        self.0.langid
    }

    /// Its language, as Windows calls it, and what it is called itself if it isn't a plain keyboard.
    pub fn name(&self) -> String {
        let language = locale(self.lang(), LOCALE_SLOCALIZEDDISPLAYNAME);
        let own = if self.0.dwProfileType == TF_PROFILETYPE_INPUTPROCESSOR {
            services().and_then(|s| unsafe { s.GetLanguageProfileDescription(&self.0.clsid, self.0.langid, &self.0.guidProfile) }).map(|name| name.to_string()).unwrap_or_default()
        } else {
            String::new()
        };
        if own.is_empty() { language } else { format!("{own} · {language}") }
    }

    /// Its language in three letters, or in one sign where one says it.
    pub fn short(&self) -> String {
        short(&locale(self.lang(), LOCALE_SNATIVELANGNAME))
    }

    /// Everything is written with it from now on, and that window before all.
    pub fn choose(&self, window: isize) -> Result<()> {
        let one = &self.0;
        // (A plain keyboard is each window's own to change: it is asked to, as Windows' switch does.)
        if one.dwProfileType == TF_PROFILETYPE_KEYBOARDLAYOUT {
            return unsafe { PostMessageW(Some(HWND(window as _)), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(one.hkl.0 as isize)) };
        }
        unsafe { services()?.cast::<ITfInputProcessorProfileMgr>()?.ActivateProfile(one.dwProfileType, one.langid, &one.clsid, &one.guidProfile, one.hkl, TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE) }
    }
}

fn short(native: &str) -> String {
    let wide = |c: char| matches!(c, '\u{2E80}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7AF}');
    let many = if native.chars().next().is_some_and(wide) { 1 } else { 3 };
    native.chars().take(many).flat_map(char::to_uppercase).collect()
}

fn locale(lang: u16, what: u32) -> String {
    let (mut name, mut text) = ([0u16; 85], [0u16; 128]);
    let n = unsafe {
        LCIDToLocaleName(lang.into(), Some(&mut name), 0);
        GetLocaleInfoEx(PCWSTR(name.as_ptr()), what, Some(&mut text))
    };
    String::from_utf16_lossy(&text[..(n as usize).saturating_sub(1)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_is_three_letters_or_one_sign() {
        assert_eq!(["español (España)", "English", "русский", "中文(中国)", "日本語", "한국어", ""].map(short), ["ESP", "ENG", "РУС", "中", "日", "한", ""]);
    }

    #[test]
    fn the_one_in_use_is_told_by_its_layout_and_an_input_method_by_the_active_one() {
        const ENGLISH: usize = 0x0409_0409;
        const CHINESE: usize = 0x0804_0804;
        let all = |active| [(0x0409, ENGLISH, false), (0x040A, 0x040A_0C0A, false), (0x0804, 0, active == 2), (0x0804, 0, active == 3)];
        assert_eq!((pick(&all(0), ENGLISH), pick(&all(2), CHINESE), pick(&all(3), CHINESE)), (Some(0), Some(2), Some(3)));
        // The active one of another language counts for nothing, and a window that doesn't say has none.
        assert_eq!((pick(&all(3), ENGLISH), pick(&all(0), CHINESE), pick(&all(2), 0)), (Some(0), Some(2), None));
    }
}
