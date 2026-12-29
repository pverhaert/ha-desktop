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

export function ConnectionModal({ initialProfile, onCancel, onSave }: ConnectionModalProps) {
  const { t } = useI18n();
  const isEditing = initialProfile !== null;

  const [name, setName] = useState(initialProfile?.name ?? "");
  const [url, setUrl] = useState(initialProfile?.url ?? "");
  const [enabled, setEnabled] = useState(initialProfile?.enabled ?? true);
  const [nameError, setNameError] = useState<string | null>(null);
  const [urlError, setUrlError] = useState<string | null>(null);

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

    onSave({
      id: initialProfile?.id ?? createProfileId(),
      name: trimmedName,
      url: urlCheck.normalized,
      enabled,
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
