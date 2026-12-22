import { useState } from "react";
import { api, type ModAdvice, type Settings, type SlotAdvice } from "../lib/api";
import { formatAmount } from "../lib/format";
import { useBuild } from "../lib/hooks";
import { useI18n } from "../i18n";
import type { MessageKey } from "../i18n/en";

const ERRORS = ["notGuide", "timeout", "noBuild"];

function ModLine({ mod }: { mod: ModAdvice }) {
  const { locale, t } = useI18n();
  const numbers =
    mod.state === "low" && mod.have !== null && mod.want !== null
      ? t("build.have", {
          have: formatAmount(mod.have, locale),
          want: formatAmount(mod.want, locale),
        })
      : null;
  return (
    <li className={`build-mod ${mod.state}`}>
      <span className="build-mark" title={t(`build.state.${mod.state}` as MessageKey)} />
      <span className="build-mod-text">{mod.text}</span>
      {numbers && <span className="build-mod-note">{numbers}</span>}
      {mod.damage && <span className="build-damage">{t("build.damage")}</span>}
    </li>
  );
}

function Slot({ advice, rank }: { advice: SlotAdvice; rank: number | null }) {
  const { t } = useI18n();
  const [searching, setSearching] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const search = async () => {
    setSearching(true);
    setFailed(null);
    try {
      await api.openTrade(advice.slot);
    } catch (err) {
      setFailed(t(String(err) === "limited" ? "overlay.gear.limited" : "overlay.gear.failed"));
    } finally {
      setSearching(false);
    }
  };
  const recorded = advice.wornName !== null;
  return (
    <article className={`panel build-slot ${rank === 1 ? "next" : ""}`}>
      <header>
        {rank !== null && <span className="build-rank">{rank}</span>}
        <div className="build-names">
          <h2>
            {t(`build.slot.${advice.slot}` as MessageKey)}
            {rank === 1 && <span className="build-next">{t("build.next")}</span>}
          </h2>
          <p>
            <span className="muted">{t("build.guide")}</span> {advice.targetName}
            {advice.targetUnique && <span className="build-unique">{t("build.unique")}</span>}
          </p>
          <p>
            <span className="muted">{t("build.yours")}</span>{" "}
            {advice.wornName ?? <i className="muted">{t("build.notRecorded")}</i>}
          </p>
        </div>
        {recorded && (
          <div className="build-covered" title={t("build.covered.hint")}>
            <b>{Math.round(advice.covered * 100)} %</b>
            <span className="muted">{t("build.covered")}</span>
          </div>
        )}
      </header>
      <ul>
        {advice.mods.map((mod, i) => (
          <ModLine key={i} mod={recorded ? mod : { ...mod, state: "unknown" }} />
        ))}
      </ul>
      <footer>
        {advice.searchable && (
          <button onClick={search} disabled={searching}>
            {t("build.trade")}
          </button>
        )}
        {recorded && (
          <button className="ghost" onClick={() => api.forgetWorn(advice.slot)}>
            {t("build.forget")}
          </button>
        )}
        {failed && <span className="error">{failed}</span>}
      </footer>
    </article>
  );
}

export function BuildGuide({ settings }: { settings: Settings }) {
  const { t } = useI18n();
  const build = useBuild();
  const [url, setUrl] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = async (address: string) => {
    setBusy(true);
    setError(null);
    try {
      await api.importBuild(address);
      setUrl("");
    } catch (err) {
      const code = String(err);
      setError(ERRORS.includes(code) ? t(`build.error.${code}` as MessageKey) : code);
    } finally {
      setBusy(false);
    }
  };

  const importer = (
    <form
      className="build-import"
      onSubmit={(e) => {
        e.preventDefault();
        if (url.trim()) void load(url);
      }}
    >
      <input
        type="url"
        placeholder="https://mobalytics.gg/poe-2/builds/…"
        value={url}
        onChange={(e) => setUrl(e.target.value)}
        disabled={busy}
      />
      <button className="primary" disabled={busy || !url.trim()}>
        {busy ? t("build.loading") : t("build.load")}
      </button>
    </form>
  );

  if (!build) {
    return (
      <div className="build">
        <section className="panel build-intro">
          <h1>{t("build.title")}</h1>
          <p>{t("build.intro")}</p>
          {importer}
          {error && <p className="error">{error}</p>}
        </section>
      </div>
    );
  }

  const recorded = build.advice.filter((slot) => slot.wornName !== null);
  const open = build.advice.filter((slot) => slot.wornName === null);
  return (
    <div className="build">
      <section className="panel build-head">
        <div className="build-title">
          <h1>{build.name}</h1>
          <label className="field-inline">
            <span>{t("build.variant")}</span>
            <select value={build.active} onChange={(e) => api.setBuildVariant(e.target.value)}>
              {build.variants.map((variant) => (
                <option key={variant.id} value={variant.id}>
                  {variant.title}
                </option>
              ))}
            </select>
          </label>
          <div className="spacer" />
          <button onClick={() => load(build.url)} disabled={busy}>
            {busy ? t("build.loading") : t("build.reload")}
          </button>
          <button className="ghost" onClick={() => api.removeBuild()} disabled={busy}>
            {t("build.remove")}
          </button>
        </div>
        <p className="muted">{t("build.howto", { hotkey: settings.wornHotkey })}</p>
        <p className="muted">{t("build.caveat")}</p>
        {error && <p className="error">{error}</p>}
        {!build.ready && <p className="hint">{t("build.notReady")}</p>}
      </section>

      <div className="build-slots">
        {recorded.map((slot, i) => (
          <Slot key={slot.slot} advice={slot} rank={slot.need > 0 ? i + 1 : null} />
        ))}
        {open.map((slot) => (
          <Slot key={slot.slot} advice={slot} rank={null} />
        ))}
      </div>
    </div>
  );
}
