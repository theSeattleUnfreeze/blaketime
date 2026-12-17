import { useEffect, useRef, useState, type ReactNode } from "react";
import type { AppInfo, Snapshot } from "@blaketime/contracts";
import type { DashboardClient } from "../transport/client";
import type { Preferences } from "../format";
import { withDeadline } from "../deadline";
import { errorText, t } from "../messages";
import { Dialog } from "./Dialog";

const settingsDeadlineMs = 12_000;
export function NodeSettings({
  info,
  snapshot,
  client,
  close,
  refresh,
  preferences,
  setPreferences,
  children,
}: {
  info: AppInfo | null;
  snapshot: Snapshot | null;
  client: DashboardClient;
  close: () => void;
  refresh: () => void;
  preferences: Preferences;
  setPreferences: (value: Preferences) => void;
  children?: ReactNode;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const active = useRef(true);
  useEffect(() => {
    active.current = true;
    return () => {
      active.current = false;
    };
  }, []);
  async function action(operation: (signal: AbortSignal) => Promise<void>) {
    if (!active.current) return;
    setBusy(true);
    setError(null);
    const controller = new AbortController();
    try {
      await withDeadline(operation, controller.signal, settingsDeadlineMs);
      if (!active.current) return;
      refresh();
    } catch (cause) {
      if (!active.current) return;
      setError(cause);
    } finally {
      if (active.current) setBusy(false);
    }
  }
  const networkLabel =
    snapshot?.network === "main" ||
    snapshot?.network === "testnet4" ||
    snapshot?.network === "regtest"
      ? t(`chain.${snapshot.network}`)
      : (snapshot?.network ?? "—");
  return (
    <Dialog title={t("settings.title")} close={close}>
      <section className="settings-section">
        <h3>{t("settings.node")}</h3>
        <dl className="settings-values">
          <dt>{t("settings.nodeLabel")}</dt>
          <dd>{snapshot?.label || t("settings.defaultNode")}</dd>
          <dt>{t("settings.network")}</dt>
          <dd>{networkLabel}</dd>
        </dl>
        <p>
          {t(info?.desktop ? "settings.desktopManaged" : "settings.managed")}
        </p>
        <div className="actions">
          <button
            disabled={busy}
            onClick={() => void action((signal) => client.check(signal))}
          >
            {t(busy ? "status.checking" : "settings.check")}
          </button>
          {client.chooseConfig && (
            <button
              className="primary"
              disabled={busy}
              onClick={() =>
                void action((signal) => client.chooseConfig!(signal))
              }
            >
              {t("settings.chooseConfig")}
            </button>
          )}
        </div>
        {error != null && (
          <p className="error" role="alert">
            {errorText(error)}
          </p>
        )}
      </section>
      <section className="settings-section">
        <h3>{t("settings.display")}</h3>
        <label>
          {t("settings.timezone")}
          <select
            value={preferences.zone}
            onChange={(e) =>
              setPreferences({
                ...preferences,
                zone: e.target.value === "UTC" ? "UTC" : "local",
              })
            }
          >
            <option value="local">{t("settings.local")}</option>
            <option value="UTC">{t("settings.utc")}</option>
          </select>
        </label>
        <label>
          {t("settings.clockFormat")}
          <select
            value={preferences.hour12 ? "12" : "24"}
            onChange={(e) =>
              setPreferences({
                ...preferences,
                hour12: e.target.value === "12",
              })
            }
          >
            <option value="12">{t("settings.twelveHour")}</option>
            <option value="24">{t("settings.twentyFourHour")}</option>
          </select>
        </label>
      </section>
      {children}
      <footer className="settings-footer">
        <p>{t("settings.trust")}</p>
        <p>
          {t(info?.desktop ? "settings.desktopPrivacy" : "settings.privacy")}
        </p>
        <span>{t("app.version", { version: info?.version ?? "—" })}</span>
      </footer>
    </Dialog>
  );
}
