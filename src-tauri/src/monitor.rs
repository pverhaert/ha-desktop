use std::net::{IpAddr, UdpSocket};
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::connection::{self, AppState};
use crate::diagnostics;

fn detect_outbound_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    if socket.connect("1.1.1.1:80").is_ok() {
        return socket.local_addr().ok().map(|addr| addr.ip());
    }
    None
}

pub fn spawn_monitor(app: AppHandle) {
    // Periodic auto-reconnect & higher-priority monitor.
    let poll_app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let state = poll_app.state::<AppState>();
            let config = state.config_snapshot();
            let interval_secs = config.reconnect_interval_sec.max(10);

            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(interval_secs)) => {}
                _ = state.monitor_notify.notified() => {
                    continue;
                }
            }

            let config = poll_app.state::<AppState>().config_snapshot();
            if !config.auto_reconnect {
                continue;
            }

            let enabled_profiles: Vec<_> = config
                .connections
                .iter()
                .filter(|profile| profile.enabled)
                .cloned()
                .collect();

            if enabled_profiles.is_empty() {
                continue;
            }

            let status = poll_app.state::<AppState>().status_snapshot();
            if status.state == "connecting" {
                continue;
            }

            if status.state != "connected" {
                let _ = connection::connect_auto_impl(&poll_app, false).await;
                continue;
            }

            let Some(active_url) = status.active_url.clone() else {
                let _ = connection::connect_auto_impl(&poll_app, false).await;
                continue;
            };

            let active_probe =
                connection::probe_url(&active_url, config.timeout_ms, config.allow_invalid_certs)
                    .await;
            connection::update_last_checked(&poll_app);

            if !active_probe.reachable {
                diagnostics::log_warn(
                    &poll_app,
                    "monitor",
                    format!("Active connection ({active_url}) became unreachable; running failover"),
                );
                let _ = connection::connect_auto_impl(&poll_app, true).await;
                continue;
            }

            if config.prefer_higher_priority {
                if let Some(active_id) = status.active_profile_id.as_deref() {
                    if let Some(active_index) =
                        enabled_profiles.iter().position(|p| p.id == active_id)
                    {
                        for higher in enabled_profiles.iter().take(active_index) {
                            let higher_timeout = higher.effective_timeout_ms(config.timeout_ms);
                            if connection::switch_to_profile_if_reachable(
                                &poll_app,
                                higher,
                                higher_timeout,
                                config.allow_invalid_certs,
                            )
                            .await
                            {
                                diagnostics::log_info(
                                    &poll_app,
                                    "monitor",
                                    format!("Switched back to higher-priority profile '{}'", higher.name),
                                );
                                break;
                            }
                        }
                    }
                }
            }
        }
    });

    // Fast network-change detector (Wi-Fi / Ethernet / VPN / hotspot changes).
    tauri::async_runtime::spawn(async move {
        let mut last_ip = detect_outbound_ip();
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let config = app.state::<AppState>().config_snapshot();
            if !config.network_aware_switching {
                last_ip = detect_outbound_ip();
                continue;
            }

            let current_ip = detect_outbound_ip();
            if current_ip != last_ip {
                diagnostics::log_info(
                    &app,
                    "network",
                    format!(
                        "Network interface changed ({:?} -> {:?}); re-evaluating connections",
                        last_ip, current_ip
                    ),
                );
                last_ip = current_ip;

                // Small settle delay so DHCP/DNS finishes before probing.
                tokio::time::sleep(Duration::from_millis(800)).await;
                let has_enabled = app
                    .state::<AppState>()
                    .config_snapshot()
                    .connections
                    .iter()
                    .any(|p| p.enabled);
                if has_enabled {
                    let _ = connection::connect_auto_impl(&app, false).await;
                }
            }
        }
    });
}
