<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_WATCH_BANNER.svg" alt="EH3D-WATCH banner" width="100%">
</p>

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### L'application de montre des programmes EH3D : une application minimale qui parle à EH3D-SERVER ou à son simulateur

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-80-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.2-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturité : échafaudage">
</p>

---

**Contrôle d'honnêteté - ce qui fonctionne aujourd'hui :** une bibliothèque Rust et un programme en ligne de commande (`eh3d-watch`) avec 80 tests qui s'exécutent sur un ordinateur : il montre l'état des machines, peut demander une suspension douce d'un travail et peut demander au serveur de mettre en pause le travail de toutes les machines (« tout mettre en pause »). Par défaut il tourne contre un simulateur ; il peut aussi parler à EH3D-SERVER en HTTPS, ce qui n'a été essayé que contre un serveur créé par les tests. Il n'a jamais tourné sur une montre, contre un vrai EH3D-SERVER ni sur une machine, et il n'existe pas encore d'application pour montre.

---

> **État de sécurité :** ce n'est pas un système de sécurité et il ne remplace pas l'arrêt d'urgence de la machine. Une suspension envoyée depuis une montre dépend du réseau et du serveur, peut arriver tard et n'est qu'une demande de mettre un travail en pause : la machine peut continuer à bouger jusqu'à la fin du trou ou du trajet. La suspension est désactivée par défaut et demande une confirmation. « Tout mettre en pause » ne fait que suspendre des travaux : ce n'est pas un arrêt d'urgence et cela ne remplace pas le bouton d'arrêt physique. Une machine en pause peut garder sa broche en rotation ou ses chauffes actives, certaines machines ne peuvent pas être mises en pause, et l'ordre peut échouer ou arriver tard. C'est désactivé par défaut et demande toujours une confirmation.

## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.0.2` |
| Maturité | Échafaudage |
| Tests | 80 |
| Technologies | Rust |
| Sur matériel réel | Non : seulement contre un simulateur |

**Aller à :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure du dépôt](#-structure-du-dépôt) · [Projets liés](#-projets-liés)

## 🚦 État du projet

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 Fait en partie ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela signifie ici |
|---|---|---|
| Logiciel | 🟡 | Bibliothèque et ligne de commande avec simulateur et liaison HTTPS avec le serveur ; pas d'application pour montre. |
| Tests | 🟡 | 80 tests réussissent (`cargo test`) contre le simulateur et un serveur de test avec son propre certificat, avec des réponses abîmées et chaque refus du serveur. |
| Utilisation réelle | 🔴 | Jamais exécuté sur une montre, contre un vrai EH3D-SERVER ni sur une machine. |
| Documentation | 🟡 | README en huit langues, périmètre, exigences, état, politique de sécurité et journal des modifications. |

## 🎯 Présentation

Un programme volontairement petit. Par défaut, seul le simulateur du serveur est utilisé :

* Montre l'état des machines de l'atelier, une courte ligne chacune, tel que la flotte d'EH3D-SERVER le rapporte (`eh3d-watch status`).
* Demande au serveur de suspendre le travail d'une machine (`eh3d-watch hold MACHINE --yes`). C'est désactivé par défaut (`soft_hold_enabled = 0` dans les réglages), cela demande une confirmation et n'envoie jamais un arrêt ni un arrêt d'urgence.
* « Tout mettre en pause » : demande au serveur de mettre en pause le travail de toutes les machines (`eh3d-watch stop-all --yes`). C'est désactivé par défaut (`software_stop_enabled = 0`), demande toujours `--yes`, n'annule jamais un travail et ne demande jamais d'arrêt, n'envoie rien à une machine qui ne peut pas être mise en pause et montre comment chaque machine a fini, les non confirmées d'abord. **Ce n'est pas un arrêt d'urgence et cela ne remplace pas le bouton d'arrêt physique.**

Par défaut, rien n'est connecté. Avec `transport = server`, la montre parle directement à EH3D-SERVER par le réseau (voir Démarrage rapide). Chaque phrase existe en huit langues et chaque valeur réglée est dans `watch.default.cfg`.

## 🧩 Rôle dans EH3D

EH3D-WATCH doit être l'écran au poignet de l'atelier EH3D, un compagnon bien plus petit des applications de téléphone, qui parle à EH3D-SERVER.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture d'EH3D-WATCH : qui l'utilise, ce qu'il contient et d'où viennent les réponses" width="100%">
</p>

La ligne de commande interroge la logique de la montre, à laquelle répond le simulateur intégré ou, si les réglages le disent, EH3D-SERVER en HTTPS. L'interface du serveur est suivie d'après son code et sa documentation et n'a pas été essayée contre un EH3D-SERVER en fonctionnement. L'image est dessinée à partir de `docs/architecture.json` et vérifiée par rapport au code.

## 🚀 Démarrage rapide

Il faut une toolchain Rust (la version est dans `rust-toolchain.toml`) et Python 3.10 ou plus récent pour les contrôles du dépôt. Tout fonctionne contre le simulateur ; les deux dernières commandes sont refusées parce que la suspension et « tout mettre en pause » sont désactivés par défaut.

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

**Avec le serveur.** Un administrateur enregistre la montre comme station de l'application `watch`. Le fichier de réglages (lisible par vous seul) contient l'adresse, l'empreinte du certificat et la clé de la station. `login` lit le mot de passe sur la première ligne de l'entrée standard (il s'affiche pendant la saisie) et ne conserve que la session, qui dure au plus le temps permis par le serveur. Avec `server_mdns = on`, un serveur impossible à joindre est recherché sur le réseau local et n'est utilisé que s'il présente le certificat épinglé.

```ini
[server]
transport = server
server_address = https://cm5.local
server_tls_pin = <SHA-256>
server_station_key = <eh3dst_...>
```

```bash
cargo run -- login NAME --config watch.cfg
cargo run -- status --config watch.cfg
cargo run -- logout --config watch.cfg
```

## 🧪 Tests

`cargo test` exécute 80 tests sur un ordinateur, contre le simulateur et un serveur de test. La CI contrôle le format, lance clippy avec les avertissements comme erreurs et les tests sous Linux et Windows, ainsi que les contrôles du dépôt et de ses images.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Compilation et publication

La version est dans `Cargo.toml` et dans `eh3d.project.json`, et chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compile la bibliothèque et le programme `eh3d-watch` pour un ordinateur ; il n'y a ni application ni paquet pour montre.

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-WATCH" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-WATCH/
├── src/
│   ├── cli.rs main.rs                           la ligne de commande
│   ├── watch.rs fleet.rs stop.rs                écran, suspension douce, tout mettre en pause et flotte
│   ├── sim.rs server.rs transport.rs            simulateur, liaison avec le serveur et façon de l'interroger
│   ├── config.rs lang.rs error.rs               réglages, huit langues et codes d'erreur
│   └── lib.rs                                   la racine de la bibliothèque
├── docs/                                        périmètre, exigences, état, idées et données des images
├── tests/                                       test du registre des exigences
├── tools/                                       contrôle du dépôt et outils des images
├── images/                                      bannière et les deux images
├── .github/                                     workflows de CI, modèles d'issues et de pull requests
├── watch.default.cfg                            toutes les valeurs réglées, sûres par défaut
├── eh3d.project.json                            manifeste : version, rôle et maturité
├── Cargo.toml Cargo.lock rust-toolchain.toml    paquet Rust et toolchain épinglée
├── AGENTS.md CHANGELOG.md                       règles de modification et ce qui a changé
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* Pas d'application de montre ; la liaison avec le serveur n'a été essayée que contre un serveur de test, jamais contre un vrai EH3D-SERVER ni une machine. Le certificat épinglé doit rester le même : un proxy qui le renouvelle souvent coupe la liaison jusqu'à ce que la nouvelle empreinte soit écrite.

**Ensuite**

* Choisir la plateforme de montre, puis essayer la liaison avec un vrai serveur (voir [Pas encore](docs/NOT_YET.md)).

## 🌍 Langues

Le README existe en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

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
* [Règles pour modifier le dépôt](AGENTS.md)

## 🤝 Contribuer et communauté

* Avant une pull request, lancez `python -I tools/ci_validate.py` et `cargo test` : les deux doivent réussir. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et signalements : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE).
