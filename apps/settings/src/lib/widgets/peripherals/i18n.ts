import { register } from "$lib/i18n.svelte";

register("peripherals", {
  en: {
    name: "Peripheral battery",
    desc: "The battery of your mouse, keyboard, headphones…: over Bluetooth, or a Royal Kludge M3 mouse on its receiver",
    card: "Content",
    showValue: "Show percentage",
    onlyLow: "Only when the battery is low",
    "onlyLow.hint": "Shows only when a device is at 20% or less",
    which: "Shows connected Bluetooth devices that report their battery to Windows, and the Royal Kludge M3 mouse, on its USB receiver too. Other mice and keyboards with their own receiver (2.4 GHz) can't be read. With none, the widget isn't on the bar.",
    panel: "Panel",
    "h.devices": "Devices and their battery",
    "h.devices.hint": "The connected ones whose battery can be read",
    "h.link": "Link to Bluetooth settings",
    // Settings' preview only: invented devices.
    "pv.mouse": "ACME Mouse",
    "pv.keys": "ACME Keys",
    "pv.buds": "ACME Buds",
    "pv.link": "Bluetooth & devices settings",
  },
  es: {
    name: "Batería de periféricos",
    desc: "La batería de tu ratón, teclado, auriculares…: por Bluetooth, o de un ratón Royal Kludge M3 con su receptor",
    card: "Contenido",
    showValue: "Mostrar porcentaje",
    onlyLow: "Solo con batería baja",
    "onlyLow.hint": "Se muestra solo cuando algún dispositivo tiene un 20 % o menos",
    which: "Salen los dispositivos Bluetooth conectados que le indican su batería a Windows y el ratón Royal Kludge M3, también con su receptor USB. De otros ratones y teclados con receptor propio (2,4 GHz) no se puede leer. Si no hay ninguno, el widget no aparece en la barra.",
    panel: "Panel",
    "h.devices": "Dispositivos y su batería",
    "h.devices.hint": "Los conectados cuya batería se puede leer",
    "h.link": "Enlace a la configuración de Bluetooth",
    "pv.mouse": "ACME Mouse",
    "pv.keys": "ACME Keys",
    "pv.buds": "ACME Buds",
    "pv.link": "Configuración de Bluetooth y dispositivos",
  },
});
