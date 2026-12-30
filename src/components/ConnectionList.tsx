import { useState } from "react";
import { useI18n } from "../i18n";
import { moveItemDown, moveItemUp, reorderItems } from "../lib/reorder";
import { sendWol } from "../lib/tauri";
import type { ConnectionProfile, ProbeResult } from "../types/config";
import { ConnectionModal } from "./ConnectionModal";

export interface ConnectionListProps {
  connections: ConnectionProfile[];
  activeProfileId: string | null;
  onChangeConnections: (next: ConnectionProfile[]) => void;
  onTestConnection: (profile: ConnectionProfile) => Promise<ProbeResult>;
  onConnectProfile: (profileId: string) => Promise<void>;
}

interface TestState {
  loading: boolean;
  result?: ProbeResult;
}

export function ConnectionList({
  connections,
  activeProfileId,
  onChangeConnections,
  onTestConnection,
  onConnectProfile,
}: ConnectionListProps) {
  const { t } = useI18n();
  const [modalOpen, setModalOpen] = useState(false);
  const [editingProfile, setEditingProfile] = useState<ConnectionProfile | null>(null);
  const [dragIndex, setDragIndex] = useState<number | null>(null);
  const [dragOverIndex, setDragOverIndex] = useState<number | null>(null);
  const [testStates, setTestStates] = useState<Record<string, TestState>>({});
  const [wolStates, setWolStates] = useState<Record<string, string>>({});
  const [connectingId, setConnectingId] = useState<string | null>(null);

  const handleOpenAdd = () => {
    setEditingProfile(null);
    setModalOpen(true);
  };

  const handleOpenEdit = (profile: ConnectionProfile) => {
    setEditingProfile(profile);
    setModalOpen(true);
  };

  const handleSaveProfile = (profile: ConnectionProfile) => {
    const exists = connections.some((item) => item.id === profile.id);
    const next = exists
      ? connections.map((item) => (item.id === profile.id ? profile : item))
      : [...connections, profile];

    onChangeConnections(next);
    setModalOpen(false);
    setEditingProfile(null);
  };

  const handleDeleteProfile = (profile: ConnectionProfile) => {
    const confirmed = window.confirm(t("connections.confirmDelete", { name: profile.name }));
    if (!confirmed) {
      return;
    }
    onChangeConnections(connections.filter((item) => item.id !== profile.id));
  };

  const handleToggleEnabled = (profileId: string, enabled: boolean) => {
    onChangeConnections(
      connections.map((item) => (item.id === profileId ? { ...item, enabled } : item)),
    );
  };

  const handleTest = async (profile: ConnectionProfile) => {
    setTestStates((prev) => ({
      ...prev,
      [profile.id]: { loading: true },
    }));

    try {
      const result = await onTestConnection(profile);
      setTestStates((prev) => ({
        ...prev,
        [profile.id]: { loading: false, result },
      }));
    } catch (error) {
      setTestStates((prev) => ({
        ...prev,
        [profile.id]: {
          loading: false,
          result: {
            reachable: false,
            error: error instanceof Error ? error.message : String(error),
          },
        },
      }));
    }
  };

  const handleConnect = async (profileId: string) => {
    setConnectingId(profileId);
    try {
      await onConnectProfile(profileId);
    } finally {
      setConnectingId(null);
    }
  };

  const handleApplySuggestedUrl = (profileId: string, suggestedUrl: string) => {
    onChangeConnections(
      connections.map((item) => (item.id === profileId ? { ...item, url: suggestedUrl } : item)),
    );
    setTestStates((prev) => {
      const next = { ...prev };
      delete next[profileId];
      return next;
    });
  };

  const handleSendWol = async (profile: ConnectionProfile) => {
    if (!profile.wolMac) {
      return;
    }
    setWolStates((prev) => ({ ...prev, [profile.id]: t("connections.wolSending") }));
    try {
      await sendWol(profile.wolMac, profile.wolBroadcast);
      setWolStates((prev) => ({ ...prev, [profile.id]: t("connections.wolSent") }));
    } catch (error) {
      setWolStates((prev) => ({
        ...prev,
        [profile.id]: error instanceof Error ? error.message : String(error),
      }));
    }
  };

  return (
    <section className="settings-section">
      <div className="section-header">
        <div>
          <h2 className="section-title">{t("connections.title")}</h2>
          <p className="section-description">{t("connections.description")}</p>
        </div>
        <button type="button" className="btn btn-primary" onClick={handleOpenAdd}>
          {t("connections.addButton")}
        </button>
      </div>

      {connections.length === 0 ? (
        <div className="empty-card">
          <h3 className="empty-title">{t("connections.emptyTitle")}</h3>
          <p className="empty-description">{t("connections.emptyDescription")}</p>
          <button type="button" className="btn btn-primary" onClick={handleOpenAdd}>
            {t("connections.addButton")}
          </button>
        </div>
      ) : (
        <ul className="connection-list">
          {connections.map((profile, index) => {
            const isActive = activeProfileId === profile.id;
            const testState = testStates[profile.id];
            const isConnecting = connectingId === profile.id;
            const isDropTarget = dragOverIndex === index && dragIndex !== index;

            return (
              <li
                key={profile.id}
                className={[
                  "connection-card",
                  !profile.enabled ? "connection-card--disabled" : "",
                  isActive ? "connection-card--active" : "",
                  isDropTarget ? "connection-card--drop-target" : "",
                ]
                  .filter(Boolean)
                  .join(" ")}
                draggable
                onDragStart={(event) => {
                  setDragIndex(index);
                  event.dataTransfer.effectAllowed = "move";
                  event.dataTransfer.setData("text/plain", String(index));
                }}
                onDragOver={(event) => {
                  event.preventDefault();
                  event.dataTransfer.dropEffect = "move";
                  if (dragOverIndex !== index) {
                    setDragOverIndex(index);
                  }
                }}
                onDragLeave={() => {
                  if (dragOverIndex === index) {
                    setDragOverIndex(null);
                  }
                }}
                onDrop={(event) => {
                  event.preventDefault();
                  if (dragIndex !== null && dragIndex !== index) {
                    onChangeConnections(reorderItems(connections, dragIndex, index));
                  }
                  setDragIndex(null);
                  setDragOverIndex(null);
                }}
                onDragEnd={() => {
                  setDragIndex(null);
                  setDragOverIndex(null);
                }}
              >
                <div className="connection-card-top">
                  <div className="connection-left">
                    <span
                      className="drag-handle"
                      title={t("connections.dragHandle")}
                      aria-hidden="true"
                    >
                      ::
                    </span>

                    <div className="reorder-buttons">
                      <button
                        type="button"
                        className="icon-btn"
                        aria-label={`${t("connections.moveUp")}: ${profile.name}`}
                        title={t("connections.moveUp")}
                        disabled={index === 0}
                        onClick={() => onChangeConnections(moveItemUp(connections, index))}
                      >
                        ^
                      </button>
                      <button
                        type="button"
                        className="icon-btn"
                        aria-label={`${t("connections.moveDown")}: ${profile.name}`}
                        title={t("connections.moveDown")}
                        disabled={index === connections.length - 1}
                        onClick={() => onChangeConnections(moveItemDown(connections, index))}
                      >
                        v
                      </button>
                    </div>

                    <div className="connection-meta">
                      <div className="connection-title-row">
                        <span className="priority-pill">
                          {t("connections.priorityLabel", { index: index + 1 })}
                        </span>
                        <span className="connection-name">{profile.name}</span>
                        {isActive && (
                          <span className="badge badge--active">
                            {t("connections.activeBadge")}
                          </span>
                        )}
                        {!profile.enabled && (
                          <span className="badge badge--muted">
                            {t("connections.disabledBadge")}
                          </span>
                        )}
                      </div>
                      <div className="connection-url">
                        {profile.url}
                        {profile.startPath ? ` (${profile.startPath})` : ""}
                        {typeof profile.timeoutMs === "number" ? ` [${profile.timeoutMs} ms]` : ""}
                      </div>
                    </div>
                  </div>

                  <label
                    className="switch"
                    aria-label={t("connections.enableLabel", { name: profile.name })}
                  >
                    <input
                      type="checkbox"
                      checked={profile.enabled}
                      onChange={(event) => handleToggleEnabled(profile.id, event.target.checked)}
                    />
                    <span className="switch-track" />
                  </label>
                </div>

                <div className="connection-card-footer">
                  <div className="connection-test-status">
                    {testState?.result && (
                      <span
                        className={`probe-badge ${
                          testState.result.reachable
                            ? "probe-badge--reachable"
                            : "probe-badge--unreachable"
                        }`}
                        title={testState.result.error ?? undefined}
                      >
                        {testState.result.reachable
                          ? typeof testState.result.latencyMs === "number"
                            ? t("connections.testReachable", { ms: testState.result.latencyMs })
                            : t("connections.testReachableNoLatency")
                          : t("connections.testUnreachable")}
                      </span>
                    )}
                    {testState?.result && !testState.result.reachable && (
                      <div className="probe-diagnosis">
                        <span className="probe-diagnosis-hint">
                          {t(`connections.errors.${testState.result.errorCode ?? "unknown"}`)}
                        </span>
                        {testState.result.suggestedUrl && (
                          <div className="probe-suggestion">
                            <span>
                              {t("connections.suggestedUrlNotice", {
                                url: testState.result.suggestedUrl,
                              })}
                            </span>
                            <button
                              type="button"
                              className="btn btn-primary btn-sm"
                              onClick={() =>
                                handleApplySuggestedUrl(profile.id, testState.result!.suggestedUrl!)
                              }
                            >
                              {t("connections.useSuggestedUrlButton")}
                            </button>
                          </div>
                        )}
                      </div>
                    )}
                    {wolStates[profile.id] && (
                      <span className="badge badge--muted">{wolStates[profile.id]}</span>
                    )}
                  </div>

                  <div className="connection-actions">
                    {profile.wolMac && (
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        onClick={() => void handleSendWol(profile)}
                      >
                        {t("connections.wolButton")}
                      </button>
                    )}
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      onClick={() => void handleTest(profile)}
                      disabled={Boolean(testState?.loading)}
                    >
                      {testState?.loading
                        ? t("connections.testingButton")
                        : t("connections.testButton")}
                    </button>
                    <button
                      type="button"
                      className="btn btn-secondary btn-sm"
                      onClick={() => void handleConnect(profile.id)}
                      disabled={isConnecting}
                    >
                      {isConnecting
                        ? t("connections.connectingButton")
                        : t("connections.connectButton")}
                    </button>
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      onClick={() => handleOpenEdit(profile)}
                    >
                      {t("connections.editButton")}
                    </button>
                    <button
                      type="button"
                      className="btn btn-danger btn-sm"
                      onClick={() => handleDeleteProfile(profile)}
                    >
                      {t("connections.deleteButton")}
                    </button>
                  </div>
                </div>
              </li>
            );
          })}
        </ul>
      )}

      {modalOpen && (
        <ConnectionModal
          initialProfile={editingProfile}
          onCancel={() => {
            setModalOpen(false);
            setEditingProfile(null);
          }}
          onSave={handleSaveProfile}
        />
      )}
    </section>
  );
}
