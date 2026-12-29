# Nice-to-Have Features

This document lists potential future enhancements for **HA Desktop**. These ideas are not required for the core release, but can be prioritized later to make the Windows desktop experience even richer.

## Connectivity and Networking

1. **Wi-Fi SSID and Network-Aware Auto-Switching**
   Automatically trigger connection re-evaluation whenever Windows changes network interfaces or Wi-Fi SSIDs (using Windows network change notifications), instead of waiting for the next polling interval.

2. **Per-Connection Custom HTTP Headers and Proxy Settings**
   Allow attaching custom headers (such as Cloudflare Access service tokens `CF-Access-Client-Id` / `CF-Access-Client-Secret`) or per-profile HTTP/SOCKS proxy settings.

3. **Wake-on-LAN (WoL) Support**
   Optional button or automatic magic packet broadcast to wake a sleeping local server or companion device before attempting to connect.

4. **Connection Health History and Latency Graph**
   Display recent failover events, uptime percentage, and response latency trends per connection profile inside the Settings window.

5. **Import and Export Settings**
   Export connection profiles and preferences to a JSON file (and import them on another Windows PC) for quick multi-machine setup.

## Windows Desktop Integration

6. **Native Windows Toast Notifications**
   Forward Home Assistant persistent notifications or companion events to native Windows 11 toast notifications with action buttons.

7. **Windows PC Companion Sensors (Optional)**
   Optionally report desktop state back to Home Assistant via webhook or MQTT (active/idle status, screen lock state, battery level, mic/camera in use) for desk lighting and presence automations.

8. **Global Hotkeys (System-Wide)**
   Configurable global Windows shortcuts (for example, `Ctrl+Alt+H` to show/hide HA Desktop from any application, or quick-trigger Home Assistant scenes/scripts).

9. **Windows Jump List Quick Actions**
   Right-click the HA Desktop taskbar icon to jump directly to favorite Home Assistant dashboards (e.g., Energy, Security, Cameras, Lights).

10. **Always-on-Top / Compact Mini-Dashboard Mode**
    A frameless, pinned mini-window mode to keep a compact Home Assistant dashboard or camera feed visible in a corner of the screen.

11. **Auto-Updater (GitHub Releases)** _(Implemented)_
    Integrated `tauri-plugin-updater` with GitHub Releases (`latest.json`), startup and manual update checks (Help menu and Settings -> About), one-click download/install with progress bar, and `.github/workflows/release.yml`.

## Home Assistant User Experience

12. **Multiple Home Assistant Instances / Workspaces**
    Support switching between completely separate Home Assistant installations (for example, Home, Office, and Vacation Home), each with its own failover URL list and isolated session cookies.

13. **Custom Start Dashboard per Connection**
    Configure a default Lovelace dashboard path (such as `/lovelace/desktop` or `/energy`) to open automatically on launch.

14. **Quick Search / Command Palette Overlay**
    A fast keyboard-driven launcher (`Ctrl+K`) to switch connections, jump to dashboards, toggle fullscreen, or trigger Home Assistant quick actions.

15. **Per-Window Zoom Persistence**
    Remember the user's preferred zoom level (`Ctrl+=` / `Ctrl+-`) across restarts in `config.json`.

16. **Custom User CSS / Theme Overrides**
    Allow power users to inject optional custom CSS (such as hiding the Home Assistant sidebar on compact monitors or tweaking scrollbars).

## Security and Diagnostics

17. **Optional PIN or Windows Hello Lock**
    Require Windows Hello or a quick PIN when restoring HA Desktop from the tray on shared computers.

18. **Built-in Diagnostics and Log Viewer**
    A Diagnostics tab in Settings showing recent Rust probe logs, WebView2 version, active TLS details, and a "Copy Diagnostic Report" button for troubleshooting GitHub issues.
