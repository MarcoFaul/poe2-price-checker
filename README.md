# Exile Ledger

A free, open-source price overlay and loot tracker for **Path of Exile 2**.
Runs on Windows, Linux and macOS.

> Exile Ledger is a fan project. It is not affiliated with or endorsed by
> Grinding Gear Games.

## Features

- **Hover prices** – hover an item in the game and its price appears next to
  the item's name, with the value of the whole stack. No key press needed.
  Works wherever the game shows an item name: inventory, stash, vendors,
  Ritual, Expedition. (Windows only for now.)
- **Price check hotkey** – press `Ctrl+D` on an item for a larger card next
  to the cursor. Works on every system.
- **Comparison list** – check several items within a minute (Ritual favours,
  Expedition rewards, vendor offers) and the overlay ranks them by value and
  highlights the best one.
- **Map HUD** – a timer and the name of the current map, plus the value of
  the loot you logged for it.
- **Loot per map** – press `Ctrl+G` on an item to log it as loot of the last
  map. Pressing it again on the same item updates the amount.
- **Map history and statistics** – every map with time, deaths and profit;
  profit per day, average map time, profit per hour, top drops.
- **Economy** – league prices for 14 categories (currency, runes, essences,
  omens, …) with seven-day trends, search and sorting.
- **Languages** – English, German, French.
- **Automatic updates** from GitHub releases.

Price data comes from [poe.ninja](https://poe.ninja).

### What it cannot do

- **Gear, uniques and gems with quality** have no price: only items listed in
  poe.ninja's exchange overview are priced.
- **Loot is not detected automatically.** Nothing a tool is allowed to read
  says what you picked up, so you log items with the loot hotkey.
- **Experience and gold** are not tracked; the game's log does not contain them.
- **Item names must be English.** With another game language the price check
  finds no match.
- **Stash valuation** is not implemented.

## How it stays within the rules

Exile Ledger only uses information the game gives to any player:

- it reads **no game memory** and injects nothing into the game,
- hover prices read item names **from the screen**: while the game has focus
  the app takes a picture of the game window and runs the operating system's
  text recognition on it. The picture stays in memory and is never stored or
  sent anywhere, and nothing is sent to the game,
- for the hotkeys, one key press by you triggers exactly one `Ctrl+C` (the game's own
  "copy item" function) – nothing is sent on a timer or on its own,
- map tracking reads the game's `Client.txt` log file,
- it asks the operating system where the game window is.

Grinding Gear Games does not approve third-party tools individually. Use any
tool at your own judgement.

## Install

Download the installer for your system from the
[latest release](../../releases/latest):

| System  | File                                                       |
| ------- | ---------------------------------------------------------- |
| Windows | `Exile.Ledger_x.y.z_x64-setup.exe`                         |
| macOS   | `…_aarch64.dmg` (Apple Silicon) or `…_x64.dmg` (Intel)     |
| Linux   | `.AppImage` or `.deb`                                      |

The builds are not code-signed with a paid certificate:

- **Windows** shows a SmartScreen warning – choose *More info → Run anyway*.
- **macOS** blocks the first start – right-click the app and choose *Open*.

After that the app updates itself: when a new release exists it shows a bar
with an *Install and restart* button. Updates are verified against the
project's signing key before they are installed.

### Game setup

Run Path of Exile 2 in **Windowed Fullscreen** (or Windowed). An overlay
cannot draw over exclusive fullscreen.

### Hotkeys

| Default       | Action                                             |
| ------------- | -------------------------------------------------- |
| `Ctrl+D`      | Price check of the hovered item                    |
| `Ctrl+G`      | Price check and log the item as loot of the last map |
| `Alt+Shift+H` | Show or hide the overlay                           |

All three can be changed in the settings.

### Platform notes

| System        | State |
| ------------- | ----- |
| Windows       | Tested. The overlay follows the game window and hides when the game loses focus. Hover prices use the text recognition built into Windows 10/11; it needs at least one language with text recognition installed (the Windows display language normally has it). |
| Linux / macOS | Experimental and untested by the maintainers. No hover prices yet – use the price check hotkey. The overlay covers the primary monitor while enabled, and hotkeys are not limited to the game window. On Linux the price check needs X11 (XWayland works). If `Client.txt` is not found, set its path in the settings. |

## Build from source

Requirements: [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs)
(stable) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/)
for your system. On Linux also `libxdo-dev`.

```sh
npm install
npm run tauri dev                    # run with hot reload
npm run tauri build -- --no-bundle   # release binary without installers
```

Building installers (`npm run tauri build`) also creates signed update
packages and therefore needs the signing key, see below.

Tests:

```sh
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

## Releasing (maintainers)

One-time setup:

1. The updater endpoint in `src-tauri/tauri.conf.json` points at
   `github.com/MarcoFaul/poe2-price-checker`. Change it if the repository lives
   somewhere else.
2. Add the updater signing key as repository secrets
   `TAURI_SIGNING_PRIVATE_KEY` (content of the private key file) and
   `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (empty if the key has none).
   The matching public key is the `pubkey` in `tauri.conf.json`. To use a
   new key pair, run `npm run tauri signer generate` and replace both.
   Whoever has the private key can ship updates to every user – keep it
   out of the repository.

For each release:

1. Set the same version in `package.json`, `src-tauri/Cargo.toml` and
   `src-tauri/tauri.conf.json`.
2. Tag and push: `git tag v0.2.0 && git push --tags`.
3. The *Release* workflow builds all platforms and creates a draft release
   with the installers and `latest.json`. Publish the draft; installed apps
   pick it up on their next start.

## Contributing

Bug reports, translations and code are welcome – see
[CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
