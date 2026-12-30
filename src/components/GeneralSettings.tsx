import { useEffect, useRef, useState, type ChangeEvent } from "react";
import { SUPPORTED_LOCALES, useI18n } from "../i18n";
import { getAutostartEnabled, setAutostartEnabled } from "../lib/tauri";
import { DEFAULT_APP_CONFIG, type AppConfig } from "../types/config";

export interface GeneralSettingsProps {
  config: AppConfig;
  onUpdateConfig: (patch: Partial<AppConfig>) => void;
}

function clampNumber(value: number, min: number, max: number, fallback: number): number {
  if (!Number.isFinite(value)) {
    return fallback;
  }
  return Math.min(max, Math.max(min, Math.round(value)));
}

export function GeneralSettings({ config, onUpdateConfig }: GeneralSettingsProps) {
  const { t } = useI18n();
  const [autostart, setAutostart] = useState(false);
  const [autostartBusy, setAutostartBusy] = useState(true);
  const [autostartError, setAutostartError] = useState<string | null>(null);
  const [timeoutInput, setTimeoutInput] = useState(String(config.timeoutMs));
  const [intervalInput, setIntervalInput] = useState(String(config.reconnectIntervalSec));
  const [customCssInput, setCustomCssInput] = useState(config.customCss ?? "");
  const [importMessage, setImportMessage] = useState<string | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    setTimeoutInput(String(config.timeoutMs));
  }, [config.timeoutMs]);

  useEffect(() => {
    setIntervalInput(String(config.reconnectIntervalSec));
  }, [config.reconnectIntervalSec]);

  useEffect(() => {
    setCustomCssInput(config.customCss ?? "");
  }, [config.customCss]);

  useEffect(() => {
    let active = true;
    void getAutostartEnabled()
      .then((enabled) => {
        if (active) {
          setAutostart(enabled);
          setAutostartBusy(false);
        }
      })
      .catch(() => {
        if (active) {
          setAutostartBusy(false);
        }
      });

    return () => {
      active = false;
    };
  }, []);

  const handleAutostartChange = async (enabled: boolean) => {
    setAutostartBusy(true);
    setAutostartError(null);
    try {
      await setAutostartEnabled(enabled);
      setAutostart(enabled);
    } catch {
      setAutostartError(t("general.autostartError"));
    } finally {
      setAutostartBusy(false);
    }
  };

  const commitTimeout = () => {
    const parsed = clampNumber(Number(timeoutInput), 500, 30000, config.timeoutMs);
    setTimeoutInput(String(parsed));
    if (parsed !== config.timeoutMs) {
      onUpdateConfig({ timeoutMs: parsed });
    }
  };

  const commitInterval = () => {
    const parsed = clampNumber(Number(intervalInput), 10, 3600, config.reconnectIntervalSec);
    setIntervalInput(String(parsed));
    if (parsed !== config.reconnectIntervalSec) {
      onUpdateConfig({ reconnectIntervalSec: parsed });
    }
  };

  const handleExportSettings = () => {
    const blob = new Blob([JSON.stringify(config, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = "ha-desktop-config.json";
    link.click();
    URL.revokeObjectURL(url);
  };

  const handleImportFile = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) {
      return;
    }
    try {
      const text = await file.text();
      const parsed = JSON.parse(text) as Partial<AppConfig>;
      if (!parsed || typeof parsed !== "object" || !Array.isArray(parsed.connections)) {
        setImportMessage(t("general.importError"));
        return;
      }
      onUpdateConfig({
        ...DEFAULT_APP_CONFIG,
        ...parsed,
      });
      setImportMessage(t("general.importSuccess"));
    } catch {
      setImportMessage(t("general.importError"));
    }
  };

  return (
    <section className="settings-section">
      <div className="section-header">
        <div>
          <h2 className="section-title">{t("general.title")}</h2>
          <p className="section-description">{t("general.description")}</p>
        </div>
      </div>

      <div className="settings-card">
        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-language" className="setting-label">
              {t("general.languageLabel")}
            </label>
            <p className="setting-description">{t("general.languageDescription")}</p>
          </div>
          <select
            id="setting-language"
            className="select-input"
            value={config.language}
            onChange={(event) => onUpdateConfig({ language: event.target.value })}
          >
            {SUPPORTED_LOCALES.map((locale) => (
              <option key={locale.code} value={locale.code}>
                {locale.nativeName}
              </option>
            ))}
          </select>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-timeout" className="setting-label">
              {t("general.timeoutLabel")}
            </label>
            <p className="setting-description">{t("general.timeoutDescription")}</p>
          </div>
          <input
            id="setting-timeout"
            type="number"
            min={500}
            max={30000}
            step={250}
            className="number-input"
            value={timeoutInput}
            onChange={(event) => setTimeoutInput(event.target.value)}
            onBlur={commitTimeout}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                commitTimeout();
              }
            }}
          />
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-auto-reconnect" className="setting-label">
              {t("general.autoReconnectLabel")}
            </label>
            <p className="setting-description">{t("general.autoReconnectDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="setting-auto-reconnect"
              type="checkbox"
              checked={config.autoReconnect}
              onChange={(event) => onUpdateConfig({ autoReconnect: event.target.checked })}
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-network-aware" className="setting-label">
              {t("general.networkAwareLabel")}
            </label>
            <p className="setting-description">{t("general.networkAwareDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="setting-network-aware"
              type="checkbox"
              checked={config.networkAwareSwitching}
              onChange={(event) => onUpdateConfig({ networkAwareSwitching: event.target.checked })}
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-interval" className="setting-label">
              {t("general.intervalLabel")}
            </label>
            <p className="setting-description">{t("general.intervalDescription")}</p>
          </div>
          <input
            id="setting-interval"
            type="number"
            min={10}
            max={3600}
            step={5}
            className="number-input"
            disabled={!config.autoReconnect}
            value={intervalInput}
            onChange={(event) => setIntervalInput(event.target.value)}
            onBlur={commitInterval}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                commitInterval();
              }
            }}
          />
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-prefer-higher" className="setting-label">
              {t("general.preferHigherPriorityLabel")}
            </label>
            <p className="setting-description">{t("general.preferHigherPriorityDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="setting-prefer-higher"
              type="checkbox"
              disabled={!config.autoReconnect}
              checked={config.preferHigherPriority}
              onChange={(event) => onUpdateConfig({ preferHigherPriority: event.target.checked })}
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-minimize-tray" className="setting-label">
              {t("general.minimizeToTrayLabel")}
            </label>
            <p className="setting-description">{t("general.minimizeToTrayDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="setting-minimize-tray"
              type="checkbox"
              checked={config.minimizeToTray}
              onChange={(event) => onUpdateConfig({ minimizeToTray: event.target.checked })}
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-tray-notice" className="setting-label">
              {t("general.showTrayCloseNoticeLabel")}
            </label>
            <p className="setting-description">{t("general.showTrayCloseNoticeDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="setting-tray-notice"
              type="checkbox"
              disabled={!config.minimizeToTray}
              checked={config.showTrayCloseNotice}
              onChange={(event) => onUpdateConfig({ showTrayCloseNotice: event.target.checked })}
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-autostart" className="setting-label">
              {t("general.startWithWindowsLabel")}
            </label>
            <p className="setting-description">{t("general.startWithWindowsDescription")}</p>
            {autostartError && <p className="field-error">{autostartError}</p>}
          </div>
          <label className="switch">
            <input
              id="setting-autostart"
              type="checkbox"
              disabled={autostartBusy}
              checked={autostart}
              onChange={(event) => void handleAutostartChange(event.target.checked)}
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-always-on-top" className="setting-label">
              {t("general.alwaysOnTopLabel")}
            </label>
            <p className="setting-description">{t("general.alwaysOnTopDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="setting-always-on-top"
              type="checkbox"
              checked={config.alwaysOnTop}
              onChange={(event) => onUpdateConfig({ alwaysOnTop: event.target.checked })}
            />
            <span className="switch-track" />
          </label>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="setting-invalid-certs" className="setting-label">
              {t("general.allowInvalidCertsLabel")}
            </label>
            <p className="setting-description">{t("general.allowInvalidCertsDescription")}</p>
          </div>
          <label className="switch">
            <input
              id="setting-invalid-certs"
              type="checkbox"
              checked={config.allowInvalidCerts}
              onChange={(event) => onUpdateConfig({ allowInvalidCerts: event.target.checked })}
            />
            <span className="switch-track" />
          </label>
        </div>
      </div>

      <div className="settings-card">
        <div className="setting-stack">
          <div className="setting-info">
            <label htmlFor="setting-custom-css" className="setting-label">
              {t("general.customCssLabel")}
            </label>
            <p className="setting-description">{t("general.customCssDescription")}</p>
          </div>
          <textarea
            id="setting-custom-css"
            className="css-textarea"
            rows={4}
            value={customCssInput}
            placeholder="/* Example: ::-webkit-scrollbar { width: 8px; } */"
            onChange={(event) => setCustomCssInput(event.target.value)}
          />
          <div className="setting-actions-row">
            <button
              type="button"
              className="btn btn-secondary btn-sm"
              onClick={() => onUpdateConfig({ customCss: customCssInput })}
            >
              {t("general.applyCssButton")}
            </button>
          </div>
        </div>
      </div>

      <div className="settings-card">
        <div className="setting-row">
          <div className="setting-info">
            <span className="setting-label">{t("general.backupTitle")}</span>
            <p className="setting-description">{t("general.backupDescription")}</p>
            {importMessage && <p className="field-hint">{importMessage}</p>}
          </div>
          <div className="setting-actions-row">
            <button
              type="button"
              className="btn btn-secondary btn-sm"
              onClick={handleExportSettings}
            >
              {t("general.exportButton")}
            </button>
            <button
              type="button"
              className="btn btn-secondary btn-sm"
              onClick={() => fileInputRef.current?.click()}
            >
              {t("general.importButton")}
            </button>
            <input
              ref={fileInputRef}
              type="file"
              accept="application/json,.json"
              style={{ display: "none" }}
              onChange={(event) => void handleImportFile(event)}
            />
          </div>
        </div>
      </div>
    </section>
  );
}
