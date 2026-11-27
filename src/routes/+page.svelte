<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { currentMonitor, getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount, tick } from "svelte";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { scale } from "svelte/transition";
  import { createGlass, isLight, setWallpaper, STYLES, type StyleName } from "$lib/glass";
  import { loadSettings, patch, saveSettings, withStyle } from "$lib/settings";
  import { setLang, t } from "$lib/i18n.svelte";
  import { closeMenu, showMenu, type MenuItem } from "$lib/menu";
  import { widgetDef, cardKey, cardOf, joinCard, leaveCard, moveInCard } from "$lib/widgets";
  import type { WidgetInstance } from "$lib/widgets/types";
  import { poll as every, onEvent, whileVisible } from "$lib/widgets/shared/util";
  import { START_ICONS, startColor, startImage } from "$lib/start-icons";

  import { emitTo, listen } from "@tauri-apps/api/event";

  type Win = { hwnd: number; title: string; app: string; minimized: boolean; monitor: [number, number] };
  type Pin = { app: string; name: string };
  type TrayItem = { key: string; id: string; tip: string; icon: string | null };

  const EDGE_GAP = 10; // must match lib.rs
  const SIDE_ZONE = 40; // approach zone left/right of the bar, must match lib.rs
  const LABEL_ROOM = 34;
  const TRAY_ROOM = 380; // the tray panel and widget popovers open into the (normally click-through) space above

  let tray = $state<TrayItem[]>([]);
  let trayOpen = $state(false);
  let trayTip = $state("");
  let trayCloseTimer: ReturnType<typeof setTimeout>;
  /** Tray icons the user dragged onto the bar, by stable id, in order. */
  let trayPins = $state<string[]>(JSON.parse(localStorage.trayPins ?? "[]"));
  $effect(() => void (localStorage.trayPins = JSON.stringify(trayPins)));
  const pinnedTray = $derived(trayPins.map((id) => tray.find((t) => t.id === id)).filter((t) => !!t));
  /** Order of the hidden-icons panel, user-draggable; icons not listed yet keep their natural order after. */
  let trayOrder = $state<string[]>(JSON.parse(localStorage.trayOrder ?? "[]"));
  $effect(() => void (localStorage.trayOrder = JSON.stringify(trayOrder)));
  const panelTray = $derived(
    tray
      .filter((t) => !trayPins.includes(t.id))
      .map((t, i) => ({ t, k: trayOrder.indexOf(t.id) < 0 ? trayOrder.length + i : trayOrder.indexOf(t.id) }))
      .sort((a, b) => a.k - b.k)
      .map((x) => x.t),
  );

  let pins = $state<Pin[]>(JSON.parse(localStorage.pins ?? "[]"));
  /** Order of dock icons (pinned + running), kept stable and user-draggable. */
  // Docks (one per monitor) share one icon order, except with "only this monitor's apps": then
  // they show different apps, and a shared list had them deleting each other's apps in a loop.
  // Never reassigned, only patched: see `patch` in $lib/settings.
  const cfg = $state(loadSettings());
  const label = getCurrentWindow().label;
  const layoutKey = $derived(cfg.perMonitor && label !== "main" ? `layout:${label}` : "layout");
  let layout = $state<string[]>(JSON.parse(localStorage[layoutKey] ?? localStorage.layout ?? "[]"));
  let wins = $state<Win[]>([]);
  let active = $state(0);
  let icons = $state<Record<string, string>>({});
  let scales = $state<number[]>([]);
  let hovering = $state(false);
  let offsets = $state<number[]>([]); // px each tile slides so the magnified icon stays under the pointer
  let lastX: number | null = null; // pointer x (rest coords) while magnifying, kept so the offsets ease out with the scales
  let dragging = $state<string | null>(null);
  let leaving = $state<string[]>([]); // apps animating out of the dock
  let monitorWidth = $state(1920); // logical px
  let dock: HTMLElement;
  let tiles: HTMLElement[] = $state([]);
  let frame: (() => void) | undefined;

  $effect(() => void (localStorage.pins = JSON.stringify(pins)));
  $effect(() => void (localStorage[layoutKey] = JSON.stringify(layout)));

  // Geometry, all in logical px.
  const tile = $derived(cfg.iconSize + 10);
  const barH = $derived(tile + 14);
  const maxScale = $derived(cfg.magnify ? cfg.magnifyScale : 1);
  // Room above the bar for magnified icons plus the name label.
  const padY = $derived(Math.max(Math.ceil(cfg.iconSize * (maxScale - 1)) + 6 + LABEL_ROOM, TRAY_ROOM));

  const isPinned = (app: string) => pins.some((p) => p.app === app);
  const nameOf = (app: string) =>
    pins.find((p) => p.app === app)?.name ??
    wins.find((w) => w.app === app)?.title ??
    app.split(/[\\/]/).pop()!.replace(/\.exe$/i, "");

  const items = $derived(layout.map((app) => ({ app, wins: wins.filter((w) => w.app === app) })));

  const requested = new Set<string>();
  $effect(() => {
    for (const { app } of items) {
      if (requested.has(app)) continue;
      requested.add(app);
      invoke<string | null>("app_icon", { app }).then((src) => src && (icons[app] = src));
    }
  });


  function open(item: (typeof items)[number]) {
    if (!item.wins.length) return invoke("launch", { app: item.app });
    // Already in front: minimize it. Otherwise bring up its most recent window (wins come in
    // z-order); the others are a hover away in the previews.
    const front = item.wins.find((w) => w.hwnd === active && !w.minimized);
    if (front) {
      active = 0;
      return invoke("minimize", { hwnd: front.hwnd });
    }
    active = item.wins[0].hwnd; // don't wait for the poll: a quick second click must minimize
    invoke("activate", { hwnd: item.wins[0].hwnd });
  }

  $effect(() => setLang(cfg.lang));

  // ---- Bubbles: the main bar plus whatever the user split off, around it in their order. ----
  const bubbles = $derived.by(() => {
    const present = [
      "main",
      ...(cfg.splitStart ? ["start"] : []),
      ...(cfg.splitTray ? ["tray"] : []),
      ...new Set(cfg.widgets.filter((w) => w.place === "bubble" && widgetDef(w.type)).map(cardKey)),
    ];
    const out = [...new Set(cfg.bubbleOrder)].filter((k) => present.includes(k));
    for (const k of present) {
      if (out.includes(k)) continue;
      if (k === "start") out.unshift(k); // new ones: Start on the left, widgets right after the bar
      else if (k.startsWith("w:") || k.startsWith("g:")) out.splice(out.indexOf("main") + 1, 0, k);
      else out.push(k);
    }
    return out;
  });
  // Dragging a split-off bubble (the main bar stays put; the rest moves around it).
  let bubbleDrag = $state<{ key: string; el: HTMLElement; x0: number; grab: number; dx: number; moved: boolean } | null>(
    null,
  );
  let liveOrder = $state<string[] | null>(null);
  const order = $derived(liveOrder ?? bubbles);
  let bubbleMoved = false; // swallow the click that ends a drag
  let mergeInto = $state<string | null>(null); // widget card the dragged one would join if dropped now
  const isCard = (k: string) => k.startsWith("w:") || k.startsWith("g:");

  function bubbleDown(e: PointerEvent, key: string) {
    if (key === "main" || e.button !== 0 || (e.target as Element).closest(".tray-pin, .tray")) return;
    const el = e.currentTarget as HTMLElement;
    bubbleDrag = { key, el, x0: e.clientX, grab: e.clientX - el.getBoundingClientRect().left, dx: 0, moved: false };
  }
  async function bubbleMove(e: PointerEvent) {
    const d = bubbleDrag;
    if (!d) return;
    if (!d.moved) {
      if (Math.abs(e.clientX - d.x0) < 6) return;
      d.moved = true;
      d.el.setPointerCapture(e.pointerId);
      liveOrder = [...bubbles];
      previewHide();
      settle(true);
    }
    const x = e.clientX - dock.getBoundingClientRect().left;
    const center = x - d.grab + d.el.offsetWidth / 2;
    const els = new Map([...dock.querySelectorAll<HTMLElement>(".bubble")].map((b) => [b.dataset.key, b]));
    const others = liveOrder!.filter((k) => k !== d.key);
    // Held over the middle of another widget card = join it; nearer its edges = reorder.
    mergeInto =
      (isCard(d.key) &&
        others.find((k) => {
          const b = els.get(k)!;
          return isCard(k) && Math.abs(center - b.offsetLeft - b.offsetWidth / 2) < b.offsetWidth * 0.3;
        })) ||
      null;
    if (mergeInto) {
      d.dx = x - d.grab - d.el.offsetLeft;
      return glassFor(250);
    }
    let i = others.findIndex((k) => {
      const b = els.get(k)!;
      return center < b.offsetLeft + b.offsetWidth / 2;
    });
    if (i < 0) i = others.length;
    const next = [...others.slice(0, i), d.key, ...others.slice(i)];
    if (next.join() !== liveOrder!.join()) {
      liveOrder = next;
      await tick();
    }
    d.dx = x - d.grab - d.el.offsetLeft;
    glassFor(250);
  }
  function bubbleUp() {
    const d = bubbleDrag;
    bubbleDrag = null;
    if (d?.moved) {
      cfg.bubbleOrder = liveOrder!;
      if (mergeInto) {
        const inCard = (k: string) => cfg.widgets.filter((w) => w.place === "bubble" && cardKey(w) === k);
        const target = inCard(mergeInto)[0];
        if (target) for (const w of inCard(d.key)) joinCard(cfg, w, target);
      }
      saveSettings($state.snapshot(cfg));
      bubbleMoved = true;
      setTimeout(() => (bubbleMoved = false));
      glassFor(300); // the bubble glides home
    }
    liveOrder = null;
    mergeInto = null;
  }
  /** Redraw the glass every frame for a while (bubbles moving around). */
  let glassUntil = 0;
  function glassFor(ms: number) {
    const idle = performance.now() > glassUntil;
    glassUntil = Math.max(glassUntil, performance.now() + ms);
    if (!idle) return;
    const loop = () => {
      frame?.();
      if (performance.now() < glassUntil) requestAnimationFrame(loop);
    };
    requestAnimationFrame(loop);
  }

  // ---- Window previews: a separate "preview" window (src/routes/preview) shows them. ----
  let previewApp = $state<string | null>(null); // the app whose previews are up
  let previewTimer: ReturnType<typeof setTimeout>;
  listen("preview-hidden", () => (previewApp = null));
  function previewShow(item: (typeof items)[number], el: HTMLElement) {
    clearTimeout(previewTimer);
    if (!cfg.previews || !item.wins.length || dragging || trayOpen) return;
    // Once up, moving to another icon switches at once, like Windows.
    previewTimer = setTimeout(async () => {
      const win = getCurrentWindow();
      const [pos, m] = [await win.outerPosition(), await currentMonitor()];
      if (!m || !el.matches(":hover")) return;
      const r = el.getBoundingClientRect();
      const k = devicePixelRatio;
      const top = cfg.position === "top";
      previewApp = item.app;
      emitTo("preview", "preview", {
        wins: item.wins.map((w) => ({ hwnd: w.hwnd, title: w.title })),
        icon: icons[item.app] ?? null,
        x: pos.x + (r.left + r.width / 2) * k,
        y: pos.y + (top ? r.bottom + 6 : r.top - 6) * k,
        top,
        scale: k,
        monitor: [m.position.x, m.position.y, m.size.width, m.size.height],
      });
    }, previewApp ? 0 : cfg.previewDelay);
  }
  function previewHide() {
    clearTimeout(previewTimer);
    if (previewApp) emitTo("preview", "preview", null);
  }

  // ---- Magnification: each tile grows by its distance to the pointer (cosine falloff). ----
  // Driven by one requestAnimationFrame loop that eases every tile toward its target size.
  // (CSS transitions restarted on every pointermove, so fast moves stuttered and lagged.)
  // Order matters, or icons get clipped by the window region for a few frames:
  // enter = unclip the window, THEN grow; leave = shrink, THEN clip.
  let inside = false;
  let clipTimer: ReturnType<typeof setTimeout>;
  let pointerX: number | null = null; // client x while magnifying, null = settle back to rest
  let pointerY = 0;
  /** Set once the pointer has reached the bar: from then on full magnification, even over the
   *  top of a magnified icon (which sticks out above the bar). Reset on leave. */
  let reached = false;
  let raf = 0;
  const EASE = 0.4; // fraction of the remaining distance covered per frame

  /** x of an element inside the bar (tiles sit in bubbles, each its own offsetParent). */
  function leftInDock(el: HTMLElement) {
    let x = 0;
    for (let e: HTMLElement | null = el; e && e !== dock; e = e.offsetParent as HTMLElement | null) x += e.offsetLeft;
    return x;
  }

  // ---- Glass: one surface per bubble (the bar splits into several when configured). ----
  type Surface = { el: HTMLElement; glass: ReturnType<typeof createGlass> };
  const surfaces = new Set<Surface>();
  function glassy(el: HTMLElement) {
    const canvas = document.createElement("canvas");
    el.prepend(canvas);
    const s = { el: canvas, glass: createGlass(canvas) }; // the canvas, not the bubble: it outgrows it while magnifying
    surfaces.add(s);
    requestAnimationFrame(() => frame?.());
    return { destroy: () => void surfaces.delete(s) };
  }

  /** Tile centers at rest, relative to the bar's center. Magnifying never changes the layout
   *  (tiles keep their box and slide by `offsets`), so this is constant: no feedback, no jitter. */
  function restCenters() {
    const els = tiles.filter(Boolean);
    return els.map((t) => leftInDock(t) + tile / 2 - dock.offsetWidth / 2);
  }

  function step() {
    raf = 0;
    const centers = restCenters();
    const r = dock.getBoundingClientRect();
    // Pointer in rest-layout coords (the bar itself never moves or resizes).
    const x = pointerX === null ? null : pointerX - (r.left + r.width / 2);
    const range = tile * 2.6;
    // Approaching from any side (the zone around the bar), magnification ramps up with
    // closeness instead of jumping to full size the moment the pointer touches the bar.
    // Each edge: 0 at the zone's outer edge, 1 a bit inside the bar. The pointer's ramp is
    // the smallest of the four (the edge it's coming through).
    const clamp01 = (v: number) => Math.min(Math.max(v, 0), 1);
    const vDepth = EDGE_GAP + barH * 0.5;
    const hDepth = SIDE_ZONE + tile * 0.5;
    const ramp = Math.min(
      clamp01((pointerY - (r.top - EDGE_GAP)) / vDepth),
      clamp01((r.bottom + EDGE_GAP - pointerY) / vDepth),
      clamp01(((pointerX ?? 0) - (r.left - SIDE_ZONE)) / hDepth),
      clamp01((r.right + SIDE_ZONE - (pointerX ?? 0)) / hDepth),
    );
    if (ramp >= 1) reached = true;
    const amp = reached ? 1 : ramp;
    const want = centers.map((c) =>
      x === null
        ? 1
        : 1 + ((maxScale - 1) * amp * (Math.cos(Math.PI * Math.min(Math.abs(x - c) / range, 1)) + 1)) / 2,
    );
    let moving = false;
    const next = want.map((t, i) => {
      const cur = scales[i] ?? 1;
      const v = cur + (t - cur) * EASE;
      if (Math.abs(t - v) < 0.002) return t;
      moving = true;
      return v;
    });
    // Like a macOS dock: the bar stays put and each tile slides by the growth of those before it,
    // minus the share of growth left of the pointer, so the point under the pointer stays put.
    if (x !== null) lastX = x;
    let nextOffsets: number[] = [];
    if (lastX !== null) {
      let before = 0;
      centers.forEach((c, i) => (before += tile * (next[i] - 1) * clamp01((lastX! - (c - tile / 2)) / tile)));
      let left = 0;
      nextOffsets = centers.map((_, i) => {
        const g = tile * (next[i] - 1);
        const o = left + g / 2 - before;
        left += g;
        return o;
      });
    }
    scales = next.every((v) => v === 1) ? [] : next;
    offsets = scales.length ? nextOffsets : [];
    if (!scales.length) lastX = null;
    growBubbles(next, nextOffsets);
    if (moving) raf = requestAnimationFrame(step);
  }

  /** The glass of a bubble with magnified tiles grows to hold them: by the tallest icon's growth
   *  away from the screen edge, and sideways past its ends (up to half the gap to a neighbour, or
   *  the window edge). Only the canvas and the hit area grow (CSS vars --gl/--gr/--gv), never the
   *  layout, so nothing the magnification measures moves. Redraws the glass in this same frame. */
  function growBubbles(s: number[], o: number[]) {
    const m = 14 + (tile - cfg.iconSize) / 2; // .bubble padding + icon inset: what an end icon keeps at rest
    const need = new Map<Element, number[]>(); // bubble -> [left, right, vertical] overflow
    tiles.filter(Boolean).forEach((t, i) => {
      const k = s[i] ?? 1;
      if (k === 1) return;
      const b = t.parentElement!;
      const c = t.offsetLeft + tile / 2 + (o[i] ?? 0); // icon centre in the bubble
      const half = (cfg.iconSize * k) / 2;
      const [l, r, v] = need.get(b) ?? [0, 0, 0];
      need.set(b, [Math.max(l, m - c + half), Math.max(r, c + half + m - b.offsetWidth), Math.max(v, cfg.iconSize * (k - 1))]);
    });
    const x0 = dock.getBoundingClientRect().left;
    const bs = ([...dock.children] as HTMLElement[]).filter((b) => b.offsetWidth);
    let redraw = false;
    bs.forEach((b, j) => {
      const [l, r, v] = need.get(b) ?? [0, 0, 0];
      const [p, n] = [bs[j - 1], bs[j + 1]];
      const roomL = p ? (b.offsetLeft - p.offsetLeft - p.offsetWidth) / 2 - 2 : x0 + b.offsetLeft - 4;
      const roomR = n ? (n.offsetLeft - b.offsetLeft - b.offsetWidth) / 2 - 2 : innerWidth - x0 - b.offsetLeft - b.offsetWidth - 4;
      const g = [Math.min(l, roomL), Math.min(r, roomR), v].map((x) => `${Math.max(0, Math.round(x))}px`);
      const vars = ["--gl", "--gr", "--gv"];
      if (vars.every((name, k) => b.style.getPropertyValue(name) === g[k])) return;
      vars.forEach((name, k) => b.style.setProperty(name, g[k]));
      redraw = true;
    });
    if (redraw) frame?.();
  }
  function animate(to: number | null, y = pointerY) {
    pointerX = to;
    pointerY = y;
    if (to === null) reached = false;
    if (!raf) raf = requestAnimationFrame(step);
  }
  /** Back to rest. `now` skips the easing (drag start, tray open: things must hold still). */
  function settle(now = false) {
    if (now) {
      cancelAnimationFrame(raf);
      raf = 0;
      pointerX = null;
      reached = false;
      scales = [];
      offsets = [];
      lastX = null;
      growBubbles([], []);
    } else {
      animate(null);
    }
  }

  async function onEnter(e: PointerEvent) {
    inside = true;
    clearTimeout(clipTimer);
    await invoke("set_hover", { on: true });
    if (!inside) return;
    hovering = true;
    if (maxScale > 1 && !trayOpen && !dragging) animate(e.clientX, e.clientY);
  }
  function onMove(e: PointerEvent) {
    // Frozen while the tray panel is open, so the chevron doesn't slide out from under it.
    if (!hovering || maxScale === 1 || trayOpen || dragging || bubbleDrag?.moved) return;
    animate(e.clientX, e.clientY);
  }
  function onLeave() {
    if (dragging || trayDrag || bubbleDrag?.moved) return;
    inside = false;
    hovering = false;
    settle();
    // The panel stays up a little longer (grace, or an app's menu is open). Meanwhile only the
    // bar and the panel may take clicks; the rest of the full-width window must not swallow
    // them (clicking elsewhere is how the user closes that menu).
    if (trayOpen) keepPanelClickable();
    // Grace period: a quick slip off the dock or the tray panel shouldn't close anything.
    // Then clip only after the icons have eased back (~15 frames) and the label has faded.
    const grace = trayOpen ? 600 : 0;
    clipTimer = setTimeout(() => {
      if (inside || menuOpen) return;
      trayOpen = false;
      setTimeout(() => !inside && invoke("set_hover", { on: false }), 300);
    }, grace);
  }

  function keepPanelClickable() {
    const panel = dock.querySelector<HTMLElement>(".tray");
    const rect = (el: Element, extra = 0) => {
      const b = el.getBoundingClientRect();
      return [b.left, b.top, b.width, b.height + extra];
    };
    // +24: the invisible bridge between the panel and the chevron.
    invoke("set_region", { rects: panel ? [rect(dock), rect(panel, 24)] : [rect(dock)] });
  }

  // A tray icon's own context menu lives outside the dock: keep the panel open while it's up,
  // then close as if the pointer had just left.
  let menuOpen = false;
  let menuWatch: ReturnType<typeof setInterval>;
  function watchMenu() {
    clearInterval(menuWatch);
    menuOpen = true;
    let seen = false;
    let ticks = 0;
    menuWatch = setInterval(async () => {
      if (await invoke<boolean>("menu_open")) return void (seen = true);
      if (!seen && ++ticks < 10) return; // give the app ~1.5 s to show its menu
      clearInterval(menuWatch);
      menuOpen = false;
      if (!inside) onLeave();
    }, 150);
  }

  // ---- Tray icon clicks (in the panel or pinned on the bar). ----
  function trayLeft(t: TrayItem, inPanel: boolean) {
    if (justDragged) return;
    invoke("tray_click", { key: t.key, button: "left" });
    if (!inPanel) return;
    // Many apps (Epic, SteelSeries…) open on double click: closing right away
    // would remove the icon before the second click lands.
    clearTimeout(trayCloseTimer);
    trayCloseTimer = setTimeout(() => (trayOpen = false), 500);
  }
  function trayDouble(t: TrayItem) {
    clearTimeout(trayCloseTimer);
    invoke("tray_click", { key: t.key, button: "double" });
    trayOpen = false;
  }
  function trayRight(e: MouseEvent, t: TrayItem) {
    e.preventDefault();
    e.stopPropagation();
    invoke("tray_click", { key: t.key, button: "right" });
    watchMenu();
  }

  // ---- The tray row: pinned icons and tray widgets, with the chevron wherever the user drags it. ----
  /** Slot of the chevron among them; -1 = after the pinned icons (its natural place). */
  let chevronAt = $state(Number(localStorage.chevronAt ?? -1));
  $effect(() => void (localStorage.chevronAt = chevronAt));
  const trayRow = $derived.by(() => {
    const row: { key: string; pin?: TrayItem; widget?: WidgetInstance }[] = [
      ...pinnedTray.map((pin) => ({ key: `p:${pin.id}`, pin })),
      ...cfg.widgets.filter((w) => w.place === "tray").map((widget) => ({ key: `w:${widget.id}`, widget })),
    ];
    row.splice(chevronAt < 0 ? pinnedTray.length : Math.min(chevronAt, row.length), 0, { key: "chevron" });
    return row;
  });
  let chevronDragged = false; // swallow the click that ends a drag
  function chevronDown(e: PointerEvent) {
    if (e.button !== 0) return;
    e.stopPropagation(); // not a drag of the whole tray bubble
    const bubble = (e.currentTarget as HTMLElement).closest<HTMLElement>(".bubble")!;
    const x0 = e.clientX;
    let moved = false;
    // On window, not the button: moving its DOM node drops pointer capture.
    const move = (ev: PointerEvent) => {
      if (!moved && Math.abs(ev.clientX - x0) < 6) return;
      if (!moved) settle(true);
      moved = true;
      trayOpen = false;
      const others = [...bubble.querySelectorAll(":scope > .tray-pin, :scope > .tray-widget")];
      // Layout positions (offsetLeft), so neighbours still gliding don't bounce the chevron back.
      const x = ev.clientX - bubble.getBoundingClientRect().left;
      let at = (others as HTMLElement[]).findIndex((el) => el.offsetWidth > 0 && x < el.offsetLeft + el.offsetWidth / 2);
      if (at < 0) at = others.length;
      if (at === chevronAt) return;
      glide(bubble, () => (chevronAt = at));
    };
    const end = () => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", end);
      removeEventListener("pointercancel", end);
      if (!moved) return;
      chevronDragged = true;
      setTimeout(() => (chevronDragged = false));
    };
    addEventListener("pointermove", move);
    addEventListener("pointerup", end);
    addEventListener("pointercancel", end);
  }

  /** Apply a reorder inside a bubble, sliding each child from where it was to where it lands. */
  async function glide(bubble: HTMLElement, change: () => void) {
    const kids = [...bubble.children] as HTMLElement[];
    const before = kids.map((el) => el.getBoundingClientRect().left);
    change();
    await tick();
    kids.forEach((el, i) => {
      el.getAnimations().forEach((a) => a.id === "glide" && a.cancel());
      const dx = before[i] - el.getBoundingClientRect().left;
      if (dx) el.animate([{ translate: `${dx}px 0` }, { translate: "0 0" }], { id: "glide", duration: 180, easing: "ease-out" });
    });
  }

  // ---- Drag tray icons onto the bar (pin) and off it (unpin). ----
  let trayPress: { t: TrayItem; x: number; y: number; id: number } | null = null;
  let trayDrag = $state<{ t: TrayItem; x: number; y: number } | null>(null);
  let justDragged = false;
  function trayDown(e: PointerEvent, t: TrayItem) {
    if (e.button === 0) trayPress = { t, x: e.clientX, y: e.clientY, id: e.pointerId };
  }
  function trayMove(e: PointerEvent) {
    if (!trayPress) return;
    if (!trayDrag && Math.hypot(e.clientX - trayPress.x, e.clientY - trayPress.y) > 6) {
      (e.currentTarget as HTMLElement).setPointerCapture(trayPress.id);
      trayDrag = { t: trayPress.t, x: e.clientX, y: e.clientY };
    }
    if (trayDrag) trayDrag = { ...trayDrag, x: e.clientX, y: e.clientY };
  }
  function trayUp(e: PointerEvent) {
    const drag = trayDrag;
    trayPress = null;
    trayDrag = null;
    if (!drag) return;
    // The click that follows this pointerup belongs to the drag, not to the app.
    justDragged = true;
    setTimeout(() => (justDragged = false));
    const r = dock.getBoundingClientRect();
    const onBar = e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
    const rest = trayPins.filter((id) => id !== drag.t.id);
    if (onBar) {
      // Drop slot = pinned icons whose center is left of the pointer.
      const at = [...dock.querySelectorAll<HTMLElement>(".tray-pin:not(.ghosted)")].filter((el) => {
        const b = el.getBoundingClientRect();
        return b.left + b.width / 2 < e.clientX;
      }).length;
      trayPins = [...rest.slice(0, at), drag.t.id, ...rest.slice(at)];
    } else {
      trayPins = rest;
      // Dropped inside the hidden-icons panel: that is where the icon lands in the panel order.
      const g = dock.querySelector(".tray-grid")?.getBoundingClientRect();
      if (g && e.clientX >= g.left && e.clientX <= g.right && e.clientY >= g.top && e.clientY <= g.bottom) {
        const others = [...dock.querySelectorAll<HTMLElement>(".tray-icon:not(.ghosted)")];
        // Before the first icon that is on a lower row, or on the same row and right of the pointer.
        let at = others.findIndex((el) => {
          const b = el.getBoundingClientRect();
          return e.clientY < b.top || (e.clientY <= b.bottom && e.clientX < b.left + b.width / 2);
        });
        if (at < 0) at = others.length;
        const ids = panelTray.filter((x) => x.id !== drag.t.id).map((x) => x.id);
        trayOrder = [...ids.slice(0, at), drag.t.id, ...ids.slice(at)];
      }
    }
    if (!dock.matches(":hover")) onLeave();
  }

  /** Apps and pinned icons slide in/out instead of popping. */
  function grow(node: HTMLElement, { duration = 240 } = {}) {
    const w = node.offsetWidth;
    return {
      duration,
      easing: cubicOut,
      // Width (and the flex gap, via margin) from 0 so neighbours glide apart/together.
      css: (t: number) => `width:${t * w}px; margin-inline:${(t - 1) * 2}px; opacity:${t}; scale:${0.4 + 0.6 * t};`,
    };
  }

  // ---- Drag to reorder (pointer based, so it looks like the icon itself moves). ----
  let press: { app: string; x: number; id: number } | null = null;
  let dragDx = $state(0); // dragged icon's offset from its slot, follows the pointer
  let slots: number[] = []; // unmagnified app tile centers (client x), fixed for the whole drag
  function onDown(e: PointerEvent, app: string) {
    if (e.button !== 0) return;
    press = { app, x: e.clientX, id: e.pointerId };
  }
  function onDragMove(e: PointerEvent) {
    if (!press) return;
    if (!dragging && Math.abs(e.clientX - press.x) > 6) {
      // Magnified tiles change width under the pointer, which made the drop slot flip back
      // and forth. Shrink everything to rest size and work with fixed slot positions instead.
      const r = dock.getBoundingClientRect();
      const mid = r.left + r.width / 2;
      const first = restCenters()[1];
      slots = layout.map((_, i) => mid + first + i * (tile + 4)); // app tiles: width `tile`, gap 4px
      settle(true);
      dragging = press.app;
      (e.currentTarget as HTMLElement).setPointerCapture(press.id);
    }
    if (!dragging) return;
    // Drop slot = nearest slot to the pointer.
    let to = 0;
    slots.forEach((c, i) => Math.abs(e.clientX - c) < Math.abs(e.clientX - slots[to]) && (to = i));
    const from = layout.indexOf(dragging);
    dragDx = e.clientX - slots[to];
    if (to !== from) {
      const next = layout.filter((a) => a !== dragging);
      next.splice(to, 0, dragging);
      layout = next;
    }
  }
  function onUp(e: PointerEvent, item: (typeof items)[number]) {
    const wasDrag = dragging;
    press = null;
    dragging = null;
    dragDx = 0;
    if (!wasDrag) return e.button === 0 ? open(item) : undefined; // right-click only opens the menu
    // Dropped outside the dock: the leave event was skipped while dragging, run it now.
    const r = dock.getBoundingClientRect();
    if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top - 40 || e.clientY > r.bottom) onLeave();
  }

  // ---- Context menus (lumbak's own menu window, see $lib/menu). ----
  const up = $derived(cfg.position !== "top");
  const settingsAt = (section: string, widget?: string) => invoke("open_settings", { section, widget });

  function appMenu(e: MouseEvent, item: (typeof items)[number]) {
    previewHide();
    const n = item.wins.length;
    const menu: MenuItem[] = [
      {
        header: nameOf(item.app),
        sub: n > 1 ? t("menu.windows", { n }) : n ? t("menu.window") : t("menu.notRunning"),
        img: icons[item.app],
      },
      { sep: true },
      // Several windows: jump straight to one.
      ...(n > 1
        ? [
            ...item.wins.map((w): MenuItem => ({ label: w.title || nameOf(item.app), icon: "window", action: () => invoke("activate", { hwnd: w.hwnd }) })),
            { sep: true } as MenuItem,
          ]
        : []),
      n
        ? { label: t("menu.newWindow"), icon: "newWindow", action: () => invoke("launch", { app: item.app }) }
        : { label: t("menu.open"), icon: "open", action: () => invoke("launch", { app: item.app }) },
      isPinned(item.app)
        ? { label: t("menu.unpin"), icon: "unpin", action: () => (pins = pins.filter((p) => p.app !== item.app)) }
        : { label: t("menu.pin"), icon: "pin", action: () => (pins = [...pins, { app: item.app, name: nameOf(item.app) }]) },
      ...(n > 1
        ? [{ label: t("menu.minimizeAll"), icon: "minimize", action: () => item.wins.forEach((w) => invoke("minimize", { hwnd: w.hwnd })) } as MenuItem]
        : []),
      ...(n
        ? [
            { sep: true } as MenuItem,
            {
              label: n > 1 ? t("menu.closeAll") : t("menu.close"),
              icon: "close",
              danger: true,
              action: () => item.wins.forEach((w) => invoke("close_window", { hwnd: w.hwnd })),
            } as MenuItem,
          ]
        : []),
    ];
    showMenu(e, menu, up);
  }

  function set<K extends keyof typeof cfg>(key: K, value: (typeof cfg)[K]) {
    cfg[key] = value;
    saveSettings($state.snapshot(cfg));
  }

  /** Pill (null), full width or spread: mutually exclusive. */
  function setShape(shape: "fullWidth" | "spread" | null) {
    cfg.fullWidth = shape === "fullWidth";
    set("spread", shape === "spread");
  }

  // Spread: auto margins centre the main bar between its neighbours; this shifts it by half the
  // difference of the two sides so it sits at the exact centre (never over a neighbour).
  let spreadShift = $state(0);
  function measureSpread() {
    const main = dock?.querySelector<HTMLElement>(":scope > .main-bubble");
    if (!main) return;
    const bs = [...dock.querySelectorAll<HTMLElement>(":scope > .bubble")];
    const i = bs.indexOf(main);
    const side = (list: HTMLElement[]) => list.reduce((s, b) => s + b.offsetWidth + 8, 0); // + .dock gap
    const [l, r] = [side(bs.slice(0, i)), side(bs.slice(i + 1))];
    const room = Math.max(0, (dock.clientWidth - l - r - main.offsetWidth) / 2);
    const next = Math.round(Math.max(-room, Math.min(room, (r - l) / 2)));
    if (next !== spreadShift) {
      spreadShift = next;
      tick().then(() => frame?.());
    }
  }
  $effect(() => {
    void order; // re-observe when bubbles come and go
    if (!cfg.spread || !dock) return void (spreadShift = 0);
    const ro = new ResizeObserver(measureSpread);
    ro.observe(dock);
    for (const b of dock.querySelectorAll(":scope > .bubble")) ro.observe(b);
    return () => ro.disconnect();
  });

  function dockMenu(e: MouseEvent) {
    showMenu(
      e,
      [
        { header: "lumbak", img: "/logo.svg" },
        { sep: true },
        { label: t("menu.settings"), icon: "settings", action: () => settingsAt("look") },
        { label: t("menu.customize"), icon: "sliders", action: () => settingsAt("dock") },
        { label: t("menu.widgets"), icon: "widgets", action: () => settingsAt("widgets") },
        { sep: true },
        {
          choices: [
            { label: t("menu.bottom"), on: cfg.position === "bottom", action: () => set("position", "bottom") },
            { label: t("menu.top"), on: cfg.position === "top", action: () => set("position", "top") },
          ],
        },
        {
          label: t("menu.style"),
          icon: "palette",
          items: (Object.keys(STYLES) as StyleName[]).map((st) => ({
            label: STYLES[st].name,
            icon: st === cfg.style ? "check" : undefined,
            action: () => {
              patch(cfg, withStyle($state.snapshot(cfg), st));
              saveSettings($state.snapshot(cfg));
            },
          })),
        },
        { label: t("menu.fullWidth"), icon: "width", checked: cfg.fullWidth, action: () => setShape(cfg.fullWidth ? null : "fullWidth") },
        { label: t("menu.spread"), icon: "spread", checked: cfg.spread, action: () => setShape(cfg.spread ? null : "spread") },
        { label: t("menu.magnify"), icon: "magnify", checked: cfg.magnify, action: () => set("magnify", !cfg.magnify) },
        { sep: true },
        { label: t("menu.quit"), icon: "power", danger: true, action: () => invoke("quit") },
      ],
      up,
    );
  }

  function widgetMenu(e: MouseEvent, w: WidgetInstance) {
    const def = widgetDef(w.type);
    if (!def) return;
    const change = (fn: () => unknown) => () => {
      fn();
      saveSettings($state.snapshot(cfg));
    };
    const card = cardOf(cfg, w);
    const at = card.indexOf(w);
    // Every other card (or lone widget) this one could join.
    const targets = new Map(
      cfg.widgets
        .filter((x) => !card.includes(x) && widgetDef(x.type))
        .map((x) => [x.place === "bubble" ? cardKey(x) : x.id, x]),
    );
    const names = (x: WidgetInstance) => cardOf(cfg, x).map((m) => t(widgetDef(m.type)?.nameKey ?? m.type)).join(" + ");
    showMenu(
      e,
      [
        { header: t(def.nameKey), svg: def.icon.replace(/^<svg[^>]*>|<\/svg>$/g, "") },
        { sep: true },
        { label: t("menu.configure"), icon: "sliders", action: () => settingsAt("widgets", w.id) },
        {
          choices: (["dock", "bubble", "tray"] as const).map((place) => ({
            label: t(`menu.place.${place}`),
            on: w.place === place,
            action: change(() => (w.place = place)),
          })),
        },
        { sep: true },
        ...(card.length > 1
          ? [
              ...(at > 0 ? [{ label: t("menu.moveLeft"), action: change(() => moveInCard(cfg, w, -1)) }] : []),
              ...(at < card.length - 1 ? [{ label: t("menu.moveRight"), action: change(() => moveInCard(cfg, w, 1)) }] : []),
              { label: t("menu.leaveCard"), icon: "unpin", action: change(() => leaveCard(cfg, w)) } as MenuItem,
            ]
          : []),
        ...[...targets.values()].map(
          (x): MenuItem => ({ label: t("menu.joinWith", { name: names(x) }), icon: "plus", action: change(() => joinCard(cfg, w, x)) }),
        ),
        { sep: true },
        { label: t("menu.addWidget"), icon: "plus", action: () => settingsAt("widgets") },
        { sep: true },
        { label: t("menu.removeWidget"), icon: "trash", danger: true, action: change(() => cfg.widgets.splice(cfg.widgets.indexOf(w), 1)) },
      ],
      up,
    );
  }

  function startMenu(e: MouseEvent) {
    showMenu(
      e,
      [
        { label: t("menu.startOpen"), icon: "windows", action: () => invoke("start_menu") },
        { sep: true },
        { label: t("menu.winSettings"), icon: "settings", action: () => invoke("launch", { app: "ms-settings:" }) },
        { label: t("menu.taskmgr"), icon: "gauge", action: () => invoke("launch", { app: "taskmgr.exe" }) },
        { label: t("menu.explorer"), icon: "folder", action: () => invoke("launch", { app: "explorer.exe" }) },
        { label: t("menu.run"), icon: "run", action: () => invoke("launch", { app: "shell:::{2559a1f3-21d7-11d4-bdaf-00c04f60b9f0}" }) },
        { sep: true },
        ...(cfg.splitStart
          ? []
          : [{ label: t("menu.startSep"), checked: cfg.startSeparator, action: () => set("startSeparator", !cfg.startSeparator) } as MenuItem]),
        { label: t("menu.startCustomize"), icon: "sliders", action: () => settingsAt("dock") },
      ],
      up,
    );
  }

  // Tell Rust the bar size whenever it settles (debounced: not mid-animation, not while hovered).
  let resizeTimer: ReturnType<typeof setTimeout>;
  function scheduleResize() {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => {
      if (hovering || !dock) return;
      invoke("resize_dock", {
        width: Math.ceil(dock.offsetWidth),
        height: barH,
        padY,
        top: cfg.position === "top",
      });
    }, 220);
  }
  $effect(() => {
    // Re-layout when any geometry setting changes.
    [barH, padY, cfg.position, cfg.fullWidth, cfg.spread];
    scheduleResize();
  });
  $effect(() => {
    JSON.stringify(cfg.glass); // re-render the glass on any glass/shape change
    cfg.radius;
    frame?.();
  });

  onMount(() => {
    const win = getCurrentWindow();
    let winPos = { x: 0, y: 0 };
    let mon = { x: 0, y: 0, w: 1920, h: 1080 };

    async function refreshGeometry() {
      const [p, m] = await Promise.all([win.outerPosition(), currentMonitor()]);
      winPos = p;
      if (m) {
        mon = { x: m.position.x, y: m.position.y, w: m.size.width, h: m.size.height };
        monitorWidth = m.size.width / m.scaleFactor;
      }
      frame!();
    }
    frame = () => {
      const g = $state.snapshot(cfg.glass);
      for (const { el, glass } of surfaces) {
        const r = el.getBoundingClientRect();
        glass({
          origin: [winPos.x - mon.x + r.left * devicePixelRatio, winPos.y - mon.y + r.top * devicePixelRatio],
          screen: [mon.w, mon.h],
          radius: cfg.radius,
          glass: g,
        });
      }
    };

    let wallKey = "";
    async function loadWallpaper() {
      const w = await invoke<{ key: string; data: string } | null>("wallpaper", { since: wallKey });
      if (!w) return;
      wallKey = w.key;
      // Keep only a screen-sized copy, uploaded once: the glass never needs more than a texel per
      // screen pixel, and a 4K wallpaper is 33 MB decoded (44 MB with mips).
      const full = await createImageBitmap(await (await fetch(w.data)).blob());
      const fit = Math.min(1, Math.max((screen.width * devicePixelRatio) / full.width, (screen.height * devicePixelRatio) / full.height));
      const bmp = await createImageBitmap(full, {
        resizeWidth: Math.round(full.width * fit),
        resizeHeight: Math.round(full.height * fit),
        resizeQuality: "high",
      });
      setWallpaper(bmp, full.width);
      full.close();
      bmp.close();
      frame?.();
    }

    const poll = async () => {
      const s = await invoke<{ windows: Win[]; active: number }>("list_windows");
      // Optionally only the windows on this dock's monitor (pinned apps show everywhere).
      if (cfg.perMonitor) s.windows = s.windows.filter((w) => w.monitor[0] === mon.x && w.monitor[1] === mon.y);
      wins = s.windows;
      active = s.active;
      if (dragging) return;
      // Stable order: keep known icons where they are, drop closed unpinned ones, append new ones.
      const running = new Set(s.windows.map((w) => w.app));
      const keep = (a: string) => isPinned(a) || running.has(a);
      // Closed apps shrink away first (CSS .leaving), then leave the list. Not a Svelte outro:
      // with animate:flip Svelte takes outroing items out of the flow, so the gap snapped shut.
      if (leaving.some(keep)) leaving = leaving.filter((a) => !keep(a)); // reopened mid-exit
      for (const a of layout) {
        if (keep(a) || leaving.includes(a)) continue;
        leaving = [...leaving, a];
        setTimeout(() => {
          leaving = leaving.filter((x) => x !== a);
          if (!keep(a)) layout = layout.filter((x) => x !== a);
        }, 260);
      }
      const next = layout.filter((a) => keep(a) || leaving.includes(a));
      for (const p of pins) if (!next.includes(p.app)) next.push(p.app);
      for (const w of s.windows) if (!next.includes(w.app)) next.push(w.app);
      if (next.join("\n") !== layout.join("\n")) layout = next;
    };
    const loadTray = async () => (tray = await invoke<TrayItem[]>("tray_icons"));
    // Rust emits "tray" on every icon change; the slow poll only drops icons of apps that died
    // without removing them (nothing reports that).
    const unlistenTray = listen("tray", loadTray);
    // Focus changes come from Rust right away; the poll catches up on the rest.
    const unlistenFg = listen<number>("foreground", (e) => {
      active = e.payload;
      poll();
    });
    // Rust emits "windows" on window events (apps.rs watch_fullscreen): the slow poll is only a
    // fallback for what no event covers (a window snapped to another monitor with the keyboard).
    const unlistenWins = listen("windows", poll);
    // Run now and every few seconds, paused while this window is hidden. The wallpaper has no poll:
    // Rust emits "wallpaper" when it may have changed, and it's checked again on showing.
    const timers = [
      every(poll, 5000),
      whileVisible(() => (loadWallpaper(), onEvent("wallpaper", loadWallpaper))),
      every(loadTray, 60000),
    ];

    // Settings and every dock (one per monitor) share localStorage: follow each other's changes.
    const onStorage = (e: StorageEvent) => {
      if (e.key === "settings") patch(cfg, loadSettings());
      else if (e.key === "pins" && e.newValue) pins = JSON.parse(e.newValue);
      else if (e.key === layoutKey && e.newValue && !dragging) layout = JSON.parse(e.newValue);
      else if (e.key === "trayPins" && e.newValue) trayPins = JSON.parse(e.newValue);
      else if (e.key === "chevronAt" && e.newValue) chevronAt = Number(e.newValue);
    };
    addEventListener("storage", onStorage);

    const ro = new ResizeObserver(() => {
      frame!();
      // The bar's width animates (apps coming and going): keep the clickable area on it.
      if (!hovering) invoke("clip_dock", { width: Math.ceil(dock.offsetWidth) });
      scheduleResize();
    });
    ro.observe(dock);
    const unlisten = [win.onMoved(refreshGeometry), win.onResized(refreshGeometry)];
    refreshGeometry();

    return () => {
      timers.forEach((stop) => stop());
      unlistenTray.then((f) => f());
      unlistenFg.then((f) => f());
      unlistenWins.then((f) => f());
      removeEventListener("storage", onStorage);
      ro.disconnect();
      unlisten.forEach((p) => p.then((f) => f()));
    };
  });
</script>

{#snippet mainPart()}
    {#if !cfg.splitStart}
      {@render startTile()}
      {#if items.length && cfg.startSeparator}<span class="sep"></span>{/if}
    {/if}

    {#each items as item, i (item.app)}
      {@const isActive = item.wins.some((w) => w.hwnd === active)}
      <button
        bind:this={tiles[i + 1]}
        animate:flip={{ duration: dragging && dragging !== item.app ? 160 : 0 }}
        in:grow
        class:leaving={leaving.includes(item.app)}
        class="tile app"
        class:dragging={dragging === item.app}
        class:previewing={previewApp === item.app}
        style:--s={scales[i + 1] ?? 1}
        style:translate={dragging === item.app ? `${dragDx}px -6px` : offsets[i + 1] ? `${offsets[i + 1]}px` : null}
        aria-label={nameOf(item.app)}
        onpointerdown={(e) => {
          previewHide();
          onDown(e, item.app);
        }}
        onpointerenter={(e) => previewShow(item, e.currentTarget)}
        onpointerleave={previewHide}
        onpointermove={onDragMove}
        onpointerup={(e) => onUp(e, item)}
        onpointercancel={(e) => onUp(e, item)}
        oncontextmenu={(e) => appMenu(e, item)}
      >
        {#if icons[item.app]}
          <img src={icons[item.app]} alt="" draggable="false" />
        {:else}
          <span class="placeholder">{nameOf(item.app).slice(0, 1)}</span>
        {/if}
        <!-- One dot per window (up to 3), so several open ones show at a glance. -->
        {#if item.wins.length}
          <span class="dots">
            {#each { length: Math.min(item.wins.length, 3) } as _, d}
              <span class="dot" class:active={isActive && d === 0}></span>
            {/each}
          </span>
        {/if}
        <span class="label">{nameOf(item.app)}</span>
      </button>
    {/each}

    {#each cfg.widgets.filter((w) => w.place === "dock") as w (w.id)}
      {#if widgetDef(w.type)}
        <span class="sep"></span>
        {@render widget(w)}
      {/if}
    {/each}
    {#if !cfg.splitTray}
      <span class="sep"></span>
      {@render trayPart()}
    {/if}
{/snippet}

{#snippet widget(w: WidgetInstance)}
  {@const def = widgetDef(w.type)}
  {#if def}
    <!-- Memoized: the tray row is rebuilt on every tray update, and passing w.opts straight through
         re-ran every widget's effects with it (they blanked and refetched: blinking). -->
    {@const opts = w.opts}
    <div class="widget" class:tray-widget={w.place === "tray"} role="group" oncontextmenu={(e) => widgetMenu(e, w)}>
      <def.View {opts} iconSize={cfg.iconSize} barHeight={barH} top={cfg.position === "top"} />
    </div>
  {/if}
{/snippet}

{#snippet startTile()}
<button
  bind:this={tiles[0]}
  class="tile start"
  style:--s={scales[0] ?? 1}
  style:translate={offsets[0] ? `${offsets[0]}px` : null}
  aria-label="Inicio"
  onclick={() => invoke("start_menu")}
  oncontextmenu={startMenu}
>
  {#if startImage(cfg.startIcon, cfg.startImage)}
    <img src={startImage(cfg.startIcon, cfg.startImage)} alt="" />
  {:else}
    <svg viewBox="0 0 24 24" aria-hidden="true" style:color={startColor(cfg.startColor, cfg.accent)}>
      {@html START_ICONS[cfg.startIcon as keyof typeof START_ICONS] ?? START_ICONS.grid}
    </svg>
  {/if}
  <span class="label">Inicio</span>
</button>
{/snippet}

{#snippet trayPart()}
    {#each trayRow as item (item.key)}
      {#if item.pin}
        {@const t = item.pin}
        <button
          class="tray-pin"
          class:ghosted={trayDrag?.t.id === t.id}
          aria-label={t.tip}
          title={t.tip}
          transition:grow|global
          onpointerdown={(e) => trayDown(e, t)}
          onpointermove={trayMove}
          onpointerup={trayUp}
          onpointercancel={trayUp}
          onclick={() => trayLeft(t, false)}
          ondblclick={() => trayDouble(t)}
          oncontextmenu={(e) => trayRight(e, t)}
        >
          <img src={t.icon} alt="" draggable="false" />
        </button>
      {:else if item.widget}
        {@render widget(item.widget)}
      {:else}
      <div class="tray-wrap">
        <button
          class="chevron"
          class:open={trayOpen}
          aria-label="Mostrar iconos ocultos"
          aria-expanded={trayOpen}
          title="Mostrar iconos ocultos (arrastra para moverla)"
          onpointerdown={chevronDown}
          onclick={() => {
            if (chevronDragged) return;
            trayOpen = !trayOpen;
            if (trayOpen) settle(true);
          }}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 10l4-4 4 4" /></svg>
        </button>
        {#if trayOpen}
          <div class="tray" role="menu" transition:scale={{ start: 0.92, duration: 140, easing: cubicOut }}>
            <div class="tray-grid">
              {#each panelTray as t (t.key)}
                <button
                  class="tray-icon"
                  class:ghosted={trayDrag?.t.id === t.id}
                  aria-label={t.tip}
                  onpointerenter={() => (trayTip = t.tip)}
                  onpointerdown={(e) => trayDown(e, t)}
                  onpointermove={trayMove}
                  onpointerup={trayUp}
                  onpointercancel={trayUp}
                  onclick={() => trayLeft(t, true)}
                  ondblclick={() => trayDouble(t)}
                  oncontextmenu={(e) => trayRight(e, t)}
                >
                  <img src={t.icon} alt="" draggable="false" />
                </button>
              {/each}
            </div>
            <div class="tray-tip">{trayTip || "Arrastra un icono a la barra para fijarlo"}</div>
          </div>
        {/if}
      </div>
      {/if}
    {/each}
{/snippet}

<svelte:window oncontextmenu={(e) => e.preventDefault()} />

<div class="wrap" class:top={cfg.position === "top"}>
  <main
    bind:this={dock}
    class="dock"
    class:dark={isLight(cfg.glass)}
    class:magnify={cfg.magnify}
    class:hovering
    style:--r="{cfg.radius}px"
    style:--tile="{tile}px"
    style:--icon="{cfg.iconSize}px"
    style:--accent={cfg.accent}
    style:height="{barH}px"
    class:full={cfg.fullWidth}
    class:spread={cfg.spread}
    style:width={cfg.fullWidth || cfg.spread ? `${monitorWidth - 2 * EDGE_GAP}px` : null}
    oncontextmenu={dockMenu}
    onpointerdowncapture={() => {
      closeMenu();
      if (menuOpen) invoke("dismiss_menu");
    }}
    onpointerenter={onEnter}
    onpointermove={onMove}
    onpointerleave={onLeave}
  >
    {#each order as key (key)}
      {@const moving = bubbleDrag?.moved && bubbleDrag.key === key}
      <div
        class="bubble"
        role="group"
        class:main-bubble={key === "main"}
        class:moving
        class:merge={mergeInto === key}
        data-key={key}
        use:glassy
        animate:flip={{ duration: moving ? 0 : 180 }}
        style:translate={moving ? `${bubbleDrag!.dx}px 0` : null}
        style:--shift={key === "main" && spreadShift ? `${spreadShift}px` : null}
        onpointerdown={(e) => bubbleDown(e, key)}
        onpointermove={bubbleMove}
        onpointerup={bubbleUp}
        onpointercancel={bubbleUp}
        onclickcapture={(e) => {
          if (!bubbleMoved) return;
          e.stopPropagation();
          e.preventDefault();
        }}
      >
        {#if key === "main"}
          {@render mainPart()}
        {:else if key === "start"}
          {@render startTile()}
        {:else if key === "tray"}
          {@render trayPart()}
        {:else}
          {#each cfg.widgets.filter((x) => x.place === "bubble" && cardKey(x) === key) as w, i (w.id)}
            {#if i}<span class="sep"></span>{/if}
            {@render widget(w)}
          {/each}
        {/if}
      </div>
    {/each}
  </main>
  {#if trayDrag}
    <img class="tray-ghost" src={trayDrag.t.icon} alt="" style:left="{trayDrag.x}px" style:top="{trayDrag.y}px" />
  {/if}
</div>

<style>
  :global(html, body) {
    margin: 0;
    height: 100%;
    background: transparent;
    overflow: hidden;
    user-select: none;
    font-family: "Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif;
  }

  .wrap {
    box-sizing: border-box;
    height: 100vh;
    padding-bottom: 10px; /* EDGE_GAP: the window reaches the screen edge */
    display: flex;
    justify-content: center;
    align-items: flex-end;
  }
  .wrap.top {
    padding: 10px 0 0;
    align-items: flex-start;
  }

  /* The bar: one or more glass bubbles side by side. */
  .dock {
    --fg: #fff;
    position: relative;
    box-sizing: border-box;
    flex: none;
    display: inline-flex;
    justify-content: center;
    gap: 8px;
    white-space: nowrap;
    color: var(--fg);
    /* Pill <-> full width glides (width auto -> px needs interpolate-size). */
    interpolate-size: allow-keywords;
    transition: width 0.4s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .bubble {
    position: relative;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 0 14px;
    border-radius: var(--r);
    isolation: isolate; /* its glass and hit area (z-index -1) stay inside it, under its content */
  }
  /* Widgets embedded by the tray (the clock): a little room before the bubble's edge. */
  .widget.tray-widget {
    padding-right: 6px;
  }
  .widget {
    display: flex;
    align-items: center;
    height: 100%;
    padding: 0 4px;
  }
  /* A widget with nothing to show (e.g. media while nothing plays) takes no room. */
  .bubble:has(> .widget):not(:has(> .widget:not(:empty))), /* a card hides only when every widget in it is empty */
  .sep:has(+ .widget:empty),
  .widget:empty {
    display: none;
  }
  .bubble.moving {
    z-index: 2;
    filter: drop-shadow(0 6px 14px rgb(0 0 0 / 0.3));
  }
  .bubble.merge {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  /* The dragged card sits right over its target: see through it. */
  .dock:has(.merge) .bubble.moving {
    opacity: 0.5;
  }
  .full .main-bubble {
    flex: 1;
  }
  /* Spread: the side bubbles go to the screen edges and the main bar sits at the exact centre
     (auto margins split the free space; --shift corrects for unequal sides, see spreadShift). */
  .spread .main-bubble {
    margin-inline: auto;
    left: var(--shift, 0px);
  }
  /* The approach zone around the bar (the window region includes it at rest, see lib.rs):
     EDGE_GAP above and below, SIDE_ZONE left and right. */
  .dock::before {
    content: "";
    position: absolute;
    inset: -10px -40px;
  }
  .dock.dark {
    --fg: #15171c;
  }

  /* Created by the glassy action, so not scoped. */
  /* Magnified icons grow the glass (--gl/--gr sideways, --gv away from the screen edge, set by
     growBubbles), and the hit area with it so the pointer stays "on the bar" over it. */
  .bubble > :global(canvas),
  .bubble::before {
    position: absolute;
    left: calc(-1 * var(--gl, 0px));
    bottom: 0;
    width: calc(100% + var(--gl, 0px) + var(--gr, 0px));
    height: calc(100% + var(--gv, 0px));
    z-index: -1;
  }
  .top .bubble > :global(canvas),
  .top .bubble::before {
    top: 0;
    bottom: auto;
  }
  .bubble > :global(canvas) {
    pointer-events: none;
  }
  .bubble::before {
    content: "";
  }

  /* A tile's box never changes (the bar doesn't resize): it slides by its offset (JS) while the
     icon grows out of the bar. */
  .tile {
    --size: var(--tile);
    position: relative;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    width: var(--size);
    height: var(--tile);
    padding: 0 0 5px;
    border: 0;
    border-radius: 12px;
    background: transparent;
    color: inherit;
    cursor: default;
    overflow: visible;
    transition: transform 0.15s; /* width/size are eased by the magnification loop */
  }
  .top .tile {
    align-items: flex-start;
    padding: 5px 0 0;
  }
  .tile > img,
  .tile > svg,
  .tile > .placeholder {
    flex: none;
    width: calc(var(--icon) * var(--s, 1));
    height: calc(var(--icon) * var(--s, 1));
  }
  .dock:not(.magnify) .tile:hover {
    background: color-mix(in srgb, var(--fg) 12%, transparent);
  }
  .tile:focus {
    outline: none;
  }
  .tile:focus-visible {
    outline: 2px solid var(--accent);
  }
  .tile:active {
    transform: scale(0.94);
  }
  .tile.leaving {
    pointer-events: none;
    animation: shrink-away 0.24s cubic-bezier(0.33, 1, 0.68, 1) forwards;
  }
  @keyframes shrink-away {
    to {
      width: 0;
      margin-inline: -2px;
      opacity: 0;
      scale: 0.4;
    }
  }
  .tile.dragging {
    z-index: 1;
    opacity: 0.85;
    transition: none;
  }

  /* App name above the (possibly magnified) icon, like a macOS dock label. */
  .label {
    position: absolute;
    bottom: calc(5px + var(--icon) * var(--s, 1) + 8px);
    left: 50%;
    translate: -50% 4px;
    padding: 3px 9px;
    border-radius: 7px;
    background: rgb(22 24 32 / 0.88);
    box-shadow:
      inset 0 0 0 1px rgb(255 255 255 / 0.12),
      0 4px 12px rgb(0 0 0 / 0.3);
    color: #fff;
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
    pointer-events: none;
    opacity: 0;
    /* No transition on position: it would slide up with the growing icon. */
    transition:
      opacity 0.1s,
      translate 0.1s;
  }
  .top .label {
    bottom: auto;
    top: calc(5px + var(--icon) * var(--s, 1) + 8px);
    translate: -50% -4px;
  }
  .hovering .tile:hover .label {
    opacity: 1;
    translate: -50% 0;
    transition-delay: 0.14s; /* appear once the icon has finished growing */
  }
  .hovering .tile.dragging .label,
  .hovering .tile.previewing .label {
    opacity: 0;
  }

  .start img {
    object-fit: contain;
  }
  .start svg {
    fill: currentColor;
    opacity: 0.92;
    padding: calc(var(--icon) * var(--s, 1) * 0.06);
    box-sizing: border-box;
  }

  .app img {
    filter: drop-shadow(0 2px 3px rgb(0 0 0 / 0.3));
  }
  .placeholder {
    display: grid;
    place-items: center;
    border-radius: 22%;
    background: color-mix(in srgb, var(--fg) 20%, transparent);
    font-weight: 600;
  }

  .dots {
    position: absolute;
    bottom: 0;
    display: flex;
    gap: 3px;
  }
  .top .dots {
    bottom: auto;
    top: 0;
  }
  .dot {
    width: 5px;
    height: 4px;
    border-radius: 2px;
    background: var(--fg);
    opacity: 0.5;
    transition:
      width 0.2s,
      opacity 0.2s,
      background 0.2s;
  }
  .dot.active {
    width: 14px;
    opacity: 1;
    background: var(--accent);
  }

  .sep {
    flex: none;
    width: 1px;
    height: 50%;
    margin: 0 6px;
    background: color-mix(in srgb, var(--fg) 22%, transparent);
  }

  /* ---- Tray: chevron + glass panel that opens above it. ---- */
  .tray-pin {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 32px;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: none;
  }
  .tray-pin:hover {
    background: color-mix(in srgb, var(--fg) 12%, transparent);
  }
  .tray-pin:focus {
    outline: none;
  }
  .tray-pin img {
    width: 18px;
    height: 18px;
  }
  .ghosted {
    opacity: 0.3;
  }
  .tray-ghost {
    position: fixed;
    z-index: 10;
    width: 22px;
    height: 22px;
    translate: -50% -50%;
    pointer-events: none;
    filter: drop-shadow(0 3px 6px rgb(0 0 0 / 0.5));
  }

  .tray-wrap {
    position: relative;
  }
  .chevron {
    display: grid;
    place-items: center;
    width: 26px;
    height: 32px;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: none;
    color: inherit;
  }
  .chevron:hover,
  .chevron.open {
    background: color-mix(in srgb, var(--fg) 12%, transparent);
  }
  .chevron:focus {
    outline: none;
  }
  .chevron svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
    transition: rotate 0.2s;
  }
  .chevron.open svg,
  .top .chevron:not(.open) svg {
    rotate: 180deg;
  }
  .top .chevron.open svg {
    rotate: 0deg;
  }

  .tray {
    position: absolute;
    right: -8px;
    bottom: calc(100% + 18px);
    padding: 8px;
    border-radius: 16px;
    background: rgb(24 26 34 / 0.97);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.16),
      inset 0 0 0 1px rgb(255 255 255 / 0.08),
      0 10px 30px rgb(0 0 0 / 0.45);
    color: #fff;
    transform-origin: bottom right;
  }
  .top .tray {
    bottom: auto;
    top: calc(100% + 18px);
    transform-origin: top right;
  }
  /* Invisible bridge over the gap to the chevron: crossing it doesn't count as leaving. */
  .tray::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    top: 100%;
    height: 24px;
  }
  .top .tray::after {
    top: auto;
    bottom: 100%;
  }
  .tray-grid {
    display: grid;
    grid-template-columns: repeat(4, 38px);
    gap: 4px;
  }
  .tray-icon {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    padding: 0;
    border: 0;
    border-radius: 10px;
    background: none;
  }
  .tray-icon:hover {
    background: rgb(255 255 255 / 0.12);
  }
  .tray-icon:focus {
    outline: none;
  }
  .tray-icon img {
    width: 20px;
    height: 20px;
  }
  .tray-tip {
    /* width 0 + min-width 100%: fills the grid's width but never widens the panel. */
    width: 0;
    min-width: 100%;
    box-sizing: border-box;
    margin-top: 6px;
    padding: 0 4px;
    font-size: 11.5px;
    opacity: 0.7;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

</style>
