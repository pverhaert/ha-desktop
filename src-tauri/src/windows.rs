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
pub const EXTERNAL_OPEN_SCHEME: &str = "ha-desktop-open";

// Injected into the main webview:
// 1. Opens external links (including inside Home Assistant Shadow DOM) and window.open() in the default Windows browser.
// 2. Implements stable in-app viewport fullscreen for Element.requestFullscreen() (camera streams, video players)
//    so WebView2 does not flash or exit fullscreen on Windows.
pub const MAIN_WEBVIEW_INIT_SCRIPT: &str = r##"
(function () {
  if (window.__haDesktopPatched) return;
  window.__haDesktopPatched = true;

  // --- 1. External links -> default browser via Rust on_navigation ---
  function isExternalHttpUrl(rawHref) {
    if (!rawHref) return null;
    try {
      const resolved = new URL(rawHref, window.location.href);
      if (resolved.protocol === "mailto:") return resolved.href;
      if (resolved.protocol !== "http:" && resolved.protocol !== "https:") return null;
      return resolved.href;
    } catch {
      return null;
    }
  }

  function openInSystemBrowser(url) {
    window.location.href = "ha-desktop-open://open?url=" + encodeURIComponent(url);
  }

  window.addEventListener(
    "click",
    function (event) {
      if (event.defaultPrevented || event.button !== 0) return;
      const path = typeof event.composedPath === "function" ? event.composedPath() : [event.target];
      let anchor = null;
      for (const node of path) {
        if (node && node.tagName && node.tagName.toUpperCase() === "A" && node.getAttribute("href")) {
          anchor = node;
          break;
        }
      }
      if (!anchor) return;

      const rawHref = anchor.getAttribute("href");
      const resolved = isExternalHttpUrl(rawHref);
      if (!resolved) return;

      const targetAttr = (anchor.getAttribute("target") || "").toLowerCase();
      let isDifferentOrigin = false;
      try {
        isDifferentOrigin = new URL(resolved).origin !== window.location.origin;
      } catch {
        isDifferentOrigin = false;
      }

      if (targetAttr === "_blank" || isDifferentOrigin || resolved.startsWith("mailto:")) {
        event.preventDefault();
        event.stopPropagation();
        openInSystemBrowser(resolved);
      }
    },
    true
  );

  const originalOpen = window.open;
  window.open = function (url, target, features) {
    const resolved = isExternalHttpUrl(typeof url === "string" ? url : url ? String(url) : "");
    if (resolved) {
      openInSystemBrowser(resolved);
      return null;
    }
    return originalOpen ? originalOpen.call(window, url, target, features) : null;
  };

  // --- 2. In-app viewport fullscreen (avoids WebView2 OS fullscreen flicker/exit) ---
  let activeFsElement = null;
  let savedStyles = [];
  let closeBtn = null;

  function saveAndSet(el, props) {
    const prev = {};
    for (const [prop, val] of Object.entries(props)) {
      prev[prop] = [el.style.getPropertyValue(prop), el.style.getPropertyPriority(prop)];
      el.style.setProperty(prop, val, "important");
    }
    savedStyles.push({ el, prev });
  }

  function dispatchFsChange(target) {
    const ev = new Event("fullscreenchange", { bubbles: true, composed: true });
    try {
      if (target) target.dispatchEvent(ev);
      document.dispatchEvent(new Event("fullscreenchange", { bubbles: true }));
    } catch {
      // Ignore event dispatch errors.
    }
  }

  function removeCloseButton() {
    if (closeBtn && closeBtn.parentNode) {
      closeBtn.parentNode.removeChild(closeBtn);
    }
    closeBtn = null;
  }

  function addCloseButton() {
    removeCloseButton();
    const btn = document.createElement("button");
    btn.type = "button";
    btn.setAttribute("aria-label", "Exit fullscreen");
    btn.textContent = "X";
    btn.style.cssText = [
      "position:fixed",
      "top:14px",
      "right:14px",
      "z-index:2147483647",
      "width:36px",
      "height:36px",
      "border-radius:999px",
      "border:1px solid rgba(255,255,255,0.35)",
      "background:rgba(15,23,42,0.72)",
      "color:#ffffff",
      "font:600 15px/1 system-ui,sans-serif",
      "cursor:pointer",
      "display:flex",
      "align-items:center",
      "justify-content:center",
      "box-shadow:0 4px 12px rgba(0,0,0,0.4)",
      "opacity:0.75",
      "transition:opacity 150ms ease"
    ].join(";");
    btn.addEventListener("mouseenter", function () { btn.style.opacity = "1"; });
    btn.addEventListener("mouseleave", function () { btn.style.opacity = "0.75"; });
    btn.addEventListener("click", function (e) {
      e.preventDefault();
      e.stopPropagation();
      exitInAppFullscreen();
    });
    document.body.appendChild(btn);
    closeBtn = btn;
  }

  function exitInAppFullscreen() {
    const prevEl = activeFsElement;
    if (!prevEl) return Promise.resolve();
    activeFsElement = null;
    removeCloseButton();
    for (let i = savedStyles.length - 1; i >= 0; i--) {
      const { el, prev } = savedStyles[i];
      for (const [prop, [val, prio]] of Object.entries(prev)) {
        if (val) {
          el.style.setProperty(prop, val, prio);
        } else {
          el.style.removeProperty(prop);
        }
      }
    }
    savedStyles = [];
    dispatchFsChange(prevEl);
    return Promise.resolve();
  }

  function enterInAppFullscreen(el) {
    if (!el || !(el instanceof Element)) return Promise.resolve();
    if (activeFsElement === el) return Promise.resolve();
    if (activeFsElement) {
      exitInAppFullscreen();
    }

    activeFsElement = el;

    // Walk up the composed tree (crossing Shadow DOM boundaries) to remove any
    // containing-block or clipping properties (including backdrop-filter on glass cards)
    // that would trap or offset position:fixed.
    let current = el.parentElement || (el.getRootNode && el.getRootNode().host) || null;
    while (current && current !== document.documentElement) {
      if (current instanceof HTMLElement) {
        saveAndSet(current, {
          transform: "none",
          filter: "none",
          "backdrop-filter": "none",
          "-webkit-backdrop-filter": "none",
          perspective: "none",
          contain: "none",
          "container-type": "normal",
          "content-visibility": "visible",
          "clip-path": "none",
          mask: "none",
          "-webkit-mask": "none",
          isolation: "auto",
          overflow: "visible",
          "z-index": "2147483640",
          "will-change": "auto"
        });
      }
      current = current.parentElement || (current.getRootNode && current.getRootNode().host) || null;
    }

    if (document.body) {
      saveAndSet(document.body, { overflow: "hidden" });
    }

    saveAndSet(el, {
      position: "fixed",
      top: "0",
      left: "0",
      right: "0",
      bottom: "0",
      width: "100vw",
      height: "100vh",
      "max-width": "100vw",
      "max-height": "100vh",
      "min-width": "0",
      "min-height": "0",
      "box-sizing": "border-box",
      margin: "0",
      padding: "0",
      border: "none",
      "border-radius": "0",
      transform: "none",
      "clip-path": "none",
      "object-fit": "contain",
      overflow: "hidden",
      background: "#000000",
      "z-index": "2147483646"
    });

    // Ensure nested media elements (including inside Shadow DOM) fit cleanly inside the viewport.
    function fitNestedMedia(root) {
      if (!root) return;
      const nodes = root.querySelectorAll ? root.querySelectorAll("*") : [];
      for (const node of nodes) {
        const tag = node.tagName ? node.tagName.toUpperCase() : "";
        if ((tag === "VIDEO" || tag === "IMG" || tag === "CANVAS") && node instanceof HTMLElement) {
          saveAndSet(node, {
            width: "100%",
            height: "100%",
            "max-width": "100vw",
            "max-height": "100vh",
            "object-fit": "contain",
            background: "#000000"
          });
        }
        if (node.shadowRoot) {
          fitNestedMedia(node.shadowRoot);
        }
      }
    }
    fitNestedMedia(el);
    if (el.shadowRoot) {
      fitNestedMedia(el.shadowRoot);
    }

    addCloseButton();
    dispatchFsChange(el);
    return Promise.resolve();
  }

  Element.prototype.requestFullscreen = function () {
    return enterInAppFullscreen(this);
  };
  if ("webkitRequestFullscreen" in Element.prototype) {
    Element.prototype.webkitRequestFullscreen = function () {
      return enterInAppFullscreen(this);
    };
  }
  Document.prototype.exitFullscreen = function () {
    return exitInAppFullscreen();
  };
  if ("webkitExitFullscreen" in Document.prototype) {
    Document.prototype.webkitExitFullscreen = function () {
      return exitInAppFullscreen();
    };
  }

  try {
    Object.defineProperty(Document.prototype, "fullscreenElement", {
      configurable: true,
      get: function () { return activeFsElement; }
    });
    Object.defineProperty(Document.prototype, "webkitFullscreenElement", {
      configurable: true,
      get: function () { return activeFsElement; }
    });
    if (typeof ShadowRoot !== "undefined") {
      Object.defineProperty(ShadowRoot.prototype, "fullscreenElement", {
        configurable: true,
        get: function () {
          if (!activeFsElement) return null;
          return this.contains(activeFsElement) ? activeFsElement : null;
        }
      });
    }
  } catch {
    // Ignore if browser locks property redefinition.
  }

  window.addEventListener(
    "keydown",
    function (event) {
      if (event.key === "Escape" && activeFsElement) {
        event.preventDefault();
        event.stopPropagation();
        exitInAppFullscreen();
      }
    },
    true
  );
})();
"##;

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
        if is_full {
            let _ = window.set_fullscreen(false);
            let _ = window.show_menu();
        } else {
            let _ = window.hide_menu();
            let _ = window.set_fullscreen(true);
        }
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
    let version = app.package_info().version.to_string();
    let check_updates_label = format!("{} (v{})", strings.check_for_updates, version);
    let Ok(check_updates_item) =
        MenuItemBuilder::with_id(MENU_ID_CHECK_UPDATES, check_updates_label).build(app)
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
