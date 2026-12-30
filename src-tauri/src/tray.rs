use tauri::menu::{CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::connection::{self, AppState};
use crate::{i18n, windows};

pub const TRAY_ID: &str = "ha-desktop-tray";
pub const TRAY_TOGGLE_WINDOW: &str = "tray-toggle-window";
pub const TRAY_ACTIVE_STATUS: &str = "tray-active-status";
pub const TRAY_SWITCH_AUTO: &str = "tray-switch-auto";
pub const TRAY_SWITCH_PREFIX: &str = "tray-switch-profile:";
pub const TRAY_RECHECK: &str = "tray-recheck";
pub const TRAY_ALWAYS_ON_TOP: &str = "tray-always-on-top";
pub const TRAY_MINI_MODE: &str = "tray-mini-mode";
pub const TRAY_LOGOUT: &str = "tray-logout";
pub const TRAY_SETTINGS: &str = "tray-settings";
pub const TRAY_QUIT: &str = "tray-quit";

fn build_tooltip(app: &AppHandle) -> String {
    let state = app.state::<AppState>();
    let config = state.config_snapshot();
    let status = state.status_snapshot();
    let strings = i18n::get_strings(&config.language);

    match status.state.as_str() {
        "connected" => {
            if let Some(name) = status.active_profile_name {
                format!("HA Desktop - {name}")
            } else {
                "HA Desktop".to_string()
            }
        }
        "connecting" => format!("HA Desktop - {}", strings.connecting),
        _ => format!("HA Desktop - {}", strings.not_connected),
    }
}

pub fn build_tray_menu(app: &AppHandle) -> Result<Menu<Wry>, tauri::Error> {
    let state = app.state::<AppState>();
    let config = state.config_snapshot();
    let status = state.status_snapshot();
    let strings = i18n::get_strings(&config.language);

    let toggle_label = if windows::is_main_window_visible(app) {
        strings.hide_window
    } else {
        strings.show_window
    };
    let toggle_item = MenuItemBuilder::with_id(TRAY_TOGGLE_WINDOW, toggle_label).build(app)?;

    let active_label = match status.state.as_str() {
        "connected" => {
            let name = status
                .active_profile_name
                .as_deref()
                .unwrap_or(strings.not_connected);
            format!("{}: {}", strings.active_prefix, name)
        }
        "connecting" => format!("{}: {}", strings.active_prefix, strings.connecting),
        _ => format!("{}: {}", strings.active_prefix, strings.not_connected),
    };
    let active_item = MenuItemBuilder::with_id(TRAY_ACTIVE_STATUS, active_label)
        .enabled(false)
        .build(app)?;

    let auto_item = MenuItemBuilder::with_id(TRAY_SWITCH_AUTO, strings.auto_failover).build(app)?;
    let mut switch_builder = SubmenuBuilder::new(app, strings.switch_connection).item(&auto_item);

    let enabled_profiles: Vec<_> = config
        .connections
        .iter()
        .filter(|profile| profile.enabled)
        .collect();

    if !enabled_profiles.is_empty() {
        switch_builder = switch_builder.separator();
        for profile in enabled_profiles {
            let is_active = status.state == "connected"
                && status.active_profile_id.as_deref() == Some(profile.id.as_str());
            let item_id = format!("{TRAY_SWITCH_PREFIX}{}", profile.id);
            let item = CheckMenuItemBuilder::with_id(item_id, &profile.name)
                .checked(is_active)
                .build(app)?;
            switch_builder = switch_builder.item(&item);
        }
    }
    let switch_submenu = switch_builder.build()?;

    let recheck_item =
        MenuItemBuilder::with_id(TRAY_RECHECK, strings.recheck_connections).build(app)?;
    let always_on_top_item =
        CheckMenuItemBuilder::with_id(TRAY_ALWAYS_ON_TOP, strings.always_on_top)
            .checked(config.always_on_top)
            .build(app)?;
    let mini_mode_item = CheckMenuItemBuilder::with_id(TRAY_MINI_MODE, strings.mini_mode)
        .checked(windows::is_mini_mode_active())
        .build(app)?;
    let logout_item = MenuItemBuilder::with_id(TRAY_LOGOUT, strings.logout).build(app)?;
    let settings_item = MenuItemBuilder::with_id(TRAY_SETTINGS, strings.settings).build(app)?;
    let quit_item = MenuItemBuilder::with_id(TRAY_QUIT, strings.quit).build(app)?;

    MenuBuilder::new(app)
        .item(&toggle_item)
        .item(&active_item)
        .separator()
        .item(&switch_submenu)
        .item(&recheck_item)
        .separator()
        .item(&always_on_top_item)
        .item(&mini_mode_item)
        .separator()
        .item(&logout_item)
        .item(&settings_item)
        .separator()
        .item(&quit_item)
        .build()
}

pub fn update_tray(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };

    if let Ok(menu) = build_tray_menu(app) {
        let _ = tray.set_menu(Some(menu));
    }
    let tooltip = build_tooltip(app);
    let _ = tray.set_tooltip(Some(tooltip));
}

pub fn setup_tray(app: &AppHandle) -> Result<(), tauri::Error> {
    let menu = build_tray_menu(app)?;
    let tooltip = build_tooltip(app);

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip(tooltip)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app_handle = tray.app_handle();
                windows::show_main_window(app_handle);
                update_tray(app_handle);
            }
        })
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if id == TRAY_TOGGLE_WINDOW {
                windows::toggle_main_window(app);
                update_tray(app);
            } else if id == TRAY_SWITCH_AUTO || id == TRAY_RECHECK {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = connection::connect_auto_impl(&handle, true).await;
                });
            } else if let Some(profile_id) = id.strip_prefix(TRAY_SWITCH_PREFIX) {
                let handle = app.clone();
                let target_id = profile_id.to_string();
                tauri::async_runtime::spawn(async move {
                    let _ = connection::connect_to_profile_impl(&handle, &target_id).await;
                });
            } else if id == TRAY_ALWAYS_ON_TOP {
                windows::toggle_always_on_top(app);
            } else if id == TRAY_MINI_MODE {
                windows::toggle_mini_mode(app);
            } else if id == TRAY_LOGOUT {
                let _ = windows::logout_session(app);
            } else if id == TRAY_SETTINGS {
                let handle = app.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let _ = windows::open_settings_window(&handle);
                });
            } else if id == TRAY_QUIT {
                app.exit(0);
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}
