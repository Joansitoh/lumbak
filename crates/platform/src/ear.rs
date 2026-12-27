//! What is said to Lumbi, heard with the recogniser that comes with Windows (SAPI 5.4), in this process: no sound leaves the
//! PC, and none is kept. The microphone is open for as long as there is an [`Ear`], which is only made while it is wanted:
//! with it go its thread, the recogniser and the microphone.
//!
//! It listens for whole phrases (`lumbak_core::lumbi::spoken`), which are quick and seldom mistaken, and only after it was
//! called for anything else that is dictated.
use lumbak_core::lumbi::{Action, parse, spoken::{ENGLISH, SPANISH, Spoken}};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::SeqCst};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Speech::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects, WaitForSingleObject};
use windows::core::{HSTRING, IUnknown, Interface, PCWSTR, PWSTR, Result, w};

/// What is listened for, together. Nothing: the ear closes.
pub const WAKE: u8 = 1;
pub const STOP: u8 = 2;
pub const ORDER: u8 = 4;

/// (With no `Debug`: it has what was said.)
pub enum Heard {
    /// The microphone is open: the one chosen, or (`true`) Windows' default one because that one isn't there.
    Open(bool),
    /// While an order is listened for, somebody began to talk, or stopped: [`talking`] says which.
    Talking,
    /// The wake phrase, with nothing after it.
    Wake,
    Stop,
    Order(String),
    /// Something it isn't sure of: for the person to say if it was that.
    Maybe(String),
    /// Something was said, and there is no telling what.
    Unclear,
    /// There is no microphone, or it can't be used.
    Deaf,
}

/// `again`: a device came or went, so the one that is heard may be another.
struct Shared { wants: AtomicU8, again: AtomicBool, changed: HANDLE }

/// The ear there is, for who tells that the devices changed; and whether somebody is talking to it.
static NOW: Mutex<Weak<Shared>> = Mutex::new(Weak::new());
static TALKING: AtomicBool = AtomicBool::new(false);

/// Somebody is talking right now, while an order is listened for. (Told of by `tell`, at once: nobody has to ask again and again.)
pub fn talking() -> bool { TALKING.load(SeqCst) }

/// Windows has other sound devices than before, or another default. From any thread, and it waits for nothing.
pub(crate) fn again() {
    let Some(shared) = NOW.lock().unwrap_or_else(PoisonError::into_inner).upgrade() else { return };
    shared.again.store(true, SeqCst);
    _ = unsafe { SetEvent(shared.changed) };
}

/// What is heard: what the recogniser is given, which microphone it is, and whether it is there because the one chosen isn't.
struct Sound { input: IUnknown, of: String, instead: bool }

/// The microphone with that id, as Windows' audio devices have it; Windows' default one if it is none, isn't there or
/// `default` says so. It isn't opened yet.
fn microphone(chosen: &str, default: bool) -> Result<Sound> {
    // (The recogniser has them by names of its own, which end in that id.)
    let id = |token: &ISpObjectToken| unsafe {
        let text = token.GetId().ok()?;
        let id = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast()));
        id
    };
    let own = if chosen.is_empty() || default { None } else { tokens(SPCAT_AUDIOIN).into_iter().find(|t| id(t).is_some_and(|id| id.to_lowercase().ends_with(&chosen.to_lowercase()))) };
    match own {
        Some(token) => Ok(Sound { input: token.cast()?, of: chosen.into(), instead: false }),
        None => Ok(Sound {
            input: unsafe { CoCreateInstance(&SpMMAudioIn, None, CLSCTX_ALL)? },
            of: crate::outputs::microphones().into_iter().find(|m| m.is_default).map_or(String::new(), |m| m.id), instead: !chosen.is_empty(),
        }),
    }
}

// (An event is of the whole process.)
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

impl Drop for Shared {
    fn drop(&mut self) { _ = unsafe { CloseHandle(self.changed) }; }
}

pub struct Ear { shared: Arc<Shared>, words: Receiver<Heard> }

impl Drop for Ear {
    fn drop(&mut self) { self.listen(0); }
}

impl Ear {
    /// `chosen`: the microphone's id (`outputs::microphones`), or none for Windows' default one. `tell` is called on another
    /// thread as something is heard, and only has to leave word. None: no recogniser for that language.
    pub fn new(spanish: bool, wants: u8, chosen: String, apps: impl FnOnce() -> Vec<String> + Send + 'static, tell: impl Fn() + Send + 'static) -> Option<Self> {
        crate::status::com();
        recogniser(spanish)?;
        Self::on(spanish, wants, apps, tell, move |default| microphone(&chosen, default))
    }

    fn on(spanish: bool, wants: u8, apps: impl FnOnce() -> Vec<String> + Send + 'static, tell: impl Fn() + Send + 'static, sound: impl Fn(bool) -> Result<Sound> + Send + 'static) -> Option<Self> {
        let shared = Arc::new(Shared { wants: AtomicU8::new(wants), again: AtomicBool::new(false), changed: unsafe { CreateEventW(None, false, false, None) }.ok()? });
        *NOW.lock().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(&shared);
        let (send, words) = mpsc::channel();
        let of = shared.clone();
        std::thread::Builder::new().name("ear".into()).spawn(move || {
            let say = |heard| if send.send(heard).is_ok() { tell() };
            let apps = apps();
            while hear(&of, spanish, &apps, &sound, &say).is_err() && of.wants.load(SeqCst) != 0 {
                say(Heard::Deaf);
                TALKING.store(false, SeqCst);
                // (None, or somebody else's: for the wake phrase it is tried again now and then, and as soon as one comes.)
                if of.wants.load(SeqCst) & WAKE == 0 { break }
                unsafe { WaitForSingleObject(of.changed, 30_000) };
            }
            TALKING.store(false, SeqCst);
        }).ok()?;
        Some(Self { shared, words })
    }

    pub fn listen(&self, wants: u8) {
        if self.shared.wants.swap(wants, SeqCst) != wants { _ = unsafe { SetEvent(self.shared.changed) }; }
    }

    pub fn heard(&self) -> Option<Heard> { self.words.try_recv().ok() }
}

/// Windows can hear that language.
pub fn knows(spanish: bool) -> bool {
    crate::status::com();
    recogniser(spanish).is_some()
}

/// The first one there is for that language, whatever its country.
fn recogniser(spanish: bool) -> Option<ISpObjectToken> { token(SPCAT_RECOGNIZERS, spanish) }

/// All that Windows' speech has of a kind.
fn tokens(category: PCWSTR) -> Vec<ISpObjectToken> {
    let all = || unsafe {
        let all: ISpObjectTokenCategory = CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_ALL)?;
        all.SetId(category, false)?;
        let (all, mut count) = (all.EnumTokens(PCWSTR::null(), PCWSTR::null())?, 0);
        all.GetCount(&mut count)?;
        Ok::<_, windows::core::Error>((0..count).filter_map(|n| all.Item(n).ok()).collect())
    };
    all().unwrap_or_default()
}

fn token(category: PCWSTR, spanish: bool) -> Option<ISpObjectToken> {
    tokens(category).into_iter().find(|one| unsafe {
        let Some(text) = one.OpenKey(w!("Attributes")).ok().and_then(|k| k.GetStringValue(w!("Language")).ok()) else { return false };
        let languages = text.to_string().unwrap_or_default();
        CoTaskMemFree(Some(text.0.cast()));
        // (The low ten bits are the language, and the rest its country.)
        languages.split(';').any(|l| u16::from_str_radix(l.trim(), 16).is_ok_and(|l| l & 0x3ff == if spanish { 0x0a } else { 0x09 }))
    })
}

/// The rules, by their number.
const WOKEN: u32 = 1;
const STOPS: u32 = 2;
const ORDERS: u32 = 3;
/// Called and told at once.
const BOTH: u32 = 4;
const FIGURES: u32 = 5;
const NAMES: u32 = 6;
/// Any word that is dictated, inside a rule.
const DICTATED: SPSTATEHANDLE = SPSTATEHANDLE(-2isize as _);

struct Rules<'a>(&'a ISpRecoGrammar);

impl Rules<'_> {
    fn rule(&self, id: u32, top: bool) -> Result<SPSTATEHANDLE> {
        let mut start = SPSTATEHANDLE::default();
        let kind = if top { SPRAF_TopLevel.0 } else { 0 } | SPRAF_Dynamic.0;
        unsafe { self.0.GetRule(PCWSTR::null(), id, kind as u32, true, &mut start)? };
        Ok(start)
    }

    fn state(&self, of: SPSTATEHANDLE) -> Result<SPSTATEHANDLE> {
        let mut next = SPSTATEHANDLE::default();
        unsafe { self.0.CreateNewState(of, &mut next)? };
        Ok(next)
    }

    fn words(&self, from: SPSTATEHANDLE, to: SPSTATEHANDLE, words: &str) -> Result<()> {
        unsafe { self.0.AddWordTransition(from, to, &HSTRING::from(words), w!(" "), SPWT_LEXICAL, 1.0, null()) }
    }

    fn part(&self, from: SPSTATEHANDLE, to: SPSTATEHANDLE, rule: SPSTATEHANDLE) -> Result<()> {
        unsafe { self.0.AddRuleTransition(from, to, rule, 1.0, null()) }
    }

    fn all(&self, spoken: &Spoken, apps: &[String]) -> Result<()> {
        let end = SPSTATEHANDLE::default();
        let (figures, names, orders) = (self.rule(FIGURES, false)?, self.rule(NAMES, false)?, self.rule(ORDERS, true)?);
        spoken.figures().try_for_each(|n| self.words(figures, end, &n))?;
        // (One that can't be said is left out, and none of the others with it.)
        let named = apps.iter().filter(|name| self.words(names, end, name).is_ok()).count();
        let (woken, stops, both) = (self.rule(WOKEN, true)?, self.rule(STOPS, true)?, self.rule(BOTH, true)?);
        let called = self.state(both)?;
        for wake in spoken.wake {
            self.words(woken, end, wake)?;
            self.words(both, called, wake)?;
        }
        self.part(called, end, orders)?;
        spoken.stop.iter().try_for_each(|stop| self.words(stops, end, stop))?;
        for order in spoken.orders {
            let Some(at) = order.find(['#', '*', '~']) else { self.words(orders, end, order)?; continue };
            if order.as_bytes()[at] == b'*' && named == 0 { continue }
            let (mut from, after) = (self.state(orders)?, order[at + 1..].trim());
            self.words(orders, from, order[..at].trim())?;
            let to = if after.is_empty() { end } else { self.state(orders)? };
            match order.as_bytes()[at] {
                b'#' => self.part(from, to, figures)?,
                b'*' => self.part(from, to, names)?,
                _ => {
                    // One word, or some more.
                    for _ in 0..7 {
                        self.part(from, end, DICTATED)?;
                        let next = self.state(orders)?;
                        self.part(from, next, DICTATED)?;
                        from = next;
                    }
                    self.part(from, end, DICTATED)?;
                }
            }
            if !after.is_empty() { self.words(to, end, after)?; }
        }
        unsafe { self.0.Commit(0) }
    }
}

/// One that ends before this wasn't any good: it isn't opened again at once.
const GOOD: Duration = Duration::from_secs(2);

fn hear(shared: &Shared, spanish: bool, apps: &[String], sound: impl Fn(bool) -> Result<Sound>, say: &dyn Fn(Heard)) -> Result<()> {
    crate::status::com();
    let none = || windows::core::Error::from(windows::Win32::Foundation::E_FAIL);
    unsafe {
        let engine: ISpRecognizer = CoCreateInstance(&SpInprocRecognizer, None, CLSCTX_ALL)?;
        engine.SetRecognizer(&recogniser(spanish).ok_or_else(none)?)?;
        // (It learns nothing of who speaks. Only this one: it is of this recogniser, and the other setting is of the whole PC.)
        _ = engine.SetPropertyNum(w!("AdaptationOn"), 0);
        let context = engine.CreateRecoContext()?;
        _ = context.SetAudioOptions(SPAO_NONE, null(), null());
        context.SetNotifyWin32Event()?;
        let wanted = [SPEI_RECOGNITION, SPEI_HYPOTHESIS, SPEI_FALSE_RECOGNITION, SPEI_END_SR_STREAM, SPEI_SOUND_START, SPEI_SOUND_END].iter().fold(1u64 << 30 | 1 << 33, |all, e| all | 1 << e.0);
        context.SetInterest(wanted, wanted)?;
        let grammar = context.CreateGrammar(1)?;
        Rules(&grammar).all(if spanish { &SPANISH } else { &ENGLISH }, apps)?;
        // (Of which microphone, and since when.)
        let (mut dictation, mut open, mut on) = (false, None::<(String, Instant)>, 0);
        let start = |s: &Sound| { engine.SetInput(&s.input, true)?; engine.SetRecoState(SPRST_ACTIVE) };
        let talks = |on: bool| if TALKING.swap(on, SeqCst) != on { say(Heard::Talking) };
        let events = [context.GetNotifyEventHandle(), shared.changed];
        loop {
            let wants = shared.wants.load(SeqCst);
            if wants == 0 { return Ok(()) }
            if wants != on {
                if wants & ORDER != 0 && !dictation { dictation = grammar.LoadDictation(PCWSTR::null(), SPLO_STATIC).is_ok(); }
                let state = |of| if wants & of != 0 { SPRS_ACTIVE } else { SPRS_INACTIVE };
                grammar.SetRuleIdState(WOKEN, state(WAKE))?;
                grammar.SetRuleIdState(BOTH, state(WAKE))?;
                grammar.SetRuleIdState(STOPS, state(STOP | ORDER))?;
                grammar.SetRuleIdState(ORDERS, state(ORDER))?;
                // (How long a silence, in ms, says that "para" was all of it: next to none with something to stop.)
                _ = engine.SetPropertyNum(w!("ComplexResponseSpeed"), if wants & STOP != 0 { 160 } else { 500 });
                if dictation { _ = grammar.SetDictationState(state(ORDER)); }
                if wants & ORDER == 0 { talks(false); }
                on = wants;
            }
            if shared.again.swap(false, SeqCst) && open.as_ref().is_some_and(|(of, _)| sound(false).is_ok_and(|s| s.of != *of)) {
                // (The one chosen is back, or Windows' default is another.)
                engine.SetRecoState(SPRST_INACTIVE)?;
                open = None;
            }
            if open.is_none() {
                // (Last: until everything is ready nothing is listened to.)
                let mut from = sound(false)?;
                if let Err(why) = start(&from) {
                    from = sound(true)?;
                    if !from.instead { return Err(why) }
                    start(&from)?;
                }
                open = Some((from.of, Instant::now()));
                say(Heard::Open(from.instead));
            }
            WaitForMultipleObjects(&events, false, INFINITE);
            let mut gone = false;
            loop {
                let (mut event, mut got) = (SPEVENT::default(), 0);
                if context.GetEvents(1, &mut event, &mut got).is_err() || got == 0 { break }
                let (kind, with) = (SPEVENTENUM(event._bitfield & 0xffff), event._bitfield >> 16);
                // (What comes with it is ours to let go of.)
                let result = (with == SPET_LPARAM_IS_OBJECT.0 && event.lParam.0 != 0).then(|| ISpRecoResult::from_raw(event.lParam.0 as _));
                let wants = shared.wants.load(SeqCst);
                if wants == 0 { return Ok(()) }
                match kind {
                    // While something is done, half a word is enough to stop it.
                    // (And no less: "no" is how many other things begin.)
                    SPEI_HYPOTHESIS => if wants & STOP != 0 && result.is_some_and(|r| read(&r).is_some_and(|p| p.rule == STOPS && p.sure && stops(&p.text))) { say(Heard::Stop); },
                    SPEI_RECOGNITION => {
                        let Some(phrase) = result.and_then(|r| read(&r)) else { continue };
                        match phrase.rule {
                            WOKEN if phrase.sure => say(Heard::Wake),
                            // (An order it is sure of makes up for a name nobody said, in the sum: the name alone has to be sure.)
                            BOTH if phrase.sure && phrase.called > 0.5 => say(Heard::Order(phrase.text.split_once("lumbi ").map_or(String::new(), |t| t.1.into()))),
                            STOPS if phrase.sure => say(Heard::Order(phrase.text)),
                            ORDERS | 0 => say(if phrase.sure { Heard::Order(phrase.text) } else { Heard::Maybe(phrase.text) }),
                            _ => {}
                        }
                    }
                    SPEI_FALSE_RECOGNITION if wants & ORDER != 0 => say(Heard::Unclear),
                    SPEI_SOUND_START | SPEI_SOUND_END => talks(kind == SPEI_SOUND_START && wants & ORDER != 0),
                    SPEI_END_SR_STREAM => gone = true,
                    _ => {}
                }
            }
            if gone && open.as_ref().is_some_and(|(_, since)| since.elapsed() < GOOD) { return Err(none()) }
            // (The microphone went: with another one, if there is.)
            if gone {
                _ = engine.SetRecoState(SPRST_INACTIVE);
                open = None;
            }
        }
    }
}

/// `called`: how sure it is of the wake phrase alone, whatever comes after it.
struct Phrase { rule: u32, sure: bool, called: f32, text: String }

fn stops(text: &str) -> bool { matches!(parse(text), Some(Action::Stop | Action::Listen)) }

fn read(result: &ISpRecoResult) -> Option<Phrase> {
    unsafe {
        let phrase = result.GetPhrase().ok()?;
        let (rule, confidence) = ((*phrase).Base.Rule.ulId, (*phrase).Base.Rule.Confidence);
        let words = if (*phrase).Base.pElements.is_null() { 0 } else { (*phrase).Base.Rule.ulCountOfElements.min(2) as usize };
        let called = (0..words).map(|n| (*(*phrase).Base.pElements.add(n)).SREngineConfidence).fold(1.0, f32::min);
        CoTaskMemFree(Some(phrase.cast()));
        let mut text = PWSTR(null_mut());
        result.GetText(u32::MAX, u32::MAX, true, &mut text, None).ok()?;
        let said = text.to_string().unwrap_or_default();
        CoTaskMemFree(Some(text.0.cast()));
        Some(Phrase { rule, sure: confidence >= 0, called, text: said })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Media::Audio::{WAVE_FORMAT_PCM, WAVEFORMATEX};
    use windows::Win32::System::Com::{IStream, STREAM_SEEK_SET};
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::GetCurrentProcess;
    use windows::Win32::UI::Shell::SHCreateMemStream;

    fn memory() -> f64 {
        let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
        _ = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &raw mut m as *mut PROCESS_MEMORY_COUNTERS, size_of_val(&m) as u32) };
        m.PrivateUsage as f64 / 1048576.0
    }

    /// Those words said by Windows' own voice into memory: nothing sounds, and no microphone is opened.
    fn spoken(text: &str) -> Result<IUnknown> {
        const PCM: windows::core::GUID = windows::core::GUID::from_u128(0xc31adbae_527f_4ff5_a230_f62bb61ff70c);
        let format = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: 16000, nAvgBytesPerSec: 32000, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
        unsafe {
            let memory: IStream = SHCreateMemStream(None).unwrap();
            let stream: ISpStream = CoCreateInstance(&SpStream, None, CLSCTX_ALL)?;
            stream.SetBaseStream(&memory, &PCM, &format)?;
            let voice: ISpVoice = CoCreateInstance(&SpVoice, None, CLSCTX_ALL)?;
            voice.SetVoice(&token(SPCAT_VOICES, true).unwrap())?;
            voice.SetOutput(&stream, false)?;
            voice.Speak(&HSTRING::from(format!("<silence msec='400'/>{text}<silence msec='900'/>")), SPF_IS_XML.0 as u32, None)?;
            stream.Seek(0, STREAM_SEEK_SET, None)?;
            stream.cast()
        }
    }

    /// What it hears of a made-up voice, and what it costs. By hand: it needs Windows' Spanish recogniser and voice.
    #[test]
    #[ignore = "needs Windows' Spanish recogniser and voice"]
    fn it_hears_what_is_said() {
        crate::status::com();
        println!("before: {:.1} MB", memory());
        for (said, wants, hears) in [
            ("oye lumbi", WAKE, "wake"), ("oye lumbi abre paint", WAKE, "abre Paint"), ("oye lumbi, volumen al cuarenta", WAKE, "volumen al cuarenta"),
            ("oye luis ven aquí", WAKE, ""), ("ayer hablé con el médico y me dijo que todo iba bien", WAKE, ""), ("hoy el lunes viene mi hermana a comer", WAKE, ""), ("prueba volumen cuarenta", WAKE, ""),
            ("para", STOP, "para"), ("no no para, vamos a hacer otra cosa", STOP, "no no para, vamos a hacer otra cosa"), ("no no para, vamos a hacer otra cosa", ORDER, "no no para vamos a hacer otra cosa"),
            ("pero qué cosa tan parecida", STOP, ""), ("no sé qué decirte", STOP, ""),
            ("sube el volumen", ORDER, "sube el volumen"), ("pon el volumen al treinta y cinco", ORDER, "pon el volumen al treinta y cinco"), ("abre el bloc de notas", ORDER, "abre Bloc de notas"),
            ("busca recetas de tortilla de patatas", ORDER, "recetas de tortilla de patatas"), ("pon un temporizador de diez minutos", ORDER, "pon un temporizador de diez minutos"),
        ] {
            let begun = Instant::now();
            let apps = || ["Paint", "Spotify", "Google Chrome", "Bloc de notas", "Visual Studio Code", "Discord", "Calculadora"].map(String::from).to_vec();
            // (Once: then there is no other to go on with.)
            let used = AtomicBool::new(false);
            let ear = Ear::on(true, wants, apps, || {}, move |_| if used.swap(true, SeqCst) { Err(windows::core::Error::empty()) } else { Ok(Sound { input: spoken(said)?, of: String::new(), instead: false }) }).unwrap();
            let (mut all, mut open, mut most) = (Vec::new(), 0, 0.0f64);
            while let Ok(heard) = ear.words.recv() {
                most = most.max(memory());
                match heard {
                    Heard::Open(_) => open = begun.elapsed().as_millis(),
                    Heard::Talking => {}
                    Heard::Wake => all.push("wake".to_string()),
                    Heard::Stop => assert!(wants & STOP != 0 && !hears.is_empty(), "{said}"),
                    Heard::Order(s) | Heard::Maybe(s) => all.push(s),
                    Heard::Unclear => all.push("?".into()),
                    Heard::Deaf => break, // (the end of what was said)
                }
            }
            println!("{said:?} -> {all:?} (ready in {open} ms, {most:.0} MB)");
            assert!(if hears.is_empty() { all.is_empty() } else { all.join(", ").ends_with(hears) && all.len() < 3 }, "{said}: {all:?}");
        }
        println!("after: {:.1} MB", memory());
    }
}
