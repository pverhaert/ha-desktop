import { useCallback, useEffect, useState } from "react";
import { useI18n } from "../i18n";
import {
  checkForUpdates,
  getAppVersion,
  installUpdate,
  onUpdateDownloadProgress,
  openExternalUrl,
} from "../lib/tauri";
import type {
  AppConfig,
  ConnectionStatus,
  UpdateCheckResult,
  UpdateDownloadProgress,
} from "../types/config";

const GITHUB_REPO_URL = "https://github.com/pverhaert/ha-desktop";

export interface AboutSettingsProps {
  config: AppConfig;
  status: ConnectionStatus;
  onUpdateConfig: (patch: Partial<AppConfig>) => void;
}

function shouldAutoCheckUpdate(): boolean {
  if (typeof window === "undefined") {
    return false;
  }
  return new URLSearchParams(window.location.search).get("checkUpdate") === "1";
}

export function AboutSettings({ config, status, onUpdateConfig }: AboutSettingsProps) {
  const { t } = useI18n();
  const [version, setVersion] = useState("0.3.0");
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [updateResult, setUpdateResult] = useState<UpdateCheckResult | null>(null);
  const [checkedAtLabel, setCheckedAtLabel] = useState<string | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [downloadProgress, setDownloadProgress] = useState<UpdateDownloadProgress | null>(null);

  useEffect(() => {
    let active = true;
    void getAppVersion()
      .then((value) => {
        if (active && value) {
          setVersion(value);
        }
      })
      .catch(() => {
        // Keep default fallback version if backend call fails.
      });
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let disposed = false;

    void onUpdateDownloadProgress((payload) => {
      if (!disposed) {
        setDownloadProgress(payload);
      }
    }).then((fn) => {
      if (disposed) {
        fn();
      } else {
        unlisten = fn;
      }
    });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  const handleCheckUpdates = useCallback(async () => {
    setCheckingUpdate(true);
    setUpdateError(null);
    setDownloadProgress(null);
    try {
      const result = await checkForUpdates();
      setUpdateResult(result);
      setCheckedAtLabel(
        new Date().toLocaleTimeString([], {
          hour: "2-digit",
          minute: "2-digit",
          second: "2-digit",
        }),
      );
    } catch (error) {
      setUpdateResult(null);
      setUpdateError(error instanceof Error ? error.message : String(error));
    } finally {
      setCheckingUpdate(false);
    }
  }, []);

  useEffect(() => {
    if (shouldAutoCheckUpdate()) {
      void handleCheckUpdates();
    }
  }, [handleCheckUpdates]);

  const handleInstallUpdate = async () => {
    setInstallingUpdate(true);
    setUpdateError(null);
    setDownloadProgress({ downloadedBytes: 0, totalBytes: null });
    try {
      await installUpdate();
    } catch (error) {
      setUpdateError(error instanceof Error ? error.message : String(error));
      setInstallingUpdate(false);
    }
  };

  const progressPercent =
    downloadProgress &&
    typeof downloadProgress.totalBytes === "number" &&
    downloadProgress.totalBytes > 0
      ? Math.min(
          100,
          Math.round((downloadProgress.downloadedBytes / downloadProgress.totalBytes) * 100),
        )
      : null;

  return (
    <section className="settings-section">
      <div className="section-header">
        <div>
          <h2 className="section-title">{t("about.title")}</h2>
          <p className="section-description">{t("about.description")}</p>
        </div>
      </div>

      <div className="settings-card">
        <div className="about-row">
          <span className="about-label">{t("about.versionLabel")}</span>
          <div className="about-version-actions">
            <span className="version-pill">v{version}</span>
            <button
              type="button"
              className="btn btn-secondary btn-sm"
              disabled={checkingUpdate || installingUpdate}
              onClick={() => void handleCheckUpdates()}
            >
              {checkingUpdate ? t("about.checkingUpdates") : t("about.checkUpdatesButton")}
            </button>
          </div>
        </div>

        {updateResult && (
          <div
            className={`update-panel update-panel--${updateResult.status}`}
            role="status"
            aria-live="polite"
          >
            {updateResult.status === "available" && updateResult.version && (
              <>
                <div className="update-panel-header">
                  <span className="badge badge--active">
                    {t("about.updateAvailableTitle", { version: updateResult.version })}
                  </span>
                  <button
                    type="button"
                    className="btn btn-primary btn-sm"
                    disabled={installingUpdate}
                    onClick={() => void handleInstallUpdate()}
                  >
                    {installingUpdate
                      ? t("about.installingUpdate")
                      : t("about.installUpdateButton")}
                  </button>
                </div>
                {updateResult.body && <p className="update-notes">{updateResult.body}</p>}
                {installingUpdate && (
                  <div className="update-progress">
                    <div className="update-progress-track">
                      <div
                        className="update-progress-bar"
                        style={{ width: `${progressPercent ?? 35}%` }}
                      />
                    </div>
                    <span className="update-progress-label">
                      {progressPercent !== null
                        ? `${progressPercent}%`
                        : t("about.downloadingUpdate")}
                    </span>
                  </div>
                )}
              </>
            )}

            {updateResult.status === "up_to_date" && (
              <div className="update-status-row">
                <span className="probe-badge probe-badge--reachable">
                  {t("about.upToDateBadge")}
                </span>
                <p className="update-status-text">
                  {t("about.upToDateMessage")} (v{updateResult.currentVersion || version})
                  {checkedAtLabel ? ` - ${checkedAtLabel}` : ""}
                </p>
              </div>
            )}

            {updateResult.status === "not_configured" && (
              <p className="update-status-text">{t("about.updaterNotConfigured")}</p>
            )}
          </div>
        )}

        {updateError && (
          <div className="alert-banner alert-banner--error" role="alert">
            {updateError}
          </div>
        )}

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="about-auto-check-updates" className="setting-label">
              {t("general.autoCheckUpdatesLabel")}
            </label>
            <p className="setting-description">{t("general.autoCheckUpdatesDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="about-auto-check-updates"
              type="checkbox"
              checked={config.autoCheckUpdates}
              onChange={(event) =>
                onUpdateConfig({
                  autoCheckUpdates: event.target.checked,
                  ...(!event.target.checked ? { autoInstallUpdates: false } : {}),
                })
              }
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="about-auto-install-updates" className="setting-label">
              {t("general.autoInstallUpdatesLabel")}
            </label>
            <p className="setting-description">{t("general.autoInstallUpdatesDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="about-auto-install-updates"
              type="checkbox"
              disabled={!config.autoCheckUpdates}
              checked={config.autoCheckUpdates && config.autoInstallUpdates}
              onChange={(event) =>
                onUpdateConfig({
                  autoInstallUpdates: event.target.checked,
                })
              }
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="about-row">
          <span className="about-label">{t("about.activeConnectionLabel")}</span>
          <span className="about-value">
            {status.activeProfileName ? status.activeProfileName : t("about.activeConnectionNone")}
          </span>
        </div>

        {status.activeUrl && (
          <div className="about-row">
            <span className="about-label">{t("about.activeUrlLabel")}</span>
            <span className="about-value about-value--mono">{status.activeUrl}</span>
          </div>
        )}

        <div className="about-row">
          <span className="about-label">{t("about.repositoryLabel")}</span>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={() => void openExternalUrl(GITHUB_REPO_URL)}
          >
            {t("about.openRepository")}
          </button>
        </div>
      </div>
    </section>
  );
}
