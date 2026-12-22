import { useEffect, useState } from "react";
import type { DisplayCurrency, Language, Settings } from "../lib/api";
import { LOCALES, useI18n } from "../i18n";
import type { MessageKey } from "../i18n/en";

interface Props {
  settings: Settings;
  update: (patch: Partial<Settings>) => Promise<void>;
}

/** Text settings that are saved together with the Save button. */
interface Draft {
  overlayHotkey: string;
  priceHotkey: string;
  lootHotkey: string;
  wornHotkey: string;
  gameWindowTitle: string;
  clientLogPath: string;
}

const toDraft = (s: Settings): Draft => ({
  overlayHotkey: s.overlayHotkey,
  priceHotkey: s.priceHotkey,
  lootHotkey: s.lootHotkey,
  wornHotkey: s.wornHotkey,
  gameWindowTitle: s.gameWindowTitle,
  clientLogPath: s.clientLogPath ?? "",
});

const FIELDS: { key: keyof Draft; label: MessageKey; hint: MessageKey }[] = [
  { key: "priceHotkey", label: "settings.priceHotkey", hint: "settings.priceHotkey.hint" },
  { key: "lootHotkey", label: "settings.lootHotkey", hint: "settings.lootHotkey.hint" },
  { key: "wornHotkey", label: "settings.wornHotkey", hint: "settings.wornHotkey.hint" },
  { key: "overlayHotkey", label: "settings.hotkey", hint: "settings.hotkey.hint" },
  { key: "gameWindowTitle", label: "settings.windowTitle", hint: "settings.windowTitle.hint" },
  { key: "clientLogPath", label: "settings.logPath", hint: "settings.logPath.hint" },
];

export function SettingsPanel({ settings, update }: Props) {
  const { t } = useI18n();
  const saved = toDraft(settings);
  const [draft, setDraft] = useState<Draft>(saved);
  const [status, setStatus] = useState<{ ok: boolean; text: string } | null>(null);

  // Follow changes made elsewhere while nothing is being edited.
  const savedKey = JSON.stringify(saved);
  useEffect(() => setDraft(JSON.parse(savedKey) as Draft), [savedKey]);

  const dirty = JSON.stringify(draft) !== savedKey;

  const save = async () => {
    try {
      await update({
        overlayHotkey: draft.overlayHotkey.trim(),
        priceHotkey: draft.priceHotkey.trim(),
        lootHotkey: draft.lootHotkey.trim(),
        wornHotkey: draft.wornHotkey.trim(),
        gameWindowTitle: draft.gameWindowTitle.trim(),
        clientLogPath: draft.clientLogPath.trim() || null,
      });
      setStatus({ ok: true, text: t("settings.saved") });
    } catch (err) {
      setStatus({ ok: false, text: t("settings.error", { error: String(err) }) });
    }
  };

  return (
    <section className="panel settings">
      <label className="field">
        <span>{t("settings.language")}</span>
        <select
          value={settings.language}
          onChange={(e) => update({ language: e.target.value as Language })}
        >
          <option value="auto">{t("settings.language.auto")}</option>
          {LOCALES.map((l) => (
            <option key={l.id} value={l.id}>
              {l.label}
            </option>
          ))}
        </select>
      </label>

      <label className="field">
        <span>{t("settings.displayCurrency")}</span>
        <select
          value={settings.displayCurrency}
          onChange={(e) => update({ displayCurrency: e.target.value as DisplayCurrency })}
        >
          {(["auto", "divine", "exalted", "chaos"] as DisplayCurrency[]).map((id) => (
            <option key={id} value={id}>
              {t(`currency.${id}`)}
            </option>
          ))}
        </select>
      </label>

      <div className="field">
        <label className="switch">
          <span>{t("settings.hoverPrices")}</span>
          <input
            type="checkbox"
            checked={settings.hoverPrices}
            onChange={(e) => update({ hoverPrices: e.target.checked })}
          />
          <span className="switch-track" />
        </label>
        <small>{t("settings.hoverPrices.hint")}</small>
      </div>

      <div className="field">
        <label className="switch">
          <span>{t("settings.showRates")}</span>
          <input
            type="checkbox"
            checked={settings.showRates}
            onChange={(e) => update({ showRates: e.target.checked })}
          />
          <span className="switch-track" />
        </label>
        <small>{t("settings.showRates.hint")}</small>
      </div>

      <div className="field">
        <label className="switch">
          <span>{t("settings.showComparison")}</span>
          <input
            type="checkbox"
            checked={settings.showComparison}
            onChange={(e) => update({ showComparison: e.target.checked })}
          />
          <span className="switch-track" />
        </label>
        <small>{t("settings.showComparison.hint")}</small>
      </div>

      <div className="field">
        <label className="switch">
          <span>{t("settings.gearPrices")}</span>
          <input
            type="checkbox"
            checked={settings.gearPrices}
            onChange={(e) => update({ gearPrices: e.target.checked })}
          />
          <span className="switch-track" />
        </label>
        <small>{t("settings.gearPrices.hint")}</small>
      </div>

      <div className="field">
        <label className="switch">
          <span>{t("settings.gearHover")}</span>
          <input
            type="checkbox"
            checked={settings.gearHover}
            disabled={!settings.gearPrices}
            onChange={(e) => update({ gearHover: e.target.checked })}
          />
          <span className="switch-track" />
        </label>
        <small>{t("settings.gearHover.hint")}</small>
      </div>

      <label className="field">
        <span>{t("settings.gearTolerance")}</span>
        <input
          type="number"
          min={0}
          max={50}
          step={5}
          value={settings.gearTolerance}
          disabled={!settings.gearPrices}
          onChange={(e) => {
            const value = Math.round(Number(e.target.value));
            if (Number.isFinite(value)) update({ gearTolerance: Math.min(Math.max(value, 0), 50) });
          }}
        />
        <small>{t("settings.gearTolerance.hint")}</small>
      </label>

      {FIELDS.map(({ key, label, hint }) => (
        <label className="field" key={key}>
          <span>{t(label)}</span>
          <input
            value={draft[key]}
            onChange={(e) => setDraft({ ...draft, [key]: e.target.value })}
            spellCheck={false}
          />
          <small>{t(hint)}</small>
        </label>
      ))}

      <div className="actions">
        <button className="primary" onClick={save} disabled={!dirty}>
          {t("settings.save")}
        </button>
        {status && <span className={status.ok ? "ok" : "error"}>{status.text}</span>}
      </div>
    </section>
  );
}
