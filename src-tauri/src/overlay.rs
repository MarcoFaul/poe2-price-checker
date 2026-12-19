//! Keeps the transparent overlay window glued to the game window.
//!
//! The overlay never reads or writes game memory and never injects into the
//! game process. It only asks the operating system where the game window is
//! and whether it is in the foreground.

use crate::AppState;
use serde::Serialize;
use std::{thread, time::Duration};
use tauri::{AppHandle, Emitter, Manager};

pub const OVERLAY_LABEL: &str = "overlay";
/// Must match the overlay window title in `tauri.conf.json`.
#[cfg_attr(not(windows), allow(dead_code))]
pub const OVERLAY_TITLE: &str = "Exile Ledger Overlay";
const POLL: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    /// The game window exists.
    pub running: bool,
    /// The game (or the overlay itself) is the foreground window.
    pub focused: bool,
    /// False on platforms where the game window cannot be tracked yet and
    /// the overlay simply covers the primary monitor.
    pub tracking: bool,
}

pub fn start(app: AppHandle) {
    if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
        // The overlay is display-only: every click goes through to the game.
        let _ = window.set_ignore_cursor_events(true);
    }
    thread::spawn(move || platform::run(app));
}

fn overlay_settings(app: &AppHandle) -> (bool, String) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap();
    (settings.overlay_enabled, settings.game_window_title.clone())
}

fn publish(app: &AppHandle, next: GameState) {
    let state = app.state::<AppState>();
    let mut current = state.game.lock().unwrap();
    if *current != next {
        *current = next;
        let _ = app.emit("game-state", next);
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::Gdi::ClientToScreen,
        UI::WindowsAndMessaging::{
            FindWindowW, GetClientRect, GetForegroundWindow, IsIconic, SetWindowPos, ShowWindow,
            HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE,
        },
    };

    fn find_window(title: &str) -> HWND {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { FindWindowW(std::ptr::null(), wide.as_ptr()) }
    }

    /// Client area of `hwnd` in screen pixels: (x, y, width, height).
    fn client_rect(hwnd: HWND) -> Option<(i32, i32, i32, i32)> {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut origin = POINT { x: 0, y: 0 };
        unsafe {
            if IsIconic(hwnd) != 0
                || GetClientRect(hwnd, &mut rect) == 0
                || ClientToScreen(hwnd, &mut origin) == 0
            {
                return None;
            }
        }
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        (width > 0 && height > 0).then_some((origin.x, origin.y, width, height))
    }

    pub fn run(app: AppHandle) {
        let mut shown = false;
        let mut last_rect = None;
        loop {
            let (enabled, title) = overlay_settings(&app);
            let game = find_window(&title);
            let overlay = find_window(OVERLAY_TITLE);

            let mut state = GameState {
                tracking: true,
                ..Default::default()
            };
            let mut rect = None;
            if !game.is_null() {
                state.running = true;
                let foreground = unsafe { GetForegroundWindow() };
                state.focused = foreground == game || (!overlay.is_null() && foreground == overlay);
                rect = client_rect(game);
            }

            if !overlay.is_null() {
                match rect {
                    Some((x, y, width, height)) if enabled && state.focused => {
                        if !shown || last_rect != rect {
                            // SWP_NOACTIVATE: showing the overlay must never
                            // take keyboard focus away from the game.
                            unsafe {
                                SetWindowPos(
                                    overlay,
                                    HWND_TOPMOST,
                                    x,
                                    y,
                                    width,
                                    height,
                                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                                );
                            }
                            shown = true;
                            last_rect = rect;
                        }
                    }
                    _ => {
                        if shown {
                            unsafe { ShowWindow(overlay, SW_HIDE) };
                            shown = false;
                        }
                    }
                }
            }

            publish(&app, state);
            thread::sleep(POLL);
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    /// Experimental fallback: no game-window tracking yet. While enabled,
    /// the overlay covers the primary monitor.
    pub fn run(app: AppHandle) {
        let mut shown = false;
        loop {
            let (enabled, _) = overlay_settings(&app);
            if enabled != shown {
                if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
                    if enabled {
                        if let Ok(Some(monitor)) = window.primary_monitor() {
                            let _ = window.set_position(*monitor.position());
                            let _ = window.set_size(*monitor.size());
                        }
                        let _ = window.show();
                    } else {
                        let _ = window.hide();
                    }
                }
                shown = enabled;
            }
            publish(
                &app,
                GameState {
                    running: false,
                    focused: false,
                    tracking: false,
                },
            );
            thread::sleep(POLL);
        }
    }
}
