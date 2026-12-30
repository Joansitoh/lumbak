use super::*;
use lumbak_core::lumbi::Maker;
use std::cell::RefCell;

fn shared() -> Shared {
    Shared { over: AtomicBool::new(false), muted: AtomicBool::new(false), again: AtomicBool::new(false), talking: AtomicBool::new(false), sounds: AtomicBool::new(false), wakes: unsafe { CreateEventW(None, false, false, None) }.unwrap() }
}

fn hears(id: &str) -> Hears { Hears::of("", Maker::of(id)) }

/// Made-up sound that long, in ms, and that strong: with no microphone.
fn hum(s: &Session, ms: usize, strong: i16) -> Vec<i16> { (0..s.rate * ms / 1000).map(|n| if n % 40 < 20 { strong } else { -strong }).collect() }

/// The session goes through it, a hundredth of a second at a time.
fn goes(s: &mut Session, now: &mut Instant, ms: usize, strong: i16) {
    for part in hum(s, ms, strong).chunks(s.rate / 100) {
        s.hears(part, *now);
        s.goes(*now);
        *now += Duration::from_millis(10);
    }
}

fn told(words: &RefCell<Vec<Word>>) -> Vec<String> {
    words.borrow_mut().drain(..).filter_map(|w| Some(match w {
        Word::Talking => return None,
        Word::Ready => "ready".into(),
        Word::You { text, whole, clear } => format!("you {text}{} {}", if whole { "." } else { "" }, clear.is_some()),
        Word::It(text) => format!("it {text}"),
        Word::Call(call) => format!("call {}", call.name),
        Word::Interrupted => "interrupted".into(),
        Word::Turn => "turn".into(),
        _ => "other".into(),
    })).collect()
}

const ROOM: i16 = 20;
const VOICE: i16 = 6000;

/// Nothing goes while nobody speaks; what is said goes whole, with the moment before it was known, and then it is told that
/// it is over. What was said before the other side was there goes too.
#[test]
fn only_what_is_said_leaves_the_pc() {
    let (shared, words) = (shared(), RefCell::new(Vec::new()));
    let say = |w| words.borrow_mut().push(w);
    let (mut s, mut now) = (Session::new(hears("google"), &shared, &say), Instant::now());
    goes(&mut s, &mut now, 1500, ROOM);
    goes(&mut s, &mut now, 500, VOICE);
    assert!(s.out.is_empty() && s.said.len() > s.rate / 2 && shared.talking.load(SeqCst));
    s.message(r#"{"setupComplete":{}}"#, now).unwrap();
    assert!(!s.out.is_empty() && s.said.is_empty());
    goes(&mut s, &mut now, 1500, ROOM);
    assert!(!shared.talking.load(SeqCst) && s.out.last().unwrap().contains("audioStreamEnd"));
    s.out.clear();
    goes(&mut s, &mut now, 5000, ROOM);
    assert!(s.out.is_empty(), "a room with nobody");
    // (Long after, only that somebody is still there.)
    goes(&mut s, &mut now, 30_000, ROOM);
    assert_eq!(s.out.len(), 2);
    assert_eq!(told(&words), ["ready"]);
}

/// Its own voice, that comes back by the microphone, doesn't go; talked over it is quiet at once, and what still comes of
/// that answer isn't played. What is said over it is no clear word of the person's; after it, it is.
#[test]
fn talked_over_it_is_quiet() {
    let (shared, words) = (shared(), RefCell::new(Vec::new()));
    let say = |w| words.borrow_mut().push(w);
    let (mut s, mut now) = (Session::new(hears("openai"), &shared, &say), Instant::now());
    s.message(r#"{"type":"session.updated"}"#, now).unwrap();
    goes(&mut s, &mut now, 1500, ROOM);
    let voice = lumbak_core::lumbi::wire::base64(&hum(&s, 4000, 5000).iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
    let sound = format!(r#"{{"type":"response.output_audio.delta","item_id":"one","delta":"{voice}"}}"#);
    s.message(r#"{"type":"response.created"}"#, now).unwrap();
    s.message(&sound, now).unwrap();
    // (As if it sounded, with no device.)
    goes(&mut s, &mut now, 2000, 900);
    assert!(s.out.is_empty() && shared.sounds.load(SeqCst) && !s.speaker.queue.is_empty());
    goes(&mut s, &mut now, 300, 25_000);
    assert!(s.speaker.queue.is_empty() && s.drops && s.out[0].contains("conversation.item.truncate"));
    s.message(&sound, now).unwrap();
    assert!(s.speaker.queue.is_empty());
    s.message(r#"{"type":"conversation.item.input_audio_transcription.completed","transcript":"sí"}"#, now).unwrap();
    s.message(r#"{"type":"input_audio_buffer.speech_started"}"#, now).unwrap();
    goes(&mut s, &mut now, 2000, ROOM);
    assert!(!shared.sounds.load(SeqCst));
    goes(&mut s, &mut now, 300, VOICE);
    s.message(r#"{"type":"conversation.item.input_audio_transcription.completed","transcript":"sí"}"#, now).unwrap();
    assert_eq!(told(&words), ["ready", "interrupted", "you sí. false", "interrupted", "you sí. true"]);
}

/// From who doesn't say when a turn is whole: once the person is quiet, and no more words come.
#[test]
fn a_turn_is_whole_after_a_silence() {
    let (shared, words) = (shared(), RefCell::new(Vec::new()));
    let say = |w| words.borrow_mut().push(w);
    let (mut s, mut now) = (Session::new(hears("google"), &shared, &say), Instant::now());
    s.message(r#"{"setupComplete":{}}"#, now).unwrap();
    goes(&mut s, &mut now, 1500, ROOM);
    goes(&mut s, &mut now, 800, VOICE);
    s.message(r#"{"serverContent":{"inputTranscription":{"text":"sube"}}}"#, now).unwrap();
    goes(&mut s, &mut now, 900, VOICE);
    assert_eq!(told(&words), ["ready", "you sube true"], "still talking");
    s.message(r#"{"serverContent":{"inputTranscription":{"text":" el volumen"}}}"#, now).unwrap();
    goes(&mut s, &mut now, 2000, ROOM);
    assert_eq!(told(&words), ["you sube el volumen true", "you sube el volumen. true"]);
}

/// With who only writes it down it is cut by its silences, and a cough is no sentence.
#[test]
fn what_is_said_is_cut_by_silences() {
    let (shared, say) = (shared(), |_| ());
    let (mut s, mut now) = (Session::new(hears("venice"), &shared, &say), Instant::now());
    goes(&mut s, &mut now, 1500, ROOM);
    for long in [900, 100, 900] {
        goes(&mut s, &mut now, long, VOICE);
        goes(&mut s, &mut now, 1000, ROOM);
    }
    assert_eq!(s.lines.len(), 2);
    assert!(s.lines.iter().all(|(l, clear)| (s.rate * 3 / 2..s.rate * 2).contains(&l.len()) && clear.is_some()));
    s.lines.clear();
    // (Nobody talks for ever: and if they do, it goes in parts.)
    goes(&mut s, &mut now, 1000, VOICE);
    s.deaf();
    assert!(s.said.is_empty() && !shared.talking.load(SeqCst) && s.lines.is_empty(), "muted, what was being said is nothing");
}

#[test]
fn why_it_closed_is_told() {
    assert_eq!(["api key not valid. please pass a valid api key.", "you exceeded your current quota", "models/x is not found", "insufficient credit", ""].map(closed), [Trouble::BadKey, Trouble::Busy, Trouble::NoModel, Trouble::NoCredit, Trouble::Offline]);
}

/// With no key nothing is asked for: no request is made.
#[test]
fn without_a_key_nothing_goes() {
    let scribe = Scribe::of("openai").unwrap();
    assert!(write_down(scribe, &[0; 100], true, None, &|| false) == Err(Trouble::NoKey));
    assert!(write_down(scribe, &[0; 100], true, Some("made-up".into()), &|| false) == Err(Trouble::Offline));
}
