import { useCallback, useEffect, useState } from "react";
import { useI18n } from "../i18n";
import { clearDiagnosticsLogs, getDiagnostics } from "../lib/tauri";
import type { DiagnosticsInfo } from "../types/config";

function redactUrls(text: string): string {
  return text.replace(/https?:\/\/[^\s)'"]+/gi, "[REDACTED_URL]");
}

function formatLogTime(timestampMs: number): string {
  return new Date(timestampMs).toLocaleTimeString([], {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

export function DiagnosticsSettings() {
  const { t } = useI18n();
  const [info, setInfo] = useState<DiagnosticsInfo | null>(null);
  const [redact, setRedact] = useState(true);
  const [copied, setCopied] = useState(false);

  const loadDiagnostics = useCallback(async () => {
    try {
      const data = await getDiagnostics();
      setInfo(data);
    } catch {
      // Ignore errors in preview mode.
    }
  }, []);

  useEffect(() => {
    void loadDiagnostics();
  }, [loadDiagnostics]);

  const handleClear = async () => {
    await clearDiagnosticsLogs();
    await loadDiagnostics();
  };

  const handleCopyReport = async () => {
    if (!info) {
      return;
    }
    const lines = [
      `HA Desktop Diagnostic Report`,
      `Version: v${info.appVersion}`,
      `Platform: ${info.os} (${info.arch})`,
      `Config Path: ${info.configPath}`,
      `Connection State: ${info.connectionStatus.state}`,
      `Active Profile: ${info.connectionStatus.activeProfileName ?? "none"}`,
      `Active URL: ${
        info.connectionStatus.activeUrl
          ? redact
            ? "[REDACTED_URL]"
            : info.connectionStatus.activeUrl
          : "none"
      }`,
      ``,
      `Recent Logs (${info.logs.length}):`,
      ...info.logs.map((entry) => {
        const msg = redact ? redactUrls(entry.message) : entry.message;
        return `[${new Date(entry.timestampMs).toISOString()}] [${entry.level.toUpperCase()}] [${entry.category}] ${msg}`;
      }),
    ];
    try {
      await navigator.clipboard.writeText(lines.join("\n"));
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      // Ignore clipboard permission errors.
    }
  };

  return (
    <section className="settings-section">
      <div className="section-header">
        <div>
          <h2 className="section-title">{t("diagnostics.title")}</h2>
          <p className="section-description">{t("diagnostics.description")}</p>
        </div>
        <div className="setting-actions-row">
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={() => void loadDiagnostics()}
          >
            {t("diagnostics.refreshButton")}
          </button>
          <button
            type="button"
            className="btn btn-primary btn-sm"
            onClick={() => void handleCopyReport()}
          >
            {copied ? t("diagnostics.copiedButton") : t("diagnostics.copyReportButton")}
          </button>
        </div>
      </div>

      {info && (
        <div className="settings-card">
          <div className="about-row">
            <span className="about-label">{t("diagnostics.platformLabel")}</span>
            <span className="about-value">
              {info.os} ({info.arch})
            </span>
          </div>
          <div className="about-row">
            <span className="about-label">{t("diagnostics.configPathLabel")}</span>
            <span className="about-value about-value--mono">{info.configPath}</span>
          </div>
          <div className="about-row">
            <span className="about-label">{t("diagnostics.redactLabel")}</span>
            <label className="switch">
              <input
                type="checkbox"
                checked={redact}
                onChange={(event) => setRedact(event.target.checked)}
              />
              <span className="switch-track" />
            </label>
          </div>
        </div>
      )}

      <div className="settings-card">
        <div className="update-panel-header">
          <h3 className="card-subtitle">{t("diagnostics.logsTitle")}</h3>
          <button type="button" className="btn btn-ghost btn-sm" onClick={() => void handleClear()}>
            {t("diagnostics.clearLogsButton")}
          </button>
        </div>

        {!info || info.logs.length === 0 ? (
          <p className="setting-description">{t("diagnostics.emptyLogs")}</p>
        ) : (
          <div className="diagnostics-log-box" role="log">
            {info.logs
              .slice()
              .reverse()
              .map((entry, idx) => (
                <div
                  key={`${entry.timestampMs}-${idx}`}
                  className={`log-line log-line--${entry.level}`}
                >
                  <span className="log-time">{formatLogTime(entry.timestampMs)}</span>
                  <span className="log-cat">[{entry.category}]</span>
                  <span className="log-msg">
                    {redact ? redactUrls(entry.message) : entry.message}
                  </span>
                </div>
              ))}
          </div>
        )}
      </div>
    </section>
  );
}
