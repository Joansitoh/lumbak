// lumbak's context menus. A window builds its items (with actions) and calls showMenu(); the
// items travel to the always-ready "menu" window, which draws them and reports the pick back.
import { invoke } from "@tauri-apps/api/core";
import { emitTo } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { register } from "./i18n.svelte";

register("menu", {
  en: {
    settings: "lumbak settings…",
    widgets: "Widgets…",
    customize: "Customize the dock…",
    position: "Position",
    bottom: "Bottom",
    top: "Top",
    fullWidth: "Full width",
    spread: "Spread out",
    magnify: "Magnification",
    style: "Style",
    quit: "Quit lumbak",
    open: "Open",
    newWindow: "New window",
    pin: "Pin to the dock",
    unpin: "Unpin from the dock",
    minimizeAll: "Minimize all",
    close: "Close window",
    closeAll: "Close all windows",
    windows: "{n} windows",
    window: "1 window",
    notRunning: "Not running",
    configure: "Configure widget…",
    "place.dock": "Dock",
    "place.bubble": "Bubble",
    "place.tray": "Tray",
    addWidget: "Add widget…",
    removeWidget: "Remove widget",
    moveLeft: "Move left in the card",
    moveRight: "Move right in the card",
    leaveCard: "Take out of the card",
    joinWith: "Join with {name}",
    startOpen: "Open Start",
    startSep: "Separator after Start",
    winSettings: "Windows settings",
    taskmgr: "Task Manager",
    explorer: "File Explorer",
    run: "Run…",
    startCustomize: "Customize this button…",
  },
  es: {
    settings: "Ajustes de lumbak…",
    widgets: "Widgets…",
    customize: "Personalizar el dock…",
    position: "Posición",
    bottom: "Abajo",
    top: "Arriba",
    fullWidth: "Ancho completo",
    spread: "Separado",
    magnify: "Lupa",
    style: "Estilo",
    quit: "Salir de lumbak",
    open: "Abrir",
    newWindow: "Nueva ventana",
    pin: "Fijar en el dock",
    unpin: "Quitar del dock",
    minimizeAll: "Minimizar todas",
    close: "Cerrar ventana",
    closeAll: "Cerrar todas las ventanas",
    windows: "{n} ventanas",
    window: "1 ventana",
    notRunning: "No está abierta",
    configure: "Configurar widget…",
    "place.dock": "Dock",
    "place.bubble": "Burbuja",
    "place.tray": "Bandeja",
    addWidget: "Añadir widget…",
    removeWidget: "Quitar widget",
    moveLeft: "Mover a la izquierda",
    moveRight: "Mover a la derecha",
    leaveCard: "Sacar de la tarjeta",
    joinWith: "Juntar con {name}",
    startOpen: "Abrir Inicio",
    startSep: "Separador tras Inicio",
    winSettings: "Configuración de Windows",
    taskmgr: "Administrador de tareas",
    explorer: "Explorador de archivos",
    run: "Ejecutar…",
    startCustomize: "Personalizar este botón…",
  },
});

export type MenuItem =
  | { sep: true }
  /** Title row: an icon (image src, or SVG markup in a 24×24 viewBox) and a name. */
  | { header: string; sub?: string; img?: string; svg?: string }
  /** A row of mutually exclusive options (position, style…). */
  | { choices: { label: string; on: boolean; action: () => void }[] }
  | {
      label: string;
      icon?: keyof typeof ICONS;
      /** Image icon (an app's). */
      img?: string;
      checked?: boolean;
      danger?: boolean;
      disabled?: boolean;
      /** Opens a submenu beside the row, on hover. */
      items?: MenuItem[];
      action?: () => void;
    };

/** What reaches the menu window: actions replaced by ids. */
export type WireItem =
  | { sep: true }
  | { header: string; sub?: string; img?: string; svg?: string }
  | { choices: { id: number; label: string; on: boolean }[] }
  | { id: number; label: string; icon?: string; img?: string; checked?: boolean; danger?: boolean; disabled?: boolean; items?: WireItem[] };
export type MenuShow = { items: WireItem[]; up: boolean; from: string };

let actions: (() => void)[] = [];
let listening = false;

function wire(items: MenuItem[]): WireItem[] {
  return items.map((it) => {
    if ("sep" in it || "header" in it) return it;
    if ("choices" in it)
      return { choices: it.choices.map((c) => ({ id: actions.push(c.action) - 1, label: c.label, on: c.on })) };
    const { action, items: sub, ...rest } = it;
    return { ...rest, id: action ? actions.push(action) - 1 : -1, items: sub && wire(sub) };
  });
}

/** Open a menu at the pointer. `up`: open above it (dock at the bottom). */
export async function showMenu(e: MouseEvent, items: MenuItem[], up = true) {
  e.preventDefault();
  e.stopPropagation();
  if (!listening) {
    listening = true;
    // This window's own events only: every dock (one per monitor) has its own actions.
    await getCurrentWebviewWindow().listen<number>("menu-pick", (ev) => actions[ev.payload]?.());
  }
  actions = [];
  invoke("menu_anchor");
  const show: MenuShow = { items: wire(items), up, from: getCurrentWebviewWindow().label };
  emitTo("menu", "menu-show", show);
}

/** Close an open menu (e.g. a click elsewhere on the dock, which never takes the focus). */
export const closeMenu = () => emitTo("menu", "menu-close");

/** Line icons for menu rows (24×24, stroked with currentColor). */
export const ICONS = {
  check: `<path d="M5 12.5l4.5 4.5L19 7.5"/>`,
  settings: `<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>`,
  sliders: `<path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/>`,
  pin: `<path d="M12 17v5M8 3h8l-1 6 3 4H6l3-4z"/>`,
  unpin: `<path d="M12 17v5M8 3h8l-1 6 3 4H6l3-4zM3 3l18 18"/>`,
  plus: `<path d="M12 5v14M5 12h14"/>`,
  window: `<rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="M3 9h18"/>`,
  newWindow: `<rect x="3" y="7" width="14" height="13" rx="2.5"/><path d="M7 7V5.5A1.5 1.5 0 0 1 8.5 4H19.5A1.5 1.5 0 0 1 21 5.5V15a1.5 1.5 0 0 1-1.5 1.5H17M10 11v5M7.5 13.5h5"/>`,
  close: `<path d="M6 6l12 12M18 6L6 18"/>`,
  minimize: `<path d="M5 12h14"/>`,
  open: `<path d="M14 4h6v6M20 4l-9 9M18 14v4.5A1.5 1.5 0 0 1 16.5 20h-11A1.5 1.5 0 0 1 4 18.5v-11A1.5 1.5 0 0 1 5.5 6H10"/>`,
  bubble: `<rect x="2.5" y="8" width="11" height="8" rx="4"/><rect x="15.5" y="8" width="6" height="8" rx="3"/>`,
  dock: `<rect x="2.5" y="8" width="19" height="8" rx="4"/>`,
  trash: `<path d="M4 7h16M9 7V4.5h6V7M6.5 7l1 13h9l1-13"/>`,
  palette: `<path d="M12 3a9 9 0 1 0 0 18c1.1 0 1.6-.8 1.6-1.6 0-.5-.2-.8-.4-1.1-.3-.4-.4-.7-.4-1.1 0-.9.7-1.6 1.6-1.6H16a5 5 0 0 0 5-5c0-4.2-4-7.6-9-7.6z"/><circle cx="7.5" cy="11.5" r="1"/><circle cx="10.5" cy="7.5" r="1"/><circle cx="15.5" cy="8" r="1"/>`,
  width: `<path d="M3 12h18M7 8l-4 4 4 4M17 8l4 4-4 4"/>`,
  spread: `<rect x="2" y="9" width="4" height="6" rx="1"/><rect x="9" y="9" width="6" height="6" rx="1"/><rect x="18" y="9" width="4" height="6" rx="1"/>`,
  magnify: `<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4M11 8v6M8 11h6"/>`,
  power: `<path d="M12 3v8M6.4 6.4a8 8 0 1 0 11.2 0"/>`,
  start: `<rect x="3" y="3" width="8" height="8" rx="2"/><rect x="13" y="3" width="8" height="8" rx="2"/><rect x="3" y="13" width="8" height="8" rx="2"/><rect x="13" y="13" width="8" height="8" rx="2"/>`,
  gauge: `<path d="M4 18a8 8 0 1 1 16 0M12 18l4-6"/>`,
  folder: `<path d="M3 7.5A1.5 1.5 0 0 1 4.5 6H9l2 2.5h8.5A1.5 1.5 0 0 1 21 10v8.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5z"/>`,
  run: `<path d="M5 6l6 6-6 6M13 18h6"/>`,
  windows: `<rect x="3" y="3" width="8" height="8"/><rect x="13" y="3" width="8" height="8"/><rect x="3" y="13" width="8" height="8"/><rect x="13" y="13" width="8" height="8"/>`,
  widgets: `<rect x="3.5" y="3.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="3.5" width="7" height="7" rx="3.5"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="13.5" width="7" height="7" rx="1.5"/>`,
};
