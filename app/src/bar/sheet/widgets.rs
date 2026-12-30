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
mod card;
mod doing;
mod hears;
mod options;
mod pieces;
mod thinks;
pub(super) use accounts::to_connect;
pub(super) use thinks::Mind;
pub(in crate::bar) use doing::Doing;
pub(in crate::bar::sheet) use card::{Card, Laid, Part};
use pieces::{BAR, Tile};
pub(in crate::bar::sheet) use pieces::BOX;
use options::{looks, shown_as};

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

/// What the way to the accounts says where there are none.
pub(in crate::bar) fn connect() -> &'static str { crate::say("Connect an AI", "Conectar una IA") }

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

/// The window's own letters, for the tests of what fits.
#[cfg(test)]
pub(super) fn letters(painter: &Painter) -> [Text; 7] {
    [(19.0, 600), (13.0, 600), (12.5, 400), (GLYPH, 400), (11.5, 600), (13.0, 600), (12.5, 400)].map(|(size, weight)| Text::new(painter, size, weight, WHITE).unwrap())
}

#[cfg(test)]
mod tests;
