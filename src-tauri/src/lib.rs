mod config;
mod os;

use config::{build_smart_default_config, config_path, load_or_create_config, save_config, AppConfig};
use os::{
    execute_mode, get_active_power_plan_key, list_installed_apps, list_running_apps,
    open_in_default_editor, restore_balanced, InstalledApp, PowerRestoreReport, RunningApp,
    SwitchReport,
};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewWindow, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_notification::NotificationExt;

const WINDOW_PADDING_PX: f64 = 14.0;
const TRAY_ID: &str = "modedeck-tray";

pub struct AppState {
    pub editing_settings: AtomicBool,
    pub last_report: Mutex<Option<SwitchReport>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            editing_settings: AtomicBool::new(false),
            last_report: Mutex::new(None),
        }
    }
}

fn anchor_window_bottom_right(window: &WebviewWindow) {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());

    if let Some(monitor) = monitor {
        let work_area = monitor.work_area();
        let scale = monitor.scale_factor();
        let pad = (WINDOW_PADDING_PX * scale).round() as i32;

        if let Ok(outer_size) = window.outer_size() {
            let x = work_area.position.x + work_area.size.width as i32 - outer_size.width as i32 - pad;
            let y = work_area.position.y + work_area.size.height as i32 - outer_size.height as i32 - pad;
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
    }
}

fn show_and_anchor(window: &WebviewWindow) {
    anchor_window_bottom_right(window);
    let _ = window.show();
    let _ = window.set_focus();
}

fn toggle_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let is_visible = window.is_visible().unwrap_or(false);
        if is_visible {
            let _ = window.hide();
        } else {
            show_and_anchor(&window);
        }
    }
}

fn build_tray_menu(app: &AppHandle, cfg: &AppConfig) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;

    let toggle_item = MenuItem::with_id(app, "toggle", "Show / Hide ModeDeck", true, None::<&str>)?;
    menu.append(&toggle_item)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;

    for mode in &cfg.modes {
        let is_active = cfg.active_mode.as_deref() == Some(mode.id.as_str());
        let label = if is_active {
            format!("● {}", mode.name)
        } else {
            format!("  {}", mode.name)
        };
        let item_id = format!("mode:{}", mode.id);
        let item = MenuItem::with_id(app, item_id, label, true, None::<&str>)?;
        menu.append(&item)?;
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let reload_item = MenuItem::with_id(app, "reload", "Reload Config", true, None::<&str>)?;
    let balanced_item =
        MenuItem::with_id(app, "balanced", "Restore Balanced Power", true, None::<&str>)?;
    menu.append(&reload_item)?;
    menu.append(&balanced_item)?;

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit ModeDeck", true, None::<&str>)?;
    menu.append(&quit_item)?;

    Ok(menu)
}

fn refresh_tray_menu(app: &AppHandle) {
    if let (Some(tray), Ok(cfg)) = (app.tray_by_id(TRAY_ID), load_or_create_config()) {
        if let Ok(menu) = build_tray_menu(app, &cfg) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn send_switch_notification(app: &AppHandle, report: &SwitchReport) {
    let power_part = if report.power_plan_changed {
        format!("Power: {}", report.power_plan_target)
    } else {
        format!("Power: {} (unchanged)", report.power_plan_target)
    };

    let body = format!(
        "Closed {} • {} • Launched {} ({} ms)",
        report.processes_closed, power_part, report.apps_launched, report.duration_ms
    );

    let _ = app
        .notification()
        .builder()
        .title(&report.mode_name)
        .body(body)
        .show();
}

async fn apply_mode_internal(app: AppHandle, mode_id: String) -> Result<SwitchReport, String> {
    let cfg = load_or_create_config().map_err(|e| e.to_string())?;
    let mode = cfg
        .modes
        .iter()
        .find(|m| m.id == mode_id)
        .cloned()
        .ok_or_else(|| format!("Mode '{mode_id}' not found in config"))?;

    let should_notify = mode.show_notification;

    let report = tauri::async_runtime::spawn_blocking(move || execute_mode(&mode))
        .await
        .map_err(|e| format!("Background task error: {e}"))?;

    let mut updated_cfg = load_or_create_config().map_err(|e| e.to_string())?;
    updated_cfg.active_mode = Some(mode_id);
    if let Err(err) = save_config(&updated_cfg) {
        return Err(format!("Mode applied, but failed to save active state: {err}"));
    }

    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut slot) = state.last_report.lock() {
            *slot = Some(report.clone());
        }
    }

    refresh_tray_menu(&app);
    let _ = app.emit("mode-switched", &report);

    if should_notify {
        send_switch_notification(&app, &report);
    }

    Ok(report)
}

#[tauri::command]
fn get_config() -> Result<AppConfig, String> {
    load_or_create_config().map_err(|e| e.to_string())
}

#[tauri::command]
fn reload_config(app: AppHandle) -> Result<AppConfig, String> {
    let cfg = load_or_create_config().map_err(|e| e.to_string())?;
    refresh_tray_menu(&app);
    let _ = app.emit("config-reloaded", &cfg);
    Ok(cfg)
}

#[tauri::command]
fn save_app_config(app: AppHandle, config: AppConfig) -> Result<AppConfig, String> {
    save_config(&config).map_err(|e| e.to_string())?;
    refresh_tray_menu(&app);
    let _ = app.emit("config-reloaded", &config);
    Ok(config)
}

#[tauri::command]
async fn get_installed_apps() -> Result<Vec<InstalledApp>, String> {
    tauri::async_runtime::spawn_blocking(list_installed_apps)
        .await
        .map_err(|e| format!("Background scan error: {e}"))
}

#[tauri::command]
async fn get_running_apps() -> Result<Vec<RunningApp>, String> {
    tauri::async_runtime::spawn_blocking(list_running_apps)
        .await
        .map_err(|e| format!("Background scan error: {e}"))
}

#[tauri::command]
async fn capture_current_setup(app: AppHandle, mode_id: String) -> Result<AppConfig, String> {
    let (running, installed, power_key) = tauri::async_runtime::spawn_blocking(|| {
        (
            list_running_apps(),
            list_installed_apps(),
            get_active_power_plan_key(),
        )
    })
    .await
    .map_err(|e| format!("Background capture error: {e}"))?;

    let mut cfg = load_or_create_config().map_err(|e| e.to_string())?;
    let mode = cfg
        .modes
        .iter_mut()
        .find(|m| m.id == mode_id)
        .ok_or_else(|| format!("Mode '{mode_id}' not found in config"))?;

    let mut captured = Vec::new();
    let mut seen = HashSet::new();
    for app_entry in &running {
        // Prefer matching a StartApp ID so Store/UWP and desktop shortcuts launch cleanly
        let display_lower = app_entry.display_name.to_ascii_lowercase();
        let proc_base = app_entry
            .process_name
            .trim_end_matches(".exe")
            .to_ascii_lowercase();

        let matched_start_id = installed.iter().find(|inst| {
            let inst_name = inst.name.to_ascii_lowercase();
            inst_name == display_lower
                || inst_name.contains(&display_lower)
                || (proc_base.len() >= 4 && inst_name.contains(&proc_base))
        });

        let target = if let Some(inst) = matched_start_id {
            format!("shell:appsFolder\\{}", inst.app_id)
        } else if let Some(ref path) = app_entry.exe_path {
            path.clone()
        } else {
            continue;
        };

        if seen.insert(target.to_ascii_lowercase()) {
            captured.push(target);
        }
    }

    mode.power_plan = power_key;
    mode.launch_apps = captured;

    save_config(&cfg).map_err(|e| e.to_string())?;
    refresh_tray_menu(&app);
    let _ = app.emit("config-reloaded", &cfg);
    Ok(cfg)
}

#[tauri::command]
async fn reset_to_smart_defaults(app: AppHandle) -> Result<AppConfig, String> {
    let existing_hotkey = load_or_create_config().ok().map(|c| c.hotkey);
    let installed = tauri::async_runtime::spawn_blocking(list_installed_apps)
        .await
        .map_err(|e| format!("Background scan error: {e}"))?;

    let cfg = build_smart_default_config(&installed, existing_hotkey);
    save_config(&cfg).map_err(|e| e.to_string())?;
    refresh_tray_menu(&app);
    let _ = app.emit("config-reloaded", &cfg);
    Ok(cfg)
}

#[tauri::command]
async fn apply_mode(app: AppHandle, mode_id: String) -> Result<SwitchReport, String> {
    apply_mode_internal(app, mode_id).await
}

#[tauri::command]
async fn restore_balanced_power(app: AppHandle) -> Result<PowerRestoreReport, String> {
    let report = tauri::async_runtime::spawn_blocking(restore_balanced)
        .await
        .map_err(|e| format!("Background task error: {e}"))?;
    let _ = app.emit("power-restored", &report);
    Ok(report)
}

#[tauri::command]
fn open_config_file() -> Result<String, String> {
    let path = config_path().map_err(|e| e.to_string())?;
    if !path.exists() {
        let _ = load_or_create_config().map_err(|e| e.to_string())?;
    }
    open_in_default_editor(&path)?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn get_config_path() -> Result<String, String> {
    config_path()
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_editing_settings(state: State<'_, AppState>, editing: bool) {
    state.editing_settings.store(editing, Ordering::SeqCst);
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[tauri::command]
fn get_last_report(state: State<'_, AppState>) -> Option<SwitchReport> {
    state.last_report.lock().ok().and_then(|s| s.clone())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_config = load_or_create_config().unwrap_or_default();
    let hotkey = initial_config.hotkey.clone();

    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle_window(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| {
            let app_handle = app.handle().clone();

            // Register global hotkey (best-effort so conflicts don't crash launch)
            if !hotkey.trim().is_empty() {
                let _ = app_handle.global_shortcut().register(hotkey.as_str());
            }

            // Position main popup window in bottom-right above taskbar
            if let Some(window) = app.get_webview_window("main") {
                anchor_window_bottom_right(&window);

                let win_handle = window.clone();
                let state_handle = app_handle.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event {
                        let is_editing = state_handle
                            .try_state::<AppState>()
                            .map(|s| s.editing_settings.load(Ordering::SeqCst))
                            .unwrap_or(false);
                        if !is_editing {
                            let _ = win_handle.hide();
                        }
                    }
                });
            }

            // Build system tray icon & menu
            let menu = build_tray_menu(&app_handle, &initial_config)?;
            let mut tray_builder = TrayIconBuilder::with_id(TRAY_ID)
                .menu(&menu)
                .tooltip("ModeDeck")
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_window(tray.app_handle());
                    }
                })
                .on_menu_event(|app, event| {
                    let id = event.id().as_ref();
                    if id == "toggle" {
                        toggle_window(app);
                    } else if id == "quit" {
                        app.exit(0);
                    } else if id == "reload" {
                        if let Ok(cfg) = load_or_create_config() {
                            refresh_tray_menu(app);
                            let _ = app.emit("config-reloaded", &cfg);
                        }
                    } else if id == "balanced" {
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            if let Ok(report) =
                                tauri::async_runtime::spawn_blocking(restore_balanced).await
                            {
                                let _ = handle.emit("power-restored", &report);
                            }
                        });
                    } else if let Some(mode_id) = id.strip_prefix("mode:") {
                        let handle = app.clone();
                        let target = mode_id.to_string();
                        tauri::async_runtime::spawn(async move {
                            let _ = apply_mode_internal(handle, target).await;
                        });
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }

            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            reload_config,
            save_app_config,
            get_installed_apps,
            get_running_apps,
            capture_current_setup,
            reset_to_smart_defaults,
            apply_mode,
            restore_balanced_power,
            open_config_file,
            get_config_path,
            set_editing_settings,
            hide_window,
            get_last_report
        ])
        .run(tauri::generate_context!())
        .expect("error while running ModeDeck");
}
