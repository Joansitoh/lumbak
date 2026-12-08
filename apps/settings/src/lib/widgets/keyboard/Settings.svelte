<script lang="ts">
  // The tray language indicator's look, in the tray and taken out onto the bar alike: the text it
  // shows for each installed layout (`opts.labels`, by the layout's id), blank for Windows' own
  // (its code, with the keyboard under it when a language has several: the placeholder shows it).
  // The layouts are this PC's, read by Settings' backend (`keyboard_layouts`). Its click and hover
  // are the Tray page editor's own; the panel's parts are in PopSettings.
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import { Group, Note, Row, TextField } from "$lib/components";
  import type { SettingsProps } from "../types";
  import { LABEL_MAX, type KbdLayout, type KeyboardOpts } from "./index";

  let { opts }: SettingsProps<KeyboardOpts> = $props();

  // undefined: still reading; null: couldn't.
  let layouts = $state<KbdLayout[] | null | undefined>(undefined);
  invoke<KbdLayout[]>("keyboard_layouts").then(
    (l) => (layouts = Array.isArray(l) ? l : null),
    () => (layouts = null),
  );

  /** Windows' own text for a layout (widgets/keyboard.rs `label`, with nothing of the user's). */
  const auto = (l: KbdLayout) => (l.tag ? `${l.code} ${l.tag}` : l.code);

  /** Set (or clear, when blank) layout `id`'s text, at most LABEL_MAX characters. */
  function put(id: string, v: string) {
    const text = Array.from(v.trim()).slice(0, LABEL_MAX).join("");
    const { [id]: _, ...rest } = opts.labels ?? {};
    opts.labels = text ? { ...rest, [id]: text } : rest;
  }
</script>

{#if layouts === null}
  <Group title={t("keyboard.text")}><Note at="top">{t("keyboard.text.none")}</Note></Group>
{:else if layouts && layouts.length < 2}
  <Group title={t("keyboard.text")}><Note at="top">{t("keyboard.text.one")}</Note></Group>
{:else if layouts}
  <Group title={t("keyboard.text")}>
    <Note at="top">{t("keyboard.text.hint")}</Note>
    {#each layouts as l (l.id)}
      <Row label={l.name} hint={l.keyboard || undefined}>
        <span class="field">
          <TextField value={opts.labels?.[l.id] ?? ""} placeholder={auto(l)} oninput={(v) => put(l.id, v)} />
        </span>
      </Row>
    {/each}
  </Group>
{/if}

<style>
  /* A few letters: no need for the full-width field. */
  .field :global(input) {
    width: 96px;
    text-align: center;
  }
</style>
