//! The page of the AI accounts: the ones the user has, the ones there are to connect, and where they are seen. Whoever uses
//! them (the widget, the quick settings, Lumbi) only chooses among these, so nothing here sleeps, whatever is on.
use super::*;
use crate::feeds::ai::Signing;
use lumbak_platform::claude::{Ended, Program};

/// Where Claude Code is got from, and Antigravity's command line.
const SETUP: &str = "https://code.claude.com/docs/en/setup";
const AGY: &str = "https://antigravity.google/docs/cli/install";

/// Where the program that signs in to that one is got from, if there is a page to lead to.
pub(super) fn setup(ai: Ai) -> Option<&'static str> { ai.signs_in().then_some(if ai.is_claude() { SETUP } else { AGY }) }

/// The provider's state, for its row and for its box: whose the sign-in is or how its key ends, or why it can't be asked.
fn state(ai: Ai) -> String {
    let Some(known) = crate::feeds::ai::known(ai) else {
        return crate::say("Looking for its sign-in…", "Buscando su sesión…").to_string();
    };
    if let Some(fail) = known.fail {
        return super::super::reason(ai, fail);
    }
    let (name, plan) = (&known.account.name, &known.account.plan);
    match (ai.by_key(), name.is_empty()) {
        (true, true) => crate::say("With its key", "Con su clave").to_string(),
        (true, false) => format!("{} {name}", crate::say("Key ending in", "Clave que acaba en")),
        (false, true) if plan.is_empty() => crate::say("Signed in", "Con sesión").to_string(),
        (false, true) => plan.clone(),
        (false, false) if plan.is_empty() => name.clone(),
        (false, false) => format!("{name} · {plan}"),
    }
}

/// What the user has to know before adding that one.
fn hint(ai: Ai) -> Option<&'static str> {
    let say = crate::say::<&'static str>;
    match ai.source().id {
        "copilot" => Some(say("The sign-in is that of its plugin for JetBrains or Vim: VS Code hides its own.", "La sesión es la de su plugin de JetBrains o Vim: VS Code esconde la suya.")),
        "anthropic_admin" | "openai_admin" | "fal" => Some(say("It takes an Admin key: the others can't see what is spent.", "Hace falta una clave de administrador: las otras no ven el gasto.")),
        "zenmux" => Some(say("It takes a management key, not one for the models.", "Hace falta una clave de gestión, no una para los modelos.")),
        _ => None,
    }
}

/// The next account the user may have with that one's provider, if any. (Of one that is signed in to from here, such; or, with all of
/// those, its program's own.)
fn next(ai: Ai, chosen: &Settings) -> Option<Ai> {
    let taken = &chosen.ai_providers;
    ai.free(if ai.signs_in() { 2 } else { 1 }, taken).or_else(|| ai.free(1, taken))
}

/// The box to open for who comes to connect that one for Lumbi. None: it is among the user's, and its row says what it lacks. (Of
/// Antigravity's, Lumbi only goes by one that is signed in to from here.)
pub(in crate::bar::sheet) fn to_connect(ai: Ai, chosen: &Settings) -> Option<Ai> {
    if ai != Ai::ANTIGRAVITY && chosen.ai_providers.contains(&ai) { None } else { next(ai, chosen) }
}

/// Which accounts there are to connect go by what narrows the list: one of each provider. (Here, and nowhere else, is where that is
/// decided.)
fn offered(chosen: &Settings, filter: &str) -> Vec<Ai> {
    let filter = filter.trim().to_lowercase();
    // (Google shut Gemini's to everybody's accounts: Antigravity took its place. Who has it keeps it.)
    Ai::all().filter(|ai| ai.source().id != "gemini" && ai.source().name.to_lowercase().contains(&filter)).filter_map(|ai| next(ai, chosen)).collect()
}

/// The user has one with that provider already.
fn another(ai: Ai, chosen: &Settings) -> bool { chosen.ai_providers.iter().any(|a| a.place() == ai.place()) }

/// The program's own account can be added: it isn't the user's yet, and something on this PC gives its numbers.
pub(super) fn here(ai: Ai, chosen: &Settings) -> bool {
    let (own, known) = (ai.first(), crate::feeds::ai::known(ai.first()));
    !chosen.ai_providers.contains(&own) && match crate::feeds::ai::program(own) {
        // (It is read as its program or its app left it: one that is over gives none, and another is signed in to in its place.)
        _ if !own.is_claude() => known.is_some_and(|k| !matches!(k.fail, Some(Fail::SignedOut | Fail::Expired))),
        Some(Program::Ready(_)) => true,
        Some(Program::Missing) => known.is_some_and(|k| k.fail.is_none()), // (its desktop app)
        Some(Program::Old(_)) | None => false,
    }
}

/// The user is signing in to that one. (Also for the moment from when somebody is in until it is added.)
pub(super) fn waits(ai: Ai) -> bool { matches!(crate::feeds::ai::signing(), Some((of, how)) if of == ai && (how.goes() || how == Signing::In)) }

/// And the code its page gives is waited for.
pub(super) fn codes(ai: Ai) -> bool { crate::feeds::ai::signing() == Some((ai, Signing::Code)) }

/// They could.
fn signs(ai: Ai) -> bool { ai.ours() && matches!(crate::feeds::ai::program(ai), Some(Program::Ready(_))) && !waits(ai) }

/// Why the last sign-in to that one didn't go well. Nothing, if it was the user who left it.
fn ended(ai: Ai) -> Option<String> {
    let say = crate::say::<&'static str>;
    let how = match crate::feeds::ai::signing() {
        Some((of, Signing::Not(how))) if of == ai => how,
        _ => return None,
    };
    Some(match how {
        Ended::Cancelled => return None,
        Ended::Closed => say("Nobody signed in. Try again.", "Nadie ha iniciado sesión. Prueba otra vez."),
        Ended::Failed => {
            let app = if ai.is_claude() { "Claude Code" } else { ai.source().name };
            return Some(crate::say(format!("{app} couldn't start the sign-in. Try again."), format!("{app} no ha podido empezar. Prueba otra vez.")));
        }
        Ended::Code => say("That code isn't that page's. Try again.", "Ese código no es el de esa página. Prueba otra vez."),
        Ended::Late => say("Five minutes went by with nobody signed in. Try again.", "Cinco minutos sin iniciar sesión. Prueba otra vez."),
    }.to_string())
}

impl Doing {
    /// The page of the accounts is the one shown: who is signed in may be others than the last time. (That is looked at on this PC:
    /// nobody is asked.) A sign-in that goes on, or that didn't go well with nobody looking, has its box open.
    pub fn accounts(&mut self, chosen: &Settings) {
        self.unfold(Some(Of::Connect));
        if let Some((ai, _)) = crate::feeds::ai::signing().filter(|(ai, _)| self.adding.is_none() && (waits(*ai) || ended(*ai).is_some())) {
            self.offer(None);
            self.adding = Some(ai);
            self.name.paste(&crate::feeds::ai::signs_as());
        }
        crate::feeds::ai::look(chosen.ai_providers.clone(), || crate::post(crate::WM_AI));
    }

    /// The settings are these: the box of an account that is the user's by now shuts, and there is no name to change of one that isn't.
    pub fn settle(&mut self, chosen: &Settings) {
        if self.adding.is_some_and(|ai| next(ai, chosen) != Some(ai)) {
            self.offer(None);
            self.filter.clear();
        }
        self.naming = self.naming.filter(|ai| chosen.ai_providers.contains(ai));
    }

    /// In the box of that one, what is typed is its name.
    pub(super) fn names(&self, ai: Ai, chosen: &Settings) -> bool {
        if ai.signs_in() { signs(ai) && (self.on_name || !here(ai, chosen)) } else { self.on_name }
    }

    /// What is typed goes to the name from now on, or to what is before it.
    pub fn go_to(&mut self, name: bool) { self.on_name = name; }

    /// The same, by the keys: to the box's next line, or `back`. False if there is none that way.
    pub fn next_line(&mut self, back: bool, chosen: &Settings) -> bool {
        let two = self.adding.is_some_and(|ai| if ai.signs_in() { signs(ai) && here(ai, chosen) } else { ai.by_key() && another(ai, chosen) });
        let goes = two && self.on_name == back;
        self.on_name ^= goes;
        goes
    }

    /// The user signs in to the one whose box is open.
    pub fn sign_in(&mut self) {
        if let Some(ai) = self.adding.filter(|ai| signs(*ai)) {
            self.key.clear();
            crate::feeds::ai::sign_in(ai, self.name.text(), || crate::post(crate::WM_AI));
        }
    }

    /// The same, of who comes for Lumbi, where it goes only by an account of lumbak's: it begins at once, by Lumbi's name. False: it doesn't.
    pub fn sign_in_for_lumbi(&mut self) -> bool {
        let begins = self.adding.is_some_and(|ai| ai.first() == Ai::ANTIGRAVITY && crate::feeds::ai::sign_in(ai, "Lumbi", || crate::post(crate::WM_AI)));
        if begins {
            self.name.paste("Lumbi");
            crate::feeds::ai::for_lumbi();
        }
        begins
    }

    /// The code that was pasted goes to the sign-in that waits for it, and stays nowhere.
    pub fn give(&mut self) {
        if self.adding.is_some_and(codes) && let Some(code) = told_of::pasted(self.key.text()) {
            crate::feeds::ai::give(code);
            self.key.clear();
        }
    }

    /// The name of that one is to be changed: what is typed goes there.
    pub fn rename(&mut self, ai: Ai, chosen: &Settings) {
        self.offer(None);
        let was = chosen.ai_name(ai).unwrap_or_default();
        // (Its room is in bytes: one written in the file may take more, and isn't cut here.)
        self.name = Field::long(told_of::CALLED.max(was.len()));
        self.name.paste(was);
        self.naming = Some(ai);
    }

    /// The settings with that name; or with none, if it was left empty.
    pub fn call(&mut self, chosen: &Settings) -> Option<Settings> {
        let mut to = chosen.clone();
        to.ai_call(self.naming?, self.name.text());
        self.offer(None);
        Some(to)
    }
}

impl<'a> Plan<'a> {
    /// The page: the ones the user has, the ones there are to connect, and where they are seen.
    pub(in crate::bar::sheet) fn accounts(&mut self, x: f32, mut y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        for of in [Of::Connected, Of::Connect, Of::Seen] {
            y = self.card(of, x, y, w, chosen)? + self.px(14.0);
        }
        Ok(y - self.px(14.0))
    }

    /// The user's, one under another in the order they are shown.
    pub(super) fn connected_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let nothing = Doing::new();
        let doing = self.doing.unwrap_or(&nothing);
        for (n, ai) in chosen.ai_providers.iter().enumerate() {
            self.under(parts, ai.id(), |plan| plan.provider(*ai, n, w, chosen, doing))?;
        }
        Ok(())
    }

    /// The ones there are to connect, by kind. A part is a row of tiles: a box opens under its own, and the rows after it make room.
    pub(super) fn connect_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, nothing) = (crate::say::<&'static str>, Doing::new());
        let doing = self.doing.unwrap_or(&nothing);
        let all = offered(chosen, doing.filter.text());
        if all.is_empty() {
            self.under(parts, "no such", |plan| {
                plan.rule(w);
                plan.word(Pen::Dim, say("There is no other provider with that name.", "No hay otro proveedor con ese nombre."), plan.px(18.0), plan.row / 2.0, w - plan.px(36.0))?;
                Ok(plan.row)
            })?;
            return Ok(());
        }
        for (is_plan, name) in [(true, say("Plans and apps", "Planes y apps")), (false, "APIs")] {
            let of: Vec<Ai> = all.iter().copied().filter(|ai| ai.source().plan == is_plan).collect();
            if of.is_empty() {
                continue;
            }
            // (The first is right under the head.)
            let air = if parts.is_empty() { 22.0 } else { 16.0 };
            self.under(parts, name, |plan| {
                if air > 16.0 { plan.rule(w); }
                plan.word(Pen::Small, name, plan.px(18.0), plan.px(air), f32::MAX)?;
                Ok(plan.px(air + 14.0))
            })?;
            for (n, row) in of.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|ai| {
                    let lit = doing.adding == Some(*ai);
                    Tile { emblem: Emblem::Brand(*ai), name: ai.source().name.into(), lit, quiet: false, act: Act::Ai(Ask::Offer((!lit).then_some(*ai))), bar: None }
                });
                self.under(parts, format!("{name} {n}"), |plan| plan.tiles(tiles, w, true))?;
                if let Some(ai) = doing.adding.filter(|ai| row.contains(ai)) {
                    self.under(parts, BOX, |plan| if ai.signs_in() { plan.offer_signed(ai, w, chosen, doing) } else { plan.offer(ai, w, chosen, doing) })?;
                }
            }
        }
        // (Air under the last tiles, as at their sides.)
        self.under(parts, "end", |plan| Ok(plan.px(10.0)))
    }

    /// Where they are seen, besides who only chooses among them: the bar's widget, as its own switch.
    pub(super) fn seen_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let mut to = chosen.clone();
        to.turn(Widget::Ai);
        // (On with nobody signed in it isn't there: this says so before one wonders.)
        let about = match lacks(Widget::Ai, chosen, out) {
            Some(_) => crate::say("The AI usage widget. It comes out once an AI is connected.", "El widget de uso de IA. Sale en cuanto haya una IA conectada."),
            None => crate::say("The AI usage widget. Its look is chosen in Widgets.", "El widget de uso de IA. Su aspecto se elige en Widgets."),
        };
        let row = (crate::say("On the bar", "En la barra"), about, Control::Switch(chosen.has(Widget::Ai), Some(to)), true);
        self.under(parts, "bar", |plan| plan.lines(0.0, 0.0, w, &[row], true))
    }
}

impl Plan<'_> {
    /// One of the user's providers: whose it is, and at its end its buttons: one place up, its name, and away with it. (The way up is
    /// the outermost, and the first has none: so no row has a hole, and with another order the other two stay where they are.)
    fn provider(&mut self, ai: Ai, n: usize, w: f32, chosen: &Settings, doing: &Doing) -> Result<f32> {
        let (say, high, pad) = (crate::say::<&'static str>, self.row, self.px(18.0));
        let (mid, side) = (high / 2.0, self.px(BRAND.0));
        self.rule(w);
        self.logos.push((Emblem::Brand(ai), (pad, mid - side / 2.0), side, 1.0));
        let (leaves, x) = (doing.leaving == Some(ai), pad + side + self.px(14.0));
        if doing.naming == Some(ai) {
            // (Where the cross was is the one that does nothing.)
            let left = self.press_sign("\u{E711}", say("Cancel", "Cancelar"), Some(Act::Ai(Ask::Stay)), w - self.px(12.0), mid)?;
            let left = self.press_sign("\u{E73E}", say("Save", "Guardar"), Some(Act::Ai(Ask::Call)), left, mid)?;
            let h = self.px(PASTED);
            self.entry(Shape { x, y: mid - h / 2.0, w: left - self.px(14.0) - x, h, r: self.px(10.0) }, doing.name.text(), hint_name(), true)?;
            return Ok(high);
        }
        let left = if leaves {
            // (Where the cross was is the one that does nothing: a click too many deletes no key.)
            let left = self.button(say("Cancel", "Cancelar"), Some(Act::Ai(Ask::Stay)), w - pad, mid)?;
            self.button(say("Remove", "Quitar"), Some(Act::Ai(Ask::Remove(ai))), left - self.px(8.0), mid)?
        } else {
            let mut to = chosen.clone();
            to.ai_up(ai);
            let left = self.press_sign("\u{E711}", say("Remove", "Quitar"), Some(Act::Ai(Ask::Remove(ai))), w - self.px(12.0), mid)?;
            let left = if ai.several() { self.press_sign("\u{E70F}", say("Rename", "Cambiar nombre"), Some(Act::Ai(Ask::Rename(ai))), left, mid)? } else { left };
            // (Its room is kept in the first too: with another order its words are the same, and only the arrow comes or goes.)
            self.press_sign("\u{E74A}", say("Move up", "Subir"), (n > 0).then_some(Act::Become(to)), left, mid)?
        };
        let name = &chosen.ai_told(ai);
        let room = left - self.px(14.0) - x;
        let about = match leaves {
            true if ai.signs_in() => say("Its session on this PC is closed.", "Se cierra su sesión en este PC.").to_string(),
            true if chosen.lumbi_ai == ai.id() => say("Its key is deleted from this PC, and Lumbi uses it.", "Su clave se borra de este PC, y Lumbi la usa.").to_string(),
            true => say("Its key is deleted from this PC too.", "Su clave también se borra de este PC.").to_string(),
            // (Another may be signed in to from here: it is seen which one was there already.)
            false if ai.signs_in() && !ai.ours() && crate::feeds::ai::known(ai).is_some_and(|k| k.fail.is_none()) => format!("{} · {}", state(ai), say("the one on this PC", "la de este PC")),
            false => state(ai),
        };
        self.name(name, "", 0.0, high);
        self.word(Pen::Face, name, x, mid - self.px(9.0), room)?;
        self.word(Pen::Dim, &about, x, mid + self.px(10.0), room)?;
        Ok(high)
    }

    /// A button with a glyph, and what it is for over it.
    fn press_sign(&mut self, sign: &str, what: &str, act: Option<Act>, right: f32, y: f32) -> Result<f32> {
        let (there, side) = (act.is_some(), self.px(30.0));
        let left = self.tool(sign, act, right, y)?;
        if there { self.tips.push((Shape { x: left, y: y - side / 2.0, w: side, h: side, r: self.px(10.0) }, what.into())); }
        Ok(left)
    }

    /// The box that adds that one: the app that has to be signed in, and whether it is; or where its key is pasted.
    fn offer(&mut self, ai: Ai, w: f32, chosen: &Settings, doing: &Doing) -> Result<f32> {
        let (say, pad, name, another) = (crate::say::<&'static str>, self.px(18.0), ai.source().name, another(ai, chosen));
        let (x, inner) = (2.0 * pad, w - 4.0 * pad);
        let (mut y, key) = (self.px(22.0), doing.key.text());
        let (title, mut lines) = match ai.source().sign {
            Sign::App { app, .. } => (crate::say(format!("It goes by the sign-in of {app} on this PC"), format!("Usa la sesión de {app} en este PC")), vec![state(ai)]),
            Sign::Key { .. } => {
                let safe = say("Windows keeps it in its Credential Manager. Only its end is shown again.", "La guarda Windows en su Administrador de credenciales. Solo se vuelve a ver su final.");
                let had = crate::feeds::ai::known(ai).filter(|k| key.is_empty() && k.fail.is_none());
                let line = match had {
                    _ if doing.lost => say("Windows didn't keep it: try again.", "Windows no la ha guardado: vuelve a intentarlo.").to_string(),
                    _ if !key.is_empty() && told_of::pasted(key).is_none() => say("That doesn't look like a key.", "Eso no parece una clave.").to_string(),
                    Some(_) => format!("{}. {}", state(ai), say("Add it with that one, or paste another.", "Añádelo con esa, o pega otra.")),
                    None => safe.to_string(),
                };
                let title = if another { crate::say(format!("Another {name} account: paste its key"), format!("Otra cuenta de {name}: pega su clave")) }
                    else { crate::say(format!("Paste your {name} key"), format!("Pega tu clave de {name}")) };
                (title, vec![line])
            }
        };
        lines.extend(hint(ai).map(str::to_string));
        self.word(Pen::Face, &title, x, y, inner)?;
        for line in &lines {
            y += self.px(20.0);
            self.word(Pen::Dim, line, x, y, inner)?;
        }
        y += self.px(18.0);
        if ai.by_key() {
            y = self.paste(x, y, inner, key, another.then_some(!doing.on_name))?;
            if another { y = self.name_line(x, y, inner, doing, doing.on_name)?; }
        }
        let mid = y + self.px(15.0);
        let left = self.button(say("Add", "Añadir"), doing.ready(ai, chosen).then_some(Act::Ai(Ask::Add)), x + inner, mid)?;
        self.button(say("Cancel", "Cancelar"), Some(Act::Ai(Ask::Offer(None))), left - self.px(8.0), mid)?;
        if let Sign::Key { page, .. } = ai.source().sign {
            let what = say("Get a key", "Crear una clave");
            let wide = self.wide(Pen::Face, what)? + 2.0 * self.px(14.0);
            self.button(what, Some(Act::Ai(Ask::Page(page))), x + wide, mid)?;
        }
        self.boxed(w, mid + self.px(15.0 + 16.0))
    }

    /// What a box is over, `end` high. Where what is under it starts.
    fn boxed(&mut self, w: f32, end: f32) -> Result<f32> {
        let pad = self.px(18.0);
        // (Under what is in it.)
        self.fills.insert(0, (Shape { x: pad, y: 0.0, w: w - 2.0 * pad, h: end, r: self.px(14.0) }, RAISED));
        Ok(end + self.px(GAP))
    }

    /// Where the user says what they call an account. Where it ends.
    fn name_line(&mut self, x: f32, y: f32, inner: f32, doing: &Doing, takes: bool) -> Result<f32> {
        let at = Shape { x, y, w: inner, h: self.px(PASTED), r: self.px(10.0) };
        self.entry(at, doing.name.text(), hint_name(), takes)?;
        if !doing.adding.is_some_and(waits) { self.spots.push((at, Act::Ai(Ask::Line(true)))); }
        Ok(y + at.h + self.px(12.0))
    }

    /// One of the ways to have an account of one that is signed in to from here: what it is, how it is, and at its end its button. Where it ends.
    fn way(&mut self, (title, line): (&str, &str), button: Option<(&str, Option<Ask>)>, (x, y, inner): (f32, f32, f32)) -> Result<f32> {
        let left = match button {
            Some((what, ask)) => self.button(what, ask.map(Act::Ai), x + inner, y + self.px(32.0))? - self.px(14.0),
            None => x + inner,
        };
        self.word(Pen::Face, title, x, y + self.px(22.0), left - x)?;
        self.word(Pen::Dim, line, x, y + self.px(42.0), left - x)?;
        Ok(y + self.px(60.0))
    }

    /// Claude's box, and Antigravity's: the account its program has on this PC, or another, signed in to in the browser by that program.
    fn offer_signed(&mut self, ai: Ai, w: f32, chosen: &Settings, doing: &Doing) -> Result<f32> {
        let (say, pad, program, claude, name) = (crate::say::<&'static str>, self.px(18.0), crate::feeds::ai::program(ai), ai.is_claude(), ai.source().name);
        let lumbi = crate::feeds::ai::is_for_lumbi(ai);
        let (x, inner, here, waits, mut y) = (2.0 * pad, w - 4.0 * pad, here(ai, chosen) && !lumbi, waits(ai), 0.0);
        let (own, own_name) = (state(ai.first()), if claude { "Claude Code" } else { name });
        if here {
            let (title, line) = match &program {
                Some(Program::Missing) if claude => (say("Claude's app", "La app de Claude"), say("What it last wrote down on this PC, with no reset times.", "Lo último que apuntó en este PC, sin la hora de reinicio.").to_string()),
                _ if crate::feeds::ai::known(ai.first()).is_some_and(|k| k.fail.is_none()) => (own_name, crate::say(format!("The one on this PC: {own}"), format!("La de este PC: {own}"))),
                _ => (own_name, own),
            };
            y = self.way((title, &line), Some((say("Add", "Añadir"), doing.ready(ai, chosen).then_some(Ask::Add))), (x, y, inner))?;
        }
        // (With all that there may be, only the first is left.)
        if ai.number() > 1 {
            if here { self.fill(Shape { x, y: y + self.px(4.0), w: inner, h: 1.0, r: 0.0 }, Color { A: 20, ..WHITE }); y += self.px(4.0); }
            let title = if lumbi { crate::say(format!("{name} for Lumbi"), format!("{name} para Lumbi")) } else if here { say("Another account", "Otra cuenta").to_string() } else if another(ai, chosen) { crate::say(format!("Another {name} account"), format!("Otra cuenta de {name}")) } else { name.to_string() };
            let sign_in = if claude { say("Sign in", "Iniciar sesión") } else { say("Sign in with Google", "Iniciar sesión con Google") };
            let (line, button) = match &program {
                _ if waits && !claude => {
                    let line = match crate::feeds::ai::signing() {
                        Some((_, Signing::Open)) => say("Opening Google's page…", "Abriendo la página de Google…"),
                        Some((_, Signing::Code)) => say("Sign in in your browser, and paste here the code it gives you.", "Inicia sesión en el navegador y pega aquí el código que te dé."),
                        _ => say("Checking the code…", "Comprobando el código…"),
                    };
                    let given = codes(ai) && told_of::pasted(doing.key.text()).is_some();
                    (line.to_string(), Some((say("Continue", "Continuar"), given.then_some(Ask::Give))))
                }
                _ if waits => (say("Finish in your browser. This updates by itself.", "Termina en el navegador. Aquí se actualiza solo.").to_string(), Some((sign_in, None))),
                None => (say("Looking…", "Buscando…").to_string(), None),
                Some(Program::Missing) if claude => (say("Claude Code is needed for it.", "Hace falta Claude Code.").to_string(), Some((say("Get Claude Code", "Instalar Claude Code"), Some(Ask::Page(SETUP))))),
                Some(Program::Missing) => (say("It needs Antigravity's official command line.", "Hace falta la línea de comandos oficial de Antigravity.").to_string(), Some((say("Get it", "Instalarla"), Some(Ask::Page(AGY))))),
                Some(Program::Old(v)) if v.is_empty() => (say("Update Claude Code to use it.", "Actualiza Claude Code para usarla.").to_string(), None),
                Some(Program::Old(v)) => (crate::say(format!("Update Claude Code to use it (you have {v})"), format!("Actualiza Claude Code para usarla (tienes la {v})")), None),
                Some(Program::Ready(_)) => (ended(ai).unwrap_or_else(|| say("You sign in to it in your browser.", "Inicias sesión en el navegador.").to_string()), Some((sign_in, Some(Ask::SignIn)))),
            };
            y = self.way((&title, &line), button, (x, y, inner))?;
            if waits && !claude {
                // (Where the name was, which is known by now. It is seen as dots, as a key is.)
                let at = Shape { x, y, w: inner, h: self.px(PASTED), r: self.px(10.0) };
                self.entry(at, &"•".repeat(doing.key.text().chars().count().min(DOTS)), "Ctrl + V", codes(ai))?;
                y += at.h + self.px(12.0);
            } else if waits || signs(ai) { y = self.name_line(x, y, inner, doing, doing.names(ai, chosen))?; }
        }
        let mid = y + self.px(15.0);
        let out = if waits { Ask::Cancel } else { Ask::Offer(None) };
        let left = self.button(say("Cancel", "Cancelar"), Some(Act::Ai(out)), x + inner, mid)?;
        let safe = if claude { say("Claude Code is asked: lumbak never sees your password or sign-in.", "Se le pregunta a Claude Code: lumbak nunca ve tu contraseña ni tu sesión.") }
            else { say("Google asks for your password on its own page: lumbak never sees it.", "La contraseña te la pide Google en su página: lumbak nunca la ve.") };
        self.word(Pen::Dim, safe, x, mid, left - self.px(14.0) - x)?;
        self.boxed(w, mid + self.px(15.0 + 16.0))
    }
}

/// What a line for a name says while it is empty.
fn hint_name() -> &'static str { crate::say("Name (optional), such as Work", "Nombre (opcional), por ejemplo Trabajo") }

#[cfg(test)]
mod tests {
    use super::super::tests::{card_of, with};
    use super::*;
    use crate::feeds::ai::suppose;
    use crate::bar::sheet::{Body, Sheet, seek};

    fn doing(change: impl FnOnce(&mut Doing)) -> Doing {
        let mut doing = Doing::new();
        doing.unfold(Some(Of::Connect));
        change(&mut doing);
        doing
    }

    /// Those, with the widget off: nothing here goes by it.
    fn off(ids: &[&str]) -> Settings { Settings { widgets: Vec::new(), ..with(ids) } }

    /// All of the page with that being done in it: its parts' names, what can be clicked, and all its words. They all fit.
    fn page(chosen: &Settings, doing: &Doing) -> Result<(Vec<String>, Vec<Act>, Vec<String>)> {
        let mut all = (Vec::new(), Vec::new(), Vec::new());
        for of in [Of::Connected, Of::Connect, Of::Seen] {
            let (parts, acts, words, _) = card_of(of, chosen, doing)?;
            (all.0.extend(parts), all.1.extend(acts), all.2.extend(words));
        }
        Ok(all)
    }

    #[test]
    fn every_provider_is_the_users_or_can_be_added_and_its_box_fits() -> Result<()> {
        let _alone = crate::feeds::ai::alone();
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let chosen = off(&["claude_cli", "openrouter", "codex_local"]);
            let (parts, acts, words) = page(&chosen, &doing(|_| {}))?;
            assert_eq!((&parts[0][..], &parts[1][..], parts.last().map(|p| &p[..])), ("claude_cli", "openrouter", Some("bar")));
            for ai in Ai::all().filter(|ai| ai.source().id != "gemini") {
                // (Another account of one the user has, where there may be: Codex has only the one.)
                let to = next(ai, &chosen);
                assert!(to.is_none() == (ai == Ai::CODEX) && to.is_none_or(|to| acts.contains(&Act::Ai(Ask::Offer(Some(to))))), "{}", ai.source().id);
                assert!(words.iter().any(|w| w == ai.source().name));
                // (Claude's box is told of below, and Antigravity's.)
                if let Some(ai) = to.filter(|ai| !ai.signs_in()) {
                    let (parts, acts, _) = page(&chosen, &doing(|d| d.offer(Some(ai))))?;
                    let at = parts.iter().position(|p| p == BOX).unwrap();
                    assert!(parts[at - 1].contains(' ') && acts.contains(&Act::Ai(Ask::Offer(None))));
                    // An app is added as it is. A key has to be given first, and there is a page where it is made.
                    assert!(acts.contains(&Act::Ai(Ask::Add)) != ai.by_key());
                    assert!(acts.iter().any(|act| matches!(act, Act::Ai(Ask::Page(page)) if page.starts_with("https://"))) == ai.by_key());
                }
            }
        }
        Ok(())
    }

    #[test]
    fn the_list_is_narrowed_by_what_is_typed() -> Result<()> {
        let chosen = off(&["codex_local", "zai", "zai:3"]);
        let names = |filter: &str| offered(&chosen, filter).into_iter().map(Ai::id).collect::<Vec<_>>();
        assert_eq!([names("moon"), names(" GEMINI "), names("codex"), names("claude")], [vec!["moonshot", "moonshot_cn"], vec![], vec![], vec!["claude_cli:2"]]);
        // The first number there is; and none, once the user has all there may be.
        let all = Settings { ai_providers: (1..=9).filter_map(|n| Ai::of(&format!("zai:{n}"))).collect(), ..chosen.clone() };
        assert_eq!([&chosen, &all].map(|s| next(Ai::of("zai").unwrap(), s).map(Ai::id)), [Some("zai:2".into()), None]);
        let mut doing = doing(|_| {});
        "nobody".encode_utf16().for_each(|unit| _ = doing.line(&chosen).map(|line| line.typed(unit)));
        assert!(page(&chosen, &doing)?.0.contains(&"no such".to_string()));
        // Esc: the list is whole again; and then it is the window's.
        assert_eq!([doing.undo(), doing.undo()], [true, false]);
        Ok(())
    }

    #[test]
    fn a_key_is_shown_as_dots_and_kept_when_it_is_added() -> Result<()> {
        let _alone = crate::feeds::ai::alone();
        let (chosen, ai) = (off(&["claude_cli"]), Ai::of("venice").unwrap());
        let mut doing = doing(|d| d.offer(Some(ai)));
        assert!(doing.add(&chosen).is_none());
        assert!(doing.line(&chosen).unwrap().paste("made-up-key-of-nobody-9z8y\r\n"));
        let (_, acts, words) = page(&chosen, &doing)?;
        assert!(acts.contains(&Act::Ai(Ask::Add)) && words.iter().any(|w| *w == "•".repeat(26)) && !words.iter().any(|w| w.contains("9z8y")));
        let to = doing.add(&chosen).unwrap();
        assert!(to.ai_providers == [Ai::CLAUDE, ai] && to.widgets.is_empty() && doing.adding().is_none() && doing.key.text().is_empty());
        assert_eq!(state(ai).split(' ').next_back(), Some("…9z8y"));
        // Its key goes with it, so it is asked for twice; an app is taken away at once.
        assert!(doing.remove(ai, &to).is_none());
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            for lumbi_ai in ["", "venice"] {
                assert!(page(&Settings { lumbi_ai: lumbi_ai.into(), ..to.clone() }, &doing)?.1.contains(&Act::Ai(Ask::Stay)));
            }
        }
        assert_eq!(doing.remove(ai, &to).unwrap(), chosen);
        assert!(crate::feeds::ai::known(ai).is_none());
        assert_eq!(doing.remove(Ai::CLAUDE, &chosen).unwrap().ai_providers, []);
        Ok(())
    }

    fn asks(acts: &[Act], ask: Ask) -> bool { acts.contains(&Act::Ai(ask)) }

    /// Both ways, or the one there is, by what this PC has; and nothing to press until that is known.
    #[test]
    fn claudes_box_has_the_ways_there_are() -> Result<()> {
        let _alone = crate::feeds::ai::alone();
        let two = Ai::of("claude_cli:2").unwrap();
        let (ready, old) = (Program::Ready("2.1.355".into()), Program::Old("2.1.90".into()));
        // What there is, who is signed in, the user's; and: Claude Code's own, to sign in, its page.
        let cases: [(Option<&Program>, &[Ai], &[&str], [bool; 3]); 8] = [
            (Some(&ready), &[Ai::CLAUDE], &[], [true, true, false]),
            (Some(&ready), &[], &[], [true, true, false]),
            (Some(&ready), &[Ai::CLAUDE], &["claude_cli"], [false, true, false]),
            (Some(&Program::Missing), &[], &[], [false, false, true]),
            (Some(&Program::Missing), &[Ai::CLAUDE], &[], [true, false, true]),
            (Some(&old), &[], &[], [false; 3]),
            (Some(&Program::Old(String::new())), &[], &["claude_cli"], [false; 3]),
            (None, &[], &[], [false; 3]),
        ];
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            for (n, (program, who, ids, is)) in cases.iter().enumerate() {
                suppose(program.cloned(), None, who);
                let (parts, acts, _) = page(&off(ids), &doing(|d| d.offer(Some(two))))?;
                assert_eq!([Ask::Add, Ask::SignIn, Ask::Page(SETUP)].map(|ask| asks(&acts, ask)), *is, "{n}");
                assert!(parts.contains(&BOX.into()) && asks(&acts, Ask::Offer(None)), "{n}");
            }
        }
        // With eight of them only Claude Code's own is left.
        suppose(Some(ready), None, &[]);
        let all = Settings { ai_providers: (2..=9).filter_map(|n| Ai::of(&format!("claude_cli:{n}"))).collect(), ..off(&[]) };
        assert_eq!(next(Ai::CLAUDE, &all), Some(Ai::CLAUDE));
        let (_, acts, _) = page(&all, &doing(|d| d.offer(Some(Ai::CLAUDE))))?;
        assert!(asks(&acts, Ask::Add) && !asks(&acts, Ask::SignIn));
        Ok(())
    }

    /// Enter is the first way, and the other once a name is being typed for it or it is the only one.
    #[test]
    fn claude_codes_own_is_the_first_way() {
        let _alone = crate::feeds::ai::alone();
        suppose(Some(Program::Ready("2.1.355".into())), None, &[Ai::CLAUDE]);
        let (none, own) = (off(&[]), off(&["claude_cli"]));
        let mut doing = doing(|d| d.offer(next(Ai::CLAUDE, &off(&[]))));
        assert!(doing.enter(&none) == Act::Ai(Ask::Add) && doing.line(&none).is_none());
        assert!(doing.enter(&own) == Act::Ai(Ask::SignIn) && doing.line(&own).is_some());
        assert!(doing.next_line(false, &none) && !doing.next_line(false, &none));
        assert!(doing.enter(&none) == Act::Ai(Ask::SignIn) && doing.line(&none).is_some());
        // Nothing of the second is of the first.
        doing.line(&none).unwrap().paste("Work");
        let to = doing.add(&none).unwrap();
        assert!(to.ai_providers == [Ai::CLAUDE] && to.ai_names.is_empty() && doing.adding().is_none());
    }

    /// Antigravity's own account is added as it is while it goes; else one signs in with Google at once. Its page's code is pasted
    /// there, seen as dots, given once and kept nowhere.
    #[test]
    fn antigravitys_box_signs_in_with_google() -> Result<()> {
        let _alone = crate::feeds::ai::alone();
        let (two, ready) = (Ai::of("antigravity:2").unwrap(), Some(Program::Ready(String::new())));
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let ways = |program: Option<Program>, who: &[Ai], ids: &[&str]| -> Result<[bool; 3]> {
                suppose(program, None, who);
                let (_, acts, _) = page(&off(ids), &doing(|d| d.offer(next(Ai::ANTIGRAVITY, &off(ids)))))?;
                Ok([Ask::Add, Ask::SignIn, Ask::Page(AGY)].map(|ask| asks(&acts, ask)))
            };
            assert_eq!(ways(ready.clone(), &[Ai::ANTIGRAVITY], &[])?, [true, true, false]);
            assert_eq!(ways(ready.clone(), &[], &[])?, [false, true, false]);
            assert_eq!(ways(ready.clone(), &[], &["antigravity", "antigravity:2"])?, [false, true, false]);
            assert_eq!(ways(Some(Program::Missing), &[], &[])?, [false, false, true]);
            assert_eq!(ways(Some(Program::Missing), &[Ai::ANTIGRAVITY], &[])?, [true, false, true]);
            assert_eq!(ways(None, &[], &[])?, [false; 3]);

            let none = off(&[]);
            suppose(ready.clone(), Some((two, Signing::Open)), &[]);
            let mut goes = Doing::new();
            goes.accounts(&none);
            assert!(goes.adding() == Some((two.id(), false)) && goes.line(&none).is_none());
            suppose(ready.clone(), Some((two, Signing::Code)), &[]);
            assert!(!asks(&page(&none, &goes)?.1, Ask::Give));
            goes.line(&none).unwrap().paste("4/made-up-code\r\n");
            let (_, acts, words) = page(&none, &goes)?;
            assert!(asks(&acts, Ask::Give) && asks(&acts, Ask::Cancel) && words.contains(&"•".repeat(14)) && !words.iter().any(|w| w.contains("made-up")));
            assert!(goes.enter(&none) == Act::Ai(Ask::Give));
            goes.give();
            assert!(goes.key.text().is_empty() && crate::feeds::ai::signing() == Some((two, Signing::Checks)));
            let (_, acts, _) = page(&none, &goes)?;
            assert!(!asks(&acts, Ask::Give) && asks(&acts, Ask::Cancel) && goes.line(&none).is_none());
            for how in [Ended::Closed, Ended::Failed, Ended::Code, Ended::Late] {
                suppose(ready.clone(), Some((two, Signing::Not(how))), &[]);
                let (_, acts, words) = page(&none, &goes)?;
                assert!(asks(&acts, Ask::SignIn) && words.contains(&ended(two).unwrap()), "{how:?}");
            }
        }
        // For Lumbi it begins at once, says so, and is what thinks for it once somebody is in: its first, and off the pill if the PC's own is there.
        suppose(ready, None, &[]);
        let mut mine = Settings { lumbi_ai: "codex_local".into(), ..off(&["antigravity"]) };
        let mut goes = doing(|d| d.offer(Some(two)));
        assert!(goes.sign_in_for_lumbi() && !goes.sign_in_for_lumbi() && page(&mine, &goes)?.2.iter().any(|w| w.contains("Antigravity") && w.contains("Lumbi")));
        while crate::feeds::ai::signing() != Some((two, Signing::Code)) { std::thread::sleep(std::time::Duration::from_millis(5)); }
        crate::feeds::ai::give("made-up");
        while crate::feeds::ai::signing() != Some((two, Signing::In)) { std::thread::sleep(std::time::Duration::from_millis(5)); }
        assert!(crate::feeds::ai::signed_in(&mut mine) && mine.lumbi_ai == "antigravity" && mine.ai_providers == [Ai::ANTIGRAVITY, two] && mine.ai_pill() == [Ai::ANTIGRAVITY] && mine.ai_told(two) == "Antigravity Lumbi");
        // Who comes for Lumbi is led to the one it goes by, whether or not the program's own is among theirs.
        assert_eq!([&[][..], &["antigravity"], &["codex_local"]].map(|ids| [Ai::ANTIGRAVITY, Ai::CODEX].map(|ai| to_connect(ai, &off(ids)))), [[Some(two), Some(Ai::CODEX)], [Some(two), Some(Ai::CODEX)], [Some(two), None]]);
        Ok(())
    }

    /// Each button is where it was with another order, and the first row has no hole: its last three are at the end of them all.
    #[test]
    fn no_row_has_a_hole_between_its_buttons() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = letters(&painter);
        let chosen = off(&["claude_cli", "zai", "codex_local"]);
        let (plan, nothing) = (Plan::new(&texts, 1.0), Doing::new());
        let at = |n: usize| -> Result<Vec<f32>> {
            let mut row = Plan::new(&texts, 1.0);
            row.provider(chosen.ai_providers[n], n, 600.0, &chosen, &nothing)?;
            Ok(row.spots.iter().map(|spot| spot.0.x).collect())
        };
        let side = plan.px(30.0);
        let from = 600.0 - plan.px(12.0) - side;
        assert_eq!([at(0)?, at(1)?, at(2)?], [vec![from, from - side], vec![from, from - side, from - 2.0 * side], vec![from, from - side]]);
        Ok(())
    }

    /// While it goes on only that can be left; each end says why, but the user's own; and the box shuts once it is theirs.
    #[test]
    fn a_sign_in_waits_and_says_how_it_ended() -> Result<()> {
        let _alone = crate::feeds::ai::alone();
        let (two, ready) = (Ai::of("claude_cli:2").unwrap(), Some(Program::Ready("2.1.355".into())));
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            suppose(ready.clone(), Some((two, Signing::Open)), &[Ai::CLAUDE]);
            // (The page was shut meanwhile: it opens by it, with the name that was given.)
            let mut goes = Doing::new();
            goes.accounts(&off(&[]));
            let (_, acts, words) = page(&off(&[]), &goes)?;
            assert!(asks(&acts, Ask::Cancel) && words.contains(&"Work".to_string()) && goes.line(&off(&[])).is_none());
            assert!(![Ask::Add, Ask::SignIn, Ask::Line(true)].iter().any(|ask| asks(&acts, *ask)));
            assert!(goes.add(&off(&[])).is_none() && goes.undo() && goes.adding().is_some());
            for (how, says) in [(Ended::Cancelled, false), (Ended::Closed, true), (Ended::Failed, true), (Ended::Late, true)] {
                suppose(ready.clone(), Some((two, Signing::Not(how))), &[Ai::CLAUDE]);
                let mut doing = Doing::new();
                doing.accounts(&off(&[]));
                assert_eq!((doing.adding().is_some(), ended(two).is_some()), (says, says), "{how:?}");
                doing.adding = Some(two);
                let (_, acts, words) = page(&off(&[]), &doing)?;
                assert!(asks(&acts, Ask::SignIn) && ended(two).is_none_or(|why| words.contains(&why)));
                // The box shut, it isn't said again.
                assert!(doing.undo() && crate::feeds::ai::signing().is_none());
            }
            goes.settle(&off(&["claude_cli"]));
            assert!(goes.adding == Some(two));
            goes.settle(&off(&["claude_cli:2"]));
            assert!(goes.adding.is_none());
        }
        Ok(())
    }

    /// It has a number of its own, a key of its own, and the name the user gave it, which can be another or none.
    #[test]
    fn another_account_of_a_provider_is_added_and_called() -> Result<()> {
        let _alone = crate::feeds::ai::alone();
        let (chosen, two) = (off(&["zai"]), Ai::of("zai:2").unwrap());
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let mut doing = doing(|d| d.offer(next(Ai::of("zai").unwrap(), &chosen)));
            assert_eq!(doing.adding, Some(two));
            doing.line(&chosen).unwrap().paste("made-up-key-of-nobody-9z8y");
            assert!(doing.next_line(false, &chosen));
            doing.line(&chosen).unwrap().paste("Work");
            let (_, acts, words) = page(&chosen, &doing)?;
            assert!(asks(&acts, Ask::Line(false)) && asks(&acts, Ask::Line(true)) && words.contains(&"Work".into()) && !words.iter().any(|w| w.contains("9z8y")));
            let mut to = doing.add(&chosen).unwrap();
            assert!(to.ai_providers == [chosen.ai_providers[0], two] && to.ai_told(two).ends_with(" Work"));
            assert!(crate::feeds::ai::known(two).is_some() && crate::feeds::ai::known(chosen.ai_providers[0]).is_none());
            // A row each; the name is changed in its own.
            let (parts, acts, words) = page(&to, &doing)?;
            assert!(parts[..2] == ["zai", "zai:2"] && asks(&acts, Ask::Rename(two)) && words.contains(&to.ai_told(two)));
            doing.rename(two, &to);
            assert!(doing.name.text() == "Work" && doing.enter(&to) == Act::Ai(Ask::Call));
            assert!(asks(&page(&to, &doing)?.1, Ask::Call) && doing.undo() && doing.naming.is_none());
            doing.rename(two, &to);
            doing.line(&to).unwrap().clear();
            to = doing.call(&to).unwrap();
            assert!(to.ai_names.is_empty() && doing.naming.is_none() && doing.call(&to).is_none());
            crate::feeds::ai::forget(two);
        }
        Ok(())
    }

    /// One signed in to from here is signed out if it is taken away, so it asks first; Claude Code's own goes at once.
    #[test]
    fn a_claude_signed_in_from_here_asks_before_it_goes() -> Result<()> {
        let _alone = crate::feeds::ai::alone();
        let (chosen, two) = (off(&["claude_cli", "claude_cli:2"]), Ai::of("claude_cli:2").unwrap());
        let mut doing = doing(|_| {});
        assert!(doing.remove(two, &chosen).is_none());
        crate::lang::choose(Language::Es);
        let (_, acts, words) = page(&chosen, &doing)?;
        assert!(asks(&acts, Ask::Stay) && words.iter().any(|w| w == "Se cierra su sesión en este PC."));
        assert_eq!(doing.remove(two, &chosen).unwrap().ai_providers, [Ai::CLAUDE]);
        assert_eq!(doing.remove(Ai::CLAUDE, &chosen).unwrap().ai_providers, [two]);
        Ok(())
    }

    /// One place up, but the first; and the bar's widget on and off, which is the same setting as in its own page.
    #[test]
    fn they_go_up_and_the_widget_has_its_switch() -> Result<()> {
        let to = |chosen: &Settings| -> Result<Vec<Settings>> { Ok(page(chosen, &doing(|_| {}))?.1.into_iter().filter_map(|act| if let Act::Become(to) = act { Some(to) } else { None }).collect()) };
        let all = to(&off(&["claude_cli", "codex_local"]))?;
        assert!(all.len() == 2 && all[0].ai_providers == [Ai::CODEX, Ai::CLAUDE] && all[1].has(Widget::Ai));
        assert!(!to(&with(&["claude_cli"]))?[0].has(Widget::Ai));
        Ok(())
    }

    /// One taken away leaves, those under it go up, and nothing else is painted.
    #[test]
    fn the_parts_that_stay_are_moved_and_not_painted() -> Result<()> {
        use lumbak_compose::PAINTS;
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = letters(&painter);
        let doing = doing(|_| {});
        let laid = |chosen: &Settings| {
            let mut plan = Plan { doing: Some(&doing), ..Plan::new(&texts, 1.0) };
            plan.page(Tab::Accounts, chosen, SIZE.0 - SIDE).map(|end| (plan, end))
        };
        let (plan, end) = laid(&off(&["claude_cli", "codex_local", "zed"]))?;
        let mut leaf = Leaf::new(&painter, plan, SIZE.0 - SIDE, end)?;
        let from = leaf.widgets[0].place("zed").unwrap();
        let (plan, end) = laid(&off(&["claude_cli", "zed"]))?;
        leaf.tell(&painter, plan, end, false)?;
        let to = leaf.widgets[0].place("zed").unwrap();
        assert!(to.0 == from.0 - ROW && leaf.widgets[0].place("codex_local").is_none());
        // Told the same again, nothing at all. (Other tests paint too: so only what this page says has left.)
        let (plan, end) = laid(&off(&["claude_cli", "zed"]))?;
        assert!(leaf.tell(&painter, plan, end, false)?.is_empty() && PAINTS.load(Relaxed) > 0);
        Ok(())
    }

    /// With the widget off: from its card to the page, and there one is found by typing and connected; and the search leads there.
    #[test]
    fn one_is_connected_with_the_widget_off() -> Result<()> {
        let _alone = crate::feeds::ai::alone();
        crate::lang::choose(Language::En);
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let chosen = off(&[]);
        accent::tell(&painter, &chosen, true)?;
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let doing = Doing::new();
        let body = Body::new(&painter, &window, (Sheet::WIDGETS, None, &doing), &chosen)?;
        let mut sheet = Sheet { tab: Sheet::WIDGETS, seek: seek::Seek::default(), lit: None, held: None, pointer: None, hot: None, picked: None, faces: None, picker: None, hint: None, list: None, doing, body, gone: Vec::new(), window };
        let h = sheet.window.hwnd();
        let place = |sheet: &Sheet, act: Act| sheet.body.page.leaf.spots.iter().position(|(_, a)| *a == act).map(Place::Page).unwrap();
        sheet.widget(&painter, &chosen, Widget::Ai)?;
        let manage = place(&sheet, Act::Ai(Ask::Accounts));
        sheet.press(&painter, &chosen, manage)?;
        assert!(sheet.tab == Sheet::ACCOUNTS && sheet.doing.unfolded == Some(Of::Connect));
        // What is typed narrows them, with no click.
        for unit in "zed".encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &chosen)?; }
        assert!(sheet.tab == Sheet::ACCOUNTS && sheet.doing.filter.text() == "zed");
        let zed = place(&sheet, Act::Ai(Ask::Offer(Ai::of("zed"))));
        sheet.press(&painter, &chosen, zed)?;
        let Said::Chosen(to, true) = sheet.hear(&Event::Key(h, 0x0D), &painter, &chosen)? else { panic!("it is connected with Enter") };
        assert!(to.ai_providers == [Ai::of("zed").unwrap()] && to.widgets.is_empty());
        sheet.tell(&painter, &to)?;
        // And from anywhere, by what it is called.
        for asked in ["account", "provider", "api key"] {
            sheet.turn(&painter, &to, 3)?;
            for unit in asked.encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &to)?; }
            let first = sheet.doing.found.first().map(|one| one.called());
            sheet.hear(&Event::Key(h, 0x0D), &painter, &to)?;
            assert!(sheet.tab == Sheet::ACCOUNTS, "{asked}: {first:?}");
        }
        // Its pencil, a name and Enter; or Esc, and it is as it was. And in the box of another, Tab goes from the key to the name.
        let (two, to) = (Ai::of("zai:2").unwrap(), off(&["zai", "zai:2"]));
        sheet.tell(&painter, &to)?;
        for keeps in [false, true] {
            let pencil = place(&sheet, Act::Ai(Ask::Rename(two)));
            sheet.press(&painter, &to, pencil)?;
            for unit in "My own".encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &to)?; }
            match sheet.hear(&Event::Key(h, if keeps { 0x0D } else { 0x1B }), &painter, &to)? {
                Said::Chosen(now, true) => assert!(keeps && now.ai_name(two) == Some("My own")),
                Said::Nothing => assert!(!keeps),
                _ => panic!("the window stays"),
            }
            assert!(sheet.doing.naming.is_none() && sheet.tab == Sheet::ACCOUNTS);
        }
        let three = place(&sheet, Act::Ai(Ask::Offer(Ai::of("zai:3"))));
        sheet.press(&painter, &to, three)?;
        sheet.hear(&Event::Key(h, 0x09), &painter, &to)?;
        for unit in "Home".encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &to)?; }
        assert!(sheet.doing.name.text() == "Home" && sheet.doing.key.text().is_empty());
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): with none, with one, with many, narrowed, and with a box open; and the bar's card.
    #[test]
    fn how_it_looks() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
        let _alone = crate::feeds::ai::alone();
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        accent::tell(&painter, &Settings::default(), true)?;
        const MANY: [&str; 7] = ["claude_cli", "codex_local", "openrouter", "cursor", "deepseek", "elevenlabs", "zed"];
        let key = Ai::of("openrouter").unwrap();
        let shot = |name: &str, (tab, doing): (usize, &Doing), chosen: &Settings, scale: f32, downs: &[f32]| -> Result<()> {
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let own = window.scale();
            let size = window.fit(SIZE.0 * scale / own, SIZE.1 * scale / own);
            let mut body = Body::sized(&painter, &window, (size, scale), (tab, None, doing), chosen)?;
            for down in downs {
                body.roll(down * scale)?;
                lumbak_compose::shot_of(&window, 900)?.keep(&format!("accounts-{name}-{}-{down}", scale * 100.0)).map_err(windows::core::Error::from)?;
            }
            Ok(())
        };
        for (language, tongue) in [(Language::En, "en"), (Language::Es, "es")] {
            crate::lang::choose(language);
            // (What is known of the made-up ones.)
            let (many, none) = (off(&MANY), off(&[]));
            for id in ["openrouter", "deepseek", "elevenlabs"] { crate::feeds::ai::keep(Ai::of(id).unwrap(), "made-up-key-of-nobody-9z8y"); }
            crate::feeds::ai::look(many.ai_providers.clone(), || ());
            std::thread::sleep(std::time::Duration::from_millis(200));
            for scale in [1.0, 1.5] {
                let at = |name: &str| format!("{name}-{tongue}");
                shot(&at("none"), (Sheet::ACCOUNTS, &doing(|_| {})), &none, scale, &[0.0, 2000.0])?;
                shot(&at("one"), (Sheet::ACCOUNTS, &doing(|_| {})), &with(&["claude_cli"]), scale, &[0.0])?;
                shot(&at("many"), (Sheet::ACCOUNTS, &doing(|_| {})), &many, scale, &[0.0, 400.0, 2000.0])?;
                shot(&at("leaving"), (Sheet::ACCOUNTS, &doing(|d| d.leaving = Some(key))), &many, scale, &[0.0])?;
                shot(&at("app"), (Sheet::ACCOUNTS, &doing(|d| d.offer(Some(Ai::CODEX)))), &with(&["claude_cli"]), scale, &[60.0])?;
                let (both, two) = (off(&["claude_cli", "openrouter"]), Ai::of("claude_cli:2"));
                let ready = Some(Program::Ready("2.1.355".into()));
                let claude = |d: &mut Doing| d.offer(two);
                let states: [(&str, Option<Program>, Option<Signing>, &[Ai], &Settings); 8] = [
                    ("ways", ready.clone(), None, &[Ai::CLAUDE], &none),
                    ("second", ready.clone(), None, &[Ai::CLAUDE], &both),
                    ("waiting", ready.clone(), Some(Signing::Open), &[Ai::CLAUDE], &none),
                    ("late", ready.clone(), Some(Signing::Not(Ended::Late)), &[Ai::CLAUDE], &none),
                    ("missing", Some(Program::Missing), None, &[], &none),
                    ("missing-app", Some(Program::Missing), None, &[Ai::CLAUDE], &none),
                    ("old", Some(Program::Old("2.1.90".into())), None, &[], &none),
                    ("looking", None, None, &[], &none),
                ];
                for (name, program, how, who, chosen) in states {
                    suppose(program, two.zip(how), who);
                    let mut doing = doing(claude);
                    if how == Some(Signing::Open) { doing.name.paste("Work"); }
                    shot(&at(&format!("claude-{name}")), (Sheet::ACCOUNTS, &doing), chosen, scale, &[0.0])?;
                }
                let two = Ai::of("antigravity:2");
                for (name, program, how, who) in [("ways", Program::Ready(String::new()), None, &[Ai::ANTIGRAVITY][..]), ("web", Program::Ready(String::new()), None, &[]), ("opening", Program::Ready(String::new()), Some(Signing::Open), &[]),
                    ("code", Program::Ready(String::new()), Some(Signing::Code), &[]), ("wrong", Program::Ready(String::new()), Some(Signing::Not(Ended::Code)), &[]), ("missing", Program::Missing, None, &[])] {
                    suppose(Some(program), two.zip(how), who);
                    let mut doing = doing(|d| d.offer(two));
                    if name == "code" { doing.key.paste("4/made-up-code-of-nobody"); }
                    shot(&at(&format!("agy-{name}")), (Sheet::ACCOUNTS, &doing), &none, scale, &[0.0])?;
                }
                let two = Ai::of("claude_cli:2");
                let mut named = off(&["claude_cli", "claude_cli:2", "openrouter", "openrouter:2", "codex_local"]);
                named.ai_call(Ai::of("claude_cli:2").unwrap(), "Work");
                suppose(ready, None, &named.ai_providers);
                let other = Ai::of("openrouter:2").unwrap();
                shot(&at("named"), (Sheet::ACCOUNTS, &doing(|_| {})), &named, scale, &[0.0])?;
                shot(&at("renaming"), (Sheet::ACCOUNTS, &doing(|d| d.rename(two.unwrap(), &named))), &named, scale, &[0.0])?;
                shot(&at("renaming-empty"), (Sheet::ACCOUNTS, &doing(|d| d.rename(other, &named))), &named, scale, &[0.0])?;
                shot(&at("leaving-claude"), (Sheet::ACCOUNTS, &doing(|d| d.leaving = two)), &named, scale, &[0.0])?;
                shot(&at("another-key"), (Sheet::ACCOUNTS, &doing(|d| { d.offer(Ai::of("openrouter:3")); d.key.paste("made-up-key-of-nobody-9z8y"); d.go_to(true); d.name.paste("Work"); })), &named, scale, &[500.0, 900.0])?;
                crate::feeds::ai::look(many.ai_providers.clone(), || ());
                std::thread::sleep(std::time::Duration::from_millis(200));
                shot(&at("key"), (Sheet::ACCOUNTS, &doing(|d| d.offer(Ai::of("zai")))), &with(&["claude_cli"]), scale, &[120.0])?;
                let mut typed = doing(|_| {});
                "mi".encode_utf16().for_each(|unit| _ = typed.line(&none).map(|line| line.typed(unit)));
                shot(&at("typed"), (Sheet::ACCOUNTS, &typed), &none, scale, &[0.0])?;
                let mut card = Doing::new();
                card.unfold(Some(Of::Widget(Widget::Ai)));
                for (name, chosen) in [("card", with(&MANY)), ("card-off", many.clone()), ("card-none", with(&[]))] {
                    shot(&at(name), (Sheet::WIDGETS, &card), &chosen, scale, &[60.0])?;
                }
            }
        }
        Ok(())
    }
}
