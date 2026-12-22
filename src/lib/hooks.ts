import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  api,
  type BuildView,
  type GameState,
  type HoverPrices,
  type League,
  type Overview,
  type PriceResult,
  type Settings,
  type TrackerSnapshot,
} from "./api";

const REFRESH_MS = 5 * 60 * 1000;

/** Settings shared by all windows; changes arrive via the backend event. */
export function useSettings() {
  const [settings, setSettings] = useState<Settings | null>(null);

  useEffect(() => {
    let active = true;
    api.getSettings().then((s) => active && setSettings(s));
    const unlisten = listen<Settings>("settings-changed", (e) => setSettings(e.payload));
    return () => {
      active = false;
      unlisten.then((off) => off());
    };
  }, []);

  const update = useCallback(
    async (patch: Partial<Settings>) => {
      if (!settings) return;
      const saved = await api.setSettings({ ...settings, ...patch });
      setSettings(saved);
    },
    [settings],
  );

  return { settings, update };
}

export function useGameState(): GameState {
  const [state, setState] = useState<GameState>({ running: false, focused: false, tracking: true });
  useEffect(() => {
    let active = true;
    api.getGameState().then((s) => active && setState(s));
    const unlisten = listen<GameState>("game-state", (e) => setState(e.payload));
    return () => {
      active = false;
      unlisten.then((off) => off());
    };
  }, []);
  return state;
}

/** The build guide and how the recorded gear compares with it. */
export function useBuild(): BuildView | null {
  const [build, setBuild] = useState<BuildView | null>(null);
  useEffect(() => {
    let active = true;
    api.getBuild().then((b) => active && setBuild(b));
    const unlisten = listen<BuildView | null>("build-changed", (e) => setBuild(e.payload));
    return () => {
      active = false;
      unlisten.then((off) => off());
    };
  }, []);
  return build;
}

export function useLeagues(): League[] {
  const [leagues, setLeagues] = useState<League[]>([]);
  useEffect(() => {
    let active = true;
    api
      .getLeagues()
      .then((list) => active && setLeagues(list))
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, []);
  return leagues;
}

const EMPTY_TRACKER: TrackerSnapshot = {
  logFound: false,
  inMap: false,
  elapsedSecs: 0,
  characterLevel: null,
  current: null,
  runs: [],
};

/**
 * Map tracker state. `elapsedSecs` keeps counting locally while the player
 * is in a map, because the backend only reports when something happens.
 */
export function useTracker(): TrackerSnapshot {
  const [snapshot, setSnapshot] = useState<{ data: TrackerSnapshot; at: number }>({
    data: EMPTY_TRACKER,
    at: Date.now(),
  });
  const [now, setNow] = useState(Date.now());

  useEffect(() => {
    let active = true;
    const apply = (data: TrackerSnapshot) => setSnapshot({ data, at: Date.now() });
    api.getTracker().then((data) => active && apply(data));
    const unlisten = listen<TrackerSnapshot>("tracker-changed", (e) => apply(e.payload));
    return () => {
      active = false;
      unlisten.then((off) => off());
    };
  }, []);

  useEffect(() => {
    if (!snapshot.data.inMap) return;
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, [snapshot.data.inMap]);

  if (!snapshot.data.inMap) return snapshot.data;
  const extra = Math.max(0, Math.floor((now - snapshot.at) / 1000));
  return { ...snapshot.data, elapsedSecs: snapshot.data.elapsedSecs + extra };
}

const CARD_MS = 6000;
const COMPARE_MS = 60_000;

/**
 * Price checks coming from the hotkeys. `latest` is shown next to the
 * cursor for a few seconds; `recent` holds the priced items of the last
 * minute (one entry per item) for the comparison list.
 */
export function usePriceChecks(): { latest: PriceResult | null; recent: PriceResult[] } {
  const [checks, setChecks] = useState<PriceResult[]>([]);
  const [latest, setLatest] = useState<PriceResult | null>(null);
  const [now, setNow] = useState(Date.now());

  useEffect(() => {
    const unlisten = listen<PriceResult>("price-check", (e) => {
      // Stamp with this machine's clock at arrival; all expiry uses it.
      const result = { ...e.payload, at: Date.now() };
      setNow(Date.now());
      setLatest(result);
      if (result.status === "ok" || (result.status === "noMap" && result.unitDivine > 0)) {
        setChecks((old) => [result, ...old.filter((c) => c.name !== result.name)].slice(0, 12));
      }
    });
    return () => {
      unlisten.then((off) => off());
    };
  }, []);

  const busy = latest !== null || checks.length > 0;
  useEffect(() => {
    if (!busy) return;
    const timer = setInterval(() => {
      const time = Date.now();
      setNow(time);
      setLatest((l) => (l && time - l.at > CARD_MS ? null : l));
      setChecks((old) => {
        const kept = old.filter((c) => time - c.at <= COMPARE_MS);
        return kept.length === old.length ? old : kept;
      });
    }, 500);
    return () => clearInterval(timer);
  }, [busy]);

  return {
    latest: latest && now - latest.at <= CARD_MS ? latest : null,
    recent: checks,
  };
}

/** Prices for the item names currently visible around the cursor. */
export function useHoverPrices(): HoverPrices | null {
  const [prices, setPrices] = useState<HoverPrices | null>(null);
  useEffect(() => {
    const unlisten = listen<HoverPrices>("hover-prices", (e) => setPrices(e.payload));
    return () => {
      unlisten.then((off) => off());
    };
  }, []);
  return prices;
}

export interface OverviewState {
  data: Overview | null;
  loading: boolean;
  error: string | null;
  refresh: () => void;
}

/** Loads one price category and keeps it fresh while the window is open. */
export function useOverview(league: string | null, category: string): OverviewState {
  const [data, setData] = useState<Overview | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Guards against a slow answer for a previous league/category overwriting
  // the current one.
  const request = useRef(0);

  const load = useCallback(
    async (force: boolean) => {
      if (!league) return;
      const id = ++request.current;
      setLoading(true);
      try {
        const overview = await api.getOverview(league, category, force);
        if (id !== request.current) return;
        setData(overview);
        setError(null);
      } catch (err) {
        if (id !== request.current) return;
        setError(String(err));
      } finally {
        if (id === request.current) setLoading(false);
      }
    },
    [league, category],
  );

  useEffect(() => {
    setData(null);
    setError(null);
    load(false);
    const timer = setInterval(() => load(false), REFRESH_MS);
    return () => clearInterval(timer);
  }, [load]);

  return { data, loading, error, refresh: () => load(true) };
}
