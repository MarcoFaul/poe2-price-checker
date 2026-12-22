use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};

/// User settings, stored as JSON in the app's config directory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// "auto" follows the system language; otherwise "en", "de" or "fr".
    pub language: String,
    /// poe.ninja league id. `None` means "current challenge league".
    pub league: Option<String>,
    /// "auto", "divine", "exalted" or "chaos".
    pub display_currency: String,
    pub overlay_enabled: bool,
    /// Show prices next to item names the game draws, without a key press.
    pub hover_prices: bool,
    /// Show the exchange rates of 1 Divine Orb at the top of the game.
    pub show_rates: bool,
    /// Show the list comparing the items checked with the hotkey.
    pub show_comparison: bool,
    /// Estimate gear prices from similar listings on the trade site.
    pub gear_prices: bool,
    /// Search for gear prices while hovering, without the hotkey.
    pub gear_hover: bool,
    /// How far below the item's own values, in percent, similar listings
    /// may be.
    pub gear_tolerance: u32,
    /// Global hotkey that toggles the overlay, e.g. "Alt+Shift+H".
    pub overlay_hotkey: String,
    /// Global hotkey for a price check of the hovered item.
    pub price_hotkey: String,
    /// Like `price_hotkey`, and also logs the item as loot of the last map.
    pub loot_hotkey: String,
    /// Records the hovered item as worn, for the build guide comparison.
    pub worn_hotkey: String,
    /// Exact title of the game window the overlay attaches to.
    pub game_window_title: String,
    /// Path to the game's `Client.txt`. `None` searches the usual places.
    pub client_log_path: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "auto".into(),
            league: None,
            display_currency: "auto".into(),
            overlay_enabled: true,
            hover_prices: true,
            show_rates: false,
            show_comparison: false,
            gear_prices: true,
            gear_hover: true,
            gear_tolerance: 10,
            overlay_hotkey: "Alt+Shift+H".into(),
            price_hotkey: "Ctrl+D".into(),
            loot_hotkey: "Ctrl+G".into(),
            worn_hotkey: "Ctrl+Shift+D".into(),
            game_window_title: "Path of Exile 2".into(),
            client_log_path: None,
        }
    }
}

fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("settings.json"))
}

impl Settings {
    pub fn load(app: &AppHandle) -> Self {
        settings_path(app)
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, app: &AppHandle) -> Result<(), String> {
        let path = settings_path(app).ok_or("no config directory available")?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, text).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let parsed: Settings = serde_json::from_str(r#"{"language":"de"}"#).unwrap();
        assert_eq!(parsed.language, "de");
        assert_eq!(parsed.game_window_title, "Path of Exile 2");
        assert!(parsed.overlay_enabled);
    }
}
