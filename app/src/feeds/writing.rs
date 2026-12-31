//! What the user writes with, said beside the system's signs while there is more than one keyboard or input method to write with: a
//! click there offers the others. Windows tells nobody when it is another, but the window in front is given its place again each time,
//! just before or after: then it is looked at for a moment, off the loop.
use crate::bar::{Act, Offer};
use crate::*;
use lumbak_platform::methods::{self, Method};
use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicU32};

struct Known {
    short: String,
    name: String,
    method: Method,
}

/// Those there are, and the one in use.
static KNOWN: Mutex<(Vec<Known>, usize)> = Mutex::new((Vec::new(), 0));
/// The app in front: a bar of ours that has the keyboard for a moment says nothing of what the user writes in.
static FRONT: AtomicIsize = AtomicIsize::new(0);
/// How many keyboards there were when last read.
static HAD: AtomicI32 = AtomicI32::new(0);
/// It is read, and the user wants it on the bar.
static READS: AtomicBool = AtomicBool::new(false);
static SHOWN: AtomicBool = AtomicBool::new(true);

/// The signs that stand for each of those: no typeface has any of them.
const FIRST: u32 = 0xF0000;

/// How many times it has been looked at since something may have changed; at the last, nobody is looking.
static LOOKED: AtomicU32 = AtomicU32::new(LOOKS);
const LOOKS: u32 = 7;

/// From now on it is read. (Not in a trial with made-up things.)
pub fn begin() {
    READS.store(true, Relaxed);
    follow();
}

/// It may be another, or be about to: it is looked at more and more seldom, for a second and a bit, and each change is said as it is seen.
fn follow() {
    if LOOKED.swap(0, Relaxed) < LOOKS {
        return; // (who is looking begins again)
    }
    lumbak_core::aside::spawn(|| loop {
        if look() {
            post(WM_WRITES);
        }
        let n = LOOKED.fetch_add(1, Relaxed);
        if n + 1 >= LOOKS {
            break;
        }
        std::thread::sleep(Duration::from_millis(20 << n));
    });
}

/// Reads them. True: something is not as it was.
fn look() -> bool {
    let window = FRONT.load(Relaxed);
    HAD.store(methods::many(), Relaxed);
    let all = methods::all();
    let now = methods::now(&all, window);
    let all: Vec<Known> = if all.len() > 1 { all.into_iter().map(|method| Known { short: method.short(), name: method.name(), method }).collect() } else { Vec::new() };
    let mut known = lumbak_core::held(&KNOWN);
    // (A console's window doesn't say: what was in use goes on.)
    let now = now.unwrap_or(known.1);
    let same = known.1 == now && known.0.iter().map(|one| &one.name).eq(all.iter().map(|one| &one.name));
    *known = (all, now);
    !same
}

/// That window is in front, maybe once more. With one keyboard there is nothing to look at, until there is another.
pub fn fronted(window: isize) {
    FRONT.store(window, Relaxed);
    if READS.load(Relaxed) && (!lumbak_core::held(&KNOWN).0.is_empty() || HAD.load(Relaxed) != methods::many()) {
        follow();
    }
}

/// The system's signs, with what the user writes with before them if there is a choice and they want it (`shown`).
pub fn with(system: &str, shown: bool) -> String {
    SHOWN.store(shown, Relaxed);
    sign().into_iter().chain(system.chars()).collect()
}

fn sign() -> Option<char> {
    let known = lumbak_core::held(&KNOWN);
    known.0.get(known.1).filter(|_| SHOWN.load(Relaxed)).and_then(|_| char::from_u32(FIRST + known.1 as u32))
}

/// The one there would be, with the user having it off the bar.
pub fn waits() -> Option<char> {
    let known = lumbak_core::held(&KNOWN);
    known.0.get(known.1).filter(|_| !SHOWN.load(Relaxed)).and_then(|_| char::from_u32(FIRST + known.1 as u32))
}

/// Whether that is one of those signs.
pub fn is(sign: char) -> bool {
    (FIRST..FIRST + 0x100).contains(&sign.into())
}

/// The letters it is written with.
pub fn letters(sign: char) -> Option<String> {
    let n = u32::from(sign).checked_sub(FIRST)? as usize;
    lumbak_core::held(&KNOWN).0.get(n).map(|one| one.short.clone())
}

/// What the first of the system's signs is, if it is that one.
pub fn says() -> Option<String> {
    sign()?;
    let known = lumbak_core::held(&KNOWN);
    known.0.get(known.1).map(|one| one.name.clone())
}

/// What a click offers: each of them, the one in use with its mark; Windows' settings for them; and the sign off the bar.
pub fn offers() -> [Vec<Offer>; 2] {
    let known = lumbak_core::held(&KNOWN);
    let all = known.0.iter().enumerate().map(|(n, one)| Offer { act: Act::Write(n), sign: if n == known.1 { "\u{E73E}" } else { "" }, name: one.name.clone() }).collect();
    [all, vec![Offer { act: Act::Languages, sign: "\u{E713}", name: say("Language settings", "Configuración de idioma").into() }, Offer { act: Act::Unsaid, sign: "\u{E711}", name: say("Take off the bar", "Quitar de la barra").into() }]]
}

/// The user writes with that one from now on, in the app in front.
pub fn choose(n: usize) {
    let Some(method) = lumbak_core::held(&KNOWN).0.get(n).map(|one| one.method) else { return };
    lumbak_core::aside::spawn(move || {
        if let Err(e) = method.choose(FRONT.load(Relaxed)) {
            eprintln!("lumbak: the keyboard wasn't changed: {e}");
        }
        follow();
    });
}

/// As if there were these, and that one in use.
#[cfg(test)]
pub fn pretend(all: &[(&str, &str)], now: usize) {
    *lumbak_core::held(&KNOWN) = (all.iter().map(|(short, name)| Known { short: (*short).into(), name: (*name).into(), method: Method::none() }).collect(), now);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_said_only_with_more_than_one_and_if_it_is_wanted() {
        pretend(&[("ESP", "Spanish"), ("中", "Pinyin")], 1);
        let all = with("ab", true);
        let first = all.chars().next().unwrap();
        assert!(all.ends_with("ab") && all.chars().count() == 3 && is(first) && letters(first).as_deref() == Some("中") && says().as_deref() == Some("Pinyin"));
        assert!(offers()[0].iter().map(|o| !o.sign.is_empty()).eq([false, true]));
        assert!(with("ab", false) == "ab" && says().is_none());
        on_the_bar().unwrap();
        pretend(&[], 0);
        assert!(with("ab", true) == "ab" && says().is_none() && !is('a') && letters('a').is_none());
    }

    /// (In one test: those there are, are one thing for all.)
    fn on_the_bar() -> Result<()> {
        use crate::bar::seen::{Seen, looked_at};
        use lumbak_core::settings::{Look, Settings};
        for look in [Look::Islands, Look::Base, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista, Look::Macos] {
            for (short, position) in [("ESP", Edge::Bottom), ("中", Edge::Left)] {
                let mut t = Seen::with(Settings { look, position, ..Settings::default() }, 1.0)?;
                pretend(&[("ENG", "English (United States)"), (short, "The one in use")], 1);
                let sign = |key: &str| bar::Sign { key: key.into(), icon: crate::bar::Drawn::Icon(std::sync::Arc::new(lumbak_platform::icons::Icon { w: 1, h: 1, bgra: vec![0; 4] })) };
                let system = with("\u{E839}\u{E767}", true);
                t.bar.sign(&t.painter, [vec![], vec![sign("b")], vec![]], &system)?;
                let on = Hit::Sign(system.chars().position(is).unwrap());
                let (x, y) = t.at(on);
                let hit = t.bar.hit(x, y);
                assert!(hit == Some(on) && t.bar.writes(on) && t.bar.flyout_of(on).is_none(), "{look:?} {position:?}: {hit:?} at {x},{y}");
                assert!(!t.bar.writes(Hit::Sign(1)));
                t.bar.menu(&t.engine, &t.painter, (x, y), Some(&About { on, name: "", of: Of::Offers(&offers()) }))?;
                assert!(t.bar.menu_shown());
                looked_at(&t, &format!("writes-{look:?}-{position:?}"))?;
                // The bar's own, asked for on the tray, has the way to the tray's settings; and nowhere else.
                let mut has = |on| -> Result<bool> {
                    t.bar.menu_away()?;
                    let at = t.at(on);
                    t.bar.menu(&t.engine, &t.painter, at, None)?;
                    looked_at(&t, &format!("tray-menu-{look:?}-{position:?}-{on:?}"))?;
                    Ok(t.bar.acts().iter().any(|(act, _)| *act == Act::TraySettings))
                };
                assert!(has(Hit::System)? && !has(Hit::Clock)?, "{look:?} {position:?}");
            }
        }
        Ok(())
    }
}
