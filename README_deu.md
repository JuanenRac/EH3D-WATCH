<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Die Uhren-App der EH3D-Programme: eine minimale App, die nur gegen einen Simulator läuft

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Reifegrad: Gerüst">
</p>

---

**Ehrlichkeitscheck - was heute wirklich läuft:** eine Rust-Bibliothek und ein Kommandozeilenprogramm (`eh3d-watch`) mit 54 Tests, die auf einem Computer laufen: Es zeigt den Zustand der Maschinen und kann einen sanften Halt eines Auftrags anfordern, aber nur gegen einen Simulator des Servers. Es lief nie auf einer Uhr, gegen einen echten Server oder an einer Maschine, und es gibt noch keine Anwendung für eine Uhr.

---

> **Sicherheitsstatus:** Es ist kein Sicherheitssystem und ersetzt nicht den Nothalt der Maschine. Ein von einer Uhr gesendeter Halt hängt vom Netzwerk und vom Server ab, kann spät ankommen und ist nur eine Bitte, einen Auftrag anzuhalten: Die Maschine kann sich bis zum Ende der Bohrung oder des Wegs weiterbewegen. Der Halt ist standardmäßig aus und verlangt eine Bestätigung.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | 0.0.1 (nicht veröffentlicht) |
| Reifegrad | Gerüst |
| Tests | 54 |
| Technik | Rust |
| Auf echter Hardware | Nein: nur gegen einen Simulator |

## 🚦 Projektstatus

🟢 Fertig und geprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht geprüft · 🔴 Nicht fertig oder ohne Funktion

| Bereich | Status | Was das hier bedeutet |
|---|---|---|
| Software | 🟡 | Bibliothek und Kommandozeile gegen einen Simulator; keine Anwendung für eine Uhr. |
| Tests | 🟡 | 54 Tests bestehen (`cargo test`) gegen den Simulator, mit beschädigten Antworten und jeder Ablehnung des Servers. |
| Echter Einsatz | 🔴 | Nie auf einer Uhr, gegen einen echten Server oder an einer Maschine gelaufen. |
| Dokumentation | 🟡 | README in acht Sprachen, Umfang, Anforderungen, Status, Sicherheitsrichtlinie und Änderungsprotokoll. |

## 🎯 Was es tut

Ein bewusst kleines Programm. Es wird nur der Simulator des Servers benutzt:

* Zeigt den Zustand der Maschinen der Werkstatt, eine kurze Zeile je Maschine, wie ihn die Flotte von EH3D-SERVER meldet (`eh3d-watch status`).
* Bittet den Server, den Auftrag einer Maschine anzuhalten (`eh3d-watch hold MASCHINE --yes`). Es ist standardmäßig aus (`soft_hold_enabled = 0` in den Einstellungen), verlangt eine Bestätigung und sendet nie einen Stopp oder Nothalt.

Es verbindet sich weder mit einem echten Server noch mit einer echten Maschine. Jeder Satz ist in acht Sprachen vorhanden und jeder abgestimmte Wert steht in `watch.default.cfg`.

## 🧩 Rolle in EH3D

EH3D-WATCH soll der Bildschirm am Handgelenk für die EH3D-Werkstatt sein, ein viel kleinerer Begleiter der Telefon-Apps, der mit EH3D-SERVER spricht.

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

## 🌍 Sprachen

Die README gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE).
