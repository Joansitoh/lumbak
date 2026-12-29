//! What is left of the plans of the user's AI programs, as the bar's widget tells it: when each provider is asked, and what
//! it last said. They are asked one after another by one thread, which ends when nobody is left to ask
//! (`lumbak_platform::ai`): when the widget or the provider comes on, when the panel opens and the numbers are old, and every
//! five minutes, by the clock's own minute. With the widget off there is nothing here: no thread, no timer; and of a
//! provider the user hasn't added nothing is read nor asked.
//!
//! **What is asked opens the user's accounts**, so a run that is tried (`--trial`, any `--fake-…`) never asks: its numbers
//! are made up, and so are its sign-ins and its keys. And nothing here writes an account, a key or an answer anywhere.
use crate::bar::{self, Bar, Sheet};
use lumbak_compose::{Level, PAINTS, Painter, Result};
use lumbak_core::ai::{Account, Ai, Fail, Limit, MONTH, SESSION, SOURCES, Unit, Usage, WEEK, tail};
use lumbak_core::settings::{AiShows, Settings, ValueLook, Widget};
use lumbak_platform::ai::{self as asked, now};
use lumbak_platform::{awake, vault};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP};

/// From one ask to the next by itself; sooner than that a provider that asked for less isn't asked again.
const EVERY: Duration = Duration::from_secs(5 * 60);
/// Older than this they are asked for again when somebody looks (or than what their table says, if that is more).
const FRESH: Duration = Duration::from_secs(60);
/// And when the user asks for them, only what is newer than this isn't asked for: what the table says is for what goes by
/// itself. (One that asked to be asked less still has its time.)
const SOON: Duration = Duration::from_secs(30);
/// How long asking takes where nobody is asked.
const PLAYED: Duration = Duration::from_millis(1200);
/// The clock's minute is never quite one.
const SLACK: Duration = Duration::from_secs(5);

const HOW_MANY: usize = SOURCES.len();
/// What has been answered and the loop hasn't taken yet.
static ANSWERS: Mutex<Vec<(Ai, Usage)>> = Mutex::new(Vec::new());
/// Who is being asked, and who is next.
static LINE: Mutex<(Option<Ai>, VecDeque<Ai>)> = Mutex::new((None, VecDeque::new()));
/// What is known of each one's sign-in or key, for the settings.
static KNOWN: Mutex<Vec<(Ai, Known)>> = Mutex::new(Vec::new());
/// Something of that is other since the loop last took notice.
static OTHERS: AtomicBool = AtomicBool::new(false);
/// The user's real sign-ins may be looked at.
static REAL: AtomicBool = AtomicBool::new(false);

/// Whose a provider's sign-in is, and why it can't be asked, if it can't.
#[derive(Clone, PartialEq)]
pub struct Known {
    pub account: Account,
    pub fail: Option<Fail>,
}

/// (Whoever had it and panicked left it whole: each change here is one.)
fn held<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Not a run that is tried: what there is on this PC may be looked at.
pub fn real() -> bool { REAL.load(Relaxed) }

/// Nothing: nobody has looked yet.
pub fn known(ai: Ai) -> Option<Known> {
    held(&KNOWN).iter().find(|k| k.0 == ai).map(|k| k.1.clone())
}

fn learn(ai: Ai, account: Account, fail: Option<Fail>) {
    let (mut all, new) = (held(&KNOWN), Known { account, fail });
    match all.iter_mut().find(|k| k.0 == ai) {
        Some((_, known)) if *known == new => return,
        Some((_, known)) => *known = new,
        None => all.push((ai, new)),
    }
    OTHERS.store(true, Relaxed);
}

/// See who is signed in with those, or which key there is, for the settings: what is on this PC and no more, off this thread.
pub fn look(who: Vec<Ai>, tell: fn()) {
    std::thread::spawn(move || {
        for ai in who {
            let was = known(ai);
            let (account, fail) = match &was {
                _ if REAL.load(Relaxed) => asked::signed(ai),
                Some(_) => continue,
                // (Made up: every other app is signed in, and there are no keys.)
                None if ai.by_key() || ai.place() % 2 == 0 => (Account::default(), Some(Fail::SignedOut)),
                None => (someone(ai), None),
            };
            // The sign-in is as good as it was: what its provider said of it still goes.
            let said = |k: &Known| k.account == account && !matches!(k.fail, Some(Fail::SignedOut | Fail::Expired));
            if fail.is_some() || !was.as_ref().is_some_and(said) {
                learn(ai, account, fail);
            }
        }
        if OTHERS.load(Relaxed) {
            tell();
        }
    });
}

/// Keep the key the user gave, in Windows' vault. False if it wouldn't.
pub fn keep(ai: Ai, key: &str) -> bool {
    if REAL.load(Relaxed) && vault::keep(ai.source().id, key).is_err() {
        return false;
    }
    learn(ai, Account { name: tail(key), plan: String::new() }, None);
    true
}

/// It isn't one of the user's any more: the key they gave goes with it.
pub fn forget(ai: Ai) {
    if REAL.load(Relaxed) && ai.by_key() && vault::forget(ai.source().id).is_err() {
        eprintln!("lumbak: Windows' vault kept the key of {}", ai.source().id);
    }
    held(&KNOWN).retain(|k| k.0 != ai);
}

pub struct Ais {
    /// The providers the bar tells of; none, with the widget off.
    on: Vec<Ai>,
    /// What each last said, and when it was last asked, at its place in the table.
    said: [Option<Usage>; HOW_MANY],
    when: [Option<Instant>; HOW_MANY],
    /// Of when what each says is, in seconds since 1970.
    since: [Option<i64>; HOW_MANY],
    /// Made-up numbers are being asked for until then.
    plays: Option<Instant>,
    /// How far the ring of each is filled, on all the bars.
    levels: Vec<(Ai, Level)>,
    /// When the bars were last told: what they say of the time goes by itself.
    told: Instant,
    /// How far the wheel has turned towards another page.
    rolled: f32,
    /// What asks a provider. None: the numbers are made up.
    ask: Option<fn(Ai) -> Usage>,
    /// Note for the loop to call `came`, with the step of the trial or 0.
    tell: fn(usize),
}

/// The thread that asks: whoever is next, until nobody is.
// ponytail: one at a time, so one that takes its 20 s to fail holds the ones after it. More threads, if somebody has so many
// that it is felt; those that failed the last time already wait for the rest.
fn work(mut ai: Ai, ask: fn(Ai) -> Usage, tell: fn(usize)) {
    loop {
        let usage = ask(ai);
        held(&ANSWERS).push((ai, usage));
        let next = {
            let mut line = held(&LINE);
            line.0 = line.1.pop_front();
            line.0
        };
        tell(0);
        match next {
            Some(next) => ai = next,
            None => return,
        }
    }
}

impl Ais {
    /// `real`: the user's own plans; else made-up ones. `fake`: a run of all that the widget can show, instead.
    pub fn watch(chosen: &mut Settings, real: bool, fake: bool, tell: fn(usize)) -> Self {
        REAL.store(real, Relaxed);
        if fake {
            chosen.widgets = vec![Widget::Ai];
            (chosen.ai_providers, chosen.ai_panel, chosen.ai_look, chosen.ai_shows, chosen.ai_pace) = (vec![Ai::CLAUDE, Ai::CODEX], Vec::new(), ValueLook::Numbers, AiShows::Used, false);
            std::thread::spawn(move || pretend(tell));
        }
        let mut ais = Ais { on: Vec::new(), said: [const { None }; HOW_MANY], when: [None; HOW_MANY], since: [None; HOW_MANY], plays: None, levels: Vec::new(), told: Instant::now(), rolled: 0.0, ask: real.then_some(asked::ask), tell };
        ais.want(chosen);
        ais
    }

    /// The settings are these now. (The bars hear of it with the next `came`, at once.)
    pub fn want(&mut self, chosen: &Settings) {
        let on = if chosen.has(Widget::Ai) { chosen.ai_providers.clone() } else { Vec::new() };
        let was = std::mem::replace(&mut self.on, on);
        held(&LINE).1.retain(|ai| self.on.contains(ai));
        // (One that was taken away starts anew if it comes back: its key may be another.)
        for ai in Ai::all().filter(|ai| !chosen.ai_providers.contains(ai)) {
            (self.said[ai.place()], self.when[ai.place()]) = (None, None);
        }
        let mut new = Vec::new();
        for ai in self.on.iter().copied().filter(|ai| !was.contains(ai)) {
            if self.ask.is_none() {
                self.since[ai.place()] = Some(now());
                let usage = self.said[ai.place()].get_or_insert_with(|| made_up(ai, START));
                learn(ai, usage.account.clone(), usage.fail);
            } else if self.older(ai, FRESH) {
                // (Numbers of before it was turned off must not pass for those of now.)
                self.said[ai.place()] = None;
                new.push(ai);
            }
        }
        self.ask(new);
        // (Also with nobody to tell of: what shows them says so.)
        if chosen.has(Widget::Ai) || !was.is_empty() {
            (self.tell)(0);
        }
    }

    /// It was last asked so long ago, and as long as it asks for; or never was.
    fn older(&self, ai: Ai, than: Duration) -> bool {
        let least = Duration::from_secs(ai.source().every.into()).saturating_sub(SLACK);
        self.when[ai.place()].is_none_or(|at| at.elapsed() >= than.max(least))
    }

    /// Those are to be asked, one after another; the ones that failed the last time, after the rest.
    fn ask(&mut self, mut who: Vec<Ai>) {
        let (Some(ask), tell) = (self.ask, self.tell) else { return };
        lumbak_core::order::few(&mut who, |ai| self.said[ai.place()].as_ref().is_some_and(|usage| usage.fail.is_some()));
        let mut line = held(&LINE);
        for ai in who {
            if line.0 != Some(ai) && !line.1.contains(&ai) {
                self.when[ai.place()] = Some(Instant::now());
                line.1.push_back(ai);
            }
        }
        if line.0.is_none() && let Some(first) = line.1.pop_front() {
            line.0 = Some(first);
            std::thread::spawn(move || work(first, ask, tell));
        }
    }

    /// The clock's minute, or its second: whoever was last asked five minutes ago is asked again, if somebody is there to
    /// see it; and once a minute what is said of the time is said again.
    pub fn tick(&mut self) {
        if self.on.is_empty() || self.told.elapsed() < FRESH - SLACK || !awake::now() {
            return;
        }
        self.ask(self.on.iter().copied().filter(|ai| self.older(*ai, EVERY - SLACK)).collect());
        (self.tell)(0);
    }

    /// Somebody looks at them now: what is old is asked for.
    pub fn freshen(&mut self) {
        let old = |ai: &Ai| {
            let busy = self.said[ai.place()].as_ref().is_some_and(|usage| usage.fail == Some(Fail::Busy));
            self.older(*ai, if busy { EVERY } else { FRESH })
        };
        self.ask(self.on.iter().copied().filter(old).collect());
    }

    /// The panel is to open on that bar: with what is known, and what is old is asked for.
    pub fn opens(&mut self, bar: &mut Bar, painter: &Painter) -> Result<()> {
        self.freshen();
        self.rolled = 0.0;
        bar.first_page();
        bar.limits(painter, &self.plans(), self.oldest(), now())?;
        bar.spin_button(Widget::Ai, self.asks())
    }

    /// The panel's button was clicked: all are asked again, but whoever was a moment ago.
    pub fn again(&mut self, bar: &mut Bar, painter: &Painter) -> Result<()> {
        self.ask(self.soon());
        if self.ask.is_none() && self.plays.is_none() {
            (self.plays, self.since) = (Some(Instant::now() + PLAYED), [Some(now()); HOW_MANY]);
            let tell = self.tell;
            std::thread::spawn(move || {
                std::thread::sleep(PLAYED);
                tell(0);
            });
        }
        if !self.asks() {
            return bar.nod_button();
        }
        // (Whichever has it: the panel, or the status pill's.)
        bar.plans(painter, &self.plans(), &self.levels, self.oldest(), now())?;
        bar.spin_button(Widget::Ai, true)
    }

    /// Who can be asked when the user wants it.
    fn soon(&self) -> Vec<Ai> {
        let old = |ai: &Ai| {
            let busy = self.said[ai.place()].as_ref().is_some_and(|usage| usage.fail == Some(Fail::Busy));
            self.when[ai.place()].is_none_or(|at| at.elapsed() >= if busy { EVERY } else { SOON })
        };
        self.on.iter().copied().filter(old).collect()
    }

    /// Somebody is being asked.
    fn asks(&self) -> bool {
        self.plays.is_some() || held(&LINE).0.is_some()
    }

    /// Of when the oldest is of what is told, but of those that failed, which say so themselves.
    fn oldest(&self) -> Option<i64> {
        let good = |ai: &&Ai| self.said[ai.place()].as_ref().is_some_and(|usage| usage.fail.is_none());
        self.on.iter().filter(good).filter_map(|ai| self.since[ai.place()]).min()
    }

    /// The panel open on that bar goes to its next page, or to the one before.
    pub fn turn(&mut self, bar: &mut Bar, painter: &Painter, next: bool) -> Result<()> {
        if bar.turn_page(next) { bar.limits(painter, &self.plans(), self.oldest(), now()) } else { Ok(()) }
    }

    /// The wheel turned over it: a page for each notch, in however many parts it comes.
    pub fn roll(&mut self, bar: &mut Bar, painter: &Painter, notches: f32) -> Result<()> {
        self.rolled += notches;
        if self.rolled.abs() < 1.0 {
            return Ok(());
        }
        let next = std::mem::take(&mut self.rolled) < 0.0;
        self.turn(bar, painter, next)
    }

    fn plans(&self) -> Vec<(Ai, Usage)> {
        self.on.iter().filter_map(|ai| Some((*ai, self.said[ai.place()].clone()?))).collect()
    }

    /// The loop was told: a provider answered, or the settings are others. Every bar shows it, and the settings' page.
    pub fn came(&mut self, step: usize, chosen: &mut Settings, bars: &mut [Bar], sheet: Option<&mut Sheet>, painter: &Painter) -> Result<()> {
        self.take();
        let step = step.checked_sub(1).and_then(|n| RUN.get(n)).map(|step| &step.0);
        let others = OTHERS.swap(false, Relaxed);
        if let Some(does) = step {
            self.play(does, chosen);
            bars.iter_mut().try_for_each(|bar| bar.set(chosen))?;
            self.want(chosen);
        }
        self.show(chosen, bars, painter)?;
        if let Some(open) = sheet.filter(|_| others || step.is_some()) {
            match *step.unwrap_or(&Does::Nothing) {
                Does::Offer(id) => open.offer(painter, chosen, Ai::of(id))?,
                Does::Type(text) => open.write(painter, chosen, text)?,
                Does::Add(_) => open.offer(painter, chosen, None)?,
                _ => open.tell(painter, chosen)?,
            }
        }
        let Some((does, bar)) = step.zip(bars.first_mut()) else { return Ok(()) };
        // By messages to our own window, on the pill and nowhere else.
        let (h, (x, y)) = (bar.screen.input(), bar.widget_foot(Widget::Ai));
        let post = |message, w: usize, l: isize| unsafe { _ = PostMessageW(Some(h), message, WPARAM(w), LPARAM(l)) };
        match *does {
            Does::Click => [WM_LBUTTONDOWN, WM_LBUTTONUP].into_iter().for_each(|m| post(m, 0, (y as isize) << 16 | x as isize)),
            Does::Esc => post(WM_KEYDOWN, 0x1B, 0),
            Does::Page(next) => self.turn(bar, painter, next)?,
            Does::Again => self.again(bar, painter)?,
            _ => {}
        }
        Ok(())
    }

    /// What a step of the trial does to the numbers and to the settings.
    fn play(&mut self, does: &Does, chosen: &mut Settings) {
        let of = |ids: &[&str]| ids.iter().filter_map(|id| Ai::of(id)).collect::<Vec<_>>();
        match *does {
            Does::Says(id, used) => {
                for ai in of(&[id]) {
                    self.said[ai.place()] = Some(made_up(ai, used));
                    learn(ai, someone(ai), None);
                }
            }
            Does::Fails(id, fail) => {
                for ai in of(&[id]) {
                    self.said[ai.place()] = Usage::failed(someone(ai), fail).after(self.said[ai.place()].take());
                    learn(ai, someone(ai), Some(fail));
                }
            }
            Does::Look(look) => chosen.ai_look = look,
            Does::Shows(shows) => chosen.ai_shows = shows,
            Does::Pace => chosen.ai_pace ^= true,
            Does::Of(ids) => (chosen.ai_providers, chosen.ai_panel) = (of(ids), Vec::new()),
            Does::Pill(id) => of(&[id]).into_iter().for_each(|ai| chosen.ai_turn(ai)),
            Does::Add(id) => of(&[id]).into_iter().for_each(|ai| chosen.ai_add(ai)),
            Does::Up(id) => of(&[id]).into_iter().for_each(|ai| chosen.ai_up(ai)),
            Does::Remove(id) => {
                for ai in of(&[id]) {
                    forget(ai);
                    chosen.ai_remove(ai);
                }
            }
            Does::Turn => chosen.turn(Widget::Ai),
            Does::Nothing | Does::Click | Does::Esc | Does::Again | Does::Page(_) | Does::Offer(_) | Does::Type(_) => {}
        }
    }

    /// What has been answered is what each says now. (Of one the user took away meanwhile, nothing.)
    fn take(&mut self) {
        for (ai, usage) in held(&ANSWERS).drain(..).filter(|(ai, _)| self.on.contains(ai)) {
            learn(ai, usage.account.clone(), usage.fail);
            if usage.fail.is_none() {
                self.since[ai.place()] = Some(now());
            }
            self.said[ai.place()] = usage.after(self.said[ai.place()].take());
        }
    }

    /// The bars show what is known: also new ones, which know nothing.
    pub fn show(&mut self, chosen: &Settings, bars: &mut [Bar], painter: &Painter) -> Result<()> {
        let (plans, since, now) = (self.plans(), self.oldest(), now());
        self.plays = self.plays.filter(|until| *until > Instant::now());
        let asks = self.asks();
        if chosen.ai_look == ValueLook::Rings {
            for (ai, usage) in &plans {
                if let Some(part) = bar::told(usage, chosen.ai_shows, now) {
                    bar::go(&mut self.levels, painter, *ai, part as f32 / 100.0)?;
                }
            }
        }
        self.told = Instant::now();
        bars.iter_mut().try_for_each(|bar| {
            bar.plans(painter, &plans, &self.levels, since, now)?;
            bar.spin_button(Widget::Ai, asks)
        })
    }
}

/// For the tests of what shows them: two made-up plans.
#[cfg(test)]
pub fn made_up_plans() -> Vec<(Ai, Usage)> {
    [Ai::CLAUDE, Ai::CODEX].map(|ai| (ai, made_up(ai, START))).into()
}

/// How much a made-up provider says at first.
const START: [f64; 3] = [22.0, 31.0, 12.0];

/// Whose a made-up sign-in is, or how a made-up key ends.
fn someone(ai: Ai) -> Account {
    let account = |name: &str, plan: &str| Account { name: name.to_string(), plan: plan.to_string() };
    match ai {
        Ai::CLAUDE => account("someone@example.com", "Max"),
        _ if ai.by_key() => account("…1a2b", ""),
        _ => account("someone@example.com", "Pro"),
    }
}

/// A made-up plan with that much used, of 100: of its hours, of its week and, in Claude's, of one model's. Of one that isn't
/// told so, the first two are what is left and what was spent; and of some, only a month's.
fn made_up(ai: Ai, [first, second, third]: [f64; 3]) -> Usage {
    let now = now();
    let part = |long, model: Option<&str>, used, left: i64| Limit { model: model.map(str::to_string), ..Limit::new(long, used, Some(now + left)) };
    let much = |name, unit, used| Limit { long: None, name: Some(name), unit: Some(unit), ..Limit::new(MONTH, used, None) };
    let limits = match ai.source().id {
        "claude_cli" => vec![part(SESSION, None, first, 2 * 3600 + 14 * 60), part(WEEK, None, second, 3 * 86400 + 3600), part(WEEK, Some("Sonnet"), third, 3 * 86400 + 3600)],
        "antigravity" => vec![part(SESSION, Some("Gemini"), first, 2 * 3600 + 14 * 60), part(WEEK, Some("Gemini"), second, 3 * 86400 + 3600), part(WEEK, Some("Claude/GPT"), third, 3 * 86400 + 3600)],
        "cursor" | "copilot" | "elevenlabs" => vec![part(MONTH, None, first, 12 * 86400)],
        "deepseek" | "moonshot_cn" => vec![much(("Balance", "Saldo"), Unit::Cny, first)],
        _ if !ai.source().plan => vec![much(("Balance", "Saldo"), Unit::Usd, first), much(("This month", "Este mes"), Unit::Usd, second)],
        _ => vec![part(SESSION, None, first, 2 * 3600 + 14 * 60), part(WEEK, None, second, 3 * 86400 + 3600)],
    };
    Usage { account: someone(ai), limits, fail: None }
}

/// What the trial does at each step. (The providers by their ids.)
#[derive(Debug)]
enum Does {
    Nothing,
    /// That provider says this much is used; or that it can't be asked, and why.
    Says(&'static str, [f64; 3]),
    Fails(&'static str, Fail),
    Click,
    Esc,
    /// The panel's button: all are asked again.
    Again,
    /// The panel's next page, or the one before.
    Page(bool),
    Look(ValueLook),
    Shows(AiShows),
    /// The marks of the pace come, or go.
    Pace,
    /// Only those are told of.
    Of(&'static [&'static str]),
    /// That one goes on the pill, or off it.
    Pill(&'static str),
    /// In the settings' page: the box to add that one opens (none has that name: it shuts); that is typed there, or in what
    /// narrows the list; it is added, goes one place up, and is taken away.
    Offer(&'static str),
    Type(&'static str),
    Add(&'static str),
    Up(&'static str),
    Remove(&'static str),
    /// The widget is turned off, or on again.
    Turn,
}

/// The trial: what is done, and ms to the next. (57 s in all.)
const RUN: [(Does, u64); 42] = {
    use Does::*;
    const MANY: &[&str] = &["claude_cli", "codex_local", "openrouter", "cursor", "copilot", "deepseek", "zai", "elevenlabs", "gemini", "minimax", "zed", "warp", "openai_admin", "kiro"];
    [
        (Nothing, 2000), // two, both low
        (Says("claude_cli", [64.0, 35.0, 14.0]), 1200),
        (Says("claude_cli", [83.0, 37.0, 15.0]), 1200),
        (Of(MANY), 1800), // fourteen: four on the pill, of which one is money
        (Says("openrouter", [4.18, 15.82, 0.0]), 1500),
        (Pill("codex_local"), 1500), // it leaves the pill, and the next takes its room
        (Pill("codex_local"), 1200),
        (Click, 3000), // the panel, in pages
        (Page(true), 2500),
        (Fails("deepseek", Fail::Rejected), 1800),
        (Page(false), 1500),
        (Says("claude_cli", [97.0, 39.0, 17.0]), 1200),
        (Says("claude_cli", [100.0, 40.0, 17.0]), 1500),
        (Again, 2000), // the button turns while they are asked
        (Pace, 1800),  // a mark on each bar: Claude's week goes well, and its hours don't
        (Shows(AiShows::Left), 1500),
        (Shows(AiShows::Used), 1000),
        (Pace, 700),
        (Fails("codex_local", Fail::Offline), 1200),
        (Fails("claude_cli", Fail::Expired), 1800),
        (Says("codex_local", [9.0, 18.0, 0.0]), 600),
        (Says("claude_cli", [22.0, 41.0, 18.0]), 1000),
        (Esc, 1000),
        (Look(ValueLook::Rings), 1500), // the money has no ring
        (Says("claude_cli", [71.0, 44.0, 20.0]), 1200),
        (Fails("codex_local", Fail::Busy), 1000), // its ring dims too
        (Look(ValueLook::Numbers), 1200),
        // The settings' page, if it is open.
        (Offer("moonshot"), 1800),
        (Type("made-up-key-of-nobody-1a2b"), 1500),
        (Add("moonshot"), 1800),
        (Up("moonshot"), 1200),
        (Offer("grok"), 1800), // an app that isn't signed in, and one that is
        (Offer("windsurf"), 1800),
        (Offer(""), 800),
        (Type("ai"), 1500), // the list, narrowed
        (Type("\u{8}\u{8}"), 1000),
        (Remove("moonshot"), 1500),
        (Of(&["claude_cli"]), 1000),
        (Of(&["claude_cli", "codex_local"]), 1000),
        (Turn, 1000), // the widget off
        (Turn, 500),  // and on
        (Nothing, 0),
    ]
};

/// The trial's thread: the steps of `RUN` one after another, each said on stderr with what was painted in the ones before.
fn pretend(tell: fn(usize)) {
    for (i, (does, wait)) in RUN.iter().enumerate() {
        eprintln!("ai {i}: {does:?}; {} paints so far", PAINTS.load(Relaxed));
        tell(i + 1);
        std::thread::sleep(Duration::from_millis(*wait));
    }
}

/// For a test that goes by what is known, which is everybody's: nobody else's while it is kept, and nothing at first.
#[cfg(test)]
pub fn alone() -> MutexGuard<'static, ()> {
    static ALONE: Mutex<()> = Mutex::new(());
    let alone = held(&ALONE);
    held(&KNOWN).clear();
    alone
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// How many times the made-up provider of these tests was asked. (One test for all of it: what is asked is everybody's.)
    static ASKED: AtomicUsize = AtomicUsize::new(0);

    fn answer(ai: Ai) -> Usage {
        ASKED.fetch_add(1, Relaxed);
        if ai == Ai::CODEX { Usage::failed(Account::default(), Fail::SignedOut) } else { made_up(ai, [5.0; 3]) }
    }

    fn answered(ais: &mut Ais) {
        while held(&LINE).0.is_some() {
            std::thread::sleep(Duration::from_millis(2));
        }
        ais.take();
    }

    #[test]
    fn it_is_asked_when_it_comes_on_and_when_it_is_old_and_never_while_off() {
        let _alone = alone();
        let zed = Ai::of("zed").unwrap(); // (one that may be asked every minute)
        let on = Settings { widgets: vec![Widget::Ai], ai_providers: vec![zed, Ai::CODEX], ..Settings::default() };
        let off = Settings { widgets: Vec::new(), ..on.clone() };
        let mut ais = Ais { ask: Some(answer), ..Ais::watch(&mut off.clone(), false, false, |_| {}) };
        ais.want(&off);
        ais.told = Instant::now().checked_sub(EVERY).unwrap();
        ais.tick();
        assert_eq!(ASKED.load(Relaxed), 0);
        // On: both, once. The one with no sign-in isn't told of, and the settings know.
        ais.want(&on);
        ais.want(&on);
        answered(&mut ais);
        assert_eq!(ASKED.load(Relaxed), 2);
        assert!(ais.plans().iter().map(|p| p.0).eq([zed]));
        assert_eq!([zed, Ai::CODEX].map(|ai| known(ai).unwrap().fail), [None, Some(Fail::SignedOut)]);
        // A minute later nobody is asked by itself, and five minutes later both.
        let ago = |by: Duration| Instant::now().checked_sub(by);
        (ais.told, ais.when) = (ago(FRESH).unwrap(), [ago(FRESH); HOW_MANY]);
        ais.tick();
        answered(&mut ais);
        assert_eq!(ASKED.load(Relaxed), 2);
        (ais.told, ais.when) = (ago(FRESH).unwrap(), [ago(EVERY); HOW_MANY]);
        ais.tick();
        answered(&mut ais);
        assert_eq!(ASKED.load(Relaxed), 4);
        // Off and on at once: what is known is of now. A while after, it is asked and the old numbers aren't told.
        ais.want(&off);
        assert!(ais.plans().is_empty());
        ais.want(&on);
        assert!(ais.plans().len() == 1 && ASKED.load(Relaxed) == 4);
        ais.want(&off);
        ais.when = [ago(FRESH); HOW_MANY];
        ais.want(&on);
        assert!(ais.plans().is_empty());
        answered(&mut ais);
        assert!(ais.plans().len() == 1 && ASKED.load(Relaxed) == 6);
        // Taken away and added again it starts anew, however soon. And one that asks for more time has it.
        ais.want(&Settings { ai_providers: vec![Ai::CODEX], ..on.clone() });
        ais.want(&on);
        answered(&mut ais);
        assert_eq!(ASKED.load(Relaxed), 7);
        ais.when = [ago(FRESH); HOW_MANY];
        assert!(ais.older(zed, FRESH) && !ais.older(Ai::CLAUDE, FRESH));
        // The user asks: also one that asks for more time, but not one of a moment ago, nor one that said to wait.
        let mut both = Ais { on: vec![zed, Ai::CLAUDE], when: [ago(SOON); HOW_MANY], ..Ais::watch(&mut off.clone(), false, false, |_| {}) };
        assert_eq!(both.soon(), [zed, Ai::CLAUDE]);
        both.said[Ai::CLAUDE.place()] = Some(Usage::failed(Account::default(), Fail::Busy));
        assert_eq!(both.soon(), [zed]);
        both.when[zed.place()] = Some(Instant::now());
        assert!(both.soon().is_empty());
        // What is told is as old as the oldest of what went well.
        both.said[zed.place()] = Some(made_up(zed, START));
        (both.since[zed.place()], both.since[Ai::CLAUDE.place()]) = (Some(9), Some(5));
        assert_eq!(both.oldest(), Some(9));
        // What was asked of one that is gone when it answers is nobody's.
        held(&ANSWERS).push((Ai::CLAUDE, made_up(Ai::CLAUDE, START)));
        ais.take();
        assert!(ais.said[Ai::CLAUDE.place()].is_none());
    }

    #[test]
    fn a_run_that_is_tried_asks_nobody() {
        let _alone = alone();
        let all: Vec<Ai> = Ai::all().collect();
        let mut chosen = Settings { widgets: vec![Widget::Ai], ai_providers: all.clone(), ..Settings::default() };
        let ais = Ais::watch(&mut chosen, false, false, |_| {});
        assert!(ais.ask.is_none() && !REAL.load(Relaxed) && ais.plans().len() == all.len());
        assert!(ais.plans().iter().all(|(ai, usage)| usage.account == someone(*ai) && !usage.limits.is_empty()));
    }

    #[test]
    fn the_trial_ends_when_it_says_and_knows_its_providers() {
        assert_eq!(RUN.iter().map(|step| step.1).sum::<u64>() / 1000, 57);
        for (does, _) in &RUN {
            let ids: &[&str] = match does {
                Does::Of(ids) => ids,
                Does::Says(id, _) | Does::Fails(id, _) | Does::Pill(id) | Does::Add(id) | Does::Up(id) | Does::Remove(id) => std::slice::from_ref(id),
                Does::Offer(id) if !id.is_empty() => std::slice::from_ref(id),
                _ => &[],
            };
            assert!(ids.iter().all(|id| Ai::of(id).is_some()), "{does:?}");
        }
    }
}
