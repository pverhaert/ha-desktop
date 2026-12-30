import { useEffect, useState, type FormEvent } from "react";
import { useI18n } from "../i18n";
import { validateConnectionUrl } from "../lib/reorder";
import type { ConnectionProfile } from "../types/config";

export interface ConnectionModalProps {
  initialProfile: ConnectionProfile | null;
  onCancel: () => void;
  onSave: (profile: ConnectionProfile) => void;
}

function createProfileId(): string {
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return crypto.randomUUID();
  }
  return `conn-${Date.now()}-${Math.random().toString(36).slice(2, 9)}`;
}

interface ConnectionPreset {
  id: string;
  label: string;
  name: string;
  url: string;
  timeoutMs?: number;
}

const CONNECTION_PRESETS: readonly ConnectionPreset[] = [
  { id: "local-80", label: "Local IP (80)", name: "Local IP", url: "http://192.168.1.100" },
  {
    id: "local-8123",
    label: "Local IP (8123)",
    name: "Local IP",
    url: "http://192.168.1.100:8123",
  },
  {
    id: "mdns-80",
    label: "homeassistant.local (80)",
    name: "Home Assistant Local",
    url: "http://homeassistant.local",
  },
  {
    id: "mdns-8123",
    label: "homeassistant.local (8123)",
    name: "Home Assistant Local",
    url: "http://homeassistant.local:8123",
  },
  {
    id: "duckdns",
    label: "DuckDNS",
    name: "DuckDNS",
    url: "https://your-name.duckdns.org:8123",
    timeoutMs: 6000,
  },
  {
    id: "nabucasa",
    label: "Nabu Casa",
    name: "Nabu Casa",
    url: "https://your-id.ui.nabu.casa",
    timeoutMs: 6000,
  },
  {
    id: "cloudflare",
    label: "Cloudflare / Proxy",
    name: "Cloudflare External",
    url: "https://ha.example.com",
    timeoutMs: 5000,
  },
  {
    id: "tailscale",
    label: "Tailscale",
    name: "Tailscale VPN",
    url: "http://100.64.0.1:8123",
    timeoutMs: 5000,
  },
];

export function ConnectionModal({ initialProfile, onCancel, onSave }: ConnectionModalProps) {
  const { t } = useI18n();
  const isEditing = initialProfile !== null;

  const [name, setName] = useState(initialProfile?.name ?? "");
  const [url, setUrl] = useState(initialProfile?.url ?? "");
  const [timeoutInput, setTimeoutInput] = useState(
    typeof initialProfile?.timeoutMs === "number" ? String(initialProfile.timeoutMs) : "",
  );
  const [startPath, setStartPath] = useState(initialProfile?.startPath ?? "");
  const [wolMac, setWolMac] = useState(initialProfile?.wolMac ?? "");
  const [wolBroadcast, setWolBroadcast] = useState(initialProfile?.wolBroadcast ?? "");
  const [wolAutoWake, setWolAutoWake] = useState(initialProfile?.wolAutoWake ?? false);
  const [enabled, setEnabled] = useState(initialProfile?.enabled ?? true);
  const [nameError, setNameError] = useState<string | null>(null);
  const [urlError, setUrlError] = useState<string | null>(null);

  const applyPreset = (preset: ConnectionPreset) => {
    setName(preset.name);
    setUrl(preset.url);
    setTimeoutInput(preset.timeoutMs ? String(preset.timeoutMs) : "");
    setNameError(null);
    setUrlError(null);
  };

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onCancel();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onCancel]);

  const handleSubmit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();

    const trimmedName = name.trim();
    const urlCheck = validateConnectionUrl(url);

    let hasError = false;
    if (!trimmedName) {
      setNameError(t("validation.nameRequired"));
      hasError = true;
    } else {
      setNameError(null);
    }

    if (!urlCheck.valid) {
      setUrlError(t(urlCheck.errorKey ?? "validation.urlInvalid"));
      hasError = true;
    } else {
      setUrlError(null);
    }

    if (hasError) {
      return;
    }

    const parsedTimeout = timeoutInput.trim() ? Number(timeoutInput.trim()) : null;
    const validTimeout =
      parsedTimeout !== null && Number.isFinite(parsedTimeout)
        ? Math.min(60000, Math.max(500, Math.round(parsedTimeout)))
        : null;

    onSave({
      id: initialProfile?.id ?? createProfileId(),
      name: trimmedName,
      url: urlCheck.normalized,
      enabled,
      timeoutMs: validTimeout,
      startPath: startPath.trim() || null,
      wolMac: wolMac.trim() || null,
      wolBroadcast: wolBroadcast.trim() || null,
      wolAutoWake: wolMac.trim() ? wolAutoWake : false,
    });
  };

  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          onCancel();
        }
      }}
    >
      <div
        className="modal-card"
        role="dialog"
        aria-modal="true"
        aria-labelledby="connection-modal-title"
      >
        <div className="modal-header">
          <h2 id="connection-modal-title" className="modal-title">
            {isEditing ? t("connections.modal.editTitle") : t("connections.modal.addTitle")}
          </h2>
        </div>

        <form className="modal-form" onSubmit={handleSubmit} noValidate>
          {!isEditing && (
            <div className="form-field">
              <span className="field-label">{t("connections.modal.presetsLabel")}</span>
              <div className="preset-strip">
                {CONNECTION_PRESETS.map((preset) => (
                  <button
                    key={preset.id}
                    type="button"
                    className="preset-chip"
                    onClick={() => applyPreset(preset)}
                  >
                    {preset.label}
                  </button>
                ))}
              </div>
            </div>
          )}

          <div className="form-field">
            <label htmlFor="connection-name" className="field-label">
              {t("connections.modal.nameLabel")}
            </label>
            <input
              id="connection-name"
              type="text"
              className={`text-input${nameError ? " text-input--error" : ""}`}
              value={name}
              onChange={(event) => {
                setName(event.target.value);
                if (nameError) {
                  setNameError(null);
                }
              }}
              placeholder={t("connections.modal.namePlaceholder")}
              autoFocus
            />
            {nameError && <span className="field-error">{nameError}</span>}
          </div>

          <div className="form-field">
            <label htmlFor="connection-url" className="field-label">
              {t("connections.modal.urlLabel")}
            </label>
            <input
              id="connection-url"
              type="url"
              className={`text-input${urlError ? " text-input--error" : ""}`}
              value={url}
              onChange={(event) => {
                setUrl(event.target.value);
                if (urlError) {
                  setUrlError(null);
                }
              }}
              placeholder={t("connections.modal.urlPlaceholder")}
            />
            <span className="field-hint">{t("connections.modal.urlHint")}</span>
            {urlError && <span className="field-error">{urlError}</span>}
          </div>

          <div className="form-row-two">
            <div className="form-field">
              <label htmlFor="connection-start-path" className="field-label">
                {t("connections.modal.startPathLabel")}
              </label>
              <input
                id="connection-start-path"
                type="text"
                className="text-input"
                value={startPath}
                onChange={(event) => setStartPath(event.target.value)}
                placeholder={t("connections.modal.startPathPlaceholder")}
              />
              <span className="field-hint">{t("connections.modal.startPathHint")}</span>
            </div>

            <div className="form-field">
              <label htmlFor="connection-timeout" className="field-label">
                {t("connections.modal.timeoutLabel")}
              </label>
              <input
                id="connection-timeout"
                type="number"
                min={500}
                max={60000}
                step={250}
                className="text-input"
                value={timeoutInput}
                onChange={(event) => setTimeoutInput(event.target.value)}
                placeholder={t("connections.modal.timeoutPlaceholder")}
              />
              <span className="field-hint">{t("connections.modal.timeoutHint")}</span>
            </div>
          </div>

          <div className="form-row-two">
            <div className="form-field">
              <label htmlFor="connection-wol-mac" className="field-label">
                {t("connections.modal.wolMacLabel")}
              </label>
              <input
                id="connection-wol-mac"
                type="text"
                className="text-input"
                value={wolMac}
                onChange={(event) => setWolMac(event.target.value)}
                placeholder="AA:BB:CC:DD:EE:FF"
              />
            </div>

            <div className="form-field">
              <label htmlFor="connection-wol-broadcast" className="field-label">
                {t("connections.modal.wolBroadcastLabel")}
              </label>
              <input
                id="connection-wol-broadcast"
                type="text"
                className="text-input"
                value={wolBroadcast}
                onChange={(event) => setWolBroadcast(event.target.value)}
                placeholder="255.255.255.255"
              />
            </div>
          </div>

          {wolMac.trim() && (
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={wolAutoWake}
                onChange={(event) => setWolAutoWake(event.target.checked)}
              />
              <span>{t("connections.modal.wolAutoWakeLabel")}</span>
            </label>
          )}

          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={enabled}
              onChange={(event) => setEnabled(event.target.checked)}
            />
            <span>{t("connections.modal.enabledLabel")}</span>
          </label>

          <div className="modal-actions">
            <button type="button" className="btn btn-secondary" onClick={onCancel}>
              {t("connections.modal.cancelButton")}
            </button>
            <button type="submit" className="btn btn-primary">
              {isEditing
                ? t("connections.modal.saveButton")
                : t("connections.modal.addSubmitButton")}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
