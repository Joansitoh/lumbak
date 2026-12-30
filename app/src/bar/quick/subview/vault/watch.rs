//! What the loop looks at: which clocks are due, and what is asked for a moment.
use super::*;

/// What of the passwords shows on some bar, and what the pill offers. The loop's.
#[derive(Default)]
pub struct Seen {
    views: bool,
    pub(super) connects: bool,
    /// The entry whose code is offered, and until when; and the code that shows.
    pub(super) offer: Option<(At, Instant)>,
    pub(super) code: Option<Code>,
    pub(super) timer: usize,
    /// How a new password is made, as it was last remembered.
    pub(super) recipe: Recipe,
}

/// What there is to tell after a turn of the loop.
#[derive(Default)]
pub struct Due {
    /// The bars' vaults, and the panels with them.
    pub tell: bool,
    /// The pill: what it offers is another code, or nothing any more.
    pub code: Option<Option<Code>>,
    /// How a new password is made, to be remembered: another way than before, once its page is left.
    pub recipe: Option<String>,
}

impl Seen {
    /// `recipe`: how the last one was made, as it was remembered.
    pub fn new(recipe: &str) -> Seen {
        let recipe = Recipe::read(recipe);
        making::remember(recipe);
        Seen { recipe, ..Seen::default() }
    }

    pub fn ticks(&self, timer: usize) -> bool {
        self.timer != 0 && self.timer == timer
    }

    /// At the end of each turn of the loop: the vaults are told as the page opens; one that nobody waits for any more isn't connected; the
    /// pill offers what it has to; no capture has a window with any of it; and a timer rings when something of that is due, and only then.
    // ponytail: the key of the code that shows is opened at each turn, some microseconds. When it is due could be kept.
    pub fn look(&mut self, bars: &mut [&mut Bar], vaults: &mut dyn Holds) -> Due {
        let mut due = Due::default();
        let views = bars.iter().any(|bar| bar.vaulting());
        let connects = bars.iter().any(|bar| bar.vaulting() && bar.quick.vault.page.connects());
        let leaves: Vec<u32> = bars.iter_mut().filter_map(|bar| bar.quick.vault.leaves.take()).collect();
        // (The panel closed, whoever signs in is waited for: `stays`. It is over once they go somewhere else in it.)
        if views && std::mem::replace(&mut self.connects, connects) && !connects || !leaves.is_empty() {
            for one in vaults.told() {
                match one.stage {
                    _ if one.id == 0 => vaults.asks(0, Ask::Forget, None),
                    // (One there is stays: as open as it was, or locked.)
                    Stage::Needs(_) | Stage::Browser => vaults.asks(one.id, Ask::Leave, None),
                    // (Its code is on its way already.)
                    Stage::Working if leaves.contains(&one.id) => vaults.asks(one.id, if one.held.is_none() { Ask::Lock } else { Ask::Leave }, None),
                    _ => continue,
                }
                due.tell = views;
            }
        }
        if !bars.iter().any(|bar| bar.quick.vault.page == Page::Make) && std::mem::replace(&mut self.recipe, recipe()) != recipe() {
            due.recipe = Some(recipe().line());
        }
        if !views {
            *lumbak_core::held(&PASTED) = None;
        }
        if !std::mem::replace(&mut self.views, views) && views {
            vaults.used();
            due.tell = true;
        }
        // (A bar just made, whose tile doesn't know yet.)
        due.tell |= bars.iter().any(|bar| bar.quick.vault.lock.is_none());
        let mut rings: Vec<Duration> = stays::left().into_iter().collect();
        for bar in bars.iter_mut().filter(|bar| bar.vaulting()) {
            let desk = &mut bar.quick.vault;
            if let Some((vault, what)) = desk.sends.take() {
                vaults.asks(vault, Ask::Write(what), None);
                due.tell = true;
            }
            // (What isn't saved goes with its vault: it is said a while before.)
            let left = vaults.locks().filter(|_| desk.unsaved()).map(|at| at.saturating_duration_since(Instant::now()));
            let soon = left.is_some_and(|left| left <= SOON);
            due.tell |= std::mem::replace(&mut desk.locks_soon, soon) != soon;
            rings.extend(left.filter(|_| !soon).map(|left| left - SOON));
            let next = desk.due();
            if next.is_some_and(|next| next.is_zero()) {
                desk.ends();
                due.tell = true;
            }
            rings.extend(desk.due());
        }
        self.offers(bars, &*vaults, &mut due, &mut rings);
        for bar in bars.iter_mut() {
            rings.extend(bar.vault_veils());
        }
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};
            if self.timer != 0 {
                _ = KillTimer(None, self.timer);
            }
            // (Rounded up: one that rings a moment early only asks again.)
            self.timer = rings.into_iter().min().map_or(0, |next| SetTimer(None, 0, next.as_millis() as u32 + 15, None));
        }
        due
    }

    /// The pill offers the code of the entry whose password was just copied, for a while, as it is at each moment.
    pub(super) fn offers(&mut self, bars: &mut [&mut Bar], vaults: &dyn Holds, due: &mut Due, rings: &mut Vec<Duration>) {
        let at = Instant::now();
        if let Some(new) = bars.iter_mut().find_map(|bar| bar.quick.vault.offer.take()) {
            self.offer = Some((new, at + OFFERED));
        }
        if self.offer.is_none() {
            return;
        }
        // (Opened to be told, and dropped. One whose vault was locked, or that is there no more, isn't offered.)
        let told = vaults.told();
        let moment = now();
        let code = self.offer.filter(|(_, until)| *until > at).and_then(|(of, until)| {
            let key = opened(&told, of, Field::Code)?;
            let (digits, _, each) = digits(&key, moment.as_secs())?;
            rings.push(until - at);
            rings.extend(turns(moment, &key));
            Some((digits, Code { step: moment.as_secs() / each.max(1), each, until }))
        });
        if code.is_none() {
            self.offer = None;
        }
        let now = code.as_ref().map(|code| code.1);
        // (A bar that has just been made again has no digits yet.)
        let other = std::mem::replace(&mut self.code, now) != now;
        if other || now.is_some() && bars.iter().any(|bar| bar.quick.vault.pill.is_none()) {
            for bar in bars {
                bar.quick.vault.pill = code.as_ref().map(|(digits, _)| Secret::new(grouped(digits.text())));
            }
            due.code = Some(now);
        }
    }

    /// The pill's code was pressed: it is copied, and offered no more.
    pub fn takes(&mut self, vaults: &dyn Holds) {
        let Some((of, until)) = &mut self.offer else { return };
        if let Some((code, ..)) = opened(&vaults.told(), *of, Field::Code).and_then(|key| digits(&key, now().as_secs())) {
            copies(code, true);
        }
        *until = Instant::now();
    }
}

/// What that entry keeps, wherever in its vault it is by now.
pub(super) fn opened(told: &[Vault], of: At, field: Field) -> Option<Secret> {
    let held = told.iter().find(|one| one.id == of.vault)?.held.as_deref()?;
    let (all, is) = (held.entries(), |entry: &Item| find::tag(of.vault, entry, &SEED) == of.tag);
    let entry = if all.get(of.entry).is_some_and(is) { of.entry } else { all.iter().position(is)? };
    held.open(entry, field)
}

/// A code as it is read: in two halves.
pub(super) fn grouped(code: &str) -> String {
    match code.len() {
        6 | 8 if code.is_ascii() => format!("{} {}", &code[..code.len() / 2], &code[code.len() / 2..]),
        _ => code.into(),
    }
}
