import type { HoverTag, PriceResult, Settings } from "../lib/api";
import {
  formatAmount,
  formatPrice,
  toPrice,
  UNIT_LABEL,
  type Price,
  type Unit,
} from "../lib/format";
import { useHoverPrices, useLeagues, useOverview, usePriceChecks, useTracker } from "../lib/hooks";
import { formatDuration, runProfit } from "../lib/stats";
import { useI18n } from "../i18n";

const CARD_WIDTH = 280;
const CARD_HEIGHT = 96;

/** In-game overlay: map HUD, price card at the cursor, comparison list. */
export function Overlay({ settings }: { settings: Settings }) {
  const { locale, t } = useI18n();
  const leagues = useLeagues();
  const league = settings.league ?? leagues[0]?.id ?? null;
  const { data } = useOverview(league, "Currency");
  const tracker = useTracker();
  const { latest, recent } = usePriceChecks();
  const hover = useHoverPrices();

  const rates = data ?? { exaltedPerDivine: 0, chaosPerDivine: 0 };
  const price = (divine: number, r = rates) =>
    formatPrice(toPrice(divine, settings.displayCurrency, r), locale);
  // Pictures of the three currencies prices are shown in.
  const icon = (name: string) => data?.entries.find((e) => e.name === name)?.image ?? null;
  const icons: Record<Unit, string | null> = {
    divine: icon("Divine Orb"),
    exalted: icon("Exalted Orb"),
    chaos: icon("Chaos Orb"),
  };
  const run = tracker.current;
  const compare = [...recent].sort((a, b) => b.totalDivine - a.totalDivine);

  return (
    <div style={{ zoom: overlayZoom() }}>
      <div className="hud">
        {tracker.inMap && run && (
          <>
            <span className="hud-timer">{formatDuration(tracker.elapsedSecs)}</span>
            <span className="hud-map">{run.name}</span>
            <span className="hud-sep" />
          </>
        )}
        {run && run.loot.length > 0 && (
          <>
            <span className="hud-label">{t("overlay.loot")}</span>
            <span className="hud-value">{price(runProfit(run))}</span>
            <span className="hud-sep" />
          </>
        )}
        {settings.showRates && data && (
          <>
            <span className="hud-label">{t("overlay.rates")}</span>
            <span className="hud-value">{formatAmount(data.exaltedPerDivine, locale)} Ex</span>
            <span className="hud-value">{formatAmount(data.chaosPerDivine, locale)} Chaos</span>
            {data.stale && <span className="hud-stale" />}
          </>
        )}
      </div>

      {settings.showComparison && compare.length >= 2 && (
        <div className="compare">
          <div className="compare-title">{t("overlay.compare")}</div>
          {compare.map((item, index) => (
            <div key={item.name} className={`compare-row ${index === 0 ? "best" : ""}`}>
              <span className="compare-rank">{index + 1}</span>
              {item.image && <img src={item.image} alt="" />}
              <span className="compare-name">
                {item.quantity > 1 ? `${item.quantity}× ` : ""}
                {item.name}
              </span>
              <span className="compare-value">{price(item.totalDivine, item)}</span>
            </div>
          ))}
        </div>
      )}

      {settings.hoverPrices &&
        hover?.tags.map((tag, index) => (
          <HoverPrice
            key={index}
            tag={tag}
            price={toPrice(tag.totalDivine, settings.displayCurrency, hover)}
            icons={icons}
          />
        ))}

      {latest && <PriceCard result={latest} price={price} />}
    </div>
  );
}

/**
 * The overlay is designed for a 1080p game window and grows with larger
 * ones, so it stays readable at 1440p and 4K.
 */
function overlayZoom(): number {
  return Math.min(Math.max(window.innerHeight / 1080, 1), 2.5);
}

/** The price next to the type line of the item the game is showing. */
function HoverPrice({
  tag,
  price,
  icons,
}: {
  tag: HoverTag;
  price: Price;
  icons: Record<Unit, string | null>;
}) {
  const { locale, t } = useI18n();
  const scale = (window.devicePixelRatio || 1) * overlayZoom();
  const width = window.innerWidth / overlayZoom();
  const top = (tag.y + tag.height / 2) / scale;
  const after = (tag.x + tag.width) / scale + 10;
  // Near the right edge the price goes in front of the text instead.
  const style =
    after > width - 120 ? { top, right: width - tag.x / scale + 10 } : { top, left: after };
  const image = icons[price.unit];
  return (
    <div className="hover-tag" style={style}>
      {tag.status === "ok" ? (
        <>
          {image && <img src={image} alt="" />}
          <span className="hover-total">
            {tag.kind === "gear" ? "≈ " : ""}
            {formatAmount(price.amount, locale)}
            {image ? "" : ` ${UNIT_LABEL[price.unit]}`}
          </span>
        </>
      ) : (
        <span className="hover-unit">{t(`overlay.gear.${tag.status}`)}</span>
      )}
    </div>
  );
}

function PriceCard({
  result,
  price,
}: {
  result: PriceResult;
  price: (divine: number, rates?: PriceResult) => string;
}) {
  const { t } = useI18n();
  // The backend reports physical pixels; positions inside the zoomed overlay
  // are in logical pixels divided by the zoom.
  const scale = (window.devicePixelRatio || 1) * overlayZoom();
  const width = window.innerWidth / overlayZoom();
  const height = window.innerHeight / overlayZoom();
  const left = Math.min(Math.max(result.x / scale + 18, 8), width - CARD_WIDTH - 8);
  const top = Math.min(Math.max(result.y / scale + 18, 8), height - CARD_HEIGHT - 8);
  const priced = result.unitDivine > 0;

  return (
    <div className="price-card" style={{ left, top, width: CARD_WIDTH }}>
      {priced ? (
        <>
          <div className="price-head">
            {result.image && <img src={result.image} alt="" />}
            <span className="price-name">{result.name}</span>
          </div>
          <div className="price-total">
            {result.listings !== null ? "≈ " : ""}
            {price(result.totalDivine, result)}
          </div>
          {result.listings !== null && (
            <div className="price-unit">{t("overlay.listings", { count: result.listings })}</div>
          )}
          {result.quantity > 1 && (
            <div className="price-unit">
              {result.quantity} × {price(result.unitDivine, result)} {t("overlay.each")}
            </div>
          )}
          {result.addedToLoot && <div className="price-note ok">{t("overlay.addedToLoot")}</div>}
          {result.status === "noMap" && <div className="price-note warn">{t("overlay.noMap")}</div>}
        </>
      ) : (
        <div className={`price-note ${result.status === "worn" ? "ok" : "warn"}`}>
          {result.status === "noPrice"
            ? t("overlay.noPrice", { name: result.name })
            : result.status === "noItem" || result.status === "noMap" || result.status === "ok"
              ? t("overlay.noItem")
              : `${result.name}: ${t(`overlay.gear.${result.status}`)}`}
        </div>
      )}
    </div>
  );
}
