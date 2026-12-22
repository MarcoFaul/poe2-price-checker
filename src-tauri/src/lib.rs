mod build;
mod gear;
mod hover;
mod ninja;
mod overlay;
mod pricecheck;
mod settings;
mod tracker;

use ninja::{League, NinjaClient, Overview};
use overlay::GameState;
use pricecheck::PriceIndex;
use settings::Settings;
use std::{
    str::FromStr,
    sync::{atomic::AtomicBool, Mutex},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tracker::{TrackerRuntime, TrackerSnapshot};

#[derive(Debug, Clone, Copy, PartialEq)]
enum HotkeyAction {
    ToggleOverlay,
    PriceCheck,
    LootCheck,
    RecordWorn,
}

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub game: Mutex<GameState>,
    pub ninja: NinjaClient,
    pub tracker: Mutex<TrackerRuntime>,
    pub prices: Mutex<Option<PriceIndex>>,
    /// Gear prices from the trade site.
    pub trade: gear::Trade,
    /// The build guide and the gear recorded as worn.
    pub build: build::Store,
    /// True while a price check is running.
    pub checking: AtomicBool,
    /// Registered hotkey ids and what they do.
    hotkeys: Mutex<Vec<(u32, HotkeyAction)>>,
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn set_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    let previous = state.settings.lock().unwrap().clone();
    let hotkeys_changed = previous.overlay_hotkey != settings.overlay_hotkey
        || previous.price_hotkey != settings.price_hotkey
        || previous.loot_hotkey != settings.loot_hotkey
        || previous.worn_hotkey != settings.worn_hotkey;
    if hotkeys_changed {
        // Reject the change if a new hotkey cannot be registered, and keep
        // the old ones working.
        if let Err(err) = register_hotkeys(&app, &settings) {
            let _ = register_hotkeys(&app, &previous);
            return Err(err);
        }
    }
    let league_changed = previous.league != settings.league;
    store_settings(&app, &state, settings.clone())?;
    if league_changed {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move { pricecheck::refresh_index(&handle).await });
    }
    Ok(settings)
}

#[tauri::command]
fn get_game_state(state: State<'_, AppState>) -> GameState {
    *state.game.lock().unwrap()
}

#[tauri::command]
async fn get_leagues(state: State<'_, AppState>) -> Result<Vec<League>, String> {
    state.ninja.leagues().await
}

#[tauri::command]
async fn get_overview(
    state: State<'_, AppState>,
    league: String,
    category: String,
    force: bool,
) -> Result<Overview, String> {
    state.ninja.overview(&league, &category, force).await
}

#[tauri::command]
fn get_tracker(state: State<'_, AppState>) -> TrackerSnapshot {
    state.tracker.lock().unwrap().snapshot()
}

#[tauri::command]
fn remove_loot(app: AppHandle, state: State<'_, AppState>, run_id: u64, name: String) {
    {
        let mut runtime = state.tracker.lock().unwrap();
        if let Some(run) = runtime.tracker.runs.iter_mut().find(|run| run.id == run_id) {
            run.loot.retain(|item| item.name != name);
        }
    }
    tracker::publish(&app);
}

#[tauri::command]
fn delete_run(app: AppHandle, state: State<'_, AppState>, run_id: u64) {
    {
        let mut runtime = state.tracker.lock().unwrap();
        // The newest run may still be in progress; removing it while the
        // player is inside would attach its time to the run before it.
        let in_progress = runtime.tracker.in_map()
            && runtime
                .tracker
                .runs
                .last()
                .is_some_and(|run| run.id == run_id);
        if !in_progress {
            runtime.tracker.runs.retain(|run| run.id != run_id);
        }
    }
    tracker::publish(&app);
}

#[tauri::command]
fn get_build(app: AppHandle) -> Option<build::BuildView> {
    build::view(&app)
}

#[tauri::command]
async fn import_build(app: AppHandle, url: String) -> Result<(), String> {
    build::import(&app, url).await
}

#[tauri::command]
fn set_build_variant(app: AppHandle, id: String) {
    build::set_variant(&app, id);
}

#[tauri::command]
fn remove_build(app: AppHandle) {
    build::remove(&app);
}

#[tauri::command]
fn forget_worn(app: AppHandle, slot: Option<String>) {
    build::forget_worn(&app, slot);
}

/// Searches the trade site for the guide's item of a slot and opens the
/// result in the system browser.
#[tauri::command]
async fn open_trade(app: AppHandle, slot: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let url = build::trade_page(&app, slot).await?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

fn store_settings(app: &AppHandle, state: &AppState, settings: Settings) -> Result<(), String> {
    settings.save(app)?;
    *state.settings.lock().unwrap() = settings.clone();
    app.emit("settings-changed", settings)
        .map_err(|e| e.to_string())
}

fn register_hotkeys(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    shortcuts.unregister_all().map_err(|e| e.to_string())?;
    let state = app.state::<AppState>();
    let mut registered = Vec::new();
    let wanted = [
        (&settings.overlay_hotkey, HotkeyAction::ToggleOverlay),
        (&settings.price_hotkey, HotkeyAction::PriceCheck),
        (&settings.loot_hotkey, HotkeyAction::LootCheck),
        (&settings.worn_hotkey, HotkeyAction::RecordWorn),
    ];
    let mut result = Ok(());
    for (hotkey, action) in wanted {
        let hotkey = hotkey.trim();
        if hotkey.is_empty() {
            continue;
        }
        let registration = Shortcut::from_str(hotkey)
            .map_err(|e| e.to_string())
            .and_then(|shortcut| {
                shortcuts.register(shortcut).map_err(|e| e.to_string())?;
                Ok(shortcut)
            });
        match registration {
            Ok(shortcut) => registered.push((shortcut.id(), action)),
            Err(err) => {
                result = Err(format!("cannot register hotkey \"{hotkey}\": {err}"));
                break;
            }
        }
    }
    *state.hotkeys.lock().unwrap() = registered;
    result
}

fn toggle_overlay(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock().unwrap().clone();
    settings.overlay_enabled = !settings.overlay_enabled;
    if let Err(err) = store_settings(app, &state, settings) {
        eprintln!("failed to toggle overlay: {err}");
    }
}

fn on_hotkey(app: &AppHandle, id: u32) {
    let state = app.state::<AppState>();
    let action = state
        .hotkeys
        .lock()
        .unwrap()
        .iter()
        .find(|(registered, _)| *registered == id)
        .map(|(_, action)| *action);
    let settings = state.settings.lock().unwrap().clone();
    match action {
        Some(HotkeyAction::ToggleOverlay) => toggle_overlay(app),
        Some(HotkeyAction::PriceCheck) => {
            pricecheck::trigger(app.clone(), settings.price_hotkey, false)
        }
        Some(HotkeyAction::LootCheck) => {
            pricecheck::trigger(app.clone(), settings.loot_hotkey, true)
        }
        Some(HotkeyAction::RecordWorn) => {
            pricecheck::trigger_worn(app.clone(), settings.worn_hotkey)
        }
        None => {}
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        on_hotkey(app, shortcut.id());
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            settings: Mutex::new(Settings::default()),
            game: Mutex::new(GameState::default()),
            ninja: NinjaClient::new(),
            tracker: Mutex::new(TrackerRuntime::default()),
            prices: Mutex::new(None),
            trade: gear::Trade::new(),
            build: build::Store::default(),
            checking: AtomicBool::new(false),
            hotkeys: Mutex::new(Vec::new()),
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let state = app.state::<AppState>();

            let settings = Settings::load(&handle);
            if let Err(err) = register_hotkeys(&handle, &settings) {
                eprintln!("{err}");
            }
            *state.settings.lock().unwrap() = settings;

            if let Ok(dir) = app.path().app_config_dir() {
                state.build.load(dir.join("build.json"));
            }
            if let Ok(dir) = app.path().app_cache_dir() {
                state.ninja.set_cache_dir(dir.join("ninja"));
                state.trade.set_cache_dir(dir.join("trade"));
            }

            overlay::start(handle.clone());
            tracker::start(handle.clone());
            hover::start(handle.clone());

            // Modifier texts and base types for gear searches: retry until
            // loaded, then refresh once a day.
            let trade_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    let loaded = trade_handle.state::<AppState>().trade.load_data().await;
                    // The build comparison needs these lists.
                    let _ = trade_handle.emit("build-changed", build::view(&trade_handle));
                    let wait = if loaded.is_ok() { 24 * 3600 } else { 60 };
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                }
            });

            // Keep the price list for price checks warm.
            tauri::async_runtime::spawn(async move {
                loop {
                    pricecheck::refresh_index(&handle).await;
                    tokio::time::sleep(Duration::from_secs(300)).await;
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            // The hidden overlay would otherwise keep the process alive.
            if matches!(event, WindowEvent::CloseRequested { .. }) && window.label() == "main" {
                window.app_handle().exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_settings,
            get_game_state,
            get_leagues,
            get_overview,
            get_tracker,
            remove_loot,
            delete_run,
            get_build,
            import_build,
            set_build_variant,
            remove_build,
            forget_worn,
            open_trade
        ])
        .run(tauri::generate_context!())
        .expect("error while running Exile Ledger");
}
