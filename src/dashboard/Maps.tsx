import { useState } from "react";
import { api, type MapRun, type Overview, type Settings, type TrackerSnapshot } from "../lib/api";
import { formatPrice, toPrice } from "../lib/format";
import { formatDuration, runProfit } from "../lib/stats";
import { useI18n } from "../i18n";

interface Props {
  tracker: TrackerSnapshot;
  rates: Overview | null;
  settings: Settings;
}

export function Maps({ tracker, rates, settings }: Props) {
  const { locale, t } = useI18n();
  const [selectedId, setSelectedId] = useState<number | null>(null);

  const price = (divine: number) =>
    formatPrice(
      toPrice(divine, settings.displayCurrency, rates ?? { exaltedPerDivine: 0, chaosPerDivine: 0 }),
      locale,
    );

  if (tracker.runs.length === 0) {
    return (
      <section className="panel empty-state">
        {t(tracker.logFound ? "maps.noRuns" : "maps.logMissing")}
      </section>
    );
  }

  const newest = tracker.runs[0];
  const selected = tracker.runs.find((run) => run.id === selectedId) ?? newest;
  const isNewest = selected.id === newest.id;
  const live = isNewest && tracker.inMap;
  const seconds = isNewest ? tracker.elapsedSecs : selected.durationSecs;
  const loot = [...selected.loot].sort(
    (a, b) => b.quantity * b.unitDivine - a.quantity * a.unitDivine,
  );

  // Group the history by day, newest day first (runs already are).
  const days: { day: string; runs: MapRun[] }[] = [];
  for (const run of tracker.runs) {
    const last = days[days.length - 1];
    if (last && last.day === run.day) last.runs.push(run);
    else days.push({ day: run.day, runs: [run] });
  }
  const dayLabel = (day: string) =>
    new Date(`${day}T12:00:00`).toLocaleDateString(locale, {
      weekday: "short",
      day: "numeric",
      month: "short",
    });

  return (
    <div className="maps">
      <section className="panel run-detail">
        <header>
          <div>
            <div className="eyebrow">
              {live ? t("maps.inMap") : isNewest ? t("maps.lastMap") : dayLabel(selected.day)}
              {live && <span className="live-dot" />}
            </div>
            <h1>{selected.name}</h1>
            <div className="muted">{t("maps.level", { level: selected.level })}</div>
          </div>
          <button
            className="ghost"
            disabled={live}
            onClick={() => {
              api.deleteRun(selected.id);
              setSelectedId(null);
            }}
          >
            {t("maps.deleteRun")}
          </button>
        </header>

        <div className="tiles">
          <div className="tile accent">
            <span>{t("maps.profit")}</span>
            <b>{price(runProfit(selected))}</b>
          </div>
          <div className="tile">
            <span>{t("maps.time")}</span>
            <b>{formatDuration(seconds)}</b>
          </div>
          <div className="tile">
            <span>{t("maps.deaths")}</span>
            <b>{selected.deaths}</b>
          </div>
        </div>

        <h2>{t("maps.loot")}</h2>
        {loot.length === 0 ? (
          <p className="hint">{t("maps.noLoot", { hotkey: settings.lootHotkey })}</p>
        ) : (
          <ul className="loot-list">
            {loot.map((item) => (
              <li key={item.name}>
                {item.image ? <img src={item.image} alt="" /> : <span className="img-placeholder" />}
                <span className="loot-name">
                  {item.name}
                  <small>
                    {item.quantity} × {price(item.unitDivine)}
                  </small>
                </span>
                <span className="value">{price(item.quantity * item.unitDivine)}</span>
                <button
                  className="ghost"
                  title={t("maps.remove")}
                  aria-label={`${t("maps.remove")}: ${item.name}`}
                  onClick={() => api.removeLoot(selected.id, item.name)}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="panel history">
        <h2>{t("maps.history")}</h2>
        <div className="history-scroll">
          {days.map(({ day, runs }) => (
            <div key={day}>
              <div className="day-head">
                <span>{dayLabel(day)}</span>
                <span>
                  {t("maps.runsOfDay", { count: runs.length })} ·{" "}
                  {price(runs.reduce((sum, run) => sum + runProfit(run), 0))}
                </span>
              </div>
              {runs.map((run) => (
                <button
                  key={run.id}
                  className={`history-row ${run.id === selected.id ? "active" : ""}`}
                  onClick={() => setSelectedId(run.id)}
                >
                  <span className="level-tag">{run.level}</span>
                  <span className="history-name">{run.name}</span>
                  <span className="muted">
                    {formatDuration(run.id === newest.id ? tracker.elapsedSecs : run.durationSecs)}
                  </span>
                  <span className="value">{run.loot.length ? price(runProfit(run)) : "–"}</span>
                </button>
              ))}
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
