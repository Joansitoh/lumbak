//! Windows' newer recogniser and its newer voices, by WinRT: what is dictated to it, and what is read aloud. To dictate it wants
//! "Online speech recognition" on in Windows' privacy settings, which only the person turns on: what is said goes to
//! Microsoft then. It hears by Windows' own default microphone, and there is no telling it another.
use std::time::Duration;
use windows::Foundation::TypedEventHandler;
use windows::Globalization::Language;
use windows::Media::SpeechRecognition::{
    SpeechContinuousRecognitionMode, SpeechRecognitionConfidence, SpeechRecognitionResultStatus, SpeechRecognitionScenario, SpeechRecognitionTopicConstraint, SpeechRecognizer, SpeechRecognizerState, SpeechRecognizerStateChangedEventArgs,
};
use windows::Media::SpeechSynthesis::SpeechSynthesizer;
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::{HSTRING, Result, w};

/// The most of a text that is read aloud, as it is sound, in bytes.
const MOST: u64 = 16 << 20;

pub enum Said {
    /// What it seems to be, so far.
    So(String),
    Whole(String),
    /// Something, and there is no telling what.
    Unclear,
    /// There is some sound: it is listening, whatever comes of it.
    Sound,
    /// It hears no more.
    Over,
}

/// The person lets Windows' speech recognition go online.
pub fn allowed() -> bool {
    let (mut on, mut size) = (0u32, 4u32);
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy"), w!("HasAccepted"), RRF_RT_REG_DWORD, None, Some((&raw mut on).cast()), Some(&mut size))
    }.is_ok() && on == 1
}

/// The language it can hear, as Windows calls it, if there is one: the PC's own country first.
fn language(spanish: bool) -> Option<Language> {
    let two = if spanish { "es" } else { "en" };
    let of = |l: &Language| l.LanguageTag().is_ok_and(|t| t.to_string().starts_with(two));
    SpeechRecognizer::SystemSpeechLanguage().ok().filter(of).or_else(|| SpeechRecognizer::SupportedTopicLanguages().ok()?.into_iter().find(of))
}

pub fn knows(spanish: bool) -> bool {
    crate::status::com();
    language(spanish).is_some()
}

pub struct Dictation(SpeechRecognizer);

impl Drop for Dictation {
    /// (Closing it is the end of what it hears; told to stop first, it would still say what it had.)
    fn drop(&mut self) {
        _ = self.0.ContinuousRecognitionSession().and_then(|s| s.CancelAsync());
        _ = self.0.Close();
    }
}

impl Dictation {
    /// It takes a while. `say` is called from threads of Windows'.
    pub fn new(spanish: bool, say: impl Fn(Said) + Clone + Send + 'static) -> Result<Self> {
        crate::status::com();
        let none = || windows::core::Error::from(windows::Win32::Foundation::E_FAIL);
        let it = Self(SpeechRecognizer::Create(&language(spanish).ok_or_else(none)?)?);
        it.0.Constraints()?.Append(&SpeechRecognitionTopicConstraint::Create(SpeechRecognitionScenario::Dictation, &HSTRING::new())?)?;
        if it.0.CompileConstraintsAsync()?.join()?.Status()? != SpeechRecognitionResultStatus::Success { return Err(none()) }
        let session = it.0.ContinuousRecognitionSession()?;
        // (It is ours to say when nobody has said anything for a while.)
        session.SetAutoStopSilenceTimeout(Duration::from_secs(600).into())?;
        let (so, whole, sound, over) = (say.clone(), say.clone(), say.clone(), say);
        it.0.StateChanged(&TypedEventHandler::new(move |_, e: windows::core::Ref<'_, SpeechRecognizerStateChangedEventArgs>| {
            if !matches!(e.ok()?.State()?, SpeechRecognizerState::Idle | SpeechRecognizerState::Capturing) { sound(Said::Sound); }
            Ok(())
        }))?;
        it.0.HypothesisGenerated(&TypedEventHandler::new(move |_, e: windows::core::Ref<'_, windows::Media::SpeechRecognition::SpeechRecognitionHypothesisGeneratedEventArgs>| {
            so(Said::So(e.ok()?.Hypothesis()?.Text()?.to_string()));
            Ok(())
        }))?;
        session.ResultGenerated(&TypedEventHandler::new(move |_, e: windows::core::Ref<'_, windows::Media::SpeechRecognition::SpeechContinuousRecognitionResultGeneratedEventArgs>| {
            let result = e.ok()?.Result()?;
            let text = result.Text()?.to_string();
            whole(if text.is_empty() || result.Confidence()? == SpeechRecognitionConfidence::Rejected { Said::Unclear } else { Said::Whole(text) });
            Ok(())
        }))?;
        session.Completed(&TypedEventHandler::new(move |_, _| { over(Said::Over); Ok(()) }))?;
        session.StartWithModeAsync(SpeechContinuousRecognitionMode::Default)?.join()?;
        Ok(it)
    }
}

/// That, read aloud by a voice of Windows': its samples and at how many a second. It takes a while.
pub fn aloud(text: &str, spanish: bool) -> Option<(u32, Vec<i16>)> {
    crate::status::com();
    let read = || -> Result<Vec<u8>> {
        let voice = SpeechSynthesizer::new()?;
        let two = if spanish { "es" } else { "en" };
        let speaks = |v: &windows::Media::SpeechSynthesis::VoiceInformation| v.Language().is_ok_and(|l| l.to_string().starts_with(two));
        // (The one Windows has set, if it speaks this language.)
        if !voice.Voice().is_ok_and(|v| speaks(&v)) && let Some(other) = SpeechSynthesizer::AllVoices()?.into_iter().find(speaks) { voice.SetVoice(&other)?; }
        let stream = voice.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.join()?;
        let size = stream.Size()?.min(MOST) as u32;
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
        reader.LoadAsync(size)?.join()?;
        let mut all = vec![0; reader.UnconsumedBufferLength()? as usize];
        reader.ReadBytes(&mut all)?;
        Ok(all)
    };
    lumbak_core::lumbi::live::unwav(&read().ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It makes sound in memory and plays none, with a voice of this PC's: only when it is asked for by name.
    #[test]
    #[ignore = "of this PC's voices"]
    fn a_text_is_read_aloud_into_memory() {
        for (text, spanish) in [("Hola, ya está abierto.", true), ("Hello, it is open.", false)] {
            let since = std::time::Instant::now();
            let (rate, samples) = aloud(text, spanish).unwrap();
            println!("{text}: {rate} Hz, {} ms, in {:?}; hears it: {}, allowed: {}", samples.len() * 1000 / rate as usize, since.elapsed(), knows(spanish), allowed());
            assert!(samples.len() > rate as usize / 2 && lumbak_core::lumbi::live::loud(&samples) > -50.0);
        }
    }
}
