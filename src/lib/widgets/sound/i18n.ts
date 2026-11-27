import { register } from "$lib/i18n.svelte";

register("sound", {
  en: {
    name: "Sound",
    desc: "Volume, output device, per-app mixer and microphone",
    volume: "Volume",
    mute: "Mute",
    unmute: "Unmute",
    micOn: "Microphone on: click to mute",
    micOff: "Microphone muted: click to unmute",
    output: "Output",
    apps: "Apps",
    system: "System sounds",
    hint: "Scroll to change the volume, click the speaker to mute",
    showValue: "Show percentage",
    showMic: "Show microphone button",
  },
  es: {
    name: "Sonido",
    desc: "Volumen, dispositivo de salida, mezclador por app y micrófono",
    volume: "Volumen",
    mute: "Silenciar",
    unmute: "Activar sonido",
    micOn: "Micrófono activo: clic para silenciar",
    micOff: "Micrófono silenciado: clic para activar",
    output: "Salida",
    apps: "Aplicaciones",
    system: "Sonidos del sistema",
    hint: "Rueda para cambiar el volumen, clic en el altavoz para silenciar",
    showValue: "Mostrar porcentaje",
    showMic: "Mostrar botón del micrófono",
  },
});
