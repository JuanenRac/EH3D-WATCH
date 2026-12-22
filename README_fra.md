<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### L'application de montre des programmes EH3D : une application minimale qui ne tourne que contre un simulateur

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturité : échafaudage">
</p>

---

**Contrôle d'honnêteté - ce qui fonctionne aujourd'hui :** une bibliothèque Rust et un programme en ligne de commande (`eh3d-watch`) avec 54 tests qui s'exécutent sur un ordinateur : il montre l'état des machines et peut demander une suspension douce d'un travail, mais seulement contre un simulateur du serveur. Il n'a jamais tourné sur une montre, contre un vrai serveur ni sur une machine, et il n'existe pas encore d'application pour montre.

---

> **État de sécurité :** ce n'est pas un système de sécurité et il ne remplace pas l'arrêt d'urgence de la machine. Une suspension envoyée depuis une montre dépend du réseau et du serveur, peut arriver tard et n'est qu'une demande de mettre un travail en pause : la machine peut continuer à bouger jusqu'à la fin du trou ou du trajet. La suspension est désactivée par défaut et demande une confirmation.

## 📋 En un coup d'œil

| | |
|---|---|
| Version | 0.0.1 (non publiée) |
| Maturité | Échafaudage |
| Tests | 54 |
| Technologies | Rust |
| Sur matériel réel | Non : seulement contre un simulateur |

## 🚦 État du projet

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 Fait en partie ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela signifie ici |
|---|---|---|
| Logiciel | 🟡 | Bibliothèque et ligne de commande contre un simulateur ; pas d'application pour montre. |
| Tests | 🟡 | 54 tests réussissent (`cargo test`) contre le simulateur, avec des réponses abîmées et chaque refus du serveur. |
| Utilisation réelle | 🔴 | Jamais exécuté sur une montre, contre un vrai serveur ni sur une machine. |
| Documentation | 🟡 | README en huit langues, périmètre, exigences, état, politique de sécurité et journal des modifications. |

## 🎯 Ce qu'il fait

Un programme volontairement petit. Seul le simulateur du serveur est utilisé :

* Montre l'état des machines de l'atelier, une courte ligne chacune, tel que la flotte d'EH3D-SERVER le rapporte (`eh3d-watch status`).
* Demande au serveur de suspendre le travail d'une machine (`eh3d-watch hold MACHINE --yes`). C'est désactivé par défaut (`soft_hold_enabled = 0` dans les réglages), cela demande une confirmation et n'envoie jamais un arrêt ni un arrêt d'urgence.

Il ne se connecte ni à un vrai serveur ni à une vraie machine. Chaque phrase existe en huit langues et chaque valeur réglée est dans `watch.default.cfg`.

## 🧩 Rôle dans EH3D

EH3D-WATCH doit être l'écran au poignet de l'atelier EH3D, un compagnon bien plus petit des applications de téléphone, qui parle à EH3D-SERVER.

## 🔗 Projets liés

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER) : le centre de la famille EH3D : il exécute les travaux sur les machines
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL) : l'application Android
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL) : l'application iPhone

## 📚 Documentation

* [Périmètre](docs/SCOPE.md)
* [Exigences](docs/REQUIREMENTS.md)
* [État](docs/STATUS.md)
* [Pas encore](docs/NOT_YET.md)
* [Journal des modifications](CHANGELOG.md)
* [Politique de sécurité](SECURITY.md)

## 🌍 Langues

Le README existe en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE).
