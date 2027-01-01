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
  <img src="https://img.shields.io/badge/Tests-105-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.6-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturité : échafaudage">
</p>

---

**Contrôle d'honnêteté - ce qui fonctionne réellement aujourd'hui :** une bibliothèque Rust, une ligne de commande (`eh3d-watch`) et une application Wear OS qui utilise la même logique. La logique en Rust compte 105 tests exécutés sur un ordinateur ; la CI compile l'application et l'ouvre sur un émulateur de montre. Par défaut, la ligne de commande travaille avec un simulateur ; les deux peuvent parler à EH3D-SERVER en HTTPS, ce qui n'a été essayé qu'avec un serveur créé par les tests. Rien n'a été essayé sur une vraie montre, avec un vrai EH3D-SERVER ni sur une machine.

---

> **État de sécurité :** ce n'est pas un système de sécurité et il ne remplace pas l'arrêt d'urgence de la machine. Une suspension envoyée depuis une montre dépend du réseau et du serveur, peut arriver tard et n'est qu'une demande de mettre un travail en pause : la machine peut continuer à bouger jusqu'à la fin du trou ou du trajet. La suspension est désactivée par défaut et demande une confirmation. « Tout mettre en pause » ne fait que suspendre des travaux : ce n'est pas un arrêt d'urgence et cela ne remplace pas le bouton d'arrêt physique. Une machine en pause peut garder sa broche en rotation ou ses chauffes actives, certaines machines ne peuvent pas être mises en pause, et l'ordre peut échouer ou arriver tard. C'est désactivé par défaut et demande toujours une confirmation.

## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.0.6` |
| Maturité | Échafaudage |
| Tests | 105 |
| Technologies | Rust, Kotlin (application Wear OS) |
| Sur matériel réel | Non : seulement contre un simulateur |

**Aller à :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure du dépôt](#-structure-du-dépôt) · [Projets liés](#-projets-liés)

## 🚦 État du projet

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 Fait en partie ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela signifie ici |
|---|---|---|
| Logiciel | 🟡 | Bibliothèque, ligne de commande et application Wear OS, avec un simulateur et une liaison HTTPS avec le serveur. |
| Tests | 🟡 | 105 tests Rust réussissent (`cargo test`) avec le simulateur et un serveur de test doté de son propre certificat ; l'application a ses propres tests et la CI l'ouvre sur un émulateur. |
| Utilisation réelle | 🔴 | Jamais exécuté sur une vraie montre, avec un vrai EH3D-SERVER ni sur une machine. |
| Documentation | 🟡 | README en huit langues, périmètre, exigences, état, politique de sécurité et journal des modifications. |

## 🎯 Présentation

Un programme volontairement petit. Par défaut, seul le simulateur du serveur est utilisé :

* Montre l'état des machines de l'atelier, une courte ligne chacune, tel que la flotte d'EH3D-SERVER le rapporte (`eh3d-watch status`).
* Demande au serveur de suspendre le travail d'une machine (`eh3d-watch hold MACHINE --yes`). C'est désactivé par défaut (`soft_hold_enabled = 0` dans les réglages), cela demande une confirmation et n'envoie jamais un arrêt ni un arrêt d'urgence.
* « Tout mettre en pause » : demande au serveur de mettre en pause le travail de toutes les machines (`eh3d-watch stop-all --yes`). C'est désactivé par défaut (`software_stop_enabled = 0`), demande toujours `--yes`, n'annule jamais un travail et ne demande jamais d'arrêt, n'envoie rien à une machine qui ne peut pas être mise en pause et montre comment chaque machine a fini, les non confirmées d'abord. **Ce n'est pas un arrêt d'urgence et cela ne remplace pas le bouton d'arrêt physique.**

Par défaut, rien n'est connecté. Avec `transport = server`, la montre parle directement à EH3D-SERVER par le réseau (voir Démarrage rapide). Chaque phrase existe en huit langues et chaque valeur réglée est dans `watch.default.cfg`. L'application Wear OS parle toujours à un serveur.

## 🧩 Rôle dans EH3D

EH3D-WATCH est l'écran au poignet de l'atelier EH3D, un compagnon bien plus petit des applications de téléphone qui parle à EH3D-SERVER.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture d'EH3D-WATCH : qui l'utilise, ce qu'il contient et d'où viennent les réponses" width="100%">
</p>

La ligne de commande interroge la logique de la montre, à laquelle répond le simulateur intégré ou, si les réglages le disent, EH3D-SERVER en HTTPS. L'interface du serveur est suivie d'après son code et sa documentation et n'a pas été essayée contre un EH3D-SERVER en fonctionnement. L'image est dessinée à partir de `docs/architecture.json` et vérifiée par rapport au code. L'application Wear OS interroge la même logique.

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

**Sur une montre (Wear OS 3 ou ultérieur).** Le workflow de CI `EH3D Wear OS` produit deux fichiers : un APK de débogage, installable pour un essai (`adb install EH3D-WATCH-wear-debug.apk`), et un APK de release sans signature, signé avant sa publication. Sur la montre, saisissez l'adresse `https://` du serveur, l'empreinte de son certificat (64 chiffres hexadécimaux ou le texte `eh3d-pin:`) et la clé d'un poste de l'application `watch` ; connectez-vous ensuite. La pause d'un travail et la « pause générale » sont désactivées tant que vous ne les activez pas dans Options, et chaque ordre demande une confirmation à l'écran. La configuration et la session sont scellées avec le magasin de clés de la montre et le mot de passe n'est pas conservé.

Un travail qui attend l'opérateur est affiché avec ce qu'il attend. La question ne se répond qu'à la machine ; la suspension de ce travail peut être demandée (si la suspension est activée), et la pause générale la demande aussi. La liste montre aussi les machines de la file de travaux, les imprimantes et les nœuds, dit quand l'une de ces listes n'a pas pu être lue et depuis quand elle a été lue. « Chercher le serveur » ne propose que les adresses du réseau local qui prouvent l'empreinte ou le texte `eh3d-pin:` déjà saisi. Dans Options, les machines peuvent être relues toutes les 15, 30 ou 60 secondes tant que l'application est au premier plan (désactivé au départ), et la montre peut être réglée pour utiliser son propre Wi-Fi (désactivé au départ). À partir d'Android 17, l'application demande l'autorisation du réseau local. Un ordre dont la réponse n'a pas été vue est signalé au démarrage suivant. Rien de cela n'a été essayé sur une vraie montre.

## 🧪 Tests

`cargo test --workspace` exécute 105 tests sur un ordinateur, avec le simulateur et un serveur de test. La CI vérifie le format, clippy avec les avertissements en erreurs et les tests sous Linux et Windows, les tests et le lint de l'application Wear OS, un démarrage de l'application sur un émulateur de montre et les contrôles du dépôt et de ses images.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Compilation et publication

La version se trouve dans `Cargo.toml` et `eh3d.project.json`, et chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compile la bibliothèque et le programme `eh3d-watch` pour un ordinateur ; l'application Wear OS (dossier `wear/`) reprend la même version et est compilée par la CI, qui ne détient aucune clé de signature.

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
│   ├── app.rs pin.rs                            requêtes de l'application de la montre et pin d'appairage
│   └── lib.rs                                   la racine de la bibliothèque
├── docs/                                        périmètre, exigences, état, idées et données des images
├── wear/                                        l'application Wear OS et son accès à la logique
├── tests/                                       tests de liaison et d'exigences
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

* L'application Wear OS n'a jamais été utilisée sur une vraie montre : la saisie, le réseau via le téléphone ou le Wi-Fi de la montre et les noms en `.local` ne sont pas vérifiés. La liaison avec le serveur n'a été essayée qu'avec un serveur de test, jamais avec un vrai EH3D-SERVER ni une machine. Un certificat épinglé doit rester le même : un proxy qui le renouvelle souvent coupe la liaison, sauf si la clé publique ou l'autorité est épinglée avec `eh3d-pin:` dans l'application.

**Ensuite**

* Essayer l'application sur une vraie montre avec un vrai serveur (voir [Not yet](docs/NOT_YET.md)).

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
