# AGENTS.md: rules for anyone who changes EH3D-WATCH

EH3D-WATCH: the minimal wrist companion of the EH3D workshop; today a Rust library, a command line and a Wear OS application on the same logic. They run against a simulator of the server or talk to EH3D-SERVER over HTTPS, which was tried only against a server made by the tests. Software licence: GPL-3.0-or-later; every source file starts with an SPDX header.

## 1. Before you start

1. Read `docs/STATUS.md`: what exists, what is missing, what the last change decided.
2. Read `docs/SCOPE.md` (what the program is for and what it never decides) and `docs/REQUIREMENTS.md` (the register of requirements, the state of each and the test that shows it).
3. Read `docs/NOT_YET.md` before you implement an idea: it may be written there with the reason it waits.

## 2. Build and test

- The build needs EH3D-COMMON beside this repository (the version of the tag in the CI).
- Run before every commit: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
- The Wear OS application is in `wear/` (Kotlin, with the Rust logic as a native library); it is built and tested by the CI workflow `EH3D Wear OS`. What decides anything belongs to the Rust logic, not to the screens.

## 3. Code rules

- A reader never panics and never guesses. What it cannot understand becomes an error with a stable code `EH3D-WATCH-NNN`; a code is added in the same change as the test that produces it and is never reused.
- Every answer of the server is hostile until proven otherwise: sizes, counts, numbers and identifiers are checked before use, and everything is bounded. An identifier that goes into an address is checked to be safe first.
- No `unwrap` or `expect` in code that handles external data. No `unsafe`.
- Every public item is documented. Values with a unit carry it in the name.
- Every tuned value (a limit, a width, a switch) is a setting in `watch.default.cfg`, not a constant buried in the code. Every security option has a switch in the settings with the conservative value as the default: the soft hold and "pause all" are off and ask for a confirmation.
- Every sentence of the screen has a text in the eight languages (English, Spanish, German, French, Italian, Japanese, Chinese and European Portuguese, as spoken in Portugal).

## 4. Safety rules

- The watch only ever asks for pauses: the `pause` of one job, or of the job of every machine ("pause all", the command `stop-all`). It never asks for a stop, an emergency stop or a cancel. A pause is not an emergency stop, and every sentence that says one was asked also says so. "Pause all" always needs a confirmation of the person.
- A machine is shown as stopped only when the server answers so for that machine; a stop that fails says that it may not have arrived.
- The tests use the simulator and a server of their own; nothing here is tried against a real server, on a real watch or on a real machine without the owner deciding it.

## 5. Evidence

- A state in `docs/REQUIREMENTS.md` is `validated` only with evidence from the real thing; nothing is green that has never run on a watch, a server and a machine.
- A requirement names a test that exists; when a requirement changes state, the row and `docs/STATUS.md` change in the same commit, and `tests/reqs.rs` says whether they agree.
- Every change has a line in `CHANGELOG.md` in the same commit.
