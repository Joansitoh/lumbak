//! Windows' newer voices, by WinRT: what is read aloud.
use windows::Media::SpeechSynthesis::SpeechSynthesizer;
use windows::Storage::Streams::DataReader;
use windows::core::{HSTRING, Result};

/// The most of a text that is read aloud, as it is sound, in bytes.
const MOST: u64 = 16 << 20;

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
            println!("{text}: {rate} Hz, {} ms, in {:?}", samples.len() * 1000 / rate as usize, since.elapsed());
            assert!(samples.len() > rate as usize / 2 && lumbak_core::lumbi::live::loud(&samples) > -50.0);
        }
    }
}
