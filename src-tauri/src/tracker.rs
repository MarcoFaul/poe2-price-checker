//! Map tracking from the game's `Client.txt` log.
//!
//! The log is a plain text file the game writes for every player. It tells us
//! which area was entered and when, which is enough for map timers, map
//! history and deaths. It contains no loot, experience or gold.

use crate::AppState;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

const MAX_RUNS: usize = 5000;
const SNAPSHOT_RUNS: usize = 500;
/// How much of an existing log is imported on first start.
const BACKFILL_BYTES: u64 = 4 * 1024 * 1024;
const POLL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq)]
pub enum LogKind {
    Area { level: u32, code: String, seed: u64 },
    Scene(String),
    LevelUp(u32),
    Death,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogLine {
    /// Seconds since 1970 of the log's local wall-clock time (no time zone).
    pub ts: i64,
    /// Local date as written in the log, e.g. "2026-12-17".
    pub day: String,
    pub kind: LogKind,
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Parses "2026/12/17 20:32:49" at the start of a log line.
fn parse_timestamp(line: &str) -> Option<(i64, String)> {
    let b = line.as_bytes();
    if b.len() < 19
        || b[4] != b'/'
        || b[7] != b'/'
        || b[10] != b' '
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let num = |range: std::ops::Range<usize>| line.get(range)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, s) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let ts = days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + s;
    Some((ts, format!("{y:04}-{mo:02}-{d:02}")))
}

pub fn parse_line(line: &str) -> Option<LogLine> {
    let (ts, day) = parse_timestamp(line)?;
    let kind = if let Some(i) = line.find("] Generating level ") {
        // Generating level 71 area "MapCabaret" with seed 26254068
        let rest = &line[i + "] Generating level ".len()..];
        let (level, rest) = rest.split_once(" area \"")?;
        let (code, rest) = rest.split_once("\" with seed ")?;
        LogKind::Area {
            level: level.trim().parse().ok()?,
            code: code.to_string(),
            seed: rest.trim().parse().ok()?,
        }
    } else if let Some(i) = line.find("[SCENE] Set Source [") {
        let rest = &line[i + "[SCENE] Set Source [".len()..];
        LogKind::Scene(rest.trim_end().strip_suffix(']')?.to_string())
    } else {
        // System messages start with ": "; chat lines never do.
        let i = line.find("] : ")?;
        let message = line[i + "] : ".len()..].trim_end();
        if message.ends_with(" has been slain.") {
            LogKind::Death
        } else if let Some((_, level)) = message.split_once(") is now level ") {
            LogKind::LevelUp(level.trim().parse().ok()?)
        } else {
            return None;
        }
    };
    Some(LogLine { ts, day, kind })
}

/// Hideouts and towns pause a run instead of starting one.
fn is_safe_zone(code: &str) -> bool {
    let lower = code.to_ascii_lowercase();
    lower.starts_with("hideout") || lower.contains("town")
}

/// "MapBloomingField" -> "Blooming Field". Used until the game logs the
/// area's display name.
fn prettify(code: &str) -> String {
    let code = code
        .strip_prefix("Map")
        .filter(|s| !s.is_empty())
        .unwrap_or(code);
    let mut out = String::new();
    let mut prev_lower = false;
    for c in code.chars() {
        if c == '_' {
            out.push(' ');
            prev_lower = false;
            continue;
        }
        if c.is_ascii_uppercase() && prev_lower {
            out.push(' ');
        }
        prev_lower = c.is_ascii_lowercase();
        out.push(c);
    }
    out
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LootItem {
    pub name: String,
    pub image: Option<String>,
    pub quantity: u32,
    /// Value of one unit in Divine Orbs when it was logged.
    pub unit_divine: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapRun {
    pub id: u64,
    pub area: String,
    pub name: String,
    pub level: u32,
    pub seed: u64,
    pub started_at: i64,
    pub day: String,
    pub duration_secs: u64,
    pub deaths: u32,
    #[serde(default)]
    pub loot: Vec<LootItem>,
}

#[derive(Debug, Default)]
pub struct Tracker {
    pub runs: Vec<MapRun>,
    pub character_level: Option<u32>,
    inside_since: Option<i64>,
    awaiting_scene: bool,
    next_id: u64,
}

impl Tracker {
    pub fn from_runs(runs: Vec<MapRun>) -> Self {
        let next_id = runs.iter().map(|r| r.id + 1).max().unwrap_or(1);
        Self {
            runs,
            next_id,
            ..Default::default()
        }
    }

    pub fn in_map(&self) -> bool {
        self.inside_since.is_some()
    }

    /// Forget that the player is inside an area, e.g. after importing old
    /// log lines whose end state says nothing about right now.
    pub fn detach(&mut self) {
        self.inside_since = None;
        self.awaiting_scene = false;
    }

    fn leave(&mut self, ts: i64) -> bool {
        let Some(since) = self.inside_since.take() else {
            return false;
        };
        if let Some(run) = self.runs.last_mut() {
            run.duration_secs += (ts - since).max(0) as u64;
        }
        self.awaiting_scene = false;
        true
    }

    /// Applies one log line. Returns true when anything changed.
    pub fn handle(&mut self, line: &LogLine) -> bool {
        match &line.kind {
            LogKind::Area { level, code, seed } => {
                let left = self.leave(line.ts);
                if is_safe_zone(code) {
                    return left;
                }
                // Coming back through the portal generates the same area
                // with the same seed: that continues the run.
                let resumes = self
                    .runs
                    .last()
                    .is_some_and(|run| run.area == *code && run.seed == *seed);
                if !resumes {
                    self.next_id = self.next_id.max(1);
                    self.runs.push(MapRun {
                        id: self.next_id,
                        area: code.clone(),
                        name: prettify(code),
                        level: *level,
                        seed: *seed,
                        started_at: line.ts,
                        day: line.day.clone(),
                        duration_secs: 0,
                        deaths: 0,
                        loot: Vec::new(),
                    });
                    self.next_id += 1;
                    self.awaiting_scene = true;
                    if self.runs.len() > MAX_RUNS {
                        self.runs.remove(0);
                    }
                }
                self.inside_since = Some(line.ts);
                true
            }
            LogKind::Scene(name) => {
                // The game logs placeholders like "(null)" and "(unknown)"
                // while an area loads.
                if !self.awaiting_scene || !self.in_map() || name.starts_with('(') {
                    return false;
                }
                if let Some(run) = self.runs.last_mut() {
                    run.name = name.clone();
                }
                self.awaiting_scene = false;
                true
            }
            LogKind::Death => {
                if !self.in_map() {
                    return false;
                }
                if let Some(run) = self.runs.last_mut() {
                    run.deaths += 1;
                }
                true
            }
            LogKind::LevelUp(level) => {
                self.character_level = Some(*level);
                true
            }
        }
    }

    /// Adds loot to the most recent run. Logging the same item again
    /// replaces the earlier entry, so re-checking a stack never counts twice.
    pub fn add_loot(&mut self, item: LootItem) -> bool {
        let Some(run) = self.runs.last_mut() else {
            return false;
        };
        match run.loot.iter_mut().find(|entry| entry.name == item.name) {
            Some(entry) => *entry = item,
            None => run.loot.push(item),
        }
        true
    }
}

/// Tracker plus what only exists while the app is running.
#[derive(Default)]
pub struct TrackerRuntime {
    pub tracker: Tracker,
    /// When the player entered the current area, by this machine's clock.
    live_since: Option<Instant>,
    log_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerSnapshot {
    pub log_found: bool,
    pub in_map: bool,
    /// Time spent in the current run so far.
    pub elapsed_secs: u64,
    pub character_level: Option<u32>,
    pub current: Option<MapRun>,
    /// Most recent first.
    pub runs: Vec<MapRun>,
}

impl TrackerRuntime {
    pub fn snapshot(&self) -> TrackerSnapshot {
        let current = self.tracker.runs.last().cloned();
        let live = self.live_since.map(|t| t.elapsed().as_secs()).unwrap_or(0);
        TrackerSnapshot {
            log_found: self.log_path.is_some(),
            in_map: self.tracker.in_map(),
            elapsed_secs: current.as_ref().map(|r| r.duration_secs).unwrap_or(0) + live,
            character_level: self.tracker.character_level,
            runs: self
                .tracker
                .runs
                .iter()
                .rev()
                .take(SNAPSHOT_RUNS)
                .cloned()
                .collect(),
            current,
        }
    }
}

fn runs_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join("runs.json"))
}

fn load_runs(app: &AppHandle) -> Vec<MapRun> {
    runs_path(app)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_runs(app: &AppHandle, runs: &[MapRun]) {
    let Some(path) = runs_path(app) else { return };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string(runs) {
        let _ = fs::write(path, text);
    }
}

/// Saves and tells the windows. Call after every change to the tracker.
pub fn publish(app: &AppHandle) {
    let state = app.state::<AppState>();
    let runtime = state.tracker.lock().unwrap();
    save_runs(app, &runtime.tracker.runs);
    let _ = app.emit("tracker-changed", runtime.snapshot());
}

fn steam_libraries(steam: &Path) -> Vec<PathBuf> {
    let mut libraries = vec![steam.to_path_buf()];
    if let Ok(text) = fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")) {
        for line in text.lines() {
            // "path"		"D:\\SteamLibrary"
            let mut parts = line.split('"');
            if parts.nth(1) == Some("path") {
                if let Some(path) = parts.nth(1) {
                    libraries.push(PathBuf::from(path.replace("\\\\", "\\")));
                }
            }
        }
    }
    libraries
}

/// Looks for `Client.txt` in the usual install locations.
pub fn find_client_log(override_path: Option<&str>) -> Option<PathBuf> {
    if let Some(path) = override_path.map(str::trim).filter(|p| !p.is_empty()) {
        let path = PathBuf::from(path);
        return path.is_file().then_some(path);
    }

    let mut installs: Vec<PathBuf> = Vec::new();
    let mut steam_roots: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Ok(dir) = std::env::var(var) {
                let dir = PathBuf::from(dir);
                installs.push(dir.join("Grinding Gear Games").join("Path of Exile 2"));
                steam_roots.push(dir.join("Steam"));
            }
        }
    } else if let Ok(home) = std::env::var("HOME") {
        let home = PathBuf::from(home);
        steam_roots.push(home.join(".local/share/Steam"));
        steam_roots.push(home.join(".steam/steam"));
        steam_roots.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
        steam_roots.push(home.join("Library/Application Support/Steam"));
    }
    for root in &steam_roots {
        for library in steam_libraries(root) {
            installs.push(
                library
                    .join("steamapps")
                    .join("common")
                    .join("Path of Exile 2"),
            );
        }
    }

    installs
        .into_iter()
        .map(|dir| dir.join("logs").join("Client.txt"))
        .find(|path| path.is_file())
}

/// Reads complete lines appended to the log since `pos`.
fn read_new_lines(path: &Path, pos: &mut u64, partial: &mut Vec<u8>) -> Vec<String> {
    let Ok(mut file) = File::open(path) else {
        return Vec::new();
    };
    let Ok(len) = file.metadata().map(|m| m.len()) else {
        return Vec::new();
    };
    if len < *pos {
        // The log was truncated or replaced.
        *pos = 0;
        partial.clear();
    }
    if len == *pos || file.seek(SeekFrom::Start(*pos)).is_err() {
        return Vec::new();
    }
    let mut chunk = Vec::new();
    if file.take(len - *pos).read_to_end(&mut chunk).is_err() {
        return Vec::new();
    }
    *pos += chunk.len() as u64;
    partial.extend_from_slice(&chunk);

    let mut lines = Vec::new();
    while let Some(end) = partial.iter().position(|b| *b == b'\n') {
        let line: Vec<u8> = partial.drain(..=end).collect();
        lines.push(String::from_utf8_lossy(&line).trim_end().to_string());
    }
    lines
}

/// Imports the end of an existing log so the history is not empty on the
/// first start.
fn backfill(path: &Path, tracker: &mut Tracker) {
    let Ok(len) = fs::metadata(path).map(|m| m.len()) else {
        return;
    };
    let mut pos = len.saturating_sub(BACKFILL_BYTES);
    let mut partial = Vec::new();
    let mut lines = read_new_lines(path, &mut pos, &mut partial);
    if len > BACKFILL_BYTES && !lines.is_empty() {
        lines.remove(0); // Starts mid-line.
    }
    for line in lines {
        if let Some(parsed) = parse_line(&line) {
            tracker.handle(&parsed);
        }
    }
    tracker.detach();
}

pub fn start(app: AppHandle) {
    {
        let state = app.state::<AppState>();
        state.tracker.lock().unwrap().tracker = Tracker::from_runs(load_runs(&app));
    }
    thread::spawn(move || {
        let mut current_override: Option<String> = None;
        let mut path: Option<PathBuf> = None;
        let mut pos = 0u64;
        let mut partial = Vec::new();
        let mut last_search = Instant::now() - Duration::from_secs(60);

        loop {
            thread::sleep(POLL);
            let state = app.state::<AppState>();
            let wanted = state.settings.lock().unwrap().client_log_path.clone();
            if wanted != current_override {
                current_override = wanted;
                path = None;
                last_search = Instant::now() - Duration::from_secs(60);
            }

            let Some(log) = path.clone() else {
                if last_search.elapsed() < Duration::from_secs(10) {
                    continue;
                }
                last_search = Instant::now();
                let found = find_client_log(current_override.as_deref());
                {
                    let mut runtime = state.tracker.lock().unwrap();
                    if let Some(found) = &found {
                        if runtime.tracker.runs.is_empty() {
                            backfill(found, &mut runtime.tracker);
                        }
                        pos = fs::metadata(found).map(|m| m.len()).unwrap_or(0);
                        partial.clear();
                    }
                    runtime.log_path = found.clone();
                    runtime.live_since = None;
                }
                path = found;
                publish(&app);
                continue;
            };

            let lines = read_new_lines(&log, &mut pos, &mut partial);
            if lines.is_empty() {
                continue;
            }
            let mut changed = false;
            {
                let mut runtime = state.tracker.lock().unwrap();
                for line in lines {
                    let Some(parsed) = parse_line(&line) else {
                        continue;
                    };
                    let is_area = matches!(parsed.kind, LogKind::Area { .. });
                    if runtime.tracker.handle(&parsed) {
                        changed = true;
                    }
                    if is_area {
                        runtime.live_since = runtime.tracker.in_map().then(Instant::now);
                    }
                }
            }
            if changed {
                publish(&app);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(tracker: &mut Tracker, lines: &[&str]) {
        for line in lines {
            if let Some(parsed) = parse_line(line) {
                tracker.handle(&parsed);
            }
        }
    }

    #[test]
    fn parses_area_scene_level_and_death() {
        let area = parse_line(
            r#"2026/12/17 20:32:49 15114125 2caa05ff [DEBUG Client 4460] Generating level 71 area "MapCabaret" with seed 26254068"#,
        )
        .unwrap();
        assert_eq!(area.day, "2026-12-17");
        assert_eq!(
            area.kind,
            LogKind::Area {
                level: 71,
                code: "MapCabaret".into(),
                seed: 26254068
            }
        );

        let scene = parse_line(
            "2026/12/17 21:16:27 17731703 775ae813 [INFO Client 4460] [SCENE] Set Source [Limestone Hideout]",
        )
        .unwrap();
        assert_eq!(scene.kind, LogKind::Scene("Limestone Hideout".into()));

        let level = parse_line(
            "2026/12/17 21:08:12 17236671 3ef23181 [INFO Client 4460] : Hero (Infernalist) is now level 78",
        )
        .unwrap();
        assert_eq!(level.kind, LogKind::LevelUp(78));

        let death = parse_line(
            "2026/12/17 20:49:33 16118062 3ef23181 [INFO Client 4460] : Hero has been slain.",
        )
        .unwrap();
        assert_eq!(death.kind, LogKind::Death);
    }

    #[test]
    fn ignores_chat_and_garbage() {
        assert!(parse_line("").is_none());
        assert!(parse_line("not a log line at all, but long enough").is_none());
        // A chat message that imitates a system message is not one.
        assert!(parse_line(
            "2026/12/17 20:49:33 16118062 3ef23181 [INFO Client 4460] #Someone: Hero has been slain."
        )
        .is_none());
    }

    #[test]
    fn timestamps_are_seconds_apart() {
        let a = parse_timestamp("2026/12/31 23:59:59 x").unwrap().0;
        let b = parse_timestamp("2027/01/01 00:00:01 x").unwrap().0;
        assert_eq!(b - a, 2);
        assert_eq!(parse_timestamp("1970/01/01 00:00:00").unwrap().0, 0);
    }

    #[test]
    fn tracks_a_map_run_with_a_hideout_break() {
        let mut t = Tracker::default();
        feed(
            &mut t,
            &[
                r#"2026/12/17 20:30:00 1 a [DEBUG Client 1] Generating level 65 area "HideoutLimestone" with seed 1"#,
                r#"2026/12/17 20:32:49 1 a [DEBUG Client 1] Generating level 71 area "MapCabaret" with seed 26254068"#,
                "2026/12/17 20:32:50 1 a [INFO Client 1] [SCENE] Set Source [(null)]",
                "2026/12/17 20:32:50 1 a [INFO Client 1] [SCENE] Set Source [(unknown)]",
                "2026/12/17 20:32:50 1 a [INFO Client 1] [SCENE] Set Source [Cabaret]",
                "2026/12/17 20:35:00 1 a [INFO Client 1] : Hero has been slain.",
                // Back to the hideout for 60 s: the timer pauses.
                r#"2026/12/17 20:36:49 1 a [DEBUG Client 1] Generating level 65 area "HideoutLimestone" with seed 1"#,
                "2026/12/17 20:36:50 1 a [INFO Client 1] [SCENE] Set Source [Limestone Hideout]",
                "2026/12/17 20:36:55 1 a [INFO Client 1] : Hero has been slain.",
                r#"2026/12/17 20:37:49 1 a [DEBUG Client 1] Generating level 71 area "MapCabaret" with seed 26254068"#,
                r#"2026/12/17 20:40:49 1 a [DEBUG Client 1] Generating level 65 area "HideoutLimestone" with seed 1"#,
            ],
        );
        assert_eq!(t.runs.len(), 1);
        let run = &t.runs[0];
        assert_eq!(run.name, "Cabaret");
        assert_eq!(run.level, 71);
        assert_eq!(run.duration_secs, 240 + 180);
        // The death in the hideout does not count.
        assert_eq!(run.deaths, 1);
        assert!(!t.in_map());
    }

    #[test]
    fn a_new_seed_starts_a_new_run() {
        let mut t = Tracker::default();
        feed(
            &mut t,
            &[
                r#"2026/12/17 20:00:00 1 a [DEBUG Client 1] Generating level 71 area "MapSteppe" with seed 1"#,
                r#"2026/12/17 20:05:00 1 a [DEBUG Client 1] Generating level 71 area "MapSteppe" with seed 2"#,
            ],
        );
        assert_eq!(t.runs.len(), 2);
        assert_eq!(t.runs[0].duration_secs, 300);
        assert_eq!(t.runs[1].name, "Steppe");
        assert_ne!(t.runs[0].id, t.runs[1].id);
        assert!(t.in_map());
    }

    #[test]
    fn loot_replaces_an_earlier_entry_for_the_same_item() {
        let mut t = Tracker::default();
        let item = |quantity| LootItem {
            name: "Exalted Orb".into(),
            image: None,
            quantity,
            unit_divine: 0.004,
        };
        assert!(!t.add_loot(item(1)), "no run yet");
        feed(
            &mut t,
            &[
                r#"2026/12/17 20:00:00 1 a [DEBUG Client 1] Generating level 71 area "MapSteppe" with seed 1"#,
            ],
        );
        assert!(t.add_loot(item(5)));
        assert!(t.add_loot(item(8)));
        assert_eq!(t.runs[0].loot.len(), 1);
        assert_eq!(t.runs[0].loot[0].quantity, 8);
    }

    #[test]
    fn ids_continue_after_a_restart() {
        let mut t = Tracker::default();
        feed(
            &mut t,
            &[
                r#"2026/12/17 20:00:00 1 a [DEBUG Client 1] Generating level 71 area "MapSteppe" with seed 1"#,
            ],
        );
        let mut restored = Tracker::from_runs(t.runs.clone());
        feed(
            &mut restored,
            &[
                r#"2026/12/17 21:00:00 1 a [DEBUG Client 1] Generating level 71 area "MapMire" with seed 9"#,
            ],
        );
        assert_eq!(restored.runs[1].id, restored.runs[0].id + 1);
    }

    #[test]
    fn prettifies_area_codes() {
        assert_eq!(prettify("MapBloomingField"), "Blooming Field");
        assert_eq!(prettify("Abyss_Pinnacle"), "Abyss Pinnacle");
        assert_eq!(prettify("Map"), "Map");
    }
}
