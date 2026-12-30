import { useEffect, useState } from "react";
import { useI18n } from "../i18n";
import { connectToProfile, getAppVersion, probeSingleConnection } from "../lib/tauri";
import type { AppConfig, ConnectionProfile, ConnectionStatus } from "../types/config";
import { AboutSettings } from "./AboutSettings";
import { ConnectionList } from "./ConnectionList";
import { DiagnosticsSettings } from "./DiagnosticsSettings";
import { GeneralSettings } from "./GeneralSettings";
import { ShortcutsSettings } from "./ShortcutsSettings";

type SettingsTab = "connections" | "general" | "diagnostics" | "shortcuts" | "about";

export interface SettingsViewProps {
  config: AppConfig;
  status: ConnectionStatus;
  saveFeedback: { type: "saved" | "error"; message: string } | null;
  onSaveConfig: (nextConfig: AppConfig) => Promise<void>;
  onStatusUpdated: (nextStatus: ConnectionStatus) => void;
}

function getInitialSettingsTab(): SettingsTab {
  if (typeof window === "undefined") {
    return "connections";
  }
  const tab = new URLSearchParams(window.location.search).get("tab");
  if (
    tab === "general" ||
    tab === "diagnostics" ||
    tab === "shortcuts" ||
    tab === "about" ||
    tab === "connections"
  ) {
    return tab;
  }
  return "connections";
}

export function SettingsView({
  config,
  status,
  saveFeedback,
  onSaveConfig,
  onStatusUpdated,
}: SettingsViewProps) {
  const { t } = useI18n();
  const [activeTab, setActiveTab] = useState<SettingsTab>(getInitialSettingsTab);
  const [appVersion, setAppVersion] = useState("0.3.0");

  useEffect(() => {
    let active = true;
    void getAppVersion()
      .then((value) => {
        if (active && value) {
          setAppVersion(value);
        }
      })
      .catch(() => {
        // Keep fallback version when running outside Tauri.
      });
    return () => {
      active = false;
    };
  }, []);

  const handleConnectionsChange = (connections: ConnectionProfile[]) => {
    void onSaveConfig({ ...config, connections });
  };

  const handleGeneralUpdate = (patch: Partial<AppConfig>) => {
    void onSaveConfig({ ...config, ...patch });
  };

  const handleTestConnection = (profile: ConnectionProfile) => {
    return probeSingleConnection(
      profile.url,
      profile.timeoutMs ?? config.timeoutMs,
      config.allowInvalidCerts,
    );
  };

  const handleConnectProfile = async (profileId: string) => {
    const nextStatus = await connectToProfile(profileId);
    onStatusUpdated(nextStatus);
  };

  return (
    <div className="settings-shell">
      <header className="settings-header">
        <div className="settings-header-title">
          <div className="brand-mark brand-mark--sm" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="18" height="18" fill="none">
              <path
                d="M12 3.2L3.5 10.4V20a1 1 0 0 0 1 1h5.3v-5.6h4.4V21h5.3a1 1 0 0 0 1-1v-9.6L12 3.2z"
                fill="currentColor"
              />
            </svg>
          </div>
          <div>
            <div className="settings-title-row">
              <h1 className="settings-title">
                {t("app.name")} - {t("settings.title")}
              </h1>
              <span className="version-pill">v{appVersion}</span>
            </div>
            <p className="settings-subtitle">{t("app.subtitle")}</p>
          </div>
        </div>

        {saveFeedback && (
          <div
            className={`save-pill save-pill--${saveFeedback.type}`}
            role="status"
            aria-live="polite"
          >
            {saveFeedback.message}
          </div>
        )}
      </header>

      <nav className="settings-tabs" role="tablist" aria-label={t("settings.title")}>
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === "connections"}
          className={`tab-btn${activeTab === "connections" ? " tab-btn--active" : ""}`}
          onClick={() => setActiveTab("connections")}
        >
          {t("settings.tabs.connections")}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === "general"}
          className={`tab-btn${activeTab === "general" ? " tab-btn--active" : ""}`}
          onClick={() => setActiveTab("general")}
        >
          {t("settings.tabs.general")}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === "diagnostics"}
          className={`tab-btn${activeTab === "diagnostics" ? " tab-btn--active" : ""}`}
          onClick={() => setActiveTab("diagnostics")}
        >
          {t("settings.tabs.diagnostics")}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === "shortcuts"}
          className={`tab-btn${activeTab === "shortcuts" ? " tab-btn--active" : ""}`}
          onClick={() => setActiveTab("shortcuts")}
        >
          {t("settings.tabs.shortcuts")}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === "about"}
          className={`tab-btn${activeTab === "about" ? " tab-btn--active" : ""}`}
          onClick={() => setActiveTab("about")}
        >
          {t("settings.tabs.about")}
        </button>
      </nav>

      <main className="settings-content">
        {activeTab === "connections" && (
          <ConnectionList
            connections={config.connections}
            activeProfileId={status.activeProfileId}
            onChangeConnections={handleConnectionsChange}
            onTestConnection={handleTestConnection}
            onConnectProfile={handleConnectProfile}
          />
        )}

        {activeTab === "general" && (
          <GeneralSettings config={config} onUpdateConfig={handleGeneralUpdate} />
        )}

        {activeTab === "diagnostics" && <DiagnosticsSettings />}

        {activeTab === "shortcuts" && (
          <ShortcutsSettings config={config} onUpdateConfig={handleGeneralUpdate} />
        )}

        {activeTab === "about" && (
          <AboutSettings config={config} status={status} onUpdateConfig={handleGeneralUpdate} />
        )}
      </main>
    </div>
  );
}
