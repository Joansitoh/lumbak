//! The Widgets page: what the user adds to the bar, a card for each. Folded, a card is its head: what the widget is, its
//! switch, and an arrow. A click on the head unfolds it: its options come out under it, and the card that was unfolded
//! folds. With the widget off they are asleep, in their places: the switch folds nothing.
//!
//! What folds is moved, never painted: a card's ground is a plate, and it holds the rest and cuts it. So as it grows on
//! its springs it uncovers the rows, and the cards under it go down on the same ones. Only the rows are painted, when
//! they are to come.
//!
//! What is under a head is in parts, one under another, each painted by itself and known by a name: a part that is still
//! there goes to its new place, and only the ones that come or leave are painted or fade. So the AI's providers, which the
//! user adds, takes away and puts in another order, move by themselves.
//!
//! The status pill's panel has a card as these, in the page of the clock and the tray (`tiles`). And Lumbi, which is more than a widget, has a page
//! of its own made of them: its switch, how it is called and who thinks for it, always open. So have the AI accounts (`accounts`),
//! which the widget, the quick settings and Lumbi use: none of them has to be on to set one up.
//!
//! Another widget is another of `settings::Widget`, what it is called (`told`) and its rows (`options`).
use super::*;
use crate::bar::widget::devices::sign;
use lumbak_core::ai::{self as told_of, Ai, Fail, Sign};
use lumbak_core::devices::{self, Kind};
use lumbak_core::field::Field;
use lumbak_core::settings::{AiShows, Load, LoadDisks, ValueLook, Widget};
use std::borrow::Cow;

mod accounts;
mod hears;
mod thinks;
pub(super) use accounts::to_connect;
pub(super) use thinks::Mind;

/// A card's head, and the square its glyph is in.
pub(super) const TITLE: f32 = 72.0;
const SQUARE: f32 = 36.0;
/// The arrow at its right end, a glyph as big as the rest of them.
const ARROW: f32 = 20.0;
/// How far the rows travel as they come out from under it, or go back.
const WAY: f32 = 12.0;
/// A provider's logo in its row, and what stands in a tile; a tile, and how many there are side by side with that between
/// them.
const BRAND: (f32, f32) = (20.0, 18.0);
pub(super) const TILE: f32 = 40.0;
pub(super) const ACROSS: usize = 3;
pub(super) const GAP: f32 = 8.0;
/// The box a key is pasted in, and as many dots as it shows.
const PASTED: f32 = 34.0;
const DOTS: usize = 40;

/// Whose a card is: a widget's, or the status pill's panel's; or how Lumbi is called, or who thinks for it; or of the AI accounts,
/// the ones there are, the ones to connect, and where they are seen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::bar) enum Of {
    Widget(Widget),
    Quick,
    Voice,
    Mind,
    Connected,
    Connect,
    Seen,
}

impl Of {
    /// What is under its head is always there.
    fn open(self) -> bool { matches!(self, Of::Widget(Widget::Lumbi) | Of::Voice | Of::Mind | Of::Connected | Of::Connect | Of::Seen) }

    /// It is of a page where nothing folds.
    pub(super) fn fixed(self) -> bool { self.open() }
}

/// What is being done in the page, which no setting says.
pub(in crate::bar) struct Doing {
    /// Whose card is unfolded.
    pub unfolded: Option<Of>,
    /// What the search of the settings found.
    pub(super) found: Vec<seek::Found>,
    /// What narrows the list of providers.
    filter: Field,
    /// The account whose box is open, to be added; the key given for it; and whether Windows didn't keep it.
    adding: Option<Ai>,
    key: Field,
    lost: bool,
    /// What the user calls that account, or the one of theirs whose name is being changed; and whether what is typed in the box goes there.
    name: Field,
    on_name: bool,
    naming: Option<Ai>,
    /// The one that leaves if the user says so again: its key goes with it.
    leaving: Option<Ai>,
    /// Who may think for Lumbi, whose box is open.
    mind: Option<&'static lumbak_core::lumbi::Maker>,
}

impl Doing {
    pub fn new() -> Doing {
        Doing { unfolded: None, found: Vec::new(), filter: Field::default(), adding: None, key: Field::secret(told_of::KEY), lost: false, name: Field::long(told_of::CALLED), on_name: false, naming: None, leaving: None, mind: None }
    }

    /// That card is unfolded from now on, or none, with nothing begun in it.
    pub fn unfold(&mut self, of: Option<Of>) {
        if self.unfolded != of {
            *self = Doing { unfolded: of, ..Doing::new() };
        }
    }

    /// That page is the one shown from now on.
    pub fn begin(&mut self, tab: usize, chosen: &Settings) {
        match tab {
            Sheet::LUMBI => self.lumbi(chosen),
            Sheet::ACCOUNTS => self.accounts(chosen),
            _ => {}
        }
    }

    fn lumbi(&mut self, chosen: &Settings) {
        self.unfold(Some(Of::Mind));
        // (With Lumbi off too: it is turned on in this very page.)
        crate::thinks::look_around(chosen, || crate::post(crate::lumbi::MODELS));
        if chosen.has(Widget::Lumbi) { crate::lumbi::models(chosen); }
    }

    /// The box of that one opens, or the one that was open shuts.
    pub fn offer(&mut self, ai: Option<Ai>) {
        if self.adding.is_some_and(Ai::signs_in) { crate::feeds::ai::over(); }
        let Doing { unfolded, found, filter, .. } = std::mem::replace(self, Doing::new());
        *self = Doing { unfolded, found, filter, adding: ai, ..Doing::new() };
    }

    /// Esc: the last thing begun is as if it hadn't been. False if there was none.
    pub fn undo(&mut self) -> bool {
        if self.adding.is_some_and(accounts::waits) {
            crate::feeds::ai::cancel();
            return true;
        }
        let begun = self.adding.is_some() || self.naming.is_some() || self.leaving.is_some() || self.mind.is_some();
        self.offer(None);
        begun || self.filter.clear()
    }

    /// Where what is typed goes, if anything takes it: a line of the box, a name that is being changed, or else what narrows the list.
    pub fn line(&mut self, chosen: &Settings) -> Option<&mut Field> {
        if self.unfolded == Some(Of::Mind) && chosen.has(Widget::Lumbi) {
            return match self.mind {
                // (With one that isn't connected there is no list of its models to narrow.)
                None => (!thinks::lacking(chosen)).then_some(&mut self.filter),
                Some(maker) if maker.page().is_some() => {
                    self.lost = false;
                    Some(&mut self.key)
                }
                Some(_) => None,
            };
        }
        match self.adding {
            _ if self.unfolded != Some(Of::Connect) => None,
            None if self.naming.is_some() => Some(&mut self.name),
            None => Some(&mut self.filter),
            Some(ai) if self.names(ai, chosen) => Some(&mut self.name),
            Some(ai) if ai.by_key() || accounts::codes(ai) => {
                self.lost = false;
                Some(&mut self.key)
            }
            Some(_) => None,
        }
    }

    /// The box has all it needs: a key, given now or kept from before. (Of one that is signed in to from here, it is of its program's
    /// own account.)
    fn ready(&self, ai: Ai, chosen: &Settings) -> bool {
        if ai.signs_in() { return accounts::here(ai, chosen) && !accounts::waits(ai) }
        !ai.by_key() || told_of::pasted(self.key.text()).is_some() || self.key.text().is_empty() && crate::feeds::ai::known(ai).is_some_and(|k| k.fail.is_none())
    }

    /// Whose box is open, or whose name is being changed; and whether it is a name that is typed.
    pub(super) fn adding(&self) -> Line {
        let of = self.adding.or(self.naming).map(|ai| (ai.id(), self.on_name || self.naming.is_some()));
        of.or(self.mind.map(|maker| (maker.id.to_string(), false)))
    }

    /// What Enter does with it.
    pub(super) fn enter(&self, chosen: &Settings) -> Act {
        match self.adding {
            _ if self.mind.is_some() => Act::Mind(Mind::Use),
            _ if self.naming.is_some() => Act::Ai(Ask::Call),
            Some(ai) if accounts::codes(ai) => Act::Ai(Ask::Give),
            Some(ai) if self.names(ai, chosen) && ai.signs_in() => Act::Ai(Ask::SignIn),
            _ => Act::Ai(Ask::Add),
        }
    }

    /// The settings without that one. Nothing yet, of one with a key the user gave or signed in from here: the row asks first.
    pub fn remove(&mut self, ai: Ai, chosen: &Settings) -> Option<Settings> {
        if (ai.by_key() || ai.number() > 1) && self.leaving != Some(ai) {
            self.offer(None);
            self.leaving = Some(ai);
            return None;
        }
        self.leaving = None;
        crate::feeds::ai::forget(ai);
        let mut to = chosen.clone();
        to.ai_remove(ai);
        Some(to)
    }

    /// The settings with the one whose box is open added, and its key kept, if it can be. (Of one that is signed in to from here, its
    /// program's own: another is added once somebody is in, by [`crate::ai::Ais::came`].)
    pub fn add(&mut self, chosen: &Settings) -> Option<Settings> {
        let ai = self.adding.filter(|ai| self.ready(*ai, chosen)).map(|ai| if ai.signs_in() { ai.first() } else { ai })?;
        if let Some(key) = told_of::pasted(self.key.text())
            && ai.by_key()
            && !crate::feeds::ai::keep(ai, key)
        {
            self.lost = true;
            return None;
        }
        let mut to = chosen.clone();
        to.ai_add(ai);
        if ai.by_key() { to.ai_call(ai, self.name.text()); }
        self.offer(None);
        self.filter.clear();
        Some(to)
    }
}

/// What a click among the AI accounts asks for, besides other settings.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Ask {
    /// Their page.
    Accounts,
    /// The box to add that one; or none.
    Offer(Option<Ai>),
    Add,
    /// The same, for who comes from Lumbi's page to connect that one.
    Connect(Ai),
    /// In the box of one that is signed in to from here: the user does it in their browser; gives the code its page gave; or no longer.
    SignIn,
    Give,
    Cancel,
    /// What is typed goes to the name, or to the key.
    Line(bool),
    /// The page where its key is made, or where its program is.
    Page(&'static str),
    /// It isn't one of the user's any more. If the user gave a key or signed in from here, first it asks.
    Remove(Ai),
    Stay,
    /// The name of that one is being changed; and it is called as was typed.
    Rename(Ai),
    Call,
}

/// A widget's glyph, its name, and what it is.
pub(in crate::bar) fn told(widget: Widget) -> (&'static str, &'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match widget {
        Widget::Load => ("\u{E9D9}", say("System", "Sistema"), say("Processor, memory, graphics, disk and network, on a pill.", "Procesador, memoria, gráfica, disco y red, en una píldora.")),
        Widget::Ai => ("\u{E99A}", say("AI usage", "Uso de IA"), say("How much you have used of your AI plans.", "Cuánto has gastado de tus planes de IA.")),
        Widget::Devices => ("\u{E962}", say("Peripherals", "Periféricos"), say("The battery of your mouse, keyboard, headphones and controller.", "La batería de tu ratón, teclado, auriculares y mando.")),
        Widget::Talk => ("\u{E717}", say("Calls", "Llamadas"), say("Only there during a call: mute yourself or answer from the bar.", "Solo sale durante una llamada: silénciate o responde desde la barra.")),
        // (Its sign is its own head: `title`.)
        Widget::Lumbi => ("", "Lumbi", say("Tell your PC what to do: “volume 40”, “open Paint”.", "Dile al PC lo que quieres: «volumen 40», «abre Paint».")),
        Widget::Notes => ("\u{EA8F}", say("Notifications", "Notificaciones"), ""), // (it has no card)
    }
}

/// Why a widget that is on isn't on the bar, if it isn't. `out`: that provider has no sign-in nor key on this PC.
pub(in crate::bar) fn lacks(widget: Widget, chosen: &Settings, out: impl Fn(Ai) -> bool) -> Option<&'static str> {
    match widget {
        // (True folded and unfolded.)
        Widget::Load => chosen.load_values.is_empty().then(|| crate::say("Nothing to show: turn on one of its values.", "Nada que mostrar: activa alguno de sus valores.")),
        Widget::Ai if chosen.ai_providers.is_empty() => Some(crate::say("Nothing to show: connect an AI.", "Nada que mostrar: conecta una IA.")),
        Widget::Ai => chosen.ai_providers.iter().all(|ai| out(*ai)).then(|| crate::say("Nothing to show: none of them is signed in.", "Nada que mostrar: ninguno tiene sesión.")),
        Widget::Devices if chosen.devices_kinds.is_empty() => Some(crate::say("Nothing to show: turn on one of its kinds.", "Nada que mostrar: activa alguno de sus tipos.")),
        // (It says of itself that it is only there during a call.)
        Widget::Talk | Widget::Notes | Widget::Lumbi => None,
        Widget::Devices => crate::feeds::devices::none().then(|| crate::say("Nothing to show: no device was found.", "Nada que mostrar: no se ha encontrado ninguno.")),
    }
}

/// That provider has no sign-in nor key on this PC, as far as is known.
pub(in crate::bar) fn out(ai: Ai) -> bool {
    crate::feeds::ai::known(ai).is_some_and(|k| k.fail == Some(Fail::SignedOut))
}

/// Whose card is unfolded after a click on the head of `on`'s: one at a time, and none after a click on that one's.
pub(super) fn after(unfolded: Option<Of>, on: Of) -> Option<Of> {
    (unfolded != Some(on)).then_some(on)
}

/// A part of what is under a head: what it is known by, where it starts and how high it is.
pub(super) struct Part<'a> {
    pub key: String,
    pub y: f32,
    pub h: f32,
    pub plan: Plan<'a>,
}

/// A card laid out: where it is in the page; and from its own corner its head and, unfolded, the rows under it.
pub(super) struct Laid<'a> {
    of: Of,
    at: Shape,
    head: Plan<'a>,
    /// (Theirs from the corner under the head.)
    rows: Option<Vec<Part<'a>>>,
}

/// A card as it shows.
pub(super) struct Card {
    pub of: Of,
    /// What is under it and holds it all, and cuts what is out of it.
    pub ground: Plate,
    head: Leaf,
    arrow: Surface,
    /// Its parts, each with where it is.
    rows: Option<Vec<(String, f32, Leaf)>>,
}

impl Card {
    /// As it is laid out, in `under`.
    pub fn new(painter: &Painter, laid: Laid, under: &Surface) -> Result<Card> {
        let Laid { of, at, head, rows } = laid;
        let px = |v: f32| (v * head.scale).round();
        let (side, sign, title) = (px(ARROW), &head.texts[Pen::Glyph as usize], px(TITLE));
        let ground = Plate::new(painter, at, RAISED)?;
        let inside = ground.visual();
        inside.SetClip(&inside.Compositor()?.CreateInsetClip()?)?;
        under.visual().Children()?.InsertAtBottom(inside)?;
        let arrow = Surface::new(painter, side as u32, side as u32)?;
        arrow.paint(|dc| {
            let (w, h) = sign.measure("\u{E70D}")?;
            sign.draw(dc, "\u{E70D}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
        })?;
        arrow.place(at.w - px(18.0) - side, (title - side) / 2.0)?;
        let head = Leaf::new(painter, head, at.w, title)?;
        inside.Children()?.InsertAtTop(head.back.visual())?;
        if !of.fixed() { inside.Children()?.InsertAtTop(arrow.visual())?; }
        let mut card = Card { of, ground, head, arrow, rows: None };
        if let Some(rows) = rows {
            card.unfold(painter, rows, at)?;
        }
        Ok(card)
    }

    /// The rows are there, under the head, and the arrow turns.
    fn unfold(&mut self, painter: &Painter, rows: Vec<Part>, at: Shape) -> Result<&[(String, f32, Leaf)]> {
        let rows = rows.into_iter().map(|part| self.part(painter, part, at.w)).collect::<Result<Vec<_>>>()?;
        self.arrow.turn(180.0)?;
        Ok(self.rows.insert(rows))
    }

    /// A part made, in its place.
    fn part(&self, painter: &Painter, Part { key, y, h, plan }: Part, w: f32) -> Result<(String, f32, Leaf)> {
        let (leaf, y) = (Leaf::new(painter, plan, w, h)?, self.head.back.size().1 as f32 + y);
        leaf.back.place(0.0, y)?;
        self.ground.visual().Children()?.InsertAtBottom(leaf.back.visual())?;
        Ok((key, y, leaf))
    }

    /// Where its plates are, in the page.
    pub fn plates(&self) -> impl Iterator<Item = Shape> {
        let at = self.ground.to();
        self.rows.iter().flatten().flat_map(move |(_, y, leaf)| {
            leaf.plates.iter().map(move |(plate, ..)| {
                let p = plate.to();
                Shape { x: p.x + at.x, y: p.y + at.y + y, ..p }
            })
        })
    }

    /// Where a part is in the page, and where it ends.
    pub fn place(&self, key: &str) -> Option<(f32, f32)> {
        let (_, y, leaf) = self.rows.as_ref()?.iter().find(|part| part.0 == key)?;
        let top = self.ground.to().y + y;
        Some((top, top + leaf.back.size().1 as f32))
    }

    /// It is as laid out from now on, and gets there on its springs. What leaves.
    pub fn tell(&mut self, painter: &Painter, laid: Laid) -> Result<Vec<Box<dyn Any>>> {
        let Laid { at, head, rows, .. } = laid;
        let (way, title) = ((WAY * head.scale).round(), self.head.back.size().1 as f32);
        self.ground.go(at)?;
        let mut gone = self.head.tell(painter, head, title, false)?;
        match (&mut self.rows, rows) {
            (Some(there), Some(rows)) => {
                let (mut was, mut is) = (std::mem::take(there), Vec::new());
                for part in rows {
                    let Some(n) = was.iter().position(|old| old.0 == part.key) else {
                        let new = self.part(painter, part, at.w)?;
                        new.2.back.enter(0.0, -way)?;
                        is.push(new);
                        continue;
                    };
                    let ((key, from, mut leaf), to) = (was.swap_remove(n), title + part.y);
                    let left = leaf.tell(painter, part.plan, part.h, false)?;
                    if !left.is_empty() {
                        leaf.back.put(0.0, from)?; // (another came through it: it starts where that one was going)
                    }
                    if to != from {
                        leaf.back.slide(0.0, to)?;
                    }
                    gone.extend(left);
                    is.push((key, to, leaf));
                }
                self.rows = Some(is);
                for (.., old) in was {
                    old.back.exit(0.0, -way)?;
                    gone.push(Box::new(old));
                }
            }
            (None, Some(rows)) => self.unfold(painter, rows, at)?.iter().try_for_each(|part| part.2.back.enter(0.0, -way))?,
            (there, None) => {
                if let Some(old) = there.take() {
                    old.iter().try_for_each(|part| part.2.back.exit(0.0, -way))?;
                    self.arrow.turn(0.0)?;
                    gone.push(Box::new(old));
                }
            }
        }
        Ok(gone)
    }
}

/// The load's values as the card has them, in the order of the pill: each with its glyph and what the pill calls it. Both
/// ways of the network are one, as they are there.
fn values() -> [(&'static [Load], &'static str, &'static str); 6] {
    let say = crate::say::<&'static str>;
    [
        (&[Load::Cpu], "\u{EEA1}", "CPU"),
        (&[Load::Ram], "\u{EEA0}", "RAM"),
        (&[Load::Gpu], "\u{E7F4}", "GPU"),
        (&[Load::Vram], "\u{E964}", "VRAM"),
        (&[Load::Disk], "\u{EDA2}", say("Disk", "Disco")),
        (&[Load::Down, Load::Up], "\u{E968}", say("Network", "Red")),
    ]
}

/// The kinds of device as the card has them, each with its name.
fn kinds() -> [(Kind, &'static str); 5] {
    let say = crate::say::<&'static str>;
    Kind::ALL.map(|(kind, _)| {
        let name = match kind {
            Kind::Mouse => say("Mouse", "Ratón"),
            Kind::Keyboard => say("Keyboard", "Teclado"),
            Kind::Audio => say("Headphones", "Auriculares"),
            Kind::Gamepad => say("Controller", "Mando"),
            _ => say("Others", "Otros"),
        };
        (kind, name)
    })
}

/// A thing among others side by side, to turn on or choose.
struct Tile {
    emblem: Emblem,
    name: Cow<'static, str>,
    /// It is on: its plate is lit. And those that aren't are quiet, where it is what they are that counts.
    lit: bool,
    quiet: bool,
    act: Act,
    /// At its end, a button of its own: whether the bar has it too, and what a click there does (none: it stays so).
    bar: Option<(bool, Option<Act>)>,
}

/// The bar, as its page has it.
const BAR: &str = "\u{E90E}";

impl<'a> Plan<'a> {
    /// Another part under those there are, as high as `draw` says.
    pub(super) fn under(&self, parts: &mut Vec<Part<'a>>, key: impl Into<String>, draw: impl FnOnce(&mut Plan<'a>) -> Result<f32>) -> Result<()> {
        let mut plan = Plan { row: self.row, ..Plan::new(self.texts, self.scale) };
        let h = draw(&mut plan)?;
        parts.push(Part { key: key.into(), y: parts.last().map_or(0.0, |part| part.y + part.h), h, plan });
        Ok(())
    }

    /// What is under a head, `w` across.
    fn options(&self, of: Of, w: f32, chosen: &Settings) -> Result<Vec<Part<'a>>> {
        let mut parts = Vec::new();
        match of {
            Of::Widget(Widget::Load) => self.load_parts(&mut parts, w, chosen)?,
            Of::Widget(Widget::Ai) => self.ai_parts(&mut parts, w, chosen)?,
            Of::Widget(Widget::Devices) => self.devices_parts(&mut parts, w, chosen)?,
            Of::Widget(Widget::Talk) => self.talk_parts(&mut parts, w, chosen)?,
            Of::Widget(Widget::Lumbi) => {
                let kept = crate::say("Your chats are kept on this PC. You can delete them from Lumbi's panel.", "Tus chats se guardan en este PC. Puedes eliminarlos desde el panel de Lumbi.");
                self.hint(&mut parts, "kept", w, kept, true)?;
            }
            Of::Widget(Widget::Notes) => {} // (its option is with the clock's, and it has no card)
            Of::Voice => self.voice_parts(&mut parts, w, chosen)?,
            Of::Mind => self.mind_parts(&mut parts, w, chosen)?,
            Of::Quick => self.quick_parts(&mut parts, w, chosen)?,
            Of::Connected => self.connected_parts(&mut parts, w, chosen)?,
            Of::Connect => self.connect_parts(&mut parts, w, chosen)?,
            Of::Seen => self.seen_parts(&mut parts, w, chosen)?,
        }
        Ok(parts)
    }

    /// The load's values, side by side; which drives, while the disk is one of them; how they are shown, and what a click does.
    fn load_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Load));
        let with = |change: &dyn Fn(&mut Settings)| {
            let mut to = chosen.clone();
            change(&mut to);
            to
        };
        self.under(parts, "values", |plan| {
            plan.rule(w);
            plan.word(Pen::Small, say("Values", "Valores"), plan.px(18.0), plan.px(20.0), f32::MAX)?;
            // (What the button at a value's end is: off, only the history has it.)
            if chosen.load_history && !chosen.load_values.is_empty() {
                let (what, side) = (say("Also on the bar", "También en la barra"), plan.px(14.0));
                let x = w - plan.px(18.0) - plan.wide(Pen::Small, what)?;
                plan.word(Pen::Small, what, x, plan.px(20.0), f32::MAX)?;
                plan.logos.push((Emblem::Glyph(BAR), (x - side - plan.px(6.0), plan.px(20.0) - (side / 2.0).round()), side, 0.6));
            }
            Ok(plan.px(36.0))
        })?;
        let (has, pill) = (|load: Load| chosen.load_values.contains(&load), chosen.load_pill());
        for (n, row) in values().chunks(ACROSS).enumerate() {
            let tiles = row.iter().map(|&(of, sign, name)| {
                let lit = of.iter().any(|load| has(*load));
                // (Kept in their order, whichever was chosen first.)
                let act = Act::Become(with(&|s| s.load_values = Load::ALL.iter().map(|l| l.0).filter(|l| if of.contains(l) { !lit } else { has(*l) }).collect()));
                let turned = with(&|s| s.load_turn(of));
                let bar = (lit && chosen.load_history).then(|| (of.iter().any(|load| pill.contains(load)), (turned != *chosen).then_some(Act::Become(turned))));
                Tile { emblem: Emblem::Glyph(sign), name: name.into(), lit, quiet: !lit, act, bar }
            });
            self.under(parts, format!("values {n}"), |plan| plan.tiles(tiles, w, on))?;
        }
        // (Air under the last tiles.)
        self.under(parts, "air", |plan| Ok(plan.px(6.0)))?;
        if has(Load::Disk) {
            let (every, disks) = (chosen.load_disks == LoadDisks::All, |to| Some(with(&|s| s.load_disks = to)));
            let which = [(say("Windows'", "La de Windows"), disks(LoadDisks::Windows), !every), (say("All", "Todas"), disks(LoadDisks::All), every)];
            let row = (say("Drives", "Unidades"), "", Control::Words(&which), on);
            self.under(parts, "drives", |plan| plan.lines(0.0, 0.0, w, &[row], true))?;
        }
        let looks = looks([ValueLook::Numbers, ValueLook::Rings, ValueLook::Charts], chosen.load_look, |to| Some(with(&|s| s.load_look = to)));
        let shown = shown_as(&looks, say("The number alone, with a ring, or with a chart.", "El número solo, con un anillo o con una gráfica."), on);
        let opens = (
            say("A click opens the history", "Un clic abre el historial"),
            say("If off, it opens Task Manager.", "Si lo desactivas, abre el Administrador de tareas."),
            Control::Switch(chosen.load_history, Some(with(&|s| s.load_history ^= true))),
            on,
        );
        self.under(parts, "shown", |plan| plan.lines(0.0, 0.0, w, &[shown, opens], true))
    }

    /// The kinds of device, side by side; how many go on the pill and how; and from where a battery is low.
    fn devices_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Devices));
        let with = |change: &dyn Fn(&mut Settings)| {
            let mut to = chosen.clone();
            change(&mut to);
            to
        };
        self.under(parts, "kinds", |plan| {
            plan.rule(w);
            plan.word(Pen::Small, say("Devices", "Dispositivos"), plan.px(18.0), plan.px(20.0), f32::MAX)?;
            Ok(plan.px(36.0))
        })?;
        let has = |kind: Kind| chosen.devices_kinds.contains(&kind);
        for (n, row) in kinds().chunks(ACROSS).enumerate() {
            let tiles = row.iter().map(|&(kind, name)| {
                let lit = has(kind);
                let act = Act::Become(with(&|s| s.devices_kinds = Kind::ALL.iter().map(|k| k.0).filter(|k| if *k == kind { !lit } else { has(*k) }).collect()));
                Tile { emblem: Emblem::Glyph(sign(kind)), name: name.into(), lit, quiet: !lit, act, bar: None }
            });
            self.under(parts, format!("kinds {n}"), |plan| plan.tiles(tiles, w, on))?;
        }
        self.under(parts, "air", |plan| Ok(plan.px(6.0)))?;
        let many: [Choice; devices::PILL as usize] = [(1, "1"), (2, "2"), (3, "3"), (4, "4")].map(|(n, name)| (name, Some(with(&|s| s.devices_many = n)), chosen.devices_many == n));
        let low = [(10, "10%"), (20, "20%"), (30, "30%")].map(|(n, name)| (name, Some(with(&|s| s.devices_low = n)), chosen.devices_low == n));
        let rows = [
            (say("On the pill", "En la píldora"), say("The ones with the least battery come first.", "Primero salen los que tienen menos batería."), Control::Words(&many), on),
            (say("Battery percentage", "Porcentaje de batería"), say("If off, only each device's icon shows.", "Si lo desactivas, solo sale el icono de cada uno."), Control::Switch(chosen.devices_numbers, Some(with(&|s| s.devices_numbers ^= true))), on),
            (say("Low battery", "Batería baja"), say("Below this it shows in red.", "Por debajo de esto sale en rojo."), Control::Words(&low), on),
            (say("Only when one is low", "Solo si alguna está baja"), say("Hides the pill while all of them have enough.", "Oculta la píldora mientras todos tengan suficiente."), Control::Switch(chosen.devices_only_low, Some(with(&|s| s.devices_only_low ^= true))), on),
        ];
        self.under(parts, "shown", |plan| plan.lines(0.0, 0.0, w, &rows, true))
    }

    /// Whether the time is always there; and what one may wonder at.
    fn talk_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let time = (
            crate::say("Always show the time", "Mostrar siempre el tiempo"),
            crate::say("If off, it shows with the pointer on the pill.", "Si lo desactivas, sale al poner el puntero en la píldora."),
            Control::Switch(chosen.talk_time, Some(Settings { talk_time: !chosen.talk_time, ..chosen.clone() })),
            chosen.has(Widget::Talk),
        );
        self.under(parts, "shown", |plan| plan.lines(0.0, 0.0, w, &[time], true))?;
        self.under(parts, "hint", |plan| {
            plan.rule(w);
            let pen = if chosen.has(Widget::Talk) { Pen::Dim } else { Pen::FaintDim };
            plan.word(pen, crate::say("Discord shows that it is muted. Windows mutes the others, and their icon doesn't change.", "Discord muestra que está silenciado. A las demás las silencia Windows, y su icono no cambia."), plan.px(18.0), plan.row / 2.0, w - plan.px(36.0))?;
            Ok(plan.row)
        })
    }

    /// How Lumbi can be called, besides typing; and what one may wonder at.
    fn voice_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Lumbi));
        let rows = [
            (say("Microphone key", "Tecla de micrófono"), say("Click it and talk: the conversation stays open until you end it.", "Haz clic y habla: la conversación sigue abierta hasta que la termines."),
                Control::Switch(chosen.lumbi_mic, Some(Settings { lumbi_mic: !chosen.lumbi_mic, ..chosen.clone() })), on),
            (crate::lumbi::wakes(), say("Keeps the microphone open: nothing leaves the PC until you call. Uses some 10 MB.", "Deja el micrófono abierto: hasta que lo llamas no sale nada del PC. Gasta unos 10 MB."),
                Control::Switch(chosen.lumbi_wake, Some(Settings { lumbi_wake: !chosen.lumbi_wake, ..chosen.clone() })), on),
        ];
        self.under(parts, "called", |plan| plan.lines(0.0, 0.0, w, &rows, true))?;
        if chosen.lumbi_mic || chosen.lumbi_wake { self.hears_parts(parts, w, chosen)?; }
        if (chosen.lumbi_mic || chosen.lumbi_wake) && let Some(all) = crate::thinks::microphones() {
            let gone = !chosen.lumbi_microphone.is_empty() && !all.iter().any(|m| m.0 == chosen.lumbi_microphone);
            let about = if gone { say("The one you chose isn't connected: Lumbi hears Windows' default one.", "El que elegiste no está conectado: Lumbi oye por el predeterminado de Windows.") }
                else { say("The one Lumbi hears you by.", "Por el que te oye Lumbi.") };
            self.under(parts, "microphone", |plan| {
                plan.rule(w);
                let pens = if on { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) };
                for (pen, words, y) in [(pens.0, say("Microphone", "Micrófono"), 22.0), (pens.1, about, 41.0)] { plan.word(pen, words, plan.px(18.0), plan.px(y), w - plan.px(36.0))?; }
                Ok(plan.row)
            })?;
            let first = (String::new(), say("Windows' default", "Predeterminado").to_string());
            let all: Vec<(String, String)> = std::iter::once(first).chain(all).collect();
            for (n, row) in all.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|(id, name)| Tile {
                    emblem: Emblem::Glyph("\u{E720}"), name: name.clone().into(), lit: *id == chosen.lumbi_microphone || gone && id.is_empty(), quiet: false,
                    act: Act::Become(Settings { lumbi_microphone: id.clone(), ..chosen.clone() }), bar: None,
                });
                self.under(parts, format!("microphone {n}"), |plan| plan.tiles(tiles, w, on))?;
            }
        }
        // (The tests aren't of what this PC has.)
        let deaf = on && (chosen.lumbi_mic || chosen.lumbi_wake) && !cfg!(test) && !lumbak_platform::ear::knows(crate::lang::spanish());
        let hint = if deaf { crate::lumbi::no_speech() } else { say("Say “stop” to end what it is doing, and “goodbye” to end the conversation.", "Di «para» para cortar lo que esté haciendo, y «adiós» para terminar la conversación.") };
        self.hint(parts, if deaf { "deaf" } else { "hint" }, w, hint, on)
    }

    /// A line of a card that only says something.
    fn hint(&self, parts: &mut Vec<Part<'a>>, key: &str, w: f32, says: &'static str, on: bool) -> Result<()> {
        self.under(parts, key, |plan| {
            plan.rule(w);
            plan.word(if on { Pen::Dim } else { Pen::FaintDim }, says, plan.px(18.0), plan.row / 2.0, w - plan.px(36.0))?;
            Ok(plan.row)
        })
    }

    /// Which accounts there are, with the way to their page; which of them are on the pill; and how it shows them.
    fn ai_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on, all) = (crate::say::<&'static str>, chosen.has(Widget::Ai), &chosen.ai_providers);
        self.under(parts, "accounts", |plan| {
            let what = if all.is_empty() { connect() } else { say("Manage", "Gestionar") };
            let names = plan.names(chosen, w - plan.wide(Pen::Face, what)? - plan.px(2.0 * 18.0 + 2.0 * 14.0 + 14.0))?;
            // (Awake with the widget off too: they aren't only its own.)
            let end = plan.lines(0.0, 0.0, w, &[(say("Accounts", "Cuentas"), &names, Control::Button(what, Some(Act::Ai(Ask::Accounts))), true)], true)?;
            // (Who searches for them is taken to their page, not to the way there.)
            plan.named.pop();
            Ok(end)
        })?;
        // (One alone is always on it.)
        if all.len() > 1 {
            self.under(parts, "pill", |plan| {
                let (pen, pad, mid) = (if on { Pen::Small } else { Pen::FaintDim }, plan.px(18.0), plan.px(20.0));
                plan.rule(w);
                plan.word(pen, say("On the pill, up to 4", "En la píldora, hasta 4"), pad, mid, f32::MAX)?;
                let rest = say("The others, only in the panel", "Las demás, solo en el panel");
                let x = w - pad - plan.wide(pen, rest)?;
                plan.word(pen, rest, x, mid, f32::MAX)?;
                Ok(plan.px(36.0))
            })?;
            let pill = chosen.ai_pill();
            for (n, row) in all.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|ai| {
                    let (lit, mut to) = (pill.contains(ai), chosen.clone());
                    // (With the pill full, only one that leaves it makes room: until then a click changes nothing.)
                    to.ai_turn(*ai);
                    Tile { emblem: Emblem::Brand(*ai), name: chosen.ai_told(*ai).into(), lit, quiet: !lit, act: Act::Become(to), bar: None }
                });
                self.under(parts, format!("pill {n}"), |plan| plan.tiles(tiles, w, on))?;
            }
            self.under(parts, "air", |plan| Ok(plan.px(6.0)))?;
        }
        self.under(parts, "shown", |plan| plan.ai_rows(w, chosen))
    }
}

/// What the way to the accounts says where there are none.
pub(in crate::bar) fn connect() -> &'static str { crate::say("Connect an AI", "Conectar una IA") }

/// What the box that adds a provider is known by, among the card's parts.
pub(super) const BOX: &str = "box";

impl Plan<'_> {
    /// The line over a row.
    pub(super) fn rule(&mut self, w: f32) {
        let pad = self.px(18.0);
        self.fill(Shape { x: pad, y: 0.0, w: w - 2.0 * pad, h: 1.0, r: 0.0 }, Color { A: 20, ..WHITE });
    }

    /// A button with a word, ending at `right`, and what it asks for: nothing, and it sleeps. Where it starts.
    fn button(&mut self, what: &str, act: Option<Act>, right: f32, y: f32) -> Result<f32> {
        let at = self.segments(&[what], if act.is_some() { Pen::Face } else { Pen::Faint }, right, y)?[0];
        self.spots.extend(act.map(|act| (at, act)));
        Ok(at.x)
    }

    /// One with a glyph. (Asleep it isn't there: it would say nothing.)
    pub(super) fn tool(&mut self, sign: &str, act: Option<Act>, right: f32, y: f32) -> Result<f32> {
        let side = self.px(30.0);
        let at = Shape { x: right - side, y: y - side / 2.0, w: side, h: side, r: self.px(10.0) };
        if let Some(act) = act {
            self.word(Pen::Glyph, sign, at.x + ((side - self.wide(Pen::Glyph, sign)?) / 2.0).round(), y, f32::MAX)?;
            self.spots.push((at, act));
        }
        Ok(at.x)
    }

    /// The names of the user's accounts, as many as fit in `room`, and how many more there are.
    fn names(&self, chosen: &Settings, room: f32) -> Result<String> {
        let all = &chosen.ai_providers;
        if all.is_empty() { return Ok(crate::say("None yet.", "Aún no hay ninguna.").into()) }
        let mut said = String::new();
        for many in (1..=all.len()).rev() {
            let (names, more) = (all[..many].iter().map(|ai| chosen.ai_told(*ai)).collect::<Vec<_>>().join(", "), all.len() - many);
            said = if more == 0 { names } else { crate::say(format!("{names} and {more} more"), format!("{names} y {more} más")) };
            if self.wide(Pen::Dim, &said)? <= room { break }
        }
        Ok(said)
    }

    /// The head of what there is to choose from, and at its right what narrows it.
    fn finder(&mut self, w: f32, head: &str, filter: &str, takes: bool, on: bool) -> Result<f32> {
        let (pad, mid) = (self.px(18.0), self.px(30.0));
        self.rule(w);
        let left = self.filter(filter, takes, on, w - pad, mid)?;
        self.word(if on { Pen::Face } else { Pen::Faint }, head, pad, mid, left - pad - self.px(14.0))?;
        Ok(self.px(56.0))
    }

    /// What narrows a list, ending at `right`: what is typed goes there, with no click. Where it starts.
    fn filter(&mut self, filter: &str, takes: bool, on: bool, right: f32, mid: f32) -> Result<f32> {
        let (wide, h) = (self.px(210.0), self.px(30.0));
        let (face, dim) = if on { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) };
        let at = Shape { x: right - wide, y: mid - h / 2.0, w: wide, h, r: h / 2.0 };
        self.fill(at, RAISED);
        let (x, room) = (at.x + self.px(14.0), wide - self.px(28.0));
        if filter.is_empty() {
            self.word(dim, crate::say("Type to filter", "Escribe para filtrar"), x + self.px(5.0), mid, room)?;
        } else {
            self.word(face, filter, x, mid, room)?;
        }
        if on && takes {
            let end = if filter.is_empty() { 0.0 } else { self.wide(face, filter)?.min(room) };
            self.caret(x + end + 1.0, mid);
        }
        Ok(at.x)
    }

    /// Where the next letter goes.
    fn caret(&mut self, x: f32, y: f32) {
        let high = self.px(16.0);
        self.over.push((Shape { x: x.round(), y: (y - high / 2.0).round(), w: self.px(1.5).max(1.0), h: high, r: 0.0 }, Color { A: 200, ..WHITE }));
    }

    /// The place of the one `n` of the things there are to add in a row of them, `w` across.
    pub(super) fn beside(&self, n: usize, w: f32) -> Shape {
        let (pad, gap) = (self.px(18.0), self.px(GAP));
        let wide = ((w - 2.0 * pad - gap * (ACROSS - 1) as f32) / ACROSS as f32).floor();
        Shape { x: pad + n as f32 * (wide + gap), y: 0.0, w: wide, h: self.px(TILE), r: self.px(10.0) }
    }

    /// Some things side by side: the providers there are to add, the values a pill can tell.
    fn tiles(&mut self, row: impl Iterator<Item = Tile>, w: f32, on: bool) -> Result<f32> {
        let (pad, gap, high, side) = (self.px(18.0), self.px(GAP), self.px(TILE), self.px(BRAND.1));
        let wide = ((w - 2.0 * pad - gap * (ACROSS - 1) as f32) / ACROSS as f32).floor();
        for (n, Tile { emblem, name, lit, quiet, act, bar }) in row.enumerate() {
            let at = Shape { x: pad + n as f32 * (wide + gap), y: 0.0, w: wide, h: high, r: self.px(10.0) };
            self.fill(at, if lit { Color { A: 40, ..WHITE } } else { RAISED });
            let (pen, seen) = match (on, quiet) {
                (true, false) => (Pen::Face, 1.0),
                (true, true) => (Pen::Dim, 0.6),
                (false, false) => (Pen::Faint, ASLEEP),
                (false, true) => (Pen::FaintDim, ASLEEP),
            };
            self.name(&name, "", 0.0, high);
            let x = at.x + self.px(12.0);
            self.logos.push((emblem, (x, ((high - side) / 2.0).round()), side, seen));
            let start = x + side + self.px(10.0);
            let mut end = at.x + wide - self.px(8.0);
            if let Some((is, turns)) = bar {
                let (h, sign) = (self.px(30.0), self.px(16.0));
                let button = Shape { x: at.x + wide - self.px(5.0) - h, y: ((high - h) / 2.0).round(), w: h, h, r: self.px(8.0) };
                if is {
                    self.fill(button, Color { A: 36, ..WHITE });
                }
                self.logos.push((Emblem::Glyph(BAR), (button.x + ((h - sign) / 2.0).round(), ((high - sign) / 2.0).round()), sign, if !on { ASLEEP } else if is { 1.0 } else { 0.35 }));
                if on {
                    self.tips.push((button, match (is, turns.is_some()) {
                        (true, true) => crate::say("Take off the bar", "Quitar de la barra"),
                        (true, false) => crate::say("The only one on the bar", "El único que hay en la barra"),
                        (false, _) => crate::say("Show on the bar", "Mostrar en la barra"),
                    }.into()));
                }
                // (Before its tile's own, which is under it.)
                self.spots.extend(turns.filter(|_| on).map(|act| (button, act)));
                end = button.x;
            }
            // (One that is cut says the rest over it.)
            if on && self.wide(pen, &name)? > end - start { self.tips.push((at, name.to_string())); }
            self.word(pen, &name, start, high / 2.0, end - start)?;
            if on {
                self.spots.push((at, act));
            }
        }
        Ok(high + gap)
    }

    /// Where a key is pasted, seen as dots. (`takes`: it is one of two lines, and whether what is typed goes there.) Where it ends.
    fn paste(&mut self, x: f32, y: f32, inner: f32, key: &str, takes: Option<bool>) -> Result<f32> {
        let at = Shape { x, y, w: inner, h: self.px(PASTED), r: self.px(10.0) };
        self.entry(at, &"•".repeat(key.chars().count().min(DOTS)), "Ctrl + V", takes.unwrap_or(true))?;
        if takes.is_some() { self.spots.push((at, Act::Ai(Ask::Line(false)))); }
        Ok(y + at.h + self.px(12.0))
    }

    /// A line that is typed in, with a hint while there is nothing, and the caret if it `takes` what is typed.
    fn entry(&mut self, at: Shape, text: &str, hint: &str, takes: bool) -> Result<()> {
        self.fill(at, Color { A: 90, R: 0, G: 0, B: 0 });
        let (mid, start, room) = (at.y + at.h / 2.0, at.x + self.px(12.0), at.w - self.px(24.0));
        if text.is_empty() {
            self.word(Pen::Dim, hint, start + self.px(5.0), mid, room - self.px(5.0))?;
        } else {
            self.word(Pen::Face, text, start, mid, room)?;
        }
        if takes {
            let end = if text.is_empty() { 0.0 } else { self.wide(Pen::Face, text)?.min(room) };
            self.caret(start + end + 1.0, mid);
        }
        Ok(())
    }

    /// Its cards, for whoever looks for something in them: each's head and parts, by the parts' names.
    pub(super) fn in_cards(&mut self) -> impl Iterator<Item = (Of, Option<String>, Vec<seek::Named>)> {
        self.widgets.iter_mut().flat_map(|card| {
            let (of, head) = (card.of, std::mem::take(&mut card.head.named));
            std::iter::once((of, None, head)).chain(card.rows.iter_mut().flatten().map(move |part| (of, Some(part.key.clone()), std::mem::take(&mut part.plan.named))))
        })
    }

    /// What the page holds, from `y` down. Where it ends.
    pub(super) fn widgets(&mut self, x: f32, mut y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        for (n, widget) in Widget::OFFERED.into_iter().enumerate() {
            if n > 0 {
                y += self.px(14.0);
            }
            y = self.card(Of::Widget(widget), x, y, w, chosen)?;
        }
        Ok(y)
    }

    /// Lumbi's page: whether it is on, how it is called, and who thinks for it.
    pub(super) fn lumbi(&mut self, x: f32, mut y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        for of in [Of::Widget(Widget::Lumbi), Of::Voice, Of::Mind] {
            y = self.card(of, x, y, w, chosen)? + self.px(14.0);
        }
        Ok(y - self.px(14.0))
    }

    /// A card. Where it ends.
    pub(super) fn card(&mut self, of: Of, x: f32, y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        let title = self.px(TITLE);
        let mut head = Plan { doing: self.doing, ..Plan::new(self.texts, self.scale) };
        head.title(of, w, chosen)?;
        let (mut h, mut rows) = (title, None);
        if of.open() || self.doing.is_some_and(|doing| doing.unfolded == Some(of)) {
            let parts = self.options(of, w, chosen)?;
            h += parts.last().map_or(0.0, |part| part.y + part.h);
            rows = Some(parts);
        }
        // What is clicked goes by its place in the page.
        let under = rows.iter_mut().flatten().map(|part| (&mut part.plan, y + title + part.y));
        for (plan, top) in std::iter::once((&mut head, y)).chain(under) {
            let spots = plan.spots.drain(..);
            self.spots.extend(spots.map(|(at, act)| (Shape { x: at.x + x, y: at.y + top, ..at }, act)));
            self.tips.extend(plan.tips.drain(..).map(|(at, says)| (Shape { x: at.x + x, y: at.y + top, ..at }, says)));
        }
        self.widgets.push(Laid { of, at: Shape { x, y, w, h, r: self.px(16.0) }, head, rows });
        Ok(y + h)
    }

    /// The head of a card, from the card's corner.
    fn title(&mut self, of: Of, w: f32, chosen: &Settings) -> Result<()> {
        let (sign, mut name, mut about) = head(of);
        // (With none yet, the first card says it and the second is where one starts.)
        match of {
            Of::Connected if chosen.ai_providers.is_empty() => about = crate::say("None yet: choose the first one below.", "Aún no hay ninguna: elige la primera más abajo."),
            Of::Connect if chosen.ai_providers.is_empty() => name = connect(),
            _ => {}
        }
        if let Of::Widget(widget) = of && chosen.has(widget) && let Some(lacks) = lacks(widget, chosen, out) { about = lacks; }
        let (pad, side, high) = (self.px(18.0), self.px(SQUARE), self.px(TITLE));
        let mid = high / 2.0;
        self.fill(Shape { x: pad, y: mid - side / 2.0, w: side, h: side, r: self.px(10.0) }, Color { A: 28, ..WHITE });
        if of == Of::Widget(Widget::Lumbi) {
            let wide = self.px(20.0);
            self.logos.push((Emblem::Lumbi, (pad + ((side - wide) / 2.0).round(), (mid - wide / 2.0).round()), wide, 1.0));
        } else {
            self.word(Pen::Glyph, sign, pad + ((side - self.wide(Pen::Glyph, sign)?) / 2.0).round(), mid, f32::MAX)?;
        }
        let mut left = w - pad - if of.fixed() { 0.0 } else { self.px(ARROW + 12.0) };
        if let Of::Widget(widget) = of {
            let mut to = chosen.clone();
            to.turn(widget);
            left = self.switch(chosen.has(widget), Some(Act::Become(to)), left, mid, true)?;
        }
        if of == Of::Connect {
            let (typed, takes) = self.doing.map_or(("", true), |doing| (doing.filter.text(), doing.adding.or(doing.naming).is_none()));
            left = self.filter(typed, takes, true, left, mid)?;
        }
        // (After the switch, which is over it: the first that holds the pointer takes the click.)
        if !of.fixed() { self.spots.push((Shape { x: 0.0, y: 0.0, w, h: high, r: self.px(16.0) }, Act::Fold(of))); }
        let start = pad + side + self.px(14.0);
        let room = left - self.px(14.0) - start;
        self.name(name, about, 0.0, high);
        self.word(Pen::Face, name, start, mid - self.px(9.0), room)?;
        self.word(Pen::Dim, about, start, mid + self.px(10.0), room)
    }


    fn ai_rows(&mut self, w: f32, chosen: &Settings) -> Result<f32> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Ai));
        let with = |change: &dyn Fn(&mut Settings)| {
            let mut to = chosen.clone();
            change(&mut to);
            Some(to)
        };
        let looks = looks([ValueLook::Numbers, ValueLook::Rings], chosen.ai_look, |to| with(&|s| s.ai_look = to));
        let (left, shows) = (chosen.ai_shows == AiShows::Left, |to| with(&|s| s.ai_shows = to));
        let which = [(say("Used", "Usado"), shows(AiShows::Used), !left), (say("Left", "Lo que queda"), shows(AiShows::Left), left)];
        let shows = (say("Shows", "Muestra"), say("How much of each limit is used, or is left.", "Cuánto se ha usado de cada límite, o cuánto queda."), Control::Words(&which), on);
        let pace = (
            say("Pace mark", "Marca de ritmo"),
            say("Marks how much you should have used by now. Amber: you will run out.", "Marca cuánto deberías llevar gastado. En ámbar, no te llegará."),
            Control::Switch(chosen.ai_pace, with(&|s| s.ai_pace ^= true)),
            on,
        );
        self.lines(0.0, 0.0, w, &[shown_as(&looks, say("The number, or a ring that fills up.", "El número, o un anillo que se llena."), on), shows, pace], true)
    }
}

/// What a card's head says: a glyph, a name, and what it is.
fn head(of: Of) -> (&'static str, &'static str, &'static str) {
    match of {
        Of::Widget(widget) => told(widget),
        Of::Quick => tiles::told(),
        Of::Voice => ("\u{E720}", crate::say("Voice", "Voz"), crate::say("Talk with Lumbi, and cut in when you like.", "Habla con Lumbi, e interrúmpelo cuando quieras.")),
        Of::Mind => ("\u{E99A}", crate::say("Artificial intelligence", "Inteligencia artificial"), crate::say("For what Lumbi can't do by itself.", "Para lo que Lumbi no sepa hacer.")),
        Of::Connected => ("\u{E77B}", crate::say("Connected", "Conectadas"), crate::say("In the order they are shown.", "En el orden en que salen.")),
        Of::Connect => ("\u{E710}", crate::say("Connect another", "Conectar otra"), crate::say("By its app's sign-in or with a key.", "Con la sesión de su app o con una clave.")),
        Of::Seen => ("\u{E7B3}", crate::say("Where they are seen", "Dónde se ven"), crate::say("The quick settings and Lumbi can use them without the widget.", "Los ajustes rápidos y Lumbi pueden usarlas sin el widget.")),
    }
}

/// And its name.
pub(super) fn called(of: Of) -> &'static str { head(of).1 }

type Choice = (&'static str, Option<Settings>, bool);

/// How a widget's pill tells its values, and the row to choose it.
fn looks<const N: usize>(all: [ValueLook; N], is: ValueLook, to: impl Fn(ValueLook) -> Option<Settings>) -> [Choice; N] {
    let say = crate::say::<&'static str>;
    all.map(|look| {
        let name = match look {
            ValueLook::Numbers => say("Numbers", "Números"),
            ValueLook::Rings => say("Rings", "Anillos"),
            ValueLook::Charts => say("Charts", "Gráficas"),
        };
        (name, to(look), is == look)
    })
}

fn shown_as<'c>(looks: &'c [Choice], about: &'c str, on: bool) -> super::Row<'c> {
    (crate::say("Shown as", "Se muestran como"), about, Control::Words(looks), on)
}

/// The window's own letters, for the tests of what fits.
#[cfg(test)]
pub(super) fn letters(painter: &Painter) -> [Text; 7] {
    [(19.0, 600), (13.0, 600), (12.5, 400), (GLYPH, 400), (11.5, 600), (13.0, 600), (12.5, 400)].map(|(size, weight)| Text::new(painter, size, weight, WHITE).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOAD: Option<Of> = Some(Of::Widget(Widget::Load));

    /// The page for those settings with that card unfolded, and the window's own letters.
    fn laid<T>(chosen: &Settings, unfolded: Option<Of>, with: impl FnOnce(&Plan) -> Result<T>) -> Result<T> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = letters(&painter);
        let mut doing = Doing::new();
        doing.unfold(unfolded);
        let mut plan = Plan { doing: Some(&doing), ..Plan::new(&texts, 1.0) };
        plan.page(Tab::Widgets, chosen, SIZE.0 - SIDE)?;
        with(&plan)
    }

    /// The heads, and the rows of the one unfolded.
    fn parts<'p>(plan: &'p Plan) -> impl Iterator<Item = &'p Plan<'p>> {
        plan.widgets.iter().flat_map(|card| std::iter::once(&card.head).chain(card.rows.iter().flatten().map(|part| &part.plan)))
    }

    /// What a click on each choice of the page leaves, with the load's card unfolded. (The first is the widget's own switch.)
    fn choices(chosen: &Settings) -> Vec<Settings> {
        // (But the buttons at the end of a value: `a_value_leaves_the_bar_and_stays_in_the_history`.)
        let more = |to: &Settings| to.load_panel == chosen.load_panel;
        laid(chosen, LOAD, |plan| Ok(plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to.clone()) } else { None }).filter(more).collect())).unwrap()
    }

    fn click(chosen: &Settings, n: usize) -> Settings {
        choices(chosen).swap_remove(n)
    }

    fn off() -> Settings {
        Settings { widgets: Vec::new(), ..Settings::default() }
    }

    #[test]
    fn the_page_is_where_the_window_looks_for_it() {
        assert!(entries()[Sheet::WIDGETS].tab == Tab::Widgets && entries()[Sheet::LUMBI].tab == Tab::Lumbi);
        assert!(entries()[Sheet::SYSTEM].tab == Tab::System);
    }

    /// Nothing folds there, and off only its switch takes a click.
    #[test]
    fn lumbi_has_a_page_of_its_own_always_open() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = letters(&painter);
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            for on in [false, true] {
                let chosen = Settings { widgets: if on { vec![Widget::Lumbi] } else { Vec::new() }, ..Settings::default() };
                let mut plan = Plan::new(&texts, 1.0);
                plan.page(Tab::Lumbi, &chosen, SIZE.0 - SIDE)?;
                assert!(plan.widgets.iter().map(|card| (card.of, card.rows.is_some())).eq([(Of::Widget(Widget::Lumbi), true), (Of::Voice, true), (Of::Mind, true)]));
                assert!(!plan.spots.iter().any(|(_, act)| matches!(act, Act::Fold(_))) && (plan.spots.len() > 1) == on);
                for (pen, what, _, _, room) in parts(&plan).flat_map(|part| &part.words) { assert!(crate::lang::fits(what, plan.wide(*pen, what)?, *room), "{what}"); }
            }
        }
        Ok(())
    }

    #[test]
    fn a_widget_is_turned_off_and_on_by_its_switch() {
        assert_eq!(click(&Settings::default(), 0), off());
        assert_eq!(click(&off(), 0), Settings::default());
    }

    #[test]
    fn off_only_its_switch_takes_a_click_and_nothing_moves() -> Result<()> {
        // (Its words are those it had, in the same places: some in a dimmer pen.)
        for unfolded in [None, LOAD] {
            let places = |chosen: &Settings| laid(chosen, unfolded, |plan| {
                let words: Vec<_> = parts(plan).flat_map(|part| &part.words).map(|(_, what, x, y, _)| (what.clone(), *x, *y)).collect();
                let plates: Vec<_> = parts(plan).flat_map(|part| &part.moving).map(|m| (m.at.y, m.at.w, m.knob)).collect();
                Ok((words, plates, plan.widgets.iter().map(|card| card.at).collect::<Vec<_>>()))
            });
            assert!(places(&off())? == places(&Settings::default())?);
        }
        assert_eq!(choices(&off()).len(), Widget::OFFERED.len());
        Ok(())
    }

    #[test]
    fn folded_there_is_its_head_to_click_besides_its_switch() -> Result<()> {
        laid(&Settings::default(), None, |plan| {
            assert_eq!(plan.spots.len(), 2 * Widget::OFFERED.len());
            for (card, spots) in plan.widgets.iter().zip(plan.spots.chunks(2)) {
                // The switch first, which is over the head; and the head is all of the card.
                assert!(matches!(spots[0].1, Act::Become(_)) && spots[1].1 == Act::Fold(card.of));
                assert!(spots[1].0 == card.at && card.rows.is_none());
            }
            Ok(())
        })
    }

    #[test]
    fn a_click_on_a_head_unfolds_that_card_and_folds_the_one_that_was() -> Result<()> {
        for on in Widget::OFFERED.map(Of::Widget) {
            assert_eq!(after(Some(on), on), None);
            for from in Widget::OFFERED.map(|w| Some(Of::Widget(w))).into_iter().chain([None]).filter(|from| *from != Some(on)) {
                assert_eq!(after(from, on), Some(on));
            }
            laid(&Settings::default(), Some(on), |plan| {
                assert!(plan.widgets.iter().all(|card| card.rows.is_some() == (card.of == on)));
                assert!(plan.widgets.windows(2).all(|two| two[1].at.y > two[0].at.y + two[0].at.h));
                Ok(())
            })?;
        }
        Ok(())
    }

    /// The card there is grows and shrinks, and its head is the same one: nothing of it comes through another.
    #[test]
    fn a_card_that_folds_goes_there_and_only_its_rows_come_and_leave() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = letters(&painter);
        let mut doing = [Doing::new(), Doing::new()];
        doing[1].unfold(LOAD);
        let page = |unfolded: Option<Of>, chosen: &Settings| {
            let mut plan = Plan { doing: Some(&doing[unfolded.is_some() as usize]), ..Plan::new(&texts, 1.0) };
            plan.page(Tab::Widgets, chosen, SIZE.0 - SIDE).map(|end| (plan, end))
        };
        let (plan, end) = page(None, &Settings::default())?;
        let mut leaf = Leaf::new(&painter, plan, SIZE.0 - SIDE, end)?;
        let head = leaf.widgets[0].head.back.visual().clone();
        // (Unfolded, off with its rows asleep, folded: how high it is, and how many things leave. Asleep, the two rows of
        // tiles and the one of the rest come through what they were; the heading says the same.)
        for (unfolded, chosen, leaves) in [(LOAD, Settings::default(), 0), (LOAD, off(), 3), (None, off(), 1)] {
            let (plan, end) = page(unfolded, &chosen)?;
            let at = plan.widgets[0].at;
            assert_eq!(leaf.tell(&painter, plan, end, false)?.len(), leaves);
            let card = &leaf.widgets[0];
            assert!(card.ground.to() == at && card.rows.is_some() == unfolded.is_some() && *card.head.back.visual() == head);
            assert_eq!(at.h > TITLE, unfolded.is_some());
        }
        Ok(())
    }

    #[test]
    fn with_no_value_chosen_it_says_why_it_is_not_there() -> Result<()> {
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let says = |chosen: &Settings| laid(chosen, LOAD, |plan| {
                for (pen, what, _, _, room) in parts(plan).flat_map(|part| &part.words) {
                    assert!(crate::lang::fits(what, plan.wide(*pen, what)?, *room), "{what}");
                }
                Ok(plan.widgets[0].head.words.iter().any(|w| Some(&w.1[..]) == lacks(Widget::Load, &Settings { load_values: Vec::new(), ..Settings::default() }, |_| false)))
            });
            let none = Settings { load_values: Vec::new(), ..Settings::default() };
            assert_eq!([says(&none)?, says(&Settings::default())?, says(&Settings { widgets: Vec::new(), ..none })?], [true, false, false]);
        }
        Ok(())
    }

    const AI: Option<Of> = Some(Of::Widget(Widget::Ai));

    pub(super) fn with(ids: &[&str]) -> Settings {
        Settings { widgets: vec![Widget::Ai], ai_providers: ids.iter().filter_map(|id| Ai::of(id)).collect(), ..Settings::default() }
    }

    /// The AI's card, unfolded, with that being done in it: its parts' names, what can be clicked, and all its words. They
    /// all fit.
    fn card(chosen: &Settings, doing: &Doing) -> Result<(Vec<String>, Vec<Act>, Vec<String>)> {
        card_of(Of::Widget(Widget::Ai), chosen, doing).map(|(parts, acts, words, _)| (parts, acts, words))
    }

    type Card = (Vec<String>, Vec<Act>, Vec<String>, f32);

    /// And any widget's, with how high it is under its head.
    pub(super) fn card_of(of: Of, chosen: &Settings, doing: &Doing) -> Result<Card> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = letters(&painter);
        let w = SIZE.0 - SIDE - 2.0 * EDGE;
        let mut parts = Plan { doing: Some(doing), ..Plan::new(&texts, 1.0) }.options(of, w, chosen)?;
        let mut end = 0.0;
        for part in &parts {
            assert_eq!(part.y, end, "{}", part.key);
            end += part.h;
            for (pen, what, x, y, room) in &part.plan.words {
                assert!(crate::lang::fits(what, part.plan.wide(*pen, what)?, room.min(w - x)) && *y >= 0.0 && *y < part.h, "{what}");
            }
        }
        let acts = parts.iter_mut().flat_map(|part| part.plan.spots.drain(..)).map(|spot| spot.1).collect();
        let words = parts.iter().flat_map(|part| &part.plan.words).map(|word| word.1.clone()).collect();
        Ok((parts.into_iter().map(|part| part.key).collect(), acts, words, end))
    }

    fn doing(change: impl FnOnce(&mut Doing)) -> Doing {
        let mut doing = Doing::new();
        doing.unfold(AI);
        change(&mut doing);
        doing
    }

    /// The bar's card has what is of the bar, and the way to the accounts, which is there also with the widget off.
    #[test]
    fn the_ai_card_chooses_who_is_on_the_pill_and_leads_to_the_accounts() -> Result<()> {
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let chosen = with(&["claude_cli", "codex_local", "cursor", "copilot", "zed"]);
            let (parts, acts, words) = card(&chosen, &doing(|_| {}))?;
            assert_eq!(parts, ["accounts", "pill", "pill 0", "pill 1", "air", "shown"]);
            assert!(acts[0] == Act::Ai(Ask::Accounts) && words.iter().any(|w| w.starts_with("Claude, Codex")));
            let all: Vec<&Settings> = acts.iter().filter_map(|act| if let Act::Become(to) = act { Some(to) } else { None }).collect();
            // A tile for each, that takes it off the pill; the fifth, with the pill full, changes nothing. Then the looks.
            assert_eq!(all.len(), 5 + 4 + 1);
            assert!(all[0].ai_panel == [Ai::CLAUDE] && all[1].ai_panel == [Ai::CODEX] && *all[4] == chosen);
            assert_eq!((all[6].ai_look, all[8].ai_shows), (ValueLook::Rings, AiShows::Left));
            assert!(all[9].ai_pace && !chosen.ai_pace);
            // Off, that is all that takes a click. With one there is nothing to choose, and with none one starts there.
            assert!(card(&Settings { widgets: Vec::new(), ..chosen }, &doing(|_| {}))?.1 == [Act::Ai(Ask::Accounts)]);
            assert_eq!(card(&with(&["zed"]), &doing(|_| {}))?.0, ["accounts", "shown"]);
            assert!(card(&with(&[]), &doing(|_| {}))?.2.iter().any(|w| w == connect()));
            // However many, their names have room.
            card(&Settings { ai_providers: Ai::all().collect(), ..with(&[]) }, &doing(|_| {}))?;
        }
        Ok(())
    }

    #[test]
    fn the_ai_card_says_why_there_is_nothing_on_the_bar() {
        let says = |ids: &[&str], out: fn(Ai) -> bool| lacks(Widget::Ai, &with(ids), out).is_some();
        assert_eq!([says(&["claude_cli"], |_| false), says(&[], |_| false), says(&["claude_cli", "zed"], |ai| ai == Ai::CLAUDE), says(&["zed"], |_| true)], [false, true, false, true]);
    }

    #[test]
    fn a_value_of_the_load_comes_and_goes_in_its_place() {
        let some = click(&click(&Settings { load_values: vec![Load::Vram], ..Settings::default() }, 2), 1);
        assert_eq!(some.load_values, [Load::Cpu, Load::Ram, Load::Vram]);
        assert_eq!(click(&some, 2).load_values, [Load::Cpu, Load::Vram]);
        // Every value has its tile, and from the last up they still end in their order.
        let (none, tiles) = (Settings { load_values: Vec::new(), ..Settings::default() }, values().len());
        let all = (0..tiles).rev().fold(none, |chosen, n| click(&chosen, 1 + n));
        assert_eq!(all.load_values, Load::ALL.map(|l| l.0));
        // The network is one, both ways of it; and one way alone, which only the file can say, goes with it.
        assert_eq!(click(&all, tiles).load_values, [Load::Cpu, Load::Ram, Load::Gpu, Load::Vram, Load::Disk]);
        assert!(click(&Settings { load_values: vec![Load::Up], ..Settings::default() }, tiles).load_values.is_empty());
        // With the disk on, which drives it is comes after them: Windows' or all.
        assert_eq!([1, 2].map(|n| click(&all, tiles + n).load_disks), [LoadDisks::Windows, LoadDisks::All]);
        assert_eq!(click(&click(&all, tiles + 2), tiles + 1).load_disks, LoadDisks::Windows);
    }

    /// Each value that is on has a button of its own, over its tile, that takes it off the bar and back; the last there has none.
    #[test]
    fn a_value_leaves_the_bar_and_stays_in_the_history() {
        let turns = |chosen: &Settings| -> Vec<Settings> {
            laid(chosen, LOAD, |plan| Ok(plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to.clone()) } else { None }).filter(|to| to.load_panel != chosen.load_panel).collect())).unwrap()
        };
        let all = Settings { load_values: vec![Load::Cpu, Load::Ram, Load::Down, Load::Up], ..Settings::default() };
        let to = turns(&all);
        assert_eq!(to.iter().map(|s| s.load_pill().len()).collect::<Vec<_>>(), [3, 3, 2]);
        let one = &turns(&to[2])[0];
        assert_eq!((one.load_pill(), &one.load_values), (vec![Load::Ram], &all.load_values));
        assert_eq!(turns(one).iter().map(|s| s.load_pill()).collect::<Vec<_>>(), [vec![Load::Cpu, Load::Ram], vec![Load::Ram, Load::Down, Load::Up]]);
        assert!(turns(&Settings { load_history: false, ..all }).is_empty(), "with no history there is nowhere else to see it");
    }

    /// The row of the drives is there only while the disk is, and the card is as much higher.
    #[test]
    fn what_depends_on_the_disk_comes_and_goes_with_it() -> Result<()> {
        for language in [Language::Es, Language::En] {
            crate::lang::choose(language);
            let of = |load_values: &[Load]| card_of(Of::Widget(Widget::Load), &Settings { load_values: load_values.to_vec(), ..Settings::default() }, &doing(|_| {}));
            let ((with, _, _, high), (without, _, _, low)) = (of(&[Load::Disk])?, of(&[Load::Cpu])?);
            assert_eq!((with, high), (["values", "values 0", "values 1", "air", "drives", "shown"].map(String::from).into(), low + ROW));
            assert_eq!(without, ["values", "values 0", "values 1", "air", "shown"]);
        }
        Ok(())
    }

    /// Every option of the peripherals does what it says, in every language, and off it takes no click.
    #[test]
    fn the_peripherals_card_changes_each_of_its_settings() -> Result<()> {
        let chosen = Settings { widgets: vec![Widget::Devices], ..Settings::default() };
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let (parts, acts, ..) = card_of(Of::Widget(Widget::Devices), &chosen, &doing(|_| {}))?;
            assert_eq!(parts, ["kinds", "kinds 0", "kinds 1", "air", "shown"]);
            let to: Vec<Settings> = acts.into_iter().filter_map(|act| if let Act::Become(to) = act { Some(to) } else { None }).collect();
            assert_eq!(to.len(), 5 + 4 + 1 + 3 + 1);
            assert_eq!(to[0].devices_kinds, Kind::ALL.map(|k| k.0)[1..]);
            assert_eq!([5, 6, 7, 8].map(|n| to[n].devices_many), [1, 2, 3, 4]);
            assert!(!to[9].devices_numbers && to[13].devices_only_low);
            assert_eq!([10, 11, 12].map(|n| to[n].devices_low), [10, 20, 30]);
        }
        assert!(card_of(Of::Widget(Widget::Devices), &Settings { widgets: Vec::new(), ..chosen.clone() }, &doing(|_| {}))?.1.is_empty());
        assert!(lacks(Widget::Devices, &Settings { devices_kinds: Vec::new(), ..chosen }, |_| false).is_some());
        Ok(())
    }

    #[test]
    fn the_calls_card_has_the_time_always_or_not() -> Result<()> {
        let chosen = Settings { widgets: vec![Widget::Talk], ..Settings::default() };
        let (parts, acts, ..) = card_of(Of::Widget(Widget::Talk), &chosen, &doing(|_| {}))?;
        assert_eq!(parts, ["shown", "hint"]);
        assert!(!chosen.talk_time && matches!(&acts[..], [Act::Become(to)] if to.talk_time));
        assert!(card_of(Of::Widget(Widget::Talk), &Settings { widgets: Vec::new(), ..chosen }, &doing(|_| {}))?.1.is_empty());
        Ok(())
    }

    /// How the values are told: the load has one way more than the plans.
    #[test]
    fn the_load_can_be_told_with_charts_and_the_plans_not() -> Result<()> {
        let looks = |widget, look: fn(&Settings) -> ValueLook| -> Result<bool> {
            let (_, acts, ..) = card_of(Of::Widget(widget), &Settings { widgets: vec![widget], ..Settings::default() }, &doing(|_| {}))?;
            Ok(acts.iter().any(|act| matches!(act, Act::Become(to) if look(to) == ValueLook::Charts)))
        };
        assert!(looks(Widget::Load, |s| s.load_look)? && !looks(Widget::Ai, |s| s.ai_look)?);
        Ok(())
    }
}
