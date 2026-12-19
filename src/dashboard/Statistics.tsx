import { useMemo, useState } from "react";
import type { Overview, Settings, TrackerSnapshot } from "../lib/api";
import { formatPrice, toPrice } from "../lib/format";
import {
  filterRuns,
  formatDuration,
  localDay,
  profitByDay,
  runProfit,
  summarize,
  topDrops,
  type Period,
} from "../lib/stats";
import { useI18n } from "../i18n";

interface Props {
  tracker: TrackerSnapshot;
  rates: Overview | null;
  settings: Settings;
}

const PERIODS: Period[] = ["today", "7d", "30d", "all"];

export function Statistics({ tracker, rates, settings }: Props) {
  const { locale, t } = useI18n();
  const [period, setPeriod] = useState<Period>("7d");

  const price = (divine: number) =>
    formatPrice(
      toPrice(divine, settings.displayCurrency, rates ?? { exaltedPerDivine: 0, chaosPerDivine: 0 }),
      locale,
    );

  const { summary, days, drops } = useMemo(() => {
    const runs = filterRuns(tracker.runs, period, localDay(new Date()));
    return { summary: summarize(runs), days: profitByDay(runs).slice(-14), drops: topDrops(runs, 10) };
  }, [tracker.runs, period]);

  const maxDay = Math.max(...days.map((d) => d.profit), 0);

  return (
    <div className="stats">
      <div className="period">
        {PERIODS.map((id) => (
          <button key={id} className={id === period ? "active" : ""} onClick={() => setPeriod(id)}>
            {t(`stats.period.${id}`)}
          </button>
        ))}
      </div>

      <div className="tiles">
        <div className="tile accent">
          <span>{t("stats.totalProfit")}</span>
          <b>{price(summary.profit)}</b>
        </div>
        <div className="tile">
          <span>{t("stats.maps")}</span>
          <b>{summary.maps}</b>
        </div>
        <div className="tile">
          <span>{t("stats.avgTime")}</span>
          <b>{formatDuration(summary.avgSecs)}</b>
        </div>
        <div className="tile">
          <span>{t("stats.divPerHour")}</span>
          <b>{price(summary.divPerHour)}</b>
        </div>
        <div className="tile">
          <span>{t("stats.bestMap")}</span>
          <b>{summary.best ? price(runProfit(summary.best)) : "–"}</b>
          {summary.best && <small>{summary.best.name}</small>}
        </div>
      </div>

      {summary.maps === 0 ? (
        <section className="panel empty-state">{t("stats.empty")}</section>
      ) : (
        <div className="stats-grid">
          <section className="panel">
            <h2>{t("stats.profitByDay")}</h2>
            <div className="bars">
              {days.map((day) => (
                <div key={day.day} className="bar-col" title={`${day.day}: ${price(day.profit)}`}>
                  <span className="bar-value">{day.profit > 0 ? price(day.profit) : ""}</span>
                  <div
                    className="bar"
                    style={{ height: `${maxDay > 0 ? Math.max((day.profit / maxDay) * 100, 2) : 2}%` }}
                  />
                  <span className="bar-label">
                    {new Date(`${day.day}T12:00:00`).toLocaleDateString(locale, {
                      day: "numeric",
                      month: "numeric",
                    })}
                  </span>
                </div>
              ))}
            </div>
          </section>

          <section className="panel">
            <h2>{t("stats.topDrops")}</h2>
            {drops.length === 0 ? (
              <p className="hint">{t("maps.noLoot", { hotkey: settings.lootHotkey })}</p>
            ) : (
              <ul className="loot-list">
                {drops.map((drop) => (
                  <li key={drop.name}>
                    {drop.image ? <img src={drop.image} alt="" /> : <span className="img-placeholder" />}
                    <span className="loot-name">
                      {drop.name}
                      <small>×{drop.quantity}</small>
                    </span>
                    <span className="value">{price(drop.total)}</span>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>
      )}
    </div>
  );
}
