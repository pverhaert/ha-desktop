use std::sync::atomic::{AtomicU32, Ordering};

use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use url::Url;

use crate::connection::AppState;
use crate::i18n;

pub const MAIN_WINDOW_LABEL: &str = "main";
pub const SETTINGS_WINDOW_LABEL: &str = "settings";
pub const TRAY_NOTICE_WINDOW_LABEL: &str = "tray-notice";

pub const MENU_ID_SETTINGS: &str = "menu-settings";
pub const MENU_ID_LOGOUT: &str = "menu-logout";
pub const MENU_ID_MINIMIZE_TRAY: &str = "menu-minimize-tray";
pub const MENU_ID_QUIT: &str = "menu-quit";
pub const MENU_ID_ACTIVE_STATUS: &str = "menu-active-status";
pub const MENU_ID_AUTO_FAILOVER: &str = "menu-auto-failover";
pub const MENU_ID_SWITCH_PREFIX: &str = "menu-switch-profile:";
pub const MENU_ID_RECHECK: &str = "menu-recheck";
pub const MENU_ID_RELOAD: &str = "menu-reload";
pub const MENU_ID_ZOOM_IN: &str = "menu-zoom-in";
pub const MENU_ID_ZOOM_OUT: &str = "menu-zoom-out";
pub const MENU_ID_ZOOM_RESET: &str = "menu-zoom-reset";
pub const MENU_ID_FULLSCREEN: &str = "menu-fullscreen";
pub const MENU_ID_CHECK_UPDATES: &str = "menu-check-updates";
pub const MENU_ID_GITHUB: &str = "menu-github";
pub const MENU_ID_ABOUT: &str = "menu-about";

pub const GITHUB_REPO_URL: &str = "https://github.com/pverhaert/ha-desktop";

// Stores zoom percentage (100 = 1.0x).
static ZOOM_PERCENT: AtomicU32 = AtomicU32::new(100);

pub fn capture_local_url(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        if let Ok(url) = window.url() {
            let state = app.state::<AppState>();
            if let Ok(mut guard) = state.local_url.write() {
                *guard = Some(url.to_string());
            };
        }
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.hide();
    }
}

pub fn is_main_window_visible(app: &AppHandle) -> bool {
    app.get_webview_window(MAIN_WINDOW_LABEL)
        .and_then(|window| window.is_visible().ok())
        .unwrap_or(false)
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

pub fn reload_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.reload();
    }
}

pub fn adjust_zoom(app: &AppHandle, delta: i32) {
    let current = ZOOM_PERCENT.load(Ordering::Relaxed) as i32;
    let next = (current + delta).clamp(50, 200) as u32;
    ZOOM_PERCENT.store(next, Ordering::Relaxed);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.set_zoom(f64::from(next) / 100.0);
    }
}

pub fn reset_zoom(app: &AppHandle) {
    ZOOM_PERCENT.store(100, Ordering::Relaxed);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.set_zoom(1.0);
    }
}

pub fn toggle_fullscreen(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let is_full = window.is_fullscreen().unwrap_or(false);
        let _ = window.set_fullscreen(!is_full);
    }
}

pub fn logout_session(app: &AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Main window is not available".to_string())?;

    window
        .clear_all_browsing_data()
        .map_err(|e| format!("Failed to clear session data: {e}"))?;

    let active_url = app.state::<AppState>().status_snapshot().active_url;
    if let Some(url) = active_url {
        navigate_main_to_url(app, &url)?;
    } else {
        let _ = window.reload();
    }

    show_main_window(app);
    Ok(())
}

pub fn navigate_main_to_url(app: &AppHandle, target_url: &str) -> Result<(), String> {
    let window = app
        .get_webview_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Main window is not available".to_string())?;

    let parsed = Url::parse(target_url).map_err(|e| format!("Invalid target URL: {e}"))?;
    window
        .navigate(parsed)
        .map_err(|e| format!("Failed to navigate main window: {e}"))
}

pub fn navigate_main_to_local(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let saved_local = state
        .local_url
        .read()
        .ok()
        .and_then(|guard| guard.clone());

    let Some(local_url) = saved_local else {
        return Ok(());
    };

    let window = app
        .get_webview_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Main window is not available".to_string())?;

    if let Ok(current) = window.url() {
        if current.as_str() == local_url.as_str() {
            return Ok(());
        }
    }

    let parsed = Url::parse(&local_url).map_err(|e| format!("Invalid local app URL: {e}"))?;
    window
        .navigate(parsed)
        .map_err(|e| format!("Failed to navigate to local view: {e}"))
}

pub fn open_settings_window_query(app: &AppHandle, query: Option<&str>) -> Result<(), String> {
    let lang = app.state::<AppState>().config_snapshot().language;
    let strings = i18n::get_strings(&lang);

    let effective_query = query.unwrap_or("view=settings");
    let url_path = format!("index.html?{effective_query}");

    if let Some(existing) = app.get_webview_window(SETTINGS_WINDOW_LABEL) {
        let _ = existing.set_title(strings.settings_window_title);
        if let Some(q) = query {
            if let Ok(mut current) = existing.url() {
                current.set_query(Some(q));
                let _ = existing.navigate(current);
            }
        }
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(
        app,
        SETTINGS_WINDOW_LABEL,
        WebviewUrl::App(url_path.into()),
    )
    .title(strings.settings_window_title)
    .inner_size(780.0, 660.0)
    .min_inner_size(560.0, 480.0)
    .resizable(true)
    .center()
    .build()
    .map_err(|e| format!("Failed to open settings window: {e}"))?;

    let _ = window.set_focus();
    Ok(())
}

pub fn open_settings_window_tab(app: &AppHandle, tab: Option<&str>) -> Result<(), String> {
    let query = tab.map(|tab_name| format!("view=settings&tab={tab_name}"));
    open_settings_window_query(app, query.as_deref())
}

pub fn open_settings_window(app: &AppHandle) -> Result<(), String> {
    open_settings_window_tab(app, None)
}

pub fn open_tray_notice_window(app: &AppHandle) -> Result<(), String> {
    let lang = app.state::<AppState>().config_snapshot().language;
    let strings = i18n::get_strings(&lang);

    if let Some(existing) = app.get_webview_window(TRAY_NOTICE_WINDOW_LABEL) {
        let _ = existing.set_title(strings.tray_notice_window_title);
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(
        app,
        TRAY_NOTICE_WINDOW_LABEL,
        WebviewUrl::App("index.html?view=tray-notice".into()),
    )
    .title(strings.tray_notice_window_title)
    .inner_size(430.0, 230.0)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .always_on_top(true)
    .center()
    .build()
    .map_err(|e| format!("Failed to open tray notice window: {e}"))?;

    let _ = window.remove_menu();
    let _ = window.set_focus();
    Ok(())
}

pub fn close_tray_notice_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(TRAY_NOTICE_WINDOW_LABEL) {
        let _ = window.close();
    }
}

pub fn update_app_menu(app: &AppHandle) {
    let state = app.state::<AppState>();
    let config = state.config_snapshot();
    let status = state.status_snapshot();
    let strings = i18n::get_strings(&config.language);

    let Some(main_window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        return;
    };

    // File menu
    let Ok(settings_item) = MenuItemBuilder::with_id(MENU_ID_SETTINGS, strings.settings)
        .accelerator("CmdOrCtrl+,")
        .build(app)
    else {
        return;
    };
    let Ok(logout_item) = MenuItemBuilder::with_id(MENU_ID_LOGOUT, strings.logout)
        .accelerator("CmdOrCtrl+Shift+L")
        .build(app)
    else {
        return;
    };
    let Ok(minimize_tray_item) =
        MenuItemBuilder::with_id(MENU_ID_MINIMIZE_TRAY, strings.minimize_to_tray).build(app)
    else {
        return;
    };
    let Ok(quit_item) = MenuItemBuilder::with_id(MENU_ID_QUIT, strings.quit)
        .accelerator("CmdOrCtrl+Q")
        .build(app)
    else {
        return;
    };
    let Ok(file_menu) = SubmenuBuilder::new(app, strings.menu_file)
        .item(&settings_item)
        .separator()
        .item(&logout_item)
        .separator()
        .item(&minimize_tray_item)
        .item(&quit_item)
        .build()
    else {
        return;
    };

    // Connection menu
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
    let Ok(active_item) = MenuItemBuilder::with_id(MENU_ID_ACTIVE_STATUS, active_label)
        .enabled(false)
        .build(app)
    else {
        return;
    };
    let Ok(auto_item) = MenuItemBuilder::with_id(MENU_ID_AUTO_FAILOVER, strings.auto_failover)
        .accelerator("CmdOrCtrl+Shift+R")
        .build(app)
    else {
        return;
    };
    let Ok(recheck_item) =
        MenuItemBuilder::with_id(MENU_ID_RECHECK, strings.recheck_connections).build(app)
    else {
        return;
    };

    let mut conn_builder = SubmenuBuilder::new(app, strings.menu_connection)
        .item(&active_item)
        .separator()
        .item(&auto_item);

    let enabled_profiles: Vec<_> = config
        .connections
        .iter()
        .filter(|profile| profile.enabled)
        .collect();
    if !enabled_profiles.is_empty() {
        conn_builder = conn_builder.separator();
        for profile in enabled_profiles {
            let is_active = status.state == "connected"
                && status.active_profile_id.as_deref() == Some(profile.id.as_str());
            let item_id = format!("{MENU_ID_SWITCH_PREFIX}{}", profile.id);
            if let Ok(item) = CheckMenuItemBuilder::with_id(item_id, &profile.name)
                .checked(is_active)
                .build(app)
            {
                conn_builder = conn_builder.item(&item);
            }
        }
    }

    let Ok(connection_menu) = conn_builder.separator().item(&recheck_item).build() else {
        return;
    };

    // View menu
    let Ok(reload_item) = MenuItemBuilder::with_id(MENU_ID_RELOAD, strings.reload)
        .accelerator("F5")
        .build(app)
    else {
        return;
    };
    let Ok(zoom_in_item) = MenuItemBuilder::with_id(MENU_ID_ZOOM_IN, strings.zoom_in)
        .accelerator("CmdOrCtrl+=")
        .build(app)
    else {
        return;
    };
    let Ok(zoom_out_item) = MenuItemBuilder::with_id(MENU_ID_ZOOM_OUT, strings.zoom_out)
        .accelerator("CmdOrCtrl+-")
        .build(app)
    else {
        return;
    };
    let Ok(zoom_reset_item) = MenuItemBuilder::with_id(MENU_ID_ZOOM_RESET, strings.zoom_reset)
        .accelerator("CmdOrCtrl+0")
        .build(app)
    else {
        return;
    };
    let Ok(fullscreen_item) = MenuItemBuilder::with_id(MENU_ID_FULLSCREEN, strings.fullscreen)
        .accelerator("F11")
        .build(app)
    else {
        return;
    };
    let Ok(view_menu) = SubmenuBuilder::new(app, strings.menu_view)
        .item(&reload_item)
        .separator()
        .item(&zoom_in_item)
        .item(&zoom_out_item)
        .item(&zoom_reset_item)
        .separator()
        .item(&fullscreen_item)
        .build()
    else {
        return;
    };

    // Help menu
    let Ok(check_updates_item) =
        MenuItemBuilder::with_id(MENU_ID_CHECK_UPDATES, strings.check_for_updates).build(app)
    else {
        return;
    };
    let Ok(github_item) =
        MenuItemBuilder::with_id(MENU_ID_GITHUB, strings.github_repo).build(app)
    else {
        return;
    };
    let Ok(about_item) = MenuItemBuilder::with_id(MENU_ID_ABOUT, strings.about).build(app) else {
        return;
    };
    let Ok(help_menu) = SubmenuBuilder::new(app, strings.menu_help)
        .item(&check_updates_item)
        .separator()
        .item(&github_item)
        .separator()
        .item(&about_item)
        .build()
    else {
        return;
    };

    // Attach the native Windows menu bar only to the main window (not to Settings or dialogs).
    if let Ok(menu) = MenuBuilder::new(app)
        .item(&file_menu)
        .item(&connection_menu)
        .item(&view_menu)
        .item(&help_menu)
        .build()
    {
        let _ = main_window.set_menu(menu);
    }

    if let Some(settings_win) = app.get_webview_window(SETTINGS_WINDOW_LABEL) {
        let _ = settings_win.set_title(strings.settings_window_title);
    }
}
