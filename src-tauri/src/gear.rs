//! Prices for gear: rare, magic and unique equipment.
//!
//! Gear has no fixed price, so the app asks the game's official trade site
//! what similar items are listed for: same base type, and every modifier at
//! no less than the item's own value minus a tolerance (10 % by default).
//! The estimate is the median of the cheapest listings.
//!
//! The trade site limits how often it may be asked. Results are cached, and
//! when the limit is near the app waits instead of asking.

// Screen reading is only wired up on Windows so far; elsewhere parts of this
// module are compiled but not called yet.
#![cfg_attr(not(windows), allow(dead_code, unused_imports))]

use crate::pricecheck::PriceIndex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::PathBuf,
    sync::{Arc, Mutex, RwLock},
    time::{Duration, Instant, SystemTime},
};
use tauri::{AppHandle, Manager};

const API: &str = "https://www.pathofexile.com/api/trade2";
const USER_AGENT: &str = concat!(
    "exile-ledger/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/MarcoFaul/poe2-price-checker)"
);
/// Reference lists (modifier texts, base types) are reloaded after a day.
const DATA_TTL: Duration = Duration::from_secs(24 * 3600);
/// How long "no offers" is believed.
const PRICE_TTL: Duration = Duration::from_secs(600);
/// How long a found price is kept, also across restarts.
const SAVED_SECS: u64 = 24 * 60 * 60;
const SAVED_FILE: &str = "gear-prices.json";

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
const FAILURE_TTL: Duration = Duration::from_secs(30);
/// Searches allowed per time window, kept below the site's own limits
/// (5 in 10 s, 15 in 60 s, 30 in 300 s).
const LIMITS: [(usize, u64); 3] = [(4, 10), (12, 60), (26, 300)];
/// The cheapest listings the estimate is taken from.
const SAMPLE: usize = 10;

#[derive(Debug, Clone, PartialEq)]
struct StatRef {
    id: String,
    /// "explicit", "implicit", "rune", …
    group: String,
    /// The modifier changes the item's own values ("(Local)" on the site).
    local: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Base {
    name: String,
    /// Weapons and armour carry "local" modifiers.
    local: bool,
}

/// What the trade site knows: modifier texts, base types, currencies.
#[derive(Debug, Default)]
pub struct TradeData {
    stats: HashMap<String, Vec<StatRef>>,
    bases: HashMap<String, Base>,
    /// Unique name → base type.
    uniques: HashMap<String, (String, String)>,
    /// Currency id used in prices → item name.
    currencies: HashMap<String, String>,
}

/// Letters only, lower case, with i and l merged because text recognition
/// confuses them. "%" is kept: it tells "+# to X" from "+#% to X".
fn stat_key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphabetic() || *c == '%')
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'i' { 'l' } else { c })
        .collect()
}

pub(crate) fn name_key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'i' { 'l' } else { c })
        .collect()
}

pub(crate) fn edit_distance(a: &str, b: &str, limit: usize) -> usize {
    if a.len().abs_diff(b.len()) > limit {
        return limit + 1;
    }
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let current = row[j + 1];
            row[j + 1] = (previous + usize::from(ca != cb))
                .min(current + 1)
                .min(row[j] + 1);
            previous = current;
        }
    }
    row[b.len()]
}

impl TradeData {
    pub fn from_json(stats: &Value, items: &Value, statics: &Value) -> Self {
        let mut data = TradeData::default();
        let groups = |value: &Value| value["result"].as_array().cloned().unwrap_or_default();

        for group in groups(stats) {
            for entry in group["entries"].as_array().into_iter().flatten() {
                let (Some(id), Some(text)) = (entry["id"].as_str(), entry["text"].as_str()) else {
                    continue;
                };
                // Modifiers spanning several lines cannot be matched line by line.
                if text.contains('\n') {
                    continue;
                }
                let local = text.ends_with("(Local)");
                let key = stat_key(text.trim_end_matches("(Local)"));
                if key.len() < 5 {
                    continue;
                }
                data.stats.entry(key).or_default().push(StatRef {
                    id: id.to_string(),
                    group: entry["type"].as_str().unwrap_or("explicit").to_string(),
                    local,
                });
            }
        }

        for group in groups(items) {
            let id = group["id"].as_str().unwrap_or_default();
            if !matches!(id, "accessory" | "armour" | "weapon" | "flask" | "jewel") {
                continue;
            }
            let local = matches!(id, "armour" | "weapon");
            for entry in group["entries"].as_array().into_iter().flatten() {
                let Some(base) = entry["type"].as_str() else {
                    continue;
                };
                match entry["name"].as_str() {
                    Some(name) => {
                        data.uniques
                            .insert(name_key(name), (name.to_string(), base.to_string()));
                    }
                    None => {
                        data.bases.insert(
                            name_key(base),
                            Base {
                                name: base.to_string(),
                                local,
                            },
                        );
                    }
                }
            }
        }

        for group in groups(statics) {
            for entry in group["entries"].as_array().into_iter().flatten() {
                if let (Some(id), Some(text)) = (entry["id"].as_str(), entry["text"].as_str()) {
                    if !text.is_empty() {
                        data.currencies.insert(id.to_string(), text.to_string());
                    }
                }
            }
        }
        data
    }

    /// The base type a magic item's name contains: "Stout Gold Ring of the
    /// Fox" → "Gold Ring". The longest match wins.
    fn base_within(&self, name: &str) -> Option<&Base> {
        let key = name_key(name);
        self.bases
            .iter()
            .filter(|(base, _)| base.len() >= 6 && key.contains(base.as_str()))
            .max_by_key(|(base, _)| base.len())
            .map(|(_, base)| base)
    }

    /// Whether a line of text holds the base type of a piece of gear.
    pub fn mentions_base(&self, text: &str) -> bool {
        self.bases.contains_key(&name_key(text)) || self.base_within(text).is_some()
    }

    /// The modifiers a line may stand for, and whether the line had to be
    /// corrected to find them.
    fn stat_candidates(&self, key: &str, fuzzy: bool) -> Option<(&Vec<StatRef>, bool)> {
        if let Some(found) = self.stats.get(key) {
            return Some((found, false));
        }
        if !fuzzy || key.len() < 10 {
            return None;
        }
        // Allow for misread letters, if that points at one modifier only.
        let allowed = (key.len() / 12).max(1);
        let mut best: Option<(usize, &Vec<StatRef>)> = None;
        let mut tied = false;
        for (candidate, refs) in &self.stats {
            let distance = edit_distance(candidate, key, allowed);
            if distance > allowed {
                continue;
            }
            match best {
                Some((d, _)) if distance > d => {}
                Some((d, _)) if distance == d => tied = true,
                _ => {
                    best = Some((distance, refs));
                    tied = false;
                }
            }
        }
        best.filter(|_| !tied).map(|(_, refs)| (refs, true))
    }

    /// Finds the trade site's id for one modifier line of an item.
    fn resolve(&self, line: &str, prefer_local: bool, fuzzy: bool) -> Option<Filter> {
        let parsed = parse_mod(line)?;
        // Rune modifiers come from what is socketed, not from the item.
        if parsed.hint == Some("rune") {
            return None;
        }
        let mut value = parsed.value;
        let mut candidates = self.stat_candidates(&parsed.key, fuzzy);
        if candidates.is_none() && parsed.key.contains("reduced") {
            // "10% reduced X" is listed as "#% increased X" with -10.
            candidates = self.stat_candidates(&parsed.key.replace("reduced", "lncreased"), fuzzy);
            value = value.map(|v| -v);
        }
        let (candidates, corrected) = candidates?;
        // A misread line often has a misread number too ("13%" as "1306"):
        // then only ask for the modifier, not for its value.
        if corrected {
            value = None;
        }
        let wanted = parsed.hint.unwrap_or("explicit");
        let order = [
            wanted,
            "explicit",
            "implicit",
            "enchant",
            "desecrated",
            "fractured",
        ];
        let chosen = order.iter().find_map(|group| {
            let mut in_group = candidates.iter().filter(|c| c.group == *group);
            let first = in_group.clone().next()?;
            Some(in_group.find(|c| c.local == prefer_local).unwrap_or(first))
        })?;
        Some(Filter {
            id: chosen.id.clone(),
            value,
        })
    }
}

struct ModLine {
    key: String,
    /// Mean of the numbers in the line ("Adds 3 to 7" → 5).
    value: Option<f64>,
    hint: Option<&'static str>,
}

fn parse_mod(line: &str) -> Option<ModLine> {
    let mut text = line.trim();
    let mut hint = None;
    // The game's copied text marks where a modifier comes from: "(implicit)".
    while let Some(open) = text.rfind(" (") {
        if !text.ends_with(')') {
            break;
        }
        let tag = text[open + 2..text.len() - 1].to_ascii_lowercase();
        let known = [
            "implicit",
            "rune",
            "enchant",
            "fractured",
            "desecrated",
            "crafted",
        ]
        .into_iter()
        .find(|known| *known == tag);
        match known {
            Some(tag) => hint = Some(if tag == "crafted" { "explicit" } else { tag }),
            None if tag == "augmented" || tag == "unmet" => {}
            None => break,
        }
        text = text[..open].trim_end();
    }
    // Lines like "Energy Shield: 123" are properties, not modifiers.
    if text.contains(": ") || text.ends_with(':') {
        return None;
    }

    let mut numbers = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || (matches!(chars[i], '.' | ',')
                        && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
            {
                i += 1;
            }
            let number: String = chars[start..i]
                .iter()
                .map(|c| if *c == ',' { '.' } else { *c })
                .collect();
            if let Ok(mut value) = number.parse::<f64>() {
                if start > 0 && matches!(chars[start - 1], '-' | '−') {
                    value = -value;
                }
                numbers.push(value);
            }
        } else {
            i += 1;
        }
    }
    let key = stat_key(text);
    if key.len() < 5 {
        return None;
    }
    let value = (!numbers.is_empty()).then(|| numbers.iter().sum::<f64>() / numbers.len() as f64);
    Some(ModLine { key, value, hint })
}

#[derive(Debug, Clone, PartialEq)]
struct Filter {
    id: String,
    value: Option<f64>,
}

/// A piece of gear as the trade search needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct GearItem {
    /// What to call it in the overlay.
    pub label: String,
    base: String,
    unique: Option<String>,
    filters: Vec<Filter>,
}

impl GearItem {
    fn new(label: String, base: &Base, unique: Option<String>, mut filters: Vec<Filter>) -> Self {
        filters.sort_by(|a, b| a.id.cmp(&b.id));
        filters.dedup_by(|a, b| a.id == b.id);
        GearItem {
            label,
            base: base.name.clone(),
            unique,
            filters,
        }
    }

    /// The item as worn gear, as far as the screen showed it.
    pub fn worn(&self) -> WornItem {
        WornItem {
            name: self.unique.clone().unwrap_or_else(|| self.label.clone()),
            class: String::new(),
            unique: self.unique.is_some(),
            mods: self
                .filters
                .iter()
                .map(|f| ItemMod {
                    id: f.id.clone(),
                    value: f.value,
                })
                .collect(),
            exact: false,
        }
    }

    /// How many modifiers the search will ask for.
    pub fn modifier_count(&self) -> usize {
        self.filters.len()
    }

    fn cache_key(&self, tolerance: u32, league: &str) -> String {
        let mods: Vec<String> = self
            .filters
            .iter()
            .map(|f| format!("{}={}", f.id, f.value.unwrap_or(0.0)))
            .collect();
        format!(
            "{league}|{tolerance}|{}|{}|{}",
            self.unique.as_deref().unwrap_or(""),
            self.base,
            mods.join(",")
        )
    }

    /// The search sent to the trade site. `at_least` asks for only that many
    /// of the modifiers instead of all of them.
    fn query(&self, tolerance: u32, at_least: Option<usize>) -> Value {
        let keep = 1.0 - f64::from(tolerance.min(90)) / 100.0;
        let filters: Vec<Value> = self
            .filters
            .iter()
            .map(|filter| match filter.value {
                Some(value) if value > 0.0 => {
                    // Whole numbers stay whole; small fractional rolls keep a decimal.
                    let min = if value.fract() == 0.0 && value >= 10.0 {
                        (value * keep).floor()
                    } else {
                        (value * keep * 10.0).floor() / 10.0
                    };
                    json!({ "id": filter.id, "value": { "min": min } })
                }
                _ => json!({ "id": filter.id }),
            })
            .collect();
        let stats = match at_least {
            Some(count) => {
                json!({ "type": "count", "value": { "min": count }, "filters": filters })
            }
            None => json!({ "type": "and", "filters": filters }),
        };
        let mut query = json!({
            // Instant buyout, or the seller is online.
            "status": { "option": "available" },
            "type": self.base,
            "stats": [stats],
        });
        match &self.unique {
            Some(name) => query["name"] = json!(name),
            None => {
                query["filters"] = json!({ "type_filters": { "filters": { "rarity": { "option": "nonunique" } } } });
            }
        }
        json!({ "query": query, "sort": { "price": "asc" } })
    }
}

/// One modifier of an item: which one, and how much of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemMod {
    /// The trade site's id, e.g. "explicit.stat_3299347043".
    pub id: String,
    pub value: Option<f64>,
}

/// An item the player wears, for comparing with a build guide.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WornItem {
    pub name: String,
    /// The game's "Item Class" line, e.g. "Gloves".
    pub class: String,
    pub unique: bool,
    pub mods: Vec<ItemMod>,
    /// Read from the game's copied text, not from the screen.
    #[serde(default)]
    pub exact: bool,
}

impl TradeData {
    /// The modifier a line of item text stands for. `local` says whether
    /// the item is a weapon or armour piece.
    pub fn item_mod(&self, line: &str, local: bool) -> Option<ItemMod> {
        let filter = self.resolve(line, local, false)?;
        Some(ItemMod {
            id: filter.id,
            value: filter.value,
        })
    }

    /// A unique item's proper name and base type.
    pub fn unique(&self, name: &str) -> Option<(&str, &str)> {
        self.uniques
            .get(&name_key(name))
            .map(|(name, base)| (name.as_str(), base.as_str()))
    }
}

/// Reads any worn item from the text the game copies for Ctrl+C.
pub fn read_worn(text: &str, data: &TradeData) -> Option<WornItem> {
    let text = text.replace("\r\n", "\n");
    let mut sections = text.split("\n--------\n");
    let header: Vec<&str> = sections.next()?.lines().map(str::trim).collect();
    let field = |name: &str| header.iter().find_map(|line| line.strip_prefix(name));
    let class = field("Item Class: ")?;
    let unique = field("Rarity: ")? == "Unique";
    let names: Vec<&str> = header
        .iter()
        .copied()
        .filter(|line| !line.is_empty() && !line.contains(": "))
        .collect();
    if names.is_empty() {
        return None;
    }
    let local = data
        .bases
        .get(&name_key(names[names.len() - 1]))
        .or_else(|| data.base_within(names[names.len() - 1]))
        .is_some_and(|base| base.local);
    let mut mods: Vec<ItemMod> = sections
        .flat_map(str::lines)
        .filter_map(|line| data.item_mod(line, local))
        .collect();
    mods.dedup_by(|a, b| a.id == b.id);
    Some(WornItem {
        name: if unique {
            names[0].to_string()
        } else {
            names.join(" ")
        },
        class: class.to_string(),
        unique,
        mods,
        exact: true,
    })
}

/// Reads gear from the text the game copies for Ctrl+C on an item.
pub fn from_clipboard(text: &str, data: &TradeData) -> Option<GearItem> {
    let text = text.replace("\r\n", "\n");
    let mut sections = text.split("\n--------\n");
    let header: Vec<&str> = sections.next()?.lines().map(str::trim).collect();
    let rarity = header
        .iter()
        .find_map(|line| line.strip_prefix("Rarity: "))?;
    let names: Vec<&str> = header
        .iter()
        .copied()
        .filter(|line| !line.is_empty() && !line.contains(": "))
        .collect();
    let last = *names.last()?;

    let (base, unique) = match rarity {
        "Unique" => {
            let known = data.uniques.get(&name_key(names[0]));
            let base = data.bases.get(&name_key(last))?;
            (
                base,
                Some(
                    known
                        .map_or(names[0], |(name, _)| name.as_str())
                        .to_string(),
                ),
            )
        }
        "Rare" | "Normal" => (data.bases.get(&name_key(last))?, None),
        "Magic" => (data.base_within(last)?, None),
        _ => return None,
    };

    let mut filters = Vec::new();
    // Unique items roll within fixed ranges; name and base identify them.
    if unique.is_none() {
        for line in sections.flat_map(str::lines) {
            filters.extend(data.resolve(line, base.local, false));
        }
    }
    Some(GearItem::new(names.join(" "), base, unique, filters))
}

/// Reads gear from recognised screen text. `header` is the index of the
/// line holding the base type, `body` the tooltip lines below it.
pub fn from_screen(
    name_above: Option<&str>,
    header: &str,
    body: &[&str],
    data: &TradeData,
) -> Option<GearItem> {
    let exact = data.bases.get(&name_key(header));
    let base = exact.or_else(|| data.base_within(header))?;
    // A tooltip states requirements or at least one modifier; other text on
    // screen that happens to contain a base type does not.
    let mut filters = Vec::new();
    let mut looks_like_item = false;
    for line in body {
        if name_key(line).starts_with("requlres") {
            looks_like_item = true;
        }
        filters.extend(data.resolve(line, base.local, true));
    }
    if !looks_like_item && filters.is_empty() {
        return None;
    }

    let unique = name_above
        .filter(|_| exact.is_some())
        .and_then(|name| data.uniques.get(&name_key(name)))
        .filter(|(_, unique_base)| *unique_base == base.name)
        .map(|(name, _)| name.clone());
    if unique.is_some() {
        filters.clear();
    }
    let label = match (&unique, name_above, exact) {
        (Some(name), _, _) => format!("{name} {}", base.name),
        (None, Some(name), Some(_)) => format!("{name} {}", base.name),
        _ => base.name.clone(),
    };
    Some(GearItem::new(label, base, unique, filters))
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GearPrice {
    /// Median of the cheapest listings, in Divine Orbs.
    pub divine: f64,
    /// How many listings matched in total.
    pub listings: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Quote {
    Priced(GearPrice),
    NoOffers,
    Loading,
    /// Too many searches lately; ask again shortly.
    Limited,
    Failed,
}

impl Quote {
    pub fn status(&self) -> &'static str {
        match self {
            Quote::Priced(_) => "ok",
            Quote::NoOffers => "noOffers",
            Quote::Loading => "loading",
            Quote::Limited => "limited",
            Quote::Failed => "failed",
        }
    }
}

pub struct Trade {
    http: reqwest::Client,
    data: RwLock<Option<Arc<TradeData>>>,
    cache: Mutex<HashMap<String, (Quote, Instant)>>,
    searches: Mutex<VecDeque<Instant>>,
    blocked_until: Mutex<Option<Instant>>,
    cache_dir: Mutex<Option<PathBuf>>,
    /// Prices found, by search and by item name ("name:…"), with the time
    /// they were found (Unix seconds). Kept on disk.
    saved: Mutex<HashMap<String, (GearPrice, u64)>>,
}

impl Trade {
    pub fn new() -> Self {
        Trade {
            http: reqwest::Client::builder()
                .user_agent(USER_AGENT)
                .timeout(Duration::from_secs(15))
                .build()
                .unwrap_or_default(),
            data: RwLock::new(None),
            cache: Mutex::new(HashMap::new()),
            searches: Mutex::new(VecDeque::new()),
            blocked_until: Mutex::new(None),
            cache_dir: Mutex::new(None),
            saved: Mutex::new(HashMap::new()),
        }
    }

    pub fn set_cache_dir(&self, dir: PathBuf) {
        let stored: Option<HashMap<String, (f64, u32, u64)>> =
            fs::read_to_string(dir.join(SAVED_FILE))
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok());
        let now = unix_now();
        *self.saved.lock().unwrap() = stored
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, (_, _, at))| now.saturating_sub(*at) < SAVED_SECS)
            .map(|(key, (divine, listings, at))| (key, (GearPrice { divine, listings }, at)))
            .collect();
        *self.cache_dir.lock().unwrap() = Some(dir);
    }

    fn saved(&self, key: &str) -> Option<GearPrice> {
        let saved = self.saved.lock().unwrap();
        let (price, at) = saved.get(key)?;
        (unix_now().saturating_sub(*at) < SAVED_SECS).then_some(*price)
    }

    fn save(&self, keys: &[String], price: GearPrice) {
        let now = unix_now();
        let mut saved = self.saved.lock().unwrap();
        saved.retain(|_, (_, at)| now.saturating_sub(*at) < SAVED_SECS);
        for key in keys {
            saved.insert(key.clone(), (price, now));
        }
        let Some(dir) = self.cache_dir.lock().unwrap().clone() else {
            return;
        };
        let stored: HashMap<&String, (f64, u32, u64)> = saved
            .iter()
            .map(|(key, (price, at))| (key, (price.divine, price.listings, *at)))
            .collect();
        let _ = fs::create_dir_all(&dir);
        if let Ok(text) = serde_json::to_string(&stored) {
            let _ = fs::write(dir.join(SAVED_FILE), text);
        }
    }

    /// The price found earlier for the item with this name, if any. Names
    /// read from the screen may be off by a letter or two.
    pub fn remembered(&self, label: &str) -> Option<GearPrice> {
        let wanted = name_key(label);
        let now = unix_now();
        let saved = self.saved.lock().unwrap();
        saved
            .iter()
            .filter(|(_, (_, at))| now.saturating_sub(*at) < SAVED_SECS)
            .filter_map(|(key, (price, _))| {
                let name = key.strip_prefix("name:")?;
                let distance = edit_distance(name, &wanted, 2);
                (distance <= 2).then_some((distance, *price))
            })
            .min_by_key(|(distance, _)| *distance)
            .map(|(_, price)| price)
    }

    pub fn data(&self) -> Option<Arc<TradeData>> {
        self.data.read().unwrap().clone()
    }

    async fn reference(&self, name: &str) -> Result<Value, String> {
        let path = self
            .cache_dir
            .lock()
            .unwrap()
            .as_ref()
            .map(|dir| dir.join(format!("{name}.json")));
        let cached = |max_age: Option<Duration>| -> Option<Value> {
            let path = path.as_ref()?;
            if let Some(max_age) = max_age {
                let age = SystemTime::now()
                    .duration_since(fs::metadata(path).ok()?.modified().ok()?)
                    .ok()?;
                if age > max_age {
                    return None;
                }
            }
            serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
        };
        if let Some(fresh) = cached(Some(DATA_TTL)) {
            return Ok(fresh);
        }
        let fetched: Result<Value, String> = async {
            let text = self
                .http
                .get(format!("{API}/data/{name}"))
                .send()
                .await
                .and_then(|r| r.error_for_status())
                .map_err(|e| e.to_string())?
                .text()
                .await
                .map_err(|e| e.to_string())?;
            let value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            if let Some(path) = &path {
                if let Some(dir) = path.parent() {
                    let _ = fs::create_dir_all(dir);
                }
                let _ = fs::write(path, text);
            }
            Ok(value)
        }
        .await;
        // An old copy is better than none.
        fetched.or_else(|err| cached(None).ok_or(err))
    }

    /// Loads the trade site's reference lists, from disk when fresh.
    pub async fn load_data(&self) -> Result<(), String> {
        let stats = self.reference("stats").await?;
        let items = self.reference("items").await?;
        let statics = self.reference("static").await?;
        let data = TradeData::from_json(&stats, &items, &statics);
        *self.data.write().unwrap() = Some(Arc::new(data));
        Ok(())
    }

    /// Counts one search against the limits, or refuses.
    fn take_search(&self) -> bool {
        let now = Instant::now();
        if self
            .blocked_until
            .lock()
            .unwrap()
            .is_some_and(|until| now < until)
        {
            return false;
        }
        let mut searches = self.searches.lock().unwrap();
        while searches
            .front()
            .is_some_and(|t| now.duration_since(*t) > Duration::from_secs(300))
        {
            searches.pop_front();
        }
        let within = |secs: u64| {
            searches
                .iter()
                .filter(|t| now.duration_since(**t) <= Duration::from_secs(secs))
                .count()
        };
        if LIMITS.iter().any(|(max, secs)| within(*secs) >= *max) {
            return false;
        }
        searches.push_back(now);
        true
    }

    async fn search(&self, league: &str, body: &Value) -> Result<Value, String> {
        let league: String = league
            .bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                    (b as char).to_string()
                }
                other => format!("%{other:02X}"),
            })
            .collect();
        let response = self
            .http
            .post(format!("{API}/search/poe2/{league}"))
            .json(body)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if response.status().as_u16() == 429 {
            let wait = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(60);
            *self.blocked_until.lock().unwrap() = Some(Instant::now() + Duration::from_secs(wait));
            return Err("rate limited".into());
        }
        response
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())
    }

    /// Runs a search and returns the address of its result page on the
    /// trade site.
    pub async fn search_page(&self, league: &str, body: &Value) -> Result<String, String> {
        if !self.take_search() {
            return Err("limited".into());
        }
        let found = self.search(league, body).await?;
        let id = found["id"].as_str().ok_or("failed")?;
        Ok(format!(
            "https://www.pathofexile.com/trade2/search/poe2/{}/{id}",
            league.replace(' ', "%20")
        ))
    }

    async fn lookup(
        &self,
        item: &GearItem,
        tolerance: u32,
        index: &PriceIndex,
        data: &TradeData,
    ) -> Result<Option<GearPrice>, String> {
        // One search per item. Hardly any listing has every modifier of an
        // item with many, so those ask for most of them from the start.
        let count = item.filters.len();
        let at_least = (count >= 3).then(|| (count * 3).div_ceil(5).max(2));
        let found = self
            .search(&index.league, &item.query(tolerance, at_least))
            .await?;
        let total = found["total"].as_u64().unwrap_or(0) as u32;
        let ids: Vec<&str> = found["result"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .take(SAMPLE)
            .collect();
        let Some(search_id) = found["id"].as_str().filter(|_| !ids.is_empty()) else {
            return Ok(None);
        };

        let listings: Value = self
            .http
            .get(format!("{API}/fetch/{}", ids.join(",")))
            .query(&[("query", search_id)])
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;

        let mut prices: Vec<f64> = listings["result"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|listing| {
                let price = &listing["listing"]["price"];
                let amount = price["amount"].as_f64()?;
                let currency = price["currency"].as_str()?;
                let name = data.currencies.get(currency)?;
                let each = index
                    .entries
                    .get(&name.to_lowercase())
                    .map(|entry| entry.divine);
                Some(amount * each.or((currency == "divine").then_some(1.0))?)
            })
            .filter(|divine| *divine > 0.0)
            .collect();
        if prices.is_empty() {
            return Ok(None);
        }
        prices.sort_by(f64::total_cmp);
        let middle = prices.len() / 2;
        let divine = if prices.len().is_multiple_of(2) {
            (prices[middle - 1] + prices[middle]) / 2.0
        } else {
            prices[middle]
        };
        Ok(Some(GearPrice {
            divine,
            listings: total,
        }))
    }

    fn cached(&self, key: &str) -> Option<Quote> {
        if let Some(price) = self.saved(key) {
            return Some(Quote::Priced(price));
        }
        let cache = self.cache.lock().unwrap();
        let (quote, at) = cache.get(key)?;
        let ttl = match quote {
            Quote::Loading => return Some(*quote),
            Quote::Failed | Quote::Limited => FAILURE_TTL,
            _ => PRICE_TTL,
        };
        (at.elapsed() <= ttl).then_some(*quote)
    }

    fn store(&self, key: String, quote: Quote) {
        self.cache
            .lock()
            .unwrap()
            .insert(key, (quote, Instant::now()));
    }
}

fn settings_and_index(app: &AppHandle) -> Option<(u32, PriceIndex)> {
    let state = app.state::<crate::AppState>();
    let tolerance = state.settings.lock().unwrap().gear_tolerance;
    let index = state.prices.lock().unwrap().clone()?;
    Some((tolerance, index))
}

async fn run_lookup(app: &AppHandle, item: &GearItem, key: String) -> Quote {
    let state = app.state::<crate::AppState>();
    let trade = &state.trade;
    let quote = match (settings_and_index(app), trade.data()) {
        (Some((tolerance, index)), Some(data)) => {
            match trade.lookup(item, tolerance, &index, &data).await {
                Ok(Some(price)) => Quote::Priced(price),
                Ok(None) => Quote::NoOffers,
                Err(err) => {
                    eprintln!("gear price search for {} failed: {err}", item.label);
                    Quote::Failed
                }
            }
        }
        _ => Quote::Failed,
    };
    if let Quote::Priced(price) = quote {
        trade.save(
            &[key.clone(), format!("name:{}", name_key(&item.label))],
            price,
        );
    }
    trade.store(key, quote);
    quote
}

fn begin(app: &AppHandle, item: &GearItem) -> Result<String, Quote> {
    let state = app.state::<crate::AppState>();
    let (tolerance, index) = settings_and_index(app).ok_or(Quote::Failed)?;
    let key = item.cache_key(tolerance, &index.league);
    if let Some(quote) = state.trade.cached(&key) {
        return Err(quote);
    }
    if !state.trade.take_search() {
        return Err(Quote::Limited);
    }
    state.trade.store(key.clone(), Quote::Loading);
    Ok(key)
}

/// The current answer for an item, without waiting. Starts a search in the
/// background when there is none yet; ask again to see its result.
pub fn quote(app: &AppHandle, item: &GearItem) -> Quote {
    match begin(app, item) {
        Err(known) => known,
        Ok(key) => {
            let (app, item) = (app.clone(), item.clone());
            tauri::async_runtime::spawn(async move {
                run_lookup(&app, &item, key).await;
            });
            Quote::Loading
        }
    }
}

/// Like [`quote`], but waits for the search to finish.
pub fn quote_blocking(app: &AppHandle, item: &GearItem) -> Quote {
    match begin(app, item) {
        Err(Quote::Loading) => {
            // Another search for the same item is under way: wait for it.
            let state = app.state::<crate::AppState>();
            let (tolerance, index) = match settings_and_index(app) {
                Some(found) => found,
                None => return Quote::Failed,
            };
            let key = item.cache_key(tolerance, &index.league);
            for _ in 0..100 {
                std::thread::sleep(Duration::from_millis(150));
                match state.trade.cached(&key) {
                    Some(Quote::Loading) => {}
                    Some(done) => return done,
                    None => break,
                }
            }
            Quote::Failed
        }
        Err(known) => known,
        Ok(key) => tauri::async_runtime::block_on(run_lookup(app, item, key)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> TradeData {
        let stats = json!({ "result": [
            { "id": "explicit", "entries": [
                { "id": "explicit.life", "text": "# to maximum Life", "type": "explicit" },
                { "id": "explicit.cold", "text": "#% to Cold Resistance", "type": "explicit" },
                { "id": "explicit.es", "text": "# to maximum Energy Shield", "type": "explicit" },
                { "id": "explicit.es_local", "text": "# to maximum Energy Shield (Local)", "type": "explicit" },
                { "id": "explicit.adds", "text": "Adds # to # Fire damage to Attacks", "type": "explicit" },
                { "id": "explicit.rarity", "text": "#% increased Rarity of Items found", "type": "explicit" },
                { "id": "explicit.manacost", "text": "#% increased Mana Cost of Skills", "type": "explicit" },
                { "id": "explicit.two", "text": "First line #\nsecond line", "type": "explicit" }
            ] },
            { "id": "implicit", "entries": [
                { "id": "implicit.rarity", "text": "#% increased Rarity of Items found", "type": "implicit" }
            ] },
            { "id": "rune", "entries": [
                { "id": "rune.cold", "text": "#% to Cold Resistance", "type": "rune" }
            ] }
        ] });
        let items = json!({ "result": [
            { "id": "accessory", "entries": [
                { "type": "Gold Ring" },
                { "type": "Ring" },
                { "type": "Gold Ring", "name": "Andvarius", "flags": { "unique": true } }
            ] },
            { "id": "armour", "entries": [ { "type": "Vaal Cuirass" } ] },
            { "id": "currency", "entries": [ { "type": "Exalted Orb" } ] }
        ] });
        let statics = json!({ "result": [ { "id": "Currency", "entries": [
            { "id": "exalted", "text": "Exalted Orb" }, { "id": "divine", "text": "Divine Orb" }
        ] } ] });
        TradeData::from_json(&stats, &items, &statics)
    }

    const RARE_RING: &str = "Item Class: Rings\r\nRarity: Rare\r\nGloom Loop\r\nGold Ring\r\n--------\r\nRequirements:\r\nLevel: 40\r\n--------\r\nItem Level: 62\r\n--------\r\n12% increased Rarity of Items found (implicit)\r\n--------\r\n+80 to maximum Life\r\n+30% to Cold Resistance\r\n+14% to Cold Resistance (rune)\r\nAdds 3 to 7 Fire damage to Attacks\r\n10% reduced Mana Cost of Skills\r\nSome text nobody lists\r\n";

    fn filter<'a>(item: &'a GearItem, id: &str) -> Option<&'a Filter> {
        item.filters.iter().find(|f| f.id == id)
    }

    #[test]
    fn reads_a_rare_item_from_the_clipboard() {
        let item = from_clipboard(RARE_RING, &data()).unwrap();
        assert_eq!(item.base, "Gold Ring");
        assert_eq!(item.unique, None);
        assert_eq!(item.label, "Gloom Loop Gold Ring");
        assert_eq!(filter(&item, "explicit.life").unwrap().value, Some(80.0));
        assert_eq!(filter(&item, "explicit.cold").unwrap().value, Some(30.0));
        assert_eq!(filter(&item, "implicit.rarity").unwrap().value, Some(12.0));
        // Two numbers are averaged; "reduced" becomes a negative "increased".
        assert_eq!(filter(&item, "explicit.adds").unwrap().value, Some(5.0));
        assert_eq!(
            filter(&item, "explicit.manacost").unwrap().value,
            Some(-10.0)
        );
        // The rune's modifier and unknown text are left out.
        assert!(filter(&item, "rune.cold").is_none());
        assert_eq!(item.filters.len(), 5);
    }

    #[test]
    fn tolerance_lowers_the_required_values() {
        let item = from_clipboard(RARE_RING, &data()).unwrap();
        let query = item.query(10, None);
        let filters = query["query"]["stats"][0]["filters"].as_array().unwrap();
        let min =
            |id: &str| filters.iter().find(|f| f["id"] == id).unwrap()["value"]["min"].clone();
        assert_eq!(min("explicit.life"), json!(72.0));
        assert_eq!(min("explicit.cold"), json!(27.0));
        assert_eq!(min("explicit.adds"), json!(4.5));
        // Negative values are asked for without a bound.
        assert!(filters
            .iter()
            .find(|f| f["id"] == "explicit.manacost")
            .unwrap()["value"]
            .is_null());
        assert_eq!(query["query"]["type"], "Gold Ring");
        assert_eq!(
            query["query"]["filters"]["type_filters"]["filters"]["rarity"]["option"],
            "nonunique"
        );
        assert_eq!(
            item.query(25, None)["query"]["stats"][0]["filters"][2]["value"]["min"],
            json!(60.0)
        );
        assert_eq!(
            item.query(10, Some(4))["query"]["stats"][0]["type"],
            "count"
        );
    }

    #[test]
    fn armour_prefers_local_modifiers() {
        let armour = from_clipboard(
            "Item Class: Body Armours\nRarity: Rare\nDoom Shell\nVaal Cuirass\n--------\nEnergy Shield: 200 (augmented)\n--------\n+55 to maximum Energy Shield\n",
            &data(),
        )
        .unwrap();
        assert!(filter(&armour, "explicit.es_local").is_some());
        let ring = from_clipboard(
            "Item Class: Rings\nRarity: Rare\nDoom Loop\nGold Ring\n--------\n+55 to maximum Energy Shield\n",
            &data(),
        )
        .unwrap();
        assert!(filter(&ring, "explicit.es").is_some());
    }

    #[test]
    fn magic_and_unique_items() {
        let magic = from_clipboard(
            "Item Class: Rings\nRarity: Magic\nStout Gold Ring of the Fox\n--------\n+40 to maximum Life\n",
            &data(),
        )
        .unwrap();
        assert_eq!(magic.base, "Gold Ring");

        let unique = from_clipboard(
            "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring\n--------\n+40 to maximum Life\n",
            &data(),
        )
        .unwrap();
        assert_eq!(unique.unique.as_deref(), Some("Andvarius"));
        assert!(unique.filters.is_empty());
        assert_eq!(unique.query(10, None)["query"]["name"], "Andvarius");
    }

    #[test]
    fn currency_is_not_gear() {
        let text = "Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 3/20\n";
        assert!(from_clipboard(text, &data()).is_none());
    }

    #[test]
    fn reads_gear_from_misread_screen_text() {
        let item = from_screen(
            Some("GLOOM LOOP"),
            "GOLD RlNG",
            &[
                "REQUIRES: LEVEL 40",
                "+80 TO MAXIMUM LIFE",
                "+30% TO COLD RESISTANGE",
                "A SHINY THING",
            ],
            &data(),
        )
        .unwrap();
        assert_eq!(item.base, "Gold Ring");
        assert_eq!(filter(&item, "explicit.life").unwrap().value, Some(80.0));
        // A misread line is matched, but its number is not trusted.
        assert_eq!(filter(&item, "explicit.cold").unwrap().value, None);
        assert_eq!(item.filters.len(), 2);
    }

    #[test]
    fn screen_text_without_item_traits_is_ignored() {
        assert!(from_screen(None, "GOLD RING", &["TRAVEL TO CAER TARTH"], &data()).is_none());
        assert!(from_screen(None, "INVENTORY", &["REQUIRES: LEVEL 40"], &data()).is_none());
    }

    #[test]
    fn unique_on_screen_is_found_by_name() {
        let item = from_screen(
            Some("ANDVARIUS"),
            "GOLD RING",
            &["REQUIRES: LEVEL 40"],
            &data(),
        )
        .unwrap();
        assert_eq!(item.unique.as_deref(), Some("Andvarius"));
    }

    #[test]
    fn searches_are_limited() {
        let trade = Trade::new();
        let allowed = (0..10).filter(|_| trade.take_search()).count();
        assert_eq!(allowed, 4);
    }
}
