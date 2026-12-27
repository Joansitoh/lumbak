//! The theme of the status panel, at the head of its card: a small picture of each to choose from, its colour and how dark it is.
use super::widgets::Part;
use super::*;
use crate::bar::quick::style::picture;
use lumbak_core::theme;

/// How many go side by side, and how high a picture is for each px of its width.
const ACROSS: usize = 5;
const HIGH: f32 = 1.32;

impl<'a> Plan<'a> {
    pub(super) fn theme_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings, picks: Option<Hue>) -> Result<()> {
        let say = crate::say::<&'static str>;
        self.under(parts, "themes", |plan| {
            plan.rule(w);
            let (name, pad) = (say("Theme", "Tema"), plan.px(18.0));
            plan.word(Pen::Small, name, pad, plan.px(20.0), f32::MAX)?;
            plan.name(name, "", 0.0, plan.px(40.0));
            let end = plan.themes((pad, plan.px(36.0), w - 2.0 * pad), chosen)?;
            Ok(end + plan.px(16.0))
        })?;
        self.under(parts, "theme colors", |plan| {
            let colours = icons::quick_tints(chosen, picks == Some(Hue::Quick));
            let rows = [
                (say("Color", "Color"), say("The first is the theme's own.", "El primero es el del propio tema."), Control::Swatches(&colours), true),
                (say("Darkness", "Oscuridad"), say("At 100 %, the panel is black.", "Al 100 % el panel es negro."), Control::Slider(Dial::Black, chosen.quick_black), true),
            ];
            plan.lines(0.0, 0.0, w, &rows, true)
        })?;
        self.under(parts, "theme end", |plan| {
            plan.rule(w);
            plan.word(Pen::Small, say("What it shows", "Qué muestra"), plan.px(18.0), plan.px(22.0), f32::MAX)?;
            Ok(plan.px(36.0))
        })
    }

    /// A picture of each, with its name under it on the plate that goes to the one chosen. Where they end.
    fn themes(&mut self, (x, y, wide): (f32, f32, f32), chosen: &Settings) -> Result<f32> {
        let spanish = crate::lang::spanish();
        let (gap, under) = (self.px(12.0), (self.px(8.0), self.px(26.0)));
        let w = ((wide - gap * (ACROSS - 1) as f32) / ACROSS as f32).floor();
        let (pic, all) = ((w * HIGH).round(), theme::all());
        let step = pic + under.0 + under.1 + self.px(14.0);
        for (n, theme) in all.iter().enumerate() {
            let (x, y) = (x + (n % ACROSS) as f32 * (w + gap), y + (n / ACROSS) as f32 * step);
            let at = Shape { x, y, w, h: pic, r: 0.0 };
            self.fills.extend(picture(theme, (chosen.quick_accent, chosen.quick_black), accent::rgb(), at));
            let (name, about) = (theme.name[spanish as usize].as_str(), theme.about[spanish as usize].as_str());
            self.name(name, about, y, y + pic);
            let plate = Shape { x, y: y + pic + under.0, w, h: under.1, r: under.1 / 2.0 };
            if theme.id == chosen.quick_theme {
                self.moving.push(Moving { at: plate, opacity: 1.0, knob: false });
            }
            let (long, room) = (self.wide(Pen::Face, name)?, w - self.px(12.0));
            self.word(Pen::Face, name, x + ((w - long.min(room)) / 2.0).round(), plate.y + under.1 / 2.0, room)?;
            let whole = Shape { h: pic + under.0 + under.1, r: self.px(12.0), ..at };
            self.tips.push((whole, about.to_string()));
            self.spots.push((whole, Act::Become(Settings { quick_theme: theme.id, ..chosen.clone() })));
        }
        Ok(y + all.len().div_ceil(ACROSS) as f32 * step - self.px(14.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every picture stays in its place, and every name in its plate.
    #[test]
    fn every_theme_can_be_chosen_by_its_picture() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = widgets::letters(&painter);
        for scale in [1.0, 1.5] {
            let (chosen, w) = (Settings::default(), 700.0 * scale);
            let mut plan = Plan::new(&texts, scale);
            plan.themes((0.0, 0.0, w), &chosen)?;
            let room = plan.spots[0].0.w - plan.px(12.0);
            for theme in theme::all() {
                for name in &theme.name {
                    assert!(plan.wide(Pen::Face, name)? <= room, "{name}");
                }
            }
            assert_eq!((plan.spots.len(), plan.moving.len()), (theme::all().len(), 1));
            for (theme, (at, _)) in theme::all().iter().zip(&plan.spots) {
                let shapes = picture(theme, (chosen.quick_accent, 0), [255; 3], Shape { h: (at.w * HIGH).round(), ..*at });
                assert!(shapes.len() > 12, "{}", theme.id);
                for (s, _) in shapes {
                    assert!(s.x >= at.x - 0.5 && s.y >= at.y - 0.5 && s.x + s.w <= at.x + at.w + 0.5 && s.y + s.h <= at.y + at.w * HIGH + 1.0, "{}: {s:?} in {at:?}", theme.id);
                }
            }
        }
        Ok(())
    }
}
