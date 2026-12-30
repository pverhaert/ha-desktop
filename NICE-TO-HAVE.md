# Nice-to-Have Features

This document tracks potential future enhancements for **HA Desktop**. These ideas are optional additions beyond the core release and can be prioritized for upcoming versions.

## Overview

| Status |  #  | Feature                                                                                                           | Category     | Difficulty | Impact |
| :----: | :-: | :---------------------------------------------------------------------------------------------------------------- | :----------- | :--------: | :----: |
|  [x]   |  1  | [Wi-Fi SSID and Network-Aware Auto-Switching](#1-wi-fi-ssid-and-network-aware-auto-switching)                     | Connectivity |   Medium   |  High  |
|  [ ]   |  2  | [Per-Connection Custom HTTP Headers and Proxy Settings](#2-per-connection-custom-http-headers-and-proxy-settings) | Connectivity |   Medium   |  High  |
|  [x]   |  3  | [Wake-on-LAN (WoL) Support](#3-wake-on-lan-wol-support)                                                           | Connectivity |    Low     |  Low   |
|  [ ]   |  4  | [Connection Health History and Latency Graph](#4-connection-health-history-and-latency-graph)                     | Connectivity |   Medium   | Medium |
|  [x]   |  5  | [Import and Export Settings](#5-import-and-export-settings)                                                       | Connectivity |    Low     | Medium |
|  [ ]   |  6  | [Native Windows Toast Notifications](#6-native-windows-toast-notifications)                                       | Windows      |    High    |  High  |
|  [ ]   |  7  | [Windows PC Companion Sensors (Optional)](#7-windows-pc-companion-sensors-optional)                               | Windows      |    High    |  High  |
|  [x]   |  8  | [Global Hotkeys (System-Wide)](#8-global-hotkeys-system-wide)                                                     | Windows      |    Low     | Medium |
|  [ ]   |  9  | [Windows Jump List Quick Actions](#9-windows-jump-list-quick-actions)                                             | Windows      |   Medium   | Medium |
|  [x]   | 10  | [Always-on-Top / Compact Mini-Dashboard Mode](#10-always-on-top--compact-mini-dashboard-mode)                     | Windows      |    Low     | Medium |
|  [x]   | 11  | [Auto-Updater (GitHub Releases)](#11-auto-updater-github-releases)                                                | Windows      |   Medium   |  High  |
|  [ ]   | 12  | [Multiple Home Assistant Instances / Workspaces](#12-multiple-home-assistant-instances--workspaces)               | UX           |    High    | Medium |
|  [x]   | 13  | [Custom Start Dashboard per Connection](#13-custom-start-dashboard-per-connection)                                | UX           |    Low     | Medium |
|  [ ]   | 14  | [Quick Search / Command Palette Overlay](#14-quick-search--command-palette-overlay)                               | UX           |   Medium   | Medium |
|  [x]   | 15  | [Per-Window Zoom Persistence](#15-per-window-zoom-persistence)                                                    | UX           |    Low     |  Low   |
|  [x]   | 16  | [Custom User CSS / Theme Overrides](#16-custom-user-css--theme-overrides)                                         | UX           |    Low     |  Low   |
|  [ ]   | 17  | [Optional PIN or Windows Hello Lock](#17-optional-pin-or-windows-hello-lock)                                      | Security     |    High    | Medium |
|  [x]   | 18  | [Built-in Diagnostics and Log Viewer](#18-built-in-diagnostics-and-log-viewer)                                    | Diagnostics  |    Low     | Medium |

---

## Detailed Feature Descriptions

### 1. Wi-Fi SSID and Network-Aware Auto-Switching

- **Category**: Connectivity | **Difficulty**: Medium | **Impact**: High
- **Description**: Listen to Windows network interface and Wi-Fi SSID change events (via Win32 `NotifyIpInterfaceChange` or WlanAPI) so HA Desktop immediately re-evaluates connection priority when you switch from home Wi-Fi to a mobile hotspot, VPN, or office network instead of waiting for the next background polling interval.
- **User Benefit**: Instant failover when leaving home and instant switch back to your fast local IP the moment you reconnect to your home network.

### 2. Per-Connection Custom HTTP Headers and Proxy Settings

- **Category**: Connectivity | **Difficulty**: Medium | **Impact**: High
- **Description**: Allow attaching custom HTTP headers (such as Cloudflare Access service tokens `CF-Access-Client-Id` and `CF-Access-Client-Secret`, or reverse-proxy auth headers) and optional per-profile HTTP/SOCKS proxy configuration for both reachability probes and webview requests.
- **User Benefit**: Seamless zero-click access through corporate firewalls, VPNs, and Cloudflare Access Zero Trust policies without repeated login prompts.

### 3. Wake-on-LAN (WoL) Support

- **Category**: Connectivity | **Difficulty**: Low | **Impact**: Low
- **Description**: Add an optional MAC address and broadcast IP field to connection profiles so users can send a Wake-on-LAN magic packet manually from the tray/menu or automatically before probing a sleeping local host.
- **User Benefit**: Convenient for setups where a secondary dashboard server or NAS sleeps when unused.

### 4. Connection Health History and Latency Graph

- **Category**: Connectivity | **Difficulty**: Medium | **Impact**: Medium
- **Description**: Store recent probe outcomes (timestamp, latency in ms, success/failure, failover switches) in memory or a lightweight local log and render a clean latency chart and event timeline in Settings.
- **User Benefit**: Makes it easy to spot flaky Wi-Fi, slow DNS resolution on `homeassistant.local`, or unstable external tunnels.

### 5. Import and Export Settings

- **Category**: Connectivity | **Difficulty**: Low | **Impact**: Medium
- **Description**: Add Export JSON and Import JSON buttons in Settings so users can back up their connection profiles and preferences or copy their setup across multiple Windows PCs.
- **User Benefit**: Eliminates manual re-entry when setting up HA Desktop on a laptop, desktop, and work machine.

### 6. Native Windows Toast Notifications

- **Category**: Windows | **Difficulty**: High | **Impact**: High
- **Description**: Subscribe to Home Assistant WebSocket events (or companion push notifications) and surface alerts as native Windows 11 toast notifications with optional quick-action buttons and click-to-open navigation.
- **User Benefit**: Receive doorbell, alarm, or automation alerts directly in the Windows Action Center even when HA Desktop is minimized to the System Tray.

### 7. Windows PC Companion Sensors (Optional)

- **Category**: Windows | **Difficulty**: High | **Impact**: High
- **Description**: Optionally report local Windows PC state to Home Assistant via webhook or MQTT, such as active/idle status, screen locked state, battery percentage, charging status, and microphone/camera in-use flags.
- **User Benefit**: Enables powerful desk automations (for example, turning on a studio light when a webcam turns on, or turning off office lights when Windows locks).

### 8. Global Hotkeys (System-Wide)

- **Category**: Windows | **Difficulty**: Low | **Impact**: Medium
- **Description**: Integrate `tauri-plugin-global-shortcut` so users can define system-wide Windows hotkeys (for example, `Ctrl+Alt+H` to show/hide HA Desktop from any application, or custom hotkeys to trigger Home Assistant scripts or scenes).
- **User Benefit**: One-keystroke access to Home Assistant while working in any other Windows app.

### 9. Windows Jump List Quick Actions

- **Category**: Windows | **Difficulty**: Medium | **Impact**: Medium
- **Description**: Populate the Windows taskbar right-click Jump List with pinned Home Assistant dashboard paths (such as Energy, Security, Cameras, or Lights) configured by the user.
- **User Benefit**: Jump straight to a specific dashboard directly from the Windows taskbar.

### 10. Always-on-Top / Compact Mini-Dashboard Mode

- **Category**: Windows | **Difficulty**: Low | **Impact**: Medium
- **Description**: Add a toggle in the View menu (and shortcut) for Always-on-Top and a compact frameless mini-window mode that remembers its own size and screen corner.
- **User Benefit**: Keep a live camera feed, energy monitor, or media controller visible in the corner of the screen while working.

### 11. Auto-Updater (GitHub Releases) (Implemented)

- **Category**: Windows | **Difficulty**: Medium | **Impact**: High
- **Description**: Integrated `tauri-plugin-updater` wired to GitHub Releases (`latest.json`), with startup and manual update checks (Help menu and Settings -> About), one-click download and install with progress bar, an optional auto-install switch, and `.github/workflows/release.yml`.
- **User Benefit**: Keeps all Windows installations up to date effortlessly without manual installer downloads.

### 12. Multiple Home Assistant Instances / Workspaces

- **Category**: UX | **Difficulty**: High | **Impact**: Medium
- **Description**: Support completely separate Home Assistant workspaces (for example, Home, Office, and Vacation Home), each with its own ordered failover URL list and isolated WebView2 user-data profile so login sessions do not conflict.
- **User Benefit**: Manage multiple properties or client installations cleanly from a single desktop app.

### 13. Custom Start Dashboard per Connection

- **Category**: UX | **Difficulty**: Low | **Impact**: Medium
- **Description**: Allow specifying an optional default Lovelace path per profile or globally (such as `/lovelace/desktop` or `/energy`) that HA Desktop opens automatically after connecting.
- **User Benefit**: Open a desktop-optimized dashboard on Windows while keeping your mobile default dashboard unchanged on your phone.

### 14. Quick Search / Command Palette Overlay

- **Category**: UX | **Difficulty**: Medium | **Impact**: Medium
- **Description**: Add a keyboard-driven command palette (`Ctrl+K`) to quickly switch connection profiles, open Settings, toggle fullscreen, reload, or jump to saved Home Assistant paths.
- **User Benefit**: Faster keyboard-first navigation across app actions and dashboards.

### 15. Per-Window Zoom Persistence

- **Category**: UX | **Difficulty**: Low | **Impact**: Low
- **Description**: Save the user's selected zoom percentage (`Ctrl+=` / `Ctrl+-` / `Ctrl+0`) in `config.json` and restore it automatically on launch.
- **User Benefit**: Ideal for high-DPI monitors or wall-mounted screens where a 90% or 110% zoom fits more dashboard cards cleanly.

### 16. Custom User CSS / Theme Overrides

- **Category**: UX | **Difficulty**: Low | **Impact**: Low
- **Description**: Provide an optional custom CSS field or file loader injected into the Home Assistant webview to tweak scrollbars, spacing, or hide UI elements on compact screens.
- **User Benefit**: Lets power users tailor the Home Assistant web interface specifically for desktop viewing.

### 17. Optional PIN or Windows Hello Lock

- **Category**: Security | **Difficulty**: High | **Impact**: Medium
- **Description**: Optionally require Windows Hello biometric/PIN verification or a local app PIN before restoring HA Desktop from the System Tray or opening Settings.
- **User Benefit**: Protects alarm panels, locks, and cameras on shared family or office Windows PCs.

### 18. Built-in Diagnostics and Log Viewer

- **Category**: Diagnostics | **Difficulty**: Low | **Impact**: Medium
- **Description**: Add a Diagnostics tab in Settings displaying recent Rust connection probe logs, WebView2 runtime version, active TLS status, config path, and a "Copy Diagnostic Report" button (with sensitive URLs optionally redacted).
- **User Benefit**: Speeds up troubleshooting network, proxy, or certificate issues and makes bug reports much clearer.
