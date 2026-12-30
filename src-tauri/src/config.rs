use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

pub const DEFAULT_TIMEOUT_MS: u64 = 3000;
pub const MIN_TIMEOUT_MS: u64 = 500;
pub const MAX_TIMEOUT_MS: u64 = 60_000;

pub const DEFAULT_RECONNECT_INTERVAL_SEC: u64 = 60;
pub const MIN_RECONNECT_INTERVAL_SEC: u64 = 10;
pub const MAX_RECONNECT_INTERVAL_SEC: u64 = 3600;

pub const DEFAULT_ZOOM_PERCENT: u32 = 100;
pub const MIN_ZOOM_PERCENT: u32 = 50;
pub const MAX_ZOOM_PERCENT: u32 = 200;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct ConnectionProfile {
    pub id: String,
    pub name: String,
    pub url: String,
    pub enabled: bool,
    pub timeout_ms: Option<u64>,
    pub start_path: Option<String>,
    pub wol_mac: Option<String>,
    pub wol_broadcast: Option<String>,
    pub wol_auto_wake: bool,
}

impl ConnectionProfile {
    pub fn effective_timeout_ms(&self, global_timeout_ms: u64) -> u64 {
        self.timeout_ms
            .unwrap_or(global_timeout_ms)
            .clamp(MIN_TIMEOUT_MS, MAX_TIMEOUT_MS)
    }
}

impl Default for ConnectionProfile {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            url: String::new(),
            enabled: true,
            timeout_ms: None,
            start_path: None,
            wol_mac: None,
            wol_broadcast: None,
            wol_auto_wake: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct ShortcutConfig {
    pub open_settings: String,
    pub recheck_connections: String,
    pub logout: String,
    pub reload: String,
    pub zoom_in: String,
    pub zoom_out: String,
    pub zoom_reset: String,
    pub always_on_top: String,
    pub mini_mode: String,
    pub fullscreen: String,
    pub quit: String,
}

impl Default for ShortcutConfig {
    fn default() -> Self {
        Self {
            open_settings: "Ctrl+,".to_string(),
            recheck_connections: "Ctrl+Shift+R".to_string(),
            logout: "Ctrl+Shift+L".to_string(),
            reload: "F5".to_string(),
            zoom_in: "Ctrl++".to_string(),
            zoom_out: "Ctrl+-".to_string(),
            zoom_reset: "Ctrl+0".to_string(),
            always_on_top: "Ctrl+Shift+T".to_string(),
            mini_mode: "Ctrl+Shift+M".to_string(),
            fullscreen: "F11".to_string(),
            quit: "Ctrl+Q".to_string(),
        }
    }
}

impl ShortcutConfig {
    pub fn sanitize(&mut self) {
        let fields = [
            &mut self.open_settings,
            &mut self.recheck_connections,
            &mut self.logout,
            &mut self.reload,
            &mut self.zoom_in,
            &mut self.zoom_out,
            &mut self.zoom_reset,
            &mut self.always_on_top,
            &mut self.mini_mode,
            &mut self.fullscreen,
            &mut self.quit,
        ];
        for field in fields {
            *field = field.trim().to_string();
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct AppConfig {
    pub language: String,
    pub connections: Vec<ConnectionProfile>,
    pub timeout_ms: u64,
    pub auto_reconnect: bool,
    pub network_aware_switching: bool,
    pub reconnect_interval_sec: u64,
    pub prefer_higher_priority: bool,
    pub minimize_to_tray: bool,
    pub show_tray_close_notice: bool,
    pub auto_check_updates: bool,
    pub auto_install_updates: bool,
    pub allow_invalid_certs: bool,
    pub always_on_top: bool,
    pub zoom_percent: u32,
    pub global_toggle_shortcut: Option<String>,
    pub shortcuts: ShortcutConfig,
    pub custom_css: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            connections: Vec::new(),
            timeout_ms: DEFAULT_TIMEOUT_MS,
            auto_reconnect: true,
            network_aware_switching: true,
            reconnect_interval_sec: DEFAULT_RECONNECT_INTERVAL_SEC,
            prefer_higher_priority: true,
            minimize_to_tray: true,
            show_tray_close_notice: true,
            auto_check_updates: true,
            auto_install_updates: false,
            allow_invalid_certs: false,
            always_on_top: false,
            zoom_percent: DEFAULT_ZOOM_PERCENT,
            global_toggle_shortcut: None,
            shortcuts: ShortcutConfig::default(),
            custom_css: String::new(),
        }
    }
}

fn clean_optional_string(value: Option<String>) -> Option<String> {
    value
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        let lang = self.language.trim().to_ascii_lowercase();
        self.language = if lang.is_empty() {
            "en".to_string()
        } else {
            lang
        };

        self.timeout_ms = self.timeout_ms.clamp(MIN_TIMEOUT_MS, MAX_TIMEOUT_MS);
        self.reconnect_interval_sec = self
            .reconnect_interval_sec
            .clamp(MIN_RECONNECT_INTERVAL_SEC, MAX_RECONNECT_INTERVAL_SEC);
        self.zoom_percent = self
            .zoom_percent
            .clamp(MIN_ZOOM_PERCENT, MAX_ZOOM_PERCENT);
        self.global_toggle_shortcut = clean_optional_string(self.global_toggle_shortcut.take());
        self.shortcuts.sanitize();

        for profile in &mut self.connections {
            if profile.id.trim().is_empty() {
                profile.id = Uuid::new_v4().to_string();
            } else {
                profile.id = profile.id.trim().to_string();
            }
            profile.name = profile.name.trim().to_string();
            profile.url = profile.url.trim().to_string();
            profile.timeout_ms = profile
                .timeout_ms
                .map(|ms| ms.clamp(MIN_TIMEOUT_MS, MAX_TIMEOUT_MS));
            profile.start_path = clean_optional_string(profile.start_path.take());
            profile.wol_mac = clean_optional_string(profile.wol_mac.take());
            profile.wol_broadcast = clean_optional_string(profile.wol_broadcast.take());
        }
    }
}

pub fn config_file_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("Failed to resolve app config directory: {e}"))?;
    Ok(dir.join("config.json"))
}

pub fn load_config_from_path(path: &Path) -> AppConfig {
    let Ok(raw) = fs::read_to_string(path) else {
        return AppConfig::default();
    };

    match serde_json::from_str::<AppConfig>(&raw) {
        Ok(mut config) => {
            config.sanitize();
            config
        }
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config_to_path(path: &Path, config: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {e}"))?;
    }

    let mut sanitized = config.clone();
    sanitized.sanitize();

    let json = serde_json::to_string_pretty(&sanitized)
        .map_err(|e| format!("Failed to serialize configuration: {e}"))?;

    fs::write(path, json).map_err(|e| format!("Failed to write configuration file: {e}"))
}

pub fn load_config(app: &AppHandle) -> AppConfig {
    match config_file_path(app) {
        Ok(path) => load_config_from_path(&path),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_file_path(app)?;
    save_config_to_path(&path, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn default_config_serializes_with_camel_case_keys() {
        let cfg = AppConfig::default();
        let value = serde_json::to_value(&cfg).expect("serialize default config");
        assert_eq!(value["language"], "en");
        assert_eq!(value["timeoutMs"], 3000);
        assert_eq!(value["autoReconnect"], true);
        assert_eq!(value["networkAwareSwitching"], true);
        assert_eq!(value["reconnectIntervalSec"], 60);
        assert_eq!(value["preferHigherPriority"], true);
        assert_eq!(value["minimizeToTray"], true);
        assert_eq!(value["showTrayCloseNotice"], true);
        assert_eq!(value["autoCheckUpdates"], true);
        assert_eq!(value["autoInstallUpdates"], false);
        assert_eq!(value["allowInvalidCerts"], false);
        assert_eq!(value["alwaysOnTop"], false);
        assert_eq!(value["zoomPercent"], 100);
        assert!(value["globalToggleShortcut"].is_null());
        assert_eq!(value["customCss"], "");
        assert!(value["connections"].is_array());
    }

    #[test]
    fn sanitize_clamps_bounds_and_generates_missing_ids() {
        let mut cfg = AppConfig {
            language: "  ".to_string(),
            connections: vec![ConnectionProfile {
                id: " ".to_string(),
                name: "  Local HA  ".to_string(),
                url: "  http://192.168.1.50:8123  ".to_string(),
                enabled: true,
                timeout_ms: Some(100),
                start_path: Some("  /energy  ".to_string()),
                wol_mac: Some("  ".to_string()),
                wol_broadcast: None,
                wol_auto_wake: false,
            }],
            timeout_ms: 10,
            auto_reconnect: true,
            network_aware_switching: true,
            reconnect_interval_sec: 1,
            prefer_higher_priority: false,
            minimize_to_tray: true,
            show_tray_close_notice: true,
            auto_check_updates: true,
            auto_install_updates: false,
            allow_invalid_certs: false,
            always_on_top: false,
            zoom_percent: 500,
            global_toggle_shortcut: Some("  Ctrl+Alt+H  ".to_string()),
            shortcuts: ShortcutConfig::default(),
            custom_css: String::new(),
        };

        cfg.sanitize();
        assert_eq!(cfg.language, "en");
        assert_eq!(cfg.timeout_ms, MIN_TIMEOUT_MS);
        assert_eq!(cfg.reconnect_interval_sec, MIN_RECONNECT_INTERVAL_SEC);
        assert_eq!(cfg.zoom_percent, MAX_ZOOM_PERCENT);
        assert_eq!(cfg.global_toggle_shortcut.as_deref(), Some("Ctrl+Alt+H"));
        assert!(!cfg.connections[0].id.is_empty());
        assert_eq!(cfg.connections[0].name, "Local HA");
        assert_eq!(cfg.connections[0].url, "http://192.168.1.50:8123");
        assert_eq!(cfg.connections[0].timeout_ms, Some(MIN_TIMEOUT_MS));
        assert_eq!(cfg.connections[0].start_path.as_deref(), Some("/energy"));
        assert!(cfg.connections[0].wol_mac.is_none());
    }

    #[test]
    fn save_and_load_round_trip() {
        let temp_dir = env::temp_dir().join(format!("ha-desktop-test-{}", Uuid::new_v4()));
        let config_path = temp_dir.join("config.json");

        let original = AppConfig {
            language: "nl".to_string(),
            connections: vec![
                ConnectionProfile {
                    id: "prof-1".to_string(),
                    name: "Local IP".to_string(),
                    url: "http://192.168.1.50:8123".to_string(),
                    enabled: true,
                    timeout_ms: Some(1500),
                    start_path: Some("/lovelace/desktop".to_string()),
                    wol_mac: Some("AA:BB:CC:DD:EE:FF".to_string()),
                    wol_broadcast: Some("192.168.1.255".to_string()),
                    wol_auto_wake: true,
                },
                ConnectionProfile {
                    id: "prof-2".to_string(),
                    name: "Cloudflare".to_string(),
                    url: "https://ha.example.com".to_string(),
                    enabled: true,
                    timeout_ms: None,
                    start_path: None,
                    wol_mac: None,
                    wol_broadcast: None,
                    wol_auto_wake: false,
                },
            ],
            timeout_ms: 2500,
            auto_reconnect: true,
            network_aware_switching: false,
            reconnect_interval_sec: 45,
            prefer_higher_priority: true,
            minimize_to_tray: false,
            show_tray_close_notice: false,
            auto_check_updates: false,
            auto_install_updates: true,
            allow_invalid_certs: true,
            always_on_top: true,
            zoom_percent: 110,
            global_toggle_shortcut: Some("Ctrl+Alt+H".to_string()),
            shortcuts: ShortcutConfig::default(),
            custom_css: "body { opacity: 0.99; }".to_string(),
        };

        save_config_to_path(&config_path, &original).expect("save config");
        let loaded = load_config_from_path(&config_path);
        assert_eq!(loaded, original);

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
