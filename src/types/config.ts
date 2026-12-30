export interface ConnectionProfile {
  id: string;
  name: string;
  url: string;
  enabled: boolean;
  timeoutMs?: number | null;
  startPath?: string | null;
  wolMac?: string | null;
  wolBroadcast?: string | null;
  wolAutoWake?: boolean;
}

export interface ShortcutConfig {
  openSettings: string;
  recheckConnections: string;
  logout: string;
  reload: string;
  zoomIn: string;
  zoomOut: string;
  zoomReset: string;
  alwaysOnTop: string;
  miniMode: string;
  fullscreen: string;
  quit: string;
}

export const DEFAULT_SHORTCUTS: ShortcutConfig = {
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
  quit: "Ctrl+Q",
};

export interface AppConfig {
  connections: ConnectionProfile[];
  language: string;
  timeoutMs: number;
  autoReconnect: boolean;
  networkAwareSwitching: boolean;
  reconnectIntervalSec: number;
  preferHigherPriority: boolean;
  minimizeToTray: boolean;
  showTrayCloseNotice: boolean;
  autoCheckUpdates: boolean;
  autoInstallUpdates: boolean;
  allowInvalidCerts: boolean;
  alwaysOnTop: boolean;
  zoomPercent: number;
  globalToggleShortcut?: string | null;
  shortcuts: ShortcutConfig;
  customCss: string;
}

interface LogEntry {
  timestampMs: number;
  level: string;
  category: string;
  message: string;
}

export interface DiagnosticsInfo {
  appVersion: string;
  os: string;
  arch: string;
  configPath: string;
  connectionStatus: ConnectionStatus;
  logs: LogEntry[];
}

export interface ProbeResult {
  reachable: boolean;
  statusCode?: number | null;
  latencyMs?: number | null;
  error?: string | null;
  errorCode?: string | null;
  suggestedUrl?: string | null;
}

type ProbeProgressState = "checking" | "reachable" | "unreachable";

export interface ConnectionProbeProgress {
  profileId: string;
  name: string;
  url: string;
  state: ProbeProgressState;
  latencyMs?: number | null;
  error?: string | null;
}

type ConnectionState = "idle" | "connecting" | "connected" | "failed";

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
  networkAwareSwitching: true,
  reconnectIntervalSec: 60,
  preferHigherPriority: true,
  minimizeToTray: true,
  showTrayCloseNotice: true,
  autoCheckUpdates: true,
  autoInstallUpdates: false,
  allowInvalidCerts: false,
  alwaysOnTop: false,
  zoomPercent: 100,
  globalToggleShortcut: null,
  shortcuts: { ...DEFAULT_SHORTCUTS },
  customCss: "",
};
