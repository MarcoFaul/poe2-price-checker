import { useEffect, useState } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { useI18n } from "../i18n";

/**
 * Checks GitHub releases for a newer signed build once at start-up and
 * offers to install it. Stays silent when there is none or the check fails
 * (offline, development build).
 */
export function UpdateBanner() {
  const { t } = useI18n();
  const [update, setUpdate] = useState<Update | null>(null);
  const [installing, setInstalling] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    check()
      .then((found) => active && found && setUpdate(found))
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, []);

  if (!update) return null;

  const install = async () => {
    setInstalling(true);
    setError(null);
    try {
      await update.downloadAndInstall();
      await relaunch();
    } catch (err) {
      setError(String(err));
      setInstalling(false);
    }
  };

  return (
    <div className="update-banner" role="status">
      <span>{t("update.available", { version: update.version })}</span>
      <button className="primary" onClick={install} disabled={installing}>
        {t(installing ? "update.installing" : "update.install")}
      </button>
      {error && <span className="error">{t("update.failed", { error })}</span>}
    </div>
  );
}
