use crate::os::{list_installed_apps, InstalledApp};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Could not resolve Windows AppData directory")]
    AppDataNotFound,
    #[error("I/O error accessing config file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid JSON in config file: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModeConfig {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub accent: String,
    pub power_plan: String,
    #[serde(default)]
    pub kill_processes: Vec<String>,
    #[serde(default)]
    pub launch_apps: Vec<String>,
    #[serde(default)]
    pub audio_device: Option<String>,
    #[serde(default = "default_show_notification")]
    pub show_notification: bool,
}

fn default_show_notification() -> bool {
    true
}

fn default_hotkey() -> String {
    "CommandOrControl+Shift+M".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub active_mode: Option<String>,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    pub modes: Vec<ModeConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_mode: Some("dev".to_string()),
            hotkey: default_hotkey(),
            modes: vec![
                ModeConfig {
                    id: "gaming".to_string(),
                    name: "Gaming Mode".to_string(),
                    subtitle: "High perf power, clears heavy background apps".to_string(),
                    accent: "emerald".to_string(),
                    power_plan: "high_performance".to_string(),
                    kill_processes: vec![
                        "OneDrive.exe".to_string(),
                        "Teams.exe".to_string(),
                        "Slack.exe".to_string(),
                        "Code.exe".to_string(),
                    ],
                    launch_apps: vec![],
                    audio_device: None,
                    show_notification: true,
                },
                ModeConfig {
                    id: "dev".to_string(),
                    name: "Dev / Focus Mode".to_string(),
                    subtitle: "Balanced power, closes distractions & launchers".to_string(),
                    accent: "cyan".to_string(),
                    power_plan: "balanced".to_string(),
                    kill_processes: vec![
                        "Discord.exe".to_string(),
                        "steam.exe".to_string(),
                        "EpicGamesLauncher.exe".to_string(),
                        "RiotClientServices.exe".to_string(),
                    ],
                    launch_apps: vec![],
                    audio_device: None,
                    show_notification: true,
                },
                ModeConfig {
                    id: "chill".to_string(),
                    name: "Chill / Media Mode".to_string(),
                    subtitle: "Quiet balanced plan, closes work apps".to_string(),
                    accent: "amber".to_string(),
                    power_plan: "balanced".to_string(),
                    kill_processes: vec![
                        "Code.exe".to_string(),
                        "Teams.exe".to_string(),
                        "Slack.exe".to_string(),
                        "Docker Desktop.exe".to_string(),
                    ],
                    launch_apps: vec![],
                    audio_device: None,
                    show_notification: true,
                },
            ],
        }
    }
}

struct KnownAppRule {
    keywords: &'static [&'static str],
    exclude_keywords: &'static [&'static str],
    exe_name: &'static str,
}

fn find_installed_match(installed: &[InstalledApp], rule: &KnownAppRule) -> Option<String> {
    for app in installed {
        let lower = app.name.to_ascii_lowercase();
        let excluded = rule
            .exclude_keywords
            .iter()
            .any(|ex| lower.contains(ex));
        if excluded {
            continue;
        }
        if rule.keywords.iter().any(|kw| lower.contains(kw)) {
            let id = app.app_id.trim();
            // Direct filesystem paths like "C:\...\Spotify.exe" should launch directly,
            // not via shell:appsFolder\
            let is_direct_path = id.len() >= 3
                && id.as_bytes()[0].is_ascii_alphabetic()
                && id.as_bytes()[1] == b':'
                && (id.as_bytes()[2] == b'\\' || id.as_bytes()[2] == b'/');
            if is_direct_path {
                return Some(id.to_string());
            }
            return Some(format!("shell:appsFolder\\{}", id));
        }
    }
    None
}

fn collect_matches(installed: &[InstalledApp], rules: &[KnownAppRule], limit: usize) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for rule in rules {
        if let Some(launch_id) = find_installed_match(installed, rule) {
            if seen.insert(launch_id.to_ascii_lowercase()) {
                result.push(launch_id);
                if result.len() >= limit {
                    break;
                }
            }
        }
    }
    result
}

fn collect_exes(installed: &[InstalledApp], rules: &[KnownAppRule]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for rule in rules {
        if find_installed_match(installed, rule).is_some() {
            let key = rule.exe_name.to_ascii_lowercase();
            if seen.insert(key) {
                result.push(rule.exe_name.to_string());
            }
        }
    }
    result
}

pub fn build_smart_default_config(installed: &[InstalledApp], existing_hotkey: Option<String>) -> AppConfig {
    let gaming_rules = [
        KnownAppRule { keywords: &["discord"], exclude_keywords: &[], exe_name: "Discord.exe" },
        KnownAppRule { keywords: &["steam"], exclude_keywords: &["support", "link"], exe_name: "steam.exe" },
    ];

    let launcher_kill_rules = [
        KnownAppRule { keywords: &["discord"], exclude_keywords: &[], exe_name: "Discord.exe" },
        KnownAppRule { keywords: &["steam"], exclude_keywords: &["support", "link"], exe_name: "steam.exe" },
        KnownAppRule { keywords: &["epic games"], exclude_keywords: &[], exe_name: "EpicGamesLauncher.exe" },
        KnownAppRule { keywords: &["riot client", "valorant", "league of legends"], exclude_keywords: &[], exe_name: "RiotClientServices.exe" },
        KnownAppRule { keywords: &["battle.net"], exclude_keywords: &[], exe_name: "Battle.net.exe" },
        KnownAppRule { keywords: &["xbox"], exclude_keywords: &["game bar"], exe_name: "XboxPcApp.exe" },
    ];

    let ide_rules = [
        KnownAppRule { keywords: &["visual studio code"], exclude_keywords: &[], exe_name: "Code.exe" },
        KnownAppRule { keywords: &["antigravity ide"], exclude_keywords: &[], exe_name: "AntigravityIDE.exe" },
        KnownAppRule { keywords: &["cursor"], exclude_keywords: &[], exe_name: "Cursor.exe" },
        KnownAppRule { keywords: &["intellij"], exclude_keywords: &[], exe_name: "idea64.exe" },
        KnownAppRule { keywords: &["pycharm"], exclude_keywords: &[], exe_name: "pycharm64.exe" },
        KnownAppRule { keywords: &["webstorm"], exclude_keywords: &[], exe_name: "webstorm64.exe" },
        KnownAppRule { keywords: &["rider"], exclude_keywords: &[], exe_name: "rider64.exe" },
        KnownAppRule { keywords: &["zed"], exclude_keywords: &[], exe_name: "Zed.exe" },
    ];

    let spotify_rules = [
        KnownAppRule { keywords: &["spotify"], exclude_keywords: &[], exe_name: "Spotify.exe" },
    ];

    let media_rules = [
        KnownAppRule { keywords: &["spotify"], exclude_keywords: &[], exe_name: "Spotify.exe" },
        KnownAppRule { keywords: &["vlc"], exclude_keywords: &[], exe_name: "vlc.exe" },
        KnownAppRule { keywords: &["netflix"], exclude_keywords: &[], exe_name: "Netflix.exe" },
        KnownAppRule { keywords: &["discord"], exclude_keywords: &[], exe_name: "Discord.exe" },
    ];

    let work_noise_rules = [
        KnownAppRule { keywords: &["microsoft teams", "teams"], exclude_keywords: &[], exe_name: "ms-teams.exe" },
        KnownAppRule { keywords: &["slack"], exclude_keywords: &[], exe_name: "slack.exe" },
        KnownAppRule { keywords: &["visual studio code"], exclude_keywords: &[], exe_name: "Code.exe" },
        KnownAppRule { keywords: &["cursor"], exclude_keywords: &[], exe_name: "Cursor.exe" },
        KnownAppRule { keywords: &["docker desktop"], exclude_keywords: &[], exe_name: "Docker Desktop.exe" },
        KnownAppRule { keywords: &["onedrive"], exclude_keywords: &[], exe_name: "OneDrive.exe" },
    ];

    // Gaming Mode: launch Discord & Steam, close work/heavy apps
    let gaming_launch = collect_matches(installed, &gaming_rules, 2);
    let mut gaming_kill = collect_exes(installed, &work_noise_rules);
    if gaming_kill.is_empty() {
        gaming_kill = vec!["OneDrive.exe".to_string(), "Teams.exe".to_string(), "Slack.exe".to_string()];
    }

    // Dev / Focus Mode: launch Spotify & ONE IDE (VS Code or fallback IDE), close Discord & gaming launchers
    let mut dev_launch = Vec::new();
    if let Some(spotify) = collect_matches(installed, &spotify_rules, 1).into_iter().next() {
        dev_launch.push(spotify);
    }
    if let Some(ide) = collect_matches(installed, &ide_rules, 1).into_iter().next() {
        dev_launch.push(ide);
    }
    let mut dev_kill = vec!["Discord.exe".to_string()];
    for exe in collect_exes(installed, &launcher_kill_rules) {
        if !dev_kill.iter().any(|k| k.eq_ignore_ascii_case(&exe)) {
            dev_kill.push(exe);
        }
    }

    // Chill / Media Mode: launch media + system default browser, close work/dev apps
    let mut chill_launch = collect_matches(installed, &media_rules, 2);
    chill_launch.push("https://".to_string());
    let mut chill_kill = collect_exes(installed, &work_noise_rules);
    if chill_kill.is_empty() {
        chill_kill = vec!["Code.exe".to_string(), "Teams.exe".to_string(), "Slack.exe".to_string()];
    }

    let gaming_sub = if gaming_launch.is_empty() {
        "High perf power, clears heavy background apps".to_string()
    } else {
        format!("High perf · {} apps ready, clears work apps", gaming_launch.len())
    };
    let dev_sub = if dev_launch.is_empty() {
        "Balanced power, closes distractions & launchers".to_string()
    } else {
        format!("Balanced · {} apps ready, closes distractions", dev_launch.len())
    };
    let chill_sub = if chill_launch.is_empty() {
        "Quiet balanced plan, closes work apps".to_string()
    } else {
        format!("Balanced · {} apps ready, closes work apps", chill_launch.len())
    };

    AppConfig {
        active_mode: Some("dev".to_string()),
        hotkey: existing_hotkey.unwrap_or_else(default_hotkey),
        modes: vec![
            ModeConfig {
                id: "gaming".to_string(),
                name: "Gaming Mode".to_string(),
                subtitle: gaming_sub,
                accent: "emerald".to_string(),
                power_plan: "high_performance".to_string(),
                kill_processes: gaming_kill,
                launch_apps: gaming_launch,
                audio_device: None,
                show_notification: true,
            },
            ModeConfig {
                id: "dev".to_string(),
                name: "Dev / Focus Mode".to_string(),
                subtitle: dev_sub,
                accent: "cyan".to_string(),
                power_plan: "balanced".to_string(),
                kill_processes: dev_kill,
                launch_apps: dev_launch,
                audio_device: None,
                show_notification: true,
            },
            ModeConfig {
                id: "chill".to_string(),
                name: "Chill / Media Mode".to_string(),
                subtitle: chill_sub,
                accent: "amber".to_string(),
                power_plan: "balanced".to_string(),
                kill_processes: chill_kill,
                launch_apps: chill_launch,
                audio_device: None,
                show_notification: true,
            },
        ],
    }
}

pub fn config_path() -> Result<PathBuf, ConfigError> {
    let base = dirs::config_dir().ok_or(ConfigError::AppDataNotFound)?;
    Ok(base.join("ModeDeck").join("config.json"))
}

pub fn load_or_create_config() -> Result<AppConfig, ConfigError> {
    let path = config_path()?;
    if !path.exists() {
        let installed = list_installed_apps();
        let default_cfg = build_smart_default_config(&installed, None);
        save_config(&default_cfg)?;
        return Ok(default_cfg);
    }

    let raw = fs::read_to_string(&path)?;
    let cfg: AppConfig = serde_json::from_str(&raw)?;
    Ok(cfg)
}

pub fn save_config(cfg: &AppConfig) -> Result<(), ConfigError> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let pretty = serde_json::to_string_pretty(cfg)?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, pretty)?;
    fs::rename(&tmp_path, &path)?;
    Ok(())
}
