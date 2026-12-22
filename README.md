<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

# EH3D-WATCH

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### The watch app of the EH3D programs: a minimal app that runs against a simulator only

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturity: scaffolding">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line (`eh3d-watch`) with 54 tests that run on a computer: it shows the state of the machines and can ask for a soft hold of a job, but only against a simulator of the server. It has never run on a watch, against a real server or on a machine, and there is no application for a watch yet.

---

> **Safety and security status:** it is not a safety system and does not replace the emergency stop of the machine. A hold sent from a watch depends on the network and on the server, may arrive late, and is only a request to pause a job: the machine may keep moving until the end of the hole or path. The hold is off by default and asks for a confirmation.

## 📋 At a glance

| | |
|---|---|
| Version | 0.0.1 (not released) |
| Maturity | Scaffolding |
| Tests | 54 |
| Stack | Rust |
| On real hardware | No: only against a simulator |

## 🚦 Project status

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Software | 🟡 | Library and command line against a simulator; no application for a watch. |
| Tests | 🟡 | 54 tests pass (`cargo test`) against the simulator, with damaged answers and every refusal of the server. |
| Real use | 🔴 | Never run on a watch, against a real server or on a machine. |
| Documentation | 🟡 | README in eight languages, scope, requirements, status, security policy and changelog. |

## 🎯 What it does

A deliberately small program. Only the simulator of the server is used:

* Shows the state of the machines of the workshop, one short line each, as the fleet of EH3D-SERVER reports it (`eh3d-watch status`).
* Asks the server to hold (pause) the job of a machine (`eh3d-watch hold MACHINE --yes`). It is off by default (`soft_hold_enabled = 0` in the settings), asks for a confirmation and never sends a stop or an emergency stop.

It does not connect to a real server or to a real machine. Every sentence is in eight languages and every tuned value is in `watch.default.cfg`.

## 🧩 Role in EH3D

EH3D-WATCH is meant to be the wrist screen of the EH3D workshop, a much smaller companion of the phone apps that talks to EH3D-SERVER.

## 🔗 Related Projects

* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): the center of the EH3D family: it runs the jobs on the machines
* [EH3D-ANDROID-CONTROL](https://github.com/JuanenRac/EH3D-ANDROID-CONTROL): the Android app
* [EH3D-IOS-CONTROL](https://github.com/JuanenRac/EH3D-IOS-CONTROL): the iPhone app

## 📚 Documentation

* [Scope](docs/SCOPE.md)
* [Requirements](docs/REQUIREMENTS.md)
* [Status](docs/STATUS.md)
* [Not yet](docs/NOT_YET.md)
* [Changelog](CHANGELOG.md)
* [Security policy](SECURITY.md)

## 🌍 Languages

The README exists in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE).
