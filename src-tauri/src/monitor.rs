use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::config::MIN_RECONNECT_INTERVAL_SEC;
use crate::connection::{self, AppState};

pub fn spawn_monitor(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let config = {
                let state = app.state::<AppState>();
                state.config_snapshot()
            };

            let interval_secs = config.reconnect_interval_sec.max(MIN_RECONNECT_INTERVAL_SEC);
            let sleep = tokio::time::sleep(Duration::from_secs(interval_secs));
            let state = app.state::<AppState>();

            tokio::select! {
                _ = sleep => {}
                _ = state.monitor_notify.notified() => {
                    // Configuration changed; re-evaluate interval before next check.
                    continue;
                }
            }

            let config = state.config_snapshot();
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

            let status = state.status_snapshot();
            if status.state == "connecting" {
                continue;
            }

            if status.state == "connected" {
                if config.prefer_higher_priority {
                    if let Some(active_id) = status.active_profile_id.as_deref() {
                        let mut switched = false;
                        for candidate in &enabled_profiles {
                            if candidate.id == active_id {
                                break;
                            }
                            if connection::switch_to_profile_if_reachable(
                                &app,
                                candidate,
                                config.timeout_ms,
                                config.allow_invalid_certs,
                            )
                            .await
                            {
                                switched = true;
                                break;
                            }
                        }
                        if switched {
                            continue;
                        }
                    }
                }

                if let Some(active_url) = status.active_url.as_deref() {
                    let probe = connection::probe_url(
                        active_url,
                        config.timeout_ms,
                        config.allow_invalid_certs,
                    )
                    .await;
                    if probe.reachable {
                        connection::update_last_checked(&app);
                        continue;
                    }
                }

                let _ = connection::connect_auto_impl(&app, false).await;
            } else {
                let _ = connection::connect_auto_impl(&app, false).await;
            }
        }
    });
}
