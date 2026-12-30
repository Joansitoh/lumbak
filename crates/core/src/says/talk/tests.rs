use super::*;
use crate::toast::Go;

const A: &str = r"C:\Made up\Discord.exe";
const B: &str = r"shell:AppsFolder\MSTeams_8wekyb3d8bbwe!MSTeams";

fn apps(all: &[&str]) -> Vec<String> {
    all.iter().map(|a| a.to_string()).collect()
}

#[test]
fn who_talks_is_known_by_its_file_or_its_package() {
    let yes = [A, B, r"c:\x\DISCORDCANARY.EXE", "proc:Zoom.exe", r"shell:AppsFolder\5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App"];
    assert!(yes.iter().all(|app| talks(app)));
    let no = ["", r"C:\x\chrome.exe", r"C:\Discord\Update.exe", r"C:\x\discord", r"C:\x\notdiscord.exe", r"shell:AppsFolder\Some.MSTeams_x!App", "hwnd:1"];
    assert!(!no.iter().any(|app| talks(app)));
}

#[test]
fn only_discord_mutes_itself() {
    assert!([A, "Discord.exe", "DiscordPTB.exe", r"c:\x\discordcanary.exe", "proc:Discord.exe"].iter().all(|app| mutes_itself(app)));
    assert!(![B, "", "zoom.exe", r"C:\Discord\Update.exe", "vesktop.exe", "discord"].iter().any(|app| mutes_itself(app)));
}

#[test]
fn its_keys_are_known_by_their_ids_and_else_by_their_exact_words() {
    let keys = |all: &[(&str, &str)]| its_keys(&all.iter().map(|(id, name)| (id.to_string(), name.to_string())).collect::<Vec<_>>());
    assert_eq!(keys(&[("", "Mute"), ("user-panel-deafen", "x"), ("user-panel-mute", "y")]), Some([2, 1]));
    assert_eq!(keys(&[("", "Ensordecer"), ("", "Silenciar")]), Some([1, 0]));
    assert_eq!(keys(&[("a", "Unmute"), ("b", "Deafen")]), Some([0, 1]));
    // One without the other, two with the same name, or one that only has the word in it: none.
    for none in [&[][..], &[("user-panel-mute", "")], &[("", "Mute"), ("", "Mute"), ("", "Deafen")], &[("", "Mute @somebody"), ("", "Deafen")], &[("", "mute"), ("", "deafen")]] {
        assert_eq!(keys(none), None, "{none:?}");
    }
    assert!(!ITS_WORDS[0].iter().any(|word| ITS_WORDS[1].contains(word)));
}

#[test]
fn a_key_says_what_was_asked_until_discord_has_had_its_time() {
    let (from, ms) = (Instant::now(), Duration::from_millis);
    let shows = |own: &Own| [What::Microphone, What::Sound].map(|what| own.is_muted(what));
    let mut own = Own::new([false; 2], from);
    own.ask(What::Sound, true, from);
    own.says([false; 2], true, from + ms(50));
    assert_eq!(shows(&own), [false, true]);
    // It did it, and the microphone with it: that is told, not guessed.
    own.says([true; 2], true, from + ms(90));
    assert_eq!(shows(&own), [true; 2]);
    // It doesn't do this: the key is back when its time is over, seen or not.
    own.ask(What::Microphone, false, from + ms(200));
    assert_eq!((shows(&own), own.next(false)), ([false, true], Some(from + ms(1_000))));
    own.says([true; 2], false, from + ms(1_200));
    assert_eq!((shows(&own), own.next(false)), ([true; 2], None));
}

/// Discord takes a moment to say what it did: each quick press is one there too, and the key here goes by the last.
#[test]
fn quick_presses_are_all_pressed_and_the_last_one_shows() {
    let (from, ms) = (Instant::now(), Duration::from_millis);
    let mut own = Own::new([false; 2], from);
    for (at, muted) in [(0, true), (60, false), (120, true)] {
        own.says([false; 2], false, from + ms(at));
        assert!(own.ask(What::Microphone, muted, from + ms(at)), "{at}");
    }
    for (at, says) in [(150, true), (200, false), (250, true)] {
        own.says([says, false], true, from + ms(at));
        assert!(own.is_muted(What::Microphone), "{at}");
    }
    assert!(!own.ask(What::Microphone, true, from + ms(300)), "it is so already");
}

#[test]
fn it_is_asked_each_second_until_it_tells_by_itself() {
    let (from, s) = (Instant::now(), Duration::from_secs);
    let mut own = Own::new([false; 2], from);
    assert_eq!(own.next(true), Some(from + s(1)));
    own.says([true, false], true, from + s(1));
    assert_eq!(own.next(true), Some(from + s(31)));
    own.says([true, false], false, from + s(31));
    assert_eq!(own.next(true), Some(from + s(61)));
    // A change it said nothing of.
    own.says([false; 2], false, from + s(61));
    assert_eq!(own.next(true), Some(from + s(62)));
}

#[test]
fn what_discord_mutes_itself_is_given_back_during_the_call() {
    let mut owed = Owed::default();
    owed.set(What::Microphone, A, true);
    owed.set(What::Sound, A, true);
    owed.let_go(What::Microphone, &A.to_uppercase());
    assert_eq!((owed.due(), owed.holds()), (vec![(What::Microphone, A.to_string())], vec![(What::Sound, A.to_string())]));
}

#[test]
fn a_call_outlives_a_short_silence_and_no_longer() {
    let (from, s) = (Instant::now(), Duration::from_secs);
    let mut calls = Calls::default();
    calls.heard(&apps(&[A]), from);
    assert_eq!((calls.now().unwrap().began, calls.wait(from)), (from, None));
    calls.heard(&[], from + s(60));
    assert_eq!((calls.now().unwrap().began, calls.wait(from + s(61))), (from, Some(GRACE - s(1))));
    // Back in time: the same call. (And its silence starts anew the next time.)
    calls.heard(&apps(&[&A.to_uppercase()]), from + s(63));
    assert_eq!((calls.now().unwrap().began, calls.wait(from + s(63))), (from, None));
    calls.heard(&[], from + s(70));
    calls.heard(&[], from + s(74));
    assert!(calls.of(A));
    calls.heard(&[], from + s(75));
    assert!(calls.now().is_none());
    calls.heard(&apps(&[A]), from + s(76));
    assert_eq!(calls.now().unwrap().began, from + s(76));
}

#[test]
fn the_newest_call_is_told_and_then_the_one_before() {
    let (from, s) = (Instant::now(), Duration::from_secs);
    let mut calls = Calls::default();
    calls.heard(&apps(&[A]), from);
    calls.heard(&apps(&[B, A]), from + s(10));
    assert_eq!(calls.now().unwrap().app, B);
    calls.heard(&apps(&[A]), from + s(20));
    calls.heard(&apps(&[A]), from + s(25));
    assert_eq!((&*calls.now().unwrap().app, calls.now().unwrap().began), (A, from));
}

/// The whole of it: what is muted here is owed until it is heard, through the call's end and a crash.
#[test]
fn what_lumbak_mutes_is_given_back() {
    let mut owed = Owed::default();
    owed.set(What::Microphone, A, true);
    owed.set(What::Sound, B, true);
    assert_eq!((owed.due(), owed.holds().len()), (vec![], 2));
    // The call of the first ends; another of the same begins before it could be given back: it is still due.
    owed.end(|app| app == B);
    owed.end(|_| true);
    assert_eq!(owed.due(), [(What::Microphone, A.to_string())]);
    owed.heard(What::Microphone, &A.to_lowercase());
    assert_eq!(owed.lines(), [format!("sound|{B}")]);
    // It crashes there: at the next start, all that was written down is due.
    let next = Owed::from_lines(&owed.lines());
    assert_eq!((next.due(), next.holds()), (vec![(What::Sound, B.to_string())], vec![]));
}

#[test]
fn nothing_is_owed_of_what_the_user_let_be_heard_nor_twice() {
    let mut owed = Owed::default();
    owed.set(What::Microphone, A, true);
    owed.set(What::Microphone, A, true);
    assert_eq!(owed.lines().len(), 1);
    owed.set(What::Microphone, A, false);
    assert!(owed.is_empty());
    // Muted again in the next call after a crash: it is this call's from now on.
    let mut owed = Owed::from_lines(&[format!("microphone|{A}")]);
    owed.set(What::Microphone, A, true);
    assert!(owed.due().is_empty() && owed.of(What::Microphone) && !owed.of(What::Sound));
}

#[test]
fn a_file_with_nonsense_owes_nothing() {
    assert!(Owed::from_lines(&apps(&["", "microphone", "microphone|", "camera|x"])).is_empty());
}

#[test]
fn discords_picture_in_the_tray_says_how_the_user_is() {
    // 20 x 20, premultiplied: a disc of that colour on nothing, with its middle of another.
    let disc = |rim: [u8; 4], middle: [u8; 4]| -> Vec<u8> {
        (0..400).flat_map(|n| {
            let far = ((n % 20) as f32 - 9.5).hypot((n / 20) as f32 - 9.5);
            if far > 9.6 { [0; 4] } else if far > 7.5 { rim } else { middle }
        }).collect()
    };
    let (bright, dark, white) = ([129, 181, 67, 255], [88, 123, 46, 255], [255; 4]);
    assert_eq!(says(&disc(bright, bright)), Some(Says::Heard));
    assert_eq!(says(&disc(dark, [30, 40, 16, 90])), Some(Says::In));
    // White: the logo, with a red dot at its top or without; and crossed in red to its foot, it is a sign.
    let red = |lines: std::ops::Range<usize>| {
        let mut picture = disc(white, white);
        lines.for_each(|n| picture[(n * 20 + n) * 4..][..8].copy_from_slice(&[71, 71, 240, 255, 71, 71, 240, 255]));
        picture
    };
    assert_eq!([red(0..0), red(3..8), red(3..17)].map(|picture| says(&picture)), [Some(Says::Out), Some(Says::Out), Some(Says::Muted)]);
    assert_eq!([red(0..0), red(3..8), red(3..17)].map(|picture| unread(&picture)), [Some(false), Some(true), None]);
    // The sound's has nothing in the middle of its foot.
    let mut sound = red(3..17);
    (16..20).for_each(|y| sound[(y * 20 + 8) * 4..][..16].fill(0));
    assert_eq!(says(&sound), Some(Says::Deaf));
    // And nothing that is something else.
    assert_eq!([says(&[]), says(&disc([242, 101, 88, 255], [242, 101, 88, 255]))], [None; 2]);
    let mut calls = Calls::default();
    calls.heard(&apps(&[A, B]), Instant::now());
    calls.over(&B.to_lowercase());
    assert!(calls.of(A) && !calls.of(B));
    // And how round what is on it is: a circle, a square, and nothing.
    assert!(outline(&disc(white, white), 20).1 > 0.4);
    // A square of 28 with corners of 8, in one of 32.
    let corner = |x: usize, y: usize| {
        let far = |v: usize| (10.0 - (v as f32 + 0.5).min(31.5 - v as f32)).max(0.0);
        let out = if x < 2 || y < 2 || x > 29 || y > 29 { 0.0 } else { (8.5 - far(x).hypot(far(y))).clamp(0.0, 1.0) };
        [255, 255, 255, (out * 255.0) as u8]
    };
    let (air, round) = outline(&(0..32 * 32).flat_map(|n| corner(n % 32, n / 32)).collect::<Vec<u8>>(), 32);
    assert!((air * 32.0 - 2.0).abs() < 0.1 && (round * 32.0 - 8.0).abs() < 1.0, "{air} {round}");
    assert_eq!((outline(&[255; 400 * 4], 20), outline(&[0; 400 * 4], 20), outline(&[], 0)), ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0)));
}

#[test]
fn only_a_red_and_a_green_say_which_is_which() {
    let button = |tone| Button { label: "x".into(), go: Go::App("x".into()), tone };
    let of = |tones: &[Tone]| keys(&tones.iter().map(|t| button(*t)).collect::<Vec<_>>());
    use Tone::*;
    assert_eq!(of(&[Good, Bad]), Keys::Told { decline: 1, accept: 0 });
    assert_eq!(of(&[Bad, Good]), Keys::Told { decline: 0, accept: 1 });
    for tones in [&[][..], &[Plain, Plain], &[Good], &[Good, Good, Bad], &[Good, Bad, Plain], &[Good, Plain]] {
        assert_eq!(of(tones), Keys::Words);
    }
}
