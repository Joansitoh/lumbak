import { register } from "$lib/i18n.svelte";

register("peripherals", {
  en: {
    name: "Peripheral battery",
    desc: "The battery of the Bluetooth devices that report it to Windows: mouse, keyboard, headphones…",
    card: "Content",
    showValue: "Show percentage",
    onlyLow: "Only when the battery is low",
    "onlyLow.hint": "Shows only when a device is at 20% or less",
    panel: "Panel",
    "h.devices": "Devices and their battery",
    "h.devices.hint": "The connected ones that tell Windows their battery",
    "h.link": "Link to Bluetooth settings",
    // Settings' preview only: invented devices.
    "pv.mouse": "ACME Mouse",
    "pv.keys": "ACME Keys",
    "pv.buds": "ACME Buds",
    "pv.link": "Bluetooth & devices settings",
  },
  es: {
    name: "Batería de periféricos",
    desc: "La batería de los dispositivos Bluetooth que se la indican a Windows: ratón, teclado, auriculares…",
    card: "Contenido",
    showValue: "Mostrar porcentaje",
    onlyLow: "Solo con batería baja",
    "onlyLow.hint": "Se muestra solo cuando algún dispositivo tiene un 20 % o menos",
    panel: "Panel",
    "h.devices": "Dispositivos y su batería",
    "h.devices.hint": "Los conectados que le indican su batería a Windows",
    "h.link": "Enlace a la configuración de Bluetooth",
    "pv.mouse": "ACME Mouse",
    "pv.keys": "ACME Keys",
    "pv.buds": "ACME Buds",
    "pv.link": "Configuración de Bluetooth y dispositivos",
  },
});
