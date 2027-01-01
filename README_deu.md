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
  <img src="https://img.shields.io/badge/Tests-109-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Reifegrad: funktionsfähig">
</p>

---

**Ehrliche Prüfung - was heute wirklich läuft:** eine Rust-Bibliothek, eine Kommandozeile (`eh3d-watch`) und eine Anwendung für Wear OS mit derselben Logik. Die Rust-Logik hat 109 Tests, die auf einem Computer laufen; die CI baut die Anwendung und öffnet sie auf einem Uhren-Emulator. Standardmäßig arbeitet die Kommandozeile mit einem Simulator; beide können über HTTPS mit EH3D-SERVER sprechen, was nur gegen einen von den Tests erzeugten Server geprüft wurde. Nichts wurde auf einer echten Uhr, gegen einen echten EH3D-SERVER oder an einer Maschine ausprobiert.

---

> **Sicherheitsstatus:** Es ist kein Sicherheitssystem und ersetzt nicht den Nothalt der Maschine. Ein von einer Uhr gesendeter Halt hängt vom Netzwerk und vom Server ab, kann spät ankommen und ist nur eine Bitte, einen Auftrag anzuhalten: Die Maschine kann sich bis zum Ende der Bohrung oder des Wegs weiterbewegen. Der Halt ist standardmäßig aus und verlangt eine Bestätigung. „Alles pausieren“ pausiert nur Aufträge: Es ist kein Nothalt und ersetzt nicht die Stopptaste an der Maschine. Bei einer pausierten Maschine kann die Spindel weiterlaufen oder die Heizung an bleiben, manche Maschinen lassen sich nicht pausieren, und der Befehl kann fehlschlagen oder spät ankommen. Es ist standardmäßig aus und verlangt immer eine Bestätigung.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.0.7` |
| Reifegrad | Gerüst |
| Tests | 109 |
| Technik | Rust, Kotlin (Wear-OS-Anwendung) |
| Auf echter Hardware | Nein: nur gegen einen Simulator |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur des Repositorys](#-struktur-des-repositorys) · [Verwandte Projekte](#-verwandte-projekte)

## 🚦 Projektstatus

🟢 Fertig und geprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht geprüft · 🔴 Nicht fertig oder ohne Funktion

| Bereich | Status | Was das hier bedeutet |
|---|---|---|
| Software | 🟡 | Bibliothek, Kommandozeile und Wear-OS-Anwendung, mit Simulator und HTTPS-Verbindung zum Server. |
| Tests | 🟡 | 109 Rust-Tests bestehen (`cargo test`) gegen den Simulator und einen Testserver mit eigenem Zertifikat; die Anwendung hat eigene Tests und wird von der CI auf einem Emulator geöffnet. |
| Echter Einsatz | 🔴 | Nie auf einer echten Uhr, gegen einen echten EH3D-SERVER oder an einer Maschine gelaufen. |
| Dokumentation | 🟡 | README in acht Sprachen, Umfang, Anforderungen, Status, Sicherheitsrichtlinie und Änderungsprotokoll. |

## 🎯 Überblick

Ein bewusst kleines Programm. Standard ist der Simulator des Servers:

* Zeigt den Zustand der Maschinen der Werkstatt, eine kurze Zeile je Maschine, wie ihn die Flotte von EH3D-SERVER meldet (`eh3d-watch status`).
* Bittet den Server, den Auftrag einer Maschine anzuhalten (`eh3d-watch hold MASCHINE --yes`). Es ist standardmäßig aus (`soft_hold_enabled = 0` in den Einstellungen), verlangt eine Bestätigung und sendet nie einen Stopp oder Nothalt.
* „Alles pausieren“: bittet den Server, den Auftrag jeder Maschine zu pausieren (`eh3d-watch stop-all --yes`). Es ist standardmäßig aus (`software_stop_enabled = 0`), verlangt immer `--yes`, bricht nie einen Auftrag ab und fordert nie einen Stopp an, sendet nichts an eine Maschine, die nicht pausiert werden kann, und zeigt, wie es bei jeder Maschine ausging, die unbestätigten zuerst. **Es ist kein Nothalt und ersetzt nicht die Stopptaste an der Maschine.**

Standardmäßig wird nichts verbunden. Mit `transport = server` spricht die Uhr direkt über das Netzwerk mit EH3D-SERVER (siehe Schnellstart). Jeder Satz ist in acht Sprachen vorhanden und jeder abgestimmte Wert steht in `watch.default.cfg`. Die Wear-OS-Anwendung spricht immer mit einem Server.

## 🧩 Rolle in EH3D

EH3D-WATCH ist der Bildschirm am Handgelenk für die EH3D-Werkstatt, ein viel kleinerer Begleiter der Telefon-Apps, der mit EH3D-SERVER spricht.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-WATCH: wer es nutzt, was es enthält und woher die Antworten kommen" width="100%">
</p>

Die Kommandozeile fragt die Logik der Uhr, der der eingebaute Simulator oder, wenn die Einstellungen es sagen, EH3D-SERVER über HTTPS antwortet. Die Schnittstelle des Servers wird nach seinem Code und seiner Dokumentation befolgt und wurde nicht gegen einen laufenden EH3D-SERVER erprobt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft. Die Wear-OS-Anwendung fragt dieselbe Logik.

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

**Auf einer Uhr (Wear OS 3 oder neuer).** Der CI-Workflow `EH3D Wear OS` hinterlässt zwei Dateien: ein Debug-APK, das zum Ausprobieren installiert werden kann (`adb install EH3D-WATCH-wear-debug.apk`), und ein Release-APK ohne Signatur, das vor der Veröffentlichung signiert wird. Geben Sie auf der Uhr die `https://`-Adresse des Servers, den Fingerabdruck seines Zertifikats (64 Hexadezimalziffern oder den Text `eh3d-pin:`) und den Schlüssel einer Station der Anwendung `watch` ein und melden Sie sich an. Das Pausieren eines Auftrags und „alles pausieren“ sind aus, bis Sie sie unter Optionen einschalten, und jeder Befehl verlangt eine Bestätigung auf dem Bildschirm. Einrichtung und Sitzung werden mit dem Schlüsselspeicher der Uhr versiegelt, das Passwort wird nicht gespeichert.

Ein Auftrag, der auf den Bediener wartet, wird mit dem angezeigt, worauf er wartet. Die Frage wird nur an der Maschine beantwortet; die Pause dieses Auftrags kann angefragt werden (wenn der Halt eingeschaltet ist), und „Alles pausieren“ fragt sie ebenfalls an. Die Liste zeigt auch die Maschinen der Auftragswarteschlange, die Drucker und die Knoten, sagt, wenn eine dieser Listen nicht lesbar war, und wie lange das Lesen her ist. „Server suchen“ bietet nur die Adressen im lokalen Netz an, die den bereits eingegebenen Fingerabdruck oder `eh3d-pin:`-Text nachweisen. Unter Optionen können die Maschinen alle 15, 30 oder 60 Sekunden neu abgefragt werden, solange die Anwendung im Vordergrund ist (anfangs aus), und die Uhr kann angewiesen werden, ihr eigenes WLAN zu nutzen (anfangs aus). Ab Android 17 fragt die Anwendung nach der Berechtigung für das lokale Netz. Ein Befehl, dessen Antwort nicht gesehen wurde, wird beim nächsten Start gemeldet. Nichts davon wurde auf einer echten Uhr ausprobiert.

## 🧪 Tests

`cargo test --workspace` führt 109 Tests auf einem Computer aus, gegen den Simulator und einen Testserver. Die CI prüft das Format, clippy mit Warnungen als Fehlern und die Tests unter Linux und Windows, die Tests und das Lint der Wear-OS-Anwendung, einen Start der Anwendung auf einem Uhren-Emulator sowie das Repository und seine Bilder.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`, und jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` baut die Bibliothek und das Programm `eh3d-watch` für einen Computer; die Wear-OS-Anwendung (Ordner `wear/`) übernimmt dieselbe Version und wird von der CI gebaut, die keinen Signaturschlüssel hat.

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
│   ├── app.rs pin.rs                            Anfragen der Uhr-Anwendung und der Kopplungs-Pin
│   └── lib.rs                                   die Wurzel der Bibliothek
├── docs/                                        Umfang, Anforderungen, Status, Ideen und Bilddaten
├── wear/                                        die Wear-OS-Anwendung und ihr Zugang zur Logik
├── tests/                                       Tests: Verbindung, Anforderungen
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

* Die Wear-OS-Anwendung wurde nie auf einer echten Uhr benutzt: die Eingabe darauf, das Netz über das Telefon oder das WLAN der Uhr und Namen auf `.local` sind ungeprüft. Die Verbindung zum Server wurde nur gegen einen Testserver geprüft, nie gegen einen echten EH3D-SERVER oder eine Maschine. Ein gepinntes Zertifikat muss gleich bleiben: ein Proxy, der es oft erneuert, unterbricht die Verbindung, außer in der Anwendung wird mit `eh3d-pin:` der öffentliche Schlüssel oder die Zertifizierungsstelle gepinnt.

**Als Nächstes**

* Die Anwendung auf einer echten Uhr gegen einen echten Server erproben (siehe [Not yet](docs/NOT_YET.md)).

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
