# Exile Ledger

A free, open-source price overlay for **Path of Exile 2**. Hover an item in
the game and see what it is worth.

> Fan project, not affiliated with or endorsed by Grinding Gear Games.

## What it does

### Prices while you hover

Hover any item and its price appears next to the tooltip – no key press.
Currency, runes, essences, omens and the like use [poe.ninja](https://poe.ninja)
prices. Gear is priced from similar listings on the official trade site (same
base, modifiers within 10 % of yours; the tolerance is adjustable) once the
mouse rests on it for a second, and the price is remembered for a day.

![Price next to a rare item's tooltip](docs/gear-price.jpg)

### Price check hotkey

`Ctrl+D` on an item shows a larger card with the value of the whole stack.
`Ctrl+G` also logs the item as loot of your last map.

![Price card for a stack of currency](docs/price-check.jpg)

### Map tracker

Every map with its time, deaths and logged loot, plus statistics: profit per
day, profit per hour, average map time, top drops.

![Map history](docs/maps.png)

### Build guide

Paste the link of a [Mobalytics](https://mobalytics.gg/poe-2) build guide and
hover your equipped items in the inventory (or press `Ctrl+Shift+D` on them
for an exact reading). The app lists your gear slots
with the one furthest from the guide first, shows which modifiers are missing
or too low, and opens a matching trade search. It compares modifiers and
weighs damage modifiers higher; it does not calculate damage.

### Economy

League prices for 14 categories with seven-day trends, search and sorting.

![Economy overview](docs/economy.png)

Also: English, German and French, and automatic updates.

## Install

Download the installer from the [latest release](../../releases/latest):
`…-setup.exe` for Windows, `.dmg` for macOS, `.AppImage` or `.deb` for Linux.

The builds are not code-signed. Windows shows a SmartScreen warning (*More
info → Run anyway*); on macOS right-click the app and choose *Open*.

Run the game in **Windowed Fullscreen** – an overlay cannot draw over
exclusive fullscreen. `Alt+Shift+H` shows or hides the overlay; all hotkeys
can be changed in the settings.

## Good to know

- **Windows is the tested platform.** Linux and macOS builds are
  experimental: no hover prices there yet, only the hotkeys.
- **Item names must be English.**
- **Gear prices are estimates** – the median of the cheapest similar
  listings. The trade site allows about 30 searches in five minutes, so the
  overlay sometimes asks you to wait; hover searching can be turned off.
- **Loot is not detected automatically**; you log it with `Ctrl+G`.

## How it stays within the rules

- It reads **no game memory** and injects nothing into the game.
- Hover prices read item names **from the screen**: the app takes a picture
  of the game window and runs the operating system's text recognition on it.
  The picture stays in memory and is never stored or sent anywhere.
- Gear searches send the item's base type and modifiers to the game's own
  trade site – the same search you could do in the browser.
- A build guide is read by opening its page in a hidden browser window of
  the app, once per import.
- The hotkeys use the game's own "copy item" (`Ctrl+C`): one key press, one
  copy. Map tracking reads the game's `Client.txt` log.

Grinding Gear Games does not approve third-party tools individually. Use any
tool at your own judgement.

## Contributing

Bug reports, translations and code are welcome. Building, testing and
releasing are described in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
