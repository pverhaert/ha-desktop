use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex as StdMutex;

use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, PhysicalSize, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use url::Url;

use crate::config::{self, DEFAULT_ZOOM_PERCENT, MAX_ZOOM_PERCENT, MIN_ZOOM_PERCENT};
use crate::connection::{AppState, EVENT_CONFIG_UPDATED};
use crate::{diagnostics, i18n};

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
pub const MENU_ID_ALWAYS_ON_TOP: &str = "menu-always-on-top";
pub const MENU_ID_MINI_MODE: &str = "menu-mini-mode";
pub const MENU_ID_FULLSCREEN: &str = "menu-fullscreen";
pub const MENU_ID_CHECK_UPDATES: &str = "menu-check-updates";
pub const MENU_ID_GITHUB: &str = "menu-github";
pub const MENU_ID_ABOUT: &str = "menu-about";

pub const GITHUB_REPO_URL: &str = "https://github.com/pverhaert/ha-desktop";
pub const EXTERNAL_OPEN_SCHEME: &str = "ha-desktop-open";
pub const ACTION_SCHEME: &str = "ha-desktop-action";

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
    btn.setAttribute("aria-label", "Exit fullscreen (Esc)");
    btn.title = "Exit fullscreen (Esc)";
    btn.textContent = "Esc  X";
    btn.style.cssText = [
      "position:fixed",
      "top:14px",
      "right:14px",
      "z-index:2147483647",
      "height:34px",
      "padding:0 12px",
      "border-radius:999px",
      "border:1px solid rgba(255,255,255,0.35)",
      "background:rgba(15,23,42,0.78)",
      "color:#ffffff",
      "font:600 13px/1 system-ui,sans-serif",
      "cursor:pointer",
      "display:flex",
      "align-items:center",
      "justify-content:center",
      "box-shadow:0 4px 12px rgba(0,0,0,0.4)",
      "opacity:0.78",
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

  function triggerAction(action) {
    window.location.href = "ha-desktop-action://" + action;
  }

  const DEFAULT_SHORTCUTS = {
    openSettings: "Ctrl+,",
    recheckConnections: "Ctrl+Shift+R",
    logout: "Ctrl+Shift+L",
    reload: "F5",
    zoomIn: "Ctrl++",
    zoomOut: "Ctrl+-",
    zoomReset: "Ctrl+0",
    alwaysOnTop: "Ctrl+Shift+T",
    miniMode: "Ctrl+Shift+M",
    fullscreen: "F11",
    quit: "Ctrl+Q"
  };

  function parseShortcut(raw) {
    if (!raw || typeof raw !== "string") return null;
    const trimmed = raw.trim();
    if (!trimmed) return null;
    // Handle trailing "+" as the key itself (e.g. "Ctrl++" or "Ctrl+Shift++").
    let key = "";
    let modPart = trimmed;
    if (trimmed.endsWith("++")) {
      key = "+";
      modPart = trimmed.slice(0, -2);
    } else {
      const idx = trimmed.lastIndexOf("+");
      if (idx === -1) {
        key = trimmed;
        modPart = "";
      } else {
        key = trimmed.slice(idx + 1);
        modPart = trimmed.slice(0, idx);
      }
    }
    const mods = modPart
      .split("+")
      .map(function (s) { return s.trim().toLowerCase(); })
      .filter(Boolean);
    return {
      ctrl: mods.includes("ctrl") || mods.includes("cmdorctrl") || mods.includes("control"),
      shift: mods.includes("shift"),
      alt: mods.includes("alt"),
      key: key.trim().toLowerCase()
    };
  }

  function matchesShortcut(event, raw) {
    const spec = parseShortcut(raw);
    if (!spec || !spec.key) return false;
    if (Boolean(event.ctrlKey) !== spec.ctrl) return false;
    if (Boolean(event.altKey) !== spec.alt) return false;
    if (event.metaKey) return false;

    const evKey = (event.key || "").toLowerCase();
    const evCode = event.code || "";

    // Special layout-aware handling for +, -, and 0 on AZERTY and Numpad.
    if (spec.key === "+" || spec.key === "plus") {
      return evKey === "+" || evCode === "NumpadAdd";
    }
    if (spec.key === "-" || spec.key === "minus") {
      return evKey === "-" || evCode === "NumpadSubtract";
    }
    if (spec.key === "0") {
      return evKey === "0" || evCode === "Digit0" || evCode === "Numpad0";
    }

    if (Boolean(event.shiftKey) !== spec.shift) return false;
    return evKey === spec.key;
  }

  function handleKeyDown(event) {
    if (event.key === "Escape") {
      if (activeFsElement) {
        event.preventDefault();
        event.stopPropagation();
        exitInAppFullscreen();
      } else if (window.__haDesktopOsFullscreen) {
        event.preventDefault();
        event.stopPropagation();
        triggerAction("exit-fullscreen");
      }
      return;
    }

    const activeShortcuts = Object.assign({}, DEFAULT_SHORTCUTS, window.__haDesktopShortcuts || {});
    const bindings = [
      [activeShortcuts.openSettings, "open-settings"],
      [activeShortcuts.recheckConnections, "recheck"],
      [activeShortcuts.logout, "logout"],
      [activeShortcuts.reload, "reload"],
      [activeShortcuts.zoomIn, "zoom-in"],
      [activeShortcuts.zoomOut, "zoom-out"],
      [activeShortcuts.zoomReset, "zoom-reset"],
      [activeShortcuts.alwaysOnTop, "toggle-always-on-top"],
      [activeShortcuts.miniMode, "toggle-mini-mode"],
      [activeShortcuts.fullscreen, "toggle-fullscreen"],
      [activeShortcuts.quit, "quit"]
    ];

    for (const [combo, action] of bindings) {
      if (matchesShortcut(event, combo)) {
        event.preventDefault();
        event.stopPropagation();
        triggerAction(action);
        return;
      }
    }
  }

  window.addEventListener("keydown", handleKeyDown, true);
})();
"##;

// Stores zoom percentage (100 = 1.0x), mini-dashboard mode state, and startup WebView2 args.
static ZOOM_PERCENT: AtomicU32 = AtomicU32::new(DEFAULT_ZOOM_PERCENT);
static MINI_MODE_ACTIVE: AtomicBool = AtomicBool::new(false);
static WEBVIEW2_IGNORE_CERTS: AtomicBool = AtomicBool::new(false);
static PRE_MINI_SIZE: StdMutex<Option<PhysicalSize<u32>>> = StdMutex::new(None);

pub fn set_webview2_ignore_certs(enabled: bool) {
    WEBVIEW2_IGNORE_CERTS.store(enabled, Ordering::Relaxed);
}

pub fn webview2_ignore_certs() -> bool {
    WEBVIEW2_IGNORE_CERTS.load(Ordering::Relaxed)
}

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

pub fn apply_saved_zoom(app: &AppHandle) {
    let saved = app
        .state::<AppState>()
        .config_snapshot()
        .zoom_percent
        .clamp(MIN_ZOOM_PERCENT, MAX_ZOOM_PERCENT);
    ZOOM_PERCENT.store(saved, Ordering::Relaxed);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.set_zoom(f64::from(saved) / 100.0);
    }
}

fn persist_zoom(app: &AppHandle, zoom_percent: u32) {
    let state = app.state::<AppState>();
    let mut updated = state.config_snapshot();
    if updated.zoom_percent == zoom_percent {
        return;
    }
    updated.zoom_percent = zoom_percent;
    if config::save_config(app, &updated).is_ok() {
        if let Ok(mut guard) = state.config.write() {
            *guard = updated.clone();
        }
        let _ = app.emit(EVENT_CONFIG_UPDATED, &updated);
    }
}

pub fn adjust_zoom(app: &AppHandle, delta: i32) {
    let current = ZOOM_PERCENT.load(Ordering::Relaxed) as i32;
    let next = (current + delta).clamp(MIN_ZOOM_PERCENT as i32, MAX_ZOOM_PERCENT as i32) as u32;
    ZOOM_PERCENT.store(next, Ordering::Relaxed);
    let factor = f64::from(next) / 100.0;
    let app_clone = app.clone();
    // Short async delay ensures WebView2 finishes cancelling any ha-desktop-action://
    // navigation before put_ZoomFactor is called, so keyboard zoom applies visually right away.
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        if let Some(window) = app_clone.get_webview_window(MAIN_WINDOW_LABEL) {
            let w = window.clone();
            let _ = window.run_on_main_thread(move || {
                let _ = w.set_zoom(factor);
            });
        }
    });
    persist_zoom(app, next);
}

pub fn reset_zoom(app: &AppHandle) {
    ZOOM_PERCENT.store(DEFAULT_ZOOM_PERCENT, Ordering::Relaxed);
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        if let Some(window) = app_clone.get_webview_window(MAIN_WINDOW_LABEL) {
            let w = window.clone();
            let _ = window.run_on_main_thread(move || {
                let _ = w.set_zoom(1.0);
            });
        }
    });
    persist_zoom(app, DEFAULT_ZOOM_PERCENT);
}

pub fn apply_always_on_top(app: &AppHandle) {
    let enabled = app.state::<AppState>().config_snapshot().always_on_top
        || MINI_MODE_ACTIVE.load(Ordering::Relaxed);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.set_always_on_top(enabled);
    }
}

pub fn toggle_always_on_top(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut updated = state.config_snapshot();
    updated.always_on_top = !updated.always_on_top;
    if config::save_config(app, &updated).is_ok() {
        if let Ok(mut guard) = state.config.write() {
            *guard = updated.clone();
        }
        let _ = app.emit(EVENT_CONFIG_UPDATED, &updated);
    }
    apply_always_on_top(app);
    update_app_menu(app);
    crate::tray::update_tray(app);
}

pub fn is_mini_mode_active() -> bool {
    MINI_MODE_ACTIVE.load(Ordering::Relaxed)
}

pub fn toggle_mini_mode(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let entering = !MINI_MODE_ACTIVE.load(Ordering::Relaxed);
    MINI_MODE_ACTIVE.store(entering, Ordering::Relaxed);

    if entering {
        if let Ok(size) = window.inner_size() {
            if let Ok(mut guard) = PRE_MINI_SIZE.lock() {
                *guard = Some(size);
            }
        }
        let _ = window.unmaximize();
        let _ = window.set_min_size(Some(tauri::LogicalSize::new(320.0, 240.0)));
        let _ = window.set_size(tauri::LogicalSize::new(420.0, 320.0));
        let _ = window.set_always_on_top(true);
        diagnostics::log_info(app, "window", "Entered Compact Mini Mode");
    } else {
        let _ = window.set_min_size(Some(tauri::LogicalSize::new(640.0, 480.0)));
        if let Ok(mut guard) = PRE_MINI_SIZE.lock() {
            if let Some(prev_size) = guard.take() {
                let _ = window.set_size(prev_size);
            }
        }
        apply_always_on_top(app);
        diagnostics::log_info(app, "window", "Exited Compact Mini Mode");
    }

    update_app_menu(app);
    crate::tray::update_tray(app);
}

pub fn apply_shortcuts_to_webview(app: &AppHandle) {
    let shortcuts = app.state::<AppState>().config_snapshot().shortcuts;
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let Ok(json) = serde_json::to_string(&shortcuts) else {
        return;
    };
    let script = format!("window.__haDesktopShortcuts = {json};");
    let _ = window.eval(&script);
}

pub fn apply_custom_css(app: &AppHandle) {
    let css = app.state::<AppState>().config_snapshot().custom_css;
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let Ok(serialized_css) = serde_json::to_string(&css) else {
        return;
    };
    let script = format!(
        "(function(){{var id='ha-desktop-custom-css';var css={serialized_css};var el=document.getElementById(id);if(!css||!css.trim()){{if(el)el.remove();return;}}if(!el){{el=document.createElement('style');el.id=id;(document.head||document.documentElement).appendChild(el);}}el.textContent=css;}})();"
    );
    let _ = window.eval(&script);
}

pub fn apply_global_shortcut(app: &AppHandle) {
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();

    let shortcut_str = app
        .state::<AppState>()
        .config_snapshot()
        .global_toggle_shortcut;
    let Some(raw) = shortcut_str else {
        return;
    };

    let handle = app.clone();
    match manager.on_shortcut(raw.as_str(), move |_app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            toggle_main_window(&handle);
            crate::tray::update_tray(&handle);
        }
    }) {
        Ok(()) => {
            diagnostics::log_info(
                app,
                "shortcut",
                format!("Registered global toggle shortcut: {raw}"),
            );
        }
        Err(err) => {
            diagnostics::log_warn(
                app,
                "shortcut",
                format!("Failed to register global shortcut '{raw}': {err}"),
            );
        }
    }
}

pub fn exit_fullscreen(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        if window.is_fullscreen().unwrap_or(false) {
            let _ = window.set_fullscreen(false);
            let _ = window.show_menu();
            let _ = window.eval("window.__haDesktopOsFullscreen = false;");
        }
    }
}

pub fn toggle_fullscreen(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let is_full = window.is_fullscreen().unwrap_or(false);
        if is_full {
            let _ = window.set_fullscreen(false);
            let _ = window.show_menu();
            let _ = window.eval("window.__haDesktopOsFullscreen = false;");
        } else {
            let _ = window.hide_menu();
            let _ = window.set_fullscreen(true);
            let _ = window.eval("window.__haDesktopOsFullscreen = true;");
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
        .map_err(|e| format!("Failed to navigate main window: {e}"))?;

    // Re-apply saved zoom, shortcuts, and custom CSS after navigation settles.
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(900)).await;
        apply_saved_zoom(&app_clone);
        apply_shortcuts_to_webview(&app_clone);
        apply_custom_css(&app_clone);
    });
    Ok(())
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

    let mut builder = WebviewWindowBuilder::new(
        app,
        SETTINGS_WINDOW_LABEL,
        WebviewUrl::App(url_path.into()),
    )
    .title(strings.settings_window_title)
    .inner_size(780.0, 660.0)
    .min_inner_size(560.0, 480.0)
    .resizable(true)
    .center();

    if webview2_ignore_certs() {
        builder = builder.additional_browser_args("--ignore-certificate-errors");
    }

    let window = builder
        .build()
        .map_err(|e| {
            let msg = format!("Failed to open settings window: {e}");
            diagnostics::log_error(app, "window", &msg);
            msg
        })?;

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

    let mut builder = WebviewWindowBuilder::new(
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
    .center();

    if webview2_ignore_certs() {
        builder = builder.additional_browser_args("--ignore-certificate-errors");
    }

    let window = builder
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

fn to_muda_accelerator(shortcut: &str) -> Option<String> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = if let Some(prefix) = trimmed.strip_suffix("++") {
        format!("{prefix}+Plus")
    } else if trimmed == "+" {
        "Plus".to_string()
    } else {
        trimmed.to_string()
    };
    Some(normalized.replace("Ctrl+", "CmdOrCtrl+"))
}

fn build_menu_item_with_shortcut(
    app: &AppHandle,
    id: &str,
    label: &str,
    shortcut: &str,
) -> Option<tauri::menu::MenuItem<tauri::Wry>> {
    let trimmed = shortcut.trim();
    if let Some(acc) = to_muda_accelerator(trimmed) {
        if let Ok(item) = MenuItemBuilder::with_id(id, label)
            .accelerator(acc)
            .build(app)
        {
            return Some(item);
        }
    }
    // If muda does not recognize the key name (for example "Ctrl++"), display the
    // shortcut right-aligned using Win32's standard tab separator so it remains visible.
    let display_label = if trimmed.is_empty() {
        label.to_string()
    } else {
        format!("{label}\t{trimmed}")
    };
    MenuItemBuilder::with_id(id, display_label).build(app).ok()
}

fn build_check_item_with_shortcut(
    app: &AppHandle,
    id: &str,
    label: &str,
    checked: bool,
    shortcut: &str,
) -> Option<tauri::menu::CheckMenuItem<tauri::Wry>> {
    let trimmed = shortcut.trim();
    if let Some(acc) = to_muda_accelerator(trimmed) {
        if let Ok(item) = CheckMenuItemBuilder::with_id(id, label)
            .checked(checked)
            .accelerator(acc)
            .build(app)
        {
            return Some(item);
        }
    }
    let display_label = if trimmed.is_empty() {
        label.to_string()
    } else {
        format!("{label}\t{trimmed}")
    };
    CheckMenuItemBuilder::with_id(id, display_label)
        .checked(checked)
        .build(app)
        .ok()
}

pub fn update_app_menu(app: &AppHandle) {
    let state = app.state::<AppState>();
    let config = state.config_snapshot();
    let status = state.status_snapshot();
    let strings = i18n::get_strings(&config.language);
    let sc = &config.shortcuts;

    let Some(main_window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        return;
    };

    // File menu
    let Some(settings_item) =
        build_menu_item_with_shortcut(app, MENU_ID_SETTINGS, strings.settings, &sc.open_settings)
    else {
        return;
    };
    let Some(logout_item) =
        build_menu_item_with_shortcut(app, MENU_ID_LOGOUT, strings.logout, &sc.logout)
    else {
        return;
    };
    let Ok(minimize_tray_item) =
        MenuItemBuilder::with_id(MENU_ID_MINIMIZE_TRAY, strings.minimize_to_tray).build(app)
    else {
        return;
    };
    let Some(quit_item) =
        build_menu_item_with_shortcut(app, MENU_ID_QUIT, strings.quit, &sc.quit)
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
    let Some(auto_item) = build_menu_item_with_shortcut(
        app,
        MENU_ID_AUTO_FAILOVER,
        strings.auto_failover,
        &sc.recheck_connections,
    ) else {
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
    let Some(reload_item) =
        build_menu_item_with_shortcut(app, MENU_ID_RELOAD, strings.reload, &sc.reload)
    else {
        return;
    };
    let Some(zoom_in_item) =
        build_menu_item_with_shortcut(app, MENU_ID_ZOOM_IN, strings.zoom_in, &sc.zoom_in)
    else {
        return;
    };
    let Some(zoom_out_item) =
        build_menu_item_with_shortcut(app, MENU_ID_ZOOM_OUT, strings.zoom_out, &sc.zoom_out)
    else {
        return;
    };
    let Some(zoom_reset_item) =
        build_menu_item_with_shortcut(app, MENU_ID_ZOOM_RESET, strings.zoom_reset, &sc.zoom_reset)
    else {
        return;
    };
    let Some(always_on_top_item) = build_check_item_with_shortcut(
        app,
        MENU_ID_ALWAYS_ON_TOP,
        strings.always_on_top,
        config.always_on_top,
        &sc.always_on_top,
    ) else {
        return;
    };
    let Some(mini_mode_item) = build_check_item_with_shortcut(
        app,
        MENU_ID_MINI_MODE,
        strings.mini_mode,
        is_mini_mode_active(),
        &sc.mini_mode,
    ) else {
        return;
    };
    let Some(fullscreen_item) =
        build_menu_item_with_shortcut(app, MENU_ID_FULLSCREEN, strings.fullscreen, &sc.fullscreen)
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
        .item(&always_on_top_item)
        .item(&mini_mode_item)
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
