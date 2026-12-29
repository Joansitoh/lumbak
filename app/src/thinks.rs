//! Who thinks for Lumbi, for the settings: which of them are connected, and the models the chosen one has. Looked at only
//! when the person opens that page or chooses one; and in a run that is tried all of it is made up. And the microphones there
//! are to hear the person by.
use lumbak_core::ai::{Ai, Fail};
use lumbak_core::lumbi::live::{Hears, SCRIBES};
use lumbak_core::lumbi::{MAKERS, Maker, Speaks, Way, wire};
use lumbak_core::settings::Settings;
use lumbak_platform::brain::{self, Brain, Trouble, Word};
use lumbak_platform::here::{self, State};
use lumbak_platform::{outputs, vault};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// What something is asked by, and called.
type Named = (String, String);
type Models = Result<Vec<Named>, Trouble>;

/// Whose models were asked for last, and with which of them; who is asking; what came, and how much that one can think.
struct Found { maker: &'static str, model: String, asking: Option<Brain>, models: Option<Models>, levels: Vec<Named> }

static FOUND: Mutex<Option<Found>> = Mutex::new(None);
/// The microphones; and who can write down what is heard: the makers whose key there is.
#[derive(PartialEq)]
struct Ears { microphones: Vec<Named>, keys: Vec<&'static str> }

/// Those, once somebody wanted to know; and whether they are others than those that were told.
static HEARD_BY: Mutex<(Option<Ears>, bool)> = Mutex::new((None, false));

/// Those whose program is on this PC, or whose key there is, once somebody has looked; and whether they are others than those
/// that were told.
static THERE: Mutex<(Option<Vec<&'static str>>, bool)> = Mutex::new((None, false));

fn found() -> MutexGuard<'static, Option<Found>> { FOUND.lock().unwrap_or_else(PoisonError::into_inner) }
fn heard_by() -> MutexGuard<'static, (Option<Ears>, bool)> { HEARD_BY.lock().unwrap_or_else(PoisonError::into_inner) }

/// (Where nobody is asked every program is there, and no key but those that are given.)
fn there() -> MutexGuard<'static, (Option<Vec<&'static str>>, bool)> {
    let mut there = THERE.lock().unwrap_or_else(PoisonError::into_inner);
    if !crate::ai::real() { there.0.get_or_insert_with(|| MAKERS.iter().filter(|m| m.program()).map(|m| m.id).collect()); }
    there
}

/// Whether one can think for Lumbi, as far as is known.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stands {
    Looking,
    Ready,
    /// It isn't connected, and that is what it lacks.
    Lacks(Trouble),
}

/// By its key; or by its program and, where the AI accounts know of that program's sign-in, by that. (One that runs on this PC needs
/// nothing.)
pub fn stands(maker: &Maker, chosen: &Settings) -> Stands {
    let has = there().0.as_ref().map(|all| all.contains(&maker.id));
    match (has, maker.signs()) {
        _ if maker.local() => Stands::Ready,
        (None, _) => Stands::Looking,
        (Some(false), _) => Stands::Lacks(if maker.program() { Trouble::NoProgram } else { Trouble::NoKey }),
        (_, None) => Stands::Ready,
        (_, Some(of)) => match account(of, chosen).map(crate::ai::known) {
            None => Stands::Lacks(Trouble::SignedOut),
            Some(None) => Stands::Looking,
            // (Of any other failure it can be asked again, and most renew their sign-in by themselves.)
            Some(Some(known)) if known.fail == Some(Fail::SignedOut) => Stands::Lacks(Trouble::SignedOut),
            Some(Some(_)) => Stands::Ready,
        },
    }
}

/// The account it goes by: its program's own; but of Antigravity's one of lumbak's, the first of the person's.
fn account(of: Ai, chosen: &Settings) -> Option<Ai> {
    if of == Ai::ANTIGRAVITY { chosen.ai_providers.iter().copied().find(|ai| ai.ours() && ai.first() == of) } else { Some(of) }
}

/// The settings with that one thinking for Lumbi, by its name; or nobody, by none. As they were, if it was that already.
pub fn chosen(id: &str, was: &Settings) -> Settings {
    if was.lumbi_ai == id { return was.clone() }
    Settings { lumbi_ai: id.into(), lumbi_model: String::new(), lumbi_effort: String::new(), lumbi_sees: false, lumbi_free: false, ..was.clone() }
}

/// Nobody has looked yet at which are connected.
pub fn unknown() -> bool { there().0.is_none() }

/// See which are connected, off this thread. `tell` is told when that is known.
pub fn look_around(chosen: &Settings, tell: fn()) {
    crate::ai::look(MAKERS.iter().filter_map(Maker::signs).filter_map(|of| account(of, chosen)).collect(), || crate::post(crate::WM_AI));
    if !crate::ai::real() { return }
    _ = std::thread::Builder::new().spawn(move || {
        let now = MAKERS.iter().filter(|maker| match maker.way {
            _ if maker.local() => false,
            Way::Program(_, exe, _) => brain::find(exe).is_some(),
            Way::Api(..) => vault::key(maker.id).is_some(),
        }).map(|maker| maker.id).collect();
        let mut had = there();
        if had.0.as_ref() != Some(&now) {
            *had = (Some(now), true);
            tell();
        }
    });
}

/// Its key is kept in Windows' vault. False if it wouldn't.
pub fn keep(maker: &Maker, key: &str) -> bool {
    let kept = !crate::ai::real() || vault::keep(maker.id, key).is_ok();
    if kept && let Some(all) = there().0.as_mut().filter(|all| !all.contains(&maker.id)) { all.push(maker.id); }
    kept
}

/// Its key goes, unless it is the AI widget's too.
pub fn forget(maker: &Maker, shared: bool) {
    *found() = None;
    if shared || maker.page().is_none() { return }
    if crate::ai::real() { _ = vault::forget(maker.id); }
    if let Some(all) = there().0.as_mut() { all.retain(|id| *id != maker.id); }
}

/// Ask it which models it has, and how much that one can think, if it wasn't. `tell` is told when that is known.
pub fn look(maker: &'static Maker, model: &str, tell: fn()) {
    let mut all = found();
    if all.as_ref().is_some_and(|f| f.maker == maker.id && f.model == model && (f.asking.is_some() || matches!(f.models, Some(Ok(_))))) { return }
    let named = |all: &[&str]| all.iter().map(|m| ((*m).into(), (*m).into())).collect::<Vec<Named>>();
    let known = |models, levels| Found { maker: maker.id, model: model.into(), asking: None, models: Some(models), levels };
    *all = Some(if !crate::ai::real() {
        known(Ok(named(&["fast", "clever"])), named(&["low", "medium", "high"]))
    } else if matches!(maker.way, Way::Program(Speaks::Claude | Speaks::Codex, ..)) {
        // (Codex doesn't say which it has but in a talk of its own: one is written by hand, or it is the one it is set to.)
        known(Ok(named(maker.models())), named(maker.levels(model)))
    } else {
        let asking = Brain::new(maker, model, "", String::new(), false, None, tell);
        let lost = asking.is_none().then_some(Err(Trouble::Broken));
        // (What is known of it is still shown while its other model is asked about.)
        let (models, levels) = all.take().filter(|f| f.maker == maker.id).map_or((None, Vec::new()), |f| (f.models, f.levels));
        Found { maker: maker.id, model: model.into(), asking, models: lost.or(models), levels }
    });
}

/// Another model was chosen: it is asked about, if the settings had it looked at.
pub fn follow(maker: &'static Maker, model: &str, tell: fn()) {
    let looked = found().as_ref().is_some_and(|f| f.maker == maker.id && f.model != model);
    if looked { look(maker, model, tell); }
}

/// Look which microphones there are, and who can hear by them, on a thread of its own; `again` only if it was done before. `tell` as above.
pub fn listen_for_microphones(again: bool, tell: fn()) {
    if !crate::ai::real() || again && heard_by().0.is_none() { return }
    _ = std::thread::Builder::new().spawn(move || {
        let now = Ears {
            microphones: outputs::microphones().into_iter().map(|m| (m.id, m.name)).collect(),
            keys: SCRIBES.iter().map(|s| s.id).filter(|id| vault::key(id).is_some()).collect(),
        };
        let mut had = heard_by();
        if had.0.as_ref() != Some(&now) {
            *had = (Some(now), true);
            tell();
        }
    });
}

/// By id and name. None: it isn't known yet.
pub fn microphones() -> Option<Vec<Named>> {
    if !crate::ai::real() { return Some([("{a}", "Microphone (Webcam)"), ("{b}", "Headset (Made up)")].map(|m| (m.0.into(), m.1.into())).to_vec()) }
    heard_by().0.as_ref().map(|ears| ears.microphones.clone())
}

/// Whose keys there are among who writes down what is heard. None: it isn't known yet.
pub fn hearers() -> Option<Vec<&'static str>> {
    if !crate::ai::real() { return Some(vec!["openai", "venice"]) }
    heard_by().0.as_ref().map(|ears| ears.keys.clone())
}

/// What hears on this PC is on its way, or came.
static BROUGHT: AtomicBool = AtomicBool::new(false);

fn brought() {
    BROUGHT.store(true, SeqCst);
    crate::post(crate::lumbi::MODELS);
}

/// How what hears on this PC is.
pub fn here() -> State { if crate::ai::real() { here::state() } else { State::Missing } }

pub fn bring_here() { if crate::ai::real() { here::bring(brought); } }

/// It stops coming, or goes. (On a thread of its own: its program may be ending still.)
pub fn forget_here() {
    if !crate::ai::real() { return }
    _ = std::thread::Builder::new().spawn(|| { here::forget(); brought(); });
}

/// By whom the person is heard.
pub fn hears(chosen: &str, thinks: Option<&'static Maker>) -> Hears { Hears::of(chosen, thinks) }

/// It left word. True if there is something to tell.
pub fn came() -> bool {
    let mut any = std::mem::take(&mut heard_by().1) | std::mem::take(&mut there().1) | BROUGHT.swap(false, SeqCst);
    let mut all = found();
    let Some(Found { asking, models, levels, .. }) = &mut *all else { return any };
    while let Some(word) = asking.as_ref().and_then(Brain::heard) {
        match word {
            Word::Models(found, thinks) => (*models, *levels) = (Some(Ok(found)), thinks),
            Word::Over(how) => {
                if let Err(why) = how { *models = Some(Err(why)); }
                *models = models.take().or(Some(Ok(Vec::new())));
                *asking = None;
            }
            _ => continue,
        }
        any = true;
    }
    any
}

pub fn models(maker: &Maker) -> Option<Models> { found().as_ref().filter(|f| f.maker == maker.id).and_then(|f| f.models.clone()) }

/// How much that model can be told to think, least first, and what each is called. None: it can't.
pub fn levels(maker: &Maker, model: &str) -> Vec<Named> {
    let said = found().as_ref().filter(|f| f.maker == maker.id).map(|f| f.levels.clone()).unwrap_or_default();
    // (One of them is told as it starts, and says nothing of it.)
    let own = || if maker.program() { maker.levels(model).iter().map(|l| ((*l).into(), String::new())).collect() } else { Vec::new() };
    let mut all: Vec<Named> = if said.is_empty() { own() } else { said };
    all.retain(|l| wire::effort(&l.0));
    // (A row has room for so many: the least of them are what "Automatic" is already.)
    let more = all.len().saturating_sub(5);
    all.drain(..more);
    all.into_iter().map(|(id, name)| {
        let word = match &*id {
            "none" | "off" => crate::say("None", "Nada"),
            "minimal" => crate::say("Minimal", "Mínimo"),
            "low" => crate::say("Low", "Bajo"),
            "medium" => crate::say("Medium", "Medio"),
            "high" => crate::say("High", "Alto"),
            "xhigh" | "extra" | "extra_high" => crate::say("Very high", "Muy alto"),
            "max" => crate::say("Maximum", "Máximo"),
            _ if name.is_empty() => &id,
            _ => &name,
        }.to_string();
        (id, word)
    }).collect()
}

/// Why it can't, and what the person can do about it: in two sentences.
fn told(why: Trouble, maker: &Maker) -> (String, String) {
    let (say, name) = (crate::say::<String>, maker.name());
    let another = || say("Try again, or choose another AI or model in Settings › Lumbi.".into(), "Vuelve a probar, o elige otra IA u otro modelo en Ajustes › Lumbi.".into());
    let other = || say("Choose another in Settings › Lumbi.".into(), "Elige otro en Ajustes › Lumbi.".into());
    match why {
        // (Its program is never run for the account it has by itself.)
        Trouble::SignedOut if maker.signs() == Some(Ai::ANTIGRAVITY) => (say(format!("Lumbi needs its own sign-in to {name}, once."), format!("Lumbi necesita su propia sesión de {name}, una sola vez.")),
            say("Begin it in Settings › Lumbi.".into(), "Iníciala en Ajustes › Lumbi.".into())),
        Trouble::NoKey => (say(format!("{name} has no key."), format!("{name} no tiene clave.")), say("Give it one in Settings › Lumbi.".into(), "Dásela en Ajustes › Lumbi.".into())),
        Trouble::BadKey => (say(format!("{name} doesn't accept its key, or that model isn't for it."), format!("{name} no acepta su clave, o ese modelo no entra con ella.")),
            say("Change either in Settings › Lumbi.".into(), "Cambia una u otro en Ajustes › Lumbi.".into())),
        Trouble::NoCredit => (say(format!("There is no credit left at {name}."), format!("No queda saldo en {name}.")), say("Add some on its website, or choose another AI in Settings › Lumbi.".into(), "Recarga en su web, o elige otra IA en Ajustes › Lumbi.".into())),
        Trouble::NoModel => (say(format!("{name} doesn't have that model."), format!("{name} no tiene ese modelo.")), other()),
        Trouble::Busy => (say(format!("{name} is too busy, or your limit was reached."), format!("{name} está saturado, o has llegado a tu límite.")), say("Try later, or choose another AI in Settings › Lumbi.".into(), "Prueba más tarde, o elige otra IA en Ajustes › Lumbi.".into())),
        Trouble::Offline if maker.local() => (say(format!("{name} isn't running on this PC."), format!("{name} no está abierto en este PC.")), say("Open it and try again.".into(), "Ábrelo y vuelve a probar.".into())),
        Trouble::Offline => (say(format!("I can't reach {name}."), format!("No llego a {name}.")), say("Check the connection and try again.".into(), "Mira si hay conexión y vuelve a probar.".into())),
        Trouble::NoProgram => (say(format!("The command line of {name} isn't on this PC."), format!("La línea de comandos de {name} no está en este PC.")), say("Install it and sign in to it once.".into(), "Instálala e inicia sesión en ella una vez.".into())),
        Trouble::SignedOut => (say(format!("{name} isn't signed in on this PC."), format!("{name} no tiene la sesión iniciada en este PC.")), say("Open it, sign in and try again.".into(), "Ábrelo, inicia sesión y vuelve a probar.".into())),
        Trouble::Itself => (say(format!("{name} went for its own tools and not mine, so I stopped it."), format!("{name} ha tirado de sus propias herramientas y no de las mías, así que lo he parado.")), another()),
        Trouble::Broken => (say(format!("{name} didn't answer as it should."), format!("{name} no ha respondido como debía.")), another()),
    }
}

/// Both, for the panel.
pub fn trouble(why: Trouble, maker: &Maker) -> String { let (wrong, then) = told(why, maker); format!("{wrong} {then}") }

/// The first alone, for where the rest is at hand.
pub fn wrong(why: Trouble, maker: &Maker) -> String { told(why, maker).0 }
