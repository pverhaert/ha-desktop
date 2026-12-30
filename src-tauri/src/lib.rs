pub mod config;
pub mod connection;
pub mod diagnostics;
pub mod i18n;
pub mod monitor;
pub mod tray;
pub mod updater;
pub mod windows;
pub mod wol;

use std::time::Duration;

use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_window_state::StateFlags;

use crate::config::AppConfig;
use crate::connection::{AppState, ConnectionStatus, ProbeResult, EVENT_CONFIG_UPDATED};

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config_snapshot()
}

#[tauri::command]
fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    mut config: AppConfig,
) -> Result<(), String> {
    config.sanitize();
    config::save_config(&app, &config)?;

    if let Ok(mut guard) = state.config.write() {
        *guard = config.clone();
    }

    let _ = app.emit(EVENT_CONFIG_UPDATED, &config);
    windows::apply_always_on_top(&app);
    windows::apply_saved_zoom(&app);
    windows::apply_shortcuts_to_webview(&app);
    windows::apply_custom_css(&app);
    windows::apply_global_shortcut(&app);
    windows::update_app_menu(&app);
    tray::update_tray(&app);
    state.monitor_notify.notify_one();

    Ok(())
}

#[tauri::command]
fn get_connection_status(state: State<'_, AppState>) -> ConnectionStatus {
    state.status_snapshot()
}

#[tauri::command]
async fn probe_single_connection(
    url: String,
    timeout_ms: u64,
    allow_invalid_certs: bool,
) -> ProbeResult {
    connection::probe_url_with_suggestions(&url, timeout_ms, allow_invalid_certs).await
}

#[tauri::command]
async fn connect_auto(app: AppHandle) -> Result<ConnectionStatus, String> {
    connection::connect_auto_impl(&app, true).await
}

#[tauri::command]
async fn connect_to_profile(
    app: AppHandle,
    profile_id: String,
) -> Result<ConnectionStatus, String> {
    connection::connect_to_profile_impl(&app, &profile_id).await
}

#[tauri::command]
async fn open_settings_window(app: AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || windows::open_settings_window(&app))
        .await
        .map_err(|e| format!("Failed to join settings window task: {e}"))?
}

#[tauri::command]
fn logout_session(app: AppHandle) -> Result<(), String> {
    windows::logout_session(&app)
}

#[tauri::command]
fn dismiss_tray_notice(
    app: AppHandle,
    state: State<'_, AppState>,
    dont_show_again: bool,
) -> Result<(), String> {
    if dont_show_again {
        let mut updated = state.config_snapshot();
        updated.show_tray_close_notice = false;
        config::save_config(&app, &updated)?;
        if let Ok(mut guard) = state.config.write() {
            *guard = updated.clone();
        }
        let _ = app.emit(EVENT_CONFIG_UPDATED, &updated);
    }
    windows::close_tray_notice_window(&app);
    Ok(())
}

#[tauri::command]
fn get_autostart_enabled(app: AppHandle) -> Result<bool, String> {
    app.autolaunch()
        .is_enabled()
        .map_err(|e| format!("Failed to query autostart state: {e}"))
}

#[tauri::command]
fn set_autostart_enabled(app: AppHandle, enabled: bool) -> Result<(), String> {
    let autostart = app.autolaunch();
    if enabled {
        autostart
            .enable()
            .map_err(|e| format!("Failed to enable autostart: {e}"))
    } else {
        autostart
            .disable()
            .map_err(|e| format!("Failed to disable autostart: {e}"))
    }
}

#[tauri::command]
fn get_app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
async fn check_for_updates(app: AppHandle) -> Result<updater::UpdateCheckResult, String> {
    updater::check_for_updates(&app).await
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    updater::install_update(&app).await
}

#[tauri::command]
fn send_wol(
    app: AppHandle,
    mac_address: String,
    broadcast_addr: Option<String>,
) -> Result<(), String> {
    let result = wol::send_magic_packet(&mac_address, broadcast_addr.as_deref());
    match &result {
        Ok(()) => diagnostics::log_info(
            &app,
            "wol",
            format!("Sent manual Wake-on-LAN packet to {mac_address}"),
        ),
        Err(err) => diagnostics::log_error(&app, "wol", err.clone()),
    }
    result
}

#[tauri::command]
fn get_diagnostics(app: AppHandle) -> diagnostics::DiagnosticsInfo {
    diagnostics::collect_diagnostics(&app)
}

#[tauri::command]
fn clear_diagnostics_logs(app: AppHandle) {
    app.state::<AppState>().logs.clear();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::show_main_window(app);
            tray::update_tray(app);
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::all() - StateFlags::FULLSCREEN)
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_window_event(|window, event| {
            if window.label() == windows::MAIN_WINDOW_LABEL {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let app = window.app_handle();
                    let cfg = app.state::<AppState>().config_snapshot();
                    if cfg.minimize_to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                        tray::update_tray(app);
                        if cfg.show_tray_close_notice {
                            let handle = app.clone();
                            tauri::async_runtime::spawn_blocking(move || {
                                let _ = windows::open_tray_notice_window(&handle);
                            });
                        }
                    }
                }
            }
        })
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if id == windows::MENU_ID_SETTINGS {
                let handle = app.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let _ = windows::open_settings_window(&handle);
                });
            } else if id == windows::MENU_ID_ABOUT {
                let handle = app.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let _ = windows::open_settings_window_tab(&handle, Some("about"));
                });
            } else if id == windows::MENU_ID_CHECK_UPDATES {
                let handle = app.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let _ = windows::open_settings_window_query(
                        &handle,
                        Some("view=settings&tab=about&checkUpdate=1"),
                    );
                });
            } else if id == windows::MENU_ID_LOGOUT {
                let _ = windows::logout_session(app);
            } else if id == windows::MENU_ID_MINIMIZE_TRAY {
                windows::hide_main_window(app);
                tray::update_tray(app);
            } else if id == windows::MENU_ID_AUTO_FAILOVER || id == windows::MENU_ID_RECHECK {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = connection::connect_auto_impl(&handle, true).await;
                });
            } else if let Some(profile_id) = id.strip_prefix(windows::MENU_ID_SWITCH_PREFIX) {
                let handle = app.clone();
                let target_id = profile_id.to_string();
                tauri::async_runtime::spawn(async move {
                    let _ = connection::connect_to_profile_impl(&handle, &target_id).await;
                });
            } else if id == windows::MENU_ID_RELOAD {
                windows::reload_main_window(app);
            } else if id == windows::MENU_ID_ZOOM_IN {
                windows::adjust_zoom(app, 10);
            } else if id == windows::MENU_ID_ZOOM_OUT {
                windows::adjust_zoom(app, -10);
            } else if id == windows::MENU_ID_ZOOM_RESET {
                windows::reset_zoom(app);
            } else if id == windows::MENU_ID_ALWAYS_ON_TOP {
                windows::toggle_always_on_top(app);
            } else if id == windows::MENU_ID_MINI_MODE {
                windows::toggle_mini_mode(app);
            } else if id == windows::MENU_ID_FULLSCREEN {
                windows::toggle_fullscreen(app);
            } else if id == windows::MENU_ID_GITHUB {
                let _ = app.opener().open_url(windows::GITHUB_REPO_URL, None::<&str>);
            } else if id == windows::MENU_ID_QUIT {
                app.exit(0);
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let loaded_config = config::load_config(&handle);
            let allow_invalid_certs = loaded_config.allow_invalid_certs;
            windows::set_webview2_ignore_certs(allow_invalid_certs);
            app.manage(AppState::new(loaded_config));

            if let Some(window_cfg) = app.config().app.windows.first() {
                let new_win_opener = handle.clone();
                let nav_opener = handle.clone();
                let mut builder = WebviewWindowBuilder::from_config(app, window_cfg)?;
                if windows::webview2_ignore_certs() {
                    builder = builder.additional_browser_args("--ignore-certificate-errors");
                }
                let _main_window = builder
                    .initialization_script(windows::MAIN_WEBVIEW_INIT_SCRIPT)
                    .on_navigation(move |url| {
                        if url.scheme() == windows::EXTERNAL_OPEN_SCHEME {
                            if let Some((_, target)) =
                                url.query_pairs().find(|(k, _)| k == "url")
                            {
                                let target_str = target.into_owned();
                                if target_str.starts_with("http://")
                                    || target_str.starts_with("https://")
                                    || target_str.starts_with("mailto:")
                                {
                                    let _ = nav_opener
                                        .opener()
                                        .open_url(&target_str, None::<&str>);
                                }
                            }
                            return false;
                        }
                        if url.scheme() == windows::ACTION_SCHEME {
                            match url.host_str() {
                                Some("open-settings") => {
                                    let h = nav_opener.clone();
                                    tauri::async_runtime::spawn_blocking(move || {
                                        let _ = windows::open_settings_window(&h);
                                    });
                                }
                                Some("recheck") => {
                                    let h = nav_opener.clone();
                                    tauri::async_runtime::spawn(async move {
                                        let _ = connection::connect_auto_impl(&h, true).await;
                                    });
                                }
                                Some("logout") => {
                                    let _ = windows::logout_session(&nav_opener);
                                }
                                Some("reload") => {
                                    windows::reload_main_window(&nav_opener);
                                }
                                Some("zoom-in") => {
                                    windows::adjust_zoom(&nav_opener, 10);
                                }
                                Some("zoom-out") => {
                                    windows::adjust_zoom(&nav_opener, -10);
                                }
                                Some("zoom-reset") => {
                                    windows::reset_zoom(&nav_opener);
                                }
                                Some("toggle-always-on-top") => {
                                    windows::toggle_always_on_top(&nav_opener);
                                }
                                Some("toggle-mini-mode") => {
                                    windows::toggle_mini_mode(&nav_opener);
                                }
                                Some("toggle-fullscreen") => {
                                    windows::toggle_fullscreen(&nav_opener);
                                }
                                Some("exit-fullscreen") => {
                                    windows::exit_fullscreen(&nav_opener);
                                }
                                Some("quit") => {
                                    nav_opener.exit(0);
                                }
                                _ => {}
                            }
                            return false;
                        }
                        true
                    })
                    .on_new_window(move |url, _features| {
                        let scheme = url.scheme();
                        if scheme == "http" || scheme == "https" || scheme == "mailto" {
                            let _ = new_win_opener
                                .opener()
                                .open_url(url.as_str(), None::<&str>);
                        }
                        NewWindowResponse::Deny
                    })
                    .build()?;
            }

            windows::capture_local_url(&handle);
            windows::apply_always_on_top(&handle);
            windows::apply_saved_zoom(&handle);
            windows::apply_shortcuts_to_webview(&handle);
            windows::apply_global_shortcut(&handle);
            windows::update_app_menu(&handle);
            tray::setup_tray(&handle)?;
            diagnostics::log_info(
                &handle,
                "app",
                format!("HA Desktop v{} started", handle.package_info().version),
            );
            monitor::spawn_monitor(handle.clone());
            updater::spawn_startup_update_check(handle.clone());

            // Fallback auto-connect if the frontend view does not trigger it first.
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(500)).await;
                let state = handle.state::<AppState>();
                let status = state.status_snapshot();
                let has_enabled = state
                    .config_snapshot()
                    .connections
                    .iter()
                    .any(|profile| profile.enabled);
                if status.state == "idle" && has_enabled {
                    let _ = connection::connect_auto_impl(&handle, false).await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            get_connection_status,
            probe_single_connection,
            connect_auto,
            connect_to_profile,
            open_settings_window,
            logout_session,
            dismiss_tray_notice,
            get_autostart_enabled,
            set_autostart_enabled,
            get_app_version,
            check_for_updates,
            install_update,
            send_wol,
            get_diagnostics,
            clear_diagnostics_logs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running HA Desktop");
}
