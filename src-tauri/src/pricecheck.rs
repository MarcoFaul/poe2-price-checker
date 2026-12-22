//! Price check: one hotkey press copies the hovered item (the game's own
//! Ctrl+C), reads the text from the clipboard and looks the price up.
//!
//! One key press by the player triggers exactly one Ctrl+C. Nothing is sent
//! to the game on a timer or without a key press.

use crate::{
    gear,
    tracker::{self, LootItem},
    AppState,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::atomic::Ordering,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager};

/// Categories poe.ninja serves for PoE2. Keep in sync with `src/lib/api.ts`.
pub const CATEGORIES: [&str; 14] = [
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
];

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedItem {
    /// Name lines of the item header (one, or name + base type).
    pub names: Vec<String>,
    pub quantity: u32,
    pub level: Option<u32>,
}

fn digits(text: &str) -> Option<u32> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// Parses the text the game puts on the clipboard for Ctrl+C on an item.
pub fn parse_item(text: &str) -> Option<ParsedItem> {
    let text = text.replace("\r\n", "\n");
    let mut lines = text.lines().map(str::trim);

    // Header: "Item Class: …", "Rarity: …", then the name until "--------".
    let first = lines.next()?;
    if !first.contains(':') {
        return None;
    }
    let mut names = Vec::new();
    let mut body = Vec::new();
    let mut in_header = true;
    for line in lines {
        if line.starts_with("--------") {
            in_header = false;
        } else if in_header {
            if !line.is_empty() && !line.contains(": ") {
                names.push(line.to_string());
            }
        } else {
            body.push(line);
        }
    }
    if names.is_empty() {
        return None;
    }

    // "Stack Size: 1,234/5,000"
    let quantity = body
        .iter()
        .find_map(|line| line.strip_prefix("Stack Size: "))
        .and_then(|rest| rest.split('/').next())
        .and_then(digits)
        .filter(|q| *q > 0)
        .unwrap_or(1);
    let level = body
        .iter()
        .find_map(|line| line.strip_prefix("Level: "))
        .and_then(digits);

    Some(ParsedItem {
        names,
        quantity,
        level,
    })
}

impl ParsedItem {
    /// Names to try against the price list, most specific first.
    fn candidates(&self) -> Vec<String> {
        let mut out = Vec::new();
        for name in &self.names {
            if let Some(level) = self.level {
                // poe.ninja lists e.g. "Uncut Skill Gem (Level 16)".
                out.push(format!("{name} (Level {level})"));
            }
            out.push(name.clone());
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct IndexEntry {
    pub name: String,
    pub image: Option<String>,
    pub divine: f64,
}

/// All priced items of one league, by lower-case name.
#[derive(Debug, Clone, Default)]
pub struct PriceIndex {
    pub league: String,
    pub entries: HashMap<String, IndexEntry>,
    pub exalted_per_divine: f64,
    pub chaos_per_divine: f64,
}

impl PriceIndex {
    pub fn lookup(&self, item: &ParsedItem) -> Option<&IndexEntry> {
        item.candidates()
            .iter()
            .find_map(|name| self.entries.get(&name.to_lowercase()))
    }
}

/// Loads every category for the active league. Categories that fail keep
/// their previous prices.
pub async fn refresh_index(app: &AppHandle) {
    let state = app.state::<AppState>();
    let chosen = state.settings.lock().unwrap().league.clone();
    let league = match chosen {
        Some(league) => league,
        None => match state.ninja.leagues().await {
            Ok(leagues) if !leagues.is_empty() => leagues[0].id.clone(),
            _ => return,
        },
    };

    let mut index = state
        .prices
        .lock()
        .unwrap()
        .clone()
        .filter(|old| old.league == league)
        .unwrap_or_else(|| PriceIndex {
            league: league.clone(),
            ..Default::default()
        });

    for category in CATEGORIES {
        let Ok(overview) = state.ninja.overview(&league, category, false).await else {
            continue;
        };
        if category == "Currency" {
            index.exalted_per_divine = overview.exalted_per_divine;
            index.chaos_per_divine = overview.chaos_per_divine;
        }
        for entry in overview.entries {
            index.entries.insert(
                entry.name.to_lowercase(),
                IndexEntry {
                    name: entry.name,
                    image: entry.image,
                    divine: entry.divine,
                },
            );
        }
    }
    *state.prices.lock().unwrap() = Some(index);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceResult {
    /// "ok", "noItem" (nothing under the cursor), "noPrice", "noMap", for
    /// gear "noOffers", "limited" and "failed", and after recording an item
    /// as worn "worn" or "notGear".
    pub status: &'static str,
    pub name: String,
    pub image: Option<String>,
    pub quantity: u32,
    pub unit_divine: f64,
    pub total_divine: f64,
    pub exalted_per_divine: f64,
    pub chaos_per_divine: f64,
    pub added_to_loot: bool,
    /// Gear only: the number of similar listings the estimate comes from.
    pub listings: Option<u32>,
    /// Cursor position relative to the overlay window, in physical pixels.
    pub x: f64,
    pub y: f64,
    /// Unix milliseconds.
    pub at: u64,
}

fn send_copy(hotkey: &str) -> Result<(), String> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let hotkey = hotkey.to_ascii_lowercase();
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut ctrl_held = hotkey.contains("ctrl") || hotkey.contains("control");
    // With Shift or Alt still held down the game would not copy. Wait for
    // the player to let go of the hotkey; Ctrl may have gone with it.
    #[cfg(windows)]
    if hotkey.contains("shift") || hotkey.contains("alt") {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
        };
        let down = |key: u16| unsafe { GetAsyncKeyState(i32::from(key)) } < 0;
        for _ in 0..80 {
            if !down(VK_SHIFT) && !down(VK_MENU) {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        ctrl_held = down(VK_CONTROL);
    }
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    // Shift or Alt from the hotkey would turn the copy into another command.
    if hotkey.contains("shift") {
        let _ = enigo.key(Key::Shift, Direction::Release);
    }
    if hotkey.contains("alt") {
        let _ = enigo.key(Key::Alt, Direction::Release);
    }
    // If the hotkey itself contains Ctrl the player is holding it already.
    // Pressing and releasing it here would stop the next hotkey press from
    // registering until they let go of Ctrl.
    if !ctrl_held {
        enigo
            .key(Key::Control, Direction::Press)
            .map_err(|e| e.to_string())?;
    }
    let copied = enigo
        .key(Key::Unicode('c'), Direction::Click)
        .map_err(|e| e.to_string());
    if !ctrl_held {
        let _ = enigo.key(Key::Control, Direction::Release);
    }
    copied
}

/// Copies the hovered item and returns its text. The previous clipboard text
/// is restored afterwards.
fn copy_hovered_item(hotkey: &str) -> Option<String> {
    let mut clipboard = arboard::Clipboard::new().ok()?;
    let previous = clipboard.get_text().ok();
    let _ = clipboard.clear();

    let mut copied = None;
    if send_copy(hotkey).is_ok() {
        for _ in 0..20 {
            thread::sleep(Duration::from_millis(15));
            if let Ok(text) = clipboard.get_text() {
                if !text.is_empty() {
                    copied = Some(text);
                    break;
                }
            }
        }
    }
    if let Some(previous) = previous {
        let _ = clipboard.set_text(previous);
    }
    copied
}

fn cursor_in_overlay(app: &AppHandle) -> (f64, f64) {
    let cursor = app.cursor_position().ok();
    let origin = app
        .get_webview_window(crate::overlay::OVERLAY_LABEL)
        .and_then(|window| window.outer_position().ok());
    match (cursor, origin) {
        (Some(c), Some(o)) => (c.x - o.x as f64, c.y - o.y as f64),
        _ => (0.0, 0.0),
    }
}

fn check(app: &AppHandle, hotkey: &str, add_to_loot: bool) -> PriceResult {
    let state = app.state::<AppState>();
    let (x, y) = cursor_in_overlay(app);
    let (exalted_per_divine, chaos_per_divine) = state
        .prices
        .lock()
        .unwrap()
        .as_ref()
        .map(|index| (index.exalted_per_divine, index.chaos_per_divine))
        .unwrap_or((0.0, 0.0));
    let mut result = PriceResult {
        status: "noItem",
        name: String::new(),
        image: None,
        quantity: 0,
        unit_divine: 0.0,
        total_divine: 0.0,
        exalted_per_divine,
        chaos_per_divine,
        added_to_loot: false,
        listings: None,
        x,
        y,
        at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0),
    };

    let Some(text) = copy_hovered_item(hotkey) else {
        return result;
    };
    let Some(item) = parse_item(&text) else {
        return result;
    };
    result.name = item.names.join(" ");
    result.quantity = item.quantity;

    let found = state
        .prices
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|index| index.lookup(&item).cloned());
    let Some(entry) = found else {
        result.status = "noPrice";
        // Not a listed item: gear is priced from similar trade listings.
        let gear_prices = state.settings.lock().unwrap().gear_prices;
        let gear = state
            .trade
            .data()
            .filter(|_| gear_prices && !add_to_loot)
            .and_then(|data| gear::from_clipboard(&text, &data));
        if let Some(gear) = gear {
            let quote = gear::quote_blocking(app, &gear);
            result.name = gear.label;
            result.quantity = 1;
            result.status = quote.status();
            if let gear::Quote::Priced(price) = quote {
                result.unit_divine = price.divine;
                result.total_divine = price.divine;
                result.listings = Some(price.listings);
            }
        }
        return result;
    };
    result.status = "ok";
    result.name = entry.name.clone();
    result.image = entry.image.clone();
    result.unit_divine = entry.divine;
    result.total_divine = entry.divine * item.quantity as f64;

    if add_to_loot {
        let added = state.tracker.lock().unwrap().tracker.add_loot(LootItem {
            name: entry.name,
            image: entry.image,
            quantity: item.quantity,
            unit_divine: entry.divine,
        });
        if added {
            result.added_to_loot = true;
            tracker::publish(app);
        } else {
            result.status = "noMap";
        }
    }
    result
}

/// Runs a price check off the hotkey thread. Presses that arrive while one
/// is still running are dropped.
pub fn trigger(app: AppHandle, hotkey: String, add_to_loot: bool) {
    let state = app.state::<AppState>();
    let game = *state.game.lock().unwrap();
    // Where the game window is tracked, only act while the game has focus:
    // never send Ctrl+C into some other application.
    if game.tracking && !game.focused {
        return;
    }
    if state.checking.swap(true, Ordering::SeqCst) {
        return;
    }
    thread::spawn(move || {
        let result = check(&app, &hotkey, add_to_loot);
        let _ = app.emit("price-check", result);
        app.state::<AppState>()
            .checking
            .store(false, Ordering::SeqCst);
    });
}

fn record_worn(app: &AppHandle, hotkey: &str) -> PriceResult {
    let (x, y) = cursor_in_overlay(app);
    let mut result = PriceResult {
        status: "noItem",
        name: String::new(),
        image: None,
        quantity: 0,
        unit_divine: 0.0,
        total_divine: 0.0,
        exalted_per_divine: 0.0,
        chaos_per_divine: 0.0,
        added_to_loot: false,
        listings: None,
        x,
        y,
        at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0),
    };
    let Some(text) = copy_hovered_item(hotkey) else {
        return result;
    };
    let Some(item) = parse_item(&text) else {
        return result;
    };
    result.name = item.names.join(" ");
    result.status = match crate::build::record_worn(app, &text) {
        Some(_) => "worn",
        None => "notGear",
    };
    result
}

/// Records the hovered item as worn; see [`trigger`] for the rules.
pub fn trigger_worn(app: AppHandle, hotkey: String) {
    let state = app.state::<AppState>();
    let game = *state.game.lock().unwrap();
    if game.tracking && !game.focused {
        return;
    }
    if state.checking.swap(true, Ordering::SeqCst) {
        return;
    }
    thread::spawn(move || {
        let result = record_worn(&app, &hotkey);
        let _ = app.emit("price-check", result);
        app.state::<AppState>()
            .checking
            .store(false, Ordering::SeqCst);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXALTED: &str = "Item Class: Stackable Currency\r\nRarity: Currency\r\nExalted Orb\r\n--------\r\nStack Size: 1,028/20\r\n--------\r\nAugments a Rare item with a new random modifier\r\n--------\r\nRight click this item then left click a rare item to apply it.\r\n";

    fn index(names: &[(&str, f64)]) -> PriceIndex {
        PriceIndex {
            league: "L".into(),
            entries: names
                .iter()
                .map(|(name, divine)| {
                    (
                        name.to_lowercase(),
                        IndexEntry {
                            name: name.to_string(),
                            image: None,
                            divine: *divine,
                        },
                    )
                })
                .collect(),
            exalted_per_divine: 250.0,
            chaos_per_divine: 20.0,
        }
    }

    #[test]
    fn parses_a_currency_stack() {
        let item = parse_item(EXALTED).unwrap();
        assert_eq!(item.names, vec!["Exalted Orb"]);
        assert_eq!(item.quantity, 1028);
        assert_eq!(item.level, None);
    }

    #[test]
    fn single_items_count_as_one() {
        let item = parse_item(
            "Item Class: Omen\nRarity: Currency\nOmen of Bartering\n--------\nSome text\n",
        )
        .unwrap();
        assert_eq!(item.quantity, 1);
    }

    #[test]
    fn keeps_name_and_base_type_of_rare_items() {
        let item = parse_item(
            "Item Class: Body Armours\nRarity: Rare\nDoom Shell\nVaal Cuirass\n--------\nArmour: 500\n",
        )
        .unwrap();
        assert_eq!(item.names, vec!["Doom Shell", "Vaal Cuirass"]);
    }

    #[test]
    fn rejects_text_that_is_not_an_item() {
        assert!(parse_item("").is_none());
        assert!(parse_item("just some copied text").is_none());
        assert!(parse_item("Item Class: X\nRarity: Y\n--------\nStack Size: 1/1").is_none());
    }

    #[test]
    fn looks_up_case_insensitively() {
        let index = index(&[("Exalted Orb", 0.004)]);
        let item = parse_item(EXALTED).unwrap();
        assert_eq!(index.lookup(&item).unwrap().divine, 0.004);
    }

    #[test]
    fn uncut_gems_match_by_level() {
        let index = index(&[
            ("Uncut Skill Gem (Level 16)", 0.01),
            ("Uncut Skill Gem (Level 12)", 0.001),
        ]);
        let item = parse_item(
            "Item Class: Uncut Skill Gems\nRarity: Currency\nUncut Skill Gem\n--------\nLevel: 16\n--------\nCreates a Skill Gem\n",
        )
        .unwrap();
        assert_eq!(
            index.lookup(&item).unwrap().name,
            "Uncut Skill Gem (Level 16)"
        );
    }

    #[test]
    fn unknown_items_have_no_price() {
        let index = index(&[("Exalted Orb", 0.004)]);
        let item = parse_item("Item Class: Rings\nRarity: Rare\nGloom Loop\nGold Ring\n--------\n")
            .unwrap();
        assert!(index.lookup(&item).is_none());
    }
}
