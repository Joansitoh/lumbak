//! The Alt + Tab page's preview (ui/settings/alttab.slint): the switcher's own panel, laid out by
//! the switcher itself with made-up windows, smaller than on screen. The page's rows are bound to
//! the settings by key (Cfg).
use super::cfg::Store;
use super::preview::swatch_tile;
use crate::popups::switcher::{self, Kind};
use crate::ui::{SettingsUi, SwitchItem, Tabs};
use slint::{ComponentHandle, ModelRc, VecModel};

/// Title and app (en, es), and shape of the made-up windows.
const WINDOWS: [((&str, &str), (&str, &str), f32); 6] = [
    (("Trip to Lisbon", "Viaje a Lisboa"), ("Browser", "Navegador"), 1.7),
    (("Weekly report", "Informe semanal"), ("Documents", "Documentos"), 1.45),
    (("Beach photos", "Fotos de la playa"), ("Photos", "Fotos"), 1.6),
    (("Shopping list", "Lista de la compra"), ("Notes", "Notas"), 0.8),
    (("Road trip mix", "Música para el viaje"), ("Music", "Música"), 1.5),
    (("Downloads", "Descargas"), ("Files", "Archivos"), 1.5),
];

/// The preview's room (logical px; its width is the page's).
const HEIGHT: f32 = 262.0;

/// The made-up windows laid out in `room`.
pub(super) fn made_up(kind: Kind, px: f32, room: (f32, f32), find: bool, keys: bool, t: impl Fn(&'static str, &'static str) -> &'static str) -> (switcher::Lay, Vec<SwitchItem>) {
    let icon = kind.icon(px).round() as u32;
    let n = if kind == Kind::List { 4 } else { WINDOWS.len() };
    let windows: Vec<_> = (0..n).map(|i| (t(WINDOWS[i].0.0, WINDOWS[i].0.1), t(WINDOWS[i].1.0, WINDOWS[i].1.1), WINDOWS[i].2, swatch_tile(i as i32 % 5, icon))).collect();
    switcher::sample(kind, px, &windows, room, find, keys)
}

pub fn bind(ui: &SettingsUi, store: &Store) {
    let refresh = {
        let (ui, store) = (ui.as_weak(), store.clone());
        move || {
            let Some(ui) = ui.upgrade() else { return };
            let (s, g) = (store.current(), ui.global::<Tabs>());
            let kind = Kind::of(&s);
            let px = kind.px(&s) * if kind == Kind::Thumbs { 0.42 } else { 0.62 };
            let t = crate::lang::tr(crate::lang::is_es(&s.lang));
            let (lay, items) = made_up(kind, px, (g.get_room().max(300.0), HEIGHT), s.alt_tab_search, s.alt_tab_keys, t);
            let over = if s.alt_tab_same { crate::keyhook::over_tab() } else { String::new() };
            g.set_keys(ModelRc::new(VecModel::from(if s.alt_tab_keys { switcher::keys(&lay, &over, t) } else { Vec::new() })));
            g.set_items(ModelRc::new(VecModel::from(items)));
            g.set_kind(kind as i32);
            g.set_w(lay.w);
            g.set_h(lay.h);
            g.set_icon_px(kind.icon(px));
            let b = lay.big.unwrap_or_default();
            (g.set_bx(b[0]), g.set_by(b[1]), g.set_bw(b[2]), g.set_bh(b[3]));
        }
    };
    refresh();
    ui.global::<Tabs>().on_resized(refresh.clone());
    store.watch(refresh);
}
