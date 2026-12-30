//! What lumbak does about an administrator's windows, as far as it can be decided without Windows: what the bar may ask of its
//! helper and how that is written, who may reach it, and where it is. `lumbak_platform::admin` does it; the whole of it, and what
//! somebody hostile could get from it, is in `docs/ARCHITECTURE.md`.
//!
//! The helper runs with an administrator's rights, and any program of the user can write to it. So a request is a number and a
//! window, 16 bytes and never a text: there is nothing in it to be misread, nor a way to say more.
use crate::keys::{Action, Wants};
use crate::names::{FOLDER, ID};
use std::path::{Path, PathBuf};

/// Of the requests and their answers. It only goes up when an older helper would take one for something else: the copy there
/// is stays when lumbak updates itself, for changing it takes the user's consent.
pub const PROTOCOL: u32 = 1;
/// (Not `lumbak.exe`: the old lumbak's uninstaller ends whatever is called that.)
pub const EXE: &str = "lumbak-admin.exe";
pub const REQUEST: usize = 16;
pub const ANSWER: usize = 8;

/// What can be done to a window. All there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Minimize,
    Close,
    /// To the front, back from minimised if it is.
    Bring,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// Whoever asks is the bar: these keys are its own also over an administrator's window, for as long as it runs; and those of
    /// the volume, or not.
    Keys(Wants, bool),
    Act(Do, isize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Done,
    /// It isn't a request, or not one for that window.
    No,
    /// The request is of another version.
    Other,
}

impl Ask {
    /// The same as a helper from before Win+Tab and Alt+Tab knows it: one refuses keys it has never heard of, and with them all. None: it is the same.
    pub fn older(self) -> Option<Ask> {
        match self {
            Ask::Keys(w, volume) if w.view || w.tabs => Some(Ask::Keys(Wants { view: false, tabs: false, ..w }, volume)),
            _ => None,
        }
    }

    pub fn bytes(self) -> [u8; REQUEST] {
        let (what, of) = match self {
            Ask::Keys(w, volume) => (1u32, [w.start, w.numbers, w.notes, w.quick, volume, w.view, w.tabs].iter().enumerate().map(|(n, on)| (*on as i64) << n).sum()),
            Ask::Act(Do::Minimize, window) => (2, window as i64),
            Ask::Act(Do::Close, window) => (3, window as i64),
            Ask::Act(Do::Bring, window) => (4, window as i64),
        };
        let mut out = [0; REQUEST];
        out[..4].copy_from_slice(&PROTOCOL.to_le_bytes());
        out[4..8].copy_from_slice(&what.to_le_bytes());
        out[8..].copy_from_slice(&of.to_le_bytes());
        out
    }

    /// What somebody wrote, whoever it was.
    pub fn read(bytes: &[u8]) -> Result<Ask, Answer> {
        let bytes: &[u8; REQUEST] = bytes.try_into().map_err(|_| Answer::No)?;
        let ([a, b, c, d, e, f, g, h], of) = (bytes[..8].try_into().map_err(|_| Answer::No)?, i64::from_le_bytes(bytes[8..].try_into().map_err(|_| Answer::No)?));
        if u32::from_le_bytes([a, b, c, d]) != PROTOCOL {
            return Err(Answer::Other);
        }
        let act = |what| isize::try_from(of).ok().filter(|w| *w != 0).map(|w| Ask::Act(what, w)).ok_or(Answer::No);
        match u32::from_le_bytes([e, f, g, h]) {
            1 if (0..128).contains(&of) => Ok(Ask::Keys(Wants { start: of & 1 != 0, numbers: of & 2 != 0, notes: of & 4 != 0, quick: of & 8 != 0, view: of & 32 != 0, tabs: of & 64 != 0, charms: false }, of & 16 != 0)),
            2 => act(Do::Minimize),
            3 => act(Do::Close),
            4 => act(Do::Bring),
            _ => Err(Answer::No),
        }
    }
}

impl Answer {
    pub fn bytes(self) -> [u8; ANSWER] {
        let mut out = [0; ANSWER];
        out[..4].copy_from_slice(&PROTOCOL.to_le_bytes());
        out[4] = self as u8;
        out
    }

    /// (One that makes no sense is of another version.)
    pub fn read(bytes: [u8; ANSWER]) -> Answer {
        match (bytes[..4] == PROTOCOL.to_le_bytes(), bytes[4]) {
            (true, 0) => Answer::Done,
            (true, 1) => Answer::No,
            _ => Answer::Other,
        }
    }
}

/// A key's action as the helper tells it to the bar: a number, and never which key it was.
pub fn told(action: Action) -> usize {
    match action {
        Action::Start => 1,
        Action::Notes => 2,
        Action::Quick => 3,
        Action::Volume(steps) => (5 + steps.signum()) as usize,
        Action::Button(n) => 10 + n,
        Action::View => 7,
        Action::Tab { back } => 8 + back as usize,
        Action::Charms => 20,
    }
}

pub fn heard(told: usize) -> Option<Action> {
    match told {
        1 => Some(Action::Start),
        2 => Some(Action::Notes),
        3 => Some(Action::Quick),
        4..=6 => Some(Action::Volume(told as i8 - 5)),
        7 => Some(Action::View),
        8 | 9 => Some(Action::Tab { back: told == 9 }),
        10..=19 => Some(Action::Button(told - 10)),
        20 => Some(Action::Charms),
        _ => None,
    }
}

// ---- Who is who, and where

/// A user, as Windows writes them ("S-1-5-21-…"). It goes in a path, in a task and in descriptors of who may do what, so it
/// is made only of what one is made of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sid(String);

impl Sid {
    pub fn parse(text: &str) -> Option<Sid> {
        let parts = text.strip_prefix("S-1-")?;
        let number = |part: &str| !part.is_empty() && part.len() <= 10 && part.bytes().all(|b| b.is_ascii_digit());
        // (A person's has several; the short ones are groups and services.)
        (text.len() <= 184 && parts.split('-').count() >= 4 && parts.split('-').all(number)).then(|| Sid(text.into()))
    }
}

impl std::fmt::Display for Sid {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a process of this file was started for, by its flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    /// The helper itself: what the task starts.
    Helper(Sid),
    /// With the user's consent: put the helper in its place, or take it away.
    On(Sid),
    Off(Sid),
}

const HELPER: &str = "--admin-helper";
const ON: &str = "--admin-on";
const OFF: &str = "--admin-off";

impl Role {
    /// None: none of it. An error: it says so, and wrongly.
    pub fn of(args: &[String]) -> Option<Result<Role, ()>> {
        let role = match args.first()?.as_str() {
            HELPER => Role::Helper,
            ON => Role::On,
            OFF => Role::Off,
            _ => return None,
        };
        Some(match args {
            [_, sid] => Sid::parse(sid).map(role).ok_or(()),
            _ => Err(()),
        })
    }

    pub fn args(&self) -> String {
        match self {
            Role::Helper(sid) => format!("{HELPER} {sid}"),
            Role::On(sid) => format!("{ON} {sid}"),
            Role::Off(sid) => format!("{OFF} {sid}"),
        }
    }
}

/// The helper's folder, under that of the programs. One for each user: another's copy is never touched.
pub fn folder(programs: &Path, sid: &Sid) -> PathBuf {
    programs.join(FOLDER).join(&sid.0)
}

pub fn task(sid: &Sid) -> String {
    format!("{ID} helper ({sid})")
}

/// Pipes are of the whole PC: one for each user and session.
pub fn pipe(sid: &Sid, session: u32) -> String {
    format!(r"\\.\pipe\{ID}-admin-{sid}-{session}")
}

// ---- Who may do what (Windows' SDDL)

/// The folder and the program: the administrators' and Windows' to change, everybody's to read and run. It takes nothing from
/// the folder above, and what is in it takes this.
pub const PLACE: &str = "O:BAG:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)";

/// The task: its user may see it and start it, and not change what it starts.
pub fn task_rights(sid: &Sid) -> String {
    format!("O:BAG:BAD:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;GRGX;;;{sid})")
}

/// Whether the task ended up being the administrators' or Windows' own. Whoever owns a thing can change who may do what
/// with it, whatever it says.
pub fn is_theirs(rights: &str) -> bool {
    rights.starts_with("O:BA") || rights.starts_with("O:SY")
}

/// The pipe: this user's, and nobody below an ordinary program (a web page's process, a Store app).
pub fn pipe_rights(sid: &Sid) -> String {
    format!("D:P(A;;GRGW;;;{sid})S:(ML;;NWNR;;;ME)")
}

/// The task that starts the helper, only when it is asked to: the bar does. `HighestAvailable` is what makes it an
/// administrator's. (A program can't ask for that but as one already.) Its path has nothing in it for the user's own
/// variables to change.
pub fn task_xml(exe: &Path, sid: &Sid) -> String {
    let exe = exe.display().to_string().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let args = Role::Helper(sid.clone()).args();
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Lets lumbak work with administrators' windows. Its settings, System.</Description></RegistrationInfo>
  <Triggers />
  <Principals><Principal id="Author"><UserId>{sid}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>"{exe}"</Command><Arguments>{args}</Arguments></Exec></Actions>
</Task>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sid() -> Sid {
        Sid::parse("S-1-5-21-1111111111-2222222222-3333333333-1001").unwrap()
    }

    #[test]
    fn what_is_asked_is_what_is_read() {
        let keys = Wants { start: true, numbers: false, notes: true, quick: true, view: true, tabs: false, charms: false };
        let older = Ask::Keys(Wants { view: false, ..keys }, true);
        assert_eq!((Ask::Keys(keys, true).older(), older.older(), Ask::Act(Do::Close, 7).older()), (Some(older), None, None));
        for ask in [Ask::Keys(Wants { tabs: true, ..Wants::default() }, false), Ask::Keys(keys, false), Ask::Keys(Wants::default(), true), Ask::Act(Do::Minimize, 0x1234), Ask::Act(Do::Close, isize::MAX), Ask::Act(Do::Bring, 1)] {
            assert_eq!(Ask::read(&ask.bytes()), Ok(ask));
        }
        for answer in [Answer::Done, Answer::No, Answer::Other] {
            assert_eq!(Answer::read(answer.bytes()), answer);
        }
    }

    #[test]
    fn what_is_no_request_is_refused() {
        let good = Ask::Act(Do::Close, 7).bytes();
        for n in 0..REQUEST {
            assert_eq!(Ask::read(&good[..n]), Err(Answer::No));
        }
        assert_eq!(Ask::read(&[&good[..], &[0]].concat()), Err(Answer::No));
        let with = |what: u32, of: i64| [&PROTOCOL.to_le_bytes()[..], &what.to_le_bytes(), &of.to_le_bytes()].concat();
        // Nothing before the first, nothing past the last, no window, and keys nobody knows.
        for (what, of) in [(0, 7), (5, 7), (u32::MAX, 7), (2, 0), (3, 0), (4, 0), (1, 128), (1, -1)] {
            assert_eq!(Ask::read(&with(what, of)), Err(Answer::No), "{what} {of}");
        }
    }

    /// Whatever 16 bytes they are, all it can come to is one of the few things there are.
    #[test]
    fn any_bytes_come_to_one_of_the_few_things_there_are() {
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        for _ in 0..20_000 {
            let mut bytes = [0; REQUEST];
            for part in bytes.chunks_mut(8) {
                seed = (seed ^ (seed << 13)).wrapping_mul(0x2545_F491_4F6C_DD1D) ^ (seed >> 7);
                part.copy_from_slice(&seed.to_le_bytes());
            }
            bytes[..4].copy_from_slice(&PROTOCOL.to_le_bytes());
            bytes[5..8].fill(0);
            if let Ok(ask) = Ask::read(&bytes) {
                assert_eq!(ask.bytes(), bytes);
            }
        }
    }

    #[test]
    fn another_version_is_told_apart() {
        let mut asked = Ask::Act(Do::Close, 7).bytes();
        asked[0] += 1;
        assert_eq!(Ask::read(&asked), Err(Answer::Other));
        let mut said = Answer::Done.bytes();
        said[0] += 1;
        assert_eq!(Answer::read(said), Answer::Other);
    }

    #[test]
    fn each_action_goes_and_comes() {
        for action in (0..10).map(Action::Button).chain([Action::Start, Action::Notes, Action::Quick, Action::View, Action::Charms, Action::Tab { back: false }, Action::Tab { back: true }, Action::Volume(-1), Action::Volume(0), Action::Volume(1)]) {
            assert_eq!(heard(told(action)), Some(action));
        }
        assert!([0, 21, usize::MAX].iter().all(|n| heard(*n).is_none()));
    }

    #[test]
    fn a_user_is_only_what_one_is_made_of() {
        for bad in ["", "S-1-", "S-1-5-18", "S-1-5-21-1-2-3-1001)(A;;FA;;;WD", r"S-1-5-21-1-2-..\..", "S-1-5-21-1-2-3-", "S-1-5-21-1--3-4", "s-1-5-21-1-2-3-4", "S-1-5-21-1-2-3-12345678901", "S-1-5-21-1-2-3-4 --x"] {
            assert_eq!(Sid::parse(bad), None, "{bad}");
        }
        assert_eq!(Sid::parse(&sid().to_string()), Some(sid()));
    }

    #[test]
    fn a_role_has_its_user_and_nothing_else() {
        let of = |args: &str| Role::of(&args.split(' ').map(String::from).collect::<Vec<_>>());
        for role in [Role::Helper(sid()), Role::On(sid()), Role::Off(sid())] {
            assert_eq!(of(&role.args()), Some(Ok(role.clone())));
            assert_eq!(of(&format!("{} more", role.args())), Some(Err(())));
        }
        assert_eq!((of("--admin-on"), of("--admin-off S-1-1-0"), of("--take"), Role::of(&[])), (Some(Err(())), Some(Err(())), None, None));
    }

    #[test]
    fn the_task_starts_the_copy_in_its_place_and_nothing_starts_it_by_itself() {
        let exe = folder(Path::new(r"C:\Program Files"), &sid()).join(EXE);
        let xml = task_xml(&exe, &sid());
        assert!(xml.contains(&format!(r#"<Command>"C:\Program Files\lumbak\{}\lumbak-admin.exe"</Command><Arguments>--admin-helper {}</Arguments>"#, sid(), sid())));
        assert!(xml.contains("<Triggers />") && xml.contains("HighestAvailable") && !xml.contains(['%', '$']));
    }

    #[test]
    fn its_user_can_start_the_task_and_not_change_it() {
        assert_eq!(task_rights(&sid()).matches(&sid().to_string()).count(), 1);
        assert!(task_rights(&sid()).contains(&format!("(A;;GRGX;;;{})", sid())));
        assert!(is_theirs("O:BAG:S-1-5-21-1-2-3-513D:P") && is_theirs("O:SYG:SYD:") && !is_theirs(&format!("O:{}G:BAD:", sid())) && !is_theirs(""));
    }
}
