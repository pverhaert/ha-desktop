# HA Desktop

A lightweight Windows desktop application for [Home Assistant](https://www.home-assistant.io/) built with Tauri v2, Rust, React 19, TypeScript, and Vite+.

HA Desktop wraps your Home Assistant instance in a native Windows app with automatic ordered connection failover, background network monitoring, system tray integration, and multi-language support.

Repository: https://github.com/pverhaert/ha-desktop

## Features

- **Ordered Connection Failover**: Configure multiple Home Assistant URLs in priority order (for example: local IP `http://192.168.1.50:8123`, mDNS `http://homeassistant.local:8123`, and an external reverse proxy or Cloudflare Access URL `https://ha.example.com`). On startup, HA Desktop probes each enabled connection in order and opens the first reachable instance.
- **Auto-Reconnect and Network Monitoring**: A background task in Rust periodically checks the active connection. If connectivity drops, it automatically fails over to the next reachable profile. When `Prefer higher-priority connection` is enabled, HA Desktop also switches back to a higher-priority local URL as soon as it becomes reachable again.
- **Direct Webview Navigation**: Home Assistant loads directly in the main Tauri webview (not inside an `<iframe>`), keeping cookies, authentication flows, WebSockets, and reverse proxies like Cloudflare Access working reliably.
- **Multi-Language Support**: Ships with English (`en`), Dutch (`nl`), French (`fr`), and German (`de`) for both the Settings UI and the native Windows System Tray menu, with an extensible i18n architecture for adding new languages.
- **Native Windows System Tray**:
  - Dynamic tooltip displaying `HA Desktop` and the active connection name.
  - Localized context menu with Show/Hide Window, active connection status, Switch Connection submenu (Auto failover plus each enabled profile), Re-check Connections, Settings, and Quit.
  - Left-click to restore and focus the main window, plus optional minimize-to-tray on close.
- **Windows Desktop Integration**:
  - **Autostart**: Optional launch on Windows startup via `tauri-plugin-autostart`.
  - **Window State Persistence**: Remembers window size, position, and maximized state via `tauri-plugin-window-state`.
  - **Single Instance**: Launching a second instance restores and focuses the existing window via `tauri-plugin-single-instance`.
- **Flexible Connection Management**: Add, edit, delete, enable/disable, drag-and-drop reorder (or use Up/Down buttons), and test individual connections with live reachability status and latency. Includes an option to allow self-signed TLS certificates for local HTTPS setups.

## Prerequisites

To develop or build HA Desktop on Windows, install the following tools:

- **Node.js** (v20 LTS or newer) and **npm**
- **Rust** toolchain (`rustup`, `cargo`, `rustc` - edition 2021)
- **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11 and modern Windows 10; otherwise install from Microsoft)
- **Microsoft C++ Build Tools** (Visual Studio Build Tools with the "Desktop development with C++" workload, required by Rust and Tauri on Windows)

## Development

1. Clone the repository and install dependencies:

   ```bash
   git clone https://github.com/pverhaert/ha-desktop.git
   cd ha-desktop
   npm install
   ```

2. Start the desktop application in development mode:

   ```bash
   npm run tauri:dev
   ```

   This starts the Vite+ frontend dev server on port `4589` (`strictPort: true`) and launches the Tauri desktop window.

3. Useful frontend and verification scripts:

   ```bash
   # Run frontend type-checking, linting, and formatting checks (Vite+)
   npm run check

   # Run frontend unit tests
   npm run test

   # Build the frontend bundle only
   npm run build

   # Run the Vite+ dev server standalone on port 4589
   npm run dev
   ```

   For Rust backend checks, run from the `src-tauri/` directory:

   ```bash
   cargo check
   cargo test
   ```

## Building Windows Installers

Run the production build script from the project root:

```bash
npm run tauri:build
```

This runs `tauri build` to compile both Windows installer formats and then executes `scripts/collect-builds.mjs` to collect the generated installers into the `builds/` directory at the project root:

- **NSIS installer**: `builds/*.exe`
- **MSI installer**: `builds/*.msi`

## Keyboard Shortcuts

The main window registers the following shortcuts (even while viewing a remote Home Assistant instance):

| Shortcut       | Action                                         |
| -------------- | ---------------------------------------------- |
| `Ctrl+,`       | Open (or focus) the Settings window            |
| `Ctrl+Shift+R` | Re-run ordered connection failover immediately |

## Adding a New Language

HA Desktop uses a simple JSON-based i18n setup for the React frontend and a matching lookup table in Rust for the Windows System Tray menu. To add a new language (for example, Spanish `es`):

1. **Create a frontend locale file**:
   Copy `src/i18n/locales/en.json` to `src/i18n/locales/es.json` and translate all string values (keeping all keys intact).

2. **Register the locale in `src/i18n/index.ts`**:
   Import the new JSON file and add an entry to the supported locales registry with its ISO `code`, `nativeName` (for example, `"Espanol"`), and `translations`.

3. **Add System Tray translations in `src-tauri/src/i18n.rs`**:
   Add a new match arm for the language code (`"es"`) returning the localized tray menu labels (`show_window`, `hide_window`, `active_connection`, `switch_connection`, `auto_failover`, `recheck_connections`, `settings`, `quit`, and related status strings). Any unknown language code automatically falls back to English.

4. **Verify**:
   Run `npm run check`, `npm run test`, and `cargo test` (in `src-tauri/`), then switch to the new language in Settings to confirm both the UI and the System Tray menu update immediately.

## Architecture Overview

### Why Direct Webview Navigation Instead of an Iframe

Home Assistant relies heavily on first-party cookies, OAuth/login redirects, WebSocket connections, and third-party reverse proxies such as Cloudflare Access. Wrapping Home Assistant inside an `<iframe>` causes frequent breakage due to `X-Frame-Options`, `Content-Security-Policy` (`frame-ancestors`), and `SameSite` cookie restrictions.

Instead, HA Desktop navigates the `main` Tauri webview directly to the selected Home Assistant URL. App-level controls remain accessible at any time via the System Tray, keyboard shortcuts, and a dedicated Settings window.

### Rust HTTP Probing

Connection probing is performed in Rust (`src-tauri/src/connection.rs`) using `reqwest` rather than browser `fetch()`:

- **No CORS restrictions**: Probes work against any local IP, mDNS hostname, or external domain regardless of CORS headers.
- **Configurable timeouts and TLS handling**: Respects the user's timeout setting (default `3000` ms) and optional self-signed certificate acceptance.
- **Auth-aware reachability**: Any HTTP status response (2xx, 3xx, 401, 403, etc.) is treated as reachable so instances behind Home Assistant login screens or Cloudflare Access gates are detected accurately. Network errors, DNS failures, refused connections, TLS errors, and timeouts immediately fail over to the next profile.
- **Live progress events**: Rust emits `connection-probe-progress` events to the frontend so the startup screen displays which profile is currently being checked.

### Multi-Window Design

- **Main Window (`main`)**:
  - Starts on the local app URL (`/`) showing a connection-probing view (or an onboarding view if no connections are configured yet).
  - Navigates directly to the first reachable Home Assistant URL once probing succeeds.
  - Displays per-connection error details with **Retry** and **Open Settings** actions if all enabled profiles fail.
- **Settings Window (`settings`)**:
  - A separate single-instance Tauri webview window serving `/?view=settings`.
  - Accessible at any time from the System Tray, `Ctrl+,`, or the main window fallback screen without disrupting the main Home Assistant session.
  - Organized into **Connections**, **General**, and **About** sections, persisting configuration as JSON (`config.json`) in the Tauri app config directory.

## Auto-Updater (GitHub Releases)

HA Desktop includes built-in update checks via `tauri-plugin-updater` pointing to `https://github.com/pverhaert/ha-desktop/releases/latest/download/latest.json`.

To enable signed automatic updates for your releases:

1. Generate a Tauri updater signing keypair once:
   ```bash
   npx tauri signer generate -w ~/.tauri/ha-desktop.key
   ```
2. Copy the contents of `~/.tauri/ha-desktop.key.pub` into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.
3. Add two repository secrets in GitHub Settings -> Secrets and variables -> Actions:
   - `TAURI_SIGNING_PRIVATE_KEY`: contents of `~/.tauri/ha-desktop.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: password you chose when generating the key (leave empty if none)
4. Push a version tag (for example `git tag v0.2.0 && git push origin v0.2.0`) to trigger `.github/workflows/release.yml`, which builds the signed Windows NSIS/MSI installers and publishes `latest.json` to GitHub Releases.
