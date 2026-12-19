# Contributing to Exile Ledger

Thanks for helping out. This page covers what you need to get a change merged.

## Ground rules

These keep the tool safe to use and are not negotiable:

- **No memory reading, no injection, no packet inspection.** Data comes from
  the clipboard (when the player presses a key), the game's `Client.txt` log,
  the screen, and public APIs.
- **No automation.** The app never sends clicks or key presses to the game
  except as the direct result of one player key press.
- **No copied assets.** Do not add art, icons, text or code from the game or
  from other tools unless their license allows it.

## Setup

1. Install [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) and
   the [Tauri prerequisites](https://tauri.app/start/prerequisites/).
2. `npm install`
3. `npm run tauri dev`

## Project layout

| Path                   | What lives there                                   |
| ---------------------- | -------------------------------------------------- |
| `src/dashboard/`       | The main window (Maps, Statistics, Economy, Settings) |
| `src/overlay/`         | The in-game overlay: HUD, price card, comparison list |
| `src/lib/`             | Backend bindings, hooks, price formatting, statistics |
| `src/i18n/`            | Translations                                       |
| `src-tauri/src/ninja.rs`      | poe.ninja client and cache                  |
| `src-tauri/src/pricecheck.rs` | Hotkey → Ctrl+C → item parser → price       |
| `src-tauri/src/tracker.rs`    | `Client.txt` parser, map runs, loot         |
| `src-tauri/src/overlay.rs`    | Game-window tracking per platform           |
| `src-tauri/src/settings.rs`   | Settings file                               |

To test the item parser against a real item, hover it in the game, press
`Ctrl+C` and paste the text into a test in `pricecheck.rs`.

## Before you open a pull request

```sh
npm run typecheck
npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
```

CI runs the same checks on Windows, Linux and macOS.

- Keep pull requests focused on one change.
- Add or update tests for logic you touch (price conversion, parsers).
- Say in the description how you tested it, and on which system.

## Adding a translation

1. Copy `src/i18n/en.ts` to `src/i18n/<code>.ts` and translate the values.
   Keep the keys and the `{placeholders}` unchanged.
2. Register it in `src/i18n/index.tsx` (`MESSAGES`, `LOCALES`,
   `resolveLocale`) and add the code to `Language` in `src/lib/api.ts`.
3. Add it to the test in `src/i18n/i18n.test.ts` – it checks that no key or
   placeholder is missing.

Item names come from poe.ninja and stay in English.

## Reporting bugs

Please include your operating system, the app version, the game's display
mode, and the steps to reproduce.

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
