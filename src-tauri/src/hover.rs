//! Hover prices: shows the price next to an item as soon as the game draws
//! its name, without any key press.
//!
//! This works by reading the screen. While the game has focus and the mouse
//! rests, a picture of the game window is taken and the operating system's
//! text recognition looks for item names in it (the tooltip header, or loot
//! labels on the ground). Nothing is sent to the game and nothing is read
//! from its memory.
//!
//! Text recognition is only wired up on Windows so far. Elsewhere the price
//! check hotkey remains the way to get a price.

use crate::pricecheck::PriceIndex;
use serde::Serialize;
use std::collections::HashMap;
use tauri::AppHandle;

/// At most this many price tags are shown at once.
const MAX_TAGS: usize = 8;

/// One recognised line of text, in pixels of the game's client area.
#[derive(Debug, Clone, PartialEq)]
pub struct TextLine {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A price to draw next to a recognised item name.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HoverTag {
    pub name: String,
    pub quantity: u32,
    pub unit_divine: f64,
    pub total_divine: f64,
    /// The recognised name's box in the game window, physical pixels.
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct HoverPrices {
    pub tags: Vec<HoverTag>,
    pub exalted_per_divine: f64,
    pub chaos_per_divine: f64,
}

/// Reduces a name to what text recognition can tell apart reliably: lower
/// case letters and digits, with the look-alikes 0/o and 1/i/l merged.
pub fn normalize(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            '0' => 'o',
            '1' | 'i' => 'l',
            other => other,
        })
        .collect()
}

fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let current = row[j + 1];
            row[j + 1] = (previous + usize::from(ca != cb)).min(current + 1).min(row[j] + 1);
            previous = current;
        }
    }
    row[b.len()]
}

/// Splits a leading stack count off a loot label: "3x Exalted Orb".
fn split_count(text: &str) -> (u32, &str) {
    let trimmed = text.trim();
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && digits < 6 {
        let rest = &trimmed[digits..];
        if let Some(name) = rest.strip_prefix("x ").or_else(|| rest.strip_prefix("X ")) {
            if let Ok(count) = trimmed[..digits].parse() {
                return (count, name);
            }
        }
    }
    (1, trimmed)
}

/// "Stack Size: 1.234/5.000" → 1234
fn stack_size(text: &str) -> Option<u32> {
    if !normalize(text).starts_with("stackslze") {
        return None;
    }
    let (_, value) = text.split_once(':')?;
    let (have, _) = value.split_once('/')?;
    let digits: String = have.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok().filter(|n| *n > 0)
}

/// "Level: 16" → 16
fn level(text: &str) -> Option<u32> {
    let (label, value) = text.split_once(':')?;
    if normalize(label) != "level" {
        return None;
    }
    let digits: String = value.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// Finds priced item names among recognised lines.
pub fn match_lines(lines: &[TextLine], index: &PriceIndex) -> Vec<HoverTag> {
    let names: HashMap<String, &str> = index
        .entries
        .keys()
        .map(|key| (normalize(key), key.as_str()))
        .collect();

    let mut tags = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let (count, name) = split_count(&line.text);
        let wanted = normalize(name);
        if wanted.len() < 4 {
            continue;
        }
        let following = || lines.iter().skip(i + 1).take(3);

        let mut key = names.get(&wanted).copied();
        if key.is_none() {
            // "Uncut Skill Gem" + "Level: 16" is listed as
            // "Uncut Skill Gem (Level 16)".
            key = following()
                .find_map(|next| level(&next.text))
                .and_then(|level| names.get(&normalize(&format!("{name} level {level}"))).copied());
        }
        if key.is_none() && wanted.len() >= 8 {
            // Allow for a misread letter or two, if that is unambiguous.
            let allowed = if wanted.len() >= 14 { 2 } else { 1 };
            let mut close = names
                .iter()
                .filter(|(candidate, _)| candidate.len().abs_diff(wanted.len()) <= allowed)
                .filter(|(candidate, _)| edit_distance(candidate, &wanted) <= allowed);
            if let (Some((_, only)), None) = (close.next(), close.next()) {
                key = Some(only);
            }
        }
        let Some(entry) = key.and_then(|key| index.entries.get(key)) else { continue };

        let quantity = if count > 1 {
            count
        } else {
            following().find_map(|next| stack_size(&next.text)).unwrap_or(1)
        };
        tags.push(HoverTag {
            name: entry.name.clone(),
            quantity,
            unit_divine: entry.divine,
            total_divine: entry.divine * quantity as f64,
            x: line.x,
            y: line.y,
            width: line.width,
            height: line.height,
        });
        if tags.len() == MAX_TAGS {
            break;
        }
    }
    tags
}

pub fn start(app: AppHandle) {
    #[cfg(windows)]
    std::thread::spawn(move || platform::run(app));
    #[cfg(not(windows))]
    let _ = app;
}

#[cfg(windows)]
mod platform {
    use super::*;
    use crate::AppState;
    use std::{
        thread,
        time::{Duration, Instant},
    };
    use tauri::{Emitter, Manager};
    use windows::{
        core::{HSTRING, PCWSTR},
        Globalization::Language,
        Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
        Media::Ocr::OcrEngine,
        Storage::Streams::DataWriter,
        Win32::{
            Foundation::{HWND, POINT, RECT},
            Graphics::Gdi::{
                CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
                GetDIBits, ReleaseDC, ScreenToClient, SelectObject, BITMAPINFO, BITMAPINFOHEADER,
                BI_RGB, DIB_RGB_COLORS,
            },
            Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS},
            UI::WindowsAndMessaging::{FindWindowW, GetClientRect, GetCursorPos},
        },
    };

    /// `PW_CLIENTONLY | PW_RENDERFULLCONTENT`: the client area, including
    /// content drawn by the GPU.
    const CLIENT_FULL_CONTENT: u32 = 1 | 2;
    const TICK: Duration = Duration::from_millis(60);
    /// Pixels the mouse may drift and still count as resting.
    const JITTER: i32 = 3;

    struct Frame {
        /// BGRA, top row first.
        pixels: Vec<u8>,
        width: i32,
        height: i32,
    }

    fn find_game(title: &str) -> Option<HWND> {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) }
            .ok()
            .filter(|hwnd| !hwnd.is_invalid())
    }

    fn cursor_in(hwnd: HWND) -> Option<(i32, i32)> {
        let mut point = POINT::default();
        unsafe {
            GetCursorPos(&mut point).ok()?;
            ScreenToClient(hwnd, &mut point).ok().ok()?;
        }
        Some((point.x, point.y))
    }

    /// Takes a picture of the game window's own content. The overlay is a
    /// separate window, so its price tags are not part of the picture.
    fn capture(hwnd: HWND) -> Option<Frame> {
        let mut rect = RECT::default();
        unsafe { GetClientRect(hwnd, &mut rect).ok()? };
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        if width <= 0 || height <= 0 {
            return None;
        }
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        let copied = unsafe {
            let window_dc = GetDC(Some(hwnd));
            let memory_dc = CreateCompatibleDC(Some(window_dc));
            let bitmap = CreateCompatibleBitmap(window_dc, width, height);
            let previous = SelectObject(memory_dc, bitmap.into());
            let printed =
                PrintWindow(hwnd, memory_dc, PRINT_WINDOW_FLAGS(CLIENT_FULL_CONTENT)).as_bool();
            SelectObject(memory_dc, previous);
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    // Negative height: rows from top to bottom.
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let rows = GetDIBits(
                memory_dc,
                bitmap,
                0,
                height as u32,
                Some(pixels.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            );
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(memory_dc);
            ReleaseDC(Some(hwnd), window_dc);
            printed && rows == height
        };
        copied.then_some(Frame { pixels, width, height })
    }

    /// Copies a column of the frame around the cursor: tooltips open next to
    /// the mouse, and a smaller picture is recognised faster.
    fn crop(frame: &Frame, cursor_x: i32) -> (Vec<u8>, i32, i32) {
        let width = (frame.width * 6 / 10).max(frame.width.min(900)).min(frame.width);
        let left = (cursor_x - width / 2).clamp(0, frame.width - width);
        let mut out = Vec::with_capacity(width as usize * frame.height as usize * 4);
        for row in 0..frame.height as usize {
            let start = (row * frame.width as usize + left as usize) * 4;
            out.extend_from_slice(&frame.pixels[start..start + width as usize * 4]);
        }
        // The window picture carries no usable transparency.
        for alpha in out.iter_mut().skip(3).step_by(4) {
            *alpha = 255;
        }
        (out, left, width)
    }

    fn engine() -> Option<OcrEngine> {
        // Item names are matched in English, so prefer the English reader.
        let english = Language::CreateLanguage(&HSTRING::from("en-US"))
            .ok()
            .filter(|language| OcrEngine::IsLanguageSupported(language).unwrap_or(false))
            .and_then(|language| OcrEngine::TryCreateFromLanguage(&language).ok());
        english.or_else(|| OcrEngine::TryCreateFromUserProfileLanguages().ok())
    }

    fn recognise(
        engine: &OcrEngine,
        pixels: &[u8],
        width: i32,
        height: i32,
        offset_x: i32,
    ) -> windows::core::Result<Vec<TextLine>> {
        let writer = DataWriter::new()?;
        writer.WriteBytes(pixels)?;
        let buffer = writer.DetachBuffer()?;
        let bitmap =
            SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Bgra8, width, height)?;
        let result = engine.RecognizeAsync(&bitmap)?.get()?;

        let mut lines = Vec::new();
        for line in result.Lines()? {
            let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, 0.0f64, 0.0f64);
            for word in line.Words()? {
                let rect = word.BoundingRect()?;
                left = left.min(rect.X as f64);
                top = top.min(rect.Y as f64);
                right = right.max((rect.X + rect.Width) as f64);
                bottom = bottom.max((rect.Y + rect.Height) as f64);
            }
            if right > left {
                lines.push(TextLine {
                    text: line.Text()?.to_string(),
                    x: left + offset_x as f64,
                    y: top,
                    width: right - left,
                    height: bottom - top,
                });
            }
        }
        Ok(lines)
    }

    fn scan(app: &AppHandle, engine: &OcrEngine, hwnd: HWND, cursor_x: i32) -> Option<HoverPrices> {
        let frame = capture(hwnd)?;
        let (pixels, left, width) = crop(&frame, cursor_x);
        let lines = recognise(engine, &pixels, width, frame.height, left).ok()?;
        let state = app.state::<AppState>();
        let prices = state.prices.lock().unwrap();
        let index = prices.as_ref()?;
        Some(HoverPrices {
            tags: match_lines(&lines, index),
            exalted_per_divine: index.exalted_per_divine,
            chaos_per_divine: index.chaos_per_divine,
        })
    }

    pub fn run(app: AppHandle) {
        let Some(engine) = engine() else {
            eprintln!("hover prices: no text recognition language is installed");
            return;
        };
        let empty = HoverPrices { tags: Vec::new(), exalted_per_divine: 0.0, chaos_per_divine: 0.0 };
        let mut shown = empty.clone();
        let mut publish = |app: &AppHandle, next: HoverPrices| {
            if next.tags != shown.tags {
                shown = next;
                let _ = app.emit("hover-prices", shown.clone());
            }
            !shown.tags.is_empty()
        };

        // Far outside any screen, so the first reading counts as a move.
        let mut last_cursor = (-100_000, -100_000);
        let mut scanned_at = last_cursor;
        let mut rest_since = Instant::now();
        let mut last_scan = Instant::now();
        let mut scans = 0u32;
        let mut showing = false;

        loop {
            thread::sleep(TICK);
            let state = app.state::<AppState>();
            let (enabled, title) = {
                let settings = state.settings.lock().unwrap();
                (
                    settings.overlay_enabled && settings.hover_prices,
                    settings.game_window_title.clone(),
                )
            };
            let game = *state.game.lock().unwrap();
            let window = (enabled && game.focused).then(|| find_game(&title)).flatten();
            let Some((hwnd, cursor)) = window.and_then(|hwnd| Some((hwnd, cursor_in(hwnd)?))) else {
                showing = publish(&app, empty.clone());
                scans = 0;
                thread::sleep(Duration::from_millis(250));
                continue;
            };

            let moved = (cursor.0 - last_cursor.0).abs() > JITTER
                || (cursor.1 - last_cursor.1).abs() > JITTER;
            if moved {
                last_cursor = cursor;
                rest_since = Instant::now();
                scans = 0;
                // The mouse left the item: drop its price right away.
                let far = (cursor.0 - scanned_at.0).abs() > 40 || (cursor.1 - scanned_at.1).abs() > 40;
                if showing && far {
                    showing = publish(&app, empty.clone());
                }
                continue;
            }

            // Look shortly after the mouse stops and twice more while the
            // tooltip fades in. After that keep a slow watch: windows also
            // open and close from the keyboard, without the mouse moving.
            let rested = rest_since.elapsed();
            let watch = Duration::from_millis(if showing { 1000 } else { 1500 });
            let due = match scans {
                0 => rested >= Duration::from_millis(120),
                1 => rested >= Duration::from_millis(450),
                2 => rested >= Duration::from_millis(1000),
                _ => last_scan.elapsed() >= watch,
            };
            if due {
                scans += 1;
                scanned_at = cursor;
                if let Some(found) = scan(&app, &engine, hwnd, cursor.0) {
                    showing = publish(&app, found);
                }
                last_scan = Instant::now();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pricecheck::IndexEntry;

    fn index(names: &[(&str, f64)]) -> PriceIndex {
        PriceIndex {
            league: "L".into(),
            entries: names
                .iter()
                .map(|(name, divine)| {
                    (
                        name.to_lowercase(),
                        IndexEntry { name: name.to_string(), image: None, divine: *divine },
                    )
                })
                .collect(),
            exalted_per_divine: 250.0,
            chaos_per_divine: 20.0,
        }
    }

    fn lines(texts: &[&str]) -> Vec<TextLine> {
        texts
            .iter()
            .enumerate()
            .map(|(i, text)| TextLine {
                text: text.to_string(),
                x: 100.0,
                y: 40.0 * i as f64,
                width: 200.0,
                height: 30.0,
            })
            .collect()
    }

    #[test]
    fn finds_a_tooltip_header_with_its_stack_size() {
        // As recognised from the real game, mistakes included.
        let found = match_lines(
            &lines(&[
                "SCROLL OF WISDOM",
                "STACK SIZE: 16/40",
                "IDENTIFIES AN ITEM",
                "RIGHT CLICK TAIS ITEM THEN LEFT CLICKAN",
            ]),
            &index(&[("Scroll of Wisdom", 0.00005), ("Exalted Orb", 0.004)]),
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Scroll of Wisdom");
        assert_eq!(found[0].quantity, 16);
        assert!((found[0].total_divine - 0.0008).abs() < 1e-9);
        assert_eq!((found[0].x, found[0].y), (100.0, 0.0));
    }

    #[test]
    fn large_stacks_use_thousands_separators() {
        let found = match_lines(
            &lines(&["EXALTED ORB", "STACK SIZE: 1.028/20"]),
            &index(&[("Exalted Orb", 0.004)]),
        );
        assert_eq!(found[0].quantity, 1028);
    }

    #[test]
    fn tolerates_misread_letters() {
        let prices = index(&[("Orb of Annulment", 0.5), ("Orb of Alchemy", 0.01)]);
        let found = match_lines(&lines(&["0RB OF ANNULMFNT"]), &prices);
        assert_eq!(found[0].name, "Orb of Annulment");
    }

    #[test]
    fn ignores_text_that_only_mentions_an_item() {
        let prices = index(&[("Exalted Orb", 0.004), ("Chaos Orb", 0.05)]);
        let found = match_lines(
            &lines(&["TRADE AN EXALTED ORB FOR A CHAOS ORB", "INVENTORY", "163.011", "Life"]),
            &prices,
        );
        assert!(found.is_empty());
    }

    #[test]
    fn ambiguous_near_matches_are_dropped() {
        let prices = index(&[("Greater Rune A", 1.0), ("Greater Rune B", 2.0)]);
        assert!(match_lines(&lines(&["GREATER RUNE X"]), &prices).is_empty());
    }

    #[test]
    fn uncut_gems_match_by_level() {
        let prices = index(&[("Uncut Skill Gem (Level 16)", 0.01), ("Uncut Skill Gem (Level 12)", 0.001)]);
        let found = match_lines(&lines(&["UNCUT SKILL GEM", "LEVEL: 16", "CREATES A SKILL GEM"]), &prices);
        assert_eq!(found[0].name, "Uncut Skill Gem (Level 16)");
    }

    #[test]
    fn loot_labels_carry_their_own_count() {
        let found = match_lines(
            &lines(&["3x Exalted Orb", "Chaos Orb"]),
            &index(&[("Exalted Orb", 0.004), ("Chaos Orb", 0.05)]),
        );
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].quantity, 3);
        assert_eq!(found[1].quantity, 1);
    }
}
