import type { Messages } from "./en";

const de: Messages = {
  "tab.economy": "Wirtschaft",
  "tab.settings": "Einstellungen",

  "header.league": "Liga",
  "header.hud": "Ingame-Overlay",
  "header.gameRunning": "Spiel läuft",
  "header.gameNotFound": "Spiel nicht gefunden",
  "header.noTracking": "Fenster-Erkennung auf diesem System nicht verfügbar",

  "economy.categories": "Kategorien",
  "economy.search": "Suchen…",
  "economy.item": "Gegenstand",
  "economy.value": "Wert",
  "economy.volume": "Volumen",
  "economy.last7days": "Letzte 7 Tage",
  "economy.updated": "Preise von {time}",
  "economy.stale": "poe.ninja nicht erreichbar – gespeicherte Preise von {time}",
  "economy.refresh": "Aktualisieren",
  "economy.loading": "Preise werden geladen…",
  "economy.empty": "Keine Gegenstände gefunden.",
  "economy.error": "Preise konnten nicht geladen werden: {error}",
  "economy.source": "Preisdaten: poe.ninja",

  "currency.auto": "Automatisch",
  "currency.divine": "Divine Orb",
  "currency.exalted": "Exalted Orb",
  "currency.chaos": "Chaos Orb",

  "category.Currency": "Währung",
  "category.Fragments": "Fragmente",
  "category.Runes": "Runen",
  "category.Essences": "Essenzen",
  "category.SoulCores": "Seelenkerne",
  "category.Idols": "Idole",
  "category.UncutGems": "Ungeschliffene Gemmen",
  "category.LineageSupportGems": "Abstammungs-Gemmen",
  "category.Ritual": "Omen & Ritual",
  "category.Expedition": "Expedition",
  "category.Abyss": "Abyss",
  "category.Breach": "Riss",
  "category.Delirium": "Delirium",
  "category.Verisium": "Verisium",

  "settings.language": "Sprache",
  "settings.language.auto": "Systemsprache",
  "settings.hoverPrices": "Preise beim Hovern",
  "settings.hoverPrices.hint":
    "Zeigt den Preis direkt neben dem Gegenstand, sobald du im Spiel mit der Maus darüber fährst – ohne Tastendruck. Der Name wird vom Bildschirm gelesen; es wird nichts an das Spiel gesendet. Bisher nur unter Windows.",
  "settings.showRates": "Wechselkurse im Overlay",
  "settings.showRates.hint": "Zeigt oben im Spiel, was 1 Divine Orb wert ist.",
  "settings.showComparison": "Vergleichsliste",
  "settings.showComparison.hint":
    "Listet die per Hotkey geprüften Gegenstände der letzten Minute, den besten zuerst.",
  "settings.gearPrices": "Gear-Preise",
  "settings.gearPrices.hint":
    "Schätzt seltene, magische und einzigartige Ausrüstung anhand ähnlicher Angebote auf der offiziellen Handelsseite.",
  "settings.gearHover": "Gear-Preise beim Hovern",
  "settings.gearHover.hint":
    "Sucht den Preis, sobald die Maus eine Sekunde auf einem Ausrüstungsteil ruht. Jedes neue Teil kostet eine Suche auf der Handelsseite, die etwa 30 in fünf Minuten erlaubt; gefundene Preise bleiben einen Tag gemerkt. Aus: Gear wird nur per Preis-Hotkey gesucht.",
  "settings.gearTolerance": "Gear-Toleranz (%)",
  "settings.gearTolerance.hint":
    "So weit dürfen die Werte ähnlicher Angebote unter denen deines Gegenstands liegen. 10 ist ein guter Start; mehr findet mehr Angebote.",
  "settings.displayCurrency": "Anzeigewährung",
  "settings.hotkey": "Overlay-Hotkey",
  "settings.hotkey.hint":
    "Blendet das Overlay ein oder aus, z. B. Alt+Shift+H. Leer lassen für keinen Hotkey.",
  "settings.windowTitle": "Titel des Spielfensters",
  "settings.windowTitle.hint":
    "Das Overlay hängt sich an das Fenster mit genau diesem Titel. Das Spiel muss im Modus „Fenster-Vollbild“ laufen.",
  "settings.save": "Speichern",
  "settings.saved": "Gespeichert",
  "settings.error": "Speichern fehlgeschlagen: {error}",

  "settings.priceHotkey": "Hotkey für Preis-Check",
  "settings.priceHotkey.hint":
    "Im Spiel über einen Gegenstand fahren und diese Taste drücken, um den Preis zu sehen.",
  "settings.lootHotkey": "Loot-Hotkey",
  "settings.lootHotkey.hint":
    "Wie der Preis-Check, trägt den Gegenstand aber zusätzlich als Loot der letzten Map ein. Erneutes Drücken auf demselben Gegenstand aktualisiert die Menge.",
  "settings.logPath": "Pfad zur Client.txt",
  "settings.logPath.hint":
    "Leer lassen, um die üblichen Installationsordner zu durchsuchen. Die Datei liegt im Spielordner unter logs.",

  "tab.build": "Build",
  "settings.wornHotkey": "Hotkey für angelegtes Gear",
  "settings.wornHotkey.hint":
    "Merkt sich den Gegenstand unter dem Mauszeiger als angelegt, für den Vergleich mit deinem Build-Guide. Einmal auf jedem angelegten Teil drücken.",
  "overlay.gear.worn": "als angelegt gemerkt",
  "overlay.gear.notGear": "kein Ausrüstungsteil",
  "build.title":
    "Build-Guide",
  "build.intro":
    "Füge den Link eines Mobalytics-Build-Guides für Path of Exile 2 ein. Die App liest, welches Gear der Guide vorsieht, und zeigt, welcher deiner Slots am weitesten davon entfernt ist.",
  "build.load":
    "Guide laden",
  "build.loading":
    "Lädt…",
  "build.reload":
    "Neu laden",
  "build.remove":
    "Entfernen",
  "build.variant":
    "Stufe",
  "build.howto":
    "Öffne im Spiel dein Inventar und fahre kurz über jedes angelegte Teil; die App merkt es sich. {hotkey} auf einem Teil erfasst es exakt. Die Slots stehen in der Reihenfolge, in der sie am weitesten vom Guide entfernt sind.",
  "build.caveat":
    "Verglichen werden Modifikatoren, kein Schaden: Modifikatoren, die Schaden erhöhen, zählen dreifach, aber es wird kein Schaden berechnet.",
  "build.notReady":
    "Die Modifikator-Liste der Handelsseite lädt noch; der Vergleich erscheint gleich.",
  "build.guide":
    "Guide:",
  "build.yours":
    "Deins:",
  "build.notRecorded":
    "noch nicht erfasst",
  "build.unique":
    "Unique",
  "build.next":
    "Nächstes Upgrade",
  "build.covered":
    "erfüllt",
  "build.covered.hint":
    "Wie viel vom Guide-Item dein Teil abdeckt; Modifikatoren, die Schaden erhöhen, zählen dreifach.",
  "build.damage":
    "Schaden",
  "build.have":
    "{have} von {want}",
  "build.trade":
    "Im Handel suchen",
  "build.forget":
    "Teil vergessen",
  "build.state.ok":
    "Vorhanden",
  "build.state.low":
    "Niedriger als im Guide",
  "build.state.missing":
    "Fehlt",
  "build.state.unknown":
    "Nicht verglichen",
  "build.error.notGuide":
    "Das ist kein Link zu einem Mobalytics-Build-Guide für Path of Exile 2.",
  "build.error.timeout":
    "Die Seite hat nicht rechtzeitig geantwortet. Versuch es noch einmal.",
  "build.error.noBuild":
    "Auf dieser Seite wurde kein Gear gefunden.",
  "build.slot.helmet":
    "Helm",
  "build.slot.body":
    "Rüstung",
  "build.slot.gloves":
    "Handschuhe",
  "build.slot.boots":
    "Stiefel",
  "build.slot.belt":
    "Gürtel",
  "build.slot.amulet":
    "Amulett",
  "build.slot.leftRing":
    "Ring 1",
  "build.slot.rightRing":
    "Ring 2",
  "build.slot.mainHand":
    "Waffe",
  "build.slot.offHand":
    "Nebenhand",
  "tab.maps": "Maps",
  "tab.statistics": "Statistik",

  "maps.current": "Aktuelle Map",
  "maps.lastMap": "Letzte Map",
  "maps.inMap": "In der Map",
  "maps.history": "Map-Verlauf",
  "maps.noRuns": "Noch keine Maps aufgezeichnet. Betritt eine Map, dann erscheint sie hier.",
  "maps.logMissing": "Client.txt nicht gefunden. Trage den Pfad in den Einstellungen ein.",
  "maps.loot": "Loot",
  "maps.noLoot":
    "Kein Loot eingetragen. Fahre im Spiel über einen Gegenstand und drücke {hotkey}.",
  "maps.time": "Zeit",
  "maps.profit": "Gewinn",
  "maps.deaths": "Tode",
  "maps.level": "Stufe {level}",
  "maps.remove": "Entfernen",
  "maps.deleteRun": "Map löschen",
  "maps.runsOfDay": "{count} Maps",

  "stats.period.today": "Heute",
  "stats.period.7d": "7 Tage",
  "stats.period.30d": "30 Tage",
  "stats.period.all": "Gesamt",
  "stats.totalProfit": "Gesamtgewinn",
  "stats.maps": "Maps",
  "stats.avgTime": "Ø Zeit pro Map",
  "stats.divPerHour": "Gewinn pro Stunde",
  "stats.bestMap": "Beste Map",
  "stats.profitByDay": "Gewinn pro Tag",
  "stats.topDrops": "Wertvollste Drops",
  "stats.empty": "Keine Daten für diesen Zeitraum.",

  "overlay.noItem": "Kein Gegenstand unter dem Mauszeiger",
  "overlay.noPrice": "Kein Preis für {name}",
  "overlay.noMap": "Noch keine Map aufgezeichnet",
  "overlay.each": "pro Stück",
  "overlay.addedToLoot": "Zum Map-Loot hinzugefügt",
  "overlay.listings": "{count} ähnliche Angebote",
  "overlay.gear.loading": "suche…",
  "overlay.gear.noOffers": "keine ähnlichen Angebote",
  "overlay.gear.limited": "Handels-Limit erreicht – einen Moment",
  "overlay.gear.failed": "Handelsseite nicht erreichbar",
  "overlay.compare": "Vergleich",
  "overlay.loot": "Loot",

  "update.available": "Version {version} ist verfügbar.",
  "update.install": "Installieren und neu starten",
  "update.installing": "Wird installiert…",
  "update.failed": "Update fehlgeschlagen: {error}",

  "overlay.rates": "1 Div",
};

export default de;
