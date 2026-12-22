const en = {
  "tab.economy": "Economy",
  "tab.settings": "Settings",

  "header.league": "League",
  "header.hud": "In-game overlay",
  "header.gameRunning": "Game running",
  "header.gameNotFound": "Game not found",
  "header.noTracking": "Window tracking unavailable on this system",

  "economy.categories": "Categories",
  "economy.search": "Search…",
  "economy.item": "Item",
  "economy.value": "Value",
  "economy.volume": "Volume",
  "economy.last7days": "Last 7 days",
  "economy.updated": "Prices from {time}",
  "economy.stale": "poe.ninja unreachable – showing saved prices from {time}",
  "economy.refresh": "Refresh",
  "economy.loading": "Loading prices…",
  "economy.empty": "No items found.",
  "economy.error": "Could not load prices: {error}",
  "economy.source": "Price data: poe.ninja",

  "currency.auto": "Automatic",
  "currency.divine": "Divine Orb",
  "currency.exalted": "Exalted Orb",
  "currency.chaos": "Chaos Orb",

  "category.Currency": "Currency",
  "category.Fragments": "Fragments",
  "category.Runes": "Runes",
  "category.Essences": "Essences",
  "category.SoulCores": "Soul Cores",
  "category.Idols": "Idols",
  "category.UncutGems": "Uncut Gems",
  "category.LineageSupportGems": "Lineage Gems",
  "category.Ritual": "Omens & Ritual",
  "category.Expedition": "Expedition",
  "category.Abyss": "Abyss",
  "category.Breach": "Breach",
  "category.Delirium": "Delirium",
  "category.Verisium": "Verisium",

  "settings.language": "Language",
  "settings.language.auto": "System language",
  "settings.hoverPrices": "Hover prices",
  "settings.hoverPrices.hint":
    "Shows the price next to an item as soon as you hover it in the game, without pressing a key. The name is read from the screen; nothing is sent to the game. Windows only for now.",
  "settings.showRates": "Exchange rates in the overlay",
  "settings.showRates.hint": "Shows what 1 Divine Orb is worth at the top of the game.",
  "settings.showComparison": "Comparison list",
  "settings.showComparison.hint":
    "Lists the items you checked with the hotkey in the last minute, best first.",
  "settings.gearPrices": "Gear prices",
  "settings.gearPrices.hint":
    "Estimates rare, magic and unique gear from similar listings on the official trade site.",
  "settings.gearHover": "Gear prices while hovering",
  "settings.gearHover.hint":
    "Searches for the price as soon as the mouse rests on a piece of gear for a second. Each new item costs one search on the trade site, which allows about 30 in five minutes; found prices are kept for a day. Off: gear is only searched for with the price check hotkey.",
  "settings.gearTolerance": "Gear tolerance (%)",
  "settings.gearTolerance.hint":
    "Similar listings may have modifier values this far below your item's. 10 is a good start; higher finds more listings.",
  "settings.displayCurrency": "Display currency",
  "settings.hotkey": "Overlay hotkey",
  "settings.hotkey.hint": "Shows or hides the overlay, e.g. Alt+Shift+H. Leave empty for none.",
  "settings.windowTitle": "Game window title",
  "settings.windowTitle.hint":
    "The overlay attaches to the window with exactly this title. Run the game in windowed fullscreen.",
  "settings.save": "Save",
  "settings.saved": "Saved",
  "settings.error": "Could not save: {error}",

  "settings.priceHotkey": "Price check hotkey",
  "settings.priceHotkey.hint": "Hover an item in the game and press this to see its price.",
  "settings.lootHotkey": "Loot hotkey",
  "settings.lootHotkey.hint":
    "Like the price check, and also logs the item as loot of the last map. Pressing it again on the same item updates the amount.",
  "settings.logPath": "Path to Client.txt",
  "settings.logPath.hint":
    "Leave empty to search the usual install folders. The file is in the game folder under logs.",

  "tab.build": "Build",
  "settings.wornHotkey": "Hotkey for worn gear",
  "settings.wornHotkey.hint":
    "Records the item under the cursor as worn, for the comparison with your build guide. Press it once on every piece you have equipped.",
  "overlay.gear.worn": "recorded as worn",
  "overlay.gear.notGear": "not a piece of gear",
  "build.title":
    "Build guide",
  "build.intro":
    "Paste the link of a Mobalytics build guide for Path of Exile 2. The app reads which gear the guide asks for and shows which of your slots is furthest from it.",
  "build.load":
    "Load guide",
  "build.loading":
    "Loading…",
  "build.reload":
    "Reload",
  "build.remove":
    "Remove",
  "build.variant":
    "Stage",
  "build.howto":
    "In the game, open your inventory and hover each piece you have equipped for a moment; the app notes it. {hotkey} on an item records it exactly. Slots are listed with the one furthest from the guide first.",
  "build.caveat":
    "This compares modifiers, not damage: modifiers that raise damage count three times, but no damage is calculated.",
  "build.notReady":
    "The trade site's modifier list is still loading; the comparison appears in a moment.",
  "build.guide":
    "Guide:",
  "build.yours":
    "Yours:",
  "build.notRecorded":
    "not recorded yet",
  "build.unique":
    "Unique",
  "build.next":
    "Next upgrade",
  "build.covered":
    "covered",
  "build.covered.hint":
    "How much of the guide's item yours covers; modifiers that raise damage count three times.",
  "build.damage":
    "Damage",
  "build.have":
    "{have} of {want}",
  "build.trade":
    "Search on trade site",
  "build.forget":
    "Forget item",
  "build.state.ok":
    "You have this",
  "build.state.low":
    "Lower than the guide",
  "build.state.missing":
    "Missing",
  "build.state.unknown":
    "Not compared",
  "build.error.notGuide":
    "This is not a link to a Mobalytics build guide for Path of Exile 2.",
  "build.error.timeout":
    "The page did not answer in time. Try again.",
  "build.error.noBuild":
    "No gear was found on this page.",
  "build.slot.helmet":
    "Helmet",
  "build.slot.body":
    "Body armour",
  "build.slot.gloves":
    "Gloves",
  "build.slot.boots":
    "Boots",
  "build.slot.belt":
    "Belt",
  "build.slot.amulet":
    "Amulet",
  "build.slot.leftRing":
    "Ring 1",
  "build.slot.rightRing":
    "Ring 2",
  "build.slot.mainHand":
    "Weapon",
  "build.slot.offHand":
    "Off-hand",
  "tab.maps": "Maps",
  "tab.statistics": "Statistics",

  "maps.current": "Current map",
  "maps.lastMap": "Last map",
  "maps.inMap": "In map",
  "maps.history": "Map history",
  "maps.noRuns": "No maps recorded yet. Enter a map and it shows up here.",
  "maps.logMissing": "Client.txt not found. Set its path in the settings.",
  "maps.loot": "Loot",
  "maps.noLoot": "No loot logged. Hover an item in the game and press {hotkey}.",
  "maps.time": "Time",
  "maps.profit": "Profit",
  "maps.deaths": "Deaths",
  "maps.level": "Level {level}",
  "maps.remove": "Remove",
  "maps.deleteRun": "Delete map",
  "maps.runsOfDay": "{count} maps",

  "stats.period.today": "Today",
  "stats.period.7d": "7 days",
  "stats.period.30d": "30 days",
  "stats.period.all": "All time",
  "stats.totalProfit": "Total profit",
  "stats.maps": "Maps",
  "stats.avgTime": "Avg. time per map",
  "stats.divPerHour": "Profit per hour",
  "stats.bestMap": "Best map",
  "stats.profitByDay": "Profit by day",
  "stats.topDrops": "Top drops",
  "stats.empty": "No data for this period.",

  "overlay.noItem": "No item under the cursor",
  "overlay.noPrice": "No price for {name}",
  "overlay.noMap": "No map recorded yet",
  "overlay.each": "each",
  "overlay.addedToLoot": "Added to map loot",
  "overlay.listings": "{count} similar listings",
  "overlay.gear.loading": "searching…",
  "overlay.gear.noOffers": "no similar listings",
  "overlay.gear.limited": "trade limit reached – one moment",
  "overlay.gear.failed": "trade site not reachable",
  "overlay.compare": "Comparison",
  "overlay.loot": "Loot",

  "update.available": "Version {version} is available.",
  "update.install": "Install and restart",
  "update.installing": "Installing…",
  "update.failed": "Update failed: {error}",

  "overlay.rates": "1 Div",
} as const;

export type MessageKey = keyof typeof en;
export type Messages = Record<MessageKey, string>;
export default en as Messages;
