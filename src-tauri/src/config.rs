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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionProfile {
    pub id: String,
    pub name: String,
    pub url: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct AppConfig {
    pub language: String,
    pub connections: Vec<ConnectionProfile>,
    pub timeout_ms: u64,
    pub auto_reconnect: bool,
    pub reconnect_interval_sec: u64,
    pub prefer_higher_priority: bool,
    pub minimize_to_tray: bool,
    pub show_tray_close_notice: bool,
    pub auto_check_updates: bool,
    pub auto_install_updates: bool,
    pub allow_invalid_certs: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            connections: Vec::new(),
            timeout_ms: DEFAULT_TIMEOUT_MS,
            auto_reconnect: true,
            reconnect_interval_sec: DEFAULT_RECONNECT_INTERVAL_SEC,
            prefer_higher_priority: true,
            minimize_to_tray: true,
            show_tray_close_notice: true,
            auto_check_updates: true,
            auto_install_updates: false,
            allow_invalid_certs: false,
        }
    }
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

        for profile in &mut self.connections {
            if profile.id.trim().is_empty() {
                profile.id = Uuid::new_v4().to_string();
            } else {
                profile.id = profile.id.trim().to_string();
            }
            profile.name = profile.name.trim().to_string();
            profile.url = profile.url.trim().to_string();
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
        assert_eq!(value["reconnectIntervalSec"], 60);
        assert_eq!(value["preferHigherPriority"], true);
        assert_eq!(value["minimizeToTray"], true);
        assert_eq!(value["showTrayCloseNotice"], true);
        assert_eq!(value["autoCheckUpdates"], true);
        assert_eq!(value["autoInstallUpdates"], false);
        assert_eq!(value["allowInvalidCerts"], false);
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
            }],
            timeout_ms: 10,
            auto_reconnect: true,
            reconnect_interval_sec: 1,
            prefer_higher_priority: false,
            minimize_to_tray: true,
            show_tray_close_notice: true,
            auto_check_updates: true,
            auto_install_updates: false,
            allow_invalid_certs: false,
        };

        cfg.sanitize();
        assert_eq!(cfg.language, "en");
        assert_eq!(cfg.timeout_ms, MIN_TIMEOUT_MS);
        assert_eq!(cfg.reconnect_interval_sec, MIN_RECONNECT_INTERVAL_SEC);
        assert!(!cfg.connections[0].id.is_empty());
        assert_eq!(cfg.connections[0].name, "Local HA");
        assert_eq!(cfg.connections[0].url, "http://192.168.1.50:8123");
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
                },
                ConnectionProfile {
                    id: "prof-2".to_string(),
                    name: "Cloudflare".to_string(),
                    url: "https://ha.example.com".to_string(),
                    enabled: true,
                },
            ],
            timeout_ms: 2500,
            auto_reconnect: true,
            reconnect_interval_sec: 45,
            prefer_higher_priority: true,
            minimize_to_tray: false,
            show_tray_close_notice: false,
            auto_check_updates: false,
            auto_install_updates: true,
            allow_invalid_certs: true,
        };

        save_config_to_path(&config_path, &original).expect("save config");
        let loaded = load_config_from_path(&config_path);
        assert_eq!(loaded, original);

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
