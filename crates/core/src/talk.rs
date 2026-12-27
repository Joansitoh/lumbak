//! The calls of the apps people talk with: which apps those are, when a call of theirs has begun and ended, and what lumbak
//! has muted of them and must give back. All it goes by is that such an app is hearing a microphone, which Windows tells
//! (`lumbak_platform::talk`): no app is asked anything.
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
    let file = app.rsplit(['\\', '/', ':']).next().unwrap_or_default();
    file.strip_suffix(".exe").is_some_and(|name| PROGRAMS.contains(&name))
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
