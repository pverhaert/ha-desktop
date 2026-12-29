import { useCallback, useEffect, useRef, useState } from "react";
import { ConnectingView } from "./components/ConnectingView";
import { SettingsView } from "./components/SettingsView";
import { TrayNoticeView } from "./components/TrayNoticeView";
import { detectSystemLocale, I18nProvider, resolveLocale, translate } from "./i18n";
import {
  connectAuto,
  getConfig,
  getConnectionStatus,
  onConfigUpdated,
  onConnectionProbeProgress,
  onConnectionStatusChanged,
  openSettingsWindow,
  saveConfig,
} from "./lib/tauri";
import {
  DEFAULT_APP_CONFIG,
  type AppConfig,
  type ConnectionProbeProgress,
  type ConnectionStatus,
} from "./types/config";

type AppViewMode = "main" | "settings" | "tray-notice";

function getViewMode(): AppViewMode {
  if (typeof window === "undefined") {
    return "main";
  }
  const params = new URLSearchParams(window.location.search);
  const view = params.get("view");
  if (view === "settings") {
    return "settings";
  }
  if (view === "tray-notice") {
    return "tray-notice";
  }
  return "main";
}

export function App() {
  const viewMode = getViewMode();
  const isSettingsView = viewMode === "settings";
  const isMainView = viewMode === "main";
  const [config, setConfig] = useState<AppConfig>(() => ({
    ...DEFAULT_APP_CONFIG,
    language: detectSystemLocale(),
  }));
  const [status, setStatus] = useState<ConnectionStatus>({
    state: "idle",
    activeProfileId: null,
    activeProfileName: null,
    activeUrl: null,
    lastCheckedAt: null,
    lastError: null,
  });
  const [probeProgress, setProbeProgress] = useState<Record<string, ConnectionProbeProgress>>({});
  const [isProbing, setIsProbing] = useState(false);
  const [saveFeedback, setSaveFeedback] = useState<{
    type: "saved" | "error";
    message: string;
  } | null>(null);

  const feedbackTimerRef = useRef<number | null>(null);
  const probingRef = useRef(false);

  const runConnectAuto = useCallback(async () => {
    if (probingRef.current) {
      return;
    }
    probingRef.current = true;
    setIsProbing(true);
    setProbeProgress({});

    try {
      const nextStatus = await connectAuto();
      setStatus(nextStatus);
    } catch (error) {
      setStatus({
        state: "failed",
        activeProfileId: null,
        activeProfileName: null,
        activeUrl: null,
        lastCheckedAt: Date.now(),
        lastError: error instanceof Error ? error.message : String(error),
      });
    } finally {
      probingRef.current = false;
      setIsProbing(false);
    }
  }, []);

  useEffect(() => {
    let active = true;

    async function bootstrap() {
      try {
        const [loadedConfig, loadedStatus] = await Promise.all([
          getConfig(),
          getConnectionStatus(),
        ]);
        if (!active) {
          return;
        }

        const normalizedConfig: AppConfig = {
          ...DEFAULT_APP_CONFIG,
          ...loadedConfig,
          language: loadedConfig.language
            ? resolveLocale(loadedConfig.language)
            : detectSystemLocale(),
        };
        setConfig(normalizedConfig);
        setStatus(loadedStatus);

        if (
          isMainView &&
          normalizedConfig.connections.some((item) => item.enabled) &&
          loadedStatus.state !== "connected"
        ) {
          void runConnectAuto();
        }
      } catch (error) {
        if (!active) {
          return;
        }
        setStatus({
          state: "failed",
          activeProfileId: null,
          activeProfileName: null,
          activeUrl: null,
          lastCheckedAt: Date.now(),
          lastError: error instanceof Error ? error.message : String(error),
        });
      }
    }

    void bootstrap();

    return () => {
      active = false;
    };
  }, [isMainView, runConnectAuto]);

  useEffect(() => {
    let unlistenProbe: (() => void) | null = null;
    let unlistenStatus: (() => void) | null = null;
    let unlistenConfig: (() => void) | null = null;
    let disposed = false;

    void onConnectionProbeProgress((payload) => {
      if (disposed) {
        return;
      }
      setProbeProgress((prev) => ({
        ...prev,
        [payload.profileId]: payload,
      }));
    }).then((fn) => {
      if (disposed) {
        fn();
      } else {
        unlistenProbe = fn;
      }
    });

    void onConnectionStatusChanged((payload) => {
      if (disposed) {
        return;
      }
      setStatus(payload);
    }).then((fn) => {
      if (disposed) {
        fn();
      } else {
        unlistenStatus = fn;
      }
    });

    void onConfigUpdated((payload) => {
      if (disposed) {
        return;
      }
      const nextConfig: AppConfig = {
        ...DEFAULT_APP_CONFIG,
        ...payload,
        language: payload.language ? resolveLocale(payload.language) : detectSystemLocale(),
      };
      setConfig(nextConfig);
    }).then((fn) => {
      if (disposed) {
        fn();
      } else {
        unlistenConfig = fn;
      }
    });

    return () => {
      disposed = true;
      unlistenProbe?.();
      unlistenStatus?.();
      unlistenConfig?.();
    };
  }, []);

  useEffect(() => {
    if (!isMainView) {
      return;
    }

    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.ctrlKey && !event.shiftKey && !event.altKey && event.key === ",") {
        event.preventDefault();
        void openSettingsWindow();
      } else if (
        event.ctrlKey &&
        event.shiftKey &&
        !event.altKey &&
        event.key.toLowerCase() === "r"
      ) {
        event.preventDefault();
        void runConnectAuto();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isMainView, runConnectAuto]);

  useEffect(() => {
    return () => {
      if (feedbackTimerRef.current !== null) {
        window.clearTimeout(feedbackTimerRef.current);
      }
    };
  }, []);

  const showFeedback = (type: "saved" | "error", message: string) => {
    setSaveFeedback({ type, message });
    if (feedbackTimerRef.current !== null) {
      window.clearTimeout(feedbackTimerRef.current);
    }
    feedbackTimerRef.current = window.setTimeout(() => {
      setSaveFeedback(null);
      feedbackTimerRef.current = null;
    }, 2400);
  };

  const handleSaveConfig = async (nextConfig: AppConfig) => {
    const normalized: AppConfig = {
      ...nextConfig,
      language: resolveLocale(nextConfig.language),
    };
    setConfig(normalized);

    try {
      await saveConfig(normalized);
      showFeedback("saved", translate(normalized.language, "settings.savedNotice"));
    } catch {
      showFeedback("error", translate(normalized.language, "settings.saveError"));
    }
  };

  const handleLocaleChange = (nextLocale: string) => {
    void handleSaveConfig({ ...config, language: nextLocale });
  };

  return (
    <I18nProvider locale={config.language} onChangeLocale={handleLocaleChange}>
      {viewMode === "tray-notice" ? (
        <TrayNoticeView />
      ) : isSettingsView ? (
        <SettingsView
          config={config}
          status={status}
          saveFeedback={saveFeedback}
          onSaveConfig={handleSaveConfig}
          onStatusUpdated={setStatus}
        />
      ) : (
        <ConnectingView
          config={config}
          status={status}
          probeProgress={probeProgress}
          isProbing={isProbing}
          onRetry={() => void runConnectAuto()}
          onOpenSettings={() => void openSettingsWindow()}
        />
      )}
    </I18nProvider>
  );
}

export default App;
