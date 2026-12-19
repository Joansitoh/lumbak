//! lumbak's own Start menu, drawn by us, in one of three layouts (`startMenu`):
//! - "classic": Windows 7's. A white pane: pinned programs, frequent ones, "All Programs" (the
//!   Start Menu folders, expanding in place), search results under "Programs (N)" while typing;
//!   the search line under it. On the glass to its right: the user's picture over the top edge
//!   (a hovered place's icon instead), places, shut down and its submenu. The keyboard walks both
//!   columns (Right / Left between them).
//! - "grid": a centred panel in Windows 11's two-column look: the user, the search and power on
//!   top; every app A–Z under its letter on the left (the search's results there while typing);
//!   on the right a panel of pinned apps (then the most used) and a row of folders under them.
//! - "full": the whole monitor but the dock, darkened; search, a big grid, user and power top right.
//! - "win10" (`Kind::Tiles`): Windows 10's: an icon rail (user, documents, pictures, settings, power),
//!   the A–Z list under letter headings, and groups of medium tiles (pins, most used) on the right.
//! - "win8" (`Kind::Win8`): Windows 8.1's Start screen, over the whole monitor, the bar too (the
//!   pointer at the bar's edge brings the bar up over it, as 8.1 Update does): the title, the
//!   user, power and search on top, groups of tiles in 4 sizes (pins, most used), each in its
//!   icon's colour, that scroll sideways (the wheel), and under the round arrow the Apps view:
//!   every app in columns, by name or most used, typing searches it. The tiles' sizes are
//!   `DockState::start_tile_sizes`.
//!
//! Same life as the context menu (menu.rs): one `Layered` window made on open and dropped on close
//! (the full one is monitor-sized: nothing of it outlives the close); it takes the focus, so it gets
//! the keyboard and `Msg::Deactivate` (a click anywhere else, Alt+Tab...) closes it. The app list is
//! the shell's Apps folder, re-read on a worker thread at each open (classic: its pins, frequent
//! programs, folders and the user's picture too); the last ones show meanwhile.
//! Every layout is the same code: a list of cells `cols` wide (classic: 1), fixed cell sizes,
//! icons asked only for the cells on screen.
//! The search is a real Slint `TextInput` (caret, selection, clipboard, Ctrl+A / Backspace / Home...
//! are Slint's): the window forwards the pointer and the keys to it (`Layered::key` / `text`), and
//! `msg` reads the text back after each event. Right click on an app asks app.rs for its context
//! menu (`menu::start_app_items`); while that menu has the focus this window doesn't close.
//! Grid and full fade out on close (`dying`); classic closes at once.
// ponytail: typing is plain WM_CHAR: no IME composition, surrogate pairs (emoji) dropped.
use crate::apps::Apps;
use crate::platform::{self, Button, Layered, Msg, resample};
use crate::popups::menu::{self, icon};
use crate::ui::{StartPlace, StartRow, StartTile, StartUi};
use lumbak_core::settings::{Position, Settings};
use lumbak_core::shell::apps as core;
use lumbak_core::shell::appsearch::{Index, Picks, STRONG, fold};
use lumbak_core::shell::winsettings::{self, Catalog, Setting};
use lumbak_core::shell::{applook, crawl, finder};
use lumbak_core::shell::startdata::{self, Node, Prog};
use std::rc::Rc;
use slint::{ComponentHandle, Image, Model, ModelRc, SharedString, VecModel};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_UP};

/* ---------------- layout (logical px, box coords) ---------------- */

/// Transparent margin around the box, for its shadow (not on the full one).
const PAD: f32 = 14.0;

/* Classic (Windows 7). Metrics after Open-Shell's Win7Aero skin (Src/Skins/Win7Aero7/
SkinDescription.txt, MIT; values only), at 96 DPI with Segoe UI 9 pt (12 px, ~16 px a line). */
const BOX_W: f32 = 412.0;
const BOX_H: f32 = 535.0;
/// The white pane: x, y, width, height. Under it, on the glass: the search line, shut down.
const PANE: [f32; 4] = [6.0, 6.0, 250.0, BOX_H - 48.0];
/// Main_padding=10,10,3,8: the list 10 px in from the box's left and top, 8 px left under it.
const LIST_X: f32 = 10.0; // start.slint draws "All Programs" there too
const LIST_Y: f32 = 10.0;
const CELL_W: f32 = 238.0;
/// Home rows (Main_large_icons=1): 32 px icons 3 px in, 38 tall; the name 1 px past (Main_text_padding=1,3,8,4).
const ROW_H: f32 = 38.0;
const ROWS: usize = 11;
/// All Programs and search results: 16 px icons 2 px in (Programs_icon_padding=2,2,2,2), 20 tall.
const TREE_H: f32 = 20.0;
const TREE_ROWS: usize = 22;
/// "All Programs" / "Back" / "See more results": 26 tall (Programs_button_text_padding=1,5,8,5),
/// 4 px over the pane's bottom; its line 4 px over it.
const MORE_H: f32 = 26.0;
const MORE_Y: f32 = PANE[1] + PANE[3] - 4.0 - MORE_H;
const RIGHT_X: f32 = PANE[0] + PANE[2];
/// The user's picture frame: Windows 7's is 56 square, a 4 px glass edge around the 48 px
/// picture, standing 26 px over the box's top edge.
const FRAME: [f32; 2] = [RIGHT_X + (BOX_W - RIGHT_X - 56.0) / 2.0, -26.0];
/// Main2_padding=3,10,4,8; rows 30 tall (Main2_text_padding=1,7,8,7).
const PLACE_X: f32 = RIGHT_X + 3.0;
const PLACE_W: f32 = BOX_W - 4.0 - PLACE_X;
const PLACES_Y: f32 = 52.0;
const PLACE_H: f32 = 30.0;
/// Places from these on sit 10 px lower, past a line (Windows 7's groups: you; libraries |
/// Computer | settings).
const PLACE_SEPS: [usize; 2] = [4, 5];
/// The search line and shut down's split button, 24 tall, Main_padding's 8 px off the bottom.
const SHUT_X: f32 = RIGHT_X + 10.0;
const SHUT_Y: f32 = BOX_H - 8.0 - 24.0;
/// The arrow segment: Shutdown_arrow_padding=7,9 around a 5 px arrow.
const ARROW_W: f32 = 21.0;
/// The arrow's submenu (white, WHITE_SUBMENUS=1), over the button, right-aligned with it: rows
/// 22 tall 3 px in, a 7 px line after the third (Windows 7's: Lock | Restart).
const SUB_W: f32 = 160.0;
const SUB_ROW: f32 = 22.0;
const SUB_SEP: usize = 3;

/// The power row: 5 buttons 32 wide, 34 apart.
const POWER_W: f32 = 4.0 * 34.0 + 32.0;
/* Windows 10 (`Kind::Tiles`). Measured on a 150 % capture (docs/win10-research/MEASURED.md): medium
tile 100, gap 4, 48 px rail, 36 px list rows, 24 px icons, group heading + gap 40 between groups.
The box size is a default (the user's real one is resizable): (incierto). */
const T_W: f32 = 648.0;
const T_H: f32 = 600.0;
const T_RAIL: f32 = 48.0;
const T_LIST_X: f32 = T_RAIL;
/// The strip over the list holds the search field (typing searches, as the taskbar's box does).
const T_LIST_Y: f32 = 40.0;
const T_CELL_W: f32 = 272.0;
const T_ROW: f32 = 36.0;
const T_ROWS: usize = ((T_H - T_LIST_Y) / T_ROW) as usize;
const T_TILE: f32 = 100.0;
const T_GAP: f32 = 4.0;
const T_COLS: usize = 3;
const T_X: f32 = 324.0;
/// Top of the first group's heading; its tiles are 36 under it.
const T_Y: f32 = 14.0;
const T_HEAD: f32 = 36.0;
/// Power flyout (Sleep, Shut down, Restart): rows 40 tall, 192 wide, over the power button.
const T_SUB_W: f32 = 192.0;
const T_SUB_ROW: f32 = 40.0;
const TSUB: [(&str, &str, &str, &str); 3] = [
    ("Sleep", "Suspender", "M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z", "sleep"),
    ("Shut down", "Apagar", icon::POWER, "shutdown"),
    ("Restart", "Reiniciar", "M4 12a8 8 0 1 0 2.3-5.6M4 4v4h4", "restart"),
];
/// The rail's launchers under the user (documents, pictures, settings): (en, es, glyph, target).
const RAIL: [(&str, &str, &str, &str); 3] = [
    ("Documents", "Documentos", "M7.5 3H14l5 5v11.5a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 6 19.5v-15A1.5 1.5 0 0 1 7.5 3z M14 3v5h5", "shell:Personal"),
    ("Pictures", "Imágenes", "M5.5 4h13A1.5 1.5 0 0 1 20 5.5v13a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 18.5v-13A1.5 1.5 0 0 1 5.5 4z M4 16l5-5 4 4 2-2 5 5 M14.5 8.5a1 1 0 1 0 2 0a1 1 0 1 0-2 0", "shell:My Pictures"),
    ("Settings", "Configuración", icon::SLIDERS, "ms-settings:"),
];
/// Rail row `k` from the top of the rail group (0 user ... 4 power), 48 tall each, bottom-aligned.
fn rail_y(k: usize) -> f32 {
    T_H - 48.0 * (5 - k) as f32
}

/// Moves `model` (its rows' keys in `keys`) to `new`, keeping each key's row: one that stays
/// changes in place (start.slint glides it to its new place), a new one is added faded out and
/// listed in `reveal` (`Start::frame` fades it in once drawn), one no longer there fades out
/// (`gone`) until `Open::purge` drops it. True if something started fading out. Icons are kept.
fn keep(model: &VecModel<StartTile>, keys: &mut Vec<String>, reveal: &mut Vec<String>, new: Vec<(String, StartTile)>) -> bool {
    let mut new: Vec<Option<(String, StartTile)>> = new.into_iter().map(Some).collect();
    let mut fading = false;
    for (i, k) in keys.iter().enumerate() {
        let old = model.row_data(i).unwrap();
        let row = match new.iter_mut().find(|n| n.as_ref().is_some_and(|n| n.0 == *k)).and_then(Option::take) {
            Some((_, t)) => StartTile { img: old.img.clone(), bg: old.bg, tinted: old.tinted, gone: old.gone && reveal.contains(k), ..t },
            None if old.gone => continue,
            None => {
                fading = true;
                StartTile { gone: true, ..old.clone() }
            }
        };
        if row != old {
            model.set_row_data(i, row);
        }
    }
    for (k, t) in new.into_iter().flatten() {
        reveal.push(k.clone());
        keys.push(k);
        model.push(StartTile { gone: true, ..t });
    }
    fading
}

/// A pinned tile: where and how big (box coords), what it launches.
#[derive(Clone, Debug, PartialEq)]
struct Tile {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    key: String,
    name: String,
}

/// Where a layout's tiles go: the first one's corner, columns, a cell's size, the gap between
/// cells, a group heading's height (the tiles start that far under it), the lowest a tile may reach.
struct TileGeo {
    x: f32,
    y: f32,
    cols: usize,
    w: f32,
    h: f32,
    gap: f32,
    head: f32,
    bottom: f32,
}

const T_GEO: TileGeo = TileGeo { x: T_X, y: T_Y, cols: T_COLS, w: T_TILE, h: T_TILE, gap: T_GAP, head: T_HEAD, bottom: T_H - 8.0 };

/// Tiles in groups: the pins, then the most used ones that aren't pinned; each group under a
/// heading (y, label). Whatever doesn't fit is left out.
// ponytail: no scrolling, resizing, folders or small / wide / large sizes: one size of tile.
fn tile_cells(tg: &TileGeo, pins: &[Prog], freq: &[Prog], pinned: &str, used: &str) -> (Vec<Tile>, Vec<(f32, String)>) {
    let rest: Vec<&Prog> = freq.iter().filter(|f| !pins.iter().any(|p| p.key.eq_ignore_ascii_case(&f.key))).take(6).collect();
    let groups = [(pinned, pins.iter().collect::<Vec<_>>()), (used, rest)];
    let (mut tiles, mut heads, mut y) = (Vec::new(), Vec::new(), tg.y);
    for (label, g) in groups.iter().filter(|(_, g)| !g.is_empty()) {
        heads.push((y, label.to_string()));
        let top = y + tg.head;
        let mut n = 0;
        for (i, p) in g.iter().enumerate() {
            let ty = top + (i / tg.cols) as f32 * (tg.h + tg.gap);
            if ty + tg.h > tg.bottom {
                break;
            }
            tiles.push(Tile { x: tg.x + (i % tg.cols) as f32 * (tg.w + tg.gap), y: ty, w: tg.w, h: tg.h, key: p.key.clone(), name: p.name.clone() });
            n = i + 1;
        }
        y = top + n.div_ceil(tg.cols) as f32 * (tg.h + tg.gap) + 4.0;
        if y + tg.head + tg.h > tg.bottom {
            break;
        }
    }
    (tiles, heads)
}

/* Windows 8.1 (`Kind::Win8`), at 100 % (docs/win81-research/startscreen): a small tile is 70, a
medium 150 (2 × 2 smalls), a wide 310 × 150, a large 310 × 310, 10 apart: so a grid "unit" is 80.
The first column starts at x = 120 and the first row at y = 185; groups 70 apart; rows 160 a step. */
const W8_UNIT: f32 = 80.0;
const W8_GAP: f32 = 10.0;
const W8_LEFT: f32 = 120.0;
const W8_TOP: f32 = 185.0;
/// Between a group's last unit and the next group's first: 70 visible, less the gap a unit has.
const W8_GROUPS: f32 = 60.0;
/// A group's title sits this far over its tiles.
const W8_HEAD: f32 = 40.0;
/// How far a wheel notch (or Left / Right) scrolls, px.
const W8_NOTCH: f32 = 240.0;
/// The Apps view: columns of rows 48 tall, 250 wide, 20 apart, with 30 px icons (Microsoft's "tiny"
/// list icon); the sort button under the title; the search box top right.
const W8_APP_W: f32 = 250.0;
const W8_APP_GAP: f32 = 20.0;
const W8_APP_H: f32 = 48.0;
const W8_APP_ICON: f32 = 30.0;
const W8_SORT_Y: f32 = 124.0; // start.slint draws it there, 190 wide, 30 tall
const W8_SORT_W: f32 = 190.0;
const W8_SEARCH_W: f32 = 280.0;
/// The round arrow (Start ↔ Apps) at the bottom left: 32 across, 40 over the screen's bottom.
const W8_ARROW: f32 = 32.0;
const W8_ARROW_UP: f32 = 40.0;
/// 8.1 Update's power and search buttons right of the user's picture, 40 square: their left
/// edges this far from the screen's right edge (its Start screen at 1366 × 768: the picture ends
/// at 1200, the buttons' centres at 1240 and 1298).
const W8_BTN: f32 = 40.0;
const W8_POWER_R: f32 = 146.0;
const W8_FIND_R: f32 = 88.0;
/// The power button's menu (Sleep, Shut down, Restart: `TSUB`): white, rows 40 tall, 8 px of
/// margin above and under them, centred under the button.
const W8_SUB_W: f32 = 160.0;
const W8_SUB_ROW: f32 = 40.0;
/// A tile's logo: on a small one, on the others (the icon's own size caps it).
const W8_ICON_S: f32 = 32.0;
const W8_ICON: f32 = 64.0;

/// A tile size's footprint in units: (columns, rows).
fn w8_span(size: &str) -> (usize, usize) {
    match size {
        "small" => (1, 1),
        "wide" => (4, 2),
        "large" => (4, 4),
        _ => (2, 2),
    }
}

/// Rows of medium tiles under the header: Microsoft's rule (215 px of margins, 160 a row, 6 at
/// most), and at least 2 so a large tile always fits. `h`: the window's height, logical px.
fn w8_rows(h: f32) -> usize {
    (((h - 215.0) / 160.0).floor().max(2.0) as usize).min(6)
}

/// Where each tile of a group goes in a grid `rows` units tall: the first free spot, column by
/// column. Returns each tile's (column, row) in units and how many columns the group takes.
/// `spans`: (columns, rows) of each.
fn w8_pack(spans: &[(usize, usize)], rows: usize) -> (Vec<(usize, usize)>, usize) {
    let mut taken: Vec<Vec<bool>> = Vec::new();
    let free = |taken: &Vec<Vec<bool>>, c: usize, r: usize, w: usize, h: usize| (c..c + w).all(|cc| (r..r + h).all(|rr| !taken.get(cc).is_some_and(|col| col[rr])));
    let (mut at, mut width) = (Vec::with_capacity(spans.len()), 0usize);
    for &(w, h) in spans {
        let h = h.min(rows);
        // A group's columns are a wide tile wide (4 units: two mediums side by side), filled row by
        // row (Windows 8.1's default screen: People and Skype share a row under Sports). A medium
        // takes either half of a row; a small one a quarter of a medium's square, four of them
        // filling it before the next; a wide or large one the whole row.
        let quarters: &[(usize, usize)] = if (w, h) == (1, 1) { &[(0, 0), (1, 0), (0, 1), (1, 1)] } else { &[(0, 0)] };
        let spot = |c0: usize| {
            (0..=rows - h).step_by(2).find_map(|r| {
                (c0..c0 + 4).step_by(2).filter(|&c| c + w <= c0 + 4).find_map(|c| quarters.iter().map(|&(dc, dr)| (c + dc, r + dr)).find(|&(c, r)| r + h <= rows && free(&taken, c, r, w, h)))
            })
        };
        let (c, r) = (0..).step_by(4).find_map(spot).unwrap();
        while taken.len() < c + w {
            taken.push(vec![false; rows]);
        }
        for col in &mut taken[c..c + w] {
            col[r..r + h].fill(true);
        }
        at.push((c, r));
        width = width.max(c + w);
    }
    (at, width)
}

/// The Start screen's tiles in content coordinates (the view scrolls sideways over them): the pins
/// at their stored sizes, then the most used apps that aren't pinned, each group in columns of
/// `w8_rows` rows under a title. The most used fill one column (two with nothing pinned, so the
/// screen isn't bare), the first one wide as Windows 8.1's own screen starts. Returns the tiles,
/// the titles (x, y, label) and where the last tile ends.
fn w8_cells(g: &Geo, pins: &[Prog], freq: &[Prog], sizes: &BTreeMap<String, String>, pinned: &str, used: &str) -> (Vec<Tile>, Vec<(f32, f32, String)>, f32) {
    let rows = w8_rows(g.h) * 2;
    // A column holds 2 mediums a row; the wide first one takes the room of two.
    let fit = w8_rows(g.h) * 2 * if pins.is_empty() { 2 } else { 1 } - 1;
    let rest: Vec<&Prog> = freq.iter().filter(|f| !pins.iter().any(|p| p.key.eq_ignore_ascii_case(&f.key))).take(fit).collect();
    let groups: [(&str, Vec<(&Prog, &str)>); 2] = [
        (pinned, pins.iter().map(|p| (p, startdata::tile_size(sizes, &p.key))).collect()),
        (used, rest.into_iter().enumerate().map(|(i, p)| (p, if i == 0 { "wide" } else { "medium" })).collect()),
    ];
    let (mut x, mut tiles, mut heads) = (W8_LEFT, Vec::new(), Vec::new());
    for (label, tl) in groups.iter().filter(|(_, tl)| !tl.is_empty()) {
        let spans: Vec<(usize, usize)> = tl.iter().map(|(_, s)| (w8_span(s).0, w8_span(s).1.min(rows))).collect();
        let (at, cols) = w8_pack(&spans, rows);
        heads.push((x, W8_TOP - W8_HEAD, label.to_string()));
        for (((p, _), &(c, r)), &(w, h)) in tl.iter().zip(&at).zip(&spans) {
            tiles.push(Tile { x: x + c as f32 * W8_UNIT, y: W8_TOP + r as f32 * W8_UNIT, w: w as f32 * W8_UNIT - W8_GAP, h: h as f32 * W8_UNIT - W8_GAP, key: p.key.clone(), name: p.name.clone() });
        }
        x += cols as f32 * W8_UNIT + W8_GROUPS;
    }
    let right = if tiles.is_empty() { W8_LEFT } else { x - W8_GROUPS - W8_GAP };
    (tiles, heads, right)
}

/// Windows 8.1's colour for a desktop app's tile: its icon's dominant colour (the opaque pixels
/// weighted by saturation, as the dock's glow), brought to a saturated, mid-dark shade so the
/// white name reads on it. None for a black, white or grey icon: that tile takes the accent.
fn w8_color(img: &Image) -> Option<slint::Color> {
    let px = img.to_rgba8()?;
    let (mut r, mut g, mut b, mut w, mut n) = (0f32, 0f32, 0f32, 0f32, 0f32);
    for p in px.as_slice().iter().filter(|p| p.a > 128) {
        let (pr, pg, pb) = (p.r as f32, p.g as f32, p.b as f32);
        let sat = pr.max(pg).max(pb) - pr.min(pg).min(pb);
        let k = sat * sat;
        (r, g, b, w, n) = (r + pr * k, g + pg * k, b + pb * k, w + k, n + 1.0);
    }
    // Mostly grey: the mean squared chroma under 40².
    if n < 1.0 || w / n < 1600.0 {
        return None;
    }
    Some(w8_shade(r / w, g / w, b / w))
}

/// That colour's hue at value 0.72 and saturation 0.55 at least.
fn w8_shade(r: f32, g: f32, b: f32) -> slint::Color {
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let s = ((hi - lo) / hi.max(1.0)).max(0.55);
    let c = |c: f32| (0.72 * 255.0 * (1.0 - s * (1.0 - (c - lo) / (hi - lo).max(1.0)))).round() as u8;
    slint::Color::from_rgb_u8(c(r), c(g), c(b))
}

/* Grid (Windows 11's two columns). A 60 px strip on top (the user over the left column, the
search over the right one, power at its end); under it the A–Z list on the left and the panel on
the right: "Pinned", 5 columns of icon-over-name cells, a row of folders at its bottom. */
const G_W: f32 = 760.0;
const G_H: f32 = 640.0;
/// The left column's width; the panel starts there.
const G_LEFT: f32 = 228.0;
const G_TOP: f32 = 60.0;
/// The right panel: x, y, width, height.
const G_PANEL: [f32; 4] = [G_LEFT, G_TOP, G_W - G_LEFT - 12.0, G_H - G_TOP - 12.0];
/// The list: rows 36 tall under the column's "All" heading.
const G_LIST_Y: f32 = G_TOP + 32.0;
const G_ROW: f32 = 36.0;
/// The power button (36 square) at the strip's right end; its flyout under it, right-aligned.
const G_POWER: [f32; 2] = [G_W - 12.0 - 36.0, 12.0];
const G_SUB_W: f32 = 180.0;
const G_SUB_ROW: f32 = 36.0;
/// The folders' row at the panel's bottom: buttons 36 square, 44 apart, centred.
const G_PLACE: f32 = 44.0;
const G_PLACES_Y: f32 = G_PANEL[1] + G_PANEL[3] - 8.0 - 36.0;
fn g_places_x() -> f32 {
    G_PANEL[0] + (G_PANEL[2] - (G_PLACES.len() as f32 * G_PLACE - 8.0)) / 2.0
}
/// Pinned cells: 5 columns of 96 × 84 inside the panel's 20 px margins, over the folders' row.
const G_GEO: TileGeo = TileGeo { x: G_PANEL[0] + 20.0, y: G_PANEL[1] + 10.0, cols: 5, w: 96.0, h: 84.0, gap: 0.0, head: 36.0, bottom: G_PLACES_Y - 12.0 };
/// The folders by power (Windows 11's choice of them): (en, es, glyph, what `core::launch` opens).
const G_PLACES: [(&str, &str, &str, &str); 7] = [
    ("Settings", "Configuración", icon::SETTINGS, "ms-settings:"),
    ("File Explorer", "Explorador de archivos", icon::FOLDER, "shell:MyComputerFolder"),
    ("Documents", "Documentos", "M7.5 3H14l5 5v11.5a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 6 19.5v-15A1.5 1.5 0 0 1 7.5 3z M14 3v5h5", "shell:Personal"),
    ("Downloads", "Descargas", "M12 4v11M7 10l5 5 5-5M5 20h14", "shell:Downloads"),
    ("Music", "Música", "M9 17V5l10-2v12 M4 17a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0 M14 15a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0", "shell:My Music"),
    ("Pictures", "Imágenes", "M5.5 4h13A1.5 1.5 0 0 1 20 5.5v13a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 18.5v-13A1.5 1.5 0 0 1 5.5 4z M4 16l5-5 4 4 2-2 5 5 M14.5 8.5a1 1 0 1 0 2 0a1 1 0 1 0-2 0", "shell:My Pictures"),
    ("Videos", "Vídeos", "M4.5 6h10A1.5 1.5 0 0 1 16 7.5v9a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 3 16.5v-9A1.5 1.5 0 0 1 4.5 6z M16 10.5l5-3v9l-5-3", "shell:My Video"),
];

/// The layout's launchers (Windows 10's rail, the grid's folders) and power flyout.
fn launchers(kind: Kind) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    if kind == Kind::Grid { &G_PLACES } else { &RAIL }
}
fn flyout(kind: Kind) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    if kind == Kind::Grid { &POWER } else { &TSUB }
}

/// Classic's right column: (en, es, glyph shown in the picture's frame while hovered, what
/// `core::launch` opens). The first one is the user, named at runtime.
// ponytail: no Games (shell:Games is gone since Windows 10), no Help and Support.
const PLACES: [(&str, &str, &str, &str); 8] = [
    ("", "", "M8 8a4 4 0 1 0 8 0a4 4 0 1 0-8 0 M4.5 20a7.5 7.5 0 0 1 15 0", "shell:Profile"),
    ("Documents", "Documentos", "M7.5 3H14l5 5v11.5a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 6 19.5v-15A1.5 1.5 0 0 1 7.5 3z M14 3v5h5 M9 13h6M9 17h6", "shell:Personal"),
    ("Pictures", "Imágenes", "M5.5 4h13A1.5 1.5 0 0 1 20 5.5v13a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 18.5v-13A1.5 1.5 0 0 1 5.5 4z M4 16l5-5 4 4 2-2 5 5 M14.5 8.5a1 1 0 1 0 2 0a1 1 0 1 0-2 0", "shell:My Pictures"),
    ("Music", "Música", "M9 17V5l10-2v12 M4 17a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0 M14 15a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0", "shell:My Music"),
    ("Computer", "Equipo", "M5 4h14a1.5 1.5 0 0 1 1.5 1.5v9A1.5 1.5 0 0 1 19 16H5a1.5 1.5 0 0 1-1.5-1.5v-9A1.5 1.5 0 0 1 5 4z M9 20h6M12 16v4", "shell:MyComputerFolder"),
    ("Control Panel", "Panel de control", icon::SLIDERS, "shell:ControlPanelFolder"),
    ("Devices and Printers", "Dispositivos e impresoras", "M7 9V4h10v5 M7 17H5a1.5 1.5 0 0 1-1.5-1.5v-5A1.5 1.5 0 0 1 5 9h14a1.5 1.5 0 0 1 1.5 1.5v5A1.5 1.5 0 0 1 19 17h-2 M7 14h10v6H7z", "shell:::{A8A91A66-3A7D-4424-8D24-04E180695C7A}"),
    ("Default Programs", "Apps predeterminadas", "M5.5 4h13A1.5 1.5 0 0 1 20 5.5v13a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 18.5v-13A1.5 1.5 0 0 1 5.5 4z M8.5 12l2.5 2.5 4.5-5", "ms-settings:defaultapps"),
];

/// (en, es, icon, `core::power` action).
const POWER: [(&str, &str, &str, &str); 5] = [
    ("Lock", "Bloquear", "M7 11h10a1.5 1.5 0 0 1 1.5 1.5v6A1.5 1.5 0 0 1 17 20H7a1.5 1.5 0 0 1-1.5-1.5v-6A1.5 1.5 0 0 1 7 11z M8.5 11V8a3.5 3.5 0 0 1 7 0v3", "lock"),
    ("Sleep", "Suspender", "M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z", "sleep"),
    ("Restart", "Reiniciar", "M4 12a8 8 0 1 0 2.3-5.6M4 4v4h4", "restart"),
    ("Shut down", "Apagar", icon::POWER, "shutdown"),
    ("Sign out", "Cerrar sesión", "M15 4h3.5A1.5 1.5 0 0 1 20 5.5v13a1.5 1.5 0 0 1-1.5 1.5H15 M10 8l-4 4 4 4M6 12h10", "signout"),
];
/// Classic's shut-down button: POWER's "shutdown".
const SHUTDOWN: usize = 3;

/// Classic's power submenu: (en, es, `core::power` action, or "switch" / "hibernate"). The last
/// one only while hibernation is on.
const SUB: [(&str, &str, &str); 6] = [
    ("Switch user", "Cambiar de usuario", "switch"),
    ("Log off", "Cerrar sesión", "signout"),
    ("Lock", "Bloquear", "lock"),
    ("Restart", "Reiniciar", "restart"),
    ("Sleep", "Suspender", "sleep"),
    ("Hibernate", "Hibernar", "hibernate"),
];

/// Top of the power submenu's row `k` (`k` = its row count: its height, less the bottom 3 px).
fn sub_row(k: usize) -> f32 {
    3.0 + k as f32 * SUB_ROW + if k >= SUB_SEP { 7.0 } else { 0.0 }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Classic,
    Grid,
    Full,
    Tiles,
    /// Windows 8.1's Start screen (and its Apps view).
    Win8,
}

/// Windows 8.1's two screens: the tiles, and every app (the round arrow goes between them).
#[derive(Clone, Copy, PartialEq, Debug)]
enum View {
    Start,
    Apps,
}

/// One layout's geometry. The box sits `pad` into the window, `pad_y` from its top.
#[derive(Clone, Copy, Debug)]
struct Geo {
    kind: Kind,
    pad: f32,
    pad_y: f32,
    w: f32,
    h: f32,
    /// Search line: x, y, width (36 tall; classic 24).
    search: [f32; 3],
    /// The apps: first cell's corner, cells on screen (`cols` × `rows`), cell size, icon size.
    list_x: f32,
    list_y: f32,
    cols: usize,
    rows: usize,
    cell_w: f32,
    cell_h: f32,
    icon: f32,
    /// Classic: shut down's split button, its button's width (Shutdown_text_padding=10,5,12,6
    /// around the label: set at open).
    power_x: f32,
    power_y: f32,
    shut_w: f32,
    /// The user's avatar (x, y) and the width of the name beside it. Classic: the picture's frame.
    user: [f32; 3],
    /// The hovered power button's name: x, y, width.
    label: [f32; 3],
}

impl Geo {
    const CLASSIC: Geo = Geo {
        kind: Kind::Classic,
        pad: PAD,
        pad_y: 4.0 - FRAME[1], // room for the picture over the top edge
        w: BOX_W,
        h: BOX_H,
        search: [PANE[0] + 6.0, SHUT_Y, PANE[2] - 12.0],
        list_x: LIST_X,
        list_y: LIST_Y,
        cols: 1,
        rows: ROWS,
        cell_w: CELL_W,
        cell_h: ROW_H,
        icon: 32.0,
        power_x: SHUT_X,
        power_y: SHUT_Y,
        shut_w: 78.0,
        user: [FRAME[0], FRAME[1], 0.0],
        label: [0.0; 3],
    };

    /// Classic in All Programs and search results.
    const TREE: Geo = Geo { rows: TREE_ROWS, cell_h: TREE_H, icon: 16.0, ..Geo::CLASSIC };

    const GRID: Geo = Geo {
        kind: Kind::Grid,
        pad: PAD,
        pad_y: PAD,
        w: G_W,
        h: G_H,
        search: [G_LEFT, 12.0, G_POWER[0] - 12.0 - G_LEFT],
        list_x: 8.0,
        list_y: G_LIST_Y,
        cols: 1,
        rows: ((G_H - 12.0 - G_LIST_Y) / G_ROW) as usize,
        cell_w: G_LEFT - 16.0,
        cell_h: G_ROW,
        icon: 24.0,
        power_x: G_POWER[0],
        power_y: G_POWER[1],
        shut_w: 0.0,
        // The avatar centred in the strip; the name up to the search.
        user: [16.0, (G_TOP - 30.0) / 2.0, G_LEFT - 16.0 - 38.0 - 12.0],
        label: [0.0; 3],
    };

    /// Windows 10's: the rail at the left, the list, the tiles. No search line (typing searches).
    const TILES: Geo = Geo {
        kind: Kind::Tiles,
        pad: PAD,
        pad_y: PAD,
        w: T_W,
        h: T_H,
        search: [0.0, 0.0, 0.0],
        list_x: T_LIST_X,
        list_y: T_LIST_Y,
        cols: 1,
        rows: T_ROWS,
        cell_w: T_CELL_W,
        cell_h: T_ROW,
        icon: 24.0,
        power_x: 0.0,
        power_y: T_H - 48.0,
        shut_w: 0.0,
        user: [9.0, T_H - 48.0 * 5.0 + 9.0, 0.0],
        label: [0.0; 3],
    };

    /// The full-screen one, `w` × `h`: as many 120 × 112 cells as fit, centred. `name_w`: the
    /// user's name, laid out right-aligned against the power row.
    fn full(w: f32, h: f32, name_w: f32) -> Geo {
        let (cell_w, cell_h, list_y) = (120.0, 112.0, 128.0);
        let cols = ((w - 96.0) / cell_w).floor().max(1.0) as usize;
        let sw = (w - 48.0).min(520.0);
        let power_x = w - 24.0 - POWER_W;
        Geo {
            kind: Kind::Full,
            pad: 0.0,
            pad_y: 0.0,
            w,
            h,
            search: [(w - sw) / 2.0, 64.0, sw],
            list_x: (w - cols as f32 * cell_w) / 2.0,
            list_y,
            cols,
            rows: ((h - list_y - 24.0) / cell_h).floor().max(1.0) as usize,
            cell_w,
            cell_h,
            icon: 48.0,
            power_x,
            power_y: 20.0,
            shut_w: 0.0,
            user: [power_x - 20.0 - 38.0 - name_w, 21.0, name_w],
            label: [power_x, 56.0, POWER_W],
        }
    }

    /// What's under box point (x, y); list cells as on-screen indexes.
    fn hit(&self, x: f32, y: f32) -> Option<Hot> {
        let (c, r) = ((x - self.list_x) / self.cell_w, (y - self.list_y) / self.cell_h);
        if c >= 0.0 && r >= 0.0 && (c as usize) < self.cols && (r as usize) < self.rows {
            return Some(Hot::Row(r as usize * self.cols + c as usize));
        }
        if self.kind == Kind::Classic {
            return self.classic_hit(x, y);
        }
        if self.kind == Kind::Tiles {
            return self.rail_hit(x, y);
        }
        if self.kind == Kind::Grid {
            return self.grid_hit(x, y);
        }
        // The user (avatar and name): their profile.
        if x >= self.user[0] && x < self.user[0] + 38.0 + self.user[2].min(120.0) && y >= self.user[1] && y < self.user[1] + 30.0 {
            return Some(Hot::User);
        }
        let px = x - self.power_x;
        let k = (px / 34.0).floor();
        (y >= self.power_y && y < self.power_y + 32.0 && k >= 0.0 && (k as usize) < POWER.len() && px - k * 34.0 < 32.0).then(|| Hot::Power(k as usize))
    }

    fn in_search(&self, x: f32, y: f32) -> bool {
        x >= self.search[0] && x < self.search[0] + self.search[2] && y >= self.search[1] && y < self.search[1] + 36.0
    }
}

impl Geo {
    /// Windows 8.1's, `w` × `h` (the whole monitor): the title at x = 120, the user top right
    /// (their picture 40 square, `name_w` of name left of it, power and search right of it), the
    /// round arrow at the bottom left, the Apps view's search box top right and its columns from
    /// y = 185: as many rows as fit (3 at least).
    fn win8(w: f32, h: f32, name_w: f32) -> Geo {
        Geo {
            kind: Kind::Win8,
            pad: 0.0,
            pad_y: 0.0,
            w,
            h,
            search: [w - W8_LEFT - W8_SEARCH_W, 62.0, W8_SEARCH_W],
            list_x: W8_LEFT,
            list_y: W8_TOP,
            cols: 1,
            rows: (((h - W8_TOP - 40.0) / W8_APP_H).floor().max(3.0)) as usize,
            cell_w: W8_APP_W,
            cell_h: W8_APP_H,
            icon: W8_APP_ICON,
            // The arrow: start.slint draws it at `power-x`, `power-y`.
            power_x: W8_LEFT,
            power_y: h - W8_ARROW - W8_ARROW_UP,
            shut_w: 0.0,
            user: [w - W8_POWER_R - 20.0 - 40.0, 60.0, name_w],
            label: [0.0; 3],
        }
    }

    /// Windows 8.1's power and search buttons: their left edges (y: the user's).
    fn w8_buttons(&self) -> [f32; 2] {
        [self.w - W8_POWER_R, self.w - W8_FIND_R]
    }

    /// Windows 8.1's controls under box point (x, y): the arrow, the user, power and search (Start
    /// view), the sort button (Apps view, when `sort` says it is there).
    fn w8_ctl(&self, apps: bool, sort: bool, x: f32, y: f32) -> Option<Hot> {
        let inside = |x0: f32, y0: f32, w: f32, h: f32| x >= x0 && x < x0 + w && y >= y0 && y < y0 + h;
        if inside(self.power_x, self.power_y, W8_ARROW, W8_ARROW) {
            return Some(Hot::Apps);
        }
        if !apps && inside(self.user[0] - 10.0 - self.user[2], self.user[1], 50.0 + self.user[2], 40.0) {
            return Some(Hot::User);
        }
        let [power, find] = self.w8_buttons();
        if !apps && inside(power, self.user[1], W8_BTN, W8_BTN) {
            return Some(Hot::Arrow); // opens its menu, as the Windows 10 rail's power button
        }
        if !apps && inside(find, self.user[1], W8_BTN, W8_BTN) {
            return Some(Hot::Find);
        }
        (apps && sort && inside(W8_LEFT, W8_SORT_Y, W8_SORT_W, 30.0)).then_some(Hot::Sort)
    }

    /// The Apps view's app under box point (x, y) when it is scrolled `sx`: its index, column by
    /// column (`rows` to a column). Not checked against how many apps there are.
    fn w8_app_at(&self, sx: f32, x: f32, y: f32) -> Option<usize> {
        let (cx, cy) = (x + sx - W8_LEFT, y - self.list_y);
        if cx < 0.0 || cy < 0.0 {
            return None;
        }
        let pitch = W8_APP_W + W8_APP_GAP;
        let (col, row) = ((cx / pitch) as usize, (cy / self.cell_h) as usize);
        (cx - col as f32 * pitch < W8_APP_W && row < self.rows).then(|| col * self.rows + row)
    }
}

impl Geo {
    /// Windows 10's rail: the user, documents, pictures, settings, power (opens its flyout).
    fn rail_hit(&self, x: f32, y: f32) -> Option<Hot> {
        if !(0.0..T_RAIL).contains(&x) {
            return None;
        }
        match ((y - rail_y(0)) / 48.0).floor() {
            k if k < 0.0 || y >= T_H => None,
            k if k == 0.0 => Some(Hot::User),
            k if (k as usize) <= RAIL.len() => Some(Hot::Rail(k as usize - 1)),
            _ => Some(Hot::Arrow),
        }
    }

    /// The grid, past its list: the user (avatar and name), power (opens its flyout), a folder.
    fn grid_hit(&self, x: f32, y: f32) -> Option<Hot> {
        let inside = |x0: f32, y0: f32, w: f32, h: f32| x >= x0 && x < x0 + w && y >= y0 && y < y0 + h;
        if inside(self.user[0] - 4.0, self.user[1] - 2.0, 46.0 + self.user[2], 34.0) {
            return Some(Hot::User);
        }
        if inside(self.power_x, self.power_y, 36.0, 36.0) {
            return Some(Hot::Arrow);
        }
        let k = ((x - g_places_x()) / G_PLACE).floor();
        (y >= G_PLACES_Y && y < G_PLACES_Y + 36.0 && k >= 0.0 && (k as usize) < G_PLACES.len() && x - g_places_x() - k * G_PLACE < 36.0).then(|| Hot::Rail(k as usize))
    }

    /// The power flyout (Windows 10's over its button at the rail's edge, the grid's under its
    /// button, right-aligned): x, y, width, height; and its row height.
    fn tsub(&self) -> ([f32; 4], f32) {
        if self.kind == Kind::Win8 {
            let h = TSUB.len() as f32 * W8_SUB_ROW + 16.0;
            let x = (self.w8_buttons()[0] + W8_BTN / 2.0 - W8_SUB_W / 2.0).min(self.w - 10.0 - W8_SUB_W);
            return ([x, self.user[1] + W8_BTN + 10.0, W8_SUB_W, h], W8_SUB_ROW);
        }
        if self.kind == Kind::Grid {
            let h = POWER.len() as f32 * G_SUB_ROW + 8.0;
            return ([self.power_x + 36.0 - G_SUB_W, self.power_y + 40.0, G_SUB_W, h], G_SUB_ROW);
        }
        let h = TSUB.len() as f32 * T_SUB_ROW;
        ([0.0, T_H - 48.0 - h, T_SUB_W, h], T_SUB_ROW)
    }

    /// Its row under box point (x, y) (the grid's has 4 px of margin top and bottom, Windows 8.1's 8).
    fn tsub_hit(&self, x: f32, y: f32) -> Option<usize> {
        let ([sx, sy, w, h], row) = self.tsub();
        let m = match self.kind {
            Kind::Grid => 4.0,
            Kind::Win8 => 8.0,
            _ => 0.0,
        };
        (x >= sx && x < sx + w && y >= sy + m && y < sy + h - m).then(|| ((y - sy - m) / row) as usize)
    }

    /// Classic, past its list: "All Programs" / "Back" / "See more results", the search line's ×,
    /// a place, shut down or its arrow.
    fn classic_hit(&self, x: f32, y: f32) -> Option<Hot> {
        let inside = |x0: f32, y0: f32, w: f32, h: f32| x >= x0 && x < x0 + w && y >= y0 && y < y0 + h;
        if inside(LIST_X, MORE_Y, CELL_W, MORE_H) {
            return Some(Hot::More);
        }
        if inside(self.user[0], self.user[1], 56.0, 56.0) {
            return Some(Hot::User); // the picture's frame
        }
        if inside(self.search[0] + self.search[2] - 22.0, self.search[1], 22.0, 24.0) {
            return Some(Hot::Clear);
        }
        if let Some(j) = (0..PLACES.len()).find(|&j| inside(PLACE_X, place_y(j), PLACE_W, PLACE_H)) {
            return Some(Hot::Place(j));
        }
        if inside(SHUT_X, SHUT_Y, self.shut_w, 24.0) {
            return Some(Hot::Power(SHUTDOWN));
        }
        inside(SHUT_X + self.shut_w, SHUT_Y, ARROW_W, 24.0).then_some(Hot::Arrow)
    }

    /// The power submenu with `n` rows: x, y, height. Over shut down, right-aligned with its arrow.
    fn sub(&self, n: usize) -> [f32; 3] {
        let h = sub_row(n) + 3.0;
        [SHUT_X + self.shut_w + ARROW_W - SUB_W, SHUT_Y - 2.0 - h, h]
    }

    /// Its row under box point (x, y).
    fn sub_hit(&self, x: f32, y: f32, n: usize) -> Option<usize> {
        let [sx, sy, _] = self.sub(n);
        (x >= sx && x < sx + SUB_W).then(|| (0..n).find(|&k| y >= sy + sub_row(k) && y < sy + sub_row(k) + SUB_ROW))?
    }
}

fn place_y(j: usize) -> f32 {
    PLACES_Y + j as f32 * PLACE_H + 10.0 * PLACE_SEPS.iter().filter(|&&s| j >= s).count() as f32
}

/// Classic's right column by keyboard: Right enters it, Up / Down walk the places then shut down,
/// Right / Left between shut down and its arrow, Left back to the list (Some(None)). None: not
/// a key for it (the list's).
fn column(hot: Option<Hot>, k: VIRTUAL_KEY) -> Option<Option<Hot>> {
    let last = PLACES.len() - 1;
    Some(match (hot, k) {
        (Some(Hot::Place(j)), VK_DOWN) => Some(if j < last { Hot::Place(j + 1) } else { Hot::Power(SHUTDOWN) }),
        (Some(Hot::Place(j)), VK_UP) => Some(Hot::Place(j.saturating_sub(1))),
        (Some(Hot::Power(_) | Hot::Arrow), VK_UP) => Some(Hot::Place(last)),
        (Some(Hot::Power(_)), VK_RIGHT) => Some(Hot::Arrow),
        (Some(Hot::Arrow), VK_LEFT) => Some(Hot::Power(SHUTDOWN)),
        (Some(Hot::Place(_) | Hot::Power(_)), VK_LEFT) => None,
        (Some(Hot::Place(_) | Hot::Power(_) | Hot::Arrow), VK_DOWN | VK_RIGHT) => hot, // its ends
        (_, VK_RIGHT) => Some(Hot::Place(0)),
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hot {
    /// List cell: on screen (`Geo::hit`), or absolute (`Open::hot_at`).
    Row(usize),
    Place(usize),
    Power(usize),
    /// Classic: "All Programs" / "Back" / "See more results", shut down's arrow, a row of its
    /// submenu, the search line's × (while typing).
    More,
    Arrow,
    Sub(usize),
    Clear,
    /// The user's picture / avatar: their profile in Settings.
    User,
    /// Windows 10: a rail launcher (`RAIL`), a pinned tile.
    Rail(usize),
    Tile(usize),
    /// Windows 8.1: the round arrow (Start ↔ Apps), the Apps view's sort button, the search button
    /// (to the Apps view's search box). Its power button is `Arrow` (it opens the `Sub` menu).
    Apps,
    Sort,
    Find,
}

/// The layout, where its window goes and its size (physical px). Classic, grid and Windows 10's:
/// over the dock's bar (`bar`), inside the monitor, where `place` says (`start_position`): its
/// box's left edge on the Start tile's (`tile_x`), or at the left, centre or right of the screen.
/// Full: the whole monitor but the bar's side of it. Windows 8.1's: the whole monitor, over the
/// bar (8.1's Start screen hides the taskbar).
fn layout(kind: Kind, place: &str, tile_x: i32, bar: RECT, up: bool, mon: RECT, k: f32, name_w: f32) -> (Geo, POINT, SIZE) {
    let px = |v: f32| (v * k).round() as i32;
    if matches!(kind, Kind::Full | Kind::Win8) {
        let (top, bottom) = match () {
            _ if kind == Kind::Win8 => (mon.top, mon.bottom),
            _ if up => (mon.top, bar.top),
            _ => (bar.bottom, mon.bottom),
        };
        let size = SIZE { cx: mon.right - mon.left, cy: (bottom - top).max(1) };
        let (w, h) = (size.cx as f32 / k, size.cy as f32 / k);
        let g = if kind == Kind::Win8 { Geo::win8(w, h, name_w) } else { Geo::full(w, h, name_w) };
        return (g, POINT { x: mon.left, y: top }, size);
    }
    let g = match kind {
        Kind::Grid => Geo::GRID,
        Kind::Tiles => Geo::TILES,
        _ => Geo::CLASSIC,
    };
    let size = SIZE { cx: px(g.w + 2.0 * PAD), cy: px(g.h + g.pad_y + PAD) };
    // Windows 10's sits flush on the bar (its own 8 px of margin kept off the monitor's edge).
    // Under a top bar the classic picture's overhang stays clear of it too.
    // Windows 10's sits flush on the bar and the monitor's edge; the others float 6 px off the bar, 8 px in.
    let (gap, edge) = if kind == Kind::Tiles { (0.0, 0.0) } else { (6.0, 8.0) };
    let lo = mon.left + px(edge) - px(PAD); // the box keeps `edge` px from the monitor's edge
    let hi = (mon.right - size.cx + px(PAD) - px(edge)).max(lo);
    let centre = (mon.left + mon.right - size.cx) / 2;
    let x = match place {
        "left" => lo,
        "center" => centre,
        "right" => hi,
        "" if kind == Kind::Grid => centre,
        // Windows 10's stands on its Start button; one at the left end puts it on the screen's edge.
        _ if kind == Kind::Tiles && tile_x - mon.left < px(64.0) => lo,
        _ => tile_x - px(PAD),
    };
    let y = if up { bar.top - px(gap) - size.cy + px(PAD) } else { bar.bottom + px(gap + g.pad_y - 2.0 * PAD) };
    (g, POINT { x: x.clamp(lo, hi), y: y.clamp(mon.top, (mon.bottom - size.cy).max(mon.top)) }, size)
}

/// `layout` for a bar at `edge`. Beside a bar at the left or right edge (`tile_y`: the Start
/// tile's top, screen px) the menu opens next to it, its top on the Start tile's (Windows 10's
/// vertical taskbar), or at the top, centre or bottom of the screen for `place` "left", "center"
/// or "right"; full: the whole monitor but the bar's side of it.
#[allow(clippy::too_many_arguments)]
fn layout_at(kind: Kind, place: &str, tile_y: i32, bar: RECT, edge: Position, mon: RECT, k: f32, name_w: f32) -> (Geo, POINT, SIZE) {
    if !edge.vertical() {
        return layout(kind, place, tile_y, bar, edge == Position::Bottom, mon, k, name_w);
    }
    let px = |v: f32| (v * k).round() as i32;
    if matches!(kind, Kind::Full | Kind::Win8) {
        let (left, right) = match () {
            _ if kind == Kind::Win8 => (mon.left, mon.right),
            _ if edge == Position::Left => (bar.right, mon.right),
            _ => (mon.left, bar.left),
        };
        let size = SIZE { cx: (right - left).max(1), cy: mon.bottom - mon.top };
        let (w, h) = (size.cx as f32 / k, size.cy as f32 / k);
        let g = if kind == Kind::Win8 { Geo::win8(w, h, name_w) } else { Geo::full(w, h, name_w) };
        return (g, POINT { x: left, y: mon.top }, size);
    }
    let g = match kind {
        Kind::Grid => Geo::GRID,
        Kind::Tiles => Geo::TILES,
        _ => Geo::CLASSIC,
    };
    let size = SIZE { cx: px(g.w + 2.0 * PAD), cy: px(g.h + g.pad_y + PAD) };
    // As over a horizontal bar: Windows 10's flush on the bar and the screen's edge, the others
    // 6 px off the bar and 8 px in. The box starts `pad_y` down the window, `PAD` in.
    let (gap, inset) = if kind == Kind::Tiles { (0.0, 0.0) } else { (6.0, 8.0) };
    let lo = mon.top + px(inset) - px(g.pad_y);
    let hi = (mon.bottom - px(inset) - size.cy + px(PAD)).max(lo);
    let centre = (mon.top + mon.bottom - size.cy) / 2;
    let y = match place {
        "left" => lo,
        "center" => centre,
        "right" => hi,
        "" if kind == Kind::Grid => centre,
        _ if kind == Kind::Tiles && tile_y - mon.top < px(64.0) => lo,
        _ => tile_y - px(g.pad_y),
    };
    let x = if edge == Position::Left { bar.right + px(gap) - px(PAD) } else { bar.left - px(gap) - size.cx + px(PAD) };
    (g, POINT { x, y: y.clamp(lo, hi) }, size)
}

/// Percent-encoded for a `search-ms:` URL.
fn url(q: &str) -> String {
    q.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Explorer's search for what is typed ("See more results", "Search files for …"): after the
/// prefix, inside files (`content:`).
fn more_url(search: &Search, q: &str) -> String {
    let q = search.inside(q).map_or_else(|| q.to_string(), |t| format!("content:\"{t}\""));
    format!("search-ms:query={}", url(&q))
}

/// A classic list row while not searching: a program, or an All Programs folder (`key`: its
/// path of names; `folder`: whether it's expanded).
#[derive(Clone, Debug)]
struct Line {
    name: String,
    key: String,
    depth: usize,
    folder: Option<bool>,
    /// A line under it (the last pin).
    sep: bool,
    /// Windows 10's letter heading (not a stop).
    head: bool,
}

/// What a right click in Start wants a menu for: an app (key, name), a file or folder (path, name).
pub enum Ctx {
    App(String, String),
    File(String, String),
}

/// A cell of the search's results, as Windows' Start groups them: apps, settings, files.
#[derive(Clone, Debug, PartialEq)]
enum Res {
    /// A group's heading (not a stop).
    Head(String),
    /// Indexes into `Start::apps`, `Start::sets`' list, `Open::files`.
    App(usize),
    Page(usize),
    File(usize),
    /// "Search files for …": Explorer's search.
    More,
}

/// How many settings and files the results show (Windows' Start shows a few of each); more
/// settings when no app matches: they are what was asked for.
const SETS: usize = 4;
const SETS_ALONE: usize = 8;
const FILES: usize = 8;

/// Control Panel in the Apps folder: the icon of its items' results.
const PANEL_APP: &str = r"shell:AppsFolder\Microsoft.Windows.ControlPanel";

/// The settings the search finds (`Start::load_sets`), and the language the table was made for.
struct Sets {
    es: bool,
    cat: Arc<Catalog>,
}

/// What a setting picked from the search is remembered by (`Picks`), apart from the apps' keys.
fn set_key(name: &str) -> String {
    format!("setting:{name}")
}

/// A setting's icon for a `px` box: its own glyph in the rows' text colour `fg` (kept in
/// `glyphs` once drawn: (font, glyph and size, px, colour)), else Control Panel's or the
/// Settings app's. `small`: the box is a 16 px one (classic's results), which the glyph nearly
/// fills; in a bigger one it is 5/8 of it, as in Windows' own results.
fn set_icon(s: &Setting, px: u32, small: bool, fg: slint::Color, glyphs: &mut HashMap<(String, u32, u32), Image>, apps: &mut Apps) -> Image {
    let (glyph, font) = match &s.icon {
        winsettings::Icon::Glyph(glyph, font) => (glyph, font),
        winsettings::Icon::Panel => return apps.icon_at(PANEL_APP, px),
        winsettings::Icon::Settings => return apps.icon_at(finder::SETTINGS_APP, px),
    };
    let fill = if small { 0.875 } else { 0.625 };
    let key = (format!("{font}\n{glyph}\n{fill}"), px, fg.as_argb_encoded());
    if let Some(img) = glyphs.get(&key) {
        return img.clone();
    }
    match applook::glyph_rgba(glyph, font, px, fill, (fg.red(), fg.green(), fg.blue())) {
        Some(rgba) => {
            let img = Image::from_rgba8(slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, px, px));
            glyphs.insert(key, img.clone());
            img
        }
        None => apps.icon_at(finder::SETTINGS_APP, px),
    }
}

fn line(p: &Prog) -> Line {
    Line { name: p.name.clone(), key: p.key.clone(), depth: 0, folder: None, sep: false, head: false }
}

/// The home list: the pins, then the frequent programs that aren't pinned, as many as fit.
fn home(pins: &[Prog], freq: &[Prog]) -> Vec<Line> {
    let mut v: Vec<Line> = pins.iter().map(line).collect();
    v.extend(freq.iter().filter(|f| !pins.iter().any(|p| p.key.eq_ignore_ascii_case(&f.key))).map(line));
    v.truncate(ROWS);
    let np = pins.len().min(v.len());
    if np > 0 && np < v.len() {
        v[np - 1].sep = true;
    }
    v
}

/// Windows 10's / 11's list, as theirs: the Start Menu's top level (programs and folders mixed)
/// A–Z under its letter ("#" for the rest); an expanded folder's programs under it, 1 deeper.
/// Over them, the apps added lately under `heading` (Windows 10's "Recently added").
fn lettered(tree: &[Node], open: &HashSet<String>, recent: &[Prog], heading: &str) -> Vec<Line> {
    let mut top: Vec<(String, &Node)> = tree.iter().map(|n| (fold(n.name()), n)).collect();
    top.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out: Vec<Line> = Vec::new();
    if !recent.is_empty() {
        out.push(Line { name: heading.to_string(), key: String::new(), depth: 0, folder: None, sep: false, head: true });
        out.extend(recent.iter().map(line));
    }
    let mut cur = None;
    for (folded, n) in top {
        let l = folded.chars().next().filter(char::is_ascii_alphabetic).map_or('#', |c| c.to_ascii_uppercase());
        if cur != Some(l) {
            cur = Some(l);
            out.push(Line { name: l.to_string(), key: String::new(), depth: 0, folder: None, sep: false, head: true });
        }
        flat(std::slice::from_ref(n), "", 0, open, &mut out);
    }
    out
}

/// All Programs, flattened: the expanded folders' contents under them, 1 deeper.
fn flat(nodes: &[Node], path: &str, depth: usize, open: &HashSet<String>, out: &mut Vec<Line>) {
    for n in nodes {
        match n {
            Node::Item(p) => out.push(Line { depth, ..line(p) }),
            Node::Folder { name, kids } => {
                let key = format!("{path}\\{name}");
                let is = open.contains(&key);
                out.push(Line { name: name.clone(), key: key.clone(), depth, folder: Some(is), sep: false, head: false });
                if is {
                    flat(kids, &key, depth + 1, open, out);
                }
            }
        }
    }
}

/* ---------------- the window ---------------- */

struct Open {
    ui: StartUi,
    layer: Layered,
    g: Geo,
    scale: f32,
    hz: u32,
    es: bool,
    q: String,
    /// Indexes into `Start::apps` matching `q`, best first.
    hits: Vec<usize>,
    /// How well the best of `hits` matches (`appsearch::STRONG`: a word typed): settings that
    /// match better than every app go before the apps.
    app_score: i32,
    /// The list's cells while searching (and Windows 8.1's / the full one's always): `results`.
    res: Vec<Res>,
    /// Files, folders and programs the Windows Search index found for (about) `q`: (path, name),
    /// best first. The last ones stay until the next query's arrive (`found`).
    files: Vec<(String, String)>,
    /// `q` searches inside files (`Search::inside`): only files, in the order found.
    inside: bool,
    /// Classic, not searching: the list (home or All Programs).
    lines: Vec<Line>,
    /// Classic: in All Programs; its expanded folders; the power submenu open, its row count.
    tree: bool,
    expanded: HashSet<String>,
    sub: bool,
    nsub: usize,
    /// First cell on screen (a multiple of `g.cols`); the cell Enter launches.
    top: usize,
    /// Wheel turned that doesn't make a row yet (a touchpad sends a notch in small parts).
    wheel: i32,
    /// The scroll as drawn, in rows: glides to `top`'s row (`frame`); the first cell of `rows`
    /// (the row `pos` is in); the last glide step.
    pos: f32,
    first: usize,
    tick: Instant,
    sel: usize,
    hot: Option<Hot>,
    fresh: bool,
    /// A context menu of ours has the focus: losing the activation isn't a click elsewhere.
    ctx: bool,
    /// Windows 10: the pinned tiles (box coords) and their group headings; whether a list row is
    /// picked (hovered / keys) — nothing is until then.
    tiles: Vec<Tile>,
    picked: bool,
    /// The tiles and their headings as drawn, each row's key beside it (`keep`): rows stay while
    /// their app does, so a pin moves, fades in or out instead of everything being redrawn.
    tile_model: Rc<VecModel<StartTile>>,
    tile_keys: Vec<String>,
    head_model: Rc<VecModel<StartTile>>,
    head_keys: Vec<String>,
    /// Rows added faded out, to fade in after the next frame; since when rows are fading out.
    reveal: Vec<String>,
    purge: Option<Instant>,
    /// Windows 8.1: the screen shown; how far it is scrolled sideways as drawn and where that is
    /// gliding to (px, content coordinates); the furthest it can go; whether the Apps view offers
    /// the sort button (it needs the most used list).
    view: View,
    sx: f32,
    sx_to: f32,
    max_sx: f32,
    sortable: bool,
    /// Windows 8.1, over the bar: the dock's bar (screen px), the screen edge it is at, and
    /// whether it is brought up over Start now (`edge`).
    bar: RECT,
    edge: Position,
    peek: bool,
}

#[derive(Default)]
pub struct Start {
    open: Option<Open>,
    /// A closed grid / full menu fading out, and since when.
    dying: Option<(Open, Instant)>,
    /// (name, key, folded name), A–Z: the last list read, kept between opens.
    apps: Vec<(String, String, String)>,
    /// `apps` as the search reads it (names, keywords, aliases), built with it.
    index: Index,
    /// What was picked from the search for each query (search.json), for its ranking.
    picks: Picks,
    /// The settings the search finds: Windows' own once they are read (winsettings.rs); until
    /// then, and on a Windows that keeps none, finder.rs' short table.
    sets: Option<Sets>,
    /// The settings' glyphs drawn so far (`set_icon`).
    glyphs: HashMap<(String, u32, u32), Image>,
    /// How the file search goes (the settings).
    search: Search,
    /// Classic's, kept between opens too: pins, frequent programs, All Programs, the user's
    /// picture (RGBA) and name.
    pins: Vec<Prog>,
    freq: Vec<Prog>,
    tree: Vec<Node>,
    pic: Option<(u32, u32, Vec<u8>)>,
    name: String,
    closed: Option<Instant>,
    /// The last closed window, hidden, for the next open (`park`).
    spare: Option<(StartUi, Layered)>,
    /// Windows 8.1's: the pinned tiles' sizes (state.json), the Apps view sorted by use (kept
    /// between opens).
    sizes: BTreeMap<String, String>,
    /// Apps added lately (startdata::recently_added), newest first: a group atop the lists, marked
    /// where they show.
    recent: Vec<Prog>,
    by_use: bool,
    /// Windows 8.1: the bar is to come up over Start (true) or went back under it (false), for
    /// app.rs (`take_peek`).
    peeked: Option<bool>,
}

struct Data {
    pins: Vec<Prog>,
    freq: Vec<Prog>,
    /// None: unchanged since the last open.
    tree: Option<Vec<Node>>,
    pic: Option<(u32, u32, Vec<u8>)>,
    name: String,
    sizes: BTreeMap<String, String>,
    picks: Picks,
    recent: Vec<Prog>,
}

/// The worker's last reads, for the next open: the Apps folder while `stamp`
/// (startdata::apps_stamp) holds, the most used while `used` (startdata::used_stamp) does.
struct Cache {
    stamp: u64,
    used: Option<u64>,
    all: Vec<(String, String)>,
    /// Each of `all`'s shortcut target ("" for none), for the search.
    targets: Vec<String>,
    freq: Vec<Prog>,
    /// How many most used programs `freq` holds (Windows 8.1's Apps view sorts by them: more).
    n: usize,
}
static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// The worker's fresh list (and its search index, built there: nothing for the UI thread) and
/// classic data, picked up by `frame`.
static LIST: Mutex<Option<(Vec<(String, String)>, Index)>> = Mutex::new(None);
static DATA: Mutex<Option<Data>> = Mutex::new(None);

/// Start's file search, as the settings say (`Search::new`).
#[derive(Clone, Debug, Default, PartialEq)]
struct Search {
    /// Windows' index too (lumbak's own folders always: crawl.rs has none when there are none).
    index: bool,
    /// What starts a search inside files ("" none), and the largest file it reads.
    prefix: String,
    max_bytes: u64,
}

impl Search {
    fn new(s: &Settings) -> Search {
        let prefix = if s.search_content { s.search_prefix.trim().to_string() } else { String::new() };
        Search { index: s.search_index, prefix, max_bytes: (s.search_content_mb.max(1) as u64) << 20 }
    }

    /// What to look for inside files, when `q` asks for that.
    fn inside<'a>(&self, q: &'a str) -> Option<&'a str> {
        (!self.prefix.is_empty()).then(|| q.trim_start().strip_prefix(self.prefix.as_str())).flatten().map(str::trim)
    }
}

/// lumbak's own folders, read as `s` says: none while Windows' Start is the one used. At start
/// and at every settings change (nothing is read again when the folders' settings didn't change).
pub fn crawl(s: &Settings) {
    let folders = if s.start_menu == "windows" { Vec::new() } else { s.search_folders.clone() };
    crawl::configure(crawl::Opts { folders, exclude: s.search_exclude.clone(), hidden: s.search_hidden });
}

/// The file search: the query wanted next (and how) and whether its worker runs; the last answer
/// (the query, its files), picked up by `frame`; the number of the query asked last, which a
/// newer one or a closed Start changes (a search inside files stops at once then).
static FIND: Mutex<(Option<(String, Search)>, bool)> = Mutex::new((None, false));
static FOUND: Mutex<Option<(String, Vec<(String, String)>)>> = Mutex::new(None);
static ASKED: AtomicU64 = AtomicU64::new(0);

/// Look for `q`'s files off the UI thread: by name in Windows' index and lumbak's own folders
/// (both, ~ms), or, after the prefix, inside them (the index's text at once, lumbak's folders read
/// on every core, what's found shown as it comes). One worker: keys typed meanwhile only change
/// what it looks for next (the last of them).
fn find_files(q: String, how: Search) {
    ASKED.fetch_add(1, Ordering::AcqRel);
    let mut f = FIND.lock().unwrap();
    f.0 = Some((q, how));
    if std::mem::replace(&mut f.1, true) {
        return;
    }
    std::thread::spawn(|| loop {
        let ((q, how), asked) = {
            let mut f = FIND.lock().unwrap();
            match f.0.take() {
                Some(r) => (r, ASKED.load(Ordering::Acquire)),
                None => break f.1 = false,
            }
        };
        let stale = || ASKED.load(Ordering::Acquire) != asked;
        let send = |list: Vec<(String, String)>| {
            *FOUND.lock().unwrap() = Some((q.clone(), list));
            _ = slint::invoke_from_event_loop(|| {});
        };
        // Paths both sources found: once (the index's first).
        let merge = |a: &[(String, String)], b: &[crawl::Hit]| -> Vec<(String, String)> {
            let mut seen: HashSet<String> = a.iter().map(|x| x.0.to_lowercase()).collect();
            a.iter().cloned().chain(b.iter().filter(|h| !finder::junk(&h.path) && seen.insert(h.path.to_lowercase())).map(|h| (h.path.clone(), h.name.clone()))).collect()
        };
        let trees = crawl::trees();
        match how.inside(&q) {
            Some(text) => {
                // Typing on: wait for a pause before reading thousands of files.
                std::thread::sleep(Duration::from_millis(150));
                if stale() {
                    continue;
                }
                let indexed = if how.index { finder::content(text, FILES) } else { Vec::new() };
                send(indexed.clone());
                let mine = crawl::content(&trees, text, FILES, how.max_bytes, &stale, &mut |h| send(merge(&indexed, h)));
                if !stale() {
                    send(merge(&indexed, &mine));
                }
            }
            None => {
                // More than shown: `found` ranks them by name, then drops the apps' own shortcuts.
                // Folders first (the user's own, then the index's), then files: `found` ranks them
                // by name, earlier first among equals.
                let mut indexed = finder::user_folders();
                if how.index {
                    indexed.extend(finder::folders(&q, 10));
                    indexed.extend(finder::files(&q, 30));
                }
                let mut seen = HashSet::new();
                indexed.retain(|x| seen.insert(x.0.to_lowercase()));
                send(merge(&indexed, &crawl::names(&trees, &q, 30)));
            }
        }
    });
}

/// A search inside files going on stops (Start closed).
fn stop_finding() {
    ASKED.fetch_add(1, Ordering::AcqRel);
}

impl Start {
    /// The Start tile was clicked, on the dock whose bar is at `bar` (screen px): open or close.
    pub fn toggle(&mut self, apps: &mut Apps, bar: RECT, tile_x: i32, at: &menu::At, s: &Settings) {
        // The press on the tile already closed it (app.rs closes popups on any press on a dock):
        // that click, and only that one, must not open it again. (A window of time alone made the
        // next quick clicks do nothing until it ran out.)
        let just_closed = self.closed.take().is_some_and(|t| t.elapsed() < Duration::from_millis(500));
        if self.open.is_some() {
            self.close();
            self.closed = None;
            return;
        }
        if just_closed {
            return;
        }
        self.show(apps, bar, tile_x, at, s);
    }

    pub fn show(&mut self, apps: &mut Apps, bar: RECT, tile_x: i32, at: &menu::At, s: &Settings) {
        self.close();
        if let Some((d, _)) = self.dying.take() {
            self.park(d);
        }
        let kind = match s.start_menu.as_str() {
            "grid" => Kind::Grid,
            "full" => Kind::Full,
            "win10" => Kind::Tiles,
            "win8" => Kind::Win8,
            _ => Kind::Classic,
        };
        let pic_px = (48.0 * at.scale).round();
        let frequent = s.start_frequent;
        let recent = s.start_recent;
        if !frequent {
            self.freq.clear(); // not even until the worker's data arrives
        }
        // Windows 8.1's Apps view sorts by use: it wants more of them than a menu's list.
        let want = if kind == Kind::Win8 { 30 } else { 10 };
        std::thread::spawn(move || {
            // Only what changed since the last open is read again (startdata's stamps, a few ms):
            // the Apps folder and the Start Menu trees (~250 ms together) almost never have.
            let mut cache = CACHE.lock().unwrap();
            let (stamp, used) = (startdata::apps_stamp(), startdata::used_stamp());
            let (mut c, fresh) = match cache.take() {
                Some(c) if c.stamp == stamp => (c, false),
                _ => {
                    let (all, targets): (Vec<(String, String)>, Vec<String>) = core::all_apps_targets().into_iter().map(|(n, k, t)| ((n, k), t)).unzip();
                    (Cache { stamp, used: None, all, targets, freq: Vec::new(), n: 0 }, true)
                }
            };
            let tree = fresh.then(|| startdata::programs_tree(&c.all));
            if frequent && (c.used != Some(used) || fresh || c.n != want) {
                (c.freq, c.used, c.n) = (startdata::frequent(want, &c.all), Some(used), want);
            }
            let freq = if frequent { c.freq.clone() } else { Vec::new() };
            // Windows' "Recently added": up to 3, new for a week.
            let recent = if recent { startdata::recently_added(&c.all, 7, 3) } else { Vec::new() };
            let d = Data { pins: startdata::start_pins(&c.all), freq, tree, pic: startdata::user_picture(pic_px as _), name: startdata::display_name(), sizes: startdata::tile_sizes(), picks: startdata::search_picks(), recent };
            let list = fresh.then(|| (c.all.clone(), Index::new(c.all.iter().zip(&c.targets).map(|((n, k), t)| (n.as_str(), k.as_str(), t.as_str())))));
            *cache = Some(c);
            drop(cache);
            *DATA.lock().unwrap() = Some(d);
            if list.is_some() {
                *LIST.lock().unwrap() = list;
            }
            _ = slint::invoke_from_event_loop(|| {}); // wakes the UI thread: `frame` picks it up
        });
        // The last window, kept hidden, when there is one: no new window, DIB or Slint tree.
        let (ui, mut layer) = match self.spare.take() {
            Some(w) => w,
            None => {
                let (ui, win) = platform::create(|| StartUi::new().unwrap());
                ui.show().unwrap();
                (ui, Layered::new(win))
            }
        };
        let accent = crate::widgets::util::accent(&s);
        // The full one is always dark: light text over its dark backdrop; classic too (Windows 7's
        // glass is dark, its right column white text).
        ui.set_colors(menu::colors(kind == Kind::Grid && crate::bar::glass::is_light(&s.glass), accent));
        let es = crate::lang::is_es(&s.lang);
        let t = crate::lang::tr(es);
        // Windows' settings: read again if they changed (on a thread; here by the first keys).
        winsettings::refresh();
        self.load_sets(es);
        if self.glyphs.len() > 256 {
            self.glyphs.clear();
        }
        self.search = Search::new(s);
        ui.set_hint(if kind == Kind::Classic { t("Search programs and files", "Buscar programas y archivos") } else { t("Type to search", "Escribe para buscar") }.into());
        let user = core::user_name();
        // Windows 8.1 writes the name big and light (start.slint); the others 14 px semibold.
        let (name_px, name_wt) = if kind == Kind::Win8 { (20.0, 300) } else { (14.0, 600) };
        let name_w = crate::widgets::text_w(&user, name_px, name_wt).ceil().min(260.0);
        ui.set_user(user.into());
        // Hibernate only while it's on (powercfg /h): one quick powrprof call.
        let nsub = SUB.len() - !startdata::can_hibernate() as usize;
        let shut_label = t("Shut down", "Apagar");
        let shut_w = (10.0 + crate::widgets::text_w(shut_label, 12.0, 400) + 12.0).ceil();
        if kind == Kind::Classic {
            ui.set_pane_x(PANE[0]);
            ui.set_pane_y(PANE[1]);
            ui.set_pane_w(PANE[2]);
            ui.set_pane_h(PANE[3]);
            ui.set_more_y(MORE_Y);
            ui.set_places_x(PLACE_X);
            ui.set_places_w(PLACE_W);
            ui.set_seps(ModelRc::new(VecModel::from(PLACE_SEPS.iter().map(|&j| place_y(j) - 5.0).collect::<Vec<_>>())));
            ui.set_shut_label(shut_label.into());
            ui.set_shut_w(shut_w);
            ui.set_arrow_w(ARROW_W);
            let sub = SUB[..nsub].iter().enumerate().map(|(k, p)| StartPlace { y: sub_row(k), label: t(p.0, p.1).into(), icon: "".into() });
            ui.set_sub(ModelRc::new(VecModel::from(sub.collect::<Vec<_>>())));
            ui.set_sub_sep(sub_row(SUB_SEP) - 4.0);
            let [x, y, h] = Geo { shut_w, ..Geo::CLASSIC }.sub(nsub);
            ui.set_sub_x(x);
            ui.set_sub_y(y);
            ui.set_sub_w(SUB_W);
            ui.set_sub_h(h);
        }
        if kind == Kind::Grid {
            ui.set_pane_x(G_PANEL[0]);
            ui.set_pane_y(G_PANEL[1]);
            ui.set_pane_w(G_PANEL[2]);
            ui.set_pane_h(G_PANEL[3]);
            ui.set_places_x(g_places_x());
        }
        if matches!(kind, Kind::Tiles | Kind::Grid) {
            let ([x, y, w, h], row) = if kind == Kind::Grid { Geo::GRID } else { Geo::TILES }.tsub();
            let top = if kind == Kind::Grid { 4.0 } else { 0.0 };
            let sub = flyout(kind).iter().enumerate().map(|(k, p)| StartPlace { y: top + k as f32 * row, label: t(p.0, p.1).into(), icon: p.2.into() });
            ui.set_sub(ModelRc::new(VecModel::from(sub.collect::<Vec<_>>())));
            ui.set_sub_x(x);
            ui.set_sub_y(y);
            ui.set_sub_w(w);
            ui.set_sub_h(h);
        }
        ui.set_power(ModelRc::new(VecModel::from(POWER.iter().map(|p| SharedString::from(p.2)).collect::<Vec<_>>())));
        let k = at.scale;
        let (mut g, pos, size) = layout_at(kind, &s.start_position, tile_x, bar, at.edge, at.mon, k, name_w);
        g.shut_w = if kind == Kind::Classic { shut_w } else { 0.0 };
        // Windows 8.1's power menu: under its button, which depends on the screen's width.
        if kind == Kind::Win8 {
            let ([x, y, w, h], row) = g.tsub();
            let sub = TSUB.iter().enumerate().map(|(k, p)| StartPlace { y: 8.0 + k as f32 * row, label: t(p.0, p.1).into(), icon: p.2.into() });
            ui.set_sub(ModelRc::new(VecModel::from(sub.collect::<Vec<_>>())));
            ui.set_sub_x(x);
            ui.set_sub_y(y);
            ui.set_sub_w(w);
            ui.set_sub_h(h);
        }
        ui.set_kind(kind as i32);
        // Grid and Windows 10 rise a little from the dock's side as they fade in (start.slint).
        let away = if kind == Kind::Grid { 40.0 } else { 14.0 };
        ui.set_slide(if matches!(kind, Kind::Grid | Kind::Tiles) { if at.up { away } else { -away } } else { 0.0 });
        ui.set_box_x(g.pad);
        ui.set_box_y(g.pad_y);
        ui.set_box_w(g.w);
        ui.set_box_h(g.h);
        ui.set_search_x(g.search[0]);
        ui.set_search_y(g.search[1]);
        ui.set_search_w(g.search[2]);
        ui.set_cell_w(g.cell_w);
        ui.set_cell_h(g.cell_h);
        ui.set_icon_size(g.icon);
        ui.set_thumb_x(match kind {
            Kind::Tiles => T_X - 10.0,
            Kind::Grid => g.list_x + g.cell_w + 2.0,
            _ => g.list_x + g.cols as f32 * g.cell_w + 4.0,
        });
        ui.set_power_x(g.power_x);
        ui.set_power_y(g.power_y);
        ui.set_user_x(g.user[0]);
        ui.set_user_y(g.user[1]);
        ui.set_user_w(g.user[2]);
        ui.set_label_x(g.label[0]);
        ui.set_label_y(g.label[1]);
        ui.set_label_w(g.label[2]);
        // Windows 8.1: the Start screen first, not scrolled, nothing pressed; (a kept window shows
        // what the last open left in these).
        ui.set_view(0);
        ui.set_scroll(0.0);
        ui.set_tile_down(-1);
        ui.set_arrow_lit(false);
        ui.set_bar_w(0.0);
        ui.set_more_label("".into());
        layer.place(pos, size, k);
        layer.solid(); // a kept window last faded out letting clicks through
        let (tile_model, head_model) = (Rc::new(VecModel::default()), Rc::new(VecModel::default()));
        ui.set_tiles(ModelRc::from(tile_model.clone()));
        ui.set_tile_heads(ModelRc::from(head_model.clone()));
        self.open = Some(Open { ui, layer, g, scale: k, hz: at.hz, es, q: String::new(), hits: Vec::new(), app_score: 0, res: Vec::new(), files: Vec::new(), inside: false, lines: Vec::new(), tree: false, expanded: HashSet::new(), sub: false, nsub: if matches!(kind, Kind::Tiles | Kind::Grid | Kind::Win8) { flyout(kind).len() } else { nsub }, top: 0, wheel: 0, pos: 0.0, first: 0, tick: Instant::now(), sel: 0, hot: None, fresh: true, ctx: false, tiles: Vec::new(), picked: false, tile_model: tile_model.clone(), tile_keys: Vec::new(), head_model: head_model.clone(), head_keys: Vec::new(), reveal: Vec::new(), purge: None, view: View::Start, sx: 0.0, sx_to: 0.0, max_sx: 0.0, sortable: frequent, bar, edge: at.edge, peek: false });
        self.peeked = None;
        self.face();
        self.filter(apps);
        // Drawn before it shows: a kept window must not flash what it showed last time.
        let Some(o) = &mut self.open else { return };
        o.layer.render();
        o.layer.show(true);
        o.layer.take_focus();
        o.layer.activate();
    }

    pub fn close(&mut self) {
        stop_finding();
        if let Some(o) = self.open.take() {
            self.closed = Some(Instant::now());
            // Grid and full fade out first (the window lets clicks through meanwhile).
            if o.g.kind != Kind::Classic && !o.fresh {
                o.ui.set_leaving(true);
                o.ui.set_shown(false);
                o.layer.click_through();
                self.dying = Some((o, Instant::now()));
            } else {
                self.park(o);
            }
        }
    }

    /// Hide a closed window and keep it for the next open, back at its starting point. The full
    /// one is dropped: its monitor-sized DIB is too much memory to keep for a rare open.
    fn park(&mut self, o: Open) {
        if matches!(o.g.kind, Kind::Full | Kind::Win8) {
            return;
        }
        o.layer.show(false);
        o.layer.forward(Msg::Leave, o.scale); // no hover left over from the last pointer
        // `leaving` off first: with both off nothing animates (start.slint).
        o.ui.set_leaving(false);
        o.ui.set_shown(false);
        let Open { ui, layer, .. } = o;
        self.spare = Some((ui, layer));
    }

    /// Start pins changed (its context menu): read them again and redraw the list.
    pub fn reload_pins(&mut self, apps: &mut Apps) {
        let all: Vec<(String, String)> = self.apps.iter().map(|(n, k, _)| (n.clone(), k.clone())).collect();
        self.pins = startdata::start_pins(&all);
        self.sizes = startdata::tile_sizes();
        self.relist();
        self.rows(apps);
    }

    /// The context menu this window asked for is gone: after a pick, close. Dismissed by a click
    /// outside Start, Start goes too (as Windows'); by Esc or a click on Start, it takes the focus
    /// back. Without the focus it would never hear the next click elsewhere (`Msg::Deactivate`)
    /// and stay open: if Windows doesn't give it back, close.
    pub fn menu_done(&mut self, picked: bool) {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE};
        use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetForegroundWindow};
        let Some(o) = self.open.as_mut().filter(|o| o.ctx) else { return };
        o.ctx = false;
        let mut p = POINT::default();
        unsafe { _ = GetCursorPos(&mut p) };
        let g = o.g;
        let (x, y) = ((p.x - o.layer.pos.x) as f32 / o.scale - g.pad, (p.y - o.layer.pos.y) as f32 / o.scale - g.pad_y);
        let on_start = x >= 0.0 && x < g.w && y >= 0.0 && y < g.h;
        let esc = unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } != 0;
        if picked || !(on_start || esc) {
            return self.close();
        }
        o.layer.take_focus();
        if unsafe { GetForegroundWindow() } != o.layer.hwnd {
            self.close();
        }
    }

    /// Back above the dock (which raises itself on pointer entry), for the layouts that sit on the
    /// bar or cover it (Windows 10's, 8.1's, the full one): the dock's window would draw over their
    /// edge. The others stand clear of the bar and stay under the dock, so the hovered app's name
    /// shows over them as the previews do. Not while Windows 8.1's lets the bar up over it.
    pub fn raise(&self) {
        if let Some(o) = self.open.as_ref().filter(|o| !o.peek && matches!(o.g.kind, Kind::Tiles | Kind::Win8 | Kind::Full)) {
            o.layer.raise();
        }
    }

    /// Windows 8.1: Some(true) when the bar is to be brought up over Start now (the pointer reached
    /// the bar's edge of the screen). Start goes back over it by itself.
    pub fn take_peek(&mut self) -> Option<bool> {
        self.peeked.take()
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn owns(&self, h: HWND) -> bool {
        self.open.as_ref().is_some_and(|o| o.layer.hwnd == h)
    }

    /// Input on its window. A pick closes it first, then runs: what it opens isn't disturbed by
    /// our window going away. A right click on an app or a file: what app.rs shows the menu of.
    pub fn msg(&mut self, m: Msg, apps: &mut Apps) -> Option<Ctx> {
        let o = self.open.as_mut()?;
        let (mut go, mut close, mut refilter, mut relist, mut moved) = (None, false, false, false, false);
        let mut ctx = None;
        let g = o.g;
        o.layer.forward(m, o.scale); // the search field's clicks and drags
        match m {
            Msg::Move(x, y) => {
                o.hot = o.hot_at(x, y);
                if let Some(Hot::Row(i)) = o.hot {
                    o.sel = i;
                }
                o.picked = matches!(o.hot, Some(Hot::Row(_)));
                if g.kind == Kind::Win8 {
                    self.peeked = o.edge(x, y).or(self.peeked);
                }
            }
            Msg::Leave => {
                (o.hot, o.picked) = (None, false);
                o.ui.set_tile_down(-1);
            }
            // The transparent margin lets clicks through (and that deactivates us): only the box is
            // ours. The full one is all box: a press on nothing in it closes it.
            Msg::Down(btn, wx, wy) => {
                // Our context menu has the activation and this window never takes it on a click:
                // take it, so the menu sees it lost it and closes.
                if o.ctx {
                    o.layer.take_focus();
                }
                let (x, y) = (wx as f32 / o.scale - g.pad, wy as f32 / o.scale - g.pad_y);
                close = (!(x >= 0.0 && x < g.w && y >= 0.0 && y < g.h) && o.hot_at(wx, wy) != Some(Hot::User)) || (g.kind == Kind::Full && o.hot_at(wx, wy).is_none() && !g.in_search(x, y));
                // Windows 8.1: a pressed tile shrinks a little until the button is let go.
                if g.kind == Kind::Win8 && btn == Button::Left {
                    if let Some(Hot::Tile(i)) = o.hot_at(wx, wy) {
                        o.ui.set_tile_down(i as i32);
                    }
                }
            }
            Msg::Up(Button::Left, x, y) => {
                o.ui.set_tile_down(-1);
                go = o.hot_at(x, y);
                o.sub &= go.is_some(); // a click on nothing closes the power submenu
            }
            Msg::Up(Button::Right, x, y) => {
                o.ui.set_tile_down(-1);
                if let Some(Hot::Row(i)) = o.hot_at(x, y) {
                    o.sel = i;
                    ctx = if o.listing() {
                        o.lines.get(i).filter(|l| l.folder.is_none() && !l.head).map(|l| Ctx::App(l.key.clone(), l.name.clone()))
                    } else {
                        // Apps and files (a Settings page has nothing to act on).
                        match o.res.get(i) {
                            Some(&Res::App(a)) => Some(Ctx::App(self.apps[a].1.clone(), self.apps[a].0.clone())),
                            Some(&Res::File(f)) => Some(Ctx::File(o.files[f].0.clone(), o.files[f].1.clone())),
                            _ => None,
                        }
                    };
                    o.ctx = ctx.is_some();
                } else if let Some(Hot::Tile(i)) = o.hot_at(x, y) {
                    ctx = o.tiles.get(i).map(|t| Ctx::App(t.key.clone(), t.name.clone()));
                    o.ctx = ctx.is_some();
                }
            }
            // Windows 8.1 scrolls sideways (up is left); `frame` glides `sx` to it.
            Msg::Wheel(d, ..) if g.kind == Kind::Win8 => {
                o.sx_to = (o.sx_to - d as f32 / 120.0 * W8_NOTCH).clamp(0.0, o.max_sx);
            }
            Msg::Wheel(d, ..) => {
                // The lists: 3 rows a notch; the full one's grid: 1. What doesn't make a row yet is
                // kept for the next turn: a touchpad's small parts of a notch scrolled nothing.
                let step = if g.kind == Kind::Full { 1 } else { 3 };
                let max = o.total().div_ceil(g.cols).saturating_sub(g.rows) as i32;
                o.wheel += d * step;
                let rows = o.wheel / 120;
                o.wheel -= rows * 120;
                o.top = ((o.top / g.cols) as i32 - rows).clamp(0, max) as usize * g.cols;
                moved = true;
            }
            // Windows 8.1: Left / Right scroll the tiles or walk the apps, Down / Up go between the
            // two screens (and walk the apps), Esc steps back: the search, the Apps view, then it
            // closes. The search field gets what it gets in the other menus.
            Msg::Key(key) if g.kind == Kind::Win8 => {
                let is = |v: VIRTUAL_KEY| key == v.0 as u32;
                let held = |v: VIRTUAL_KEY| unsafe { GetKeyState(v.0 as i32) < 0 };
                let (ctrl, shift) = (held(VK_CONTROL), held(VK_SHIFT));
                let sideways = is(VK_LEFT) || is(VK_RIGHT);
                let to_field = [VK_BACK, VK_DELETE, VK_HOME, VK_END, VK_SHIFT, VK_CONTROL].iter().any(|&v| is(v)) || (ctrl && (0x41..=0x5a).contains(&key)) || (sideways && (ctrl || shift || !o.q.is_empty()));
                let in_apps = o.view == View::Apps;
                let n = o.total();
                if to_field {
                    o.layer.key(key, true);
                } else if is(VK_ESCAPE) {
                    if o.sub {
                        o.sub = false; // the power menu first
                    } else if !o.q.is_empty() {
                        o.q.clear();
                        o.ui.set_query("".into());
                        refilter = true;
                    } else if in_apps {
                        o.view = View::Start;
                        refilter = true;
                    } else {
                        close = true;
                    }
                } else if is(VK_RETURN) {
                    if in_apps && o.sel < n {
                        go = Some(Hot::Row(o.sel));
                    }
                } else if is(VK_DOWN) && !in_apps {
                    o.view = View::Apps;
                    refilter = true;
                } else if is(VK_UP) && in_apps && o.sel == 0 && o.q.is_empty() {
                    o.view = View::Start;
                    refilter = true;
                } else if in_apps && n > 0 && (is(VK_DOWN) || is(VK_UP) || sideways) {
                    let by = if sideways { g.rows } else { 1 };
                    // Nothing marked yet: the first arrow marks the app, the next ones move.
                    if o.marked() {
                        o.sel = if is(VK_DOWN) || is(VK_RIGHT) { (o.sel + by).min(n - 1) } else { o.sel.saturating_sub(by) };
                    }
                    o.picked = true;
                    o.reveal_app();
                    moved = true;
                } else if sideways {
                    o.sx_to = (o.sx_to + if is(VK_RIGHT) { W8_NOTCH } else { -W8_NOTCH }).clamp(0.0, o.max_sx);
                }
            }
            Msg::Key(key) => {
                let is = |v: VIRTUAL_KEY| key == v.0 as u32;
                let held = |v: VIRTUAL_KEY| unsafe { GetKeyState(v.0 as i32) < 0 };
                let (ctrl, shift) = (held(VK_CONTROL), held(VK_SHIFT));
                // The search field takes the editing keys, the modifiers, Ctrl+letter shortcuts and
                // Left / Right (caret, words, selection) once there is text or Ctrl / Shift is down.
                let in_column = matches!(o.hot, Some(Hot::Place(_) | Hot::Power(_) | Hot::Arrow | Hot::More));
                let sideways = is(VK_LEFT) || is(VK_RIGHT);
                let to_field = [VK_BACK, VK_DELETE, VK_HOME, VK_END, VK_SHIFT, VK_CONTROL].iter().any(|&v| is(v))
                    || (ctrl && (0x41..=0x5a).contains(&key))
                    || (sideways && (ctrl || shift || (!o.q.is_empty() && !in_column)));
                let side = g.cols > 1 && sideways;
                let classic = g.kind == Kind::Classic;
                let col = if classic { column(o.hot, VIRTUAL_KEY(key as u16)) } else { None };
                // Classic, as Windows 7: Down past the list's last row reaches "All Programs" /
                // "Back" / "See more results"; there Up goes back, Enter or Right opens it.
                let at_more = classic && o.hot == Some(Hot::More);
                if to_field {
                    o.layer.key(key, true);
                } else if at_more && is(VK_UP) {
                    o.hot = None;
                    o.sel = o.total().saturating_sub(1).max(o.head());
                    let r = o.sel / g.cols;
                    o.top = (o.top / g.cols).min(r).max((r + 1).saturating_sub(g.rows)) * g.cols;
                    moved = true;
                } else if at_more && (is(VK_RETURN) || is(VK_RIGHT)) {
                    go = Some(Hot::More);
                } else if at_more && is(VK_DOWN) {
                } else if let Some(h) = col {
                    o.hot = h;
                } else if classic && is(VK_DOWN) && o.sel + 1 >= o.total() {
                    o.hot = Some(Hot::More);
                    moved = true;
                } else if is(VK_ESCAPE) {
                    // Classic: the power submenu, then All Programs go first.
                    if o.sub {
                        o.sub = false;
                    } else if o.tree && o.q.is_empty() {
                        go = Some(Hot::More);
                    } else {
                        close = true;
                    }
                } else if is(VK_RETURN) {
                    go = match o.hot {
                        Some(h @ (Hot::Place(_) | Hot::Power(_) | Hot::Arrow | Hot::Sub(_))) if g.kind == Kind::Classic => Some(h),
                        _ if o.sel < o.total() => Some(Hot::Row(o.sel)),
                        _ if g.kind == Kind::Classic && !o.q.is_empty() => Some(Hot::More), // no match: "See more results"
                        _ => None,
                    };
                } else if (is(VK_DOWN) || is(VK_UP) || side) && o.total() > 0 {
                    let by = if side { 1 } else { g.cols };
                    // Nothing marked yet (Windows 10's and the grid's own list): the first arrow
                    // marks the cell Enter opens, the next ones move. Classic's search header
                    // isn't a stop.
                    if o.marked() {
                        o.sel = if is(VK_DOWN) || is(VK_RIGHT) { (o.sel + by).min(o.total() - 1) } else { o.sel.saturating_sub(by).max(o.head()) };
                    }
                    o.skip_heads(is(VK_DOWN) || is(VK_RIGHT));
                    o.picked = true;
                    let r = o.sel / g.cols;
                    o.top = (o.top / g.cols).min(r).max((r + 1).saturating_sub(g.rows)) * g.cols;
                    moved = true;
                }
            }
            Msg::KeyUp(key) => o.layer.key(key, false),
            Msg::Char(c) => {
                if let Some(c) = char::from_u32(c).filter(|c| !c.is_control()) {
                    o.layer.text(c);
                }
            }
            Msg::Deactivate => close = !o.ctx,
            _ => {}
        }
        // What the field holds now (typed, pasted, cut, deleted...).
        let text = o.ui.get_query();
        if text.as_str() != o.q {
            o.q = text.to_string();
            refilter = true;
        }
        // Classic: a folder opens / closes in place, "All Programs" / "Back" swaps the list, the
        // arrow opens / closes the power submenu, × empties the search.
        match go {
            Some(Hot::Row(i)) if o.listing() && o.lines[i].folder.is_some() => {
                let k = o.lines[i].key.clone();
                if !o.expanded.remove(&k) {
                    o.expanded.insert(k);
                }
                (go, relist) = (None, true);
            }
            Some(Hot::More) if o.q.is_empty() => {
                o.tree = !o.tree;
                (go, refilter) = (None, true); // `filter` picks the rows' size
            }
            Some(Hot::Clear) => {
                o.q.clear();
                (go, refilter) = (None, true);
            }
            Some(Hot::Arrow) => (go, o.sub) = (None, !o.sub),
            // Windows 8.1's round arrow: Start to Apps and back (back drops the search too); the
            // sort button: by name / most used.
            Some(Hot::Apps) => {
                if o.view == View::Apps {
                    o.view = View::Start;
                    o.q.clear();
                    o.ui.set_query("".into());
                } else {
                    o.view = View::Apps;
                }
                (go, refilter) = (None, true);
            }
            Some(Hot::Sort) => {
                self.by_use = !self.by_use;
                (go, refilter) = (None, true);
            }
            // The search button: the Apps view, where its box takes the typing.
            Some(Hot::Find) => {
                o.view = View::Apps;
                (go, refilter) = (None, true);
            }
            _ => {}
        }
        // A setting opens its own way (winsettings.rs); picked for this query, it goes first
        // for it next time, as an app does.
        let setting = match go {
            Some(Hot::Row(i)) if !o.listing() => match o.res.get(i) {
                Some(&Res::Page(p)) => self.sets.as_ref().and_then(|s| s.cat.list.get(p)).cloned(),
                _ => None,
            },
            _ => None,
        };
        if let Some(s) = setting.as_ref().filter(|_| !o.q.trim().is_empty()) {
            self.picks.record(&o.q, &set_key(&s.name));
            startdata::save_search_picks(self.picks.clone());
        }
        let (launch, power) = match go {
            Some(Hot::Row(i)) if o.listing() => (Some(o.lines[i].key.clone()), None),
            Some(Hot::Row(i)) => match o.res.get(i) {
                Some(&Res::App(a)) => {
                    // Remembered for this query's ranking next time.
                    if !o.q.trim().is_empty() {
                        self.picks.record(&o.q, &self.apps[a].1);
                        startdata::save_search_picks(self.picks.clone());
                    }
                    (Some(self.apps[a].1.clone()), None)
                }
                Some(&Res::Page(_)) => (None, None), // `setting`
                Some(&Res::File(f)) => (Some(o.files[f].0.clone()), None),
                _ => (Some(more_url(&self.search, &o.q)), None),
            },
            Some(Hot::More) => (Some(more_url(&self.search, &o.q)), None), // See more results
            Some(Hot::Place(j)) => (Some(PLACES[j].3.to_string()), None),
            Some(Hot::User) => (Some("ms-settings:yourinfo".to_string()), None),
            Some(Hot::Power(k)) => (None, Some(POWER[k].3)),
            Some(Hot::Tile(i)) => (o.tiles.get(i).map(|t| t.key.clone()), None),
            Some(Hot::Rail(k)) => (Some(launchers(g.kind)[k].3.to_string()), None),
            Some(Hot::Sub(k)) if g.kind != Kind::Classic => (None, Some(flyout(g.kind)[k].3)),
            Some(Hot::Sub(k)) => (None, Some(SUB[k].2)),
            _ => (None, None),
        };
        if close || launch.is_some() || power.is_some() || setting.is_some() {
            self.close();
            if let Some(a) = launch {
                core::launch(a);
            }
            if let Some(s) = setting {
                winsettings::open(&s.open);
            }
            match power {
                // What Windows' "Switch user" runs (disconnects to the sign-in screen). Home
                // editions don't have it: the lock screen, where another user signs in.
                Some("switch") => {
                    let exe = format!(r"{}\System32\tsdiscon.exe", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
                    if std::path::Path::new(&exe).exists() { core::launch(exe) } else { core::power("lock") }
                }
                Some("hibernate") => startdata::hibernate(),
                Some(p) => core::power(p),
                None => {}
            }
        } else if refilter {
            self.filter(apps);
        } else if relist {
            self.relist();
            self.rows(apps);
        } else if moved {
            self.rows(apps);
        } else {
            o.sync(apps);
        }
        ctx
    }

    /// Icons arrived (`Apps::take_icons`): show them.
    pub fn icons(&mut self, apps: &mut Apps) {
        self.rows(apps);
    }

    /// Re-run the search (typing, a fresh list): `appsearch`'s ranking (name, program file, id,
    /// aliases; initials, scattered letters, a typo), back to the top.
    fn filter(&mut self, apps: &mut Apps) {
        let by_use = self.by_use;
        let Some(o) = &mut self.open else { return };
        // Ties go to what was picked for this query before, then to the most used.
        let q = fold(o.q.trim());
        let (list, picks) = (&self.apps, &self.picks);
        let used: Vec<String> = self.freq.iter().map(|f| fold(&f.name)).collect();
        // After the prefix: inside files only (the last name search's files go: they're not that).
        let inside = self.search.inside(&o.q).is_some();
        if inside != o.inside {
            (o.inside, o.files) = (inside, Vec::new());
        }
        let found = if inside {
            Vec::new()
        } else {
            let picked = picks.for_query(&q);
            self.index.search_scored(&o.q, |i| {
                let freq = used.iter().position(|f| *f == list[i].2).map_or(0, |p| 100 - 3 * p.min(30) as i32);
                picked.get(list[i].1.as_str()).copied().unwrap_or(0) + freq
            })
        };
        o.app_score = found.iter().map(|h| h.1).max().unwrap_or(0);
        o.hits = found.into_iter().map(|h| h.0).collect();
        if o.g.kind == Kind::Win8 {
            // Typing goes to the Apps view; its list is every app, by name or the most used first
            // (then the rest A–Z), and it starts from its left edge.
            if !o.q.is_empty() {
                o.view = View::Apps;
            } else if by_use && o.sortable {
                let rank = |i: usize| self.freq.iter().position(|f| fold(&f.name) == self.apps[i].2).unwrap_or(usize::MAX);
                o.hits.sort_by_cached_key(|&i| rank(i));
            }
            (o.sx, o.sx_to) = (0.0, 0.0);
        }
        if o.q.trim().is_empty() {
            o.files.clear();
        } else {
            find_files(o.q.clone(), self.search.clone());
        }
        self.results();
        let Some(o) = &mut self.open else { return };
        o.regeo();
        (o.top, o.pos, o.sel) = (0, 0.0, o.head());
        self.relist();
        self.rows(apps);
    }

    /// The settings to search: Windows' own once they are read, else the table in `es`'s language.
    fn load_sets(&mut self, es: bool) {
        match winsettings::current() {
            Some(cat) if self.sets.as_ref().is_some_and(|s| Arc::ptr_eq(&s.cat, &cat)) => {}
            Some(cat) => self.sets = Some(Sets { es, cat }),
            None if self.sets.as_ref().is_some_and(|s| s.es == es) => {}
            None => self.sets = Some(Sets { es, cat: Arc::new(Catalog::new(finder::pages(es))) }),
        }
    }

    /// The search's cells: the apps found, the settings, the files (`Open::files`), each
    /// group under its heading where the list has them (classic always, as Windows 7's
    /// "Programs (N)"; Windows 10's and the grid's once there is more than apps), then "Search
    /// files for …" (not on classic, whose "See more results" is that, nor Windows 8.1's).
    /// The settings before the apps when one of them is what was typed (a word of it) and no
    /// app is (letters of it at most): "Add or remove programs" isn't under an app that merely
    /// has those letters. Nothing typed: every app (the full one's and Windows 8.1's lists).
    fn results(&mut self) {
        // Windows' settings may have been read since the menu opened.
        if let Some(es) = self.open.as_ref().map(|o| o.es) {
            self.load_sets(es);
        }
        let Some(o) = &mut self.open else { return };
        o.res.clear();
        if o.q.trim().is_empty() {
            o.res.extend(o.hits.iter().map(|&a| Res::App(a)));
            return;
        }
        let t = crate::lang::tr(o.es);
        // A whole page before a setting inside one, among equals; what was picked for this
        // query before, first.
        let found: Vec<(usize, i32)> = match &self.sets {
            Some(s) if !o.inside => {
                let picked = self.picks.for_query(&fold(o.q.trim()));
                let list = &s.cat.list;
                s.cat.index.search_scored(&o.q, |i| {
                    let pick = if picked.is_empty() { 0 } else { picked.get(set_key(&list[i].name).as_str()).copied().unwrap_or(0) };
                    pick + if list[i].page { 25 } else { 0 }
                })
            }
            _ => Vec::new(),
        };
        let first = found.iter().map(|f| f.1).max().unwrap_or(0) >= STRONG && o.app_score < STRONG;
        let pages: Vec<usize> = found.into_iter().take(if o.hits.is_empty() { SETS_ALONE } else { SETS }).map(|f| f.0).collect();
        let classic = o.g.kind == Kind::Classic;
        let heads = classic || (matches!(o.g.kind, Kind::Tiles | Kind::Grid) && (!pages.is_empty() || !o.files.is_empty()));
        let mut groups: [(&str, Vec<Res>); 3] = [
            (if classic { t("Programs", "Programas") } else { t("Apps", "Aplicaciones") }, o.hits.iter().map(|&a| Res::App(a)).collect()),
            (t("Settings", "Configuración"), pages.into_iter().map(Res::Page).collect()),
            (t("Files", "Archivos"), (0..o.files.len()).map(Res::File).collect()),
        ];
        if first {
            groups.swap(0, 1);
        }
        for (name, cells) in groups {
            if cells.is_empty() {
                continue;
            }
            if heads {
                // Windows 7 counts them; 10 and 11 don't.
                o.res.push(Res::Head(if classic { format!("{name} ({})", cells.len()) } else { name.to_string() }));
            }
            o.res.extend(cells);
        }
        if !matches!(o.g.kind, Kind::Classic | Kind::Win8) {
            o.res.push(Res::More);
        }
    }

    /// The file search's answer, if it is for what is typed now: the files by how well their
    /// name matches (the latest changed first among equals), the apps' own shortcuts (on the
    /// desktop...) left out, the first `FILES`; into the list without moving it.
    fn found(&mut self, apps: &mut Apps) {
        let Some((q, list)) = FOUND.lock().unwrap().take() else { return };
        let Some(o) = &mut self.open else { return };
        if q != o.q {
            return;
        }
        let names: HashSet<&str> = self.apps.iter().map(|a| a.2.as_str()).collect();
        let list: Vec<(String, String)> = list
            .into_iter()
            .filter_map(|(path, name)| {
                // Explorer shows a shortcut without its extension.
                let link = std::path::Path::new(&path).extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk") || e.eq_ignore_ascii_case("url"));
                let name = if link { std::path::Path::new(&name).file_stem().map_or(name.clone(), |s| s.to_string_lossy().into_owned()) } else { name };
                (!(link && names.contains(fold(&name).as_str()))).then_some((path, name))
            })
            .collect();
        o.files = if o.inside {
            list.into_iter().take(FILES).collect() // by where the text is: the order found
        } else {
            let index = Index::new(list.iter().map(|(p, n)| (n.as_str(), p.as_str(), "")));
            index.search(&q, |i| 30 - i.min(30) as i32).into_iter().take(FILES).map(|i| list[i].clone()).collect()
        };
        // The selection stays on its cell, wherever that is now: the files bring headings in
        // above it (Windows 10's and the grid's have none while there are only apps), and kept
        // by its place it moved to the cell before, which Enter then opened.
        let (sel, kept) = (o.sel, o.res.get(o.sel).cloned());
        self.results();
        let Some(o) = &mut self.open else { return };
        o.sel = kept.and_then(|k| o.res.iter().position(|r| *r == k)).unwrap_or(sel).min(o.total().saturating_sub(1));
        o.skip_heads(true);
        self.rows(apps);
    }

    /// Classic's list while not searching: home, or All Programs with its expanded folders.
    /// Windows 10's and the grid's: every app under its letter.
    fn relist(&mut self) {
        let Some(o) = &mut self.open else { return };
        match o.g.kind {
            Kind::Classic => {
                o.lines = if o.tree { Vec::new() } else { home(&self.pins, &self.freq) };
                if o.tree {
                    flat(&self.tree, "", 0, &o.expanded, &mut o.lines);
                }
            }
            Kind::Tiles | Kind::Grid => {
                o.lines = if o.q.is_empty() { lettered(&self.tree, &o.expanded, &self.recent, if o.es { "Agregadas recientemente" } else { crate::lang::en("Recently added") }) } else { Vec::new() };
                // A folder opening keeps the selection on it (`filter` sends it to the top first).
                o.sel = o.sel.min(o.lines.len().saturating_sub(1));
                o.skip_heads(true);
            }
            _ => {}
        }
    }

    /// The user's picture (or their initial); classic: and name in its right column.
    fn face(&self) {
        let Some(o) = &self.open else { return };
        let px = ((match o.g.kind {
            Kind::Classic => 48.0,
            Kind::Win8 => 40.0,
            _ => 30.0,
        }) * o.scale)
            .round() as u32;
        let pic = self.pic.as_ref().filter(|(w, h, p)| *w > 0 && *h > 0 && p.len() >= (w * h * 4) as usize);
        o.ui.set_pic(pic.map_or_else(Image::default, |(w, h, p)| Image::from_rgba8(resample::resize(p, *w, *h, px, px))));
        let name = if self.name.is_empty() { core::user_name() } else { self.name.clone() };
        o.ui.set_initial(name.chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default().into());
        if matches!(o.g.kind, Kind::Tiles | Kind::Grid) {
            // The grid's sit in a row (start.slint places them by index); the rail's at their y.
            let y = |k: usize| if o.g.kind == Kind::Tiles { rail_y(k + 1) } else { G_PLACES_Y };
            let rail = launchers(o.g.kind).iter().enumerate().map(|(k, p)| StartPlace { y: y(k), label: if o.es { p.1 } else { crate::lang::en(p.0) }.into(), icon: p.2.into() });
            o.ui.set_places(ModelRc::new(VecModel::from(rail.collect::<Vec<_>>())));
            return;
        }
        if o.g.kind != Kind::Classic {
            return;
        }
        let places: Vec<StartPlace> = PLACES.iter().enumerate().map(|(j, p)| StartPlace { y: place_y(j), label: if j == 0 { name.as_str() } else if o.es { p.1 } else { crate::lang::en(p.0) }.into(), icon: "".into() }).collect();
        o.ui.set_places(ModelRc::new(VecModel::from(places)));
    }

    /// The cells on screen (icons asked only for these), the scrollbar, the highlights.
    fn rows(&mut self, apps: &mut Apps) {
        let Some(o) = &mut self.open else { return };
        let g = o.g;
        if g.kind == Kind::Win8 {
            return self.win8_view(apps);
        }
        let px = (g.icon * o.scale).round() as u32;
        let n = o.total();
        let (es, listing) = (o.es, o.listing());
        let t = crate::lang::tr(es);
        let search = match (self.search.inside(&o.q), es) {
            (Some(t), true) => format!("Buscar dentro de archivos: “{t}”"),
            (Some(t), false) => format!("Search inside files for “{t}”"),
            (None, true) => format!("Buscar archivos: “{}”", o.q),
            (None, false) => format!("Search files for “{}”", o.q),
        };
        let (list, sets, glyphs) = (&self.apps, self.sets.as_ref().map(|s| &s.cat.list), &mut self.glyphs);
        // A setting's glyph, in the rows' text colour: black on classic's white pane.
        let fg = if g.kind == Kind::Classic { slint::Color::from_rgb_u8(0, 0, 0) } else { o.ui.get_colors().fg };
        let small = g.icon <= 20.0;
        let is_new = |k: &str| self.recent.iter().any(|p| p.key == k); // "Recently added"
        // From the row `pos` is in, one more than fit: while gliding the next one comes in (the
        // list is clipped to its rows in start.slint).
        o.first = o.pos.floor() as usize * g.cols;
        let pos = o.pos;
        let v: Vec<StartRow> = (o.first..n.min(o.first + g.cols * (g.rows + 1)))
            .map(|i| {
                let (x, y) = (g.list_x + (i % g.cols) as f32 * g.cell_w, g.list_y + ((i / g.cols) as f32 - pos) * g.cell_h);
                let row = |label: &str, img| StartRow { x, y, indent: 0.0, label: label.into(), img, search: false, folder: false, open: false, sep: false, head: false, recent: false };
                if listing {
                    let l = &o.lines[i];
                    let img = if l.folder.is_some() || l.head { Image::default() } else { apps.icon_at(&l.key, px) };
                    // Programs_indent=-5: a level is the icon's 20 px less 5.
                    return StartRow { indent: l.depth as f32 * 15.0, folder: l.folder.is_some(), open: l.folder == Some(true), sep: l.sep, head: l.head, recent: !l.head && l.folder.is_none() && is_new(&l.key), ..row(&l.name, img) };
                }
                match &o.res[i] {
                    Res::Head(h) => StartRow { head: true, ..row(h, Image::default()) },
                    &Res::App(a) => StartRow { recent: is_new(&list[a].1), ..row(&list[a].0, apps.icon_at(&list[a].1, px)) },
                    // A setting: its own glyph, as Windows shows it (`set_icon`).
                    &Res::Page(p) => match sets.and_then(|l| l.get(p)) {
                        Some(s) => row(&s.name, set_icon(s, px, small, fg, glyphs, apps)),
                        None => row("", Image::default()),
                    },
                    &Res::File(f) => row(&o.files[f].1, apps.icon_at(&o.files[f].0, px)),
                    Res::More => StartRow { search: true, ..row(&search, Image::default()) },
                }
            })
            .collect();
        o.ui.set_rows(ModelRc::new(VecModel::from(v)));
        o.ui.set_list_top(g.list_y);
        o.ui.set_list_h(g.rows as f32 * g.cell_h);
        if matches!(g.kind, Kind::Tiles | Kind::Grid) {
            let tg = if g.kind == Kind::Grid { &G_GEO } else { &T_GEO };
            let (tiles, heads) = tile_cells(tg, &self.pins, &self.freq, t("Pinned", "Fijadas"), t("Most used", "Más usadas"));
            let tpx = (32.0 * o.scale).round() as u32;
            let cell = |c: &Tile| StartTile { x: c.x, y: c.y, w: c.w, h: c.h, label: c.name.as_str().into(), ..Default::default() };
            let cells = tiles.iter().map(|c| (c.key.clone(), cell(c))).collect();
            let heads = heads.into_iter().map(|(y, l)| (l.clone(), StartTile { y, label: l.into(), ..Default::default() })).collect();
            let fading = keep(&o.tile_model, &mut o.tile_keys, &mut o.reveal, cells) | keep(&o.head_model, &mut o.head_keys, &mut o.reveal, heads);
            if fading && o.purge.is_none() {
                o.purge = Some(Instant::now());
            }
            // Icons: asked for each tile still without one (they arrive later: `icons`).
            for (i, k) in o.tile_keys.iter().enumerate() {
                let r = o.tile_model.row_data(i).unwrap();
                if r.img.size().width == 0 {
                    let img = apps.icon_at(k, tpx);
                    if img.size().width > 0 {
                        o.tile_model.set_row_data(i, StartTile { img, ..r });
                    }
                }
            }
            o.retile();
        }
        if o.ui.get_query().as_str() != o.q {
            o.ui.set_query(o.q.as_str().into()); // the × / a new search: the field follows
        }
        // Classic's bottom row: ▸ "All Programs", ◂ "Back", or (typing) 🔍 "See more results".
        let (more, kind) = if g.kind != Kind::Classic { ("", 0) } else if !listing { (t("See more results", "Ver más resultados"), 2) } else if o.tree { (t("Back", "Atrás"), 1) } else { (t("All Programs", "Todos los programas"), 0) };
        o.ui.set_more_label(more.into());
        o.ui.set_all_label(if listing { t("All", "Todas") } else { t("Results", "Resultados") }.into());
        o.ui.set_more_kind(kind);
        let rows = n.div_ceil(g.cols);
        let h = g.rows as f32 * g.cell_h;
        let thumb = if rows > g.rows { (h * g.rows as f32 / rows as f32).max(24.0) } else { 0.0 };
        o.ui.set_thumb_h(thumb);
        o.ui.set_thumb_y(g.list_y + if rows > g.rows { (h - thumb) * o.pos / (rows - g.rows) as f32 } else { 0.0 });
        o.sync(apps);
    }

    /// Windows 8.1: draw the screen shown, scrolled `sx`. The Start screen: the tiles in content
    /// coordinates (start.slint scrolls them; `keep` glides one that moves or changes size), their
    /// logos, the scrollbar. Apps: the columns on screen, their x already scrolled.
    fn win8_view(&mut self, apps: &mut Apps) {
        let Some(o) = &mut self.open else { return };
        let (g, sc) = (o.g, o.scale);
        let t = crate::lang::tr(o.es);
        let n = o.total();
        if o.ui.get_query().as_str() != o.q {
            o.ui.set_query(o.q.as_str().into()); // the arrow / Esc: the field follows
        }
        let start = o.view == View::Start;
        o.ui.set_view(o.view as i32);
        o.ui.set_heading(if start { t("Start", "Inicio") } else { t("Apps", "Aplicaciones") }.into());
        let right = if start {
            let (tiles, heads, right) = w8_cells(&g, &self.pins, &self.freq, &self.sizes, t("Pinned", "Fijadas"), t("Most used", "Más usadas"));
            let cell = |c: &Tile| StartTile { x: c.x, y: c.y, w: c.w, h: c.h, label: c.name.as_str().into(), ..Default::default() };
            let cells = tiles.iter().map(|c| (c.key.clone(), cell(c))).collect();
            let heads = heads.into_iter().map(|(x, y, l)| (l.clone(), StartTile { x, y, label: l.into(), ..Default::default() })).collect();
            let fading = keep(&o.tile_model, &mut o.tile_keys, &mut o.reveal, cells) | keep(&o.head_model, &mut o.head_keys, &mut o.reveal, heads);
            if fading && o.purge.is_none() {
                o.purge = Some(Instant::now());
            }
            // Logos: asked for each tile whose own isn't the size its tile wants (they arrive
            // later: `icons`; a tile that was resized wants another size).
            for (i, k) in o.tile_keys.iter().enumerate() {
                let r = o.tile_model.row_data(i).unwrap();
                let px = ((if r.w < 100.0 { W8_ICON_S } else { W8_ICON }) * sc).round() as u32;
                if r.img.size().width != px {
                    let img = apps.icon_at(k, px);
                    if img.size().width > 0 {
                        // Its colour from its icon (Windows 8.1's desktop tiles); the accent for a grey one.
                        let bg = w8_color(&img);
                        o.tile_model.set_row_data(i, StartTile { bg: bg.unwrap_or_default(), tinted: bg.is_some(), img, ..r });
                    }
                }
            }
            o.retile();
            right
        } else {
            let pitch = W8_APP_W + W8_APP_GAP;
            let first = ((o.sx - W8_LEFT) / pitch).floor().max(0.0) as usize * g.rows;
            let last = n.min(first + ((g.w / pitch).ceil() as usize + 2) * g.rows);
            o.first = first;
            let px = (W8_APP_ICON * sc).round() as u32;
            let (list, sets, glyphs) = (&self.apps, self.sets.as_ref().map(|s| &s.cat.list), &mut self.glyphs);
            let fg = slint::Color::from_rgb_u8(255, 255, 255); // on the accent: white, as the names
            let is_new = |k: &str| self.recent.iter().any(|p| p.key == k); // "Recently added"
            let v: Vec<StartRow> = (first..last)
                .filter_map(|i| {
                    // No headings nor "search files" cell here: apps, settings and files in a row.
                    let (label, key, setting) = match *o.res.get(i)? {
                        Res::App(a) => (list[a].0.as_str(), list[a].1.as_str(), None),
                        Res::Page(p) => {
                            let s = sets?.get(p)?;
                            (s.name.as_str(), "", Some(s))
                        }
                        Res::File(f) => (o.files[f].1.as_str(), o.files[f].0.as_str(), None),
                        _ => return None,
                    };
                    let img = match setting {
                        Some(s) => set_icon(s, px, false, fg, glyphs, apps),
                        None => apps.icon_at(key, px),
                    };
                    let (x, y) = (W8_LEFT + (i / g.rows) as f32 * pitch - o.sx, g.list_y + (i % g.rows) as f32 * g.cell_h);
                    Some(StartRow { x, y, indent: 0.0, label: label.into(), img, search: false, folder: false, open: false, sep: false, head: false, recent: matches!(o.res[i], Res::App(_)) && is_new(key) })
                })
                .collect();
            o.ui.set_rows(ModelRc::new(VecModel::from(v)));
            o.ui.set_list_top(g.list_y);
            o.ui.set_list_h(g.rows as f32 * g.cell_h);
            W8_LEFT + n.div_ceil(g.rows) as f32 * pitch - W8_APP_GAP
        };
        // How far it scrolls: to the last column, with the left margin on its right too.
        o.max_sx = (right + W8_LEFT - g.w).max(0.0);
        (o.sx_to, o.sx) = (o.sx_to.min(o.max_sx), o.sx.min(o.max_sx));
        o.ui.set_scroll(o.sx);
        // The thin scrollbar along the bottom, between the margins.
        let track = g.w - 2.0 * W8_LEFT;
        let thumb = if o.max_sx > 0.0 && track > 0.0 { (track * g.w / (o.max_sx + g.w)).max(24.0).min(track) } else { 0.0 };
        o.ui.set_bar_w(thumb);
        o.ui.set_bar_x(W8_LEFT + if o.max_sx > 0.0 { (track - thumb) * o.sx / o.max_sx } else { 0.0 });
        // The sort button's label (Apps view; with the most used list on).
        let label = match (start, o.sortable, self.by_use) {
            (false, true, true) => t("by most used", "por más usadas"),
            (false, true, false) => t("by name", "por nombre"),
            _ => "",
        };
        o.ui.set_more_label(label.into());
        o.sync(apps);
    }

    /// After Slint's timers ran: fresh data, then draw.
    pub fn frame(&mut self, apps: &mut Apps) {
        // The scroll glides to its row: ~95 % of the way in 130 ms, at any frame rate.
        let glide = self.open.as_mut().is_some_and(|o| {
            let target = (o.top / o.g.cols) as f32;
            let dt = o.tick.elapsed().as_secs_f32().min(1.0 / o.hz.max(30) as f32);
            o.tick = Instant::now();
            // Windows 8.1 scrolls sideways, in px: the same glide, a little slower.
            let side = o.sx != o.sx_to;
            if side {
                o.sx = o.sx_to + (o.sx - o.sx_to) * (-dt / 0.06).exp();
                if (o.sx - o.sx_to).abs() < 0.5 {
                    o.sx = o.sx_to;
                }
            }
            if o.pos == target {
                return side;
            }
            o.pos = target + (o.pos - target) * (-dt / 0.045).exp();
            if (o.pos - target).abs() < 0.005 {
                o.pos = target;
            }
            true
        });
        if glide {
            self.rows(apps);
        }
        let data = DATA.lock().unwrap().take();
        if let Some(d) = data {
            (self.pins, self.freq, self.pic, self.name, self.sizes, self.recent) = (d.pins, d.freq, d.pic, d.name, d.sizes, d.recent);
            // Read once: after that this process is the only one writing them.
            if self.picks.0.is_empty() {
                self.picks = d.picks;
            }
            if let Some(t) = d.tree {
                self.tree = t;
            }
            self.face();
            self.filter(apps);
        }
        let fresh = LIST.lock().unwrap().take();
        if let Some((list, index)) = fresh {
            self.index = index;
            self.apps = list
                .into_iter()
                .map(|(n, k)| {
                    let f = fold(&n);
                    (n, k, f)
                })
                .collect();
            // Classic's list doesn't show these until something is typed (and that re-filters):
            // don't send it back to the top meanwhile.
            if !self.open.as_ref().is_some_and(|o| o.listing() && o.g.kind == Kind::Classic) {
                self.filter(apps);
            }
        }
        self.found(apps);
        let faded = self.dying.as_mut().is_some_and(|(d, since)| {
            d.layer.render();
            since.elapsed() >= Duration::from_millis(160)
        });
        if let Some((d, _)) = self.dying.take_if(|_| faded) {
            self.park(d);
        }
        let Some(o) = &mut self.open else { return };
        o.layer.render();
        if std::mem::take(&mut o.fresh) {
            o.ui.set_shown(true);
        }
        // Drawn faded out once: now they fade in. Gone ones done fading: dropped.
        let revealed = std::mem::take(&mut o.reveal);
        for k in &revealed {
            for (m, keys) in [(&o.tile_model, &o.tile_keys), (&o.head_model, &o.head_keys)] {
                if let Some(i) = keys.iter().position(|x| x == k) {
                    m.set_row_data(i, StartTile { gone: false, ..m.row_data(i).unwrap() });
                }
            }
        }
        // And they take clicks from now on: the hit-test tiles had them as gone (0 wide), and
        // nothing else may redraw the rows to fix that (the data came before this first frame,
        // the icons were cached): every tile stayed dead to the pointer.
        if !revealed.is_empty() {
            o.retile();
        }
        if o.purge.is_some_and(|t| t.elapsed() >= Duration::from_millis(220)) {
            o.purge = None;
            o.drop_gone();
        }
    }

    /// The refresh rate to animate at while it fades in or out (None: still).
    pub fn animating(&self) -> Option<u32> {
        self.open.as_ref().filter(|o| o.fresh || !o.reveal.is_empty() || o.purge.is_some() || o.pos != (o.top / o.g.cols) as f32 || o.sx != o.sx_to || o.layer.win.has_active_animations()).map(|o| o.hz).or(self.dying.as_ref().map(|d| d.0.hz))
    }
}

impl Open {
    /// The hit-test tiles from the drawn rows: a fading-out one takes no clicks.
    fn retile(&mut self) {
        self.tiles = self.tile_keys.iter().enumerate().map(|(i, k)| {
            let r = self.tile_model.row_data(i).unwrap();
            Tile { x: r.x, y: r.y, w: if r.gone { 0.0 } else { r.w }, h: r.h, key: k.clone(), name: r.label.to_string() }
        }).collect();
    }

    /// Rows that finished fading out (`keep`) leave the models.
    fn drop_gone(&mut self) {
        for (m, keys) in [(&self.tile_model, &mut self.tile_keys), (&self.head_model, &mut self.head_keys)] {
            for i in (0..keys.len()).rev() {
                if m.row_data(i).is_some_and(|r| r.gone) && !self.reveal.contains(&keys[i]) {
                    m.remove(i);
                    keys.remove(i);
                }
            }
        }
        self.retile();
    }

    /// The list marks the cell Enter opens: classic's and the full one's always; the others'
    /// while searching (the first result, as Windows' Start marks its best match: unmarked, the
    /// first arrow down went to the second), their own lists once the pointer or the keys
    /// picked a cell.
    fn marked(&self) -> bool {
        self.picked || !matches!(self.g.kind, Kind::Tiles | Kind::Grid | Kind::Win8) || !self.q.is_empty()
    }

    /// Nothing typed (all but the full one): the list is `lines`, not search results.
    fn listing(&self) -> bool {
        !matches!(self.g.kind, Kind::Full | Kind::Win8) && self.q.is_empty()
    }

    /// Headings (Windows 10's letters, the search's groups) aren't stops: from `sel`, on in that
    /// direction (back at an end).
    fn skip_heads(&mut self, mut down: bool) {
        let mut i = self.sel;
        while self.is_head(i) {
            if down {
                i += 1;
            } else if i > 0 {
                i -= 1;
            } else {
                (down, i) = (true, 1);
            }
        }
        self.sel = i.min(self.total().saturating_sub(1));
    }

    fn is_head(&self, i: usize) -> bool {
        if self.listing() { self.lines.get(i).is_some_and(|l| l.head) } else { matches!(self.res.get(i), Some(Res::Head(_))) }
    }

    /// Searching: 1 when the results start with a group's heading (the first stop is under it).
    fn head(&self) -> usize {
        (!self.listing() && self.is_head(0)) as usize
    }

    /// List cells: `lines` while not searching, else the results (`res`).
    fn total(&self) -> usize {
        if self.listing() { self.lines.len() } else { self.res.len() }
    }

    /// Classic: 16 px rows in All Programs and search results (Windows 7's), 32 px ones at home.
    fn regeo(&mut self) {
        if self.g.kind != Kind::Classic {
            return;
        }
        let g = if self.tree || !self.q.is_empty() { Geo::TREE } else { Geo::CLASSIC };
        self.g = Geo { shut_w: self.g.shut_w, ..g };
        self.ui.set_cell_h(self.g.cell_h);
        self.ui.set_icon_size(self.g.icon);
    }

    /// What's under window point (x, y) (physical px), list cells as absolute indexes.
    fn hot_at(&self, x: i32, y: i32) -> Option<Hot> {
        let (x, y) = (x as f32 / self.scale - self.g.pad, y as f32 / self.scale - self.g.pad_y);
        if self.g.kind == Kind::Win8 {
            return self.w8_hot(x, y);
        }
        let sub = if matches!(self.g.kind, Kind::Tiles | Kind::Grid) { self.g.tsub_hit(x, y) } else { self.g.sub_hit(x, y, self.nsub) };
        if let Some(k) = sub.filter(|_| self.sub) {
            return Some(Hot::Sub(k));
        }
        // Windows 10's tiles hide while typing; the grid's pins stay.
        if self.g.kind == Kind::Grid || (self.g.kind == Kind::Tiles && self.q.is_empty()) {
            if let Some(i) = self.tiles.iter().position(|t| x >= t.x && x < t.x + t.w && y >= t.y && y < t.y + t.h) {
                return Some(Hot::Tile(i));
            }
        }
        match self.g.hit(x, y)? {
            Hot::Row(r) => {
                // The row under the pointer where the list is drawn (it may be gliding).
                let i = ((y - self.g.list_y) / self.g.cell_h + self.pos).floor() as usize * self.g.cols + r % self.g.cols;
                (i < self.total() && i >= self.head() && !self.is_head(i)).then_some(Hot::Row(i))
            }
            Hot::Clear => (!self.q.is_empty()).then_some(Hot::Clear),
            h => Some(h),
        }
    }

    /// Windows 8.1: what's under box point (x, y): a control, an app (Apps view, scrolled `sx`),
    /// a tile (Start screen; the tiles are in content coordinates).
    fn w8_hot(&self, x: f32, y: f32) -> Option<Hot> {
        if let Some(k) = self.g.tsub_hit(x, y).filter(|_| self.sub) {
            return Some(Hot::Sub(k));
        }
        let in_apps = self.view == View::Apps;
        if let Some(h) = self.g.w8_ctl(in_apps, self.sortable, x, y) {
            return Some(h);
        }
        if in_apps {
            return self.g.w8_app_at(self.sx, x, y).filter(|&i| i < self.total()).map(Hot::Row);
        }
        let cx = x + self.sx;
        self.tiles.iter().position(|t| cx >= t.x && cx < t.x + t.w && y >= t.y && y < t.y + t.h).map(Hot::Tile)
    }

    /// Windows 8.1 Update: the pointer at the bar's edge of the screen (window px `wx`, `wy`,
    /// physical) brings the bar up over Start; leaving the bar's band (into the screen) puts Start
    /// back over it. Some(true) / Some(false) when that changes (app.rs raises the docks on true).
    fn edge(&mut self, wx: i32, wy: i32) -> Option<bool> {
        let (w, h) = (self.g.w * self.scale, self.g.h * self.scale);
        let (sx, sy) = (self.layer.pos.x + wx, self.layer.pos.y + wy);
        let (at_edge, off_bar) = match self.edge {
            Position::Bottom => (wy as f32 >= h - 2.0, sy < self.bar.top),
            Position::Top => (wy <= 1, sy >= self.bar.bottom),
            Position::Left => (wx <= 1, sx >= self.bar.right),
            Position::Right => (wx as f32 >= w - 2.0, sx < self.bar.left),
        };
        if !self.peek && at_edge {
            self.peek = true;
            return Some(true);
        }
        if self.peek && off_bar {
            self.peek = false;
            self.layer.raise();
            return Some(false);
        }
        None
    }

    /// Windows 8.1's Apps view: scroll just enough to bring the picked app's column into view.
    fn reveal_app(&mut self) {
        let pitch = W8_APP_W + W8_APP_GAP;
        let x0 = (self.sel / self.g.rows) as f32 * pitch; // from the first column's left edge
        let shown = self.g.w - 2.0 * W8_LEFT;
        if x0 < self.sx_to {
            self.sx_to = x0;
        } else if x0 + W8_APP_W > self.sx_to + shown {
            self.sx_to = x0 + W8_APP_W - shown;
        }
        self.sx_to = self.sx_to.clamp(0.0, self.max_sx);
    }

    fn sync(&self, apps: &mut Apps) {
        let n = |v: Option<usize>| v.map_or(-1, |v| v as i32);
        // Classic: the right column (pointer or keyboard) takes the selection off the list.
        let col = matches!(self.hot, Some(Hot::Place(_) | Hot::Power(_) | Hot::Arrow | Hot::More)) && self.g.kind == Kind::Classic;
        let lit = self.sel.checked_sub(self.first).filter(|&r| r < self.g.cols * (self.g.rows + 1) && self.sel < self.total() && !col && self.marked());
        self.ui.set_tile_lit(n(match self.hot {
            Some(Hot::Tile(i)) => Some(i),
            _ => None,
        }));
        self.ui.set_lit(n(lit));
        let place = match self.hot {
            Some(Hot::Place(j) | Hot::Rail(j)) => Some(j),
            _ => None,
        };
        self.ui.set_place_lit(n(place));
        // A hovered place shows its own (shell) icon in the picture's frame, like Windows 7; its
        // glyph until that arrives or if it has none (ms-settings:). The user's name: the picture.
        // ponytail: resampled at each pointer move over a place (48 px: cheap); cache if it shows.
        let place = place.filter(|&j| j > 0 && self.g.kind == Kind::Classic);
        // shell: only: an ms-settings: URL would get its protocol handler's icon.
        let img = place.filter(|&j| PLACES[j].3.starts_with("shell:")).map_or_else(Image::default, |j| resample::square(&apps.icon(PLACES[j].3), (48.0 * self.scale).round() as u32));
        self.ui.set_pic_glyph(place.filter(|_| img.size().width == 0).map_or("", |j| PLACES[j].2).into());
        self.ui.set_pic_icon(img);
        self.ui.set_clear(!self.q.is_empty());
        self.ui.set_clear_lit(self.hot == Some(Hot::Clear));
        self.ui.set_user_lit(self.hot == Some(Hot::User));
        self.ui.set_more_lit(self.hot == Some(Hot::More));
        self.ui.set_shut_lit(match self.hot {
            Some(Hot::Power(_)) => 1,
            Some(Hot::Arrow) => 2,
            _ => 0,
        });
        self.ui.set_sub_open(self.sub);
        self.ui.set_sub_lit(n(match self.hot {
            Some(Hot::Sub(k)) => Some(k),
            _ => None,
        }));
        let pw = match self.hot {
            Some(Hot::Power(k)) => Some(k),
            _ => None,
        };
        self.ui.set_power_lit(n(pw));
        self.ui.set_power_label(pw.map_or("", |k| if self.es { POWER[k].1 } else { POWER[k].0 }).into());
        // Windows 8.1: the arrow and the sort button light up; the picked app (Apps view) is lit
        // once the pointer or the keys reached it, and the first one found while searching.
        if self.g.kind == Kind::Win8 {
            self.ui.set_arrow_lit(self.hot == Some(Hot::Apps));
            self.ui.set_more_lit(self.hot == Some(Hot::Sort));
            // Power (lit while its menu is open too) and search.
            self.ui.set_shut_lit(match self.hot {
                Some(Hot::Arrow) => 1,
                Some(Hot::Find) => 2,
                _ if self.sub => 1,
                _ => 0,
            });
            let lit = (self.view == View::Apps && self.marked() && self.sel < self.total()).then(|| self.sel.checked_sub(self.first)).flatten();
            self.ui.set_lit(n(lit));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_search_and_placement() {
        // Classic: rows, "All Programs", places past their line, shut down and its arrow.
        let c = Geo::CLASSIC;
        assert_eq!(c.hit(20.0, LIST_Y + 1.0), Some(Hot::Row(0)));
        assert_eq!(c.hit(20.0, LIST_Y + ROW_H * 2.5), Some(Hot::Row(2)));
        assert_eq!(c.hit(20.0, LIST_Y + ROW_H * ROWS as f32 + 1.0), None); // between the list and "All Programs"
        assert_eq!(c.hit(20.0, MORE_Y + 5.0), Some(Hot::More));
        assert_eq!(c.hit(20.0, SHUT_Y + 5.0), None); // the search line
        assert_eq!(c.hit(c.search[0] + c.search[2] - 5.0, SHUT_Y + 5.0), Some(Hot::Clear)); // its ×
        assert_eq!(c.hit(PLACE_X + 5.0, place_y(1) + 1.0), Some(Hot::Place(1)));
        for s in PLACE_SEPS {
            assert_eq!(c.hit(PLACE_X + 5.0, place_y(s) - 3.0), None); // the line
            assert_eq!(c.hit(PLACE_X + 5.0, place_y(s) + 1.0), Some(Hot::Place(s)));
        }
        assert_eq!(place_y(5) - place_y(4), PLACE_H + 10.0);
        assert_eq!(c.hit(SHUT_X + 5.0, SHUT_Y + 5.0), Some(Hot::Power(SHUTDOWN)));
        assert_eq!(POWER[SHUTDOWN].3, "shutdown");
        assert_eq!(c.hit(SHUT_X + c.shut_w + 5.0, SHUT_Y + 5.0), Some(Hot::Arrow));
        // The submenu: rows 22 tall, 7 px more past its line (after the third).
        let [sx, sy, sh] = c.sub(SUB.len());
        assert_eq!(c.sub_hit(sx + 5.0, sy + 3.0 + 22.0 * 2.0 + 1.0, SUB.len()), Some(2));
        assert_eq!(c.sub_hit(sx + 5.0, sy + 3.0 + 22.0 * 3.0 + 2.0, SUB.len()), None); // the line
        assert_eq!(c.sub_hit(sx + 5.0, sy + 3.0 + 22.0 * 3.0 + 8.0, SUB.len()), Some(3));
        assert_eq!(c.sub_hit(sx + 5.0, sy + 2.0, SUB.len()), None);
        let [_, sy5, _] = c.sub(5);
        assert_eq!(c.sub_hit(sx + 5.0, sy5 + sub_row(5) + 1.0, 5), None); // no Hibernate row
        assert_eq!(sy + sh, SHUT_Y - 2.0);
        let t = Geo::TREE;
        assert_eq!(t.hit(20.0, LIST_Y + TREE_H * 3.5), Some(Hot::Row(3)));
        // Everything in its place: lists over "All Programs" and its line, inside the pane; the
        // places over the submenu; the picture inside the window's top margin; bottom row in the box.
        assert!(LIST_Y + ROW_H * ROWS as f32 <= MORE_Y - 8.0 && LIST_Y + TREE_H * TREE_ROWS as f32 <= MORE_Y - 8.0);
        assert!(MORE_Y + MORE_H <= PANE[1] + PANE[3] && LIST_X + CELL_W + 7.0 <= RIGHT_X);
        assert!(place_y(PLACES.len() - 1) + PLACE_H <= sy && sx >= 0.0);
        assert!(c.pad_y + FRAME[1] >= 0.0 && FRAME[0] + 56.0 <= BOX_W);
        assert!(SHUT_Y > PANE[1] + PANE[3] && SHUT_Y + 24.0 <= BOX_H && SHUT_X + c.shut_w + ARROW_W <= BOX_W - 6.0);
        // The right column by keyboard.
        let last = PLACES.len() - 1;
        assert_eq!(column(None, VK_RIGHT), Some(Some(Hot::Place(0))));
        assert_eq!(column(Some(Hot::Row(3)), VK_DOWN), None); // the list's
        assert_eq!(column(Some(Hot::Place(0)), VK_UP), Some(Some(Hot::Place(0))));
        assert_eq!(column(Some(Hot::Place(last)), VK_DOWN), Some(Some(Hot::Power(SHUTDOWN))));
        assert_eq!(column(Some(Hot::Power(SHUTDOWN)), VK_RIGHT), Some(Some(Hot::Arrow)));
        assert_eq!(column(Some(Hot::Arrow), VK_UP), Some(Some(Hot::Place(last))));
        assert_eq!(column(Some(Hot::Place(2)), VK_LEFT), Some(None));
        assert_eq!(column(Some(Hot::Place(2)), VK_RIGHT), Some(Some(Hot::Place(2))));
        // Grid: the list on the left, the user over it, power at the strip's end, the folders in a
        // row at the panel's bottom; the flyout under power, inside the box.
        let g = Geo::GRID;
        assert_eq!(g.hit(g.list_x + 5.0, g.list_y + g.cell_h * 2.5), Some(Hot::Row(2)));
        assert_eq!(g.hit(G_LEFT + 40.0, g.list_y + 1.0), None); // the panel isn't the list
        assert_eq!(g.hit(g.user[0] + 5.0, g.user[1] + 5.0), Some(Hot::User));
        assert_eq!(g.hit(g.power_x + 5.0, g.power_y + 5.0), Some(Hot::Arrow));
        assert_eq!(g.hit(g_places_x() + G_PLACE * 6.0 + 5.0, G_PLACES_Y + 5.0), Some(Hot::Rail(6)));
        assert_eq!(g.hit(g_places_x() + G_PLACE + 38.0, G_PLACES_Y + 5.0), None); // between two
        assert!(g.list_y + g.rows as f32 * g.cell_h <= g.h && g.list_x + g.cell_w <= G_LEFT && g.user[0] + 38.0 + g.user[2] <= g.search[0]);
        assert!(g_places_x() >= G_PANEL[0] && G_PLACES_Y + 36.0 <= G_PANEL[1] + G_PANEL[3] && G_PANEL[0] + G_PANEL[2] <= G_W);
        assert!(G_GEO.x + 5.0 * G_GEO.w <= G_PANEL[0] + G_PANEL[2] && g.search[0] + g.search[2] < g.power_x);
        let ([fx, fy, fw, fh], _) = g.tsub();
        assert!(fx >= 0.0 && fx + fw <= G_W && fy + fh <= G_H && fy >= g.power_y + 36.0);
        assert_eq!((g.tsub_hit(fx + 5.0, fy + 5.0), g.tsub_hit(fx + 5.0, fy + fh - 5.0), g.tsub_hit(fx + 5.0, fy + 1.0)), (Some(0), Some(POWER.len() - 1), None));
        // Full: as many columns as fit, centred; the user beside the power row.
        let f = Geo::full(1920.0, 1000.0, 80.0);
        assert_eq!((f.cols, f.rows, f.list_x), (15, 7, 60.0));
        assert_eq!(f.hit(60.0 + 120.0 * 14.0 + 1.0, 129.0), Some(Hot::Row(14)));
        assert_eq!(f.hit(59.0, 129.0), None);
        assert_eq!(f.hit(f.power_x + 1.0, f.power_y + 1.0), Some(Hot::Power(0)));
        assert!(f.user[0] + 38.0 + f.user[2] < f.power_x && f.search[1] > f.power_y + 32.0);
        assert_eq!(fold("Música ÑU"), "musica nu");
        assert_eq!(url("a b&ñ"), "a%20b%26%C3%B1");
        let mon = RECT { left: 0, top: 0, right: 1000, bottom: 800 };
        let bar = RECT { left: 0, top: 740, right: 1000, bottom: 790 };
        let at = |kind, up, bar| {
            let (_, p, s) = layout(kind, "", 0, bar, up, mon, 1.0, 80.0);
            (p.x, p.y, s.cx, s.cy)
        };
        // Classic: 412 + 2 × 14 wide; 535 + 30 (the picture's overhang) + 14 tall.
        assert_eq!(at(Kind::Classic, true, bar), (-6, 740 - 6 - 579 + 14, 440, 579)); // tile at the left edge: box 8 px in, above the bar
        let x = |kind, place, tile| layout(kind, place, tile, bar, true, mon, 1.0, 80.0).1.x;
        assert_eq!(x(Kind::Classic, "", 300), 300 - 14); // box's left edge on the tile's
        assert_eq!(x(Kind::Classic, "", 990), 1000 - 440 + 14 - 8); // clamped at the right
        // The user's place wins over the button; the grid's own is the centre.
        assert_eq!(x(Kind::Classic, "left", 300), 8 - 14);
        assert_eq!(x(Kind::Classic, "center", 300), (1000 - 440) / 2);
        assert_eq!(x(Kind::Classic, "right", 300), 1000 - 440 + 14 - 8);
        assert_eq!(x(Kind::Grid, "button", 100), 100 - 14);
        assert_eq!(at(Kind::Grid, true, bar), ((1000 - 788) / 2, 740 - 6 - 668 + 14, 788, 668)); // centred
        assert_eq!(at(Kind::Full, true, bar), (0, 0, 1000, 740)); // all but the dock
        let top = RECT { left: 0, top: 10, right: 1000, bottom: 60 };
        assert_eq!(at(Kind::Full, false, top), (0, 60, 1000, 740));
        // Beside a bar at the left edge: its box next to the bar, its top on the Start tile's.
        let side = RECT { left: 10, top: 0, right: 60, bottom: 800 };
        let (_, p, s) = layout_at(Kind::Classic, "", 100, side, Position::Left, mon, 1.0, 80.0);
        assert_eq!((p.x + 14, p.y + Geo::CLASSIC.pad_y.round() as i32), (60 + 6, 100));
        assert!(p.y + s.cy - 14 <= 800 - 8);
        // ...at the right edge, left of it; full: the monitor but the bar's side.
        let side = RECT { left: 940, top: 0, right: 990, bottom: 800 };
        let (_, p, s) = layout_at(Kind::Classic, "", 100, side, Position::Right, mon, 1.0, 80.0);
        assert_eq!(p.x + s.cx - 14, 940 - 6);
        let (_, p, s) = layout_at(Kind::Full, "", 100, side, Position::Right, mon, 1.0, 80.0);
        assert_eq!((p.x, p.y, s.cx, s.cy), (0, 0, 940, 800));
        assert_eq!(at(Kind::Grid, false, top), ((1000 - 788) / 2, 60 + 6 - 14, 788, 668));
        // Under a top bar, the classic picture's top clears the bar.
        let (_, y, _, _) = at(Kind::Classic, false, top);
        assert!(y as f32 + Geo::CLASSIC.pad_y + FRAME[1] >= 60.0 + 4.0);
    }

    #[test]
    fn windows10_menu() {
        let p = |n: &str| Prog { name: n.into(), key: format!("k:{n}") };
        // The rail, bottom-aligned: user, three launchers, power; nothing over it (the hamburger).
        let g = Geo::TILES;
        assert_eq!(g.rail_hit(10.0, rail_y(0) + 1.0), Some(Hot::User));
        assert_eq!(g.rail_hit(10.0, rail_y(3) + 1.0), Some(Hot::Rail(2)));
        assert_eq!(g.rail_hit(10.0, T_H - 1.0), Some(Hot::Arrow));
        assert_eq!(g.rail_hit(10.0, 20.0), None);
        assert_eq!(g.rail_hit(T_RAIL + 1.0, T_H - 1.0), None);
        // The list is right of the rail, under the search strip; the flyout over the power button.
        assert_eq!(g.hit(T_LIST_X + 5.0, T_LIST_Y + 1.0), Some(Hot::Row(0)));
        assert_eq!(g.hit(T_LIST_X + 5.0, 10.0), None);
        let ([_, sy, _, sh], _) = g.tsub();
        assert_eq!(sy + sh, T_H - 48.0);
        assert_eq!((g.tsub_hit(5.0, sy + 1.0), g.tsub_hit(5.0, sy + 85.0), g.tsub_hit(T_SUB_W + 1.0, sy + 1.0)), (Some(0), Some(2), None));
        assert!(T_LIST_Y + T_ROWS as f32 * T_ROW <= T_H && T_LIST_X + T_CELL_W <= T_X && T_X + 3.0 * T_TILE + 2.0 * T_GAP <= T_W);
        // Letters: one heading per initial, "#" for the rest; folders among the programs A–Z, an
        // open one's programs under it.
        let app = |n: &str| Node::Item(Prog { name: n.into(), key: format!("k:{n}") });
        let tree = [Node::Folder { name: "Bits".into(), kids: vec![app("Verifier")] }, app("Alarmas"), app("Ápice"), app("Calc"), app("7-Zip")];
        let l = lettered(&tree, &HashSet::new(), &[], "New");
        assert_eq!(l.iter().map(|x| (x.name.as_str(), x.head)).collect::<Vec<_>>(), [("#", true), ("7-Zip", false), ("A", true), ("Alarmas", false), ("Ápice", false), ("B", true), ("Bits", false), ("C", true), ("Calc", false)]);
        let l = lettered(&tree, &HashSet::from(["\\Bits".to_string()]), &[], "New");
        assert_eq!(l.iter().filter(|x| !x.head).map(|x| (x.name.as_str(), x.depth)).collect::<Vec<_>>(), [("7-Zip", 0), ("Alarmas", 0), ("Ápice", 0), ("Bits", 0), ("Verifier", 1), ("Calc", 0)]);
        // Recently added: their own group first.
        let l = lettered(&tree, &HashSet::new(), &[Prog { name: "Calc".into(), key: "k:Calc".into() }], "New");
        assert_eq!(l.iter().take(4).map(|x| (x.name.as_str(), x.head)).collect::<Vec<_>>(), [("New", true), ("Calc", false), ("#", true), ("7-Zip", false)]);
        // Tiles: 3 columns 104 apart, a heading per group, the used ones minus the pinned.
        let (t, h) = tile_cells(&T_GEO, &[p("a"), p("b"), p("c"), p("d")], &[p("B"), p("x")], "Pinned", "Used");
        assert_eq!(t.iter().map(|c| (c.name.as_str(), c.x, c.y)).collect::<Vec<_>>(), [("a", T_X, 50.0), ("b", T_X + 104.0, 50.0), ("c", T_X + 208.0, 50.0), ("d", T_X, 154.0), ("x", T_X, 50.0 + 2.0 * 104.0 + 4.0 + T_HEAD)]);
        assert_eq!(h.iter().map(|(y, l)| (*y, l.as_str())).collect::<Vec<_>>(), [(14.0, "Pinned"), (50.0 + 2.0 * 104.0 + 4.0, "Used")]);
        assert!(tile_cells(&T_GEO, &[], &[], "a", "b").0.is_empty());
        assert!(t.iter().all(|c| c.y + T_TILE <= T_H));
    }

    #[test]
    fn windows81_screen() {
        let p = |n: &str| Prog { name: n.into(), key: format!("k:{n}") };
        // Rows of medium tiles: Microsoft's rule, 6 at most, 2 at least.
        assert_eq!((w8_rows(768.0), w8_rows(1032.0), w8_rows(2000.0), w8_rows(300.0)), (3, 5, 6, 2));
        // Sizes in units; unknown ones are medium.
        assert_eq!((w8_span("small"), w8_span("medium"), w8_span("wide"), w8_span("large"), w8_span("huge")), ((1, 1), (2, 2), (4, 2), (4, 4), (2, 2)));
        // Four smalls make a medium's square; mediums go two to a row, down the column, then the next one.
        assert_eq!(w8_pack(&[(1, 1); 4], 6), (vec![(0, 0), (1, 0), (0, 1), (1, 1)], 2));
        assert_eq!(w8_pack(&[(1, 1); 5], 6).0[4], (2, 0)); // the fifth: the next medium's square
        assert_eq!(w8_pack(&[(2, 2); 4], 6), (vec![(0, 0), (2, 0), (0, 2), (2, 2)], 4));
        assert_eq!(w8_pack(&[(2, 2); 7], 6).0[6], (4, 0));
        // A wide one first: the smalls under it, the medium beside them.
        assert_eq!(w8_pack(&[(4, 2), (1, 1), (1, 1), (2, 2)], 6), (vec![(0, 0), (0, 2), (1, 2), (2, 2)], 4));
        // A large one needs 4 rows; the next one goes beside it; with 4 rows (2 mediums) it still fits.
        assert_eq!(w8_pack(&[(4, 4), (4, 4)], 6), (vec![(0, 0), (4, 0)], 8));
        assert_eq!(w8_pack(&[(4, 4)], 4), (vec![(0, 0)], 4));
        assert_eq!(w8_pack(&[(4, 4), (2, 2)], 4).0, vec![(0, 0), (4, 0)]);
        assert_eq!(w8_pack(&[], 6), (Vec::new(), 0));
        // The screen: 1366 × 768 minus nothing here.
        let g = Geo::win8(1366.0, 768.0, 80.0);
        let sizes: BTreeMap<String, String> = [("k:a", "wide"), ("k:b", "small"), ("k:c", "small")].map(|(k, v)| (k.to_string(), v.to_string())).into_iter().collect();
        let (t, h, right) = w8_cells(&g, &[p("a"), p("b"), p("c"), p("d")], &[p("B"), p("x")], &sizes, "Pinned", "Used");
        let cells = t.iter().map(|c| (c.name.as_str(), c.x, c.y, c.w, c.h)).collect::<Vec<_>>();
        // x = 120, first row 185; a wide 310 × 150; smalls 70 square, 80 apart; a medium 150 square
        // beside them; the second group 70 past the first's 310 (120 + 4 × 80 + 60 - 10 = 490 + 10),
        // its first tile wide.
        assert_eq!(cells, [("a", 120.0, 185.0, 310.0, 150.0), ("b", 120.0, 345.0, 70.0, 70.0), ("c", 200.0, 345.0, 70.0, 70.0), ("d", 280.0, 345.0, 150.0, 150.0), ("x", 500.0, 185.0, 310.0, 150.0)]);
        assert_eq!(h.iter().map(|(x, y, l)| (*x, *y, l.as_str())).collect::<Vec<_>>(), [(120.0, 145.0, "Pinned"), (500.0, 145.0, "Used")]);
        assert_eq!(right, 810.0);
        // The most used fill a column (3 rows of 2 mediums, the wide first one counting as 2); with
        // nothing pinned, two columns.
        let many: Vec<Prog> = (0..30).map(|i| p(&format!("u{i}"))).collect();
        assert_eq!(w8_cells(&g, &[p("a")], &many, &BTreeMap::new(), "P", "U").0.len(), 1 + 5);
        let (t, _, _) = w8_cells(&g, &[], &many, &BTreeMap::new(), "P", "U");
        assert_eq!((t.len(), t.iter().map(|c| c.x).fold(0.0, f32::max)), (11, 120.0 + 4.0 * 80.0 + 160.0));
        // Tile colours: a red icon gives a mid-dark red, a grey one none (the accent).
        let icon = |c: [u8; 4]| {
            let mut b = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(4, 4);
            b.make_mut_bytes().copy_from_slice(&c.repeat(16));
            Image::from_rgba8(b)
        };
        assert_eq!(w8_color(&icon([230, 30, 30, 255])), Some(slint::Color::from_rgb_u8(184, 24, 24)));
        assert_eq!((w8_color(&icon([128, 128, 128, 255])), w8_color(&icon([230, 30, 30, 0]))), (None, None));
        assert_eq!(w8_shade(255.0, 255.0, 200.0), slint::Color::from_rgb_u8(184, 184, 83)); // pale: saturated up to 0.55
        // Nothing pinned nor used: no tiles, no titles; the content ends at its left margin.
        let (t, h, right) = w8_cells(&g, &[], &[], &BTreeMap::new(), "a", "b");
        assert!(t.is_empty() && h.is_empty() && right == W8_LEFT);
        // A tile stays on the screen's rows: under a 6-unit grid the lowest ends above the arrow.
        assert!(cells.iter().all(|c| c.2 + c.4 <= g.h - 2.0 * W8_ARROW));
        // Controls: the user top right (Start only), the round arrow bottom left, the sort button (Apps only).
        assert_eq!(g.w8_ctl(false, false, g.user[0] + 5.0, 70.0), Some(Hot::User));
        assert_eq!(g.w8_ctl(true, true, g.user[0] + 5.0, 70.0), None);
        // Power and search right of the picture (centres 1240 and 1298 on 1366, as 8.1 Update's);
        // power's menu centred under it, inside the screen, its rows past an 8 px margin.
        assert_eq!((g.w8_ctl(false, false, 1240.0, 80.0), g.w8_ctl(false, false, 1298.0, 80.0), g.w8_ctl(true, false, 1240.0, 80.0)), (Some(Hot::Arrow), Some(Hot::Find), None));
        assert_eq!(g.w8_ctl(false, false, 1215.0, 80.0), None); // between the picture and power
        let ([sx, sy, sw, sh], _) = g.tsub();
        assert_eq!((sx, sy, sw, sh), (1160.0, 110.0, 160.0, 136.0));
        assert_eq!((g.tsub_hit(1200.0, sy + 4.0), g.tsub_hit(1200.0, sy + 9.0), g.tsub_hit(1200.0, sy + 8.0 + 2.0 * 40.0 + 1.0)), (None, Some(0), Some(2)));
        assert_eq!(flyout(Kind::Win8)[1].3, "shutdown");
        assert_eq!(g.w8_ctl(false, false, W8_LEFT + 5.0, g.power_y + 5.0), Some(Hot::Apps));
        assert_eq!(g.w8_ctl(true, true, 130.0, W8_SORT_Y + 5.0), Some(Hot::Sort));
        assert_eq!((g.w8_ctl(true, false, 130.0, W8_SORT_Y + 5.0), g.w8_ctl(false, true, 130.0, W8_SORT_Y + 5.0)), (None, None));
        assert!(g.power_y + W8_ARROW <= g.h && g.power_y > W8_TOP + 3.0 * 160.0 - W8_GAP);
        // Apps: columns of `rows` apps, 250 wide, 20 apart; scrolling moves them under the pointer.
        assert_eq!(g.rows, 11);
        assert_eq!(g.w8_app_at(0.0, 130.0, W8_TOP + 1.0), Some(0));
        assert_eq!(g.w8_app_at(0.0, 130.0 + 245.0, W8_TOP + 1.0), None); // between two columns
        assert_eq!(g.w8_app_at(0.0, 400.0, W8_TOP + 2.0 * W8_APP_H + 1.0), Some(11 + 2));
        assert_eq!(g.w8_app_at(270.0, 130.0, W8_TOP + 2.0 * W8_APP_H + 1.0), Some(11 + 2));
        assert_eq!((g.w8_app_at(0.0, 100.0, W8_TOP + 1.0), g.w8_app_at(0.0, 130.0, 100.0), g.w8_app_at(0.0, 130.0, W8_TOP + 11.0 * W8_APP_H + 1.0)), (None, None, None));
        assert!(g.search[0] + g.search[2] <= g.w - W8_LEFT && g.user[0] + 40.0 <= g.w);
        // Over the whole monitor, the bar too (the full one stops at the bar).
        let mon = RECT { left: 0, top: 0, right: 1000, bottom: 800 };
        let bar = RECT { left: 0, top: 740, right: 1000, bottom: 790 };
        let (g, pos, size) = layout(Kind::Win8, "", 300, bar, true, mon, 1.0, 80.0);
        assert_eq!((g.kind, pos.x, pos.y, size.cx, size.cy, g.w, g.h), (Kind::Win8, 0, 0, 1000, 800, 1000.0, 800.0));
        let top = RECT { left: 0, top: 10, right: 1000, bottom: 60 };
        assert_eq!((layout(Kind::Win8, "", 300, top, false, mon, 2.0, 80.0).1.y, layout(Kind::Full, "", 300, top, false, mon, 2.0, 80.0).1.y), (0, 60));
        assert_eq!(layout(Kind::Full, "", 300, bar, true, mon, 1.0, 80.0).2.cy, 740);
    }

    #[test]
    fn classic_lists() {
        let p = |n: &str| Prog { name: n.into(), key: format!("k:{n}") };
        // Pins, a line, the frequent ones not pinned (keys compared ignoring case).
        let v = home(&[p("a"), p("b")], &[p("B"), p("c")]);
        assert_eq!(v.iter().map(|l| (l.name.as_str(), l.sep)).collect::<Vec<_>>(), [("a", false), ("b", true), ("c", false)]);
        assert!(!home(&[p("a")], &[]).last().unwrap().sep); // no line under nothing
        assert_eq!(home(&[], &(0..20).map(|i| p(&i.to_string())).collect::<Vec<_>>()).len(), ROWS);
        // All Programs: an expanded folder's items under it, 1 deeper.
        let tree = [Node::Folder { name: "F".into(), kids: vec![Node::Item(p("x"))] }, Node::Item(p("y"))];
        let mut out = Vec::new();
        flat(&tree, "", 0, &HashSet::new(), &mut out);
        assert_eq!(out.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["F", "y"]);
        out.clear();
        flat(&tree, "", 0, &HashSet::from(["\\F".to_string()]), &mut out);
        assert_eq!(out.iter().map(|l| (l.name.as_str(), l.depth, l.folder)).collect::<Vec<_>>(), [("F", 0, Some(true)), ("x", 1, None), ("y", 0, None)]);
    }
}
