//! Discord's own two keys, its microphone's and its sound's: found among what its window says of itself to who reads the screen
//! (UI Automation), read, and pressed when the user presses ours. So Discord knows, and shows it.
//!
//! - **Private.** Windows is asked for those two things and no others, by their ids or their exact names (`talk::ITS_IDS`,
//!   `talk::ITS_WORDS`), and only for their id, their name and whether they are on. Nothing else of the window is walked, and
//!   nothing is kept, said or written.
//! - **Nothing else is touched**: no focus, no key, no window brought. A key is pressed only because the user pressed ours.
//! - **It blocks**: all of it is on the thread of `talk::Follow`, and is there only during a call of Discord's. A Discord that
//!   hangs is waited for a second.
use crate::sessions::Say;
use crate::{status, wins};
use lumbak_core::sounds;
use lumbak_core::talk::{ITS_IDS, ITS_WINDOWS, ITS_WORDS, Own, What, its_keys, mutes_itself};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation2, IUIAutomationCacheRequest, IUIAutomationCondition, IUIAutomationElement, IUIAutomationPropertyChangedEventHandler,
    IUIAutomationPropertyChangedEventHandler_Impl, IUIAutomationTogglePattern, ToggleState_On, TreeScope_Descendants, TreeScope_Element, UIA_AutomationIdPropertyId,
    UIA_IsTogglePatternAvailablePropertyId, UIA_NamePropertyId, UIA_PROPERTY_ID, UIA_TogglePatternId, UIA_ToggleToggleStatePropertyId,
};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsHungAppWindow};
use windows::core::{BOOL, Ref, Result, implement};

/// How long Discord has to answer, ms.
const PATIENCE: u32 = 1_000;
/// Its keys aren't there: how long until they are looked for again, twice as long each time, up to that. (A window of a web
/// page says what is in it only a moment after it was asked for the first time.)
const AGAIN: (Duration, Duration) = (Duration::from_secs(1), Duration::from_secs(32));

pub(crate) struct Discord {
    pub app: String,
    uia: IUIAutomation2,
    /// What is looked for, and what is wanted of it.
    which: IUIAutomationCondition,
    wanted: IUIAutomationCacheRequest,
    word: IUIAutomationPropertyChangedEventHandler,
    /// It left word that one of them changed.
    told: Arc<AtomicBool>,
    held: Option<Held>,
    /// How both are by its picture in the tray, where that says it. It is so at once and always, and a window that isn't seen
    /// may say how they were.
    pub tray: Option<[bool; 2]>,
    again: (Instant, Duration),
}

struct Held {
    keys: [IUIAutomationElement; 2],
    own: Own,
}

/// Windows says that one of them changed. Inside its own call: it only leaves word.
#[implement(IUIAutomationPropertyChangedEventHandler)]
struct Word(Sender<Say>, Arc<AtomicBool>);

impl IUIAutomationPropertyChangedEventHandler_Impl for Word_Impl {
    fn HandlePropertyChangedEvent(&self, _: Ref<IUIAutomationElement>, _: UIA_PROPERTY_ID, _: &VARIANT) -> Result<()> {
        self.1.store(true, Relaxed);
        _ = self.0.send(Say::Moved);
        Ok(())
    }
}

impl Discord {
    /// Whoever asks Windows about the Discord of that key. It hasn't looked for anything yet.
    pub fn new(app: &str, to: Sender<Say>) -> Result<Self> {
        status::com();
        unsafe {
            let uia: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            uia.SetConnectionTimeout(PATIENCE)?;
            uia.SetTransactionTimeout(PATIENCE)?;
            // (Else pressing one would take the keyboard to it.)
            uia.SetAutoSetFocus(false)?;
            let called = |of: UIA_PROPERTY_ID, name: &&str| uia.CreatePropertyCondition(of, &VARIANT::from(*name)).map(Some);
            let ids = ITS_IDS.iter().map(|id| called(UIA_AutomationIdPropertyId, id));
            let any = ids.chain(ITS_WORDS.into_iter().flatten().map(|word| called(UIA_NamePropertyId, word))).collect::<Result<Vec<_>>>()?;
            let turns = uia.CreatePropertyCondition(UIA_IsTogglePatternAvailablePropertyId, &VARIANT::from(true))?;
            let which = uia.CreateAndCondition(&turns, &uia.CreateOrConditionFromNativeArray(&any)?)?;
            let wanted = uia.CreateCacheRequest()?;
            for property in [UIA_AutomationIdPropertyId, UIA_NamePropertyId, UIA_ToggleToggleStatePropertyId] {
                wanted.AddProperty(property)?;
            }
            let told = Arc::new(AtomicBool::new(false));
            Ok(Discord { app: app.to_string(), uia, which, wanted, word: Word(to, told.clone()).into(), told, held: None, tray: None, again: (Instant::now(), AGAIN.0) })
        }
    }

    /// Whether it has that muted. None: it doesn't say.
    pub fn is_muted(&self, what: What) -> Option<bool> {
        self.held.as_ref().map(|held| held.own.is_muted(what)).or(self.tray.map(|tray| tray[what as usize]))
    }

    /// Its keys are found.
    pub fn has_keys(&self) -> bool {
        self.held.is_some()
    }

    /// Ask it how it is, if there is a reason to: it left word, or it is time. `seen`: somebody sees a bar.
    pub fn look(&mut self, seen: bool) {
        let now = Instant::now();
        let Some(held) = &mut self.held else {
            if seen && now >= self.again.0 {
                self.find();
            }
            return;
        };
        let told = self.told.swap(false, Relaxed);
        if let Some(says) = self.tray {
            held.own.says(says, true, now);
            return;
        }
        if !told && held.own.next(seen).is_none_or(|next| now < next) {
            return;
        }
        match held.read() {
            Some(says) => held.own.says(says, told, now),
            None => self.find(),
        }
    }

    /// How long until it has to [`look`](Self::look) with no word from anybody.
    pub fn wait(&self, seen: bool) -> Option<Duration> {
        let next = self.held.as_ref().map_or(seen.then_some(self.again.0), |held| held.own.next(seen && self.tray.is_none()));
        next.map(|next| next.saturating_duration_since(Instant::now()))
    }

    /// The user wants that muted, or not. False: it has no keys now.
    pub fn turn(&mut self, what: What, muted: bool) -> bool {
        // (Those that are held may be of a window that is no more.)
        let says = self.held.as_ref().and_then(Held::read).or_else(|| {
            self.find();
            self.held.as_ref()?.read()
        });
        let (Some(held), Some(says)) = (&mut self.held, says) else { return false };
        let (now, says) = (Instant::now(), self.tray.unwrap_or(says));
        held.own.says(says, self.told.swap(false, Relaxed), now);
        if held.own.ask(what, muted, now) {
            // (Whatever that answers it may have been done: it isn't pressed twice, and what Discord says is shown in a second.)
            _ = held.press(what);
        }
        true
    }

    /// Look for its keys in its windows, whether they are seen or not.
    fn find(&mut self) {
        self.let_go();
        self.held = windows(&self.app).into_iter().find_map(|window| self.keys_in(window));
        self.again = match self.held {
            Some(_) => (Instant::now(), AGAIN.0),
            None => (Instant::now() + self.again.1, (self.again.1 * 2).min(AGAIN.1)),
        };
    }

    fn keys_in(&self, window: HWND) -> Option<Held> {
        unsafe {
            let all = self.uia.ElementFromHandle(window).ok()?.FindAllBuildCache(TreeScope_Descendants, &self.which, &self.wanted).ok()?;
            let all: Vec<_> = (0..all.Length().ok()?).filter_map(|n| all.GetElement(n).ok()).collect();
            let names: Vec<_> = all.iter().map(|e| (e.CachedAutomationId().unwrap_or_default().to_string(), e.CachedName().unwrap_or_default().to_string())).collect();
            let keys = its_keys(&names)?.map(|n| all[n].clone());
            let is = |key: &IUIAutomationElement| on(&key.GetCachedPropertyValueEx(UIA_ToggleToggleStatePropertyId, true).ok()?);
            let own = Own::new([is(&keys[0])?, is(&keys[1])?], Instant::now());
            for key in &keys {
                // (If Windows won't tell, it is asked every second: `Own::next`.)
                _ = self.uia.AddPropertyChangedEventHandlerNativeArray(key, TreeScope_Element, None, &self.word, &[UIA_ToggleToggleStatePropertyId]);
            }
            Some(Held { keys, own })
        }
    }

    fn let_go(&mut self) {
        for key in self.held.take().iter().flat_map(|held| &held.keys) {
            _ = unsafe { self.uia.RemovePropertyChangedEventHandler(key, &self.word) };
        }
    }
}

impl Drop for Discord {
    fn drop(&mut self) {
        self.let_go();
    }
}

impl Held {
    /// How both are now. None: they are no more, or Discord doesn't answer.
    fn read(&self) -> Option<[bool; 2]> {
        let is = |key: &IUIAutomationElement| on(&unsafe { key.GetCurrentPropertyValueEx(UIA_ToggleToggleStatePropertyId, true) }.ok()?);
        Some([is(&self.keys[0])?, is(&self.keys[1])?])
    }

    fn press(&self, what: What) -> Result<()> {
        unsafe { self.keys[what as usize].GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)?.Toggle() }
    }
}

/// (Of what can't be on or off, Windows answers something that is no number.)
fn on(state: &VARIANT) -> Option<bool> {
    i32::try_from(state).ok().map(|state| state == ToggleState_On.0)
}

/// The windows its keys may be in.
fn windows(app: &str) -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        let (its, all) = unsafe { &mut *(out.0 as *mut (Vec<u32>, Vec<HWND>)) };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if its.contains(&pid) && ITS_WINDOWS.contains(&&wins::class(h)[..]) && !unsafe { IsHungAppWindow(h) }.as_bool() {
            all.push(h);
        }
        true.into()
    }
    let processes = wins::processes();
    let is = |id: u32| wins::same_key(&wins::key_of(&processes, sounds::root(&processes, id)), app);
    let mut found = (processes.iter().filter(|p| mutes_itself(&p.name) && is(p.id)).map(|p| p.id).collect::<Vec<_>>(), Vec::new());
    _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut found as isize)) };
    found.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use windows::Win32::UI::WindowsAndMessaging::{
        BS_AUTOCHECKBOX, CreateWindowExW, DestroyWindow, DispatchMessageW, GetForegroundWindow, GetMessageW, MSG, PostThreadMessageW, SW_SHOWNA, ShowWindow, WINDOW_STYLE, WM_QUIT, WS_CHILD,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
    };
    use windows::core::{PCWSTR, w};

    /// A window of our own out of the screen (Windows says nothing of what is in one that is hidden), on a thread of its own, with two boxes to tick called as Discord's keys are, and one more.
    #[test]
    fn its_keys_are_found_read_and_pressed_with_no_focus() {
        let (to, from) = channel();
        let window = std::thread::spawn(move || unsafe {
            let make = |class: PCWSTR, name: PCWSTR, style: WINDOW_STYLE, on: Option<HWND>| CreateWindowExW(if on.is_none() { WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW } else { Default::default() }, class, name, style, if on.is_none() { -30_000 } else { 0 }, 0, 90, 30, on, None, None, None).unwrap();
            let top = make(w!("Static"), w!("made up"), WS_POPUP, None);
            for name in [w!("Undo"), w!("Deafen"), w!("Mute")] {
                make(w!("Button"), name, WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_AUTOCHECKBOX as u32), Some(top));
            }
            _ = ShowWindow(top, SW_SHOWNA);
            to.send((top.0 as isize, windows::Win32::System::Threading::GetCurrentThreadId())).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
            }
            _ = DestroyWindow(top);
        });
        let (top, thread) = from.recv().unwrap();
        let (to, _words) = channel();
        // (Of an app that isn't there: no window of the user's is looked for.)
        let mut discord = Discord::new(r"C:\Made up\not there\Discord.exe", to).unwrap();
        assert!(windows(&discord.app).is_empty() && !discord.turn(What::Sound, true));
        // (The second Discord has to answer may not be enough with every test at once, and here nobody looks again as `find` does.)
        unsafe { discord.uia.SetConnectionTimeout(30_000).and_then(|()| discord.uia.SetTransactionTimeout(30_000)) }.unwrap();
        discord.held = discord.keys_in(HWND(top as _));
        let key = &discord.held.as_ref().expect("they are found").keys[0];
        unsafe { discord.uia.AddPropertyChangedEventHandlerNativeArray(key, TreeScope_Element, None, &discord.word, &[UIA_ToggleToggleStatePropertyId]) }.expect("Windows takes the handler");
        let reads = |discord: &Discord| discord.held.as_ref().and_then(Held::read);
        assert_eq!(reads(&discord), Some([false; 2]));
        assert!(discord.turn(What::Sound, true));
        assert_eq!((reads(&discord), discord.is_muted(What::Sound)), (Some([false, true]), Some(true)));
        // Changed there and not by us: it is seen when its time comes, with word of it or without. (Windows sends none for boxes as
        // old as these.)
        let held = discord.held.as_ref().unwrap();
        held.press(What::Microphone).unwrap();
        std::thread::sleep(discord.wait(true).unwrap() + Duration::from_millis(20));
        discord.look(true);
        assert_eq!([What::Microphone, What::Sound].map(|what| discord.is_muted(what)), [Some(true); 2]);
        assert!(discord.turn(What::Microphone, false));
        // Asked for what already is, it isn't pressed.
        assert!(discord.turn(What::Sound, true) && discord.turn(What::Microphone, true) && discord.turn(What::Sound, false));
        assert_eq!(reads(&discord), Some([true, false]));
        assert!(unsafe { GetForegroundWindow() }.0 as isize != top, "the keyboard went to it");
        _ = unsafe { PostThreadMessageW(thread, WM_QUIT, Default::default(), Default::default()) };
        window.join().unwrap();
        // Its window is gone: there are no keys, and the click is for Windows.
        assert!(!discord.turn(What::Sound, true) && discord.is_muted(What::Sound).is_none());
    }
}
