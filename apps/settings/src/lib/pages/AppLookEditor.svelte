<script lang="ts" module>
  import { invoke } from "@tauri-apps/api/core";
  import { LOOK_DEFAULT, type AppLook } from "$lib/settings";
  import { cfg } from "./state.svelte";

  /** `app`'s icon as the dock draws it with `look` (crates/core/src/shell/applook.rs, the same
   *  drawing), a PNG data URL; null when there's nothing to draw from. */
  export const lookIcon = (app: string, look: AppLook, accent: string) => invoke<string | null>("app_look", { app, look: { ...LOOK_DEFAULT, ...look }, accent }).catch(() => null);

  /** A look that changes nothing is no look: the App icons page lists only real changes. */
  const same = (a: AppLook, b: AppLook) => (Object.keys(LOOK_DEFAULT) as (keyof AppLook)[]).every((k) => a[k] === b[k]);
  export function putLook(app: string, next: AppLook) {
    const { [app]: _, ...rest } = cfg.appLooks;
    // Changed in place: an app keeps its place in the list (a new one goes last).
    cfg.appLooks = same(next, LOOK_DEFAULT) ? rest : { ...cfg.appLooks, [app]: next };
  }

  // "Copy format" / "Paste format", as Office's: an icon's effects and size (not its name or
  // image) onto other apps' icons. For this session.
  const FORMAT = ["tint", "tintStrength", "tintColorsOnly", "plate", "outline", "outlineWidth", "glow", "glowSize", "shadow", "scale"] as const;
  export const clip = $state<{ from: string; look: Partial<AppLook> | null }>({ from: "", look: null });
  export function copyFormat(app: string) {
    const l = { ...LOOK_DEFAULT, ...cfg.appLooks[app] };
    clip.from = app;
    clip.look = Object.fromEntries(FORMAT.map((k) => [k, l[k]]));
  }
  export function pasteFormat(app: string) {
    if (clip.look) putLook(app, { ...LOOK_DEFAULT, ...cfg.appLooks[app], ...clip.look });
  }
</script>

<script lang="ts">
  // One app's name and icon on the bar, as a view of its own like a tray icon's editor: the user's
  // own name, image and effects (settings `appLooks.<app key>`, the dock's apps/mod.rs `look_of`).
  // A look that changes nothing is removed, so the App icons page lists only real changes.
  // Opened from the App icons page (Icons.svelte), and from an app's menu on the bar ("Customize icon and name…").
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { Button, ColorPicker, Group, Row, Segmented, Slider, Switch, TextField } from "$lib/components";
  import { t } from "$lib/i18n.svelte";
  import { imageToIcon } from "$lib/start-icons";
  import Icon from "./Icon.svelte";
  import { ms } from "./state.svelte";

  let { app, name, onback }: { app: string; name: string; onback: () => void } = $props();

  const look = $derived<AppLook>({ ...LOOK_DEFAULT, ...(cfg.appLooks[app] ?? {}) });
  const set = (patch: Partial<AppLook>) => putLook(app, { ...look, ...patch });
  const reset = () => set({ ...LOOK_DEFAULT });

  // The preview, drawn again (debounced) as the options move.
  let src = $state<string | null>(null);
  $effect(() => {
    const l = $state.snapshot(look) as AppLook;
    const accent = cfg.accent;
    const id = setTimeout(async () => (src = await lookIcon(app, l, accent)), 60);
    return () => clearTimeout(id);
  });

  let picker: HTMLInputElement;
  async function pick() {
    const f = picker.files?.[0];
    picker.value = "";
    if (!f) return;
    try {
      set({ image: await imageToIcon(f) });
    } catch {}
  }

  // A colour option: off, the accent, or a colour of its own.
  const modes = $derived([
    { value: "", label: t("app.apps.color.off") },
    { value: "accent", label: t("app.apps.color.accent") },
    { value: "custom", label: t("app.apps.color.custom") },
  ]);
  const modeOf = (c: string) => (c === "" || c === "accent" ? c : "custom");
  const toColor = (v: string, was: string) => (v === "custom" ? (was.startsWith("#") ? was : "#ffffff") : v);
  const pct = (v: number) => `${Math.round(v * 100)}%`;
  const px = (v: number) => `${v} px`;
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !document.querySelector("[role=listbox], [popover]:popover-open") && onback()} />

{#snippet colour(key: "tint" | "plate" | "outline" | "glow")}
  <div class="color">
    <Segmented bind:value={() => modeOf(look[key]), (v) => set({ [key]: toColor(v, look[key]) })} options={modes} />
    {#if look[key].startsWith("#")}<ColorPicker bind:value={() => look[key], (v) => set({ [key]: v })} />{/if}
  </div>
{/snippet}

<div class="view" in:fly|global={{ x: 24, duration: ms(220), easing: cubicOut }}>
  <div class="bar">
    <Button variant="ghost" onclick={onback}>
      <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
    </Button>
  </div>

  <!-- The tile as the bar shows it: the icon the dock draws, its name over it as on hover. -->
  <div class="sticky">
    <div class="stage">
      <span class="label">{look.name || name}</span>
      {#if src}<img {src} alt="" />{:else}<span class="blank"></span>{/if}
    </div>
  </div>

  <Group>
    <Row label={t("app.apps.name")} hint={t("app.apps.name.hint")}>
      <TextField bind:value={() => look.name, (v) => set({ name: v })} placeholder={name} />
    </Row>
    <Row label={t("app.apps.image")}>
      <div class="buttons">
        {#if look.image}<Button onclick={() => set({ image: "" })}>{t("app.apps.image.own")}</Button>{/if}
        <Button onclick={() => picker.click()}>{t("app.apps.image.pick")}</Button>
      </div>
    </Row>
    <Row label={t("app.apps.scale")}>
      <Slider bind:value={() => look.scale, (v) => set({ scale: v })} min={0.5} max={1} step={0.05} format={pct} />
    </Row>
  </Group>

  <Group title={t("app.apps.effects")}>
    <Row label={t("app.apps.tint")} hint={t("app.apps.tint.hint")}>{@render colour("tint")}</Row>
    {#if look.tint}
      <Row label={t("app.apps.tintStrength")} hint={t("app.apps.tintStrength.hint")}>
        <Slider bind:value={() => look.tintStrength, (v) => set({ tintStrength: v })} min={0.1} max={1} step={0.05} format={pct} />
      </Row>
      <Row label={t("app.apps.tintColorsOnly")} hint={t("app.apps.tintColorsOnly.hint")}>
        <Switch bind:checked={() => look.tintColorsOnly, (v) => set({ tintColorsOnly: v })} />
      </Row>
    {/if}
    <Row label={t("app.apps.plate")} hint={t("app.apps.plate.hint")}>{@render colour("plate")}</Row>
    <Row label={t("app.apps.outline")}>{@render colour("outline")}</Row>
    {#if look.outline}
      <Row label={t("app.apps.outlineWidth")}>
        <Slider bind:value={() => look.outlineWidth, (v) => set({ outlineWidth: v })} min={1} max={8} step={0.5} format={px} />
      </Row>
    {/if}
    <Row label={t("app.apps.glow")}>{@render colour("glow")}</Row>
    {#if look.glow}
      <Row label={t("app.apps.glowSize")}>
        <Slider bind:value={() => look.glowSize, (v) => set({ glowSize: v })} min={2} max={16} step={1} format={px} />
      </Row>
    {/if}
    <Row label={t("app.apps.shadow")}>
      <Switch bind:checked={() => look.shadow, (v) => set({ shadow: v })} />
    </Row>
  </Group>

  <div class="foot">
    {#if clip.look && clip.from !== app}<Button onclick={() => pasteFormat(app)}>{t("app.apps.pasteFormat")}</Button>{/if}
    {#if cfg.appLooks[app]}
      <!-- Copied, back to the list to paint it on other icons. -->
      <Button onclick={() => (copyFormat(app), onback())}>{t("app.apps.copyFormat")}</Button>
      <Button variant="danger" onclick={reset}>{t("app.apps.reset")}</Button>
    {/if}
  </div>
</div>

<input bind:this={picker} type="file" accept="image/*" hidden onchange={pick} />

<style>
  .bar {
    margin-bottom: 14px;
  }
  .back {
    display: grid;
    rotate: 90deg;
  }
  .sticky {
    position: sticky;
    top: 0;
    z-index: 3;
    margin: 0 -6px;
    padding: 0 6px 18px;
    background: linear-gradient(var(--bg) 85%, transparent);
  }
  .stage {
    display: grid;
    justify-items: center;
    gap: 8px;
    padding: 18px 32px 22px;
    border-radius: 14px;
    background:
      radial-gradient(circle at 20% 10%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%),
      radial-gradient(circle at 85% 100%, rgb(138 92 255 / 0.35), transparent 60%),
      #17181d;
  }
  .stage img,
  .blank {
    width: 64px;
    height: 64px;
  }
  .label {
    max-width: 260px;
    padding: 3px 10px;
    overflow: hidden;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.55);
    color: #fff;
    font-size: 12px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .color,
  .buttons {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .foot {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    margin-top: 4px;
  }
</style>
