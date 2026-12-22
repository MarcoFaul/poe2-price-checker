import { invoke } from "@tauri-apps/api/core";

export type Language = "auto" | "en" | "de" | "fr";
export type DisplayCurrency = "auto" | "divine" | "exalted" | "chaos";

export interface Settings {
  language: Language;
  /** poe.ninja league id; null means "current challenge league". */
  league: string | null;
  displayCurrency: DisplayCurrency;
  overlayEnabled: boolean;
  hoverPrices: boolean;
  showRates: boolean;
  showComparison: boolean;
  gearPrices: boolean;
  gearHover: boolean;
  /** Percent below the item's own values that similar listings may be. */
  gearTolerance: number;
  overlayHotkey: string;
  priceHotkey: string;
  lootHotkey: string;
  wornHotkey: string;
  gameWindowTitle: string;
  /** Path to Client.txt; null searches the usual install locations. */
  clientLogPath: string | null;
}

export interface LootItem {
  name: string;
  image: string | null;
  quantity: number;
  /** Value of one unit in Divine Orbs when it was logged. */
  unitDivine: number;
}

export interface MapRun {
  id: number;
  area: string;
  name: string;
  level: number;
  seed: number;
  /** Seconds since 1970 of the log's local wall-clock time. */
  startedAt: number;
  /** Local date, "YYYY-MM-DD". */
  day: string;
  durationSecs: number;
  deaths: number;
  loot: LootItem[];
}

export interface TrackerSnapshot {
  logFound: boolean;
  inMap: boolean;
  elapsedSecs: number;
  characterLevel: number | null;
  current: MapRun | null;
  /** Most recent first. */
  runs: MapRun[];
}

/** A price drawn next to an item name the game shows. */
export interface HoverTag {
  name: string;
  quantity: number;
  unitDivine: number;
  totalDivine: number;
  /** Where the price goes: the tooltip line below the name, physical pixels. */
  x: number;
  y: number;
  width: number;
  height: number;
  kind: "item" | "gear";
  status: "ok" | GearStatus;
  /** Gear: number of similar listings. */
  listings: number;
}

export type GearStatus = "loading" | "noOffers" | "limited" | "failed" | "worn" | "notGear";

export interface HoverPrices {
  tags: HoverTag[];
  exaltedPerDivine: number;
  chaosPerDivine: number;
}

export interface PriceResult {
  status: "ok" | "noItem" | "noPrice" | "noMap" | GearStatus;
  name: string;
  image: string | null;
  quantity: number;
  unitDivine: number;
  totalDivine: number;
  exaltedPerDivine: number;
  chaosPerDivine: number;
  addedToLoot: boolean;
  /** Gear only: number of similar listings the estimate comes from. */
  listings: number | null;
  /** Cursor position inside the overlay window, in physical pixels. */
  x: number;
  y: number;
  /** Unix milliseconds. */
  at: number;
}

export interface League {
  id: string;
  name: string;
}

export interface PriceEntry {
  id: string;
  name: string;
  image: string | null;
  /** Value of one unit, in Divine Orbs. */
  divine: number;
  volume: number;
  change7d: number | null;
  sparkline: (number | null)[];
}

export interface Overview {
  league: string;
  category: string;
  /** Unix seconds. */
  fetchedAt: number;
  stale: boolean;
  exaltedPerDivine: number;
  chaosPerDivine: number;
  entries: PriceEntry[];
}

export interface GameState {
  running: boolean;
  focused: boolean;
  tracking: boolean;
}

export interface ModAdvice {
  text: string;
  want: number | null;
  have: number | null;
  /** The modifier raises damage and weighs more in the comparison. */
  damage: boolean;
  state: "ok" | "low" | "missing" | "unknown";
}

/** One gear slot of the build guide compared with the item worn there. */
export interface SlotAdvice {
  slot: string;
  targetName: string;
  targetUnique: boolean;
  /** null: no item recorded for this slot yet. */
  wornName: string | null;
  /** Share of the guide's item the worn one covers, 0 to 1. */
  covered: number;
  need: number;
  mods: ModAdvice[];
  /** Whether a trade search can be made for the guide's item. */
  searchable: boolean;
}

export interface BuildView {
  name: string;
  url: string;
  variants: { id: string; title: string }[];
  active: string;
  /** Slots, the one furthest from the guide first. */
  advice: SlotAdvice[];
  ready: boolean;
}

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (settings: Settings) => invoke<Settings>("set_settings", { settings }),
  getGameState: () => invoke<GameState>("get_game_state"),
  getLeagues: () => invoke<League[]>("get_leagues"),
  getOverview: (league: string, category: string, force = false) =>
    invoke<Overview>("get_overview", { league, category, force }),
  getTracker: () => invoke<TrackerSnapshot>("get_tracker"),
  removeLoot: (runId: number, name: string) => invoke<void>("remove_loot", { runId, name }),
  deleteRun: (runId: number) => invoke<void>("delete_run", { runId }),
  getBuild: () => invoke<BuildView | null>("get_build"),
  importBuild: (url: string) => invoke<void>("import_build", { url }),
  setBuildVariant: (id: string) => invoke<void>("set_build_variant", { id }),
  removeBuild: () => invoke<void>("remove_build"),
  forgetWorn: (slot: string | null) => invoke<void>("forget_worn", { slot }),
  openTrade: (slot: string) => invoke<void>("open_trade", { slot }),
};

/** Categories poe.ninja serves for PoE2, in display order. */
export const CATEGORIES = [
  "Currency",
  "Fragments",
  "Runes",
  "Essences",
  "SoulCores",
  "Idols",
  "UncutGems",
  "LineageSupportGems",
  "Ritual",
  "Expedition",
  "Abyss",
  "Breach",
  "Delirium",
  "Verisium",
] as const;

export type Category = (typeof CATEGORIES)[number];
