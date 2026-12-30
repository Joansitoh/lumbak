//! What a button with only its sign is for, in words, and where it is: in the quick settings with their subviews, at the
//! head of the tray's drawer, and at the foot of our Start menu. (The big player's and the notifications' are `Bar::said_of`'s.)
use crate::bar::main_pill::home::Spot;
use crate::bar::quick::mail::Act;
use crate::bar::start::Pick;
use crate::bar::start::Touch;
use crate::bar::*;
use crate::feeds::desk::Does as Note;
use crate::feeds::plan::Does as Plan;
use lumbak_core::mail::Change;
use lumbak_platform::power::Action;

impl Bar {
    /// The same thing wherever on it the pointer is: how far along a button it is says nothing.
    pub fn tip_of(hit: Hit) -> Hit {
        if let Hit::Quick(spot, _) = hit { Hit::Quick(spot, 0.0) } else { hit }
    }

    /// The day of a month that is, wherever that month is.
    pub fn day_of(on: Hit) -> Option<lumbak_core::month::Date> {
        if let Hit::Quick(Spot::Plan(Plan::Day(day)), _) | Hit::Home(Spot::Plan(Plan::Day(day))) = on { Some(day) } else { None }
    }

    pub fn sign_says(&self, on: Hit) -> Option<&'static str> {
        let say = crate::say::<&'static str>;
        let leaves = |leaving| if leaving { say("Cancel", "Cancelar") } else { say("Power", "Inicio/Apagado") };
        self.sign_at(on)?;
        Some(match on {
            Hit::Home(Spot::Daily) => if self.daily() { say("Close the day", "Cerrar el día") } else { say("Add something", "Añadir algo") },
            Hit::Quick(spot, _) | Hit::Home(spot @ Spot::Plan(_)) => match spot {
                Spot::Edit(true) => say("Edit quick settings", "Editar los ajustes rápidos"),
                Spot::Settings => say("lumbak settings", "Ajustes de lumbak"),
                Spot::Lock => say("Lock", "Bloquear"),
                Spot::Leaving => leaves(self.quick.spots.iter().any(|(_, spot)| matches!(spot, Spot::Leave(_)))),
                Spot::Mute | Spot::Hush(_) => say("Mute", "Silenciar"),
                Spot::Back => say("Back", "Atrás"),
                Spot::Head(widget) => return Self::panel_button_says(widget::button_of(widget).0),
                Spot::Vault(act) => return act.called(),
                Spot::Mail(act) => match act {
                    Act::Boxes => say("Mailboxes", "Buzones"),
                    Act::Again => say("Refresh", "Actualizar"),
                    Act::Step(true) => say("Next message", "Mensaje siguiente"),
                    Act::Step(false) => say("Previous message", "Mensaje anterior"),
                    Act::Change(Change::Seen(true)) => say("Mark as read", "Marcar como leído"),
                    Act::Change(Change::Seen(false)) => say("Mark as unread", "Marcar como no leído"),
                    Act::Change(Change::Archive) => say("Archive", "Archivar"),
                    Act::Change(Change::Bin) => say("Delete", "Eliminar"),
                    Act::Bin(_) => say("Remove", "Quitar"),
                    _ => return None,
                },
                Spot::Desk(Note::Add) => say("New note", "Nota nueva"),
                Spot::Plan(Plan::Add) => say("Add", "Añadir"),
                Spot::Plan(Plan::Bell) => say("Remind me", "Recordármelo"),
                Spot::Plan(Plan::Drop(_)) => say("Delete", "Eliminar"),
                _ => return None,
            },
            // (Windows 7's is a link, which says so itself.)
            Hit::Choose(on) if !self.aero() => if on { say("Choose which are hidden", "Elegir cuáles se ocultan") } else { say("Done", "Listo") },
            Hit::Found(Some(pick)) => match pick {
                Pick::All if self.start.as_ref()?.all_show() => say("Back", "Atrás"),
                Pick::All => say("All apps", "Todas las aplicaciones"),
                Pick::Grid(Touch::Edit) => say("Edit the menu", "Editar el menú"),
                Pick::Power(Action::Lock) => say("Lock", "Bloquear"),
                Pick::Leaving => leaves(self.start.as_ref()?.leaving()),
                _ => return None,
            },
            _ => return None,
        })
    }

    /// The button at the head of a widget's panel.
    pub fn panel_button_says(on: Hit) -> Option<&'static str> {
        Some(match on {
            Hit::Tasks => crate::say("Task Manager", "Administrador de tareas"),
            Hit::Again => crate::say("Refresh", "Actualizar"),
            Hit::Bluetooth => crate::say("Bluetooth & devices settings", "Configuración de Bluetooth y dispositivos"),
            _ => return None,
        })
    }

    /// Where it is, in the screen's window. None: it isn't there now.
    pub(in crate::bar) fn sign_at(&self, on: Hit) -> Option<Shape> {
        let (at, from) = match on {
            Hit::Quick(spot, _) if self.open == Some(Panel::Quick) => {
                let panel = self.panel_at(Panel::Quick);
                (self.quick.spots.iter().find(|(_, of)| *of == spot)?.0, (panel.x, panel.y))
            }
            Hit::Home(spot @ (Spot::Plan(_) | Spot::Daily)) => return self.home_spot(spot),
            Hit::Choose(_) => return self.drawer_box(on),
            Hit::Found(Some(pick)) => {
                let glass = self.start_at()?;
                (self.start.as_ref()?.door(pick)?, (glass.x, glass.y + glass.h))
            }
            _ => return None,
        };
        Some(Shape { x: from.0 + at.x, y: from.1 + at.y, ..at })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_says_what_it_is_for_wherever_on_it_the_pointer_is() {
        assert!(Bar::tip_of(Hit::Quick(Spot::Lock, 0.7)) == Bar::tip_of(Hit::Quick(Spot::Lock, 0.2)));
        assert!(Bar::tip_of(Hit::Clock) == Hit::Clock);
    }
}
