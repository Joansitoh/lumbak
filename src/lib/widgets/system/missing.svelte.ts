import { invoke } from "@tauri-apps/api/core";
import { t } from "$lib/i18n.svelte";
import type { SystemStats } from "../types";
import type { MetricKey } from "./index";

/** Call from a component's init: returns why a metric is unavailable on this PC (null = fine / unknown yet). */
export function useMissing(): (k: MetricKey) => string | null {
  let s = $state<SystemStats | null>(null);
  invoke<SystemStats>("system_stats", { want: ["gpu", "temp"] }).then((v) => (s = v), () => {});
  return (k) => {
    if (!s) return null;
    if (k === "battery" && s.battery == null) return t("system.missing.battery");
    if (k === "cpuTemp" && s.cpuTemp == null) return t("system.missing.cpuTemp");
    if (k === "gpuTemp" && s.gpuTemp == null) return t("system.missing.sensor");
    if ((k === "gpu" || k === "gpuMem") && s.gpuMemTotal == null) return t("system.missing.gpu");
    return null;
  };
}
