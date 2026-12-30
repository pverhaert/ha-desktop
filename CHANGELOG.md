# Changelog

All notable changes to **HA Desktop** are documented in this file.

## [Unreleased]

## [0.3.0] - 2026-12-30

- [feat] Added automatic network-change detection (Wi-Fi, Ethernet, VPN) for faster connection failover.
- [feat] Added connection presets (Local IP 80/8123, `homeassistant.local`, DuckDNS, Nabu Casa, Cloudflare, Tailscale) and optional per-connection timeout overrides.
- [feat] Added smart connection error hints and automatic port 80/8123 and HTTP/HTTPS URL suggestions when a test fails.
- [feat] Added a dedicated Shortcuts tab in Settings to customize or reset all app shortcuts and the global show/hide hotkey, with live menu updates.
- [feat] Added Always on Top, Compact Mini Mode, Wake-on-LAN (WoL), Custom Start Dashboard paths, zoom persistence, Custom User CSS, Import/Export Settings, and a Diagnostics & Log Viewer tab.
- [feat] Added `Esc` key support to exit fullscreen and return to the previous view.
- [fix] Fixed Windows desktop and Start Menu shortcut icons rendering blank white.
- [fix] Fixed keyboard shortcuts (including AZERTY and numeric keypad zoom) and immediate visual zoom updates.
- [fix] Fixed self-signed / DuckDNS TLS certificate handling in WebView2 and made Settings modals scrollable on smaller windows.

## [0.2.0] - 2026-12-29

- [feat] Added app version display in the Help menu and Settings header, plus an automatic update install toggle.
- [i18n] Added Spanish, Italian, Portuguese, Polish, Swedish, and Danish languages (10 languages total).
- [fix] Fixed external links inside Home Assistant to open in the default Windows browser.
- [fix] Fixed camera and video fullscreen using stable in-app viewport fullscreen.
- [fix] Fixed update-check status visibility and tray notice dialog theming.

## [0.1.0] - 2026-12-29

- [feat] Initial Windows desktop release for Home Assistant with ordered multi-URL failover (local IP, mDNS, external URLs).
- [feat] Added native Windows menu bar, System Tray integration with close-to-tray notice, Log Out / Switch User, Start with Windows, window state persistence, and single-instance support.
- [feat] Added built-in Auto-Updater via GitHub Releases and multi-language support (English, Dutch, French, German).
