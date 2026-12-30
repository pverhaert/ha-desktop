use std::collections::VecDeque;
use std::sync::RwLock;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::config;
use crate::connection::{now_epoch_ms, AppState, ConnectionStatus};

const MAX_LOG_ENTRIES: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp_ms: u64,
    pub level: String,
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsInfo {
    pub app_version: String,
    pub os: String,
    pub arch: String,
    pub config_path: String,
    pub connection_status: ConnectionStatus,
    pub logs: Vec<LogEntry>,
}

pub struct LogBuffer {
    entries: RwLock<VecDeque<LogEntry>>,
}

impl Default for LogBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl LogBuffer {
    pub fn new() -> Self {
        Self {
            entries: RwLock::new(VecDeque::with_capacity(MAX_LOG_ENTRIES)),
        }
    }

    pub fn push(&self, level: &str, category: &str, message: impl Into<String>) {
        if let Ok(mut guard) = self.entries.write() {
            if guard.len() >= MAX_LOG_ENTRIES {
                guard.pop_front();
            }
            guard.push_back(LogEntry {
                timestamp_ms: now_epoch_ms(),
                level: level.to_string(),
                category: category.to_string(),
                message: message.into(),
            });
        }
    }

    pub fn snapshot(&self) -> Vec<LogEntry> {
        self.entries
            .read()
            .map(|guard| guard.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut guard) = self.entries.write() {
            guard.clear();
        }
    }
}

pub fn log_info(app: &AppHandle, category: &str, message: impl Into<String>) {
    app.state::<AppState>().logs.push("info", category, message);
}

pub fn log_warn(app: &AppHandle, category: &str, message: impl Into<String>) {
    app.state::<AppState>().logs.push("warn", category, message);
}

pub fn log_error(app: &AppHandle, category: &str, message: impl Into<String>) {
    app.state::<AppState>()
        .logs
        .push("error", category, message);
}

pub fn collect_diagnostics(app: &AppHandle) -> DiagnosticsInfo {
    let state = app.state::<AppState>();
    let config_path = config::config_file_path(app)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    DiagnosticsInfo {
        app_version: app.package_info().version.to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        config_path,
        connection_status: state.status_snapshot(),
        logs: state.logs.snapshot(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_buffer_caps_at_max_entries_and_clears() {
        let buf = LogBuffer::new();
        for i in 0..(MAX_LOG_ENTRIES + 25) {
            buf.push("info", "test", format!("msg {i}"));
        }
        let snap = buf.snapshot();
        assert_eq!(snap.len(), MAX_LOG_ENTRIES);
        assert_eq!(snap.first().unwrap().message, "msg 25");

        buf.clear();
        assert!(buf.snapshot().is_empty());
    }
}
