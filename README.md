<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### The watch app of the EH3D programs: planned, not written yet

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-planned-lightgrey.svg" alt="Maturity: planned">
</p>

---

**Honesty check - what actually runs today:** nothing. This repository holds the documentation and the licence only. There is no source code, no build, no test and no release, and nothing has been tried on a watch.

---

> **Safety and security status:** there is no app to install. When it exists it will not be a safety system and will not replace the emergency stop of the machine: a stop sent from a watch depends on the network and on the server.

## 📋 At a glance

| | |
|---|---|
| Version | none yet |
| Maturity | Planned |
| Tests | none |
| Stack | not settled yet |
| On real hardware | No: there is nothing to run |

## 🚦 Project status

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Software | 🔴 | No source code yet. |
| Tests | 🔴 | No tests yet. |
| Real use | 🔴 | Never run on a watch or against a server. |
| Documentation | 🟡 | README in eight languages, security policy and changelog. |

## 🎯 Planned scope

A deliberately small app. None of this is written yet:

* Show the state of the machines of the workshop, as EH3D-SERVER reports it.
* Ask the server for a soft stop. It would not replace the physical stop of the machine.

The first version will be a minimal app that runs only against a simulator of the server. It will not connect to a real server or to a real machine until that has been tested separately.

## 🧩 Role in EH3D

EH3D-WATCH is meant to be the wrist screen of the EH3D workshop, a much smaller companion of the phone apps that talks to EH3D-SERVER.

## 🔗 Related Projects

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): the center of the EH3D family: it runs the jobs on the machines
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL): the Android app
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL): the iPhone app

## 📚 Documentation

* [Changelog](CHANGELOG.md)
* [Security policy](SECURITY.md)

## 🌍 Languages

The README exists in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE).
