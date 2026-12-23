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

### Die Uhren-App der EH3D-Programme: eine minimale App, die mit EH3D-SERVER oder seinem Simulator spricht

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-80-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.2-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Reifegrad: Gerüst">
</p>

---

**Ehrlichkeitscheck - was heute wirklich läuft:** eine Rust-Bibliothek und ein Kommandozeilenprogramm (`eh3d-watch`) mit 80 Tests, die auf einem Computer laufen: Es zeigt den Zustand der Maschinen, kann einen sanften Halt eines Auftrags anfordern und den Server bitten, den Auftrag jeder Maschine zu pausieren („alles pausieren“). Standardmäßig läuft es gegen einen Simulator; es kann auch über HTTPS mit EH3D-SERVER sprechen, was nur gegen einen von den Tests erzeugten Server erprobt wurde. Es lief nie auf einer Uhr, gegen einen echten EH3D-SERVER oder an einer Maschine, und es gibt noch keine Anwendung für eine Uhr.

---

> **Sicherheitsstatus:** Es ist kein Sicherheitssystem und ersetzt nicht den Nothalt der Maschine. Ein von einer Uhr gesendeter Halt hängt vom Netzwerk und vom Server ab, kann spät ankommen und ist nur eine Bitte, einen Auftrag anzuhalten: Die Maschine kann sich bis zum Ende der Bohrung oder des Wegs weiterbewegen. Der Halt ist standardmäßig aus und verlangt eine Bestätigung. „Alles pausieren“ pausiert nur Aufträge: Es ist kein Nothalt und ersetzt nicht die Stopptaste an der Maschine. Bei einer pausierten Maschine kann die Spindel weiterlaufen oder die Heizung an bleiben, manche Maschinen lassen sich nicht pausieren, und der Befehl kann fehlschlagen oder spät ankommen. Es ist standardmäßig aus und verlangt immer eine Bestätigung.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.0.2` |
| Reifegrad | Gerüst |
| Tests | 80 |
| Technik | Rust |
| Auf echter Hardware | Nein: nur gegen einen Simulator |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur des Repositorys](#-struktur-des-repositorys) · [Verwandte Projekte](#-verwandte-projekte)

## 🚦 Projektstatus

🟢 Fertig und geprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht geprüft · 🔴 Nicht fertig oder ohne Funktion

| Bereich | Status | Was das hier bedeutet |
|---|---|---|
| Software | 🟡 | Bibliothek und Kommandozeile mit Simulator und HTTPS-Verbindung zum Server; keine Anwendung für eine Uhr. |
| Tests | 🟡 | 80 Tests bestehen (`cargo test`) gegen den Simulator und einen Testserver mit eigenem Zertifikat, mit beschädigten Antworten und jeder Ablehnung des Servers. |
| Echter Einsatz | 🔴 | Nie auf einer Uhr, gegen einen echten EH3D-SERVER oder an einer Maschine gelaufen. |
| Dokumentation | 🟡 | README in acht Sprachen, Umfang, Anforderungen, Status, Sicherheitsrichtlinie und Änderungsprotokoll. |

## 🎯 Überblick

Ein bewusst kleines Programm. Standard ist der Simulator des Servers:

* Zeigt den Zustand der Maschinen der Werkstatt, eine kurze Zeile je Maschine, wie ihn die Flotte von EH3D-SERVER meldet (`eh3d-watch status`).
* Bittet den Server, den Auftrag einer Maschine anzuhalten (`eh3d-watch hold MASCHINE --yes`). Es ist standardmäßig aus (`soft_hold_enabled = 0` in den Einstellungen), verlangt eine Bestätigung und sendet nie einen Stopp oder Nothalt.
* „Alles pausieren“: bittet den Server, den Auftrag jeder Maschine zu pausieren (`eh3d-watch stop-all --yes`). Es ist standardmäßig aus (`software_stop_enabled = 0`), verlangt immer `--yes`, bricht nie einen Auftrag ab und fordert nie einen Stopp an, sendet nichts an eine Maschine, die nicht pausiert werden kann, und zeigt, wie es bei jeder Maschine ausging, die unbestätigten zuerst. **Es ist kein Nothalt und ersetzt nicht die Stopptaste an der Maschine.**

Standardmäßig wird nichts verbunden. Mit `transport = server` spricht die Uhr direkt über das Netzwerk mit EH3D-SERVER (siehe Schnellstart). Jeder Satz ist in acht Sprachen vorhanden und jeder abgestimmte Wert steht in `watch.default.cfg`.

## 🧩 Rolle in EH3D

EH3D-WATCH soll der Bildschirm am Handgelenk für die EH3D-Werkstatt sein, ein viel kleinerer Begleiter der Telefon-Apps, der mit EH3D-SERVER spricht.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-WATCH: wer es nutzt, was es enthält und woher die Antworten kommen" width="100%">
</p>

Die Kommandozeile fragt die Logik der Uhr, der der eingebaute Simulator oder, wenn die Einstellungen es sagen, EH3D-SERVER über HTTPS antwortet. Die Schnittstelle des Servers wird nach seinem Code und seiner Dokumentation befolgt und wurde nicht gegen einen laufenden EH3D-SERVER erprobt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🚀 Schnellstart

Nötig sind eine Rust-Toolchain (die Version steht in `rust-toolchain.toml`) und Python 3.10 oder neuer für die Repository-Prüfungen. Alles läuft gegen den Simulator; die beiden letzten Befehle werden abgelehnt, weil Halt und „alles pausieren“ standardmäßig aus sind.

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

**Mit dem Server.** Ein Administrator registriert die Uhr als Station der Anwendung `watch`. Die Einstellungsdatei (nur für Sie lesbar) enthält die Adresse, den Fingerabdruck des Zertifikats und den Schlüssel der Station. `login` liest das Passwort aus der ersten Zeile der Standardeingabe (es ist beim Tippen sichtbar) und speichert nur die Sitzung, die höchstens so lange gilt, wie der Server erlaubt. Mit `server_mdns = on` wird ein nicht erreichbarer Server im lokalen Netz gesucht und nur benutzt, wenn er das festgelegte Zertifikat zeigt.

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

`cargo test` führt 80 Tests auf einem Computer gegen den Simulator und einen Testserver aus. Die CI prüft das Format, führt clippy mit Warnungen als Fehlern und die Tests unter Linux und Windows aus und prüft das Repository und seine Bilder.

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
│   ├── sim.rs server.rs transport.rs            Simulator, Verbindung zum Server und wie er gefragt wird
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

* Keine Uhren-Anwendung; die Verbindung zum Server wurde nur gegen einen Testserver erprobt, nie gegen einen echten EH3D-SERVER oder eine Maschine. Das festgelegte Zertifikat muss gleich bleiben: Ein Proxy, der es häufig erneuert, unterbricht die Verbindung, bis der neue Fingerabdruck eingetragen ist.

**Als Nächstes**

* Die Uhren-Plattform wählen und dann die Verbindung gegen einen echten Server erproben (siehe [Noch nicht](docs/NOT_YET.md)).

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
