# AGENTS.md

This document defines the architecture, conventions, and implementation plan for **HA Desktop**, a Windows desktop application for Home Assistant built with Tauri v2, Rust, React, TypeScript, and Vite+.

Repository: `https://github.com/pverhaert/ha-desktop`

## Strict Project Rules

1. **English Only in Repository**: All source code, comments, UI source strings, documentation, `README.md`, `AGENTS.md`, and commit messages must be written in English.
2. **No Em-Dashes or En-Dashes**: Never use em-dashes (U+2014) or en-dashes (U+2013) anywhere in code, comments, JSON files, `README.md`, or `AGENTS.md`. Use standard ASCII hyphens (`-`), colons, commas, or parentheses instead.
3. **Dev Server Port**: The frontend dev server must always run on port `4589` with `strictPort: true`.
4. **Build Outputs**: Production builds must generate both Windows NSIS (`.exe`) and MSI (`.msi`) installers and copy them into the `builds/` directory in the project root.
5. **No Iframe Wrapper for Home Assistant**: Home Assistant must be loaded directly in the main Tauri webview (not inside an `<iframe>`) so authentication, cookies, WebSockets, and reverse proxies such as Cloudflare Access work reliably.
6. **Always Update `CHANGELOG.md`**: Every feature, fix, localization update, or notable change must be recorded under `## [Unreleased]` in `CHANGELOG.md`. Every bullet line in `CHANGELOG.md` must start with a bracketed label such as `[feat]`, `[fix]`, `[i18n]`, `[docs]`, `[refactor]`, or `[chore]`.

## Tech Stack

- **Desktop Framework**: Tauri v2 (`src-tauri/`)
- **Backend Language**: Rust (edition 2021)
- **Frontend Framework**: React 19 + TypeScript
- **Build Toolchain**: Vite+ (`vite-plus` / `vp` CLI) with `npm`
- **Styling**: Modern CSS with clean CSS custom properties (light and dark mode support via `prefers-color-scheme`)
- **HTTP Probing**: `reqwest` in Rust (avoids browser CORS limitations and supports configurable timeouts and optional self-signed certificate acceptance)

## Required `package.json` Scripts

- `"dev": "vp dev"` (runs Vite+ dev server on port `4589`)
- `"build": "vp build"`
- `"check": "vp check"`
- `"test": "vp test"`
- `"tauri": "tauri"`
- `"tauri:dev": "tauri dev"` (starts the Vite+ dev server via `beforeDevCommand` and launches the Tauri desktop app)
- `"tauri:build": "tauri build && node scripts/collect-builds.mjs"` (builds NSIS and MSI installers and moves/copies them into `builds/` at the project root)

## Application Architecture

### 1. Multi-Window Design

- **Main Window (`main`)**:
  - Starts on the local app URL (`/`), displaying a clean connection-probing status screen.
  - If no connections are configured, shows a welcome screen with a button to open Settings.
  - Once a reachable connection is found, navigates the main webview directly to the Home Assistant URL.
  - If all enabled connections fail, stays on the local error/retry view showing per-connection status with buttons to Retry or Open Settings.
  - Registers keyboard shortcuts (via initialization script / accelerators):
    - `Ctrl+,`: Open Settings window
    - `Ctrl+Shift+R`: Re-run ordered connection failover
  - Closing the main window minimizes/hides it to the system tray when `minimizeToTray` is enabled.

- **Settings Window (`settings`)**:
  - Separate Tauri webview window pointing to `/?view=settings`.
  - Can be opened from the System Tray menu, `Ctrl+,`, or the main window fallback/onboarding view.
  - Single instance of the Settings window (focuses existing window if already open).
  - Organized into clear sections:
    1. **Connections**: Add, edit, delete, enable/disable, reorder (drag-and-drop plus Up/Down buttons), and test individual connections with live status and latency.
    2. **General**: Language selector, connection timeout (ms), auto-reconnect toggle and interval (seconds), prefer higher-priority connection on reconnect toggle, minimize to tray toggle, start with Windows toggle, allow self-signed TLS certificates toggle.
    3. **About**: App version, currently active connection details, and GitHub repository link.

### 2. Ordered Connection Failover

- Settings are persisted as JSON in the Tauri app config directory (`config.json`).
- Each connection profile has:
  - `id: string`
  - `name: string` (e.g., `"Local IP"`, `"Home Assistant Local"`, `"Cloudflare External"`)
  - `url: string` (e.g., `"http://192.168.1.50:8123"`, `"http://homeassistant.local:8123"`, `"https://ha.example.com"`)
  - `enabled: boolean`
- **Probing Logic (Rust)**:
  - Iterates through enabled profiles in their saved list order.
  - Sends an HTTP `GET` request (e.g., to the configured URL, following no redirects or limited redirects) with the configured timeout (default `3000` ms).
  - Any HTTP status response (2xx, 3xx, 401, 403, etc.) indicates the host and server are reachable (important for Cloudflare Access and Home Assistant auth redirects).
  - Network errors, DNS lookup failures, connection refused, TLS errors (unless self-signed certs are allowed), and timeouts mark the profile as unreachable and immediately continue to the next profile.
  - Emits progress events to the frontend so the startup screen can display which profile is currently being checked.

### 3. Auto-Reconnect and Network Monitoring

- A background async task in Rust monitors connectivity when enabled in Settings:
  - Periodically checks whether the active connection is still reachable (interval configurable, default `60` seconds).
  - If the active connection becomes unreachable, runs ordered failover across all enabled profiles and switches to the first working one.
  - When `preferHigherPriority` is enabled, also checks if a higher-priority profile (earlier in the list, such as a local IP when returning home) has become reachable again, and switches back automatically.
  - Users can also trigger an immediate re-check from the System Tray or with `Ctrl+Shift+R`.

### 4. Windows Desktop Integration

- **System Tray**:
  - Uses Tauri v2 `tray-icon` feature.
  - Dynamic tooltip showing `HA Desktop` and the active connection name.
  - Localized context menu:
    - Show / Hide Window
    - Active connection indicator (disabled info item)
    - Switch Connection submenu (Auto failover + each enabled profile)
    - Re-check Connections
    - Settings
    - Quit
  - Left-clicking the tray icon shows and focuses the main window.
- **Autostart**: Uses `tauri-plugin-autostart` to register/unregister Windows startup from the Settings toggle.
- **Window State Persistence**: Uses `tauri-plugin-window-state` to persist main window size, position, and maximized state.
- **Single Instance**: Uses `tauri-plugin-single-instance` so launching a second instance restores and focuses the existing main window.

### 5. Internationalization (i18n)

- **Frontend (`src/i18n/`)**:
  - JSON locale files in `src/i18n/locales/`:
    - `en.json` (English, default fallback)
    - `nl.json` (Dutch)
    - `fr.json` (French)
    - `de.json` (German)
  - Registry in `src/i18n/index.ts` exporting supported locales (`code`, `nativeName`, `translations`) and a React context/hook (`useI18n`).
  - Adding a new language in the future requires only creating `src/i18n/locales/<code>.json` and registering it in `src/i18n/index.ts` (and adding tray labels in `src-tauri/src/i18n.rs`).
- **Backend (`src-tauri/src/i18n.rs`)**:
  - Localized strings for System Tray menu items and native labels matching the user's selected language (`en`, `nl`, `fr`, `de`, with English fallback).
  - Changing the language in Settings immediately rebuilds the System Tray menu in the new language.

## Directory Structure

```text
HA-desktop/
|-- AGENTS.md
|-- README.md
|-- package.json
|-- tsconfig.json
|-- vite.config.ts
|-- index.html
|-- builds/                     # Output directory for collected .exe and .msi installers (gitignored)
|-- scripts/
|   `-- collect-builds.mjs      # Copies/moves built NSIS & MSI installers to builds/
|-- src/
|   |-- main.tsx
|   |-- App.tsx                 # Routes between main splash/failover view and settings view
|   |-- styles.css
|   |-- types/
|   |   `-- config.ts           # Shared TypeScript types matching Rust structs
|   |-- lib/
|   |   `-- tauri.ts            # Typed Tauri invoke/event wrappers
|   |-- i18n/
|   |   |-- index.ts
|   |   `-- locales/
|   |       |-- en.json
|   |       |-- nl.json
|   |       |-- fr.json
|   |       `-- de.json
|   `-- components/
|       |-- ConnectingView.tsx  # Startup / failover / no-connection view
|       |-- SettingsView.tsx    # Settings window layout
|       |-- ConnectionList.tsx  # Drag-and-drop + button-reorderable profile list
|       |-- ConnectionModal.tsx # Add / edit connection form
|       |-- GeneralSettings.tsx # Language, timeout, reconnect, tray, autostart, TLS
|       `-- AboutSettings.tsx   # Version, active connection, GitHub link
`-- src-tauri/
    |-- Cargo.toml
    |-- build.rs
    |-- tauri.conf.json
    |-- capabilities/
    |   `-- default.json
    |-- icons/
    `-- src/
        |-- main.rs
        |-- lib.rs              # Tauri builder, plugins, commands, event setup
        |-- config.rs           # AppConfig & ConnectionProfile structs, load/save
        |-- connection.rs       # Ordered failover probing, single test, active state
        |-- monitor.rs          # Background network / auto-reconnect task
        |-- tray.rs             # Localized system tray builder and menu handlers
        |-- windows.rs          # Main and Settings window management & navigation
        `-- i18n.rs             # Backend localized strings for tray and native UI
```

## Tauri Commands Contract (Rust <-> Frontend)

- `get_config() -> AppConfig`
- `save_config(config: AppConfig) -> Result<(), String>`
- `get_connection_status() -> ConnectionStatus`
- `probe_single_connection(url: String, timeout_ms: u64, allow_invalid_certs: bool) -> ProbeResult`
- `connect_auto() -> Result<ConnectionStatus, String>`
- `connect_to_profile(profile_id: String) -> Result<ConnectionStatus, String>`
- `open_settings_window() -> Result<(), String>`
- `get_autostart_enabled() -> Result<bool, String>`
- `set_autostart_enabled(enabled: bool) -> Result<(), String>`
- `get_app_version() -> String`

### Tauri Events (Rust -> Frontend)

- `connection-probe-progress`: `{ profileId, name, url, state: "checking" | "reachable" | "unreachable", latencyMs?, error? }`
- `connection-status-changed`: `ConnectionStatus`
- `config-updated`: `AppConfig`

## Verification Checklist

Before considering the implementation complete:

1. Verify no em-dashes (`\u2014`) or en-dashes (`\u2013`) exist in any file in the repository.
2. Run frontend type-check, lint, format check (`vp check`), unit tests (`vp test`), and production build (`vp build`).
3. Run Rust verification (`cargo check` and `cargo test` in `src-tauri/`).
4. Verify `package.json` contains `tauri:dev` and `tauri:build` scripts and that `scripts/collect-builds.mjs` handles both NSIS `.exe` and `.msi` outputs into `builds/`.
5. Initialize Git repository with `.gitignore` (ignoring `node_modules/`, `dist/`, `src-tauri/target/`, `builds/`) and configure remote `origin` to `https://github.com/pverhaert/ha-desktop`.
