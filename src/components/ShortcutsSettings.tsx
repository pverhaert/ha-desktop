import { useEffect, useState, type KeyboardEvent } from "react";
import { useI18n } from "../i18n";
import { DEFAULT_SHORTCUTS, type AppConfig, type ShortcutConfig } from "../types/config";

export interface ShortcutsSettingsProps {
  config: AppConfig;
  onUpdateConfig: (patch: Partial<AppConfig>) => void;
}

type ShortcutKey = keyof ShortcutConfig;

const SHORTCUT_ITEMS: readonly { key: ShortcutKey; labelKey: string }[] = [
  { key: "openSettings", labelKey: "shortcuts.actions.openSettings" },
  { key: "recheckConnections", labelKey: "shortcuts.actions.recheckConnections" },
  { key: "logout", labelKey: "shortcuts.actions.logout" },
  { key: "reload", labelKey: "shortcuts.actions.reload" },
  { key: "zoomIn", labelKey: "shortcuts.actions.zoomIn" },
  { key: "zoomOut", labelKey: "shortcuts.actions.zoomOut" },
  { key: "zoomReset", labelKey: "shortcuts.actions.zoomReset" },
  { key: "alwaysOnTop", labelKey: "shortcuts.actions.alwaysOnTop" },
  { key: "miniMode", labelKey: "shortcuts.actions.miniMode" },
  { key: "fullscreen", labelKey: "shortcuts.actions.fullscreen" },
  { key: "quit", labelKey: "shortcuts.actions.quit" },
];

const MODIFIER_ONLY_KEYS = new Set(["Control", "Shift", "Alt", "Meta"]);

function formatKeyEventToShortcut(event: KeyboardEvent<HTMLInputElement>): string | null {
  if (MODIFIER_ONLY_KEYS.has(event.key)) {
    return null;
  }

  let keyName = event.key;
  if (event.code === "NumpadAdd" || keyName === "+") {
    keyName = "+";
  } else if (event.code === "NumpadSubtract" || keyName === "-") {
    keyName = "-";
  } else if (event.code === "Numpad0" || event.code === "Digit0") {
    keyName = "0";
  } else if (keyName.length === 1) {
    keyName = keyName.toUpperCase();
  } else if (/^F\d{1,2}$/i.test(keyName)) {
    keyName = keyName.toUpperCase();
  }

  const parts: string[] = [];
  if (event.ctrlKey) parts.push("Ctrl");
  if (event.altKey) parts.push("Alt");
  // Do not force "Shift+" when the user typed "+" via Shift+= on AZERTY/QWERTY.
  if (event.shiftKey && keyName !== "+" && keyName !== "0") {
    parts.push("Shift");
  }
  parts.push(keyName);
  return parts.join("+");
}

export function ShortcutsSettings({ config, onUpdateConfig }: ShortcutsSettingsProps) {
  const { t } = useI18n();
  const shortcuts: ShortcutConfig = { ...DEFAULT_SHORTCUTS, ...config.shortcuts };
  const [recordingKey, setRecordingKey] = useState<ShortcutKey | "global" | null>(null);
  const [globalInput, setGlobalInput] = useState(config.globalToggleShortcut ?? "");

  useEffect(() => {
    setGlobalInput(config.globalToggleShortcut ?? "");
  }, [config.globalToggleShortcut]);

  const updateShortcut = (key: ShortcutKey, value: string) => {
    onUpdateConfig({
      shortcuts: {
        ...shortcuts,
        [key]: value.trim(),
      },
    });
  };

  const handleResetAll = () => {
    onUpdateConfig({
      shortcuts: { ...DEFAULT_SHORTCUTS },
      globalToggleShortcut: null,
    });
  };

  const handleRecordKeyDown = (
    event: KeyboardEvent<HTMLInputElement>,
    target: ShortcutKey | "global",
  ) => {
    event.preventDefault();
    event.stopPropagation();

    if (event.key === "Escape") {
      setRecordingKey(null);
      return;
    }

    if (event.key === "Backspace" || event.key === "Delete") {
      if (target === "global") {
        setGlobalInput("");
        onUpdateConfig({ globalToggleShortcut: null });
      } else {
        updateShortcut(target, "");
      }
      setRecordingKey(null);
      return;
    }

    const combo = formatKeyEventToShortcut(event);
    if (!combo) {
      return;
    }

    if (target === "global") {
      setGlobalInput(combo);
      onUpdateConfig({ globalToggleShortcut: combo });
    } else {
      updateShortcut(target, combo);
    }
    setRecordingKey(null);
  };

  return (
    <section className="settings-section">
      <div className="section-header">
        <div>
          <h2 className="section-title">{t("shortcuts.title")}</h2>
          <p className="section-description">{t("shortcuts.description")}</p>
        </div>
        <button type="button" className="btn btn-secondary btn-sm" onClick={handleResetAll}>
          {t("shortcuts.resetAllButton")}
        </button>
      </div>

      <div className="settings-card">
        <div className="setting-row">
          <div className="setting-info">
            <label htmlFor="shortcut-global-toggle" className="setting-label">
              {t("general.globalShortcutLabel")}
            </label>
            <p className="setting-description">{t("general.globalShortcutDescription")}</p>
          </div>
          <div className="setting-actions-row">
            <input
              id="shortcut-global-toggle"
              type="text"
              readOnly
              className="text-input shortcut-input"
              value={recordingKey === "global" ? t("shortcuts.pressKeys") : globalInput}
              placeholder="Ctrl+Alt+H"
              onFocus={() => setRecordingKey("global")}
              onBlur={() => setRecordingKey((cur) => (cur === "global" ? null : cur))}
              onKeyDown={(event) => handleRecordKeyDown(event, "global")}
            />
            {globalInput && (
              <button
                type="button"
                className="btn btn-ghost btn-sm"
                onClick={() => {
                  setGlobalInput("");
                  onUpdateConfig({ globalToggleShortcut: null });
                }}
              >
                {t("shortcuts.clearButton")}
              </button>
            )}
          </div>
        </div>
      </div>

      <div className="settings-card">
        {SHORTCUT_ITEMS.map(({ key, labelKey }) => {
          const currentValue = shortcuts[key];
          const defaultValue = DEFAULT_SHORTCUTS[key];
          const isModified = currentValue !== defaultValue;

          return (
            <div key={key} className="setting-row">
              <div className="setting-info">
                <label htmlFor={`shortcut-${key}`} className="setting-label">
                  {t(labelKey)}
                </label>
              </div>
              <div className="setting-actions-row">
                <input
                  id={`shortcut-${key}`}
                  type="text"
                  readOnly
                  className="text-input shortcut-input"
                  value={recordingKey === key ? t("shortcuts.pressKeys") : currentValue}
                  placeholder={t("shortcuts.unassigned")}
                  onFocus={() => setRecordingKey(key)}
                  onBlur={() => setRecordingKey((cur) => (cur === key ? null : cur))}
                  onKeyDown={(event) => handleRecordKeyDown(event, key)}
                />
                <button
                  type="button"
                  className="btn btn-ghost btn-sm"
                  disabled={!isModified}
                  onClick={() => updateShortcut(key, defaultValue)}
                >
                  {t("shortcuts.resetButton")}
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}
