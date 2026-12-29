import { useI18n } from "../i18n";
import type { AppConfig, ConnectionProbeProgress, ConnectionStatus } from "../types/config";

export interface ConnectingViewProps {
  config: AppConfig;
  status: ConnectionStatus;
  probeProgress: Record<string, ConnectionProbeProgress>;
  isProbing: boolean;
  onRetry: () => void;
  onOpenSettings: () => void;
}

export function ConnectingView({
  config,
  status,
  probeProgress,
  isProbing,
  onRetry,
  onOpenSettings,
}: ConnectingViewProps) {
  const { t } = useI18n();
  const enabledConnections = config.connections.filter((item) => item.enabled);
  const hasAnyConnections = config.connections.length > 0;
  const hasEnabledConnections = enabledConnections.length > 0;

  let heading = t("connecting.checkingTitle");
  let description = t("connecting.checkingDescription");

  if (!hasAnyConnections) {
    heading = t("connecting.welcomeTitle");
    description = t("connecting.welcomeDescription");
  } else if (!hasEnabledConnections) {
    heading = t("connecting.noEnabledTitle");
    description = t("connecting.noEnabledDescription");
  } else if (!isProbing && status.state === "failed") {
    heading = t("connecting.failedTitle");
    description = t("connecting.failedDescription");
  }

  return (
    <main className="connecting-shell">
      <section className="connecting-card" aria-live="polite">
        <div className="brand-header">
          <div className="brand-mark" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="28" height="28" fill="none">
              <path
                d="M12 3.2L3.5 10.4V20a1 1 0 0 0 1 1h5.3v-5.6h4.4V21h5.3a1 1 0 0 0 1-1v-9.6L12 3.2z"
                fill="currentColor"
              />
            </svg>
          </div>
          <div>
            <h1 className="connecting-title">{heading}</h1>
            <p className="connecting-subtitle">{description}</p>
          </div>
        </div>

        {hasEnabledConnections && (
          <ul className="probe-list" aria-label={t("connections.title")}>
            {enabledConnections.map((profile) => {
              const progress = probeProgress[profile.id];
              const state = progress?.state ?? (isProbing ? "pending" : "unreachable");

              let statusLabel = t("connecting.statusPending");
              if (state === "checking") {
                statusLabel = t("connecting.statusChecking");
              } else if (state === "reachable") {
                statusLabel =
                  typeof progress?.latencyMs === "number"
                    ? `${t("connecting.statusReachable")} (${t("connecting.latencyValue", {
                        ms: progress.latencyMs,
                      })})`
                    : t("connecting.statusReachable");
              } else if (state === "unreachable") {
                statusLabel = t("connecting.statusUnreachable");
              }

              return (
                <li key={profile.id} className={`probe-item probe-item--${state}`}>
                  <div className="probe-item-main">
                    <span className={`status-dot status-dot--${state}`} aria-hidden="true" />
                    <div className="probe-item-text">
                      <span className="probe-item-name">{profile.name}</span>
                      <span className="probe-item-url">{profile.url}</span>
                      {state === "unreachable" && progress?.error && (
                        <span className="probe-item-error">{progress.error}</span>
                      )}
                    </div>
                  </div>
                  <span className={`probe-badge probe-badge--${state}`}>{statusLabel}</span>
                </li>
              );
            })}
          </ul>
        )}

        {!isProbing && status.lastError && hasEnabledConnections && (
          <div className="alert-banner alert-banner--error" role="alert">
            {status.lastError}
          </div>
        )}

        <div className="connecting-actions">
          {hasEnabledConnections && (
            <button
              type="button"
              className="btn btn-primary"
              onClick={onRetry}
              disabled={isProbing}
            >
              {isProbing ? t("connecting.statusChecking") : t("connecting.retryButton")}
            </button>
          )}
          <button
            type="button"
            className={hasEnabledConnections ? "btn btn-secondary" : "btn btn-primary"}
            onClick={onOpenSettings}
          >
            {t("connecting.openSettingsButton")}
          </button>
        </div>

        <p className="shortcut-hint">{t("connecting.shortcutHint")}</p>
      </section>
    </main>
  );
}
