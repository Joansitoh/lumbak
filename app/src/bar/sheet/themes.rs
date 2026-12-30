//! The theme of the status panel, at the head of its card: which there is and the way to the panel, where they are chosen; and its
//! color, which here can be any.
use super::widgets::Part;
use super::*;
use lumbak_core::theme;

impl<'a> Plan<'a> {
    pub(super) fn theme_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings, picks: Option<Hue>) -> Result<()> {
        let say = crate::say::<&'static str>;
        // (In macOS' look it is that system's own.)
        if chosen.look != settings::Look::Macos {
        self.under(parts, "themes", |plan| {
            plan.rule(w);
            let colours = icons::quick_tints(chosen, picks == Some(Hue::Quick));
            let is = &theme::named(chosen.quick_theme).name[crate::lang::spanish() as usize];
            let about = crate::say(format!("{is}. Also in the panel, with its pencil."), format!("{is}. También en el propio panel, con el lápiz."));
            let rows = [
                (say("Theme", "Tema"), about.as_str(), Control::Button(say("Choose", "Elegir"), Some(Act::Themes)), true),
                (say("Color", "Color"), say("The first is the theme's own.", "El primero es el del propio tema."), Control::Swatches(&colours), true),
            ];
            plan.lines(0.0, 0.0, w, &rows, true)
        })?;
        }
        self.under(parts, "theme end", |plan| {
            plan.rule(w);
            plan.word(Pen::Small, say("What it shows", "Qué muestra"), plan.px(18.0), plan.px(22.0), f32::MAX)?;
            Ok(plan.px(36.0))
        })
    }
}
