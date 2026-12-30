//! The calls of the apps people talk with: which apps those are, when a call of theirs has begun and ended, and what lumbak
//! has muted of them and must give back. All it goes by is that such an app is hearing a microphone, which Windows tells
//! (`lumbak_platform::talk`). Only Discord is asked something: the state of its own two keys ([`mutes_itself`], [`Own`]).
use crate::toast::{Button, Tone};
use std::time::{Duration, Instant};

/// The programs, by the name of their file without its ".exe".
// ponytail: a list by hand. A browser isn't in it: that one hears a microphone may be a call, a dictation or a page that asked
// for it, and Windows doesn't say which.
const PROGRAMS: [&str; 27] = [
    "discord", "discordptb", "discordcanary", "discorddevelopment", "vesktop", // (this last one is another window on Discord)
    "ms-teams", "teams", "lync", // (Skype for Business)
    "zoom", "whatsapp", "whatsapp.root", "telegram", "slack", "skype", "signal", "viber", "line",
    "ciscocollabhost", "webexhost", "atmgr", // (Webex's three)
    "element", "element-desktop", "ts3client_win64", "ts3client_win32", "teamspeak", "mumble", "ringcentral",
];
/// Those from the Store, by how their package's name begins.
const PACKAGES: [&str; 8] = ["msteams_", "microsoftteams_", "5319275a.whatsapp", "telegrammessengerllp.", "microsoft.skypeapp_", "91750d7e.slack_", "ciscosystems.webex", "zoomvideocommunications."];
/// What a key begins with when it is of the Apps folder.
const APPS: &str = r"shell:appsfolder\";

/// Whether the app with that key (`wins::app_key` of the platform) is one people talk with.
pub fn talks(app: &str) -> bool {
    let app = app.to_ascii_lowercase();
    if let Some(id) = app.strip_prefix(APPS) {
        return PACKAGES.iter().any(|name| id.starts_with(name));
    }
    program(&app).is_some_and(|name| PROGRAMS.contains(&name))
}

/// The name of its file with no ".exe", of a key or a path in small letters.
fn program(app: &str) -> Option<&str> {
    app.rsplit(['\\', '/', ':']).next()?.strip_suffix(".exe")
}

/// Whether the app of that key, or the program of that name, is one whose own keys lumbak presses: Discord, of any of its channels.
pub fn mutes_itself(app: &str) -> bool {
    program(&app.to_ascii_lowercase()).is_some_and(|name| ["discord", "discordptb", "discordcanary"].contains(&name))
}

/// The classes of the windows where Discord has them.
pub const ITS_WINDOWS: [&str; 2] = ["Zed::Window", "Chrome_WidgetWin_1"];
/// Its key of the microphone and that of the sound, by the id each has for who reads the screen.
pub const ITS_IDS: [&str; 2] = ["user-panel-mute", "user-panel-deafen"];
/// And by what each is called, for a Discord that gives no ids: muted and not, in some languages.
// ponytail: six languages by hand, and only the Spanish "Silenciar" and "Ensordecer" were read in a real one. In another, or once
// Discord calls them something else, they aren't found and it is Windows that mutes, as with the other apps.
pub const ITS_WORDS: [&[&str]; 2] = [
    &["Mute", "Unmute", "Silenciar", "Quitar silencio", "Dejar de silenciar", "Desativar silêncio", "Rendre muet", "Ne plus rendre muet", "Stummschalten", "Stummschaltung aufheben", "Silenzia", "Desilenzia"],
    &["Deafen", "Undeafen", "Ensordecer", "Dejar de ensordecer", "Ensurdecer", "Desensurdecer", "Mettre en sourdine", "Désactiver la sourdine", "Ein- und Ausgabe deaktivieren", "Ein- und Ausgabe aktivieren", "Disattiva audio", "Attiva audio"],
];

/// Which of these, each with its id and its name, are Discord's two keys: the microphone's and the sound's. Both or none. By
/// its name one is taken only if no other is called so: a menu may have a "Mute" for somebody else.
pub fn its_keys(found: &[(String, String)]) -> Option<[usize; 2]> {
    let by_id = |n: usize| found.iter().position(|(id, _)| id == ITS_IDS[n]);
    let by_word = |n: usize| {
        let mut all = found.iter().enumerate().filter(|(_, (_, name))| ITS_WORDS[n].contains(&&name[..])).map(|(at, _)| at);
        all.next().filter(|_| all.next().is_none())
    };
    let key = |n| by_id(n).or_else(|| by_word(n));
    Some([key(0)?, key(1)?])
}

/// What Discord says of the user with its picture in the tray, from the least to the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Says {
    /// In no call, though it may still have the microphone open.
    Out,
    /// In one, and silent.
    In,
    /// The microphone muted; and the sound, which mutes both.
    Muted,
    Deaf,
    Heard,
}

impl Says {
    /// Whether its microphone and its sound are muted ([`What`]). None: it says nothing of them.
    pub fn muted(self) -> Option<[bool; 2]> {
        match self {
            Says::Out => None,
            Says::In | Says::Heard => Some([false; 2]),
            Says::Muted => Some([true, false]),
            Says::Deaf => Some([true; 2]),
        }
    }
}

/// What that picture (BGRA) says: a disc of bright green while the user is heard; a dark ring of green, seen through, while they are silent; a
/// white sign crossed in red with the microphone (which has a foot in the middle) or the sound (which hasn't) muted; and in no call its logo, white, with a red dot at its top or without. None:
/// it is none of these.
pub fn says(bgra: &[u8]) -> Option<Says> {
    let (mut bright, mut dark, mut white, mut crossed, mut foot) = (0, 0, 0, 0, 0);
    let (half, side) = (bgra.len() / 8, (bgra.len() / 4).isqrt());
    for (n, p) in bgra.chunks_exact(4).enumerate().filter(|(_, p)| p[3] > 200) {
        let [b, g, r] = [p[0], p[1], p[2]].map(i32::from);
        match () {
            () if g > r + 40 && g > b + 20 => *(if g >= 150 { &mut bright } else { &mut dark }) += 1,
            () if n > half && r > 180 && g < 110 && b < 110 => crossed += 1,
            () if r.min(g).min(b) > 200 => {
                white += 1;
                foot += usize::from((n % side).abs_diff(side / 2) <= side / 16 && n / side * 5 >= side * 4);
            }
            () => {}
        }
    }
    let over = |many: usize, of_100: usize| many * 100 > bgra.len() / 4 * of_100;
    match () {
        () if over(bright, 40) => Some(Says::Heard),
        () if over(dark, 8) => Some(Says::In),
        () if over(white, 8) => Some(if !over(crossed, 1) { Says::Out } else if foot > 0 { Says::Muted } else { Says::Deaf }),
        () => None,
    }
}

/// Whether Discord's picture in the tray says that something waits to be read: a red dot at the top of its logo. None: it is in a call,
/// and says how that is instead.
pub fn unread(bgra: &[u8]) -> Option<bool> {
    let red = |p: &&[u8]| p[3] > 200 && p[2] > 180 && p[1] < 110 && p[0] < 110;
    (says(bgra)? == Says::Out).then(|| bgra[..bgra.len() / 8 * 4].chunks_exact(4).filter(red).count() * 100 > bgra.len() / 4)
}

/// How far what is drawn on a picture (BGRA, `side` px each way) begins from its edge, and how round its corners are, in parts of its side:
/// for a line around it.
pub fn outline(bgra: &[u8], side: usize) -> (f32, f32) {
    // (To a part of a pixel, by how much of the first one it covers: of 22 px, one more of the cut is three of the radius.)
    let first = |y: fn(usize, usize) -> usize| {
        let covered = |n: usize| bgra.get((y(n, side) * side + n) * 4 + 3).map_or(0.0, |a| f32::from(*a) / 255.0);
        (0..side / 2).find(|n| covered(*n) > 0.05).map(|n| n as f32 + 1.0 - covered(n))
    };
    let (Some(air), Some(cut)) = (first(|_, side| side / 2), first(|n, _| n)) else { return (0.0, 0.0) };
    // (A corner of radius r is cut by r (1 - 1/√2) along each side of its diagonal.)
    let round = (cut - air).max(0.0) / (1.0 - std::f32::consts::FRAC_1_SQRT_2);
    let part = |v: f32| v / side.max(1) as f32;
    (part(air), part(round).min(0.5 - part(air)))
}

/// What Discord says of its two keys, and what was asked of them a moment ago.
#[derive(Clone, Debug)]
pub struct Own {
    says: [bool; 2],
    /// A key that was just pressed says so before Discord does, until then at most.
    asked: [Option<(bool, Instant)>; 2],
    /// It has told by itself of the last change there was: it is asked just in case, and not every second.
    tells: bool,
    again: Instant,
}

impl Own {
    /// How long Discord has to do what was asked, and how often it is asked while it isn't known to tell; and if it is.
    const SOON: Duration = Duration::from_secs(1);
    const SELDOM: Duration = Duration::from_secs(30);

    pub fn new(says: [bool; 2], now: Instant) -> Self {
        Own { says, asked: [None; 2], tells: false, again: now + Self::SOON }
    }

    /// It says that they are so, muted or not; `told`: it had left word that something changed.
    pub fn says(&mut self, says: [bool; 2], told: bool, now: Instant) {
        if std::mem::replace(&mut self.says, says) != says {
            self.tells = told;
        }
        // (Not as soon as it says so: of two quick presses, the first is still to come.)
        for asked in &mut self.asked {
            *asked = asked.filter(|(_, until)| now < *until);
        }
        self.again = now + if self.tells { Self::SELDOM } else { Self::SOON };
    }

    /// The user wants that muted, or not. Whether its key has to be pressed: Discord may not say yet that it did what was asked a
    /// moment ago, and it will.
    pub fn ask(&mut self, what: What, muted: bool, now: Instant) -> bool {
        let press = self.is_muted(what) != muted;
        self.asked[what as usize] = Some((muted, now + Self::SOON));
        press
    }

    pub fn is_muted(&self, what: What) -> bool {
        self.asked[what as usize].map_or(self.says[what as usize], |(to, _)| to)
    }

    /// When it is to be asked again with no word from it. `seen`: somebody sees a bar.
    pub fn next(&self, seen: bool) -> Option<Instant> {
        self.asked.iter().flatten().map(|(_, until)| *until).chain(seen.then_some(self.again)).min()
    }
}

/// An app lets go of the microphone for a moment and takes it again (another microphone, a call that moves): less than this
/// is the same call.
pub const GRACE: Duration = Duration::from_secs(5);
/// A call that rang and nobody answered doesn't ring for longer, whatever Windows keeps of it.
pub const RINGS: Duration = Duration::from_secs(120);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub app: String,
    pub began: Instant,
    /// Since when its app hears no microphone.
    quiet: Option<Instant>,
}

/// The calls going on, the newest last.
#[derive(Clone, Debug, Default)]
pub struct Calls(Vec<Call>);

impl Calls {
    /// These apps hear a microphone now.
    pub fn heard(&mut self, apps: &[String], now: Instant) {
        self.0.iter_mut().for_each(|call| call.quiet = if has(apps, &call.app) { None } else { call.quiet.or(Some(now)) });
        self.0.retain(|call| call.quiet.is_none_or(|since| now.saturating_duration_since(since) < GRACE));
        for app in apps {
            if !self.0.iter().any(|call| call.app.eq_ignore_ascii_case(app)) {
                self.0.push(Call { app: app.clone(), began: now, quiet: None });
            }
        }
    }

    /// The one to tell of. (Who takes a call with another going on talks in the new one; when it ends, the other is back.)
    pub fn now(&self) -> Option<&Call> {
        self.0.last()
    }

    /// It is known that the one of that app is over.
    pub fn over(&mut self, app: &str) {
        self.0.retain(|call| !call.app.eq_ignore_ascii_case(app));
    }

    pub fn of(&self, app: &str) -> bool {
        self.0.iter().any(|call| call.app.eq_ignore_ascii_case(app))
    }

    /// How long until one that went quiet has ended. None: there is nothing to wait for.
    pub fn wait(&self, now: Instant) -> Option<Duration> {
        self.0.iter().filter_map(|call| Some((call.quiet? + GRACE).saturating_duration_since(now))).min()
    }
}

fn has(apps: &[String], app: &str) -> bool {
    apps.iter().any(|a| a.eq_ignore_ascii_case(app))
}

/// What of an app is muted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Microphone,
    Sound,
}

impl What {
    const ALL: [(What, &'static str); 2] = [(What::Microphone, "microphone"), (What::Sound, "sound")];
}

/// What lumbak muted and hasn't given back. Windows remembers an app's mute for good, so one that is forgotten here would
/// be mute in every call to come: it is written down before it is done, and undone at the next start if it is still there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Owed(Vec<Debt>);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Debt {
    what: What,
    app: String,
    /// The call it was for has ended.
    due: bool,
}

impl Owed {
    /// Those of a file, all of them of calls long gone.
    pub fn from_lines(lines: &[String]) -> Self {
        let mut owed = Owed::default();
        for (what, app) in lines.iter().filter_map(|line| line.split_once('|')) {
            if let Some((what, _)) = What::ALL.iter().find(|w| w.1 == what).filter(|_| !app.is_empty()) {
                owed.set(*what, app, true);
            }
        }
        owed.end(|_| false);
        owed
    }

    pub fn lines(&self) -> Vec<String> {
        self.0.iter().map(|debt| format!("{}|{}", What::ALL[debt.what as usize].1, debt.app)).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The user mutes it here, or lets it be heard again: whoever had muted it, there is nothing to give back then.
    pub fn set(&mut self, what: What, app: &str, muted: bool) {
        self.0.retain(|debt| !debt.is(what, app));
        if muted {
            self.0.push(Debt { what, app: app.to_string(), due: false });
        }
    }

    /// Windows says it is heard: somebody gave it back already, here or in the mixer.
    pub fn heard(&mut self, what: What, app: &str) {
        self.set(what, app, false);
    }

    /// Those of apps that aren't in a call any more are to be given back. (And they stay so, if another call begins first.)
    pub fn end(&mut self, talking: impl Fn(&str) -> bool) {
        self.0.iter_mut().filter(|debt| !talking(&debt.app)).for_each(|debt| debt.due = true);
    }

    /// The app itself has done what the user asked: what Windows does of it is to be given back, with the call still on.
    pub fn let_go(&mut self, what: What, app: &str) {
        self.0.iter_mut().filter(|debt| debt.is(what, app)).for_each(|debt| debt.due = true);
    }

    /// What is to be given back, as soon as Windows has that app's sound in its hands.
    pub fn due(&self) -> Vec<(What, String)> {
        self.0.iter().filter(|debt| debt.due).map(|debt| (debt.what, debt.app.clone())).collect()
    }

    /// What stays mute while the call lasts, whatever new microphone or output its app takes.
    pub fn holds(&self) -> Vec<(What, String)> {
        self.0.iter().filter(|debt| !debt.due).map(|debt| (debt.what, debt.app.clone())).collect()
    }

    pub fn of(&self, what: What) -> bool {
        self.0.iter().any(|debt| debt.what == what)
    }
}

impl Debt {
    fn is(&self, what: What, app: &str) -> bool {
        self.what == what && self.app.eq_ignore_ascii_case(app)
    }
}

/// How the buttons of a call that rings are shown, each by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keys {
    /// Its app says by their colours which one hangs up and which one answers.
    Told { decline: usize, accept: usize },
    /// It doesn't, or there is more than one of a kind (with the camera, without it): each with its own words.
    Words,
}

pub fn keys(buttons: &[Button]) -> Keys {
    let only = |tone| {
        let mut all = buttons.iter().enumerate().filter(|(_, b)| b.tone == tone).map(|(n, _)| n);
        all.next().filter(|_| all.next().is_none())
    };
    match (only(Tone::Bad), only(Tone::Good)) {
        (Some(decline), Some(accept)) if buttons.len() == 2 => Keys::Told { decline, accept },
        _ => Keys::Words,
    }
}

#[cfg(test)]
mod tests {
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
}
