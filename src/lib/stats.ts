import type { MapRun } from "./api";

export type Period = "today" | "7d" | "30d" | "all";

/** Total value of the loot logged for a run, in Divine Orbs. */
export function runProfit(run: MapRun): number {
  return run.loot.reduce((sum, item) => sum + item.quantity * item.unitDivine, 0);
}

/** Local date as "YYYY-MM-DD", the format the tracker stores. */
export function localDay(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

export function shiftDay(day: string, days: number): string {
  const [y, m, d] = day.split("-").map(Number);
  const date = new Date(Date.UTC(y, m - 1, d + days));
  return date.toISOString().slice(0, 10);
}

/** Runs of the period ending today; "7d" means today and the six days before. */
export function filterRuns(runs: MapRun[], period: Period, today: string): MapRun[] {
  if (period === "all") return runs;
  const span = period === "today" ? 1 : period === "7d" ? 7 : 30;
  const from = shiftDay(today, -(span - 1));
  return runs.filter((run) => run.day >= from && run.day <= today);
}

export interface Summary {
  profit: number;
  maps: number;
  totalSecs: number;
  avgSecs: number;
  /** Profit per hour spent in maps; 0 without any map time. */
  divPerHour: number;
  deaths: number;
  best: MapRun | null;
}

export function summarize(runs: MapRun[]): Summary {
  let profit = 0;
  let totalSecs = 0;
  let deaths = 0;
  let best: MapRun | null = null;
  let bestProfit = 0;
  for (const run of runs) {
    const value = runProfit(run);
    profit += value;
    totalSecs += run.durationSecs;
    deaths += run.deaths;
    if (value > bestProfit) {
      best = run;
      bestProfit = value;
    }
  }
  return {
    profit,
    maps: runs.length,
    totalSecs,
    avgSecs: runs.length ? totalSecs / runs.length : 0,
    divPerHour: totalSecs > 0 ? profit / (totalSecs / 3600) : 0,
    deaths,
    best,
  };
}

export interface DayTotal {
  day: string;
  profit: number;
  maps: number;
}

/** One entry per day that has runs, oldest first. */
export function profitByDay(runs: MapRun[]): DayTotal[] {
  const days = new Map<string, DayTotal>();
  for (const run of runs) {
    const total = days.get(run.day) ?? { day: run.day, profit: 0, maps: 0 };
    total.profit += runProfit(run);
    total.maps += 1;
    days.set(run.day, total);
  }
  return [...days.values()].sort((a, b) => a.day.localeCompare(b.day));
}

export interface Drop {
  name: string;
  image: string | null;
  quantity: number;
  total: number;
}

/** Loot summed per item across runs, most valuable first. */
export function topDrops(runs: MapRun[], limit: number): Drop[] {
  const drops = new Map<string, Drop>();
  for (const run of runs) {
    for (const item of run.loot) {
      const drop = drops.get(item.name) ?? { name: item.name, image: item.image, quantity: 0, total: 0 };
      drop.quantity += item.quantity;
      drop.total += item.quantity * item.unitDivine;
      drops.set(item.name, drop);
    }
  }
  return [...drops.values()].sort((a, b) => b.total - a.total).slice(0, limit);
}

/** 214 -> "03:34", 3723 -> "1:02:03". */
export function formatDuration(totalSecs: number): string {
  const secs = Math.max(0, Math.floor(totalSecs));
  const pad = (n: number) => String(n).padStart(2, "0");
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
}
