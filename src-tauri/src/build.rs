//! Build guide: the gear a build guide asks for, the gear the player wears,
//! and which slot is furthest from the guide.
//!
//! The guide comes from a Mobalytics build page. The page refuses plain web
//! requests, so it is opened in a hidden browser window of this app and the
//! build is read from the data the page itself carries. The player's gear is
//! recorded with a hotkey, one item at a time, from the game's "copy item".
//!
//! "Furthest from the guide" compares modifiers one by one. It is not a
//! damage calculation; modifiers that raise damage merely weigh more.

use crate::gear::{self, ItemMod, TradeData, WornItem};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, fs, path::PathBuf, sync::Mutex, time::Duration};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

const IMPORT_WINDOW: &str = "build-import";
/// Where the page script sends what it read; never actually loaded.
const RESULT_URL: &str = "https://exile-ledger.invalid/import";
const GUIDE_PREFIX: &str = "https://mobalytics.gg/poe-2/";
/// A modifier that raises damage counts this many times in the comparison.
const DAMAGE_WEIGHT: f64 = 3.0;
/// "+# to Level of … Skills" comes before everything else.
const LEVEL_WEIGHT: f64 = 6.0;
/// Trade searches ask for this share of the guide's values.
const SEARCH_SHARE: f64 = 0.8;

/// One item a guide asks for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    /// "helmet", "body", "gloves", "boots", "belt", "amulet", "leftRing",
    /// "rightRing", "mainHand" or "offHand".
    pub slot: String,
    pub name: String,
    #[serde(default)]
    pub unique: bool,
    /// The guide's item class, e.g. "staff".
    #[serde(default)]
    pub class: String,
    /// Modifier lines as the guide states them.
    #[serde(default)]
    pub mods: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub slots: Vec<Target>,
    /// Slots in the order the guide's author would upgrade them.
    #[serde(default)]
    pub priority: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Build {
    #[serde(default)]
    pub url: String,
    pub name: String,
    pub variants: Vec<Variant>,
    #[serde(default)]
    pub active: String,
}

/// What is kept on disk.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Stored {
    pub build: Option<Build>,
    /// Worn items by slot; "ring" holds up to two.
    pub worn: HashMap<String, Vec<WornItem>>,
}

#[derive(Default)]
pub struct Store {
    stored: Mutex<Stored>,
    path: Mutex<Option<PathBuf>>,
}

impl Store {
    pub fn load(&self, path: PathBuf) {
        let stored = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        *self.stored.lock().unwrap() = stored;
        *self.path.lock().unwrap() = Some(path);
    }

    fn change<T>(&self, edit: impl FnOnce(&mut Stored) -> T) -> T {
        let mut stored = self.stored.lock().unwrap();
        let out = edit(&mut stored);
        if let Some(path) = self.path.lock().unwrap().as_ref() {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            if let Ok(text) = serde_json::to_string(&*stored) {
                let _ = fs::write(path, text);
            }
        }
        out
    }

    fn snapshot(&self) -> Stored {
        self.stored.lock().unwrap().clone()
    }
}

/// The slot an item of this class (the game's "Item Class" line) goes in.
pub fn slot_of_class(class: &str) -> Option<&'static str> {
    Some(match class {
        "Helmets" => "helmet",
        "Body Armours" => "body",
        "Gloves" => "gloves",
        "Boots" => "boots",
        "Belts" => "belt",
        "Amulets" => "amulet",
        "Rings" => "ring",
        "Shields" | "Bucklers" | "Foci" | "Quivers" => "offHand",
        "Staves" | "Quarterstaves" | "Wands" | "Sceptres" | "Bows" | "Crossbows" | "Spears"
        | "Flails" | "Claws" | "Daggers" | "Traps" | "One Hand Maces" | "Two Hand Maces"
        | "One Hand Swords" | "Two Hand Swords" | "One Hand Axes" | "Two Hand Axes" => "mainHand",
        _ => return None,
    })
}

/// The slot for an item type as a tooltip names it ("Body Armour", "Staff").
// Called from the screen reader, which only exists on Windows so far.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn slot_of_kind(kind: &str) -> Option<&'static str> {
    let kind: String = kind
        .chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(char::to_lowercase)
        .collect();
    Some(match kind.as_str() {
        "helmet" => "helmet",
        "bodyarmour" => "body",
        "gloves" => "gloves",
        "boots" => "boots",
        "belt" => "belt",
        "amulet" => "amulet",
        "ring" => "ring",
        "shield" | "buckler" | "focus" | "quiver" => "offHand",
        "staff" | "quarterstaff" | "wand" | "sceptre" | "bow" | "crossbow" | "spear" | "flail"
        | "claw" | "dagger" | "trap" | "onehandmace" | "twohandmace" | "onehandsword"
        | "twohandsword" | "onehandaxe" | "twohandaxe" => "mainHand",
        _ => return None,
    })
}

fn worn_slot(target_slot: &str) -> &str {
    match target_slot {
        "leftRing" | "rightRing" => "ring",
        other => other,
    }
}

/// Weapons and armour carry "local" modifiers.
fn is_local(slot: &str) -> bool {
    matches!(
        slot,
        "helmet" | "body" | "gloves" | "boots" | "mainHand" | "offHand"
    )
}

fn trade_category(target: &Target) -> Option<&'static str> {
    Some(match target.slot.as_str() {
        "helmet" => "armour.helmet",
        "body" => "armour.chest",
        "gloves" => "armour.gloves",
        "boots" => "armour.boots",
        "belt" => "accessory.belt",
        "amulet" => "accessory.amulet",
        "leftRing" | "rightRing" => "accessory.ring",
        _ => match target.class.as_str() {
            "staff" => "weapon.staff",
            "wand" => "weapon.wand",
            "sceptre" => "weapon.sceptre",
            "quarterstaff" => "weapon.warstaff",
            "bow" => "weapon.bow",
            "crossbow" => "weapon.crossbow",
            "spear" => "weapon.spear",
            "focus" => "armour.focus",
            "shield" => "armour.shield",
            "buckler" => "armour.buckler",
            "quiver" => "armour.quiver",
            _ => return None,
        },
    })
}

/// Whether a modifier line adds levels to skills.
pub fn adds_skill_levels(line: &str) -> bool {
    line.to_lowercase().contains("to level of")
}

/// Whether a modifier line raises damage dealt.
pub fn raises_damage(line: &str) -> bool {
    let line = line.to_lowercase();
    if ["taken", "recoup", "per enemy", "reflect", "thorns"]
        .iter()
        .any(|word| line.contains(word))
    {
        return false;
    }
    [
        "damage",
        "level of all",
        "cast speed",
        "attack speed",
        "skill speed",
        "critical",
        "penetrat",
        "magnitude",
        "exposure",
    ]
    .iter()
    .any(|word| line.contains(word))
}

/// The part of a modifier id that says what it does: "explicit.stat_1" and
/// "implicit.stat_1" are the same modifier for this comparison.
fn stat_of(id: &str) -> &str {
    id.rsplit('.').next().unwrap_or(id)
}

fn same_name(a: &str, b: &str) -> bool {
    // Guides add notes in brackets: "Darkness Enthroned (gloves)".
    let plain = |name: &str| gear::name_key(name.split(" (").next().unwrap_or(name));
    let (a, b) = (plain(a), plain(b));
    !a.is_empty() && (a == b || a.starts_with(&b) || b.starts_with(&a))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModAdvice {
    pub text: String,
    pub want: Option<f64>,
    pub have: Option<f64>,
    pub damage: bool,
    /// "ok", "low", "missing", or "unknown" when the line is not a modifier
    /// the trade site knows.
    pub state: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotAdvice {
    pub slot: String,
    pub target_name: String,
    pub target_unique: bool,
    /// `None`: no item recorded for this slot yet.
    pub worn_name: Option<String>,
    /// How much of the guide's item the worn one covers, 0 to 1.
    pub covered: f64,
    /// Weighted amount missing; the list is sorted by it.
    pub need: f64,
    pub mods: Vec<ModAdvice>,
    /// Whether a trade search can be made for the guide's item.
    pub searchable: bool,
}

struct Compared {
    covered: f64,
    need: f64,
    mods: Vec<ModAdvice>,
}

fn compare(target: &Target, worn: Option<&WornItem>, data: &TradeData) -> Compared {
    if target.unique {
        let same = worn.is_some_and(|item| item.unique && same_name(&item.name, &target.name));
        let mods = target
            .mods
            .iter()
            .map(|text| ModAdvice {
                text: text.clone(),
                want: None,
                have: None,
                damage: raises_damage(text),
                state: if same { "ok" } else { "missing" },
            })
            .collect();
        return Compared {
            covered: if same { 1.0 } else { 0.0 },
            need: if same { 0.0 } else { DAMAGE_WEIGHT },
            mods,
        };
    }

    let local = is_local(&target.slot);
    let (mut total, mut missing) = (0.0, 0.0);
    let mods = target
        .mods
        .iter()
        .map(|text| {
            let damage = raises_damage(text);
            let weight = if adds_skill_levels(text) {
                LEVEL_WEIGHT
            } else if damage {
                DAMAGE_WEIGHT
            } else {
                1.0
            };
            let Some(wanted) = data.item_mod(text, local) else {
                return ModAdvice {
                    text: text.clone(),
                    want: None,
                    have: None,
                    damage,
                    state: "unknown",
                };
            };
            let found = worn.and_then(|item| {
                item.mods
                    .iter()
                    .find(|m| stat_of(&m.id) == stat_of(&wanted.id))
            });
            let have = found.and_then(|m| m.value);
            let share = match (found, wanted.value, have) {
                (None, _, _) => 0.0,
                (Some(_), Some(want), Some(have)) if want > 0.0 => (have / want).clamp(0.0, 1.0),
                (Some(_), _, _) => 1.0,
            };
            total += weight;
            missing += weight * (1.0 - share);
            ModAdvice {
                text: text.clone(),
                want: wanted.value,
                have,
                damage,
                state: match (found.is_some(), share) {
                    (false, _) => "missing",
                    (true, share) if share < 0.9 => "low",
                    _ => "ok",
                },
            }
        })
        .collect();
    Compared {
        covered: if total > 0.0 {
            1.0 - missing / total
        } else {
            0.0
        },
        need: missing,
        mods,
    }
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%')
            .then(|| text.get(i + 1..i + 3))
            .flatten()
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match hex {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A trade site search for an item like the guide's, with values up to 20 %
/// below the guide's: a starting point to narrow down on the site.
fn trade_query(target: &Target, data: &TradeData) -> Option<Value> {
    let mut query = json!({ "status": { "option": "securable" } });
    if target.unique {
        let name = target.name.split(" (").next().unwrap_or(&target.name);
        match data.unique(name) {
            Some((name, base)) => {
                query["name"] = json!(name);
                query["type"] = json!(base);
            }
            None => query["term"] = json!(name),
        }
    } else {
        let local = is_local(&target.slot);
        let filter = |m: ItemMod| match m.value {
            Some(value) if value > 0.0 => {
                // Whole numbers stay whole: "+5 to Level" asks for 4.
                let min = if value.fract() == 0.0 {
                    (value * SEARCH_SHARE).floor().max(1.0)
                } else {
                    (value * SEARCH_SHARE * 10.0).floor() / 10.0
                };
                json!({ "id": m.id, "value": { "min": min } })
            }
            _ => json!({ "id": m.id }),
        };
        // Skill levels are a must. Of the other modifiers that raise damage
        // most are asked for; the rest only where there are too few of those.
        let (mut levels, mut damage, mut other) = (Vec::new(), Vec::new(), Vec::new());
        for text in &target.mods {
            let Some(found) = data.item_mod(text, local) else {
                continue;
            };
            let group = if adds_skill_levels(text) {
                &mut levels
            } else if raises_damage(text) {
                &mut damage
            } else {
                &mut other
            };
            group.push(filter(found));
        }
        if damage.len() < 2 {
            damage.append(&mut other);
        }
        let mut stats = Vec::new();
        if !levels.is_empty() {
            stats.push(json!({ "type": "and", "filters": levels }));
        }
        if !damage.is_empty() {
            let at_least = (damage.len() * 3).div_ceil(5).max(1);
            stats.push(json!({ "type": "count", "value": { "min": at_least }, "filters": damage }));
        }
        if stats.is_empty() {
            return None;
        }
        query["stats"] = json!(stats);
        if let Some(category) = trade_category(target) {
            query["filters"] =
                json!({ "type_filters": { "filters": { "category": { "option": category } } } });
        }
    }
    Some(json!({ "query": query, "sort": { "price": "asc" } }))
}

/// Compares every slot of a variant with what is worn, the slot furthest
/// from the guide first. Slots without a recorded item come last.
pub fn advise(
    variant: &Variant,
    worn: &HashMap<String, Vec<WornItem>>,
    data: &TradeData,
) -> Vec<SlotAdvice> {
    let rings: &[WornItem] = worn.get("ring").map_or(&[], Vec::as_slice);
    let ring_targets: Vec<&Target> = variant
        .slots
        .iter()
        .filter(|t| worn_slot(&t.slot) == "ring")
        .collect();
    // Two rings can sit either way round: take the way that fits better.
    let swapped = match (ring_targets.as_slice(), rings) {
        ([first, second], [a, b]) => {
            let need = |t: &Target, item: &WornItem| compare(t, Some(item), data).need;
            need(first, b) + need(second, a) < need(first, a) + need(second, b)
        }
        _ => false,
    };

    let mut ring_index = 0;
    let mut advice: Vec<SlotAdvice> = variant
        .slots
        .iter()
        .map(|target| {
            let item = if worn_slot(&target.slot) == "ring" {
                let index = if swapped { 1 - ring_index } else { ring_index };
                ring_index += 1;
                rings.get(index)
            } else {
                worn.get(&target.slot).and_then(|items| items.first())
            };
            let compared = compare(target, item, data);
            SlotAdvice {
                slot: target.slot.clone(),
                target_name: target.name.clone(),
                target_unique: target.unique,
                worn_name: item.map(|item| item.name.clone()),
                covered: compared.covered,
                need: compared.need,
                mods: compared.mods,
                searchable: trade_query(target, data).is_some(),
            }
        })
        .collect();

    let place = |slot: &str| {
        variant
            .priority
            .iter()
            .position(|s| s == slot)
            .unwrap_or(usize::MAX)
    };
    advice.sort_by(|a, b| {
        a.worn_name
            .is_none()
            .cmp(&b.worn_name.is_none())
            .then(b.need.total_cmp(&a.need))
            .then(place(&a.slot).cmp(&place(&b.slot)))
    });
    advice
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantName {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildView {
    pub name: String,
    pub url: String,
    pub variants: Vec<VariantName>,
    pub active: String,
    pub advice: Vec<SlotAdvice>,
    /// False while the trade site's modifier list is not loaded yet; the
    /// comparison is empty until then.
    pub ready: bool,
}

pub fn view(app: &AppHandle) -> Option<BuildView> {
    let state = app.state::<crate::AppState>();
    let stored = state.build.snapshot();
    let build = stored.build?;
    let data = state.trade.data();
    let variant = build
        .variants
        .iter()
        .find(|v| v.id == build.active)
        .or(build.variants.last());
    let advice = match (variant, &data) {
        (Some(variant), Some(data)) => advise(variant, &stored.worn, data),
        _ => Vec::new(),
    };
    Some(BuildView {
        name: build.name,
        url: build.url,
        variants: build
            .variants
            .iter()
            .enumerate()
            .map(|(i, v)| VariantName {
                id: v.id.clone(),
                title: if v.title.is_empty() {
                    format!("{}", i + 1)
                } else {
                    v.title.clone()
                },
            })
            .collect(),
        active: variant.map(|v| v.id.clone()).unwrap_or_default(),
        advice,
        ready: data.is_some(),
    })
}

/// Searches the trade site for the guide's item of a slot and returns the
/// address of the result page.
pub async fn trade_page(app: &AppHandle, slot: String) -> Result<String, String> {
    let state = app.state::<crate::AppState>();
    let build = state.build.snapshot().build.ok_or("failed")?;
    let data = state.trade.data().ok_or("failed")?;
    let league = state
        .prices
        .lock()
        .unwrap()
        .as_ref()
        .map(|index| index.league.clone())
        .ok_or("failed")?;
    let query = build
        .variants
        .iter()
        .find(|v| v.id == build.active)
        .or(build.variants.last())
        .and_then(|variant| variant.slots.iter().find(|t| t.slot == slot))
        .and_then(|target| trade_query(target, &data))
        .ok_or("failed")?;
    state.trade.search_page(&league, &query).await
}

fn changed(app: &AppHandle) {
    let _ = app.emit("build-changed", view(app));
}

pub fn set_variant(app: &AppHandle, id: String) {
    app.state::<crate::AppState>().build.change(|stored| {
        if let Some(build) = stored.build.as_mut() {
            build.active = id;
        }
    });
    changed(app);
}

pub fn remove(app: &AppHandle) {
    app.state::<crate::AppState>()
        .build
        .change(|stored| stored.build = None);
    changed(app);
}

pub fn forget_worn(app: &AppHandle, slot: Option<String>) {
    app.state::<crate::AppState>()
        .build
        .change(|stored| match slot {
            Some(slot) => {
                stored.worn.remove(worn_slot(&slot));
            }
            None => stored.worn.clear(),
        });
    changed(app);
}

/// Records an item as worn. Returns its name, or `None` if it is not gear.
pub fn record_worn(app: &AppHandle, text: &str) -> Option<String> {
    let state = app.state::<crate::AppState>();
    let data = state.trade.data()?;
    let item = gear::read_worn(text, &data)?;
    let slot = slot_of_class(&item.class)?;
    let name = item.name.clone();
    state.build.change(|stored| {
        let items = stored.worn.entry(slot.to_string()).or_default();
        items.retain(|known| known.name != item.name);
        // Two rings; one of anything else. The oldest makes room.
        let room = if slot == "ring" { 2 } else { 1 };
        while items.len() >= room {
            items.remove(0);
        }
        items.push(item);
    });
    changed(app);
    Some(name)
}

/// Notes an item whose tooltip was read from the screen as worn, if a guide
/// is loaded. A reading from the game's copied text is never replaced by
/// one from the screen, and a fuller screen reading not by a poorer one.
// Called from the screen reader, which only exists on Windows so far.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn record_seen(app: &AppHandle, kind: &str, mut item: WornItem) {
    let Some(slot) = slot_of_kind(kind) else {
        return;
    };
    let state = app.state::<crate::AppState>();
    let key = gear::name_key(&item.name);
    let same = |known: &WornItem| gear::edit_distance(&gear::name_key(&known.name), &key, 2) <= 2;
    let stored = state.build.snapshot();
    if stored.build.is_none() {
        return;
    }
    let known = stored
        .worn
        .get(slot)
        .and_then(|items| items.iter().find(|known| same(known)));
    if known.is_some_and(|known| known.exact || known.mods.len() >= item.mods.len()) {
        return;
    }
    item.class = kind.to_string();
    state.build.change(|stored| {
        let items = stored.worn.entry(slot.to_string()).or_default();
        items.retain(|known| !same(known));
        let room = if slot == "ring" { 2 } else { 1 };
        while items.len() >= room {
            items.remove(0);
        }
        items.push(item);
    });
    changed(app);
}

/// Runs in the guide's page: waits for the data the page carries, picks the
/// gear out of it and hands it over by navigating to [`RESULT_URL`], which
/// the app intercepts.
const READ_GUIDE: &str = r#"
(function () {
  if (window.top !== window || location.hostname !== "mobalytics.gg") return;
  var SLOTS = ["helmet", "body", "gloves", "boots", "belt", "amulet",
               "leftRing", "rightRing", "mainHand", "offHand"];
  function done(result) {
    location.href = "https://exile-ledger.invalid/import#" +
      encodeURIComponent(JSON.stringify(result));
  }
  function find(node, test, depth) {
    if (!node || typeof node !== "object" || depth > 12) return null;
    if (test(node)) return node;
    var keys = Object.keys(node);
    for (var i = 0; i < keys.length; i++) {
      var hit = find(node[keys[i]], test, depth + 1);
      if (hit) return hit;
    }
    return null;
  }
  function read() {
    var doc = find(window.__PRELOADED_STATE__, function (n) {
      return n.data && n.data.buildVariants && n.data.buildVariants.values;
    }, 0);
    if (!doc) return null;
    var titles = {};
    (function walk(node, depth) {
      if (!node || typeof node !== "object" || depth > 12) return;
      if (Array.isArray(node.childrenVariants)) {
        node.childrenVariants.forEach(function (v) {
          if (v && v.id) titles[v.id] = v.title || "";
        });
      }
      Object.keys(node).forEach(function (k) { walk(node[k], depth + 1); });
    })(doc.content, 0);
    var variants = doc.data.buildVariants.values.map(function (variant) {
      var gear = variant.equipment || {};
      var slots = [];
      SLOTS.forEach(function (slot) {
        var entry = gear[slot];
        var item = entry && (entry.commonItem || (entry.set1 && entry.set1.commonItem));
        if (!item || !item.name) return;
        slots.push({
          slot: slot,
          name: item.name,
          unique: !!item.isUnique,
          class: item.itemClassSlug || "",
          mods: (item.explicitDescriptions || [])
            .map(function (d) { return d && d.description; })
            .filter(Boolean),
        });
      });
      return {
        id: String(variant.id),
        title: titles[variant.id] || "",
        slots: slots,
        priority: (gear.priorityList || [])
          .filter(function (p) { return p && !p.isExcluded; })
          .map(function (p) { return p.type; }),
      };
    }).filter(function (v) { return v.slots.length > 0; });
    return { name: doc.data.name || document.title, variants: variants };
  }
  var tries = 0;
  var timer = setInterval(function () {
    tries++;
    var result = null;
    try { result = read(); } catch (e) { /* not there yet */ }
    if (result && result.variants.length) { clearInterval(timer); done(result); }
    else if (tries > 80) { clearInterval(timer); done({ error: "no build on this page" }); }
  }, 250);
})();
"#;

/// The variant a guide link points at: its "activeVariantId" parameter.
fn variant_in_link(url: &str) -> Option<String> {
    let decoded = decode(url);
    let after = decoded.split("activeVariantId,").nth(1)?;
    let id: String = after
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    (!id.is_empty()).then_some(id)
}

/// Loads a guide page and stores the gear it asks for.
pub async fn import(app: &AppHandle, url: String) -> Result<(), String> {
    let url = url.trim().to_string();
    if !url.starts_with(GUIDE_PREFIX) {
        return Err("notGuide".into());
    }
    let page = url.split('?').next().unwrap_or(&url).to_string();
    let address = page.parse().map_err(|_| "notGuide".to_string())?;

    if let Some(old) = app.get_webview_window(IMPORT_WINDOW) {
        let _ = old.destroy();
    }
    let (sender, receiver) = tokio::sync::oneshot::channel::<String>();
    let sender = Mutex::new(Some(sender));
    let window = WebviewWindowBuilder::new(app, IMPORT_WINDOW, WebviewUrl::External(address))
        .title("Exile Ledger")
        .visible(false)
        .skip_taskbar(true)
        .inner_size(1200.0, 900.0)
        .initialization_script(READ_GUIDE)
        .on_navigation(move |target| {
            if !target.as_str().starts_with(RESULT_URL) {
                return true;
            }
            if let Some(sender) = sender.lock().unwrap().take() {
                let _ = sender.send(decode(target.fragment().unwrap_or_default()));
            }
            false
        })
        .build()
        .map_err(|e| e.to_string())?;

    let answer = tokio::time::timeout(Duration::from_secs(40), receiver).await;
    let _ = window.destroy();
    let text = match answer {
        Ok(Ok(text)) => text,
        _ => return Err("timeout".into()),
    };
    let value: Value = serde_json::from_str(&text).map_err(|_| "noBuild".to_string())?;
    if value.get("error").is_some() {
        return Err("noBuild".into());
    }
    let mut build: Build = serde_json::from_value(value).map_err(|_| "noBuild".to_string())?;
    if build.variants.is_empty() {
        return Err("noBuild".into());
    }
    build.active = variant_in_link(&url)
        .filter(|id| build.variants.iter().any(|v| v.id == *id))
        .or_else(|| build.variants.last().map(|v| v.id.clone()))
        .unwrap_or_default();
    build.url = page;
    app.state::<crate::AppState>()
        .build
        .change(|stored| stored.build = Some(build));
    changed(app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> TradeData {
        TradeData::from_json(
            &json!({ "result": [ { "id": "explicit", "entries": [
                { "id": "explicit.life", "text": "# to maximum Life", "type": "explicit" },
                { "id": "explicit.cold", "text": "#% to Cold Resistance", "type": "explicit" },
                { "id": "explicit.spell", "text": "#% increased Spell Damage", "type": "explicit" },
                { "id": "explicit.chaos", "text": "# to Level of all Chaos Spell Skills", "type": "explicit" }
            ] } ] }),
            &json!({ "result": [
                { "id": "armour", "entries": [ { "type": "Adorned Gloves" } ] },
                { "id": "accessory", "entries": [
                    { "type": "Topaz Ring" },
                    { "type": "Fine Belt", "name": "Darkness Enthroned", "flags": { "unique": true } }
                ] }
            ] }),
            &json!({ "result": [] }),
        )
    }

    fn target(slot: &str, name: &str, mods: &[&str]) -> Target {
        Target {
            slot: slot.into(),
            name: name.into(),
            unique: false,
            class: String::new(),
            mods: mods.iter().map(|m| m.to_string()).collect(),
        }
    }

    fn worn(class: &str, name: &str, mods: &[&str]) -> WornItem {
        let text = format!(
            "Item Class: {class}\nRarity: Rare\n{name}\n--------\n{}\n",
            mods.join("\n")
        );
        gear::read_worn(&text, &data()).unwrap()
    }

    #[test]
    fn damage_lines_are_told_apart() {
        assert!(raises_damage("67% more Spell Damage"));
        assert!(raises_damage("+5 to Level of all Chaos Spell Skills"));
        assert!(raises_damage("34% increased Cast Speed"));
        assert!(!raises_damage("+139 to maximum Life"));
        assert!(!raises_damage("Gain 69 Life per enemy killed"));
        assert!(!raises_damage("10% of Damage taken Recouped as Life"));
    }

    #[test]
    fn the_slot_furthest_from_the_guide_comes_first() {
        let variant = Variant {
            id: "v".into(),
            title: "Endgame".into(),
            slots: vec![
                target(
                    "gloves",
                    "Adorned Gloves",
                    &["+100 to maximum Life", "+30% to Cold Resistance"],
                ),
                target(
                    "leftRing",
                    "Topaz Ring",
                    &["80% increased Spell Damage", "+100 to maximum Life"],
                ),
                target("helmet", "Tiara", &["+100 to maximum Life"]),
            ],
            priority: vec!["helmet".into(), "leftRing".into(), "gloves".into()],
        };
        let mut items = HashMap::new();
        items.insert(
            "gloves".to_string(),
            vec![worn(
                "Gloves",
                "Soul Grip\nAdorned Gloves",
                &["+50 to maximum Life", "+30% to Cold Resistance"],
            )],
        );
        items.insert(
            "ring".to_string(),
            vec![worn(
                "Rings",
                "Vengeance Whorl\nTopaz Ring",
                &["+100 to maximum Life"],
            )],
        );
        let advice = advise(&variant, &items, &data());

        // The ring lacks a damage modifier, which weighs three times.
        assert_eq!(advice[0].slot, "leftRing");
        assert_eq!(advice[0].need, 3.0);
        assert_eq!(advice[0].covered, 0.25);
        assert_eq!(advice[0].mods[0].state, "missing");
        assert!(advice[0].mods[0].damage);
        // The gloves have half the life the guide asks for.
        assert_eq!(advice[1].slot, "gloves");
        assert_eq!(advice[1].need, 0.5);
        assert_eq!(advice[1].mods[0].state, "low");
        assert_eq!(advice[1].mods[0].have, Some(50.0));
        assert_eq!(advice[1].mods[1].state, "ok");
        assert_eq!(
            advice[1].worn_name.as_deref(),
            Some("Soul Grip Adorned Gloves")
        );
        // Nothing recorded for the helmet: last, whatever it lacks.
        assert_eq!(advice[2].slot, "helmet");
        assert_eq!(advice[2].worn_name, None);

        assert!(advice[1].searchable);
        let query = trade_query(&variant.slots[0], &data()).unwrap();
        assert_eq!(
            query["query"]["filters"]["type_filters"]["filters"]["category"]["option"],
            "armour.gloves"
        );
        assert_eq!(query["query"]["stats"][0]["value"]["min"], 2);
        assert_eq!(
            query["query"]["stats"][0]["filters"][0]["value"]["min"],
            80.0
        );
    }

    #[test]
    fn weapon_searches_insist_on_skill_levels() {
        let staff = target(
            "mainHand",
            "Rending Staff",
            &[
                "+5 to Level of all Chaos Spell Skills",
                "80% increased Spell Damage",
                "+100 to maximum Life",
            ],
        );
        let query = trade_query(&staff, &data()).unwrap();
        let stats = &query["query"]["stats"];
        // The level is required, at 80 % of the guide's value.
        assert_eq!(stats[0]["type"], "and");
        assert_eq!(stats[0]["filters"][0]["id"], "explicit.chaos");
        assert_eq!(stats[0]["filters"][0]["value"]["min"], 4.0);
        // Too few other damage modifiers: the rest joins them.
        assert_eq!(stats[1]["type"], "count");
        assert_eq!(stats[1]["value"]["min"], 2);
        assert_eq!(stats[1]["filters"][0]["value"]["min"], 64.0);

        // Missing levels weigh most in the ranking.
        let compared = compare(&staff, None, &data());
        assert_eq!(compared.need, 6.0 + 3.0 + 1.0);
    }

    #[test]
    fn unique_targets_match_by_name() {
        let mut belt = target(
            "belt",
            "Darkness Enthroned (gloves)",
            &["100% increased effect"],
        );
        belt.unique = true;
        let text =
            "Item Class: Belts\nRarity: Unique\nDarkness Enthroned\nFine Belt\n--------\nx\n";
        let item = gear::read_worn(text, &data()).unwrap();
        assert_eq!(compare(&belt, Some(&item), &data()).covered, 1.0);
        assert_eq!(compare(&belt, None, &data()).covered, 0.0);
        let query = trade_query(&belt, &data()).unwrap();
        assert_eq!(query["query"]["name"], "Darkness Enthroned");
        assert_eq!(query["query"]["type"], "Fine Belt");
    }

    #[test]
    fn two_rings_are_matched_the_better_way_round() {
        let variant = Variant {
            id: "v".into(),
            title: String::new(),
            slots: vec![
                target("leftRing", "Ring", &["+100 to maximum Life"]),
                target("rightRing", "Ring", &["+30% to Cold Resistance"]),
            ],
            priority: vec![],
        };
        let mut items = HashMap::new();
        items.insert(
            "ring".to_string(),
            vec![
                worn("Rings", "A\nTopaz Ring", &["+30% to Cold Resistance"]),
                worn("Rings", "B\nTopaz Ring", &["+100 to maximum Life"]),
            ],
        );
        let advice = advise(&variant, &items, &data());
        assert!(advice.iter().all(|slot| slot.need == 0.0));
    }

    #[test]
    fn items_go_to_their_slot() {
        assert_eq!(slot_of_class("Body Armours"), Some("body"));
        assert_eq!(slot_of_class("Staves"), Some("mainHand"));
        assert_eq!(slot_of_class("Foci"), Some("offHand"));
        assert_eq!(slot_of_class("Stackable Currency"), None);
        assert_eq!(slot_of_kind("BODY ARMOUR"), Some("body"));
        assert_eq!(slot_of_kind("Ring"), Some("ring"));
        assert_eq!(slot_of_kind("QUALITY: +20%"), None);
    }

    #[test]
    fn the_link_names_the_variant() {
        let url = "https://mobalytics.gg/poe-2/builds/x?ws-ngf5-f7d8=activeVariantId%2Ca4ba38a3-cf5c-4ea5";
        assert_eq!(variant_in_link(url).as_deref(), Some("a4ba38a3-cf5c-4ea5"));
        assert_eq!(
            variant_in_link("https://mobalytics.gg/poe-2/builds/x"),
            None
        );
    }

    #[test]
    fn page_data_is_decoded() {
        assert_eq!(
            decode("%7B%22a%22%3A%22Gr%C3%B6%C3%9Fe%20%2B5%25%22%7D"),
            "{\"a\":\"Größe +5%\"}"
        );
    }
}
