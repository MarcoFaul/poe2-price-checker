import { useMemo, useState } from "react";
import { CATEGORIES, type Category, type DisplayCurrency, type Settings } from "../lib/api";
import { formatAmount, formatPrice, toPrice } from "../lib/format";
import { useOverview } from "../lib/hooks";
import { useI18n } from "../i18n";
import { Sparkline } from "./Sparkline";

type SortKey = "name" | "value" | "volume" | "change";

interface Props {
  league: string | null;
  settings: Settings;
  update: (patch: Partial<Settings>) => Promise<void>;
}

const CURRENCIES: DisplayCurrency[] = ["auto", "divine", "exalted", "chaos"];

export function Economy({ league, settings, update }: Props) {
  const { locale, t } = useI18n();
  const [category, setCategory] = useState<Category>("Currency");
  const [search, setSearch] = useState("");
  const [sort, setSort] = useState<{ key: SortKey; desc: boolean }>({ key: "value", desc: true });
  const { data, loading, error, refresh } = useOverview(league, category);

  const rows = useMemo(() => {
    if (!data) return [];
    const needle = search.trim().toLowerCase();
    const filtered = needle
      ? data.entries.filter((e) => e.name.toLowerCase().includes(needle))
      : data.entries.slice();
    const direction = sort.desc ? -1 : 1;
    return filtered.sort((a, b) => {
      switch (sort.key) {
        case "name":
          return direction * a.name.localeCompare(b.name);
        case "volume":
          return direction * (a.volume - b.volume);
        case "change":
          return direction * ((a.change7d ?? 0) - (b.change7d ?? 0));
        default:
          return direction * (a.divine - b.divine);
      }
    });
  }, [data, search, sort]);

  const sortBy = (key: SortKey) =>
    setSort((current) => ({ key, desc: current.key === key ? !current.desc : key !== "name" }));
  const arrow = (key: SortKey) => (sort.key === key ? (sort.desc ? " ▼" : " ▲") : "");

  const time = data
    ? new Date(data.fetchedAt * 1000).toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" })
    : "";

  return (
    <div className="economy">
      <aside className="panel categories">
        <h2>{t("economy.categories")}</h2>
        {CATEGORIES.map((id) => (
          <button
            key={id}
            className={id === category ? "active" : ""}
            onClick={() => setCategory(id)}
          >
            {t(`category.${id}`)}
          </button>
        ))}
      </aside>

      <section className="panel prices">
        <div className="toolbar">
          <h1>
            {t(`category.${category}`)}
            {data && <span className="count">{rows.length}</span>}
          </h1>
          <input
            type="search"
            placeholder={t("economy.search")}
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
          <select
            value={settings.displayCurrency}
            onChange={(e) => update({ displayCurrency: e.target.value as DisplayCurrency })}
            aria-label={t("settings.displayCurrency")}
          >
            {CURRENCIES.map((id) => (
              <option key={id} value={id}>
                {t(`currency.${id}`)}
              </option>
            ))}
          </select>
          <button onClick={refresh} disabled={loading}>
            {t("economy.refresh")}
          </button>
        </div>

        {data && (
          <p className={`snapshot ${data.stale ? "stale" : ""}`}>
            {t(data.stale ? "economy.stale" : "economy.updated", { time })}
            <span className="source"> · {t("economy.source")}</span>
          </p>
        )}
        {error && <p className="error">{t("economy.error", { error })}</p>}
        {!data && loading && <p className="hint">{t("economy.loading")}</p>}

        {data && (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th onClick={() => sortBy("name")}>{t("economy.item") + arrow("name")}</th>
                  <th className="num" onClick={() => sortBy("value")}>
                    {t("economy.value") + arrow("value")}
                  </th>
                  <th className="num" onClick={() => sortBy("volume")}>
                    {t("economy.volume") + arrow("volume")}
                  </th>
                  <th className="num" onClick={() => sortBy("change")}>
                    {t("economy.last7days") + arrow("change")}
                  </th>
                </tr>
              </thead>
              <tbody>
                {rows.map((entry) => {
                  const change = entry.change7d;
                  const trend = change == null || change === 0 ? "flat" : change > 0 ? "up" : "down";
                  return (
                    <tr key={entry.id}>
                      <td className="item">
                        {entry.image ? (
                          <img src={entry.image} alt="" loading="lazy" />
                        ) : (
                          <span className="img-placeholder" />
                        )}
                        {entry.name}
                      </td>
                      <td className="num value">
                        {formatPrice(toPrice(entry.divine, settings.displayCurrency, data), locale)}
                      </td>
                      <td className="num muted">{formatAmount(entry.volume, locale)} Div</td>
                      <td className="num trend">
                        <Sparkline data={entry.sparkline} trend={trend} />
                        <span className={`change ${trend}`}>
                          {change == null
                            ? "–"
                            : `${change > 0 ? "+" : ""}${formatAmount(change, locale)}%`}
                        </span>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
            {rows.length === 0 && <p className="hint">{t("economy.empty")}</p>}
          </div>
        )}
      </section>
    </div>
  );
}
