//! The Templates page's own (ui/settings/themes.slint): the full templates
//! (lumbak-core's presets `THEMES`), each card drawn from the settings it would give over the ones
//! now (before any peek); the eye, held, puts one on the bar and lets go of it on release (or when
//! the window loses the focus); Apply keeps it, saves what it replaced as "Before the last change"
//! (General › Your setups) and keeps it here for Undo; the gaming cards' colour picked. A new
//! widget's options are its type's defaults (options.json) under the template's.
use super::cfg::Store;
use super::preview::Previewer;
use crate::popups::quick::kit;
use crate::ui::{PreviewLook, SettingsUi, ThemeCard, Themes};
use crate::widgets::schemas;
use lumbak_core::backup::{self, PREVIOUS};
use lumbak_core::presets::{self, THEMES, Theme};
use lumbak_core::settings::{Place, Settings};
use serde_json::{Value, json};
use slint::{Color, ComponentHandle, Model, ModelRc, VecModel, Weak};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The page's sections, as its tabs: the Windows natives, one for each use, the gaming ones.
fn section(th: &Theme) -> usize {
    if th.native {
        0
    } else if th.gaming {
        2
    } else {
        1
    }
}

#[derive(Clone)]
pub struct ThemesPage {
    ui: Weak<SettingsUi>,
    store: Store,
    preview: Previewer,
    lists: [Rc<VecModel<ThemeCard>>; 3],
    /// The colour picked on each card that offers them (none yet: its first).
    picked: Rc<RefCell<HashMap<&'static str, String>>>,
    /// On the bar while its eye is held: its id, and the settings to go back to.
    peeking: Rc<RefCell<Option<(&'static str, Settings)>>>,
    /// The one applied last and the settings before it, for Undo (kept until undone).
    done: Rc<RefCell<Option<(&'static str, Settings)>>>,
}

impl ThemesPage {
    pub fn new(ui: &SettingsUi, store: &Store, preview: &Previewer) -> Self {
        let p = ThemesPage {
            ui: ui.as_weak(),
            store: store.clone(),
            preview: preview.clone(),
            lists: Default::default(),
            picked: Default::default(),
            peeking: Default::default(),
            done: Default::default(),
        };
        let t = ui.global::<Themes>();
        t.set_natives(ModelRc::from(p.lists[0].clone()));
        t.set_uses(ModelRc::from(p.lists[1].clone()));
        t.set_gaming(ModelRc::from(p.lists[2].clone()));
        let me = p.clone();
        t.on_peek(move |id| me.peek(&id));
        let me = p.clone();
        t.on_unpeek(move || me.unpeek());
        let me = p.clone();
        t.on_apply(move |id| me.apply(&id));
        let me = p.clone();
        t.on_undo(move || me.undo());
        let me = p.clone();
        t.on_pick(move |id, i| {
            let Some(th) = presets::theme(&id) else { return };
            if let Some(c) = usize::try_from(i).ok().and_then(|i| th.colors.get(i)) {
                me.picked.borrow_mut().insert(th.id, (*c).to_owned());
                me.refresh();
            }
        });
        let me = p.clone();
        t.on_other(move |id, c| {
            let Some(th) = presets::theme(&id) else { return };
            me.picked.borrow_mut().insert(th.id, kit::hex(c));
            me.refresh();
        });
        p.refresh();
        p
    }

    /// The cards again: over the settings now, or those before the peek while one is on the bar.
    pub fn refresh(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let base = self.peeking.borrow().as_ref().map_or_else(|| self.store.current(), |(_, s)| s.clone());
        let mut cards: [Vec<ThemeCard>; 3] = Default::default();
        for th in THEMES.iter() {
            let color = self.color(th);
            let s = presets::apply_theme(&base, th, color.as_deref(), &defaults);
            cards[section(th)].push(card(th, &s, color.as_deref(), self.preview.look(&s)));
        }
        for (model, cards) in self.lists.iter().zip(cards) {
            if model.row_count() != cards.len() {
                model.set_vec(cards);
            } else {
                for (i, c) in cards.into_iter().enumerate() {
                    model.set_row_data(i, c);
                }
            }
        }
        let t = ui.global::<Themes>();
        t.set_peeking(self.peeking.borrow().as_ref().map_or("", |(id, _)| *id).into());
        t.set_applied(self.done.borrow().as_ref().map_or("", |(id, _)| *id).into());
    }

    /// The colour `th`'s card uses: the one picked, else its first (None: it offers none).
    fn color(&self, th: &Theme) -> Option<String> {
        self.picked.borrow().get(th.id).cloned().or_else(|| th.colors.first().map(|c| (*c).to_owned()))
    }

    /// Template `id` on the bar while its eye is held.
    fn peek(&self, id: &str) {
        let Some(th) = presets::theme(id) else { return };
        if self.peeking.borrow().is_some() {
            return;
        }
        let before = self.store.current();
        let s = presets::apply_theme(&before, th, self.color(th).as_deref(), &defaults);
        *self.peeking.borrow_mut() = Some((th.id, before));
        self.store.replace(s);
        self.refresh();
    }

    /// The eye let go (or the window left): the bar as it was.
    pub fn unpeek(&self) {
        let peeked = self.peeking.borrow_mut().take();
        if let Some((_, before)) = peeked {
            self.store.replace(before);
            self.refresh();
        }
    }

    /// Template `id` kept; what it replaces saved as "Before the last change" and kept for Undo.
    fn apply(&self, id: &str) {
        self.unpeek();
        let Some(th) = presets::theme(id) else { return };
        let before = self.store.current();
        // The setup on disk is the one being replaced.
        self.store.flush(true);
        if let Err(e) = backup::save(PREVIOUS, None) {
            eprintln!("settings: couldn't keep the previous setup: {e}");
        }
        self.store.replace(presets::apply_theme(&before, th, self.color(th).as_deref(), &defaults));
        *self.done.borrow_mut() = Some((th.id, before));
        self.refresh();
    }

    /// Back to the settings before the last template applied.
    fn undo(&self) {
        let done = self.done.borrow_mut().take();
        if let Some((_, s)) = done {
            self.store.replace(s);
        }
        self.refresh();
    }
}

/// A widget type's default options: its options.json read over nothing (the welcome's too).
pub(super) fn defaults(kind: &str) -> Value {
    let schema = match kind {
        "agenda" => schemas::agenda(),
        "ai" => schemas::ai(),
        "awake" => schemas::awake(),
        "clipboard" => schemas::clipboard(),
        "clock" => schemas::clock(),
        "command" => schemas::command(),
        "desktop" => schemas::desktop(),
        "display" => schemas::display(),
        "media" => schemas::media(),
        "peripherals" => schemas::peripherals(),
        "privacy" => schemas::privacy(),
        "system" => schemas::system(),
        "weather" => schemas::weather(),
        k => match schemas::hosted(k) {
            Some(s) => s,
            None => return json!({}),
        },
    };
    schema.read(&Value::Null).to_value()
}

/// Template `th`'s card from the settings `s` it gives (`pv`: their preview), its colour `color`.
fn card(th: &Theme, s: &Settings, color: Option<&str>, pv: PreviewLook) -> ThemeCard {
    let colors: Vec<Color> = th.colors.iter().filter_map(|c| kit::parse_hex(c)).collect();
    let color_at = color.and_then(|c| th.colors.iter().position(|x| x.eq_ignore_ascii_case(c))).map_or(-1, |i| i as i32);
    ThemeCard {
        id: th.id.into(),
        colors: ModelRc::new(VecModel::from(colors)),
        color_at,
        accent: kit::parse_hex(&s.accent).unwrap_or_default(),
        pv,
        floating: s.floating,
        full_width: s.full_width,
        split_start: s.split_start,
        split_tray: s.split_tray,
        magnify: s.magnify,
        neon: s.glass.neon,
        widgets: s.widgets.iter().any(|w| w.place != Place::Tray),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pv(s: &Settings) -> PreviewLook {
        super::super::preview::look(s, Default::default())
    }

    #[test]
    fn sections_and_cards() {
        let counts = [0, 1, 2].map(|i| THEMES.iter().filter(|t| section(t) == i).count());
        assert_eq!(counts, [4, 3, 4]);
        let fresh = lumbak_core::settings::parse(None);
        let neon = presets::theme("neon").unwrap();
        let s = presets::apply_theme(&fresh, neon, Some("#123456"), &defaults);
        let c = card(neon, &s, Some("#123456"), pv(&s));
        // Another colour than its own: none of its dots is picked; the accent is that colour.
        assert_eq!((c.color_at, c.colors.row_count()), (-1, neon.colors.len()));
        assert_eq!(kit::hex(c.accent), "#123456");
        let s = presets::apply_theme(&fresh, neon, None, &defaults);
        let c = card(neon, &s, Some(neon.colors[2]), pv(&s));
        assert_eq!(c.color_at, 2);
        assert!(c.widgets && c.neon > 0.0 && c.floating && c.pv.neon > 0.0);
        // A native one draws its Windows' bar: Windows 7's framed buttons and its tray.
        let w7 = presets::theme("win7").unwrap();
        let s = presets::apply_theme(&fresh, w7, None, &defaults);
        let c = card(w7, &s, None, pv(&s));
        assert!(c.pv.framed && !c.floating);
        assert_eq!(c.pv.tray_style.as_str(), "win7");
    }

    #[test]
    fn new_widgets_get_their_types_defaults() {
        // The template's options over the type's: the music widget keeps its other defaults.
        let s = presets::apply_theme(&lumbak_core::settings::parse(None), presets::theme("neon").unwrap(), None, &defaults);
        let music = s.widgets.iter().find(|w| w.id == "media-neon").unwrap();
        let all = defaults("media");
        let keys = all.as_object().unwrap();
        assert!(!keys.is_empty() && keys.keys().all(|k| music.opts.get(k).is_some()));
        assert_eq!(defaults("nope"), json!({}));
    }
}
