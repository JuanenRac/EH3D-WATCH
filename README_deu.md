<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_WATCH_BANNER.svg" alt="EH3D-WATCH banner" width="100%">
</p>

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Die Uhren-App der EH3D-Programme: eine minimale App, die nur gegen einen Simulator läuft

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-71-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Reifegrad: Gerüst">
</p>

---

**Ehrlichkeitscheck - was heute wirklich läuft:** eine Rust-Bibliothek und ein Kommandozeilenprogramm (`eh3d-watch`) mit 71 Tests, die auf einem Computer laufen: Es zeigt den Zustand der Maschinen und kann einen sanften Halt eines Auftrags anfordern, aber nur gegen einen Simulator des Servers. Es lief nie auf einer Uhr, gegen einen echten Server oder an einer Maschine, und es gibt noch keine Anwendung für eine Uhr. Sie kann den Server auch bitten, den Auftrag jeder Maschine zu pausieren („alles pausieren“), ebenfalls nur gegen den Simulator.

---

> **Sicherheitsstatus:** Es ist kein Sicherheitssystem und ersetzt nicht den Nothalt der Maschine. Ein von einer Uhr gesendeter Halt hängt vom Netzwerk und vom Server ab, kann spät ankommen und ist nur eine Bitte, einen Auftrag anzuhalten: Die Maschine kann sich bis zum Ende der Bohrung oder des Wegs weiterbewegen. Der Halt ist standardmäßig aus und verlangt eine Bestätigung. „Alles pausieren“ pausiert nur Aufträge: Es ist kein Nothalt und ersetzt nicht die Stopptaste an der Maschine. Bei einer pausierten Maschine kann die Spindel weiterlaufen oder die Heizung an bleiben, manche Maschinen lassen sich nicht pausieren, und der Befehl kann fehlschlagen oder spät ankommen. Es ist standardmäßig aus und verlangt immer eine Bestätigung.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.0.1` |
| Reifegrad | Gerüst |
| Tests | 71 |
| Technik | Rust |
| Auf echter Hardware | Nein: nur gegen einen Simulator |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur des Repositorys](#-struktur-des-repositorys) · [Verwandte Projekte](#-verwandte-projekte)

## 🚦 Projektstatus

🟢 Fertig und geprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht geprüft · 🔴 Nicht fertig oder ohne Funktion

| Bereich | Status | Was das hier bedeutet |
|---|---|---|
| Software | 🟡 | Bibliothek und Kommandozeile gegen einen Simulator; keine Anwendung für eine Uhr. |
| Tests | 🟡 | 71 Tests bestehen (`cargo test`) gegen den Simulator, mit beschädigten Antworten und jeder Ablehnung des Servers. |
| Echter Einsatz | 🔴 | Nie auf einer Uhr, gegen einen echten Server oder an einer Maschine gelaufen. |
| Dokumentation | 🟡 | README in acht Sprachen, Umfang, Anforderungen, Status, Sicherheitsrichtlinie und Änderungsprotokoll. |

## 🎯 Überblick

Ein bewusst kleines Programm. Es wird nur der Simulator des Servers benutzt:

* Zeigt den Zustand der Maschinen der Werkstatt, eine kurze Zeile je Maschine, wie ihn die Flotte von EH3D-SERVER meldet (`eh3d-watch status`).
* Bittet den Server, den Auftrag einer Maschine anzuhalten (`eh3d-watch hold MASCHINE --yes`). Es ist standardmäßig aus (`soft_hold_enabled = 0` in den Einstellungen), verlangt eine Bestätigung und sendet nie einen Stopp oder Nothalt.
* „Alles pausieren“: bittet den Server, den Auftrag jeder Maschine zu pausieren (`eh3d-watch stop-all --yes`). Es ist standardmäßig aus (`software_stop_enabled = 0`), verlangt immer `--yes`, bricht nie einen Auftrag ab und fordert nie einen Stopp an, sendet nichts an eine Maschine, die nicht pausiert werden kann, und zeigt, wie es bei jeder Maschine ausging, die unbestätigten zuerst. **Es ist kein Nothalt und ersetzt nicht die Stopptaste an der Maschine.**

Es verbindet sich weder mit einem echten Server noch mit einer echten Maschine. Jeder Satz ist in acht Sprachen vorhanden und jeder abgestimmte Wert steht in `watch.default.cfg`.

## 🧩 Rolle in EH3D

EH3D-WATCH soll der Bildschirm am Handgelenk für die EH3D-Werkstatt sein, ein viel kleinerer Begleiter der Telefon-Apps, der mit EH3D-SERVER spricht.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-WATCH: wer es nutzt, was es enthält und woher die Antworten kommen" width="100%">
</p>

Die Kommandozeile fragt die Logik der Uhr, der in dieser Version nur der eingebaute Simulator antwortet. Die Schnittstelle von EH3D-SERVER wird nach ihrer Dokumentation befolgt und wurde nicht mit einem laufenden Server verglichen. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🚀 Schnellstart

Nötig sind eine Rust-Toolchain (die Version steht in `rust-toolchain.toml`) und Python 3.10 oder neuer für die Repository-Prüfungen. Alles läuft gegen den Simulator; die beiden letzten Befehle werden abgelehnt, weil Halt und „alles pausieren“ standardmäßig aus sind.

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

## 🧪 Tests

`cargo test` führt 71 Tests auf einem Computer gegen den Simulator aus. Die CI prüft das Format, führt clippy mit Warnungen als Fehlern und die Tests unter Linux und Windows aus und prüft das Repository und seine Bilder.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`, und jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` baut die Bibliothek und das Programm `eh3d-watch` für einen Computer; es gibt keine Anwendung und kein Paket für eine Uhr.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-WATCH" width="100%">
</p>

<details>
<summary>Textfassung des Baums</summary>

```text
EH3D-WATCH/
├── src/
│   ├── cli.rs main.rs                           die Kommandozeile
│   ├── watch.rs fleet.rs stop.rs                Bildschirm, sanfter Halt, alles pausieren und Lesen der Flotte
│   ├── sim.rs transport.rs                      Simulator des Servers und wie er gefragt wird
│   ├── config.rs lang.rs error.rs               Einstellungen, acht Sprachen und Fehlercodes
│   └── lib.rs                                   die Wurzel der Bibliothek
├── docs/                                        Umfang, Anforderungen, Status, Ideen und Bilddaten
├── tests/                                       Test des Anforderungsregisters
├── tools/                                       Repository-Prüfung und Bild-Werkzeuge
├── images/                                      Banner und die zwei Bilder
├── .github/                                     CI-Workflows, Vorlagen für Issues und Pull Requests
├── watch.default.cfg                            alle abgestimmten Werte, sicher voreingestellt
├── eh3d.project.json                            Manifest: Version, Rolle und Reifegrad
├── Cargo.toml Cargo.lock rust-toolchain.toml    Rust-Paket und feste Toolchain
├── AGENTS.md CHANGELOG.md                       Regeln für Änderungen und was sich geändert hat
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Heute bekannte Grenzen**

* Nur ein Simulator des Servers: Weder eine Uhren-Anwendung noch ein echter Server oder eine Maschine wurde erprobt.

**Als Nächstes**

* Die Uhren-Plattform wählen und entscheiden, wie eine Anmeldung gespeichert wird, bevor etwas mit einem echten Server verbunden wird (siehe [Noch nicht](docs/NOT_YET.md)).

## 🌍 Sprachen

Die README gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): das Zentrum der EH3D-Familie: Er führt die Aufträge auf den Maschinen aus
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL): die Android-App
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL): die iPhone-App

## 📚 Dokumentation

* [Umfang](docs/SCOPE.md)
* [Anforderungen](docs/REQUIREMENTS.md)
* [Status](docs/STATUS.md)
* [Noch nicht](docs/NOT_YET.md)
* [Änderungsprotokoll](CHANGELOG.md)
* [Sicherheitsrichtlinie](SECURITY.md)
* [Regeln für Änderungen am Repository](AGENTS.md)

## 🤝 Mitwirken und Community

* Vor einem Pull Request `python -I tools/ci_validate.py` und `cargo test` ausführen: Beide müssen bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Schwachstellen bitte vertraulich melden: [SECURITY.md](SECURITY.md). Fragen, Ideen und Berichte: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE).
