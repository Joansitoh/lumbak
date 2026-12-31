//! `--fake-vault`: two managers that aren't there, with some forty entries of invented people on invented sites, and an answer to all that is
//! asked of them. No password manager, browser nor anything of Windows' vault is looked at. The master password is always "demo", and
//! so is the API key; every code of a second step is 123456. What a new one asks for, or how it fails, is by the name written before
//! the @ of its address: `step`, `mail`, `yubikey`, `device`, `nothere`, `offline`, `wait`, `changed`, `nopassword`; with any other
//! it opens. With `company` it is signed in to on its company's page, and so are all with `--fake-vault company`; with `refused` only its password is, and that says so. **No
//! browser opens**: it comes back by itself a moment after, and with `company.` before any of the steps, or of `another`, `denied`, `late`, `devices`, `connector` or `unset`,
//! with that. Bringing them again goes well the first time, and then there is no connection, it is asked to wait, it has changed and
//! it wants a new sign-in, one after another. What is changed in them stays changed while lumbak runs, and how that fails is by its name too: an item, or a
//! folder, whose first word is `offline`, `wait`, `changed`, `conflict`, `refused`, `gone`, `unsure` or `signin` as it is saved ([`changed`]).
use crate::bar::vault_view::Holds;
use lumbak_core::vault::write::Write;
use lumbak_core::vault::{Ask, Entry, Fail, Field, Fixed, Held, Kind, Secret, Stage, Step, Told, Wrote};
use lumbak_platform::hello::Click;
use lumbak_core::vault::{Place, Sort};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

mod changed;
use changed::{Changed, fixed, id};

const MASTER: &str = "demo";
const CODE: &str = "123456";
/// How long everything takes to be answered.
const TAKES: Duration = Duration::from_millis(700);

/// An invented vault, open.
pub struct Kept(pub Vec<Entry>);

/// Where they are kept: the last folder has none.
static PLACES: LazyLock<Vec<Place>> = LazyLock::new(|| {
    let place = |n, sort, name: &str, of| Place { id: id(n, true), sort, name: name.into(), of };
    let all = [
        ("At home", Sort::Folder, None), ("Free time", Sort::Folder, None), ("Something with a name that doesn't fit", Sort::Folder, None), ("Old things", Sort::Folder, None),
        ("Harbour club", Sort::Organisation, None), ("Boats", Sort::Collection, Some(4)), ("Treasury", Sort::Collection, Some(4)),
    ];
    all.into_iter().enumerate().map(|(n, (name, sort, of))| place(n, sort, name, of)).collect()
});

/// Which of those each is in.
fn within(n: usize) -> Vec<usize> {
    match n {
        _ if n % 13 == 7 => vec![4, 5],
        _ if n % 13 == 10 => vec![4, 5, 6],
        _ if n % 4 == 3 => vec![],
        _ => vec![n % 4],
    }
}

impl Held for Kept {
    fn entries(&self) -> &[Entry] { &self.0 }

    fn places(&self) -> &[Place] { &PLACES }

    fn open(&self, entry: usize, field: Field) -> Option<Secret> {
        let of = self.0.get(entry)?;
        let text = match field {
            Field::User => of.user.clone(),
            Field::Password if !of.password => return None,
            Field::Password => format!("Made-up-{}-{entry}", ["lantern", "copper", "harbour", "violet"][entry % 4]),
            Field::Code if !of.code => return None,
            Field::Code => format!("otpauth://totp/made-up?secret=MADEUPKEY{}", ["A", "B", "C", "D"][entry % 4].repeat(entry % 7 + 7)),
            Field::Notes => "Nobody wrote this note.\n\nIt is here to see how one with some lines is shown, and one of them long enough not to fit.".into(),
            Field::Extra(n) if of.extras.get(n)?.1 => format!("{:04}", entry * 37 + n),
            Field::Extra(n) if of.extras[n].0 == "Expiry year" => "2031".into(),
            Field::Extra(_) => "It can be seen".into(),
        };
        Some(Secret::new(text))
    }
}

/// So many of them: the first forty as a person would have them.
pub fn entries(many: usize) -> Vec<Entry> {
    let names = ["Aurora Bank", "Bakery club", "Camping tickets", "Dentist", "Electricity", "Film nights", "Garden shop", "Harbour library", "Ice rink", "Jazz radio", "Kayak rental", "Language school", "Mountain huts", "Nursery", "Orchestra", "Parcel tracker", "Quiz league", "Recipe box", "Ski passes", "Train tickets", "University", "Vineyard", "Water company", "Xylophone forum", "Yoga studio", "Zoo membership"];
    let people = ["vera.montes", "tomas.rey", "ines.vidal", "leo.marsh"];
    (0..many).map(|n| {
        let name = names[n % names.len()];
        let site = name.to_lowercase().replace(' ', "-");
        let plain = Entry { id: id(n, false), kind: Kind::Login, name: if n < names.len() { name.into() } else { format!("{name} {}", n / names.len() + 1) }, user: format!("{}@example.com", people[n % 4]), sites: vec![format!("https://{site}.example.com/sign-in")], password: true, code: n % 5 == 0, notes: n % 7 == 0, extras: vec![], passkey: n % 11 == 4, favourite: matches!(n, 0 | 9 | 19), again: n == 12, places: within(n), ..Entry::default() };
        let one = match n {
            3 => Entry { extras: vec![("Patient number".into(), false), ("PIN".into(), true)], ..plain },
            4 => Entry { files: 2, ..plain },
            8 => Entry { user: String::new(), ..plain },
            16 => Entry { name: "A quiz league with a name as long as nobody would ever give one".into(), user: "somebody.with.a.very.long.name@mail.example.com".into(), sites: vec!["androidapp://com.example.quiz".into(), "quiz.example.com".into()], ..plain },
            27 => Entry { kind: Kind::Card, name: "Blue card".into(), user: String::new(), sites: vec![], password: false, code: false, extras: vec![("Number".into(), true), ("Expiry year".into(), false), ("Security code".into(), true)], ..plain },
            28 => Entry { kind: Kind::Identity, name: "Vera, at home".into(), user: String::new(), sites: vec![], password: false, code: false, extras: vec![("Address".into(), false)], ..plain },
            29 => Entry { kind: Kind::Note, name: "Wi-Fi of the cabin".into(), user: String::new(), sites: vec![], password: false, code: false, notes: true, ..plain },
            30 => Entry { kind: Kind::Key, name: "Server at home".into(), user: String::new(), sites: vec![], password: false, code: false, extras: vec![("Public key".into(), false), ("Private key".into(), true)], ..plain },
            31 => Entry { kind: Kind::Unread, name: "Something newer".into(), user: String::new(), sites: vec![], password: false, code: false, notes: false, ..plain },
            // (Its organisation lends it.)
            20 => Entry { fixed: Some(Fixed::Lent), ..plain },
            _ => plain,
        };
        Entry { fixed: one.fixed.or(fixed(one.kind)), ..one }
    }).collect()
}

/// What comes a moment after it was asked for.
#[derive(Clone, Copy)]
enum Then {
    New(Stage, Option<Fail>),
    /// The browser is back.
    Back,
    Connected,
    Opens(u32, Option<Fail>),
    Checked(u32, bool),
    Brought(u32),
    Wrote(u32),
}

pub struct Fake {
    told: Vec<Told>,
    waits: Vec<(Instant, Then)>,
    takes: Duration,
    /// How many each has, how many times they were brought, and what the new one's address asks for.
    many: usize,
    brought: usize,
    wants: String,
    /// All of them come in through their company, and the new one does.
    company: bool,
    through: bool,
    /// What is being saved; what each vault has by now; and whether the master password was just given again.
    writing: Option<Write>,
    has: Vec<(u32, Arc<Changed>)>,
    proved: bool,
}

impl Fake {
    /// As the flag says: `open`, `locked`, `many` (two, one of them locked), or none connected yet; and `company`, none either, and they come in through theirs.
    pub fn begin(how: &str) -> Fake {
        eprintln!("fake vault: the master password is \"{MASTER}\", and a second step's code {CODE}");
        let mut fake = Fake::new(how, 40);
        fake.takes = TAKES;
        fake
    }

    /// Everything is answered at the next [`Holds::came`].
    pub fn new(how: &str, many: usize) -> Fake {
        let mut fake = Fake { told: Vec::new(), waits: Vec::new(), takes: Duration::ZERO, many, brought: 0, wants: String::new(), company: how == "company", through: false, writing: None, has: Vec::new(), proved: false };
        if matches!(how, "open" | "locked" | "many") {
            let one = fake.vault(1, "Bitwarden", how != "locked");
            fake.told.push(one);
        }
        if how == "many" {
            let two = fake.vault(2, "Office", false);
            fake.told.push(two);
        }
        fake
    }

    fn vault(&mut self, id: u32, name: &str, open: bool) -> Told {
        let one = Told { id, name: name.into(), stage: Stage::Locked { hello: true }, company: false, fail: None, checked: false, wrote: Wrote::Nothing, hello: Some(true), held: None };
        if open { self.opened(one) } else { one }
    }

    fn opened(&mut self, one: Told) -> Told {
        let as_of = lumbak_platform::ai::now() as u64;
        let has = match self.has.iter().find(|(id, _)| *id == one.id) {
            Some((_, has)) => has.clone(),
            None => {
                let new = Arc::new(Changed::new(if one.id == 2 { self.many.min(6) } else { self.many }));
                self.has.push((one.id, new.clone()));
                new
            }
        };
        Told { stage: Stage::Open { as_of, sign_in: false }, fail: None, held: Some(has), ..one }
    }

    fn later(&mut self, then: Then) {
        // (Whoever is in the browser takes longer.)
        let takes = self.takes * if matches!(then, Then::Back) { 8 } else { 1 };
        self.waits.push((Instant::now() + takes, then));
        if !takes.is_zero() {
            lumbak_core::aside::spawn(move || {
                std::thread::sleep(takes);
                crate::post(crate::WM_VAULT);
            });
        }
    }

    /// The one being connected is so now.
    fn coming(&mut self, stage: Stage, fail: Option<Fail>) {
        self.told.retain(|one| one.id != 0);
        self.told.insert(0, Told { id: 0, name: "Bitwarden".into(), stage, company: self.through, fail, checked: false, wrote: Wrote::Nothing, hello: None, held: None });
    }
}

/// What the name before the @ asks for.
fn steps(wants: &str) -> Option<Step> {
    wants.split('.').find_map(|word| Some(match word {
        "step" => Step::Authenticator,
        "mail" => Step::Mail,
        "yubikey" => Step::YubiKey,
        "device" => Step::NewDevice,
        "nothere" => Step::NotHere,
        _ => return None,
    }))
}

impl Fake {
    fn is_for(&mut self, email: &str) {
        self.wants = email.split('@').next().unwrap_or_default().to_string();
    }

    /// Past the second step.
    fn enters(&self) -> Then {
        if self.through { Then::New(Stage::Needs(Step::Master), None) } else { Then::Connected }
    }

    fn wrote(&mut self, id: u32) {
        let Some((what, n)) = self.writing.take().zip(self.has.iter().position(|(of, _)| *of == id)) else { return };
        let secret = matches!(what, Write::Save(_) | Write::Trash(_));
        let (new, said) = self.has[n].1.after(what);
        let Some(one) = self.told.iter_mut().find(|one| one.id == id && one.wrote == Wrote::Saving) else { return };
        if let Some(new) = new {
            self.has[n].1 = Arc::new(new);
            one.held = Some(self.has[n].1.clone());
        }
        if let (Err(Fail::SignIn), Stage::Open { sign_in, .. }) = (&said, &mut one.stage) {
            *sign_in = true;
        }
        self.proved &= said.is_err() || !secret;
        one.wrote = said.map_or_else(Wrote::Not, |id| Wrote::Saved(Some(id)));
    }
}

impl Holds for Fake {
    fn told(&self) -> Vec<Told> { self.told.clone() }

    fn asks(&mut self, id: u32, what: Ask, _: Option<Click>) {
        let right = |secret: &Secret, is: &str| if secret.text() == is { None } else { Some(Fail::Wrong) };
        if id == 0 {
            let step = steps(&self.wants);
            let then = match what {
                Ask::Look { email, .. } => {
                    self.is_for(&email);
                    self.through = self.company || self.wants.split('.').any(|word| word == "company");
                    Then::New(if self.through { Stage::Browser } else { Stage::Nothing }, None)
                }
                Ask::Company(Some((_, email))) => {
                    self.is_for(&email);
                    self.through = true;
                    Then::New(Stage::Browser, None)
                }
                Ask::Page => return,
                Ask::Connect { email, password, .. } => {
                    self.is_for(&email);
                    self.through = false;
                    let fail = match &self.wants[..] {
                        "offline" => Some(Fail::Offline),
                        "wait" => Some(Fail::Wait),
                        "changed" => Some(Fail::Changed),
                        "nopassword" => Some(Fail::NoPassword),
                        "refused" => Some(Fail::Company),
                        _ => right(&password, MASTER),
                    };
                    match (fail, steps(&self.wants)) {
                        (Some(fail), _) => Then::New(Stage::Nothing, Some(fail)),
                        (None, Some(step)) => Then::New(Stage::Needs(step), None),
                        (None, None) => Then::Connected,
                    }
                }
                Ask::Step(password) if self.told.iter().any(|one| one.id == 0 && one.stage == Stage::Needs(Step::Master)) => right(&password, MASTER).map_or(Then::Connected, |fail| Then::New(Stage::Needs(Step::Master), Some(fail))),
                Ask::Step(code) => match (right(&code, CODE), step) {
                    (Some(fail), Some(step)) => Then::New(Stage::Needs(step), Some(fail)),
                    _ => self.enters(),
                },
                Ask::ApiKey { secret, .. } => right(&secret, MASTER).map_or(self.enters(), |fail| Then::New(Stage::Needs(Step::NotHere), Some(fail))),
                _ => {
                    self.told.retain(|one| one.id != 0);
                    self.waits.retain(|(_, then)| !matches!(then, Then::New(..) | Then::Back | Then::Connected));
                    return;
                }
            };
            self.coming(Stage::Working, None);
            return self.later(then);
        }
        let Some(one) = self.told.iter_mut().find(|one| one.id == id) else { return };
        (one.fail, one.checked) = (None, false);
        let saving = one.wrote == Wrote::Saving;
        if !saving {
            one.wrote = Wrote::Nothing;
        }
        let then = match what {
            Ask::Write(_) if saving || one.held.is_none() => return,
            Ask::Write(what) => {
                if !self.proved && self.has.iter().any(|(of, has)| *of == id && has.wants(&what)) {
                    one.wrote = Wrote::Not(Fail::Again);
                    return;
                }
                (one.wrote, self.writing) = (Wrote::Saving, Some(what));
                return self.later(Then::Wrote(id));
            }
            Ask::Leave => {
                if matches!(one.stage, Stage::Working | Stage::Browser) && one.held.is_some() {
                    one.stage = Stage::Open { as_of: lumbak_platform::ai::now() as u64, sign_in: true };
                }
                return;
            }
            Ask::Company(_) => {
                one.stage = Stage::Browser;
                return self.later(Then::Back);
            }
            Ask::Lock => {
                (one.wrote, self.writing, self.proved) = (Wrote::Nothing, None, false);
                (one.held, one.stage) = (None, Stage::Locked { hello: one.hello == Some(true) });
                return;
            }
            Ask::Forget => return self.told.retain(|one| one.id != id),
            Ask::UseHello(on) => {
                one.hello = Some(on);
                return;
            }
            // (With "weaker" it wants the password to go through less, and to be told that it was the user.)
            Ask::Unlock(password) if password.text() == "weaker" => Then::Opens(id, Some(Fail::Weaker)),
            Ask::Unlock(password) | Ask::Weaker(password) => Then::Opens(id, right(&password, MASTER)),
            Ask::Hello => Then::Opens(id, None),
            Ask::Check(password) => Then::Checked(id, password.text() == MASTER),
            Ask::Sync => Then::Brought(id),
            Ask::Look { .. } | Ask::Page | Ask::Connect { .. } | Ask::Step(_) | Ask::ApiKey { .. } => return,
        };
        one.stage = Stage::Working;
        self.later(then);
    }

    fn came(&mut self) {
        let now = Instant::now();
        let due: Vec<Then> = self.waits.iter().filter(|(at, _)| *at <= now).map(|(_, then)| *then).collect();
        self.waits.retain(|(at, _)| *at > now);
        for then in due {
            let id = match then {
                Then::New(stage, fail) => {
                    self.coming(stage, fail);
                    if stage == Stage::Browser {
                        self.later(Then::Back);
                    }
                    continue;
                }
                Then::Back => {
                    let fail = self.wants.split('.').find_map(|word| Some(match word {
                        "another" => Fail::Other,
                        "denied" => Fail::Denied,
                        "late" => Fail::Late,
                        "devices" => Fail::Devices,
                        "connector" => Fail::Connector,
                        "unset" => Fail::NoPassword,
                        _ => return None,
                    }));
                    let next = steps(&self.wants).unwrap_or(Step::Master);
                    // (Or it is one there is, that is signed in to again and needs no more.)
                    match self.told.iter().position(|one| one.stage == Stage::Browser) {
                        Some(n) if self.told[n].id != 0 => self.told[n] = self.opened(self.told[n].clone()),
                        Some(_) => self.coming(if fail.is_some() { Stage::Nothing } else { Stage::Needs(next) }, fail),
                        None => {}
                    }
                    continue;
                }
                Then::Connected => {
                    self.told.retain(|one| one.id != 0);
                    let id = self.told.iter().map(|one| one.id).max().unwrap_or(0) + 1;
                    let new = Told { hello: Some(false), company: self.through, ..self.vault(id, "Bitwarden", true) };
                    self.told.push(new);
                    continue;
                }
                Then::Wrote(id) => {
                    self.wrote(id);
                    continue;
                }
                Then::Opens(id, _) | Then::Checked(id, _) | Then::Brought(id) => id,
            };
            let Some(n) = self.told.iter().position(|one| one.id == id && one.stage == Stage::Working) else { continue };
            let one = self.told[n].clone();
            self.proved |= matches!(then, Then::Checked(_, true));
            let open = Stage::Open { as_of: lumbak_platform::ai::now() as u64, sign_in: false };
            self.told[n] = match then {
                Then::Opens(_, None) => self.opened(one),
                // (It was open, and wanted a new sign-in.)
                Then::Opens(_, fail) if one.held.is_some() => Told { stage: Stage::Open { as_of: lumbak_platform::ai::now() as u64, sign_in: true }, fail, ..one },
                Then::Opens(_, fail) => Told { stage: Stage::Locked { hello: one.hello == Some(true) }, fail, ..one },
                Then::Checked(_, right) => Told { stage: open, checked: right, fail: (!right).then_some(Fail::Wrong), ..one },
                _ => {
                    self.brought += 1;
                    let yesterday = Stage::Open { as_of: lumbak_platform::ai::now() as u64 - 86_400, sign_in: self.brought.is_multiple_of(5) };
                    match self.brought % 5 {
                        1 => self.opened(one),
                        2 => Told { stage: yesterday, fail: Some(Fail::Offline), ..one },
                        3 => Told { stage: yesterday, fail: Some(Fail::Wait), ..one },
                        4 => Told { stage: yesterday, fail: Some(Fail::Changed), ..one },
                        _ => Told { stage: yesterday, ..one },
                    }
                }
            };
        }
    }
}
