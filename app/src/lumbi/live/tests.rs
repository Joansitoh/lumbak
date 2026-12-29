use super::*;

fn talking(whole: bool) -> Lumbi {
    let mut l = Lumbi::new(false, false);
    l.enabled = true;
    (l.live, l.hears) = (Some(Live::new(By::Nobody { talks: false, sounds: false }, whole)), true);
    l.awaits();
    l.said(Word::Ready, &Apps::default());
    l
}

fn says(l: &mut Lumbi, text: &str, whole: bool, clear: Option<Instant>) {
    l.said(Word::You { text: text.into(), whole, clear }, &Apps::default());
    l.lives();
}

/// It asks for that; and the loop goes round.
fn calls(l: &mut Lumbi, id: &str, name: &str, args: &str) {
    l.said(Word::Call(Call { id: id.into(), name: name.into(), args: args.into() }), &Apps::default());
    goes(l);
}

fn goes(l: &mut Lumbi) {
    l.pumps(&Apps::default());
    l.lives();
}

const CLOSE: &str = r#"{"text":"close paint"}"#;
const DOWN: &str = r#"{"text":"volume down"}"#;

/// No sound goes to a provider before the person said yes to that one, by hand: nothing said is a yes to it, and nothing is
/// open meanwhile. Once it is said it isn't asked again, nor of another.
#[test]
fn who_hears_is_asked_about_first() {
    let mut l = Lumbi::new(false, false);
    l.chosen = Maker::of("google").map(|m| (m, String::new(), String::new()));
    l.converse(Some("hola".into()));
    assert!(l.live.is_none() && l.asks_leave() && !l.question() && l.task.phase() == Phase::Asking);
    assert!(l.answer.contains("Google") && l.answer.contains(say("improve", "mejorar")));
    l.sentence("sí", Some(Instant::now()), &Apps::default());
    assert!(l.live.is_none() && l.lent.is_empty());
    // No is no: nothing of it is left.
    l.quit();
    assert!(!l.asks_leave() && !l.lends() && l.live.is_none());

    l.converse(Some("hola".into()));
    assert!(l.lends() && l.live.is_some());
    let mut chosen = Settings::default();
    assert!(l.settles(&mut chosen) && chosen.lumbi_lent == "google");
    l.quit();
    l.converse(None);
    assert!(l.live.is_some() && !l.asks_leave());
    // (Another one is another yes; and Windows needs none of ours.)
    l.hears_by = "openai".into();
    l.converse(None);
    assert!(l.live.is_none() && l.asks_leave() && !l.answer.contains(say("improve", "mejorar")));
    l.hears_by = core::WINDOWS.into();
    l.converse(None);
    assert!(l.live.is_some());
}

/// A yes by voice is one the person began to say once the question was there and with Lumbi quiet: not what the model says,
/// nor what may be Lumbi's own voice, nor a yes to something before. With either kind of brain.
#[test]
fn a_yes_by_voice_is_the_persons_and_to_that_question() {
    for whole in [true, false] {
        let mut l = talking(whole);
        let before = Instant::now();
        if whole { calls(&mut l, "1", "order", CLOSE); } else { says(&mut l, "cierra paint", true, Some(before)); }
        assert_eq!(l.task.phase(), Phase::Asking, "{whole}");
        assert!(!l.live.as_ref().unwrap().read(), "a click on what was there before isn't a yes");
        l.said(Word::It("Yes. Sí, adelante.".into()), &Apps::default());
        says(&mut l, "sí", true, None);
        says(&mut l, "sí", true, Some(before));
        says(&mut l, "sí", false, Some(Instant::now()));
        assert_eq!(l.task.phase(), Phase::Asking, "{whole}");
        says(&mut l, "sí, adelante", true, Some(Instant::now()));
        assert_eq!(l.task.phase(), Phase::Acting, "{whole}");
        // Another question isn't answered by that.
        if whole {
            l.step_went(Done::Yes, &Apps::default());
            goes(&mut l);
            calls(&mut l, "2", "order", CLOSE);
            assert_eq!(l.task.phase(), Phase::Asking);
            says(&mut l, "no", true, Some(Instant::now()));
            goes(&mut l);
            assert!(l.live.is_some() && l.task.phase() == Phase::Thinking, "it is told, and goes on");
        }
    }
}

/// “Stop” stops what is being done, as soon as it is half heard, and the conversation goes on; with nothing going on it ends
/// it, unless it was only for its voice to stop. “Goodbye” ends it always. And when it ends nothing hears.
#[test]
fn stop_and_goodbye() {
    for whole in [true, false] {
        let mut l = talking(whole);
        if whole { calls(&mut l, "1", "order", DOWN); } else { says(&mut l, "baja el volumen", true, Some(Instant::now())); }
        assert_eq!(l.task.phase(), Phase::Acting, "{whole}");
        let ticket = l.ticket.clone().unwrap();
        says(&mut l, "para", false, Some(Instant::now()));
        assert!(!l.task.accepts(&ticket) && l.live.is_some() && l.task.phase() == Phase::Listening, "{whole}");
        goes(&mut l);
        assert!(l.live.as_ref().unwrap().doing.is_none());
        says(&mut l, "para", true, None);
        assert!(l.live.is_some());
        says(&mut l, "para", true, Some(Instant::now()));
        assert!(l.live.is_none() && !l.hears && !l.task.phase().busy());

        let mut l = talking(whole);
        if whole { calls(&mut l, "1", "order", CLOSE); }
        says(&mut l, "adiós", true, None);
        assert!(l.live.is_none() && !l.hears && !l.task.phase().busy());
    }
}

/// What it asks for is done one at a time and in its order; what it can't have is told at once; and once it has said it all it
/// is the person's turn, with the answer there.
#[test]
fn what_it_asks_for_is_done_one_at_a_time() {
    let mut l = talking(true);
    l.said(Word::Call(Call { id: "0".into(), name: "done".into(), args: String::new() }), &Apps::default());
    l.said(Word::Call(Call { id: "1".into(), name: "order".into(), args: DOWN.into() }), &Apps::default());
    calls(&mut l, "2", "order", CLOSE);
    let now = |l: &Lumbi| l.live.as_ref().unwrap().doing.as_ref().map(|d| d.0.id.clone());
    assert_eq!((now(&l).as_deref(), l.task.phase()), (Some("1"), Phase::Acting));
    l.said(Word::Turn, &Apps::default());
    l.step_went(Done::Yes, &Apps::default());
    goes(&mut l);
    assert_eq!((now(&l).as_deref(), l.task.phase()), (Some("2"), Phase::Asking));
    // (It doesn't wait for it any more: it isn't done.)
    l.said(Word::Dropped(vec!["2".into()]), &Apps::default());
    goes(&mut l);
    assert_eq!((now(&l), l.task.phase()), (None, Phase::Listening));

    calls(&mut l, "3", "order", DOWN);
    l.step_went(Done::Yes, &Apps::default());
    goes(&mut l);
    l.said(Word::It("Ya está.".into()), &Apps::default());
    assert_eq!(l.answered(), None, "there may be more");
    l.said(Word::Turn, &Apps::default());
    goes(&mut l);
    assert_eq!((l.task.phase(), &*l.answer), (Phase::Listening, "Ya está."));
    assert_eq!(l.answered(), Some("Ya está."));
}

/// Another sentence while a brain is at work goes with what it is told next; and what was said is told again with the next order.
#[test]
fn what_is_said_meanwhile_is_added() {
    let mut l = talking(false);
    l.ticket = Some(l.task.start(false));
    l.says("reserva mesa");
    l.minds("reserva mesa", None);
    let (send, came) = mpsc::sync_channel(1);
    l.word(Thinks::Tool("order".into(), DOWN.into(), send), &Apps::default());
    says(&mut l, "mejor para cuatro", true, Some(Instant::now()));
    assert_eq!(l.task.phase(), Phase::Acting, "what it is doing goes on");
    l.step_went(Done::Yes, &Apps::default());
    assert!(came.try_recv().unwrap().text.contains("mejor para cuatro"));
    l.word(Thinks::Text("Hecho, para cuatro.".into()), &Apps::default());
    l.word(Thinks::Over(Ok(())), &Apps::default());
    l.lives();
    assert_eq!(l.task.phase(), Phase::Listening);
    l.tells();
    let asks = l.chats.all.context("¿a qué hora?");
    assert!(asks.contains("reserva mesa") && asks.contains("para cuatro") && asks.ends_with("¿a qué hora?"));
}

/// What was heard is before its answer, also when that got there first; what they talk over is before what they say; and what wasn't
/// understood is told, with what was.
#[test]
fn what_is_said_aloud_is_in_its_order() {
    let (mut l, apps) = (talking(true), Apps::default());
    let begins = |l: &mut Lumbi| {
        l.live.as_mut().unwrap().by = By::Nobody { talks: true, sounds: false };
        l.said(Word::Talking, &apps);
    };
    begins(&mut l);
    says(&mut l, "qué ho", false, None);
    assert_eq!(l.live.as_ref().unwrap().hearing(), Some("qué ho"));
    l.said(Word::It("Las tres.".into()), &apps);
    l.said(Word::Turn, &apps);
    l.tells();
    says(&mut l, "qué hora es", true, None);
    assert!(l.live.as_ref().unwrap().hearing().is_none());
    l.said(Word::It("Y mañana".into()), &apps);
    begins(&mut l);
    says(&mut l, "vale", true, None);
    l.tells();
    begins(&mut l);
    says(&mut l, "eh", false, None);
    l.said(Word::Unclear, &apps);
    l.tells();
    let texts: Vec<_> = l.chats.all.turns().iter().map(|t| (t.you, &*t.text)).collect();
    assert_eq!(texts, [(true, "qué hora es"), (false, "Las tres."), (false, "Y mañana"), (true, "vale"), (true, "eh"), (false, say("I didn't get that. Say it again.", "No te he entendido. Dilo otra vez."))]);
}

/// Muted, it is seen as such and the conversation goes on; and talking, being quiet and being talked to are seen apart.
#[test]
fn how_it_is_seen() {
    let mut l = talking(true);
    let by = |l: &mut Lumbi, talks, sounds| l.live.as_mut().unwrap().by = By::Nobody { talks, sounds };
    assert_eq!((l.hearing(), l.phase()), (Hearing::Awake, Phase::Listening));
    by(&mut l, true, false);
    assert_eq!(l.hearing(), Hearing::Talking);
    by(&mut l, false, false);
    l.said(Word::Talking, &Apps::default());
    assert_eq!((l.hearing(), l.phase()), (Hearing::Waiting, Phase::Thinking));
    by(&mut l, false, true);
    assert_eq!((l.hearing(), l.phase()), (Hearing::Speaks, Phase::Listening));
    l.mutes();
    assert!(l.hearing() == Hearing::Off && l.live.is_some() && !l.hears);
}

/// What is asked for aloud is a job as any other, by the person's own words; and what is said in the room while a yes is waited for
/// is no answer to it, but is told with it.
#[test]
fn what_is_asked_aloud_is_a_job_too() {
    let mut l = talking(true);
    says(&mut l, "baja el volumen", true, Some(Instant::now()));
    calls(&mut l, "1", "order", DOWN);
    l.step_went(Done::Yes, &Apps::default());
    goes(&mut l);
    l.said(Word::Turn, &Apps::default());
    goes(&mut l);
    l.tells();
    let turns = l.chats.all.turns();
    assert!(turns.len() == 2 && turns[0].text == "baja el volumen" && turns[1].steps.len() == 1 && l.live.is_some());

    let mut l = talking(false);
    l.ticket = Some(l.task.start(false));
    l.minds("cierra paint", None);
    let (send, came) = mpsc::sync_channel(1);
    l.word(Thinks::Tool("order".into(), CLOSE.into(), send), &Apps::default());
    says(&mut l, "qué hora es", true, Some(Instant::now()));
    assert_eq!(l.task.phase(), Phase::Asking);
    says(&mut l, "sí", true, Some(Instant::now()));
    l.step_went(Done::Yes, &Apps::default());
    assert!(came.try_recv().unwrap().text.contains("qué hora es"));
}
