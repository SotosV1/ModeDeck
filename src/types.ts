export interface ModeConfig {
  id: string;
  name: string;
  subtitle: string;
  accent: string;
  power_plan: string;
  kill_processes: string[];
  launch_apps: string[];
  audio_device: string | null;
  show_notification: boolean;
}

export interface AppConfig {
  active_mode: string | null;
  hotkey: string;
  modes: ModeConfig[];
}

export interface InstalledApp {
  name: string;
  app_id: string;
}

export interface RunningApp {
  process_name: string;
  display_name: string;
  window_title: string;
  exe_path: string | null;
  count: number;
}

export interface SwitchReport {
  mode_id: string;
  mode_name: string;
  processes_closed: number;
  closed_names: string[];
  skipped_names: string[];
  power_plan_target: string;
  power_plan_changed: boolean;
  apps_launched: number;
  launched_names: string[];
  duration_ms: number;
  warnings: string[];
  timestamp_ms: number;
}

export interface PowerRestoreReport {
  power_plan_target: string;
  power_plan_changed: boolean;
  duration_ms: number;
  warnings: string[];
  timestamp_ms: number;
}
