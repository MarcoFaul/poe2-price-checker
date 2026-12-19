import { describe, expect, it } from "vitest";
import type { MapRun } from "./api";
import {
  filterRuns,
  formatDuration,
  localDay,
  profitByDay,
  runProfit,
  shiftDay,
  summarize,
  topDrops,
} from "./stats";

let nextId = 1;
function run(day: string, durationSecs: number, loot: [string, number, number][] = []): MapRun {
  return {
    id: nextId++,
    area: "MapSteppe",
    name: "Steppe",
    level: 71,
    seed: nextId,
    startedAt: 0,
    day,
    durationSecs,
    deaths: 0,
    loot: loot.map(([name, quantity, unitDivine]) => ({ name, image: null, quantity, unitDivine })),
  };
}

const runs = [
  run("2026-12-17", 1800, [["Divine Orb", 2, 1], ["Exalted Orb", 100, 0.004]]),
  run("2026-12-17", 1800),
  run("2026-12-12", 600, [["Exalted Orb", 50, 0.004]]),
  run("2026-11-01", 600, [["Chaos Orb", 10, 0.05]]),
];

describe("runProfit", () => {
  it("sums quantity times unit value", () => {
    expect(runProfit(runs[0])).toBeCloseTo(2.4);
    expect(runProfit(runs[1])).toBe(0);
  });
});

describe("day helpers", () => {
  it("shifts across month and year borders", () => {
    expect(shiftDay("2027-01-01", -1)).toBe("2026-12-31");
    expect(shiftDay("2026-02-28", 1)).toBe("2026-03-01");
  });

  it("formats the local day", () => {
    expect(localDay(new Date(2026, 0, 5, 23, 59))).toBe("2026-01-05");
  });
});

describe("filterRuns", () => {
  const today = "2026-12-17";
  it("today covers only today", () => {
    expect(filterRuns(runs, "today", today)).toHaveLength(2);
  });
  it("7d covers today and the six days before", () => {
    // From 2026-12-11: includes the run of the 12th.
    expect(filterRuns(runs, "7d", today)).toHaveLength(3);
    expect(filterRuns(runs, "7d", "2026-12-18")).toHaveLength(3);
    expect(filterRuns(runs, "7d", "2026-12-19")).toHaveLength(2);
  });
  it("30d and all", () => {
    expect(filterRuns(runs, "30d", today)).toHaveLength(3);
    expect(filterRuns(runs, "all", today)).toHaveLength(4);
  });
});

describe("summarize", () => {
  it("computes totals, average and Div/h", () => {
    const s = summarize(runs.slice(0, 2));
    expect(s.maps).toBe(2);
    expect(s.profit).toBeCloseTo(2.4);
    expect(s.avgSecs).toBe(1800);
    expect(s.divPerHour).toBeCloseTo(2.4);
    expect(s.best).toBe(runs[0]);
  });

  it("handles no runs", () => {
    const s = summarize([]);
    expect(s).toMatchObject({ profit: 0, maps: 0, avgSecs: 0, divPerHour: 0, best: null });
  });
});

describe("profitByDay", () => {
  it("groups by day, oldest first", () => {
    const days = profitByDay(runs);
    expect(days.map((d) => d.day)).toEqual(["2026-11-01", "2026-12-12", "2026-12-17"]);
    expect(days[2]).toMatchObject({ maps: 2 });
    expect(days[2].profit).toBeCloseTo(2.4);
  });
});

describe("topDrops", () => {
  it("merges the same item across runs and sorts by value", () => {
    const drops = topDrops(runs, 2);
    expect(drops.map((d) => d.name)).toEqual(["Divine Orb", "Exalted Orb"]);
    expect(drops[1].quantity).toBe(150);
    expect(drops[1].total).toBeCloseTo(0.6);
  });
});

describe("formatDuration", () => {
  it("formats minutes and hours", () => {
    expect(formatDuration(214)).toBe("03:34");
    expect(formatDuration(3723)).toBe("1:02:03");
    expect(formatDuration(-5)).toBe("00:00");
  });
});
