//! poe.ninja PoE2 economy client with a memory + disk cache.
//!
//! poe.ninja serves this API for its own website and gives no stability
//! guarantee, so everything is parsed defensively and cached: at most one
//! request per league/category every `TTL_SECS`, and the last good answer
//! is served (marked `stale`) when the network or the API fails.

use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const BASE: &str = "https://poe.ninja/poe2/api/economy";
const TTL_SECS: u64 = 300;
const LEAGUE_TTL_SECS: u64 = 3600;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct League {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PriceEntry {
    pub id: String,
    pub name: String,
    pub image: Option<String>,
    /// Value of one unit, in Divine Orbs.
    pub divine: f64,
    /// Traded volume, in Divine Orbs.
    pub volume: f64,
    /// Price change over the last seven days, in percent.
    pub change7d: Option<f64>,
    pub sparkline: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub league: String,
    pub category: String,
    /// Unix seconds of the fetch this data came from.
    pub fetched_at: u64,
    /// True when the API could not be reached and cached data is shown.
    pub stale: bool,
    pub exalted_per_divine: f64,
    pub chaos_per_divine: f64,
    pub entries: Vec<PriceEntry>,
}

#[derive(Debug, Deserialize)]
pub struct RawOverview {
    core: RawCore,
    #[serde(default)]
    lines: Vec<RawLine>,
    #[serde(default)]
    items: Vec<RawItem>,
}

#[derive(Debug, Deserialize)]
struct RawCore {
    #[serde(default)]
    rates: HashMap<String, f64>,
    primary: String,
}

#[derive(Debug, Deserialize)]
struct RawLine {
    id: String,
    #[serde(default, rename = "primaryValue")]
    primary_value: Option<f64>,
    #[serde(default, rename = "volumePrimaryValue")]
    volume_primary_value: Option<f64>,
    #[serde(default)]
    sparkline: Option<RawSparkline>,
}

#[derive(Debug, Deserialize)]
struct RawSparkline {
    #[serde(default, rename = "totalChange")]
    total_change: Option<f64>,
    #[serde(default)]
    data: Vec<Option<f64>>,
}

#[derive(Debug, Deserialize)]
struct RawItem {
    id: String,
    name: String,
    #[serde(default)]
    image: Option<String>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn absolute_image(url: &str) -> String {
    if url.starts_with('/') {
        format!("https://poe.ninja{url}")
    } else {
        url.to_string()
    }
}

/// Converts the API answer into Divine-based prices.
///
/// The API prices everything in a "primary" currency and gives `rates` as
/// "how many X one primary buys". The primary is usually Divine but that is
/// not guaranteed, so all values are re-based onto Divine here.
pub fn normalize(raw: RawOverview, league: &str, category: &str, fetched_at: u64) -> Overview {
    let rate = |id: &str| -> Option<f64> {
        if raw.core.primary == id {
            Some(1.0)
        } else {
            raw.core.rates.get(id).copied().filter(|v| *v > 0.0)
        }
    };
    let divine_per_primary = rate("divine").unwrap_or(1.0);
    let per_divine = |id: &str| rate(id).map(|r| r / divine_per_primary).unwrap_or(0.0);

    let items: HashMap<&str, &RawItem> = raw.items.iter().map(|i| (i.id.as_str(), i)).collect();

    let entries = raw
        .lines
        .iter()
        .filter_map(|line| {
            let item = items.get(line.id.as_str())?;
            let value = line.primary_value?;
            Some(PriceEntry {
                id: line.id.clone(),
                name: item.name.clone(),
                image: item.image.as_deref().map(absolute_image),
                divine: value * divine_per_primary,
                volume: line.volume_primary_value.unwrap_or(0.0) * divine_per_primary,
                change7d: line.sparkline.as_ref().and_then(|s| s.total_change),
                sparkline: line
                    .sparkline
                    .as_ref()
                    .map(|s| s.data.clone())
                    .unwrap_or_default(),
            })
        })
        .collect();

    Overview {
        league: league.to_string(),
        category: category.to_string(),
        fetched_at,
        stale: false,
        exalted_per_divine: per_divine("exalted"),
        chaos_per_divine: per_divine("chaos"),
        entries,
    }
}

fn file_safe(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

pub struct NinjaClient {
    http: reqwest::Client,
    overviews: Mutex<HashMap<String, Overview>>,
    leagues: Mutex<Option<(u64, Vec<League>)>>,
    cache_dir: Mutex<Option<PathBuf>>,
}

impl NinjaClient {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .user_agent(concat!("exile-ledger/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(15))
            .build()
            .expect("failed to build HTTP client");
        Self {
            http,
            overviews: Mutex::new(HashMap::new()),
            leagues: Mutex::new(None),
            cache_dir: Mutex::new(None),
        }
    }

    pub fn set_cache_dir(&self, dir: PathBuf) {
        *self.cache_dir.lock().unwrap() = Some(dir);
    }

    fn disk_path(&self, key: &str) -> Option<PathBuf> {
        self.cache_dir
            .lock()
            .unwrap()
            .as_ref()
            .map(|dir| dir.join(format!("{key}.json")))
    }

    fn read_disk(&self, key: &str) -> Option<Overview> {
        let text = fs::read_to_string(self.disk_path(key)?).ok()?;
        serde_json::from_str(&text).ok()
    }

    fn write_disk(&self, key: &str, overview: &Overview) {
        let Some(path) = self.disk_path(key) else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string(overview) {
            let _ = fs::write(path, text);
        }
    }

    pub async fn leagues(&self) -> Result<Vec<League>, String> {
        let cached = self.leagues.lock().unwrap().clone();
        if let Some((at, list)) = &cached {
            if now().saturating_sub(*at) < LEAGUE_TTL_SECS {
                return Ok(list.clone());
            }
        }
        let fetched: Result<Vec<League>, String> = async {
            self.http
                .get(format!("{BASE}/leagues"))
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())
        }
        .await;
        match fetched {
            Ok(list) => {
                *self.leagues.lock().unwrap() = Some((now(), list.clone()));
                Ok(list)
            }
            // Fall back to the last known list rather than an empty dropdown.
            Err(err) => cached.map(|(_, list)| list).ok_or(err),
        }
    }

    async fn fetch(&self, league: &str, category: &str) -> Result<Overview, String> {
        let raw: RawOverview = self
            .http
            .get(format!("{BASE}/exchange/current/overview"))
            .query(&[("league", league), ("type", category)])
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        Ok(normalize(raw, league, category, now()))
    }

    pub async fn overview(
        &self,
        league: &str,
        category: &str,
        force: bool,
    ) -> Result<Overview, String> {
        if !category.chars().all(|c| c.is_ascii_alphanumeric()) || category.is_empty() {
            return Err(format!("invalid category: {category}"));
        }
        let key = format!("{}__{}", file_safe(league), category);

        let mut cached = self.overviews.lock().unwrap().get(&key).cloned();
        if cached.is_none() {
            cached = self.read_disk(&key);
        }
        if let Some(hit) = &cached {
            if !force && now().saturating_sub(hit.fetched_at) < TTL_SECS {
                let mut fresh = hit.clone();
                fresh.stale = false;
                return Ok(fresh);
            }
        }

        match self.fetch(league, category).await {
            Ok(overview) => {
                self.overviews
                    .lock()
                    .unwrap()
                    .insert(key.clone(), overview.clone());
                self.write_disk(&key, &overview);
                Ok(overview)
            }
            Err(err) => match cached {
                Some(mut old) => {
                    old.stale = true;
                    Ok(old)
                }
                None => Err(err),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "core": {
            "items": [{"id":"divine","name":"Divine Orb"}],
            "rates": {"exalted": 267.5, "chaos": 19.15},
            "primary": "divine",
            "secondary": "chaos"
        },
        "lines": [
            {"id":"alch","primaryValue":0.005214,"volumePrimaryValue":378.4,
             "sparkline":{"totalChange":-38.99,"data":[9.98,null,-38.99]}},
            {"id":"unknown","primaryValue":1.0},
            {"id":"noprice"}
        ],
        "items": [
            {"id":"alch","name":"Orb of Alchemy","image":"/poe2/items/alch.webp","category":"Currency"},
            {"id":"noprice","name":"No Price"}
        ]
    }"#;

    #[test]
    fn normalizes_divine_primary() {
        let raw: RawOverview = serde_json::from_str(SAMPLE).unwrap();
        let o = normalize(raw, "Standard", "Currency", 42);
        assert_eq!(o.exalted_per_divine, 267.5);
        assert_eq!(o.chaos_per_divine, 19.15);
        // Lines without a matching item or without a price are dropped.
        assert_eq!(o.entries.len(), 1);
        let alch = &o.entries[0];
        assert_eq!(alch.name, "Orb of Alchemy");
        assert_eq!(alch.divine, 0.005214);
        assert_eq!(alch.change7d, Some(-38.99));
        assert_eq!(alch.sparkline, vec![Some(9.98), None, Some(-38.99)]);
        assert_eq!(
            alch.image.as_deref(),
            Some("https://poe.ninja/poe2/items/alch.webp")
        );
    }

    #[test]
    fn rebases_when_primary_is_not_divine() {
        // Priced in Exalted: one Exalted buys 0.004 Divine and 0.08 Chaos.
        let raw: RawOverview = serde_json::from_str(
            r#"{
                "core": {"rates": {"divine": 0.004, "chaos": 0.08}, "primary": "exalted"},
                "lines": [{"id":"x","primaryValue":500.0}],
                "items": [{"id":"x","name":"X"}]
            }"#,
        )
        .unwrap();
        let o = normalize(raw, "L", "Currency", 0);
        assert!((o.exalted_per_divine - 250.0).abs() < 1e-9);
        assert!((o.chaos_per_divine - 20.0).abs() < 1e-9);
        assert!((o.entries[0].divine - 2.0).abs() < 1e-9);
    }

    #[test]
    fn file_safe_strips_path_characters() {
        assert_eq!(file_safe("HC ../x"), "HC____x");
    }
}
