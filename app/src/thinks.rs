//! Who thinks for Lumbi, for the settings: whether its key or its program is there, and the models it has. Looked at only
//! when the person opens that card or chooses it; and in a run that is tried all of it is made up.
use lumbak_core::lumbi::{Maker, Way};
use lumbak_platform::brain::{self, Brain, Trouble, Word};
use lumbak_platform::vault;
use std::sync::{Mutex, MutexGuard, PoisonError};

type Models = Result<Vec<(String, String)>, Trouble>;
type Found = Option<(&'static str, Option<Brain>, Option<Models>)>;

/// Whose models were asked for last, who is asking, and what came.
static FOUND: Mutex<Found> = Mutex::new(None);

fn found() -> MutexGuard<'static, Found> { FOUND.lock().unwrap_or_else(PoisonError::into_inner) }

/// What it needs is there: its program, or its key.
pub fn there(maker: &Maker) -> bool {
    match maker.way {
        _ if maker.local() || !crate::ai::real() => maker.page().is_none(),
        Way::Program(_, exe, _) => brain::find(exe).is_some(),
        Way::Api(..) => vault::key(maker.id).is_some(),
    }
}

/// Its key is kept in Windows' vault. False if it wouldn't.
pub fn keep(maker: &Maker, key: &str) -> bool { !crate::ai::real() || vault::keep(maker.id, key).is_ok() }

/// Its key goes, unless it is the AI widget's too.
pub fn forget(maker: &Maker, shared: bool) {
    *found() = None;
    if crate::ai::real() && !shared && maker.page().is_some() { _ = vault::forget(maker.id); }
}

/// Ask it which models it has, if it wasn't. `tell` is told when that is known.
pub fn look(maker: &'static Maker, tell: fn()) {
    let mut all = found();
    if all.as_ref().is_some_and(|f| f.0 == maker.id && (f.1.is_some() || matches!(f.2, Some(Ok(_))))) { return }
    let some = maker.models();
    *all = Some(if !crate::ai::real() {
        (maker.id, None, Some(Ok(["fast", "clever"].map(|m| (m.into(), m.into())).to_vec())))
    } else if !some.is_empty() || matches!(maker.way, Way::Program(lumbak_core::lumbi::Speaks::Codex, ..)) {
        // (Codex doesn't say which it has but in a talk of its own: one is written by hand, or it is the one it is set to.)
        (maker.id, None, Some(Ok(some.iter().map(|m| ((*m).into(), (*m).into())).collect())))
    } else {
        let brain = Brain::new(maker, "", String::new(), false, None, tell);
        let lost = brain.is_none().then_some(Err(Trouble::Broken));
        (maker.id, brain, lost)
    });
}

/// It left word. True if there is something to tell.
pub fn came() -> bool {
    let mut all = found();
    let Some((_, asking, models)) = &mut *all else { return false };
    let mut any = false;
    while let Some(word) = asking.as_ref().and_then(Brain::heard) {
        match word {
            Word::Models(found) => *models = Some(Ok(found)),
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

pub fn models(maker: &Maker) -> Option<Models> { found().as_ref().filter(|f| f.0 == maker.id).and_then(|f| f.2.clone()) }

/// Why it can't, and what the person can do about it.
pub fn trouble(why: Trouble, maker: &Maker) -> String {
    let (say, name) = (crate::say::<String>, maker.name());
    match why {
        Trouble::NoKey => say(format!("{name} has no key: give it one in Settings › Widgets › Lumbi."), format!("{name} no tiene clave: dásela en Ajustes › Widgets › Lumbi.")),
        Trouble::BadKey => say(format!("{name} doesn't accept its key, or that model isn't for it."), format!("{name} no acepta su clave, o ese modelo no entra con ella.")),
        Trouble::NoCredit => say(format!("There is no credit left at {name}."), format!("No queda saldo en {name}.")),
        Trouble::NoModel => say(format!("{name} doesn't have that model: choose another in Settings › Widgets › Lumbi."), format!("{name} no tiene ese modelo: elige otro en Ajustes › Widgets › Lumbi.")),
        Trouble::Busy => say(format!("{name} is too busy, or your limit was reached. Try later."), format!("{name} está saturado, o has llegado a tu límite. Prueba más tarde.")),
        Trouble::Offline if maker.local() => say(format!("{name} isn't running on this PC."), format!("{name} no está abierto en este PC.")),
        Trouble::Offline => say(format!("I can't reach {name}. Is there a connection?"), format!("No llego a {name}. ¿Hay conexión?")),
        Trouble::NoProgram => say(format!("The command line of {name} isn't on this PC: install it and sign in to it once."), format!("La línea de comandos de {name} no está en este PC: instálala e inicia sesión en ella una vez.")),
        Trouble::SignedOut => say(format!("{name} isn't signed in on this PC: open it and sign in."), format!("{name} no tiene la sesión iniciada en este PC: ábrelo e inicia sesión.")),
        Trouble::Itself => say(format!("{name} went to do something by itself, and I stopped it."), format!("{name} iba a hacer algo por su cuenta y lo he parado.")),
        Trouble::Broken => say(format!("{name} didn't answer as it should. Try again."), format!("{name} no ha respondido como debía. Vuelve a probar.")),
    }
}
