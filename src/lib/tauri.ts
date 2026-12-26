import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppConfig,
  InstalledApp,
  PowerRestoreReport,
  RunningApp,
  SwitchReport,
} from "../types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function fetchConfig(): Promise<AppConfig> {
  return invoke<AppConfig>("get_config");
}

export async function reloadConfigFromDisk(): Promise<AppConfig> {
  return invoke<AppConfig>("reload_config");
}

export async function saveAppConfig(config: AppConfig): Promise<AppConfig> {
  return invoke<AppConfig>("save_app_config", { config });
}

export async function fetchInstalledApps(): Promise<InstalledApp[]> {
  return invoke<InstalledApp[]>("get_installed_apps");
}

export async function fetchRunningApps(): Promise<RunningApp[]> {
  return invoke<RunningApp[]>("get_running_apps");
}

export async function captureCurrentSetup(modeId: string): Promise<AppConfig> {
  return invoke<AppConfig>("capture_current_setup", { modeId });
}

export async function resetToSmartDefaults(): Promise<AppConfig> {
  return invoke<AppConfig>("reset_to_smart_defaults");
}

export async function applyMode(modeId: string): Promise<SwitchReport> {
  return invoke<SwitchReport>("apply_mode", { modeId });
}

export async function restoreBalancedPower(): Promise<PowerRestoreReport> {
  return invoke<PowerRestoreReport>("restore_balanced_power");
}

export async function openConfigFile(): Promise<string> {
  return invoke<string>("open_config_file");
}

export async function setEditingSettings(editing: boolean): Promise<void> {
  return invoke<void>("set_editing_settings", { editing });
}

export async function hideWindow(): Promise<void> {
  return invoke<void>("hide_window");
}

export async function fetchLastReport(): Promise<SwitchReport | null> {
  return invoke<SwitchReport | null>("get_last_report");
}

export async function onModeSwitched(
  cb: (report: SwitchReport) => void
): Promise<UnlistenFn> {
  return listen<SwitchReport>("mode-switched", (event) => cb(event.payload));
}

export async function onConfigReloaded(
  cb: (config: AppConfig) => void
): Promise<UnlistenFn> {
  return listen<AppConfig>("config-reloaded", (event) => cb(event.payload));
}

export async function onPowerRestored(
  cb: (report: PowerRestoreReport) => void
): Promise<UnlistenFn> {
  return listen<PowerRestoreReport>("power-restored", (event) =>
    cb(event.payload)
  );
}
