use super::*;

fn live(id: &str) -> &'static Live { LIVES.iter().find(|l| l.id == id).unwrap() }
/// What was read, in words.
fn read(chat: &mut Chat, message: &str) -> Vec<String> {
    chat.heard(message).into_iter().map(|s| match s {
        Said::Ready => "ready".into(),
        Said::Sound(b) => format!("sound {}", b.len()),
        Said::You(t, whole) => format!("you {t}{}", if whole { "." } else { "" }),
        Said::It(t) => format!("it {t}"),
        Said::Call(c) => format!("call {} {} {}", c.id, c.name, c.args),
        Said::Dropped(ids) => format!("dropped {}", ids.join(",")),
        Said::Interrupted => "interrupted".into(),
        Said::Turn => "turn".into(),
        Said::Leaves => "leaves".into(),
        Said::Wrong { credit } => format!("wrong {credit}"),
    }).collect()
}

/// Each is a maker of ours, over TLS, with its key in a header and never in the address.
#[test]
fn each_goes_to_its_own_place_with_the_key_in_a_header() {
    for (id, url) in LIVES.iter().map(|l| (l.id, l.url)).chain(SCRIBES.iter().map(|s| (s.id, s.url))) {
        assert!(Maker::of(id).is_some_and(|m| !m.local() && !m.program()), "{id}");
        assert!(url.starts_with("https://") && !url.contains("key"), "{id}");
        let (name, value) = key(id, "made-up");
        assert!(value.ends_with("made-up") && (name == "x-goog-api-key") == (id == "google"));
    }
}

#[test]
fn all_that_is_sent_is_json() {
    for live in &LIVES {
        let mut chat = Chat::new(live);
        assert!(chat.text(&format!("{BEFORE}I said: \"abre Paint\"")).is_empty(), "nobody is to answer that");
        let opens = chat.opens(true);
        assert!(opens.contains(r#"\u000AI said: \"abre Paint\""#));
        let j = Json::of(&opens).unwrap();
        assert!(opens.contains("Lumbi") && opens.contains("Spanish") && opens.contains(live.model) | live.url.contains(live.model), "{}", live.id);
        let tools = j.at(&["setup", "tools"]).and_then(|t| t.items().next()).and_then(|t| t.get("functionDeclarations")).or(j.at(&["session", "tools"])).unwrap();
        let names: Vec<String> = tools.items().map(|t| t.get("name").unwrap().text().unwrap()).collect();
        assert!(names.contains(&"order".into()) && names.contains(&"look".into()) && !names.contains(&"done".into()) && !names.contains(&"ask".into()), "{names:?}");
        if live.id == "google" { assert!(!opens.contains("additionalProperties") && !opens.contains(r#""properties":{}"#)); }
        let call = Call { id: "a\"b".into(), name: "look".into(), args: "{}".into() };
        let out = Outcome { text: "one \"two\"\n".into(), picture: Some("QUJD".into()) };
        let mut all = vec![chat.sound(&[1, -2, 300])];
        all.extend(chat.hushes().map(String::from));
        all.extend(chat.text("dime \"hola\""));
        all.extend(chat.went(&call, &out));
        chat.item = Some("i".into());
        all.extend(chat.cut(1200));
        assert!(all.iter().all(|m| Json::of(m).is_some()), "{all:?}");
        assert!(all.iter().any(|m| m.contains(&base64(&[1, 0, 254, 255, 44, 1]))));
    }
}

/// What Gemini sends, several things in one message, in whatever order.
#[test]
fn gemini_is_read() {
    let mut chat = Chat::new(live("google"));
    assert_eq!(read(&mut chat, r#"{"setupComplete":{}}"#), ["ready"]);
    assert_eq!(read(&mut chat, r#"{"serverContent":{"interimInputTranscription":{"text":"sube el"}}}"#), ["you sube el"]);
    assert_eq!(read(&mut chat, r#"{"serverContent":{"inputTranscription":{"text":"Sube el"}}}"#), ["you Sube el"]);
    assert_eq!(read(&mut chat, r#"{"serverContent":{"inputTranscription":{"text":" volumen"},"modelTurn":{"parts":[{"inlineData":{"mimeType":"audio/pcm;rate=24000","data":"AAECAwQ="}}]},"outputTranscription":{"text":"Voy"}}}"#), ["you Sube el volumen", "sound 4", "it Voy"]);
    assert_eq!(read(&mut chat, r#"{"toolCall":{"functionCalls":[{"id":"1","name":"order","args":{"text":"volume up"}},{"name":"none"}]}}"#), [r#"call 1 order {"text":"volume up"}"#]);
    assert_eq!(read(&mut chat, r#"{"toolCallCancellation":{"ids":["1"]},"serverContent":{"interrupted":true,"turnComplete":true}}"#), ["dropped 1", "interrupted", "turn"]);
    // (By it another connection goes on, until it says that none can.)
    assert!(!chat.resumes());
    assert!(read(&mut chat, r#"{"sessionResumptionUpdate":{"newHandle":"h1","resumable":true}}"#).is_empty() && chat.resumes());
    assert!(chat.opens(false).contains(r#""sessionResumption":{"handle":"h1"}"#));
    assert_eq!(read(&mut chat, r#"{"goAway":{"timeLeft":"50s"}}"#), ["leaves"]);
    for bad in ["", "{", "[]", r#"{"serverContent":[]}"#, r#"{"toolCall":{"functionCalls":7}}"#, r#"{"serverContent":{"modelTurn":{"parts":[{"inlineData":{"data":"*"}}]}}}"#] { assert!(read(&mut chat, bad).is_empty(), "{bad}"); }
}

/// What it asks for in an answer that is cut isn't done; and it is told to go on once, when it is quiet.
#[test]
fn openai_is_read_and_goes_on() {
    let mut chat = Chat::new(live("openai"));
    assert_eq!(read(&mut chat, r#"{"type":"session.updated"}"#), ["ready"]);
    assert_eq!(read(&mut chat, r#"{"type":"conversation.item.input_audio_transcription.delta","delta":"Hola"}"#), ["you Hola"]);
    assert_eq!(read(&mut chat, r#"{"type":"conversation.item.input_audio_transcription.completed","transcript":"Hola."}"#), ["you Hola.."]);
    let call = r#"{"type":"response.function_call_arguments.done","call_id":"c","name":"order","arguments":"{\"text\":\"mute\"}"}"#;
    read(&mut chat, r#"{"type":"response.created"}"#);
    assert_eq!(read(&mut chat, r#"{"type":"response.output_audio.delta","item_id":"it","delta":"AAEC"}"#), ["sound 2"]);
    assert!(read(&mut chat, call).is_empty());
    assert_eq!(read(&mut chat, r#"{"type":"response.done","response":{"status":"cancelled"}}"#), ["turn"]);
    assert!(chat.cut(300).is_some_and(|c| c.contains(r#""audio_end_ms":300"#)) && chat.cut(300).is_none());
    read(&mut chat, r#"{"type":"response.created"}"#);
    read(&mut chat, call);
    assert_eq!(read(&mut chat, r#"{"type":"response.done","response":{"status":"completed"}}"#), [r#"call c order {"text":"mute"}"#, "turn"]);
    let call = Call { id: "c".into(), name: "order".into(), args: String::new() };
    assert_eq!(chat.went(&call, &"Done.".into()).len(), 2);
    // (While it says something else, it is told that it goes on when that ends: two at once are refused.)
    read(&mut chat, r#"{"type":"response.created"}"#);
    assert!(chat.went(&call, &"Done.".into()).len() == 1 && chat.owes().is_none());
    read(&mut chat, r#"{"type":"response.done"}"#);
    assert!(chat.owes().is_some() && chat.owes().is_none());
    assert_eq!(read(&mut chat, r#"{"type":"error","error":{"code":"some"}}"#), Vec::<String>::new());
    assert_eq!(read(&mut chat, r#"{"type":"error","error":{"code":"insufficient_quota"}}"#), ["wrong true"]);
    assert_eq!(read(&mut Chat::new(live("xai")), r#"{"type":"conversation.item.input_audio_transcription.updated","transcript":"Hola tú"}"#), ["you Hola tú"]);
}

#[test]
fn nothing_said_is_without_end() {
    let mut chat = Chat::new(live("google"));
    for _ in 0..50 { chat.heard(&format!(r#"{{"serverContent":{{"inputTranscription":{{"text":"{}"}}}}}}"#, "ñu ".repeat(100))); }
    assert!(chat.you.0.len() <= SAID && matches!(chat.you(true), Said::You(t, true) if t.len() <= super::super::TYPED));
    let calls = r#"{"id":"1","name":"look"},"#.repeat(50);
    assert_eq!(chat.heard(&format!(r#"{{"toolCall":{{"functionCalls":[{}]}}}}"#, calls.trim_end_matches(','))).len(), CALLS);
}

#[test]
fn what_is_written_down_is_asked_and_read() {
    for scribe in &SCRIBES {
        let (what, body) = scribe.asks(&[5; 1600], true);
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains(scribe.model), "{}", scribe.id);
        if what == "application/json" { assert!(Json::of(&text).is_some() && text.contains(&base64(b"RIFF")[..5]), "{}", scribe.id); }
        else { assert!(text.ends_with(&format!("--{EDGE}--\r\n")) && body.windows(4).any(|w| w == b"RIFF") && what.contains(EDGE)); }
        let answer = if scribe.id == "google" { r#"{"steps":[{"type":"thought"},{"type":"model_output","content":[{"type":"text","text":" Abre "},{"type":"text","text":"Paint.\n"}]}]}"# } else { r#"{"text":" Abre Paint.\n"}"# };
        assert_eq!(scribe.read(answer).as_deref(), Some("Abre Paint."), "{}", scribe.id);
        assert!(scribe.read("[]").is_none() && scribe.read(r#"{"error":{}}"#).is_none());
    }
}

#[test]
fn a_file_of_sound_goes_and_comes_back() {
    let samples = [0, 7, -7, i16::MAX, i16::MIN];
    let file = wav(&samples);
    assert!(unwav(&file) == Some((HEARS, samples.to_vec())));
    for cut in 0..44 { _ = unwav(&file[..cut]); }
    assert!(unwav(b"RIFFxxxxWAVEdata\xff\xff\xff\xff").is_none() && unwav(b"").is_none());
}

/// By itself nobody else than who thinks already is sent any sound.
#[test]
fn it_is_heard_by_who_thinks_or_by_who_was_chosen() {
    let to = |chosen, thinks: &str| Hears::of(chosen, Maker::of(thinks)).to().map(|m| m.id);
    assert!(matches!(Hears::of("", Maker::of("google")), Hears::Live(_)) && matches!(Hears::of("", Maker::of("venice")), Hears::Scribe(_)));
    assert!(matches!(Hears::of("google", Maker::of("google")), Hears::Scribe(_)));
    assert_eq!([to("", "claude_cli"), to("", "ollama"), to("", ""), to("windows", "openai"), to("nobody", "openai")], [None; 5]);
    assert_eq!((to("", "openai"), to("google", "claude_cli")), (Some("openai"), Some("google")));
    assert!(known("") && known(HERE) && !known("windows") && known("zai") && !known("anthropic"));
}

/// Only a yes with nothing else is a yes.
#[test]
fn a_yes_is_short_and_clear() {
    for yes in ["Sí.", "sí, por favor", "Claro que sí", "¡Hazlo!", "Vale, Lumbi", "Yes, please", "Go ahead."] { assert_eq!(answer(yes), Some(true), "{yes}"); }
    for no in ["No.", "no, no", "Mejor no, gracias", "No lo hagas", "Don’t do it"] { assert_eq!(answer(no), Some(false), "{no}"); }
    for none in ["", "sí pero antes abre Paint", "no sé si sí", "¿sí?  bueno", "si llueve mañana", "¿Cierro Paint? Sí", "yes and no", "ya"] { assert_eq!(answer(none), None, "{none}"); }
    assert!(ends("Adiós, Lumbi.") && ends("Ya está, gracias") && ends("That’s all.") && !ends("ya está abierto") && !ends("dile adiós") && !ends(""));
}

/// The room, whatever its noise, is nobody; a voice over it is; and it ends with a silence, not between two words.
#[test]
fn a_voice_is_told_from_the_room() {
    for room in [-75.0, -50.0, -38.0] {
        let mut v = Voice::new(600);
        // (Its first moments it learns what the room is like: a loud one may pass for somebody.)
        for n in 0..1500 { v.hears(room + (n % 5) as f32, None); }
        assert!(!v.on(), "{room}");
        assert!((0..BEGINS).filter(|_| v.hears(-22.0, None)).count() == 1 && v.on());
        for _ in 0..20 { assert!(!v.hears(room, None)); }
        v.hears(-22.0, None);
        assert_eq!((0..30).position(|_| v.hears(room, None)), Some(29));
        assert!(!v.on());
    }
}

/// What Lumbi says and the microphone hears is nobody; over it one has to speak up, and is heard.
#[test]
fn its_own_voice_is_not_somebodys() {
    for back in [-6.0, -25.0] {
        let mut v = Voice::new(600);
        for _ in 0..200 { v.hears(-65.0, None); }
        for n in 0..500 {
            let plays = -20.0 - [0.0, 3.0, 8.0, 2.0][n % 4];
            assert!(!v.hears(plays + back + [0.0, 4.0, -3.0][n % 3], Some(plays)), "{back} at {n}");
        }
        assert!((0..15).any(|_| v.hears(-20.0 + back + 18.0, Some(-20.0))) && v.on(), "{back}");
    }
}

#[test]
fn what_came_before_is_kept_and_no_more() {
    let mut b = Before::new(4);
    b.add(&[1, 2, 3]);
    b.add(&[4, 5, 6]);
    assert!(b.take() == [3, 4, 5, 6] && b.take().is_empty());
    assert!(loud(&[]) <= -99.0 && loud(&[i16::MAX; 10]) > -0.1);
}
