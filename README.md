<!-- =============================================================================
EH3D-WATCH
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_WATCH_BANNER.svg" alt="EH3D-WATCH banner" width="100%">
</p>

# EH3D-WATCH

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### The watch app of the EH3D programs: a minimal app that talks to EH3D-SERVER or to its simulator

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-80-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.2-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-orange.svg" alt="Maturity: scaffolding">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line (`eh3d-watch`) with 80 tests that run on a computer: it shows the state of the machines, can ask for a soft hold of a job and can ask the server to pause the job of every machine ("pause all"). By default it runs against a simulator; it can also talk to EH3D-SERVER over HTTPS, which was tried only against a server made by the tests. It has never run on a watch, against a real EH3D-SERVER or on a machine, and there is no application for a watch yet.

---

> **Safety and security status:** it is not a safety system and does not replace the emergency stop of the machine. A hold sent from a watch depends on the network and on the server, may arrive late, and is only a request to pause a job: the machine may keep moving until the end of the hole or path. The hold is off by default and asks for a confirmation. "Pause all" only pauses jobs: it is not an emergency stop and does not replace the physical stop button. A paused machine may keep its spindle turning or its heaters on, some machines cannot be paused, and the order can fail or arrive late. It is off by default and always asks for a confirmation.

## 📋 At a glance

| | |
|---|---|
| Version | `0.0.2` |
| Maturity | Scaffolding |
| Tests | 80 |
| Stack | Rust |
| On real hardware | No: only against a simulator |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Repository Structure](#-repository-structure) · [Related Projects](#-related-projects)

## 🚦 Project status

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Software | 🟡 | Library and command line with a simulator and an HTTPS link to the server; no application for a watch. |
| Tests | 🟡 | 80 tests pass (`cargo test`) against the simulator and a test server with its own certificate, with damaged answers and every refusal of the server. |
| Real use | 🔴 | Never run on a watch, against a real EH3D-SERVER or on a machine. |
| Documentation | 🟡 | README in eight languages, scope, requirements, status, security policy and changelog. |

## 🎯 Overview

A deliberately small program. The simulator of the server is the default:

* Shows the state of the machines of the workshop, one short line each, as the fleet of EH3D-SERVER reports it (`eh3d-watch status`).
* Asks the server to hold (pause) the job of a machine (`eh3d-watch hold MACHINE --yes`). It is off by default (`soft_hold_enabled = 0` in the settings), asks for a confirmation and never sends a stop or an emergency stop.
* "Pause all": asks the server to pause the job of every machine (`eh3d-watch stop-all --yes`). It is off by default (`software_stop_enabled = 0`), always asks for `--yes`, never cancels a job or asks for a stop, sends nothing to a machine that cannot be paused and shows how each machine ended, the unconfirmed ones first. **It is not an emergency stop and does not replace the physical stop button.**

By default nothing is connected to. With `transport = server` the watch talks to EH3D-SERVER directly over the network (see Quick start). Every sentence is in eight languages and every tuned value is in `watch.default.cfg`.

## 🧩 Role in EH3D

EH3D-WATCH is meant to be the wrist screen of the EH3D workshop, a much smaller companion of the phone apps that talks to EH3D-SERVER.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-WATCH architecture: who uses it, what it holds and where the answers come from" width="100%">
</p>

The command line asks the watch logic, which is answered by the built-in simulator or, when the settings say so, by EH3D-SERVER over HTTPS. The interface of the server is followed from its code and documentation and has not been tried against a running EH3D-SERVER. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🚀 Quick start

You need a Rust toolchain (the version is in `rust-toolchain.toml`) and Python 3.10 or newer for the repository checks. Everything runs against the simulator; the last two commands are refused because the hold and "pause all" are off by default.

```bash
cargo build --release
cargo run -- status
cargo run -- hold bench-router --yes
cargo run -- stop-all --yes
```

**With the server.** An administrator registers the watch as a station of the application `watch`. The settings file (only you can read it) holds the address, the fingerprint of the certificate and the key of the station. `login` reads the password from the first line of the standard input (it is shown as you type it) and keeps only the session, which ends after at most the time the server allows. With `server_mdns = on` a server that cannot be connected to is looked for on the local network and used only if it shows the pinned certificate.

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

## 🧪 Testing

`cargo test` runs 80 tests on a computer, against the simulator and a test server. The CI runs the format check, clippy with warnings as errors and the tests on Linux and Windows, and the checks of the repository and of its pictures.

```bash
cargo test
python -I tools/ci_validate.py
```

## 🏗️ Build & Release

The version lives in `Cargo.toml` and in `eh3d.project.json`, and each version has its entry in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` builds the library and the `eh3d-watch` program for a computer; there is no application or package for a watch.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-WATCH" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-WATCH/
├── src/
│   ├── cli.rs main.rs                           the command line
│   ├── watch.rs fleet.rs stop.rs                screen, soft hold, pause all and fleet reading
│   ├── sim.rs server.rs transport.rs            simulator, link to the server and how it is asked
│   ├── config.rs lang.rs error.rs               settings, eight languages and error codes
│   └── lib.rs                                   the root of the library
├── docs/                                        scope, requirements, status, ideas and picture data
├── tests/                                       check of the register of requirements
├── tools/                                       repository check and picture tools
├── images/                                      banner and the two pictures
├── .github/                                     CI workflows, issue and pull request templates
├── watch.default.cfg                            every tuned value, with safe defaults
├── eh3d.project.json                            manifest: version, role and maturity
├── Cargo.toml Cargo.lock rust-toolchain.toml    Rust package and pinned toolchain
├── AGENTS.md CHANGELOG.md                       rules for changes and what changed
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contributing, code of conduct and licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* No watch application; the link to the server was tried only against a test server, never against a real EH3D-SERVER or a machine. The pinned certificate has to stay the same: a proxy that renews it often breaks the link until the new fingerprint is written.

**Next**

* Choose the watch platform, then try the link against a real server (see [Not yet](docs/NOT_YET.md)).

## 🌍 Languages

The README exists in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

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
* [Rules for changing the repository](AGENTS.md)

## 🤝 Contributing & Community

* Before a pull request run `python -I tools/ci_validate.py` and `cargo test`: both must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE).
