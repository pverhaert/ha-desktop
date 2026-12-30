import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import {
  DEFAULT_APP_CONFIG,
  type AppConfig,
  type ConnectionProbeProgress,
  type ConnectionStatus,
  type DiagnosticsInfo,
  type ProbeResult,
  type UpdateCheckResult,
  type UpdateDownloadProgress,
} from "../types/config";

const FALLBACK_STORAGE_KEY = "ha-desktop-fallback-config";
const FALLBACK_AUTOSTART_KEY = "ha-desktop-fallback-autostart";

function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" && ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

function readFallbackConfig(): AppConfig {
  try {
    const raw = window.localStorage.getItem(FALLBACK_STORAGE_KEY);
    if (!raw) {
      return { ...DEFAULT_APP_CONFIG };
    }
    const parsed = JSON.parse(raw) as Partial<AppConfig>;
    return {
      ...DEFAULT_APP_CONFIG,
      ...parsed,
      connections: Array.isArray(parsed.connections) ? parsed.connections : [],
    };
  } catch {
    return { ...DEFAULT_APP_CONFIG };
  }
}

function writeFallbackConfig(config: AppConfig): void {
  try {
    window.localStorage.setItem(FALLBACK_STORAGE_KEY, JSON.stringify(config));
  } catch {
    // Ignore storage quota errors in browser preview mode.
  }
}

export async function getConfig(): Promise<AppConfig> {
  if (!isTauriRuntime()) {
    return readFallbackConfig();
  }
  return invoke<AppConfig>("get_config");
}

export async function saveConfig(config: AppConfig): Promise<void> {
  if (!isTauriRuntime()) {
    writeFallbackConfig(config);
    return;
  }
  await invoke<void>("save_config", { config });
}

export async function getConnectionStatus(): Promise<ConnectionStatus> {
  if (!isTauriRuntime()) {
    const config = readFallbackConfig();
    const firstEnabled = config.connections.find((item) => item.enabled) ?? null;
    if (!firstEnabled) {
      return {
        state: "idle",
        activeProfileId: null,
        activeProfileName: null,
        activeUrl: null,
        lastCheckedAt: null,
        lastError: null,
      };
    }
    return {
      state: "failed",
      activeProfileId: null,
      activeProfileName: null,
      activeUrl: null,
      lastCheckedAt: Date.now(),
      lastError: "Preview mode: Tauri backend is not running.",
    };
  }
  return invoke<ConnectionStatus>("get_connection_status");
}

export async function probeSingleConnection(
  url: string,
  timeoutMs: number,
  allowInvalidCerts: boolean,
): Promise<ProbeResult> {
  if (!isTauriRuntime()) {
    return {
      reachable: false,
      statusCode: null,
      latencyMs: null,
      error: "Preview mode: HTTP probing requires the Tauri desktop backend.",
    };
  }
  return invoke<ProbeResult>("probe_single_connection", {
    url,
    timeoutMs,
    allowInvalidCerts,
  });
}

export async function connectAuto(): Promise<ConnectionStatus> {
  if (!isTauriRuntime()) {
    const config = readFallbackConfig();
    const enabled = config.connections.filter((item) => item.enabled);
    if (enabled.length === 0) {
      return {
        state: "idle",
        activeProfileId: null,
        activeProfileName: null,
        activeUrl: null,
        lastCheckedAt: Date.now(),
        lastError: null,
      };
    }
    return {
      state: "failed",
      activeProfileId: null,
      activeProfileName: null,
      activeUrl: null,
      lastCheckedAt: Date.now(),
      lastError: "Preview mode: automatic failover requires the Tauri desktop backend.",
    };
  }
  return invoke<ConnectionStatus>("connect_auto");
}

export async function connectToProfile(profileId: string): Promise<ConnectionStatus> {
  if (!isTauriRuntime()) {
    const config = readFallbackConfig();
    const profile = config.connections.find((item) => item.id === profileId) ?? null;
    return {
      state: profile ? "connected" : "failed",
      activeProfileId: profile?.id ?? null,
      activeProfileName: profile?.name ?? null,
      activeUrl: profile?.url ?? null,
      lastCheckedAt: Date.now(),
      lastError: profile ? null : "Connection profile not found.",
    };
  }
  return invoke<ConnectionStatus>("connect_to_profile", { profileId });
}

export async function openSettingsWindow(): Promise<void> {
  if (!isTauriRuntime()) {
    const url = new URL(window.location.href);
    url.searchParams.set("view", "settings");
    window.location.href = url.toString();
    return;
  }
  await invoke<void>("open_settings_window");
}

export async function dismissTrayNotice(dontShowAgain: boolean): Promise<void> {
  if (!isTauriRuntime()) {
    if (dontShowAgain) {
      const cfg = readFallbackConfig();
      writeFallbackConfig({ ...cfg, showTrayCloseNotice: false });
    }
    window.close();
    return;
  }
  await invoke<void>("dismiss_tray_notice", { dontShowAgain });
}

export async function getAutostartEnabled(): Promise<boolean> {
  if (!isTauriRuntime()) {
    return window.localStorage.getItem(FALLBACK_AUTOSTART_KEY) === "true";
  }
  return invoke<boolean>("get_autostart_enabled");
}

export async function setAutostartEnabled(enabled: boolean): Promise<void> {
  if (!isTauriRuntime()) {
    window.localStorage.setItem(FALLBACK_AUTOSTART_KEY, String(enabled));
    return;
  }
  await invoke<void>("set_autostart_enabled", { enabled });
}

export async function getAppVersion(): Promise<string> {
  if (!isTauriRuntime()) {
    return "0.3.0";
  }
  return invoke<string>("get_app_version");
}

export async function checkForUpdates(): Promise<UpdateCheckResult> {
  if (!isTauriRuntime()) {
    return {
      status: "not_configured",
      currentVersion: "0.3.0",
    };
  }
  return invoke<UpdateCheckResult>("check_for_updates");
}

export async function installUpdate(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke<void>("install_update");
}

export async function sendWol(macAddress: string, broadcastAddr?: string | null): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke<void>("send_wol", {
    macAddress,
    broadcastAddr: broadcastAddr || null,
  });
}

export async function getDiagnostics(): Promise<DiagnosticsInfo> {
  if (!isTauriRuntime()) {
    return {
      appVersion: "0.3.0",
      os: "windows",
      arch: "x86_64",
      configPath: "localStorage (preview mode)",
      connectionStatus: await getConnectionStatus(),
      logs: [],
    };
  }
  return invoke<DiagnosticsInfo>("get_diagnostics");
}

export async function clearDiagnosticsLogs(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke<void>("clear_diagnostics_logs");
}

export async function onUpdateDownloadProgress(
  handler: (payload: UpdateDownloadProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<UpdateDownloadProgress>("update-download-progress", (event) => {
    handler(event.payload);
  });
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  await openUrl(url);
}

export async function onConnectionProbeProgress(
  handler: (payload: ConnectionProbeProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<ConnectionProbeProgress>("connection-probe-progress", (event) => {
    handler(event.payload);
  });
}

export async function onConnectionStatusChanged(
  handler: (payload: ConnectionStatus) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<ConnectionStatus>("connection-status-changed", (event) => {
    handler(event.payload);
  });
}

export async function onConfigUpdated(handler: (payload: AppConfig) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<AppConfig>("config-updated", (event) => {
    handler(event.payload);
  });
}
