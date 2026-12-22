import type { Messages } from "./en";

const fr: Messages = {
  "tab.economy": "Économie",
  "tab.settings": "Paramètres",

  "header.league": "Ligue",
  "header.hud": "Overlay en jeu",
  "header.gameRunning": "Jeu en cours",
  "header.gameNotFound": "Jeu introuvable",
  "header.noTracking": "Suivi de la fenêtre indisponible sur ce système",

  "economy.categories": "Catégories",
  "economy.search": "Rechercher…",
  "economy.item": "Objet",
  "economy.value": "Valeur",
  "economy.volume": "Volume",
  "economy.last7days": "7 derniers jours",
  "economy.updated": "Prix de {time}",
  "economy.stale": "poe.ninja injoignable – prix enregistrés de {time}",
  "economy.refresh": "Actualiser",
  "economy.loading": "Chargement des prix…",
  "economy.empty": "Aucun objet trouvé.",
  "economy.error": "Impossible de charger les prix : {error}",
  "economy.source": "Données de prix : poe.ninja",

  "currency.auto": "Automatique",
  "currency.divine": "Divine Orb",
  "currency.exalted": "Exalted Orb",
  "currency.chaos": "Chaos Orb",

  "category.Currency": "Monnaie",
  "category.Fragments": "Fragments",
  "category.Runes": "Runes",
  "category.Essences": "Essences",
  "category.SoulCores": "Noyaux d'âme",
  "category.Idols": "Idoles",
  "category.UncutGems": "Gemmes brutes",
  "category.LineageSupportGems": "Gemmes de lignée",
  "category.Ritual": "Présages et Rituel",
  "category.Expedition": "Expédition",
  "category.Abyss": "Abysse",
  "category.Breach": "Brèche",
  "category.Delirium": "Délire",
  "category.Verisium": "Verisium",

  "settings.language": "Langue",
  "settings.language.auto": "Langue du système",
  "settings.hoverPrices": "Prix au survol",
  "settings.hoverPrices.hint":
    "Affiche le prix à côté d'un objet dès que vous le survolez en jeu, sans appuyer sur une touche. Le nom est lu à l'écran ; rien n'est envoyé au jeu. Windows uniquement pour l'instant.",
  "settings.showRates": "Taux de change dans l'overlay",
  "settings.showRates.hint": "Affiche en haut du jeu ce que vaut 1 Divine Orb.",
  "settings.showComparison": "Liste de comparaison",
  "settings.showComparison.hint":
    "Liste les objets vérifiés au raccourci dans la dernière minute, le meilleur en premier.",
  "settings.gearPrices": "Prix de l'équipement",
  "settings.gearPrices.hint":
    "Estime l'équipement rare, magique et unique à partir d'offres similaires sur le site d'échange officiel lorsque vous utilisez le raccourci de prix dessus. Le prix trouvé est retenu un jour et réaffiché au survol du même objet.",
  "settings.gearTolerance": "Tolérance équipement (%)",
  "settings.gearTolerance.hint":
    "Les valeurs des offres similaires peuvent être inférieures d'autant à celles de votre objet. 10 est un bon début ; plus haut trouve plus d'offres.",
  "settings.displayCurrency": "Monnaie d'affichage",
  "settings.hotkey": "Raccourci de l'overlay",
  "settings.hotkey.hint":
    "Affiche ou masque l'overlay, par ex. Alt+Shift+H. Laisser vide pour aucun raccourci.",
  "settings.windowTitle": "Titre de la fenêtre du jeu",
  "settings.windowTitle.hint":
    "L'overlay s'attache à la fenêtre portant exactement ce titre. Le jeu doit être en mode plein écran fenêtré.",
  "settings.save": "Enregistrer",
  "settings.saved": "Enregistré",
  "settings.error": "Échec de l'enregistrement : {error}",

  "settings.priceHotkey": "Raccourci de vérification de prix",
  "settings.priceHotkey.hint":
    "Survolez un objet en jeu et appuyez sur cette touche pour voir son prix.",
  "settings.lootHotkey": "Raccourci de butin",
  "settings.lootHotkey.hint":
    "Comme la vérification de prix, et enregistre en plus l'objet comme butin de la dernière carte. Un nouvel appui sur le même objet met à jour la quantité.",
  "settings.logPath": "Chemin vers Client.txt",
  "settings.logPath.hint":
    "Laisser vide pour chercher dans les dossiers d'installation habituels. Le fichier se trouve dans le dossier du jeu, sous logs.",

  "tab.maps": "Cartes",
  "tab.statistics": "Statistiques",

  "maps.current": "Carte actuelle",
  "maps.lastMap": "Dernière carte",
  "maps.inMap": "En carte",
  "maps.history": "Historique des cartes",
  "maps.noRuns": "Aucune carte enregistrée. Entrez dans une carte et elle apparaîtra ici.",
  "maps.logMissing": "Client.txt introuvable. Indiquez son chemin dans les paramètres.",
  "maps.loot": "Butin",
  "maps.noLoot": "Aucun butin enregistré. Survolez un objet en jeu et appuyez sur {hotkey}.",
  "maps.time": "Temps",
  "maps.profit": "Profit",
  "maps.deaths": "Morts",
  "maps.level": "Niveau {level}",
  "maps.remove": "Retirer",
  "maps.deleteRun": "Supprimer la carte",
  "maps.runsOfDay": "{count} cartes",

  "stats.period.today": "Aujourd'hui",
  "stats.period.7d": "7 jours",
  "stats.period.30d": "30 jours",
  "stats.period.all": "Depuis le début",
  "stats.totalProfit": "Profit total",
  "stats.maps": "Cartes",
  "stats.avgTime": "Temps moyen par carte",
  "stats.divPerHour": "Profit par heure",
  "stats.bestMap": "Meilleure carte",
  "stats.profitByDay": "Profit par jour",
  "stats.topDrops": "Meilleurs butins",
  "stats.empty": "Aucune donnée pour cette période.",

  "overlay.noItem": "Aucun objet sous le curseur",
  "overlay.noPrice": "Pas de prix pour {name}",
  "overlay.noMap": "Aucune carte enregistrée",
  "overlay.each": "l'unité",
  "overlay.addedToLoot": "Ajouté au butin de la carte",
  "overlay.listings": "{count} offres similaires",
  "overlay.gear.loading": "recherche…",
  "overlay.gear.noOffers": "aucune offre similaire",
  "overlay.gear.limited": "limite du commerce atteinte – un instant",
  "overlay.gear.failed": "site de commerce injoignable",
  "overlay.compare": "Comparaison",
  "overlay.loot": "Butin",

  "update.available": "La version {version} est disponible.",
  "update.install": "Installer et redémarrer",
  "update.installing": "Installation…",
  "update.failed": "Échec de la mise à jour : {error}",

  "overlay.rates": "1 Div",
};

export default fr;
