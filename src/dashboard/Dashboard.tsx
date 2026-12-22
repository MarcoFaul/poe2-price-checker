import { useState } from "react";
import type { Settings } from "../lib/api";
import { formatAmount } from "../lib/format";
import { useGameState, useLeagues, useOverview, useTracker } from "../lib/hooks";
import { useI18n } from "../i18n";
import { BuildGuide } from "./BuildGuide";
import { Economy } from "./Economy";
import { Maps } from "./Maps";
import { SettingsPanel } from "./SettingsPanel";
import { Statistics } from "./Statistics";
import { UpdateBanner } from "./UpdateBanner";

const TABS = ["maps", "statistics", "economy", "build", "settings"] as const;
type Tab = (typeof TABS)[number];

interface Props {
  settings: Settings;
  update: (patch: Partial<Settings>) => Promise<void>;
}

export function Dashboard({ settings, update }: Props) {
  const { locale, t } = useI18n();
  const [tab, setTab] = useState<Tab>("maps");
  const leagues = useLeagues();
  const game = useGameState();
  const tracker = useTracker();
  // The first league poe.ninja lists is the current challenge league.
  const league = settings.league ?? leagues[0]?.id ?? null;
  const currency = useOverview(league, "Currency");

  const gameLabel = !game.tracking
    ? t("header.noTracking")
    : game.running
      ? t("header.gameRunning")
      : t("header.gameNotFound");

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">
          <span className={`status-dot ${game.running ? "on" : ""}`} title={gameLabel} />
          <span className="brand-name">Exile Ledger</span>
        </div>

        <label className="field-inline">
          <span>{t("header.league")}</span>
          <select
            value={league ?? ""}
            onChange={(e) => update({ league: e.target.value })}
            disabled={leagues.length === 0}
          >
            {leagues.map((l) => (
              <option key={l.id} value={l.id}>
                {l.name}
              </option>
            ))}
          </select>
        </label>

        {currency.data && (
          <div className="rate-chip">
            1 Div = <b>{formatAmount(currency.data.exaltedPerDivine, locale)} Ex</b> ·{" "}
            <b>{formatAmount(currency.data.chaosPerDivine, locale)} Chaos</b>
          </div>
        )}

        <div className="spacer" />

        <span className="game-label">{gameLabel}</span>
        <label className="switch" title={settings.overlayHotkey}>
          <span>{t("header.hud")}</span>
          <input
            type="checkbox"
            checked={settings.overlayEnabled}
            onChange={(e) => update({ overlayEnabled: e.target.checked })}
          />
          <span className="switch-track" />
        </label>
      </header>

      <UpdateBanner />

      <nav className="tabs">
        {TABS.map((id) => (
          <button key={id} className={tab === id ? "active" : ""} onClick={() => setTab(id)}>
            {t(`tab.${id}`)}
          </button>
        ))}
      </nav>

      <main className="content">
        {tab === "maps" && <Maps tracker={tracker} rates={currency.data} settings={settings} />}
        {tab === "statistics" && (
          <Statistics tracker={tracker} rates={currency.data} settings={settings} />
        )}
        {tab === "economy" && <Economy league={league} settings={settings} update={update} />}
        {tab === "build" && <BuildGuide settings={settings} />}
        {tab === "settings" && <SettingsPanel settings={settings} update={update} />}
      </main>
    </div>
  );
}
