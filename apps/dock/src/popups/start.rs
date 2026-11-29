//! lumbak's own Start menu, drawn by us, in one of three layouts (`startMenu`):
//! - "classic": Windows 7's. A white pane: pinned programs, frequent ones, "All Programs" (the
//!   Start Menu folders, expanding in place), search results under "Programs (N)" while typing;
//!   the search line under it. On the glass to its right: the user's picture over the top edge
//!   (a hovered place's icon instead), places, shut down and its submenu. The keyboard walks both
//!   columns (Right / Left between them).
//! - "grid": a centred panel, search over a grid of every app A–Z, the user and power below.
//! - "full": the whole monitor but the dock, darkened; search, a big grid, user and power top right.
//!
//! Same life as the context menu (menu.rs): one `Layered` window made on open and dropped on close
//! (the full one is monitor-sized: nothing of it outlives the close); it takes the focus, so it gets
//! the keyboard and `Msg::Deactivate` (a click anywhere else, Alt+Tab...) closes it. The app list is
//! the shell's Apps folder, re-read on a worker thread at each open (classic: its pins, frequent
//! programs, folders and the user's picture too); the last ones show meanwhile.
//! Every layout is the same code: a list of cells `cols` wide (classic: 1), fixed cell sizes,
//! icons asked only for the cells on screen.
// ponytail: typing is plain WM_CHAR: no IME composition, surrogate pairs (emoji) dropped.
use crate::apps::Apps;
use crate::platform::{self, Button, Layered, Msg, resample};
use crate::popups::menu::{self, icon};
use crate::ui::{StartPlace, StartRow, StartUi};
use lumbak_core::settings::Settings;
use lumbak_core::shell::apps as core;
use lumbak_core::shell::startdata::{self, Node, Prog};
use slint::{Color, ComponentHandle, Image, ModelRc, SharedString, VecModel};
use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_BACK, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_UP};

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
/// Grid layout: 6 × 6 cells of 100 × 88, then a 56 px strip (user, power).
const GRID_W: f32 = 640.0;
const GRID_H: f32 = 68.0 + 6.0 * 88.0 + 8.0 + 56.0;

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
        w: GRID_W,
        h: GRID_H,
        search: [16.0, 16.0, GRID_W - 32.0],
        list_x: 20.0,
        list_y: 68.0,
        cols: 6,
        rows: 6,
        cell_w: 100.0,
        cell_h: 88.0,
        icon: 32.0,
        power_x: GRID_W - 16.0 - POWER_W,
        power_y: GRID_H - 44.0,
        shut_w: 0.0,
        user: [20.0, GRID_H - 43.0, GRID_W - 16.0 - POWER_W - 150.0 - 58.0],
        label: [GRID_W - 16.0 - POWER_W - 148.0, GRID_H - 37.0, 140.0],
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
        let px = x - self.power_x;
        let k = (px / 34.0).floor();
        (y >= self.power_y && y < self.power_y + 32.0 && k >= 0.0 && (k as usize) < POWER.len() && px - k * 34.0 < 32.0).then(|| Hot::Power(k as usize))
    }

    fn in_search(&self, x: f32, y: f32) -> bool {
        x >= self.search[0] && x < self.search[0] + self.search[2] && y >= self.search[1] && y < self.search[1] + 36.0
    }
}

impl Geo {
    /// Classic, past its list: "All Programs" / "Back" / "See more results", the search line's ×,
    /// a place, shut down or its arrow.
    fn classic_hit(&self, x: f32, y: f32) -> Option<Hot> {
        let inside = |x0: f32, y0: f32, w: f32, h: f32| x >= x0 && x < x0 + w && y >= y0 && y < y0 + h;
        if inside(LIST_X, MORE_Y, CELL_W, MORE_H) {
            return Some(Hot::More);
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
}

/// The layout, where its window goes and its size (physical px). Classic: over the dock's bar
/// (`bar`), its box's left edge on the Start tile's (`tile_x`); grid: there too,
/// centred on the monitor; both inside it. Full: the whole monitor but the bar's side of it.
fn layout(kind: Kind, tile_x: i32, bar: RECT, up: bool, mon: RECT, k: f32, name_w: f32) -> (Geo, POINT, SIZE) {
    let px = |v: f32| (v * k).round() as i32;
    if kind == Kind::Full {
        let (top, bottom) = if up { (mon.top, bar.top) } else { (bar.bottom, mon.bottom) };
        let size = SIZE { cx: mon.right - mon.left, cy: (bottom - top).max(1) };
        return (Geo::full(size.cx as f32 / k, size.cy as f32 / k, name_w), POINT { x: mon.left, y: top }, size);
    }
    let g = if kind == Kind::Grid { Geo::GRID } else { Geo::CLASSIC };
    let size = SIZE { cx: px(g.w + 2.0 * PAD), cy: px(g.h + g.pad_y + PAD) };
    let x = if kind == Kind::Grid { (mon.left + mon.right - size.cx) / 2 } else { tile_x - px(PAD) };
    // Under a top bar the classic picture's overhang stays clear of it too.
    let y = if up { bar.top - px(6.0) - size.cy + px(PAD) } else { bar.bottom + px(6.0 + g.pad_y - 2.0 * PAD) };
    let lo = mon.left + px(8.0) - px(PAD); // the box keeps 8 px from the monitor's edge
    let x = x.clamp(lo, (mon.right - size.cx + px(PAD) - px(8.0)).max(lo));
    (g, POINT { x, y: y.clamp(mon.top, (mon.bottom - size.cy).max(mon.top)) }, size)
}

/// Lowercase, Latin accents off: "Música" finds with "musica".
// ponytail: Latin-1 accents only; a Unicode decomposition table if other scripts need it.
fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Percent-encoded for a `search-ms:` URL.
fn url(q: &str) -> String {
    q.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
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
}

fn line(p: &Prog) -> Line {
    Line { name: p.name.clone(), key: p.key.clone(), depth: 0, folder: None, sep: false }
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

/// All Programs, flattened: the expanded folders' contents under them, 1 deeper.
fn flat(nodes: &[Node], path: &str, depth: usize, open: &HashSet<String>, out: &mut Vec<Line>) {
    for n in nodes {
        match n {
            Node::Item(p) => out.push(Line { depth, ..line(p) }),
            Node::Folder { name, kids } => {
                let key = format!("{path}\\{name}");
                let is = open.contains(&key);
                out.push(Line { name: name.clone(), key: key.clone(), depth, folder: Some(is), sep: false });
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
    /// Classic, not searching: the list (home or All Programs).
    lines: Vec<Line>,
    /// Classic: in All Programs; its expanded folders; the power submenu open, its row count.
    tree: bool,
    expanded: HashSet<String>,
    sub: bool,
    nsub: usize,
    /// First cell on screen (a multiple of `g.cols`); the cell Enter launches.
    top: usize,
    sel: usize,
    hot: Option<Hot>,
    fresh: bool,
}

#[derive(Default)]
pub struct Start {
    open: Option<Open>,
    /// (name, key, folded name), A–Z: the last list read, kept between opens.
    apps: Vec<(String, String, String)>,
    /// Classic's, kept between opens too: pins, frequent programs, All Programs, the user's
    /// picture (RGBA) and name.
    pins: Vec<Prog>,
    freq: Vec<Prog>,
    tree: Vec<Node>,
    pic: Option<(u32, u32, Vec<u8>)>,
    name: String,
    closed: Option<Instant>,
}

struct Data {
    pins: Vec<Prog>,
    freq: Vec<Prog>,
    tree: Vec<Node>,
    pic: Option<(u32, u32, Vec<u8>)>,
    name: String,
}

/// The worker's fresh list and classic data, picked up by `frame`.
static LIST: Mutex<Option<Vec<(String, String)>>> = Mutex::new(None);
static DATA: Mutex<Option<Data>> = Mutex::new(None);

impl Start {
    /// The Start tile was clicked, on the dock whose bar is at `bar` (screen px): open or close.
    pub fn toggle(&mut self, apps: &mut Apps, bar: RECT, tile_x: i32, at: &menu::At, s: &Settings) {
        // The press on the tile already closed it (app.rs closes popups on any press on a dock).
        if self.open.is_some() || self.closed.is_some_and(|t| t.elapsed() < Duration::from_millis(500)) {
            return self.close();
        }
        self.show(apps, bar, tile_x, at, s);
    }

    pub fn show(&mut self, apps: &mut Apps, bar: RECT, tile_x: i32, at: &menu::At, s: &Settings) {
        self.close();
        let kind = match s.start_menu.as_str() {
            "grid" => Kind::Grid,
            "full" => Kind::Full,
            _ => Kind::Classic,
        };
        let pic_px = (48.0 * at.scale).round();
        std::thread::spawn(move || {
            // Classic's own first: they're what it shows until something is typed.
            if kind == Kind::Classic {
                let d = Data { pins: startdata::start_pins(), freq: startdata::frequent(10), tree: startdata::programs_tree(), pic: startdata::user_picture(pic_px as _), name: startdata::display_name() };
                *DATA.lock().unwrap() = Some(d);
                _ = slint::invoke_from_event_loop(|| {});
            }
            *LIST.lock().unwrap() = Some(core::all_apps());
            _ = slint::invoke_from_event_loop(|| {}); // wakes the UI thread: `frame` picks it up
        });
        let (ui, win) = platform::create(|| StartUi::new().unwrap());
        ui.show().unwrap();
        let accent = crate::apps::hex(&s.accent).unwrap_or(Color::from_rgb_u8(0x4f, 0x9d, 0xff));
        // The full one is always dark: light text over its dark backdrop; classic too (Windows 7's
        // glass is dark, its right column white text).
        ui.set_colors(menu::colors(kind == Kind::Grid && crate::bar::glass::is_light(&s.glass), accent));
        let es = menu::spanish(&s.lang);
        let t = |en: &'static str, sp: &'static str| if es { sp } else { en };
        ui.set_hint(if kind == Kind::Classic { t("Search programs and files", "Buscar programas y archivos") } else { t("Type to search", "Escribe para buscar") }.into());
        let user = core::user_name();
        let name_w = crate::widgets::text_w(&user, 14.0, 600).ceil().min(260.0);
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
        ui.set_power(ModelRc::new(VecModel::from(POWER.iter().map(|p| SharedString::from(p.2)).collect::<Vec<_>>())));
        let k = at.scale;
        let (mut g, pos, size) = layout(kind, tile_x, bar, at.up, at.mon, k, name_w);
        g.shut_w = if kind == Kind::Classic { shut_w } else { 0.0 };
        ui.set_kind(kind as i32);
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
        ui.set_thumb_x(g.list_x + g.cols as f32 * g.cell_w + 4.0);
        ui.set_power_x(g.power_x);
        ui.set_power_y(g.power_y);
        ui.set_user_x(g.user[0]);
        ui.set_user_y(g.user[1]);
        ui.set_user_w(g.user[2]);
        ui.set_label_x(g.label[0]);
        ui.set_label_y(g.label[1]);
        ui.set_label_w(g.label[2]);
        let mut layer = Layered::new(win);
        layer.place(pos, size, k);
        layer.show(true);
        layer.take_focus();
        self.open = Some(Open { ui, layer, g, scale: k, hz: at.hz, es, q: String::new(), hits: Vec::new(), lines: Vec::new(), tree: false, expanded: HashSet::new(), sub: false, nsub, top: 0, sel: 0, hot: None, fresh: true });
        self.face();
        self.filter(apps);
    }

    pub fn close(&mut self) {
        if self.open.take().is_some() {
            self.closed = Some(Instant::now());
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn owns(&self, h: HWND) -> bool {
        self.open.as_ref().is_some_and(|o| o.layer.hwnd == h)
    }

    /// Input on its window. A pick closes it first, then runs: what it opens isn't disturbed by
    /// our window going away.
    pub fn msg(&mut self, m: Msg, apps: &mut Apps) {
        let Some(o) = &mut self.open else { return };
        let (mut go, mut close, mut refilter, mut relist, mut moved) = (None, false, false, false, false);
        let g = o.g;
        match m {
            Msg::Move(x, y) => {
                o.hot = o.hot_at(x, y);
                if let Some(Hot::Row(i)) = o.hot {
                    o.sel = i;
                }
            }
            Msg::Leave => o.hot = None,
            // The transparent margin lets clicks through (and that deactivates us): only the box is
            // ours. The full one is all box: a press on nothing in it closes it.
            Msg::Down(_, wx, wy) => {
                let (x, y) = (wx as f32 / o.scale - g.pad, wy as f32 / o.scale - g.pad_y);
                close = !(x >= 0.0 && x < g.w && y >= 0.0 && y < g.h) || (g.kind == Kind::Full && o.hot_at(wx, wy).is_none() && !g.in_search(x, y));
            }
            Msg::Up(Button::Left, x, y) => {
                go = o.hot_at(x, y);
                o.sub &= go.is_some(); // a click on nothing closes the power submenu
            }
            Msg::Wheel(d, ..) => {
                // Classic: 3 rows a notch; the grids: 1.
                // ponytail: no remainder kept, so touchpad deltas under a notch / 3 don't scroll.
                let step = if g.kind == Kind::Classic { 3 } else { 1 };
                let max = o.total().div_ceil(g.cols).saturating_sub(g.rows) as i32;
                o.top = ((o.top / g.cols) as i32 - d * step / 120).clamp(0, max) as usize * g.cols;
                moved = true;
            }
            Msg::Key(key) => {
                let is = |v: VIRTUAL_KEY| key == v.0 as u32;
                let side = g.cols > 1 && (is(VK_LEFT) || is(VK_RIGHT));
                let classic = g.kind == Kind::Classic;
                let col = if classic { column(o.hot, VIRTUAL_KEY(key as u16)) } else { None };
                // Classic, as Windows 7: Down past the list's last row reaches "All Programs" /
                // "Back" / "See more results"; there Up goes back, Enter or Right opens it.
                let at_more = classic && o.hot == Some(Hot::More);
                if at_more && is(VK_UP) {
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
                } else if is(VK_BACK) {
                    refilter = o.q.pop().is_some();
                } else if (is(VK_DOWN) || is(VK_UP) || side) && o.total() > 0 {
                    let by = if side { 1 } else { g.cols };
                    // Classic's search header isn't a stop.
                    o.sel = if is(VK_DOWN) || is(VK_RIGHT) { (o.sel + by).min(o.total() - 1) } else { o.sel.saturating_sub(by).max(o.head()) };
                    let r = o.sel / g.cols;
                    o.top = (o.top / g.cols).min(r).max((r + 1).saturating_sub(g.rows)) * g.cols;
                    moved = true;
                }
            }
            Msg::Char(c) => {
                if let Some(c) = char::from_u32(c).filter(|c| !c.is_control()) {
                    o.q.push(c);
                    refilter = true;
                }
            }
            Msg::Deactivate => close = true,
            _ => {}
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
            _ => {}
        }
        let (launch, power) = match go {
            Some(Hot::Row(i)) if o.listing() => (Some(o.lines[i].key.clone()), None),
            Some(Hot::Row(i)) => (Some(o.hits.get(i - o.head()).map_or_else(|| format!("search-ms:query={}", url(&o.q)), |&a| self.apps[a].1.clone())), None),
            Some(Hot::More) => (Some(format!("search-ms:query={}", url(&o.q))), None), // See more results
            Some(Hot::Place(j)) => (Some(PLACES[j].3.to_string()), None),
            Some(Hot::Power(k)) => (None, Some(POWER[k].3)),
            Some(Hot::Sub(k)) => (None, Some(SUB[k].2)),
            _ => (None, None),
        };
        if close || launch.is_some() || power.is_some() {
            self.close();
            if let Some(a) = launch {
                core::launch(a);
            }
            match power {
                // What Windows' "Switch user" runs (disconnects to the sign-in screen).
                // ponytail: tsdiscon.exe is missing on Home editions: nothing happens there.
                Some("switch") => core::launch("tsdiscon.exe".into()),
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
    }

    /// Icons arrived (`Apps::take_icons`): show them.
    pub fn icons(&mut self, apps: &mut Apps) {
        self.rows(apps);
    }

    /// Re-run the search (typing, a fresh list): matches by name, the ones starting with it first,
    /// back to the top.
    fn filter(&mut self, apps: &mut Apps) {
        let Some(o) = &mut self.open else { return };
        let q = fold(&o.q);
        o.hits = (0..self.apps.len()).filter(|&i| self.apps[i].2.contains(&q)).collect();
        o.hits.sort_by_key(|&i| !self.apps[i].2.starts_with(&q)); // stable: A–Z within each
        o.regeo();
        (o.top, o.sel) = (0, o.head());
        self.relist();
        self.rows(apps);
    }

    /// Classic's list while not searching: home, or All Programs with its expanded folders.
    fn relist(&mut self) {
        let Some(o) = &mut self.open else { return };
        if o.g.kind != Kind::Classic {
            return;
        }
        o.lines = if o.tree { Vec::new() } else { home(&self.pins, &self.freq) };
        if o.tree {
            flat(&self.tree, "", 0, &o.expanded, &mut o.lines);
        }
    }

    /// Classic: the user's picture (or their initial) and name.
    fn face(&self) {
        let Some(o) = &self.open else { return };
        if o.g.kind != Kind::Classic {
            return;
        }
        let px = (48.0 * o.scale).round() as u32;
        let pic = self.pic.as_ref().filter(|(w, h, p)| *w > 0 && *h > 0 && p.len() >= (w * h * 4) as usize);
        o.ui.set_pic(pic.map_or_else(Image::default, |(w, h, p)| Image::from_rgba8(resample::resize(p, *w, *h, px, px))));
        let name = if self.name.is_empty() { core::user_name() } else { self.name.clone() };
        o.ui.set_initial(name.chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default().into());
        let places: Vec<StartPlace> = PLACES.iter().enumerate().map(|(j, p)| StartPlace { y: place_y(j), label: if j == 0 { name.as_str() } else if o.es { p.1 } else { p.0 }.into(), icon: "".into() }).collect();
        o.ui.set_places(ModelRc::new(VecModel::from(places)));
    }

    /// The cells on screen (icons asked only for these), the scrollbar, the highlights.
    fn rows(&mut self, apps: &mut Apps) {
        let Some(o) = &mut self.open else { return };
        let g = o.g;
        let px = (g.icon * o.scale).round() as u32;
        let n = o.total();
        let (es, listing) = (o.es, o.listing());
        let t = |en: &'static str, sp: &'static str| if es { sp } else { en };
        let search = if es { format!("Buscar archivos: “{}”", o.q) } else { format!("Search files for “{}”", o.q) };
        // Classic's search results: under a "Programs (N)" header (Windows 7's; files aren't searched).
        let (head, header) = (o.head(), format!("{} ({})", t("Programs", "Programas"), o.hits.len()));
        let list = &self.apps;
        let v: Vec<StartRow> = (o.top..n.min(o.top + g.cols * g.rows))
            .map(|i| {
                let c = i - o.top;
                let (x, y) = (g.list_x + (c % g.cols) as f32 * g.cell_w, g.list_y + (c / g.cols) as f32 * g.cell_h);
                let row = |label: &str, img| StartRow { x, y, indent: 0.0, label: label.into(), img, search: false, folder: false, sep: false, head: false };
                if listing {
                    let l = &o.lines[i];
                    let img = if l.folder.is_some() { Image::default() } else { resample::square(&apps.icon(&l.key), px) };
                    // Programs_indent=-5: a level is the icon's 20 px less 5.
                    return StartRow { indent: l.depth as f32 * 15.0, folder: l.folder.is_some(), sep: l.sep, ..row(&l.name, img) };
                }
                if i < head {
                    return StartRow { head: true, ..row(&header, Image::default()) };
                }
                match o.hits.get(i - head) {
                    Some(&a) => row(&list[a].0, resample::square(&apps.icon(&list[a].1), px)),
                    None => StartRow { search: true, ..row(&search, Image::default()) },
                }
            })
            .collect();
        o.ui.set_rows(ModelRc::new(VecModel::from(v)));
        o.ui.set_query(o.q.as_str().into());
        // Classic's bottom row: ▸ "All Programs", ◂ "Back", or (typing) 🔍 "See more results".
        let (more, kind) = if g.kind != Kind::Classic { ("", 0) } else if !listing { (t("See more results", "Ver más resultados"), 2) } else if o.tree { (t("Back", "Atrás"), 1) } else { (t("All Programs", "Todos los programas"), 0) };
        o.ui.set_more_label(more.into());
        o.ui.set_more_kind(kind);
        let (rows, top) = (n.div_ceil(g.cols), o.top / g.cols);
        let h = g.rows as f32 * g.cell_h;
        let thumb = if rows > g.rows { (h * g.rows as f32 / rows as f32).max(24.0) } else { 0.0 };
        o.ui.set_thumb_h(thumb);
        o.ui.set_thumb_y(g.list_y + if rows > g.rows { (h - thumb) * top as f32 / (rows - g.rows) as f32 } else { 0.0 });
        o.sync(apps);
    }

    /// After Slint's timers ran: fresh data, then draw.
    pub fn frame(&mut self, apps: &mut Apps) {
        let data = DATA.lock().unwrap().take();
        if let Some(d) = data {
            (self.pins, self.freq, self.tree, self.pic, self.name) = (d.pins, d.freq, d.tree, d.pic, d.name);
            self.face();
            self.filter(apps);
        }
        let fresh = LIST.lock().unwrap().take();
        if let Some(list) = fresh {
            self.apps = list
                .into_iter()
                .map(|(n, k)| {
                    let f = fold(&n);
                    (n, k, f)
                })
                .collect();
            // Classic's list doesn't show these until something is typed (and that re-filters):
            // don't send it back to the top meanwhile.
            if !self.open.as_ref().is_some_and(Open::listing) {
                self.filter(apps);
            }
        }
        let Some(o) = &mut self.open else { return };
        o.layer.render();
        if std::mem::take(&mut o.fresh) {
            o.ui.set_shown(true);
        }
    }

    /// The refresh rate to animate at while it fades in (None: still).
    pub fn animating(&self) -> Option<u32> {
        self.open.as_ref().filter(|o| o.fresh || o.layer.win.has_active_animations()).map(|o| o.hz)
    }
}

impl Open {
    /// Classic, nothing typed: the list is `lines`, not search results.
    fn listing(&self) -> bool {
        self.g.kind == Kind::Classic && self.q.is_empty()
    }

    /// Classic, typing: 1 for the "Programs (N)" header over the matches (none without any).
    fn head(&self) -> usize {
        (self.g.kind == Kind::Classic && !self.q.is_empty() && !self.hits.is_empty()) as usize
    }

    /// List cells: classic's `lines`, or its header and matches; the grids' matches, then
    /// "Search files for …" while typing.
    fn total(&self) -> usize {
        match () {
            _ if self.listing() => self.lines.len(),
            _ if self.g.kind == Kind::Classic => self.head() + self.hits.len(),
            _ => self.hits.len() + !self.q.is_empty() as usize,
        }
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
        if let Some(k) = self.g.sub_hit(x, y, self.nsub).filter(|_| self.sub) {
            return Some(Hot::Sub(k));
        }
        match self.g.hit(x, y)? {
            Hot::Row(r) => (self.top + r < self.total() && self.top + r >= self.head()).then_some(Hot::Row(self.top + r)),
            Hot::Clear => (!self.q.is_empty()).then_some(Hot::Clear),
            h => Some(h),
        }
    }

    fn sync(&self, apps: &mut Apps) {
        let n = |v: Option<usize>| v.map_or(-1, |v| v as i32);
        // Classic: the right column (pointer or keyboard) takes the selection off the list.
        let col = matches!(self.hot, Some(Hot::Place(_) | Hot::Power(_) | Hot::Arrow | Hot::More)) && self.g.kind == Kind::Classic;
        let lit = self.sel.checked_sub(self.top).filter(|&r| r < self.g.cols * self.g.rows && self.sel < self.total() && !col);
        self.ui.set_lit(n(lit));
        let place = match self.hot {
            Some(Hot::Place(j)) => Some(j),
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
        // Grid: cells in 2D, the strip (user, power) below them, inside the box.
        let g = Geo::GRID;
        assert_eq!(g.hit(g.list_x + g.cell_w * 2.5, g.list_y + g.cell_h * 1.5), Some(Hot::Row(g.cols + 2)));
        assert_eq!(g.hit(g.list_x - 1.0, g.list_y + 1.0), None);
        assert_eq!(g.hit(g.power_x + 34.0 * 4.0 + 5.0, g.power_y + 5.0), Some(Hot::Power(4)));
        assert_eq!(g.hit(330.0, g.list_y + 1.0), Some(Hot::Row(3))); // no classic places here
        assert!(g.power_y >= g.list_y + g.rows as f32 * g.cell_h + 8.0 && g.power_y + 32.0 <= g.h);
        assert!(g.list_x + g.cols as f32 * g.cell_w + 8.0 <= g.w && g.user[0] + 38.0 + g.user[2] <= g.label[0]);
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
            let (_, p, s) = layout(kind, 0, bar, up, mon, 1.0, 80.0);
            (p.x, p.y, s.cx, s.cy)
        };
        // Classic: 412 + 2 × 14 wide; 535 + 30 (the picture's overhang) + 14 tall.
        assert_eq!(at(Kind::Classic, true, bar), (-6, 740 - 6 - 579 + 14, 440, 579)); // tile at the left edge: box 8 px in, above the bar
        assert_eq!(layout(Kind::Classic, 300, bar, true, mon, 1.0, 80.0).1.x, 300 - 14); // box's left edge on the tile's
        assert_eq!(layout(Kind::Classic, 990, bar, true, mon, 1.0, 80.0).1.x, 1000 - 440 + 14 - 8); // clamped at the right
        assert_eq!(at(Kind::Grid, true, bar), ((1000 - 668) / 2, 740 - 6 - 688 + 14, 668, 688)); // centred
        assert_eq!(at(Kind::Full, true, bar), (0, 0, 1000, 740)); // all but the dock
        let top = RECT { left: 0, top: 10, right: 1000, bottom: 60 };
        assert_eq!(at(Kind::Full, false, top), (0, 60, 1000, 740));
        assert_eq!(at(Kind::Grid, false, top), ((1000 - 668) / 2, 60 + 6 - 14, 668, 688));
        // Under a top bar, the classic picture's top clears the bar.
        let (_, y, _, _) = at(Kind::Classic, false, top);
        assert!(y as f32 + Geo::CLASSIC.pad_y + FRAME[1] >= 60.0 + 4.0);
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
