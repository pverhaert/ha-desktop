use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::connection::AppState;
use crate::windows;

pub const EVENT_UPDATE_PROGRESS: &str = "update-download-progress";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub status: String,
    pub current_version: String,
    pub version: Option<String>,
    pub body: Option<String>,
    pub date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDownloadProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
}

pub fn is_updater_configured(app: &AppHandle) -> bool {
    let Some(updater_cfg) = app.config().plugins.0.get("updater") else {
        return false;
    };
    let pubkey = updater_cfg
        .get("pubkey")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    !pubkey.is_empty()
}

pub async fn check_for_updates(app: &AppHandle) -> Result<UpdateCheckResult, String> {
    let current_version = app.package_info().version.to_string();

    if !is_updater_configured(app) {
        return Ok(UpdateCheckResult {
            status: "not_configured".to_string(),
            current_version,
            version: None,
            body: None,
            date: None,
        });
    }

    let updater = app
        .updater()
        .map_err(|e| format!("Failed to initialize updater: {e}"))?;

    match updater.check().await {
        Ok(Some(update)) => Ok(UpdateCheckResult {
            status: "available".to_string(),
            current_version,
            version: Some(update.version.clone()),
            body: update.body.clone(),
            date: update.date.map(|d| d.to_string()),
        }),
        Ok(None) => Ok(UpdateCheckResult {
            status: "up_to_date".to_string(),
            current_version,
            version: None,
            body: None,
            date: None,
        }),
        Err(e) => Err(format!("Update check failed: {e}")),
    }
}

pub async fn install_update(app: &AppHandle) -> Result<(), String> {
    if !is_updater_configured(app) {
        return Err("Auto-updater signing key is not configured yet.".to_string());
    }

    let updater = app
        .updater()
        .map_err(|e| format!("Failed to initialize updater: {e}"))?;

    let Some(update) = updater
        .check()
        .await
        .map_err(|e| format!("Update check failed: {e}"))?
    else {
        return Err("No update is currently available.".to_string());
    };

    let downloaded = AtomicU64::new(0);
    let progress_app = app.clone();

    update
        .download_and_install(
            move |chunk_length, content_length| {
                let total_downloaded =
                    downloaded.fetch_add(chunk_length as u64, Ordering::Relaxed) + chunk_length as u64;
                let _ = progress_app.emit(
                    EVENT_UPDATE_PROGRESS,
                    UpdateDownloadProgress {
                        downloaded_bytes: total_downloaded,
                        total_bytes: content_length,
                    },
                );
            },
            || {},
        )
        .await
        .map_err(|e| format!("Failed to download or install update: {e}"))?;

    app.restart();
}

pub fn spawn_startup_update_check(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(6)).await;

        let cfg = app.state::<AppState>().config_snapshot();
        if !cfg.auto_check_updates || !is_updater_configured(&app) {
            return;
        }

        if let Ok(result) = check_for_updates(&app).await {
            if result.status == "available" {
                if cfg.auto_install_updates {
                    let _ = install_update(&app).await;
                    return;
                }
                let handle = app.clone();
                let _ = tauri::async_runtime::spawn_blocking(move || {
                    let _ = windows::open_settings_window_query(
                        &handle,
                        Some("view=settings&tab=about&checkUpdate=1"),
                    );
                })
                .await;
            }
        }
    });
}
