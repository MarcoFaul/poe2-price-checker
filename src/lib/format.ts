import type { DisplayCurrency } from "./api";

export type Unit = "divine" | "exalted" | "chaos";

export interface Rates {
  exaltedPerDivine: number;
  chaosPerDivine: number;
}

export interface Price {
  amount: number;
  unit: Unit;
}

function perDivine(unit: Unit, rates: Rates): number {
  if (unit === "divine") return 1;
  return unit === "exalted" ? rates.exaltedPerDivine : rates.chaosPerDivine;
}

/**
 * Converts a Divine-based value into the requested currency.
 *
 * "auto" picks the most valuable currency in which the amount is at least 1,
 * so cheap items do not show up as "0.00 Div". Which of Exalted and Chaos is
 * worth more differs between leagues, so the order comes from the rates.
 */
export function toPrice(divine: number, currency: DisplayCurrency, rates: Rates): Price {
  if (currency !== "auto") {
    const rate = perDivine(currency, rates);
    // A missing rate (0) would silently show everything as worth nothing.
    if (rate > 0) return { amount: divine * rate, unit: currency };
    return { amount: divine, unit: "divine" };
  }
  const units = (["divine", "exalted", "chaos"] as Unit[])
    .filter((unit) => perDivine(unit, rates) > 0)
    .sort((a, b) => perDivine(a, rates) - perDivine(b, rates));
  for (const unit of units) {
    const amount = divine * perDivine(unit, rates);
    if (amount >= 1) return { amount, unit };
  }
  const smallest = units[units.length - 1];
  return { amount: divine * perDivine(smallest, rates), unit: smallest };
}

/** Compact number: 1234567 -> "1.23M", 42.93 -> "42.9", 0.00521 -> "0.0052". */
export function formatAmount(amount: number, locale = "en"): string {
  const abs = Math.abs(amount);
  const fmt = (value: number, digits: number) =>
    new Intl.NumberFormat(locale, {
      minimumFractionDigits: 0,
      maximumFractionDigits: digits,
    }).format(value);
  if (abs >= 1_000_000) return `${fmt(amount / 1_000_000, 2)}M`;
  if (abs >= 10_000) return `${fmt(amount / 1_000, 1)}k`;
  if (abs >= 100) return fmt(amount, 0);
  if (abs >= 10) return fmt(amount, 1);
  if (abs >= 1) return fmt(amount, 2);
  if (abs === 0) return "0";
  return new Intl.NumberFormat(locale, { maximumSignificantDigits: 2 }).format(amount);
}

export const UNIT_LABEL: Record<Unit, string> = {
  divine: "Div",
  exalted: "Ex",
  chaos: "Chaos",
};

export function formatPrice(price: Price, locale = "en"): string {
  return `${formatAmount(price.amount, locale)} ${UNIT_LABEL[price.unit]}`;
}
