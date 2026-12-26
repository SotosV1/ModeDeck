use crate::config::ModeConfig;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
#[cfg(target_os = "windows")]
const DETACHED_PROCESS: u32 = 0x0000_0008;
#[cfg(target_os = "windows")]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

pub const POWER_HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub const POWER_BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub const POWER_SAVER_GUID: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";

const SYSTEM_PROCESS_BLOCKLIST: &[&str] = &[
    "svchost",
    "conhost",
    "runtimebroker",
    "explorer",
    "dwm",
    "csrss",
    "wininit",
    "winlogon",
    "services",
    "lsass",
    "sihost",
    "taskhostw",
    "shellexperiencehost",
    "startmenuexperiencehost",
    "searchhost",
    "searchui",
    "textinputhost",
    "ctfmon",
    "fontdrvhost",
    "audiodg",
    "system",
    "idle",
    "registry",
    "memory compression",
    "wmiprvse",
    "spoolsv",
    "msedgewebview2",
    "applicationframehost",
    "systemsettings",
    "lockapp",
    "widgets",
    "widgetservice",
    "gamebar",
    "gamebarftserver",
    "modedeck",
    "cortana",
    "securityhealthsystray",
    "smartscreen",
    "dllhost",
    "cmd",
    "powershell",
    "pwsh",
    "windowsterminal",
    "openhands",
    "nvcontainer",
    "nvidia share",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledApp {
    pub name: String,
    pub app_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningApp {
    pub process_name: String,
    pub display_name: String,
    pub window_title: String,
    pub exe_path: Option<String>,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SwitchReport {
    pub mode_id: String,
    pub mode_name: String,
    pub processes_closed: usize,
    pub closed_names: Vec<String>,
    pub skipped_names: Vec<String>,
    pub power_plan_target: String,
    pub power_plan_changed: bool,
    pub apps_launched: usize,
    pub launched_names: Vec<String>,
    pub duration_ms: u64,
    pub warnings: Vec<String>,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PowerRestoreReport {
    pub power_plan_target: String,
    pub power_plan_changed: bool,
    pub duration_ms: u64,
    pub warnings: Vec<String>,
    pub timestamp_ms: u64,
}

#[derive(Debug, Deserialize)]
struct RawStartApp {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "AppID")]
    app_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawProcess {
    #[serde(rename = "ProcessName")]
    process_name: Option<String>,
    #[serde(rename = "MainWindowTitle")]
    main_window_title: Option<String>,
    #[serde(rename = "Path")]
    path: Option<String>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

#[cfg(target_os = "windows")]
fn run_powershell_json(script: &str) -> Result<String, String> {
    let full_script = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; {script}"
    );
    let output = hidden_command("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &full_script,
        ])
        .output()
        .map_err(|e| format!("Failed to invoke PowerShell: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("PowerShell exited with status {}", output.status.code().unwrap_or(-1))
        } else {
            stderr
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn parse_json_list<T: for<'de> Deserialize<'de>>(raw: &str) -> Result<Vec<T>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(Vec::new());
    }
    if trimmed.starts_with('[') {
        serde_json::from_str::<Vec<T>>(trimmed).map_err(|e| format!("JSON parse error: {e}"))
    } else {
        serde_json::from_str::<T>(trimmed)
            .map(|item| vec![item])
            .map_err(|e| format!("JSON parse error: {e}"))
    }
}

pub fn list_installed_apps() -> Vec<InstalledApp> {
    #[cfg(target_os = "windows")]
    {
        let script = "Get-StartApps | Where-Object { $_.Name -and $_.AppID } | Select-Object Name, AppID | ConvertTo-Json -Compress";
        let raw = match run_powershell_json(script) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let items: Vec<RawStartApp> = match parse_json_list(&raw) {
            Ok(v) => v,
            Err(_) => return Vec::new(),
        };

        let mut seen = HashSet::new();
        let mut apps = Vec::new();
        for item in items {
            let name = item.name.unwrap_or_default().trim().to_string();
            let app_id = item.app_id.unwrap_or_default().trim().to_string();
            if name.is_empty() || app_id.is_empty() {
                continue;
            }
            let lower_name = name.to_ascii_lowercase();
            if lower_name.starts_with("uninstall ")
                || lower_name.contains("release notes")
                || lower_name.ends_with(" documentation")
            {
                continue;
            }
            let key = app_id.to_ascii_lowercase();
            if seen.insert(key) {
                apps.push(InstalledApp { name, app_id });
            }
        }
        apps.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
        apps
    }

    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

fn friendly_display_name(process_base: &str, window_title: &str) -> String {
    let lower = process_base.to_ascii_lowercase();
    let known = match lower.as_str() {
        "chrome" => Some("Google Chrome"),
        "msedge" => Some("Microsoft Edge"),
        "firefox" => Some("Firefox"),
        "brave" => Some("Brave"),
        "opera" => Some("Opera"),
        "opera_gx" | "operagx" => Some("Opera GX"),
        "code" => Some("Visual Studio Code"),
        "cursor" => Some("Cursor"),
        "discord" => Some("Discord"),
        "spotify" => Some("Spotify"),
        "steam" | "steamwebhelper" => Some("Steam"),
        "epicgameslauncher" => Some("Epic Games Launcher"),
        "riotclientservices" | "riot client" => Some("Riot Client"),
        "battle.net" => Some("Battle.net"),
        "teams" | "ms-teams" => Some("Microsoft Teams"),
        "slack" => Some("Slack"),
        "notion" => Some("Notion"),
        "obsidian" => Some("Obsidian"),
        "onedrive" => Some("OneDrive"),
        "docker desktop" => Some("Docker Desktop"),
        "vlc" => Some("VLC Media Player"),
        "obs64" => Some("OBS Studio"),
        "notepad" => Some("Notepad"),
        "notepad++" => Some("Notepad++"),
        "telegram" => Some("Telegram"),
        "whatsapp" => Some("WhatsApp"),
        _ => None,
    };

    if let Some(name) = known {
        return name.to_string();
    }

    // Try last segment after " - " or " — " if meaningful
    if let Some(tail) = window_title
        .rsplit(" - ")
        .next()
        .or_else(|| window_title.rsplit(" — ").next())
    {
        let trimmed = tail.trim();
        if !trimmed.is_empty() && trimmed.len() <= 36 {
            return trimmed.to_string();
        }
    }

    // Capitalize process base name nicely
    let mut chars = process_base.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => process_base.to_string(),
    }
}

pub fn list_running_apps() -> Vec<RunningApp> {
    #[cfg(target_os = "windows")]
    {
        let script = "Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -ne '' } | Select-Object ProcessName, MainWindowTitle, Path | ConvertTo-Json -Compress";
        let raw = match run_powershell_json(script) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let items: Vec<RawProcess> = match parse_json_list(&raw) {
            Ok(v) => v,
            Err(_) => return Vec::new(),
        };

        let blocklist: HashSet<&str> = SYSTEM_PROCESS_BLOCKLIST.iter().copied().collect();
        let mut grouped: HashMap<String, RunningApp> = HashMap::new();

        for item in items {
            let base = item.process_name.unwrap_or_default().trim().to_string();
            let title = item.main_window_title.unwrap_or_default().trim().to_string();
            if base.is_empty() || title.is_empty() {
                continue;
            }
            let base_lower = base.to_ascii_lowercase();
            if blocklist.contains(base_lower.as_str()) {
                continue;
            }

            let exe_name = normalize_process_name(&base);
            let key = exe_name.to_ascii_lowercase();
            let exe_path = item
                .path
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty());

            grouped
                .entry(key)
                .and_modify(|entry| {
                    entry.count += 1;
                    if entry.exe_path.is_none() && exe_path.is_some() {
                        entry.exe_path = exe_path.clone();
                    }
                })
                .or_insert_with(|| RunningApp {
                    display_name: friendly_display_name(&base, &title),
                    process_name: exe_name,
                    window_title: title,
                    exe_path,
                    count: 1,
                });
        }

        let mut list: Vec<RunningApp> = grouped.into_values().collect();
        list.sort_by(|a, b| {
            a.display_name
                .to_ascii_lowercase()
                .cmp(&b.display_name.to_ascii_lowercase())
        });
        list
    }

    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

pub fn resolve_power_plan(plan: &str) -> (String, String) {
    let normalized = plan.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    match normalized.as_str() {
        "high_performance" | "high" | "gaming" | "performance" => {
            (POWER_HIGH_PERF_GUID.to_string(), "High Performance".to_string())
        }
        "balanced" | "default" | "normal" => {
            (POWER_BALANCED_GUID.to_string(), "Balanced".to_string())
        }
        "power_saver" | "saver" | "eco" => {
            (POWER_SAVER_GUID.to_string(), "Power Saver".to_string())
        }
        _ => (plan.trim().to_string(), plan.trim().to_string()),
    }
}

pub fn get_active_power_plan_key() -> String {
    match get_active_power_plan_guid() {
        Some(guid) => match guid.as_str() {
            g if g == POWER_HIGH_PERF_GUID => "high_performance".to_string(),
            g if g == POWER_BALANCED_GUID => "balanced".to_string(),
            g if g == POWER_SAVER_GUID => "power_saver".to_string(),
            other => other.to_string(),
        },
        None => "balanced".to_string(),
    }
}

fn normalize_process_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.to_ascii_lowercase().ends_with(".exe") {
        trimmed.to_string()
    } else {
        format!("{trimmed}.exe")
    }
}

fn list_running_processes() -> Result<HashSet<String>, String> {
    #[cfg(target_os = "windows")]
    {
        let output = hidden_command("tasklist")
            .args(["/NH", "/FO", "CSV"])
            .output()
            .map_err(|e| format!("Failed to query running processes: {e}"))?;

        if !output.status.success() {
            return Err(format!(
                "tasklist exited with status {}",
                output.status.code().unwrap_or(-1)
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut set = HashSet::new();
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('"') {
                if let Some(end_quote) = trimmed[1..].find('"') {
                    let image_name = &trimmed[1..1 + end_quote];
                    set.insert(image_name.to_ascii_lowercase());
                }
            }
        }
        Ok(set)
    }

    #[cfg(not(target_os = "windows"))]
    {
        Ok(HashSet::new())
    }
}

pub fn terminate_processes(names: &[String]) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut closed = Vec::new();
    let mut skipped = Vec::new();
    let mut warnings = Vec::new();

    if names.is_empty() {
        return (closed, skipped, warnings);
    }

    let running = match list_running_processes() {
        Ok(set) => set,
        Err(err) => {
            warnings.push(err);
            return (closed, skipped, warnings);
        }
    };

    for raw in names {
        let exe_name = normalize_process_name(raw);
        if exe_name.is_empty() {
            continue;
        }

        if !running.contains(&exe_name.to_ascii_lowercase()) {
            skipped.push(exe_name);
            continue;
        }

        #[cfg(target_os = "windows")]
        {
            match hidden_command("taskkill")
                .args(["/F", "/T", "/IM", &exe_name])
                .output()
            {
                Ok(out) if out.status.success() => {
                    closed.push(exe_name);
                }
                Ok(out) => {
                    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    let detail = if stderr.is_empty() {
                        format!("exit {}", out.status.code().unwrap_or(-1))
                    } else {
                        stderr
                    };
                    warnings.push(format!("Could not close {exe_name}: {detail}"));
                }
                Err(e) => {
                    warnings.push(format!("Failed to run taskkill for {exe_name}: {e}"));
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            warnings.push(format!("Process control is Windows-only ({exe_name})"));
        }
    }

    (closed, skipped, warnings)
}

fn get_active_power_plan_guid() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        let output = hidden_command("powercfg")
            .args(["/getactivescheme"])
            .output()
            .ok()?;

        if !output.status.success() {
            return None;
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        for token in stdout.split_whitespace() {
            let cleaned = token.trim_matches(|c: char| !c.is_ascii_hexdigit() && c != '-');
            if cleaned.len() == 36
                && cleaned.chars().nth(8) == Some('-')
                && cleaned.chars().nth(13) == Some('-')
                && cleaned.chars().nth(18) == Some('-')
                && cleaned.chars().nth(23) == Some('-')
            {
                return Some(cleaned.to_ascii_lowercase());
            }
        }
        None
    }

    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

pub fn set_power_plan(target: &str) -> (String, bool, Option<String>) {
    let (guid, label) = resolve_power_plan(target);

    #[cfg(target_os = "windows")]
    {
        let current = get_active_power_plan_guid();
        if current.as_deref() == Some(guid.to_ascii_lowercase().as_str()) {
            return (label, false, None);
        }

        match hidden_command("powercfg")
            .args(["/setactive", &guid])
            .output()
        {
            Ok(out) if out.status.success() => (label, true, None),
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let detail = if !stderr.is_empty() {
                    stderr
                } else if !stdout.is_empty() {
                    stdout
                } else {
                    format!("exit {}", out.status.code().unwrap_or(-1))
                };
                (
                    label,
                    false,
                    Some(format!("Power plan switch failed ({guid}): {detail}")),
                )
            }
            Err(e) => (
                label,
                false,
                Some(format!("Failed to execute powercfg: {e}")),
            ),
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        (
            label,
            false,
            Some("Power plan switching is Windows-only".to_string()),
        )
    }
}

fn strip_shell_prefix(entry: &str) -> &str {
    if entry.len() > 17 && entry[..17].eq_ignore_ascii_case("shell:appsfolder\\") {
        &entry[17..]
    } else {
        entry
    }
}

fn is_direct_drive_path(entry: &str) -> bool {
    let b = entry.as_bytes();
    b.len() >= 3
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && (b[2] == b'\\' || b[2] == b'/')
}

fn is_shell_app_id(entry: &str) -> bool {
    let inner = strip_shell_prefix(entry.trim());
    if is_direct_drive_path(inner) {
        return false;
    }
    let lower = entry.to_ascii_lowercase();
    if lower.starts_with("shell:appsfolder\\") {
        return true;
    }
    // Store/UWP AppIDs look like "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App"
    // or package/app identifiers without a drive letter path or file extension.
    if entry.contains('!') && !entry.starts_with("http") {
        return true;
    }
    if lower.starts_with("microsoft.") && !lower.ends_with(".exe") {
        return true;
    }
    false
}

fn shell_target_for(entry: &str) -> String {
    if entry.to_ascii_lowercase().starts_with("shell:appsfolder\\") {
        entry.to_string()
    } else {
        format!("shell:appsFolder\\{entry}")
    }
}

fn display_label_for_launch(entry: &str) -> String {
    let lower = entry.trim().to_ascii_lowercase();
    if lower == "https://" || lower == "http://" {
        return "Default Browser".to_string();
    }

    let stripped = entry
        .strip_prefix("shell:appsFolder\\")
        .or_else(|| entry.strip_prefix("shell:appsfolder\\"))
        .unwrap_or(entry);

    if let Some(filename) = Path::new(stripped).file_name().and_then(|s| s.to_str()) {
        if !filename.contains('!') {
            return filename.to_string();
        }
    }

    stripped
        .split('!')
        .next()
        .unwrap_or(stripped)
        .split('_')
        .next()
        .unwrap_or(stripped)
        .to_string()
}

pub fn launch_apps_detached(apps: &[String]) -> (Vec<String>, Vec<String>) {
    let mut launched = Vec::new();
    let mut warnings = Vec::new();

    for entry in apps {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            continue;
        }

        #[cfg(target_os = "windows")]
        {
            let clean_entry = strip_shell_prefix(trimmed);
            let mut cmd = if is_shell_app_id(trimmed) {
                let mut c = Command::new("explorer.exe");
                c.arg(shell_target_for(trimmed));
                c
            } else {
                let mut c = Command::new("cmd");
                c.args(["/C", "start", "", clean_entry]);
                c
            };
            cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);

            match cmd.spawn() {
                Ok(_) => {
                    launched.push(display_label_for_launch(trimmed));
                }
                Err(e) => {
                    warnings.push(format!("Failed to launch '{trimmed}': {e}"));
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            warnings.push(format!("App launching is Windows-only ('{trimmed}')"));
        }
    }

    (launched, warnings)
}

pub fn execute_mode(mode: &ModeConfig) -> SwitchReport {
    let started = Instant::now();
    let mut warnings = Vec::new();

    let (closed_names, skipped_names, kill_warnings) = terminate_processes(&mode.kill_processes);
    warnings.extend(kill_warnings);

    let (power_plan_target, power_plan_changed, power_warning) = set_power_plan(&mode.power_plan);
    if let Some(w) = power_warning {
        warnings.push(w);
    }

    let (launched_names, launch_warnings) = launch_apps_detached(&mode.launch_apps);
    warnings.extend(launch_warnings);

    let duration_ms = started.elapsed().as_millis() as u64;

    SwitchReport {
        mode_id: mode.id.clone(),
        mode_name: mode.name.clone(),
        processes_closed: closed_names.len(),
        closed_names,
        skipped_names,
        power_plan_target,
        power_plan_changed,
        apps_launched: launched_names.len(),
        launched_names,
        duration_ms,
        warnings,
        timestamp_ms: now_ms(),
    }
}

pub fn restore_balanced() -> PowerRestoreReport {
    let started = Instant::now();
    let (power_plan_target, power_plan_changed, warning) = set_power_plan("balanced");
    let warnings = warning.into_iter().collect();

    PowerRestoreReport {
        power_plan_target,
        power_plan_changed,
        duration_ms: started.elapsed().as_millis() as u64,
        warnings,
        timestamp_ms: now_ms(),
    }
}

pub fn open_in_default_editor(path: &Path) -> Result<(), String> {
    let path_str = path.to_string_lossy().to_string();

    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "start", "", &path_str]);
        cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("Could not open config file: {e}"))
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err(format!("Unsupported OS for opening '{path_str}'"))
    }
}
