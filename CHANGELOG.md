# Changelog

All notable changes to **HA Desktop** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Every entry is prefixed with a category label (`[feat]`, `[fix]`, `[i18n]`, `[docs]`, `[refactor]`, `[chore]`).

## [Unreleased]

## [0.2.0] - 2026-12-29

- [feat] Show the current application version next to "Check for Updates..." in the Help menu and as a badge in the Settings window header.
- [feat] Added an "Automatically install updates" switch in Settings (General and About tabs) to automatically download and install updates when detected.
- [i18n] Added 6 additional languages across both the Settings UI and native Windows menus/System Tray: Spanish (`es`), Italian (`it`), Portuguese (`pt`), Polish (`pl`), Swedish (`sv`), and Danish (`da`).
- [fix] Intercept external links (`target="_blank"`, cross-origin links, and `window.open`) inside Home Assistant including deep Shadow DOM via an initialization script and Rust `on_navigation` so links reliably open in the default Windows browser.
- [fix] Implemented in-app viewport fullscreen for HTML5 `requestFullscreen()` (camera streams and video players) across Home Assistant Shadow DOM (clearing `backdrop-filter`, `clip-path`, and `container-type` containing blocks and fitting nested media to `100vw x 100vh`), with `Esc` and a floating close button.
- [fix] Fixed update-check status styling and feedback in Settings so "Up to date" and other update results are always clearly visible with a timestamp.
- [fix] Fixed tray close notice dialog CSS variables so the dialog renders properly in light and dark themes.
- [docs] Added `CHANGELOG.md` and updated `AGENTS.md` to require labeled changelog entries for all changes.

## [0.1.0] - 2026-12-29

- [feat] Initial Windows desktop release built with Tauri v2, Rust, React 19, TypeScript, and Vite+ (dev server on port `4589`).
- [feat] Ordered multi-connection failover supporting local IP, `http://homeassistant.local:8123`, and external URLs (Cloudflare Access, Nabu Casa) with drag-and-drop and Up/Down priority controls and live latency testing.
- [feat] Direct native webview navigation to Home Assistant without an iframe wrapper for full auth, cookie, WebSocket, and Cloudflare Access compatibility.
- [feat] Background auto-reconnect monitoring with configurable interval and optional higher-priority connection preference.
- [i18n] Added multi-language support for English (`en`), Dutch (`nl`), French (`fr`), and German (`de`) in both frontend UI and native Windows menus/tray.
- [feat] Added native Windows menu bar (File, Connection, View, Help) with keyboard shortcuts (`Ctrl+,`, `Ctrl+Shift+R`, `Ctrl+Shift+L`, `F5`, `F11`, `Ctrl+Q`).
- [feat] Added Log Out / Switch User in both the File menu and System Tray to clear WebView2 session data and sign in as another user.
- [feat] Added Windows System Tray integration with active connection status, server switcher, minimize-to-tray on close, and a localized close-to-tray reminder dialog with a "Don't show this message again" checkbox.
- [feat] Integrated Start with Windows (`tauri-plugin-autostart`), window state persistence (`tauri-plugin-window-state`), and single-instance enforcement (`tauri-plugin-single-instance`).
- [feat] Integrated GitHub Releases Auto-Updater (`tauri-plugin-updater`) and `.github/workflows/release.yml` for signed Windows NSIS (`.exe`) and MSI (`.msi`) installers.
- [chore] Added `npm run tauri:build` build collector script (`scripts/collect-builds.mjs`) to copy `.exe` and `.msi` installers into `builds/`.
