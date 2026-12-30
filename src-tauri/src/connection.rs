use std::error::Error as StdError;
use std::sync::RwLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use reqwest::redirect::Policy;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{Mutex, Notify};
use url::Url;

use crate::config::{AppConfig, ConnectionProfile, MIN_TIMEOUT_MS};
use crate::diagnostics::{self, LogBuffer};
use crate::{tray, windows, wol};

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
    pub error_code: Option<String>,
    pub suggested_url: Option<String>,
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
    pub logs: LogBuffer,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config: RwLock::new(config),
            status: RwLock::new(ConnectionStatus::default()),
            local_url: RwLock::new(None),
            connecting_lock: Mutex::new(()),
            monitor_notify: Notify::new(),
            logs: LogBuffer::new(),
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

fn full_error_chain(err: &reqwest::Error) -> String {
    let mut parts = vec![err.to_string()];
    let mut source = err.source();
    while let Some(s) = source {
        parts.push(s.to_string());
        source = s.source();
    }
    parts.join(" | ")
}

fn classify_error_text(is_timeout: bool, chain: &str) -> &'static str {
    let lower = chain.to_ascii_lowercase();
    if is_timeout || lower.contains("timed out") || lower.contains("timeout") {
        return "timeout";
    }
    if lower.contains("certificate")
        || lower.contains("cert")
        || lower.contains("tls")
        || lower.contains("ssl")
        || lower.contains("handshake")
        || lower.contains("unknownissuer")
        || lower.contains("notvalidforname")
    {
        return "tls_error";
    }
    if lower.contains("dns")
        || lower.contains("failed to lookup")
        || lower.contains("no such host")
        || lower.contains("name or service not known")
        || lower.contains("getaddrinfo")
    {
        return "dns_error";
    }
    if lower.contains("connection refused")
        || lower.contains("actively refused")
        || lower.contains("os error 10061")
    {
        return "connection_refused";
    }
    if lower.contains("invalid http")
        || lower.contains("unexpected eof")
        || lower.contains("corruptmessage")
        || lower.contains("record overflow")
        || lower.contains("wrong version")
    {
        return "protocol_error";
    }
    "unknown"
}

pub fn build_alternative_urls(original: &Url) -> Vec<String> {
    let mut candidates = Vec::new();
    let scheme = original.scheme();
    let port = original.port();

    let mut push_unique = |candidate: Url| {
        let s = candidate.as_str().trim_end_matches('/').to_string();
        let orig = original.as_str().trim_end_matches('/');
        if s != orig && !candidates.contains(&s) {
            candidates.push(s);
        }
    };

    // 1. Toggle HA OS 2026.8+ default port (80/443) <-> classic port 8123.
    if port == Some(8123) {
        let mut alt = original.clone();
        if alt.set_port(None).is_ok() {
            push_unique(alt);
        }
    } else if port.is_none() || port == Some(80) || port == Some(443) {
        let mut alt = original.clone();
        if alt.set_port(Some(8123)).is_ok() {
            push_unique(alt);
        }
    }

    // 2. Toggle http <-> https (same port, and default port).
    let other_scheme = if scheme == "http" { "https" } else { "http" };
    let mut alt_scheme = original.clone();
    if alt_scheme.set_scheme(other_scheme).is_ok() {
        push_unique(alt_scheme.clone());
        if alt_scheme.port().is_some() && alt_scheme.set_port(None).is_ok() {
            push_unique(alt_scheme);
        }
    }

    candidates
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
                error_code: Some("invalid_url".to_string()),
                suggested_url: None,
            };
        }
        Err(err) => {
            return ProbeResult {
                reachable: false,
                status_code: None,
                latency_ms: None,
                error: Some(format!("Invalid URL: {err}")),
                error_code: Some("invalid_url".to_string()),
                suggested_url: None,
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
                error_code: Some("unknown".to_string()),
                suggested_url: None,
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
            error_code: None,
            suggested_url: None,
        },
        Err(err) => {
            let chain = full_error_chain(&err);
            let code = classify_error_text(err.is_timeout(), &chain);
            ProbeResult {
                reachable: false,
                status_code: None,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: Some(chain),
                error_code: Some(code.to_string()),
                suggested_url: None,
            }
        }
    }
}

pub async fn probe_url_with_suggestions(
    url: &str,
    timeout_ms: u64,
    allow_invalid_certs: bool,
) -> ProbeResult {
    let mut primary = probe_url(url, timeout_ms, allow_invalid_certs).await;
    if primary.reachable {
        return primary;
    }

    if let Ok(parsed) = Url::parse(url.trim()) {
        if parsed.scheme() == "http" || parsed.scheme() == "https" {
            let quick_timeout = timeout_ms.clamp(MIN_TIMEOUT_MS, 2500);
            for candidate in build_alternative_urls(&parsed).into_iter().take(3) {
                let alt_res = probe_url(&candidate, quick_timeout, allow_invalid_certs).await;
                if alt_res.reachable {
                    primary.suggested_url = Some(candidate);
                    break;
                }
            }
        }
    }

    primary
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

pub fn resolve_profile_target_url(profile: &ConnectionProfile) -> String {
    let base = profile.url.trim().trim_end_matches('/');
    match profile.start_path.as_deref().map(str::trim) {
        Some(path) if !path.is_empty() => {
            if path.starts_with('/') {
                format!("{base}{path}")
            } else {
                format!("{base}/{path}")
            }
        }
        _ => profile.url.trim().to_string(),
    }
}

async fn probe_profile_with_wol(
    app: &AppHandle,
    profile: &ConnectionProfile,
    timeout_ms: u64,
    allow_invalid_certs: bool,
) -> ProbeResult {
    let first = probe_url(&profile.url, timeout_ms, allow_invalid_certs).await;
    if first.reachable {
        return first;
    }

    if profile.wol_auto_wake {
        if let Some(mac) = profile.wol_mac.as_deref() {
            match wol::send_magic_packet(mac, profile.wol_broadcast.as_deref()) {
                Ok(()) => {
                    diagnostics::log_info(
                        app,
                        "wol",
                        format!("Sent Wake-on-LAN packet to {mac} for '{}'", profile.name),
                    );
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    return probe_url(&profile.url, timeout_ms, allow_invalid_certs).await;
                }
                Err(err) => {
                    diagnostics::log_warn(
                        app,
                        "wol",
                        format!("Wake-on-LAN failed for '{}': {err}", profile.name),
                    );
                }
            }
        }
    }

    first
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

        let effective_timeout = profile.effective_timeout_ms(config.timeout_ms);
        let result = probe_profile_with_wol(
            app,
            &profile,
            effective_timeout,
            config.allow_invalid_certs,
        )
        .await;

        if result.reachable {
            diagnostics::log_info(
                app,
                "connection",
                format!(
                    "Connected to '{}' ({}) in {} ms",
                    profile.name,
                    profile.url,
                    result.latency_ms.unwrap_or(0)
                ),
            );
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

            let target_url = resolve_profile_target_url(&profile);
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
                windows::navigate_main_to_url(app, &target_url)?;
            }

            return Ok(connected);
        }

        diagnostics::log_warn(
            app,
            "connection",
            format!(
                "Profile '{}' ({}) unreachable: {}",
                profile.name,
                profile.url,
                result.error.as_deref().unwrap_or("unknown error")
            ),
        );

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

    let effective_timeout = profile.effective_timeout_ms(config.timeout_ms);
    let result = probe_profile_with_wol(
        app,
        &profile,
        effective_timeout,
        config.allow_invalid_certs,
    )
    .await;
    if result.reachable {
        diagnostics::log_info(
            app,
            "connection",
            format!("Switched to '{}' ({})", profile.name, profile.url),
        );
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

        let target_url = resolve_profile_target_url(&profile);
        let connected = ConnectionStatus {
            state: "connected".to_string(),
            active_profile_id: Some(profile.id.clone()),
            active_profile_name: Some(profile.name.clone()),
            active_url: Some(profile.url.clone()),
            last_checked_at: Some(now_epoch_ms()),
            last_error: None,
        };
        set_status_and_emit(app, connected.clone());
        windows::navigate_main_to_url(app, &target_url)?;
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

    let target_url = resolve_profile_target_url(profile);
    let connected = ConnectionStatus {
        state: "connected".to_string(),
        active_profile_id: Some(profile.id.clone()),
        active_profile_name: Some(profile.name.clone()),
        active_url: Some(profile.url.clone()),
        last_checked_at: Some(now_epoch_ms()),
        last_error: None,
    };
    set_status_and_emit(app, connected);
    let _ = windows::navigate_main_to_url(app, &target_url);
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

    #[test]
    fn classifies_common_network_and_tls_errors() {
        assert_eq!(classify_error_text(true, "request timed out"), "timeout");
        assert_eq!(
            classify_error_text(false, "invalid peer certificate: UnknownIssuer"),
            "tls_error"
        );
        assert_eq!(
            classify_error_text(false, "dns error: failed to lookup address information"),
            "dns_error"
        );
        assert_eq!(
            classify_error_text(false, "tcp connect error: connection refused"),
            "connection_refused"
        );
    }

    #[test]
    fn builds_port_80_and_8123_and_https_alternatives() {
        let port_80 = Url::parse("http://homeassistant.local").unwrap();
        let alts_80 = build_alternative_urls(&port_80);
        assert!(alts_80.contains(&"http://homeassistant.local:8123".to_string()));
        assert!(alts_80.contains(&"https://homeassistant.local".to_string()));

        let port_8123 = Url::parse("http://192.168.1.50:8123").unwrap();
        let alts_8123 = build_alternative_urls(&port_8123);
        assert!(alts_8123.contains(&"http://192.168.1.50".to_string()));
        assert!(alts_8123.contains(&"https://192.168.1.50:8123".to_string()));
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
