import { describe, expect, it } from "vitest";
import { formatAmount, formatPrice, toPrice } from "./format";

// Chaos is worth more than Exalted here (fewer per Divine), as in late 2026.
const rates = { exaltedPerDivine: 267.5, chaosPerDivine: 19.15 };

describe("toPrice", () => {
  it("converts to an explicit currency", () => {
    expect(toPrice(2, "exalted", rates)).toEqual({ amount: 535, unit: "exalted" });
    expect(toPrice(2, "divine", rates)).toEqual({ amount: 2, unit: "divine" });
  });

  it("auto keeps Divine for values of at least one Divine", () => {
    expect(toPrice(3.5, "auto", rates).unit).toBe("divine");
  });

  it("auto steps down by currency value, not by a fixed order", () => {
    // 0.1 Div = 1.9 Chaos = 26.75 Ex -> Chaos is the most valuable unit >= 1.
    expect(toPrice(0.1, "auto", rates).unit).toBe("chaos");
    // 0.01 Div = 0.19 Chaos = 2.675 Ex -> falls through to Exalted.
    const cheap = toPrice(0.01, "auto", rates);
    expect(cheap.unit).toBe("exalted");
    expect(cheap.amount).toBeCloseTo(2.675);
  });

  it("auto uses the least valuable unit for tiny values", () => {
    expect(toPrice(0.0001, "auto", rates).unit).toBe("exalted");
  });

  it("falls back to Divine when a rate is missing", () => {
    const broken = { exaltedPerDivine: 0, chaosPerDivine: 0 };
    expect(toPrice(2, "exalted", broken)).toEqual({ amount: 2, unit: "divine" });
    expect(toPrice(0.5, "auto", broken)).toEqual({ amount: 0.5, unit: "divine" });
  });
});

describe("formatAmount", () => {
  it("scales precision with magnitude", () => {
    expect(formatAmount(1_234_567)).toBe("1.23M");
    expect(formatAmount(42_900)).toBe("42.9k");
    expect(formatAmount(267.5)).toBe("268");
    expect(formatAmount(42.93)).toBe("42.9");
    expect(formatAmount(6.224)).toBe("6.22");
    expect(formatAmount(0.005214)).toBe("0.0052");
    expect(formatAmount(0)).toBe("0");
  });

  it("uses the locale's decimal separator", () => {
    expect(formatAmount(6.22, "de")).toBe("6,22");
  });
});

describe("formatPrice", () => {
  it("appends the unit label", () => {
    expect(formatPrice({ amount: 6.22, unit: "divine" })).toBe("6.22 Div");
  });
});
