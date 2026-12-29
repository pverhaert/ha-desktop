export interface ConnectionProfile {
  id: string;
  name: string;
  url: string;
  enabled: boolean;
}

export interface AppConfig {
  connections: ConnectionProfile[];
  language: string;
  timeoutMs: number;
  autoReconnect: boolean;
  reconnectIntervalSec: number;
  preferHigherPriority: boolean;
  minimizeToTray: boolean;
  showTrayCloseNotice: boolean;
  autoCheckUpdates: boolean;
  autoInstallUpdates: boolean;
  allowInvalidCerts: boolean;
}

export interface ProbeResult {
  reachable: boolean;
  statusCode?: number | null;
  latencyMs?: number | null;
  error?: string | null;
}

export type ProbeProgressState = "checking" | "reachable" | "unreachable";

export interface ConnectionProbeProgress {
  profileId: string;
  name: string;
  url: string;
  state: ProbeProgressState;
  latencyMs?: number | null;
  error?: string | null;
}

export type ConnectionState = "idle" | "connecting" | "connected" | "failed";

export interface ConnectionStatus {
  state: ConnectionState;
  activeProfileId: string | null;
  activeProfileName: string | null;
  activeUrl: string | null;
  lastCheckedAt?: number | null;
  lastError?: string | null;
}

export interface UpdateCheckResult {
  status: "available" | "up_to_date" | "not_configured";
  currentVersion: string;
  version?: string | null;
  body?: string | null;
  date?: string | null;
}

export interface UpdateDownloadProgress {
  downloadedBytes: number;
  totalBytes?: number | null;
}

export const DEFAULT_APP_CONFIG: AppConfig = {
  connections: [],
  language: "en",
  timeoutMs: 3000,
  autoReconnect: true,
  reconnectIntervalSec: 60,
  preferHigherPriority: true,
  minimizeToTray: true,
  showTrayCloseNotice: true,
  autoCheckUpdates: true,
  autoInstallUpdates: false,
  allowInvalidCerts: false,
};
