use std::sync::RwLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use reqwest::redirect::Policy;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{Mutex, Notify};
use url::Url;

use crate::config::{AppConfig, ConnectionProfile, MIN_TIMEOUT_MS};
use crate::{tray, windows};

pub const EVENT_PROBE_PROGRESS: &str = "connection-probe-progress";
pub const EVENT_STATUS_CHANGED: &str = "connection-status-changed";
pub const EVENT_CONFIG_UPDATED: &str = "config-updated";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub reachable: bool,
    pub status_code: Option<u16>,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeProgressEvent {
    pub profile_id: String,
    pub name: String,
    pub url: String,
    pub state: String,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionStatus {
    pub state: String,
    pub active_profile_id: Option<String>,
    pub active_profile_name: Option<String>,
    pub active_url: Option<String>,
    pub last_checked_at: Option<u64>,
    pub last_error: Option<String>,
}

impl Default for ConnectionStatus {
    fn default() -> Self {
        Self {
            state: "idle".to_string(),
            active_profile_id: None,
            active_profile_name: None,
            active_url: None,
            last_checked_at: None,
            last_error: None,
        }
    }
}

pub struct AppState {
    pub config: RwLock<AppConfig>,
    pub status: RwLock<ConnectionStatus>,
    pub local_url: RwLock<Option<String>>,
    pub connecting_lock: Mutex<()>,
    pub monitor_notify: Notify,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config: RwLock::new(config),
            status: RwLock::new(ConnectionStatus::default()),
            local_url: RwLock::new(None),
            connecting_lock: Mutex::new(()),
            monitor_notify: Notify::new(),
        }
    }

    pub fn config_snapshot(&self) -> AppConfig {
        self.config
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn status_snapshot(&self) -> ConnectionStatus {
        self.status
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }
}

pub fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn format_probe_error(err: &reqwest::Error) -> String {
    if err.is_timeout() {
        return "Connection timed out".to_string();
    }
    if err.is_connect() {
        return format!("Connection failed: {err}");
    }
    err.to_string()
}

pub async fn probe_url(url: &str, timeout_ms: u64, allow_invalid_certs: bool) -> ProbeResult {
    let trimmed = url.trim();
    let parsed = match Url::parse(trimmed) {
        Ok(parsed) if parsed.scheme() == "http" || parsed.scheme() == "https" => parsed,
        Ok(_) => {
            return ProbeResult {
                reachable: false,
                status_code: None,
                latency_ms: None,
                error: Some("URL must use http:// or https://".to_string()),
            };
        }
        Err(err) => {
            return ProbeResult {
                reachable: false,
                status_code: None,
                latency_ms: None,
                error: Some(format!("Invalid URL: {err}")),
            };
        }
    };

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_millis(timeout_ms.max(MIN_TIMEOUT_MS)))
        .redirect(Policy::none())
        .danger_accept_invalid_certs(allow_invalid_certs)
        .build()
    {
        Ok(client) => client,
        Err(err) => {
            return ProbeResult {
                reachable: false,
                status_code: None,
                latency_ms: None,
                error: Some(format!("HTTP client error: {err}")),
            };
        }
    };

    let started = Instant::now();
    match client.get(parsed).send().await {
        Ok(response) => ProbeResult {
            reachable: true,
            status_code: Some(response.status().as_u16()),
            latency_ms: Some(started.elapsed().as_millis() as u64),
            error: None,
        },
        Err(err) => ProbeResult {
            reachable: false,
            status_code: None,
            latency_ms: Some(started.elapsed().as_millis() as u64),
            error: Some(format_probe_error(&err)),
        },
    }
}

fn set_status_and_emit(app: &AppHandle, status: ConnectionStatus) {
    let state = app.state::<AppState>();
    if let Ok(mut guard) = state.status.write() {
        *guard = status.clone();
    }
    let _ = app.emit(EVENT_STATUS_CHANGED, &status);
    windows::update_app_menu(app);
    tray::update_tray(app);
}

fn emit_probe_progress(app: &AppHandle, event: ProbeProgressEvent) {
    let _ = app.emit(EVENT_PROBE_PROGRESS, &event);
}

pub async fn connect_auto_impl(
    app: &AppHandle,
    force_navigate: bool,
) -> Result<ConnectionStatus, String> {
    let state = app.state::<AppState>();
    let _guard = state.connecting_lock.lock().await;

    let config = state.config_snapshot();
    let previous_status = state.status_snapshot();
    let enabled_profiles: Vec<ConnectionProfile> = config
        .connections
        .into_iter()
        .filter(|profile| profile.enabled)
        .collect();

    if enabled_profiles.is_empty() {
        let idle = ConnectionStatus {
            state: "idle".to_string(),
            active_profile_id: None,
            active_profile_name: None,
            active_url: None,
            last_checked_at: Some(now_epoch_ms()),
            last_error: None,
        };
        set_status_and_emit(app, idle.clone());
        let _ = windows::navigate_main_to_local(app);
        return Ok(idle);
    }

    let connecting = ConnectionStatus {
        state: "connecting".to_string(),
        active_profile_id: previous_status.active_profile_id.clone(),
        active_profile_name: previous_status.active_profile_name.clone(),
        active_url: previous_status.active_url.clone(),
        last_checked_at: Some(now_epoch_ms()),
        last_error: None,
    };
    set_status_and_emit(app, connecting);

    let mut last_error: Option<String> = None;

    for profile in enabled_profiles {
        emit_probe_progress(
            app,
            ProbeProgressEvent {
                profile_id: profile.id.clone(),
                name: profile.name.clone(),
                url: profile.url.clone(),
                state: "checking".to_string(),
                latency_ms: None,
                error: None,
            },
        );

        let result = probe_url(&profile.url, config.timeout_ms, config.allow_invalid_certs).await;

        if result.reachable {
            emit_probe_progress(
                app,
                ProbeProgressEvent {
                    profile_id: profile.id.clone(),
                    name: profile.name.clone(),
                    url: profile.url.clone(),
                    state: "reachable".to_string(),
                    latency_ms: result.latency_ms,
                    error: None,
                },
            );

            let should_navigate = force_navigate
                || previous_status.state != "connected"
                || previous_status.active_url.as_deref() != Some(profile.url.as_str());

            let connected = ConnectionStatus {
                state: "connected".to_string(),
                active_profile_id: Some(profile.id.clone()),
                active_profile_name: Some(profile.name.clone()),
                active_url: Some(profile.url.clone()),
                last_checked_at: Some(now_epoch_ms()),
                last_error: None,
            };
            set_status_and_emit(app, connected.clone());

            if should_navigate {
                windows::navigate_main_to_url(app, &profile.url)?;
            }

            return Ok(connected);
        }

        last_error = result.error.clone();
        emit_probe_progress(
            app,
            ProbeProgressEvent {
                profile_id: profile.id.clone(),
                name: profile.name.clone(),
                url: profile.url.clone(),
                state: "unreachable".to_string(),
                latency_ms: result.latency_ms,
                error: result.error,
            },
        );
    }

    let failed = ConnectionStatus {
        state: "failed".to_string(),
        active_profile_id: None,
        active_profile_name: None,
        active_url: None,
        last_checked_at: Some(now_epoch_ms()),
        last_error: last_error.or_else(|| Some("All enabled connections failed".to_string())),
    };
    set_status_and_emit(app, failed.clone());
    let _ = windows::navigate_main_to_local(app);
    Ok(failed)
}

pub async fn connect_to_profile_impl(
    app: &AppHandle,
    profile_id: &str,
) -> Result<ConnectionStatus, String> {
    let state = app.state::<AppState>();
    let _guard = state.connecting_lock.lock().await;

    let config = state.config_snapshot();
    let profile = config
        .connections
        .into_iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| format!("Connection profile not found: {profile_id}"))?;

    let connecting = ConnectionStatus {
        state: "connecting".to_string(),
        active_profile_id: Some(profile.id.clone()),
        active_profile_name: Some(profile.name.clone()),
        active_url: Some(profile.url.clone()),
        last_checked_at: Some(now_epoch_ms()),
        last_error: None,
    };
    set_status_and_emit(app, connecting);

    emit_probe_progress(
        app,
        ProbeProgressEvent {
            profile_id: profile.id.clone(),
            name: profile.name.clone(),
            url: profile.url.clone(),
            state: "checking".to_string(),
            latency_ms: None,
            error: None,
        },
    );

    let result = probe_url(&profile.url, config.timeout_ms, config.allow_invalid_certs).await;
    if result.reachable {
        emit_probe_progress(
            app,
            ProbeProgressEvent {
                profile_id: profile.id.clone(),
                name: profile.name.clone(),
                url: profile.url.clone(),
                state: "reachable".to_string(),
                latency_ms: result.latency_ms,
                error: None,
            },
        );

        let connected = ConnectionStatus {
            state: "connected".to_string(),
            active_profile_id: Some(profile.id.clone()),
            active_profile_name: Some(profile.name.clone()),
            active_url: Some(profile.url.clone()),
            last_checked_at: Some(now_epoch_ms()),
            last_error: None,
        };
        set_status_and_emit(app, connected.clone());
        windows::navigate_main_to_url(app, &profile.url)?;
        Ok(connected)
    } else {
        emit_probe_progress(
            app,
            ProbeProgressEvent {
                profile_id: profile.id.clone(),
                name: profile.name.clone(),
                url: profile.url.clone(),
                state: "unreachable".to_string(),
                latency_ms: result.latency_ms,
                error: result.error.clone(),
            },
        );

        let failed = ConnectionStatus {
            state: "failed".to_string(),
            active_profile_id: None,
            active_profile_name: None,
            active_url: None,
            last_checked_at: Some(now_epoch_ms()),
            last_error: result
                .error
                .or_else(|| Some("Selected connection is unreachable".to_string())),
        };
        set_status_and_emit(app, failed.clone());
        let _ = windows::navigate_main_to_local(app);
        Ok(failed)
    }
}

pub async fn switch_to_profile_if_reachable(
    app: &AppHandle,
    profile: &ConnectionProfile,
    timeout_ms: u64,
    allow_invalid_certs: bool,
) -> bool {
    let result = probe_url(&profile.url, timeout_ms, allow_invalid_certs).await;
    if !result.reachable {
        return false;
    }

    let state = app.state::<AppState>();
    let _guard = state.connecting_lock.lock().await;

    let connected = ConnectionStatus {
        state: "connected".to_string(),
        active_profile_id: Some(profile.id.clone()),
        active_profile_name: Some(profile.name.clone()),
        active_url: Some(profile.url.clone()),
        last_checked_at: Some(now_epoch_ms()),
        last_error: None,
    };
    set_status_and_emit(app, connected);
    let _ = windows::navigate_main_to_url(app, &profile.url);
    true
}

pub fn update_last_checked(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Ok(mut guard) = state.status.write() {
        guard.last_checked_at = Some(now_epoch_ms());
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn connection_status_serializes_with_camel_case_keys() {
        let status = ConnectionStatus {
            state: "connected".to_string(),
            active_profile_id: Some("p1".to_string()),
            active_profile_name: Some("Local".to_string()),
            active_url: Some("http://192.168.1.50:8123".to_string()),
            last_checked_at: Some(1700000000000),
            last_error: None,
        };
        let value = serde_json::to_value(&status).expect("serialize status");
        assert_eq!(value["state"], "connected");
        assert_eq!(value["activeProfileId"], "p1");
        assert_eq!(value["activeProfileName"], "Local");
        assert_eq!(value["activeUrl"], "http://192.168.1.50:8123");
        assert_eq!(value["lastCheckedAt"], 1700000000000u64);
        assert!(value["lastError"].is_null());
    }

    #[tokio::test]
    async fn probe_url_rejects_invalid_scheme() {
        let result = probe_url("ftp://example.com", 1000, false).await;
        assert!(!result.reachable);
        assert!(result.error.is_some());
    }

    #[tokio::test]
    async fn probe_url_treats_http_401_and_302_as_reachable() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("local addr");

        let server = tokio::spawn(async move {
            for response in [
                "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n",
                "HTTP/1.1 302 Found\r\nLocation: /auth/authorize\r\nContent-Length: 0\r\n\r\n",
            ] {
                if let Ok((mut socket, _)) = listener.accept().await {
                    let mut buf = [0u8; 512];
                    let _ = socket.read(&mut buf).await;
                    let _ = socket.write_all(response.as_bytes()).await;
                }
            }
        });

        let url = format!("http://{addr}");
        let res_401 = probe_url(&url, 2000, false).await;
        assert!(res_401.reachable);
        assert_eq!(res_401.status_code, Some(401));

        let res_302 = probe_url(&url, 2000, false).await;
        assert!(res_302.reachable);
        assert_eq!(res_302.status_code, Some(302));

        let _ = server.await;
    }

    #[tokio::test]
    async fn probe_url_marks_refused_port_as_unreachable() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("local addr");
        drop(listener);

        let url = format!("http://{addr}");
        let res = probe_url(&url, 1500, false).await;
        assert!(!res.reachable);
        assert!(res.status_code.is_none());
        assert!(res.error.is_some());
    }
}
