import { useEffect, useState } from "react";
import { useI18n } from "../i18n";
import { dismissTrayNotice } from "../lib/tauri";

export function TrayNoticeView() {
  const { t } = useI18n();
  const [dontShowAgain, setDontShowAgain] = useState(false);
  const [closing, setClosing] = useState(false);

  const handleConfirm = async () => {
    if (closing) {
      return;
    }
    setClosing(true);
    try {
      await dismissTrayNotice(dontShowAgain);
    } finally {
      setClosing(false);
    }
  };

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" || event.key === "Enter") {
        event.preventDefault();
        void handleConfirm();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  });

  return (
    <main className="tray-notice-shell">
      <div className="tray-notice-body">
        <div className="tray-notice-header">
          <div className="brand-mark brand-mark--sm" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="20" height="20" fill="none">
              <path
                d="M12 3.2L3.5 10.4V20a1 1 0 0 0 1 1h5.3v-5.6h4.4V21h5.3a1 1 0 0 0 1-1v-9.6L12 3.2z"
                fill="currentColor"
              />
            </svg>
          </div>
          <div>
            <h1 className="tray-notice-title">{t("trayNotice.title")}</h1>
            <p className="tray-notice-message">{t("trayNotice.message")}</p>
          </div>
        </div>

        <label className="tray-notice-checkbox">
          <input
            type="checkbox"
            checked={dontShowAgain}
            onChange={(event) => setDontShowAgain(event.target.checked)}
          />
          <span>{t("trayNotice.dontShowAgain")}</span>
        </label>
      </div>

      <div className="tray-notice-footer">
        <button
          type="button"
          className="btn btn-primary"
          disabled={closing}
          onClick={() => void handleConfirm()}
        >
          {t("trayNotice.okButton")}
        </button>
      </div>
    </main>
  );
}
