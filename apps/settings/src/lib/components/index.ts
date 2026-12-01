// Settings UI kit. The API (props) is a contract shared by the settings app and every widget's
// Settings panel: restyle freely, but keep the props. Colors come from the settings app's CSS
// tokens (--accent, --bg, --surface, --line, --text-2, --text-3).
//   <Group title?>…rows…</Group>
//   <Row label hint? disabled?> {control} </Row>
//   <Switch bind:checked disabled? />
//   <Segmented bind:value options={[{ value, label }]} />
//   <Slider bind:value min max step format?={(v) => string} disabled? />
//   <Select bind:value options={[{ value, label }]} />
//   <TextField bind:value placeholder? type?="text|password|search" oninput?={(v) => …} />
//   <Button variant?="default|accent|danger|ghost" onclick …any <button> attribute>label</Button>
//   <Note at?="top|bottom|free" warn?>text</Note>
//   <MoveButtons first? last? onup ondown upLabel downLabel />
export { default as Group } from "./Group.svelte";
export { default as Row } from "./Row.svelte";
export { default as Switch } from "./Switch.svelte";
export { default as Segmented } from "./Segmented.svelte";
export { default as Slider } from "./Slider.svelte";
export { default as Select } from "./Select.svelte";
export { default as ColorPicker } from "./ColorPicker.svelte";
export { default as TextField } from "./TextField.svelte";
export { default as Button } from "./Button.svelte";
export { default as Note } from "./Note.svelte";
export { default as MoveButtons } from "./MoveButtons.svelte";
