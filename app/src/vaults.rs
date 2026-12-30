//! Who holds the user's vaults of passwords: what is asked of each, how it is, and when it locks. What is seen of them is told in [`Told`]s, a new list at each
//! change, and what the user asks comes back as an [`Ask`] with its number.
//!
//! **At rest there is nothing**: no thread, no connection, and a timer only while one is open. What takes a while ([`work`]) goes on a thread that ends with it, and
//! leaves word for the loop. Locking waits for none of them: what comes after is let go of ([`Turn`]), and it is at once also in the middle of a call of Windows' ([`hears`]).
//!
//! A trial has no vault (`lock::Real`), and nothing here says anything on stderr.
use lumbak_core::line_up::LineUp;
use crate::bar::vault_view::Holds;
use lumbak_core::vault::ciphers::Raw;
use lumbak_core::vault::door::Request;
use lumbak_core::vault::item::Opened;
use lumbak_core::vault::lock::{After, Lock, Real, Sign};
use lumbak_core::vault::write::Write;
use lumbak_core::vault::{Ask, Fail, Held, Id, Secret, Stage, Step, Told, Wrote, company};
use lumbak_platform::back::Port;
use lumbak_platform::hello::{self, Click, Refused};
use lumbak_platform::{ai, awake, vault_file, vaults as asked};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

mod work;
use work::{Pending, Work};

/// A copy older than this is brought again when its vault opens, or is used, s. (And no sooner after one that couldn't be.)
const OLD: u64 = 10 * 60;
/// What a sign-in waits for the user, in their browser and at each of its steps.
const WAITS: Duration = Duration::from_secs(company::WAITS);

/// What there is outside: the user's own, or a made-up one in the tests.
trait Outside: Send + Sync {
    fn carry(&self, what: &Request) -> Result<(u32, Raw), Fail>;
    fn seal(&self, vault: u32, key: &dyn Fn() -> Option<Raw>, click: Click) -> Result<Vec<u8>, Refused>;
    fn unseal(&self, vault: u32, sealed: &[u8], click: Click) -> Result<Raw, Refused>;
    /// Where the browser comes back to, from the page of the user's company. None: there is nowhere.
    fn port(&self) -> Option<Port>;
    fn opens(&self, page: &Secret);
    /// Windows Hello has no key for it any more.
    fn unname(&self, vault: u32) -> bool;
    /// This PC has a Windows Hello.
    fn able(&self) -> bool;
    /// Windows tells when it is locked. Until it does nothing is opened: it would stay so with Windows locked.
    fn hears(&self) -> bool;
}

impl Outside for Real {
    fn carry(&self, what: &Request) -> Result<(u32, Raw), Fail> {
        asked::carry(self, what)
    }
    fn seal(&self, vault: u32, key: &dyn Fn() -> Option<Raw>, click: Click) -> Result<Vec<u8>, Refused> {
        hello::start(self, vault, key, click)
    }
    fn unseal(&self, vault: u32, sealed: &[u8], click: Click) -> Result<Raw, Refused> {
        hello::open(self, vault, sealed, click)
    }
    fn port(&self) -> Option<Port> {
        asked::port(self)
    }
    fn opens(&self, page: &Secret) {
        asked::opens(self, page);
    }
    fn unname(&self, vault: u32) -> bool {
        hello::forget(self, vault)
    }
    fn able(&self) -> bool {
        hello::able(self)
    }
    fn hears(&self) -> bool {
        awake::hears_locks()
    }
}

// ---- What locks them, from wherever it is heard

/// What a window's procedure and the workers share with whoever holds the vaults.
struct Watch {
    turns: Mutex<Vec<Weak<Turn>>>,
    /// For the loop: what was heard since it last looked.
    signs: Mutex<Vec<Sign>>,
    /// One at a time at the copies: what is forgotten isn't written again by who was late.
    disk: Mutex<()>,
}

static WATCH: Watch = Watch::new();

fn held<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Watch {
    const fn new() -> Watch {
        Watch { turns: Mutex::new(Vec::new()), signs: Mutex::new(Vec::new()), disk: Mutex::new(()) }
    }

    fn hears(&self, sign: Sign) {
        if sign != Sign::WindowsUnlocked {
            held(&self.turns).drain(..).filter_map(|turn| turn.upgrade()).for_each(|turn| turn.end());
        }
        held(&self.signs).push(sign);
    }
}

/// Something that locks them all happened. **Their keys are gone when this returns**, and whatever is being opened won't be. It asks Windows nothing and waits for
/// nobody, so a window's procedure may call it. (The names go right after, when the loop is told: whoever shows them may be in the middle of it.)
pub fn hears(sign: Sign) {
    WATCH.hears(sign);
    if sign != Sign::WindowsUnlocked {
        crate::bar::vault_view::LOCKS.fetch_add(1, SeqCst);
    }
    crate::post(crate::WM_VAULT);
}

/// The same with the session's lock, whenever `awake` says that something changed.
pub fn windows() {
    static AWAY: AtomicBool = AtomicBool::new(false);
    let away = awake::locked();
    if AWAY.swap(away, SeqCst) != away {
        hears(if away { Sign::WindowsLocked } else { Sign::WindowsUnlocked });
    }
}

/// What can be emptied, whoever has it.
trait Shuts: Send + Sync {
    fn shut(&self);
}

impl Shuts for Opened {
    fn shut(&self) {
        Opened::shut(self);
    }
}

/// A key on its way, that is dropped as soon as its turn is over.
struct Safe<T>(Mutex<Option<T>>);

impl<T: Send> Shuts for Safe<T> {
    fn shut(&self) {
        *held(&self.0) = None;
    }
}

impl<T> Safe<T> {
    /// None: its turn is over.
    fn with<R>(&self, does: impl FnOnce(&T) -> R) -> Option<R> {
        held(&self.0).as_ref().map(does)
    }

    /// Out of it, for what takes a while: whoever locks waits for nobody.
    fn taken(&self) -> Option<T> {
        held(&self.0).take()
    }
}

/// From when a vault is locked until it is locked again: all that is asked of it, and all that is open of it. Once it is over its keys are gone, also those that a
/// worker has while it waits for a server, and whatever comes of what was asked is let go of.
struct Turn {
    off: AtomicBool,
    has: Mutex<Vec<Weak<dyn Shuts>>>,
    /// Who brings it and who changes it, one after the other, **up to having said so**: an older one never comes after a newer.
    line: Mutex<()>,
    /// The vault as whoever was in it last left it: the one there was when something was asked may be gone by the time it is its turn.
    last: Mutex<Weak<Opened>>,
    watch: &'static Watch,
}

impl Turn {
    fn new(watch: &'static Watch) -> Arc<Turn> {
        let turn = Arc::new(Turn { off: AtomicBool::new(false), has: Mutex::default(), line: Mutex::new(()), last: Mutex::default(), watch });
        let mut turns = held(&watch.turns);
        turns.retain(|one| one.strong_count() > 0);
        turns.push(Arc::downgrade(&turn));
        turn
    }

    fn over(&self) -> bool {
        self.off.load(SeqCst)
    }

    fn end(&self) {
        self.off.store(true, SeqCst);
        held(&self.has).drain(..).filter_map(|one| one.upgrade()).for_each(|one| one.shut());
    }

    /// One thing more that goes with it. None: it is over, and so is that. (Looked at under the same lock that [`Turn::end`] takes after saying so: there is no moment
    /// between the two.)
    fn has<T: Shuts + 'static>(&self, one: T) -> Option<Arc<T>> {
        let mut has = held(&self.has);
        has.retain(|one| one.strong_count() > 0);
        (!self.over()).then(|| {
            let one = Arc::new(one);
            let weak: Weak<T> = Arc::downgrade(&one);
            has.push(weak);
            one
        })
    }

    fn key<T: Send + 'static>(&self, key: T) -> Option<Arc<Safe<T>>> {
        self.has(Safe(Mutex::new(Some(key))))
    }
}

// ---- One vault

#[derive(Clone, Copy, PartialEq, Eq)]
enum Busy {
    No,
    /// Its copy is being looked at, as lumbak starts.
    Finding,
    /// It is being connected or opened.
    Working,
    /// The user is on their company's page, in their browser.
    Away,
    Forgetting,
}

struct Open {
    opened: Arc<Opened>,
    as_of: u64,
    sign_in: bool,
    /// The master password was given since it was locked.
    known: bool,
    /// It is being brought, and whether the user asked for it.
    syncing: Option<bool>,
    /// When its copy was last asked to be brought, s since 1970.
    tried: u64,
    /// The master password was given once more since what was last saved: what wants it may be changed.
    proved: bool,
}

impl Open {
    /// What wants the master password again wants it before it is changed or thrown away too.
    fn may(&self, what: &Write) -> bool {
        let wants = |id: &Id| self.opened.entries().iter().any(|entry| entry.again && entry.id.as_ref() == Some(id));
        self.proved || !proof(what) || !what.of().is_some_and(wants)
    }
}

fn proof(what: &Write) -> bool {
    matches!(what, Write::Save(_) | Write::Trash(_))
}

/// One going to the company's page and back. Dropped, nobody waits for the browser any more, and whatever comes of it is let go of.
struct Going {
    left: Arc<AtomicBool>,
    /// None: not there yet.
    page: Option<Arc<Safe<Secret>>>,
}

impl Drop for Going {
    fn drop(&mut self) {
        self.left.store(true, SeqCst);
    }
}

struct Vault {
    id: u32,
    /// It hasn't been open yet: it is the one being connected.
    new: bool,
    lock: Lock,
    turn: Arc<Turn>,
    busy: Busy,
    going: Option<Going>,
    /// What waits for the next step.
    pending: Option<(Step, Box<Pending>)>,
    /// Until when either is waited for.
    until: Option<Instant>,
    /// Its user comes in through their company.
    company: bool,
    open: Option<Open>,
    /// There is a copy on this PC, and whether Windows Hello opens it.
    copied: bool,
    hello: bool,
    /// Windows is asking the user, for Hello to open it from now on.
    prompts: bool,
    fail: Option<Fail>,
    /// The master password is being looked at once more, and was that one; and how many times it has been asked for: only the last one counts.
    checks: bool,
    checked: bool,
    check: u32,
    wrote: Wrote,
    /// What there was before a new item or folder of which nobody knows whether it got there: the server's numbers, and nothing of the user's. It outlives a lock, so
    /// that what is written again after it isn't there twice.
    // ponytail: not the end of lumbak. Then the vault is brought the next time it opens, and the user sees whether it is there; in the copy, if that isn't enough.
    unsure: Option<Vec<Id>>,
}

impl Vault {
    fn stage(&self) -> Stage {
        match (&self.pending, &self.open) {
            _ if self.busy == Busy::Away => Stage::Browser,
            _ if self.busy != Busy::No => Stage::Working,
            (Some((step, _)), _) => Stage::Needs(*step),
            (_, Some(open)) => Stage::Open { as_of: open.as_of, sign_in: open.sign_in },
            _ if self.copied => Stage::Locked { hello: self.hello },
            _ => Stage::Nothing,
        }
    }

    /// Nothing of it is left open, nor on its way.
    fn shut(&mut self) {
        // (Locked in the middle, nobody will hear whether it got there.)
        if let (Wrote::Saving, Some(open)) = (&self.wrote, &self.open) {
            self.unsure.get_or_insert_with(|| open.opened.ids());
        }
        self.turn.end();
        self.turn = Turn::new(self.turn.watch);
        self.leaves();
        self.open = None;
        self.lock.lock();
        (self.fail, self.checks, self.checked, self.prompts, self.wrote) = (None, false, false, false, Wrote::Nothing);
        if self.busy == Busy::Working {
            self.busy = Busy::No;
        }
    }

    /// Signing in to it is over. What was open of it still is.
    fn leaves(&mut self) {
        if self.going.take().is_some() && matches!(self.busy, Busy::Working | Busy::Away) {
            self.busy = Busy::No;
        }
        (self.pending, self.until) = (None, None);
    }

    /// Something else is asked for it to be signed in to, or opened.
    fn works(&mut self) {
        self.leaves();
        self.busy = Busy::Working;
    }
}

/// What came of something asked.
enum Said {
    /// At the start: its copy, whether Hello opens it, and whether it is through a company that its user signs in. None: there is none.
    Found(Result<Option<(bool, bool)>, Fail>),
    /// The server doesn't tell whether that account comes in through a company: the user does.
    Asks,
    /// The company's page is there to be opened, and the browser is waited for.
    Away(Arc<Safe<Secret>>),
    /// The browser came back, and it goes on.
    Entering,
    /// It was open, and it is signed in to again.
    Back,
    Needs(Step, Box<Pending>, Option<Fail>),
    Open { opened: Arc<Opened>, as_of: u64, sign_in: bool, hello: bool, known: bool, company: bool, fail: Option<Fail> },
    /// Out of Windows Hello: the vault's key, that opens nothing until it is known that it may.
    Key(Arc<Safe<Raw>>),
    /// Hello's key is gone.
    HelloGone,
    No(Fail),
    /// Brought. None: it was as it is.
    Synced(Option<Arc<Opened>>, u64),
    NotSynced(Fail),
    /// What the user asked to be changed, and the vault after it if it is otherwise. `proof`: it is of what the master password is asked again for;
    /// `new`: of something that wasn't there.
    Wrote { opened: Option<Arc<Opened>>, done: Result<Id, Fail>, proof: bool, new: bool },
    /// The server wants the user to sign in again.
    Over,
    /// The user has another key since: what is open is of before.
    Another,
    Checked(u32, Result<(), Fail>),
    UsesHello(Result<bool, Fail>),
    Forgotten(bool),
}

/// Of which vault, in which turn it was asked, and whether it was left since ([`Going`]).
type Answer = (u32, Arc<Turn>, Arc<AtomicBool>, Said);

// ---- All of them

pub struct Vaults {
    all: Vec<Vault>,
    data: PathBuf,
    /// None: a trial.
    outside: Option<(Real, Arc<dyn Outside>)>,
    after: After,
    watch: &'static Watch,
    answers: (Sender<Answer>, Receiver<Answer>),
    /// Note for the loop to call [`Vaults::came`].
    tell: fn(),
    timer: usize,
    rings: Option<Instant>,
    /// Whether this PC has a Windows Hello: asked by the first thread there is, for Windows takes its time.
    able: Arc<OnceLock<bool>>,
}

impl Vaults {
    /// The vaults there are, in the program's folder of data. `real`: with none, there are none nor can be.
    pub fn watch(real: Option<Real>, data: &Path, after: After, tell: fn()) -> Vaults {
        Self::with(real.map(|real| (real, Arc::new(real) as _)), data, after, tell, &WATCH)
    }

    fn with(outside: Option<(Real, Arc<dyn Outside>)>, data: &Path, after: After, tell: fn(), watch: &'static Watch) -> Vaults {
        let mut vaults = Vaults { all: Vec::new(), data: data.into(), outside, after, watch, answers: channel(), tell, timer: 0, rings: None, able: Arc::default() };
        let Some((real, _)) = vaults.outside else { return vaults };
        let folders = real.folder(data, 0).parent().and_then(|all| std::fs::read_dir(all).ok()).into_iter().flatten().flatten();
        let mut ids: Vec<u32> = folders.filter_map(|one| one.file_name().to_str()?.parse().ok()).collect();
        ids.line_up();
        for id in ids {
            vaults.all.push(vaults.new_one(id, Busy::Finding));
            vaults.start(vaults.all.len() - 1, Work::find);
        }
        vaults
    }

    fn new_one(&self, id: u32, busy: Busy) -> Vault {
        Vault { id, new: false, lock: Lock::new(self.after), turn: Turn::new(self.watch), busy, going: None, pending: None, until: None, company: false, open: None, copied: false, hello: false, prompts: false, fail: None, checks: false, checked: false, check: 0, wrote: Wrote::Nothing, unsure: None }
    }

    /// The first number that nothing has, neither here nor on the disk.
    fn free(&self) -> u32 {
        let taken = |id| self.all.iter().any(|v| v.id == id) || self.outside.as_ref().is_some_and(|(real, _)| real.folder(&self.data, id).exists());
        (1..).find(|id| !taken(*id)).unwrap_or(u32::MAX)
    }

    /// On a thread that ends with it.
    fn start(&self, at: usize, job: impl FnOnce(&Work) -> Said + Send + 'static) {
        self.start_in(at, false, Arc::default(), job);
    }

    /// The same, of what may end in the browser: it can be left without anything that is open being locked.
    fn goes(&mut self, at: usize, job: impl FnOnce(&Work) -> Said + Send + 'static) {
        let left = Arc::<AtomicBool>::default();
        self.all[at].works();
        self.all[at].going = Some(Going { left: left.clone(), page: None });
        self.start_in(at, false, left, job);
    }

    /// `line`: after whoever is bringing it or changing it ([`Turn::line`]).
    fn start_in(&self, at: usize, line: bool, left: Arc<AtomicBool>, job: impl FnOnce(&Work) -> Said + Send + 'static) {
        let Some((real, outside)) = &self.outside else { return };
        let (id, turn) = (self.all[at].id, self.all[at].turn.clone());
        let (outside, dir) = (outside.clone(), real.folder(&self.data, id));
        let (answers, tell, able) = (self.answers.0.clone(), self.tell, self.able.clone());
        std::thread::spawn(move || {
            // (Asked before anything else: a lock from here on is heard.)
            let says = {
                let (turn, left) = (turn.clone(), left.clone());
                Box::new(move |said| {
                    _ = answers.send((id, turn.clone(), left.clone(), said));
                    tell();
                })
            };
            let work = Work { hears: outside.hears(), outside, turn, dir, id, left, says };
            able.get_or_init(|| work.outside.able());
            let _in_line = line.then(|| held(&work.turn.line));
            let said = job(&work);
            (work.says)(said);
        });
    }

    /// How they all are. With none, one that isn't connected: its number is the one to connect it with.
    pub fn told(&self) -> Vec<Told> {
        if self.all.is_empty() {
            return vec![Told { id: self.free(), name: "Bitwarden".into(), stage: Stage::Nothing, company: false, fail: None, checked: false, wrote: Wrote::Nothing, hello: None, held: None }];
        }
        let name = |at: usize| if at == 0 { "Bitwarden".into() } else { format!("Bitwarden {}", at + 1) };
        let one = |(at, vault): (usize, &Vault)| {
            let stage = vault.stage();
            // (Also while it signs in again: it is as open as it was, and what is being written of it stays.)
            let held = vault.open.as_ref().map(|open| open.opened.clone() as Arc<dyn Held + Send + Sync>);
            let hello = (self.able.get() == Some(&true)).then_some(vault.hello);
            Told { id: vault.id, name: name(at), stage, company: vault.company, fail: vault.fail, checked: vault.checked, wrote: vault.wrote.clone(), hello, held }
        };
        self.all.iter().enumerate().map(one).collect()
    }

    /// The user asks that of the vault with that number. Of one that isn't there, only to connect it: it gets a number of its own. `click`: made by whoever
    /// handles the click that asks for Windows Hello, there and then ([`Ask::Hello`], and [`Ask::UseHello`] with a yes); without it nobody is asked anything.
    ///
    /// How it goes is in [`Vaults::told`] right after, and after each [`Vaults::came`] that says so.
    pub fn ask(&mut self, id: u32, what: Ask, click: Option<Click>, now: Instant) {
        self.heard();
        let at = match self.all.iter().position(|v| v.id == id) {
            Some(at) => at,
            None if matches!(what, Ask::Look { .. } | Ask::Connect { .. } | Ask::Company(Some(_))) => {
                let one = self.new_one(self.free(), Busy::No);
                self.all.push(Vault { new: true, ..one });
                self.all.len() - 1
            }
            None => return,
        };
        if self.outside.is_none() {
            self.all[at].fail = Some(Fail::Offline);
            if matches!(what, Ask::Write(_)) {
                self.all[at].wrote = Wrote::Not(Fail::Offline);
            }
            return;
        }
        let vault = &mut self.all[at];
        if matches!(vault.busy, Busy::Finding | Busy::Forgetting) {
            return;
        }
        match what {
            Ask::Leave if vault.open.is_some() => {
                vault.leaves();
                return self.time();
            }
            Ask::Lock | Ask::Leave => {
                vault.shut();
                self.tidy();
                return self.time();
            }
            Ask::Forget => {
                vault.shut();
                vault.busy = Busy::Forgetting;
                self.start(at, Work::forget);
                return self.time();
            }
            // (Another try, before the first one ends.)
            Ask::Look { .. } | Ask::Connect { .. } | Ask::Company(Some(_)) if matches!(vault.busy, Busy::Working | Busy::Away) => vault.shut(),
            _ if vault.busy == Busy::Working => return,
            Ask::Page => {
                if let (Some(page), Some((_, outside))) = (vault.going.as_ref().and_then(|going| going.page.as_ref()), &self.outside) {
                    page.with(|page| outside.opens(page));
                }
                return;
            }
            Ask::Write(_) if vault.wrote == Wrote::Saving => return,
            _ => {}
        }
        if vault.wrote != Wrote::Saving {
            vault.wrote = Wrote::Nothing;
        }
        (vault.fail, vault.checked) = (None, false);
        if vault.open.is_some() && !vault.lock.used(now) {
            vault.shut();
        }
        // (A worker doesn't keep it: its names would be there until a server answered.)
        let is_open = vault.open.as_ref().map(|open| (Arc::downgrade(&open.opened), open.sign_in));
        match (what, is_open) {
            (Ask::Look { server, email }, _) => {
                vault.company = false;
                self.goes(at, move |work| work.look(server, &Secret::new(email), false));
            }
            (Ask::Company(Some((server, email))), _) => {
                vault.company = true;
                self.goes(at, move |work| work.look(server, &Secret::new(email), true));
            }
            (Ask::Company(None), _) if vault.copied => self.goes(at, Work::look_again),
            (Ask::Connect { server, email, password }, _) => {
                vault.works();
                vault.company = false;
                let email = Secret::new(email);
                self.start(at, move |work| work.connect(server, &email, password, false));
            }
            (Ask::Weaker(password), _) if matches!(vault.pending, Some((Step::Master, _))) => self.steps(at, password, true),
            (Ask::Weaker(password), _) if vault.copied => {
                vault.works();
                self.start(at, |work| work.again(password, true));
            }
            (Ask::Unlock(password), None) if vault.copied => {
                vault.works();
                self.start(at, |work| work.unlock(password));
            }
            (Ask::Unlock(password), Some((_, true))) => {
                vault.works();
                self.start(at, |work| work.again(password, false));
            }
            (Ask::Hello, None) if vault.hello && vault.copied => match click {
                Some(click) => {
                    vault.works();
                    self.start(at, |work| work.hello(click));
                }
                None => vault.fail = Some(Fail::Hello),
            },
            (Ask::Step(code), _) => self.steps(at, code, false),
            (Ask::ApiKey { id, secret }, _) => {
                let id = Secret::new(id);
                if let Some((step, pending)) = vault.pending.take() {
                    vault.works();
                    self.start(at, move |work| work.api_key(step, pending, &id, &secret));
                }
            }
            (Ask::Check(password), Some(_)) => {
                vault.checks = true;
                vault.check = vault.check.wrapping_add(1);
                let which = vault.check;
                self.start(at, move |work| Said::Checked(which, work.check(password)));
            }
            (Ask::UseHello(yes), Some((opened, _))) if yes != vault.hello && !vault.prompts => {
                let known = vault.open.as_ref().is_some_and(|open| open.known);
                match click.filter(|_| known) {
                    Some(click) if yes => {
                        vault.prompts = true;
                        self.start(at, move |work| work.use_hello(&opened, click));
                    }
                    _ if yes => vault.fail = Some(Fail::Hello),
                    _ => self.start(at, Work::no_hello),
                }
            }
            (Ask::Sync, Some(_)) => self.sync(at, true),
            (Ask::Write(what), Some((opened, sign_in))) => {
                let no = if sign_in { Some(Fail::SignIn) } else { vault.open.as_ref().filter(|open| !open.may(&what)).map(|_| Fail::Again) };
                // (It goes with the turn: locked, what was typed is gone from here too.)
                match no.map_or_else(|| vault.turn.key(what).ok_or(Fail::Offline), Err) {
                    Err(fail) => vault.wrote = Wrote::Not(fail),
                    Ok(what) => {
                        vault.wrote = Wrote::Saving;
                        let new = what.with(|what| what.of().is_none()) == Some(true);
                        let before = vault.unsure.clone().filter(|_| new);
                        self.start_in(at, true, Arc::default(), move |work| work.write(&opened, &what, before));
                    }
                }
            }
            _ => {}
        }
        self.time();
    }

    /// What the step it is at asked for.
    fn steps(&mut self, at: usize, what: Secret, weaker: bool) {
        if let Some((step, pending)) = self.all[at].pending.take() {
            self.all[at].works();
            self.start(at, move |work| work.enter(pending, Some((step, what)), weaker));
        }
    }

    /// The user does something in the page of that vault, or opens it: it stays open for as long again, and a copy that is old is brought. (Nothing else brings it: at
    /// rest nobody asks the server anything.)
    pub fn used(&mut self, id: u32, now: Instant) {
        self.heard();
        let Some(at) = self.all.iter().position(|v| v.id == id && v.open.is_some()) else { return };
        if self.all[at].lock.used(now) {
            self.sync_if_old(at);
        } else {
            self.all[at].shut();
        }
        self.time();
    }

    /// The user chose another time.
    pub fn choose(&mut self, after: After, now: Instant) {
        self.after = after;
        for vault in &mut self.all {
            if !vault.lock.choose(after, now) && vault.open.is_some() {
                vault.shut();
            }
        }
        self.time();
    }

    fn sync_if_old(&mut self, at: usize) {
        let now = ai::now() as u64;
        // (Also if it says to be of later than now: one of the two clocks is wrong.)
        let old = |when: u64| now < when || now - when >= OLD;
        if self.all[at].open.as_ref().is_some_and(|open| !open.sign_in && old(open.as_of) && old(open.tried)) {
            self.sync(at, false);
        }
    }

    fn sync(&mut self, at: usize, by_hand: bool) {
        if let Some(open) = self.all[at].open.as_mut().filter(|open| open.syncing.is_none()) {
            (open.syncing, open.tried) = (Some(by_hand), ai::now() as u64);
            let opened = Arc::downgrade(&open.opened);
            self.start_in(at, true, Arc::default(), move |work| work.sync(&opened));
        }
    }

    /// The loop was told, or the timer rang ([`Vaults::rings`]). True: they are otherwise, and whoever shows them is to be [told](Vaults::told).
    pub fn came(&mut self, now: Instant) -> bool {
        let mut others = self.heard();
        while let Ok((id, turn, left, said)) = self.answers.1.try_recv() {
            if left.load(SeqCst) {
                continue;
            }
            if let Some(at) = self.all.iter().position(|v| v.id == id) {
                others |= self.take(at, &turn, said, now);
            }
        }
        for vault in &mut self.all {
            if vault.open.is_some() && !vault.lock.look(now) {
                vault.shut();
                others = true;
            }
            if vault.until.is_some_and(|until| until <= now) {
                vault.leaves();
                (vault.fail, others) = (Some(Fail::Late), true);
            }
        }
        self.time();
        others
    }

    /// (First of all: what came before a lock is let go of after it.)
    fn heard(&mut self) -> bool {
        let signs = std::mem::take(&mut *held(&self.watch.signs));
        for sign in &signs {
            for vault in &mut self.all {
                if !vault.lock.hear(*sign) && *sign != Sign::WindowsUnlocked {
                    vault.shut();
                }
            }
        }
        // (One that was being connected is no more.)
        if signs.iter().any(|sign| *sign != Sign::WindowsUnlocked) {
            self.tidy();
        }
        !signs.is_empty()
    }

    /// Those that were being connected are no more, unless their copy was just written: then they are there, and locked. (Whoever is writing one now is waited for,
    /// and nobody begins to any more.)
    fn tidy(&mut self) {
        let Some((real, _)) = self.outside else { return self.all.clear() };
        let _alone = held(&self.watch.disk);
        for vault in self.all.iter_mut().filter(|v| v.stage() == Stage::Nothing && v.fail.is_none()) {
            vault.copied = vault_file::there(&real.folder(&self.data, vault.id));
            vault.new &= !vault.copied;
        }
        self.all.retain(|v| v.stage() != Stage::Nothing);
    }

    fn take(&mut self, at: usize, turn: &Arc<Turn>, said: Said, now: Instant) -> bool {
        let vault = &mut self.all[at];
        match said {
            // These two whatever was locked meanwhile: they open nothing.
            Said::Found(found) => {
                vault.busy = Busy::No;
                match found {
                    Ok(None) => _ = self.all.remove(at),
                    Ok(Some((hello, company))) => (vault.copied, vault.hello, vault.company) = (true, hello, company),
                    Err(fail) => vault.fail = Some(fail),
                }
                return true;
            }
            Said::Forgotten(true) => {
                self.all.remove(at);
                return true;
            }
            Said::Forgotten(false) => {
                (vault.busy, vault.fail) = (Busy::No, Some(Fail::Broken));
                return true;
            }
            // (Kept already: it is so, though it was locked right after.)
            Said::UsesHello(Ok(yes)) => (vault.prompts, vault.hello) = (false, yes),
            _ if turn.over() || !Arc::ptr_eq(turn, &vault.turn) => return false,
            Said::Needs(step, pending, fail) => {
                vault.leaves();
                (vault.busy, vault.pending, vault.until, vault.fail) = (Busy::No, Some((step, pending)), Some(now + WAITS), fail);
            }
            Said::No(fail) => {
                vault.leaves();
                (vault.busy, vault.fail) = (Busy::No, Some(fail));
            }
            Said::Asks => {
                vault.leaves();
                vault.busy = Busy::No;
            }
            Said::Away(page) => {
                if let Some(going) = &mut vault.going {
                    going.page = Some(page);
                    (vault.busy, vault.until, vault.company) = (Busy::Away, Some(now + WAITS), true);
                }
            }
            Said::Entering => (vault.busy, vault.until) = (Busy::Working, None),
            Said::Back => {
                vault.leaves();
                (vault.busy, vault.company) = (Busy::No, true);
                if let Some(open) = &mut vault.open {
                    open.sign_in = false;
                }
                self.sync(at, true);
            }
            Said::HelloGone => (vault.busy, vault.hello, vault.fail) = (Busy::No, false, Some(Fail::Hello)),
            Said::Key(key) => {
                // (The key hasn't been used yet, and with Windows locked it isn't.)
                if vault.lock.opened(now) {
                    self.start(at, move |work| work.open_with(&key));
                    return false;
                }
                vault.shut();
            }
            Said::Open { opened, as_of, sign_in, hello, known, company, fail } => {
                if !vault.lock.opened(now) {
                    vault.shut();
                    return true;
                }
                vault.leaves();
                (vault.new, vault.busy, vault.copied, vault.hello, vault.company, vault.fail) = (false, Busy::No, fail.is_none(), hello, company, fail);
                if let Some(had) = vault.open.replace(Open { opened, as_of, sign_in, known, syncing: None, tried: 0, proved: false }) {
                    had.opened.shut();
                }
                // (Whether what nobody knew of is there is to be seen as soon as it can be.)
                if vault.unsure.is_some() && !sign_in { self.sync(at, false) } else { self.sync_if_old(at) }
            }
            Said::Synced(opened, as_of) => {
                if let Some(open) = &mut vault.open {
                    (open.syncing, open.as_of) = (None, as_of);
                    if let Some(opened) = opened {
                        std::mem::replace(&mut open.opened, opened).shut();
                    }
                }
            }
            Said::NotSynced(fail) => {
                // (By itself, that there is no network is no news: since when it is as it is is told already.)
                if vault.open.as_mut().and_then(|open| open.syncing.take()) == Some(true) || !matches!(fail, Fail::Offline | Fail::Wait) {
                    vault.fail = Some(fail);
                }
            }
            Said::Wrote { opened, done, proof, new } => {
                if let Some(open) = &mut vault.open {
                    open.sign_in |= done == Err(Fail::SignIn);
                    match &done {
                        Ok(_) => {
                            open.proved &= !proof;
                            vault.unsure.take_if(|_| new);
                        }
                        // (Of what isn't new it is seen by looking at it.)
                        Err(Fail::Unsure) if new => _ = vault.unsure.get_or_insert_with(|| open.opened.ids()),
                        Err(_) => {}
                    }
                    if let Some(opened) = opened {
                        std::mem::replace(&mut open.opened, opened).shut();
                    }
                }
                vault.wrote = done.map_or_else(Wrote::Not, |id| Wrote::Saved(Some(id)));
            }
            Said::Over => {
                if let Some(open) = &mut vault.open {
                    (open.syncing, open.sign_in) = (None, true);
                }
            }
            Said::Another => {
                vault.shut();
                vault.hello = false;
            }
            // (Of an entry that was left for another, whose own is being looked at.)
            Said::Checked(which, _) if which != vault.check => return false,
            Said::Checked(_, Ok(())) => {
                (vault.checks, vault.checked) = (false, true);
                if let Some(open) = &mut vault.open {
                    (open.known, open.proved) = (true, true);
                }
            }
            Said::Checked(_, Err(fail)) => (vault.checks, vault.fail) = (false, Some(fail)),
            Said::UsesHello(Err(fail)) => (vault.prompts, vault.fail) = (false, Some(fail)),
        }
        true
    }

    /// When the first of them locks by itself, or isn't waited for any more.
    fn due(&self) -> Option<Instant> {
        self.all.iter().flat_map(|v| [v.lock.due(), v.until]).flatten().min()
    }

    /// One timer for all, and none with none open. (A use only puts it off: then it rings, finds nothing to lock, and is set again.)
    fn time(&mut self) {
        let due = self.due();
        if self.timer != 0 && due.is_some() && self.rings <= due {
            return;
        }
        if self.timer != 0 {
            _ = unsafe { KillTimer(None, self.timer) };
        }
        self.rings = due;
        self.timer = due.map_or(0, |due| unsafe { SetTimer(None, 0, due.saturating_duration_since(Instant::now()).as_millis() as u32 + 1, None) });
    }

    /// That timer is this one's: [`Vaults::came`] is to be called.
    pub fn rings(&mut self, timer: usize) -> bool {
        let ours = timer == self.timer && timer != 0;
        if ours {
            _ = unsafe { KillTimer(None, timer) };
            (self.timer, self.rings) = (0, None);
        }
        ours
    }
}

/// As their page wants them: the one being connected is 0, and one that is being brought or asked about because the user said so is seen to be.
impl Holds for Vaults {
    fn told(&self) -> Vec<Told> {
        // (One that couldn't be kept and is locked is no more.)
        let there = |(vault, told): &(&Vault, Told)| vault.new || told.stage != Stage::Nothing || told.fail.is_some();
        let seen = |(vault, mut told): (&Vault, Told)| {
            if vault.new {
                (told.id, told.hello) = (0, None);
            }
            if told.held.is_some() && (vault.checks || vault.open.as_ref().is_some_and(|open| open.syncing == Some(true))) {
                told.stage = Stage::Working;
            }
            told
        };
        self.all.iter().zip(Vaults::told(self)).filter(there).map(seen).collect()
    }

    fn asks(&mut self, id: u32, what: Ask, click: Option<Click>) {
        // (Of one that isn't connected yet there is nothing to forget, and it is left at once.)
        let (id, what) = match (id, what) {
            (0, Ask::Forget) => (self.coming(), Ask::Lock),
            (0, what) => (self.coming(), what),
            asked => asked,
        };
        self.ask(id, what, click, Instant::now());
    }

    fn came(&mut self) {
        _ = Vaults::came(self, Instant::now());
    }

    fn used(&mut self) {
        let all: Vec<u32> = self.all.iter().map(|vault| vault.id).collect();
        all.into_iter().for_each(|id| Vaults::used(self, id, Instant::now()));
    }

    fn choose(&mut self, after: After) {
        Vaults::choose(self, after, Instant::now());
    }

    fn rings(&mut self, timer: usize) -> bool {
        Vaults::rings(self, timer)
    }

    fn locks(&self) -> Option<Instant> {
        self.all.iter().filter_map(|vault| vault.lock.due()).min()
    }
}

impl Vaults {
    /// The one being connected; with none, 0, which none has.
    fn coming(&self) -> u32 {
        self.all.iter().find(|vault| vault.new).map_or(0, |vault| vault.id)
    }
}

#[cfg(test)]
pub(crate) mod tests;
