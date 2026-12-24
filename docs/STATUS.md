# EH3D-WATCH: status

## Current state

EH3D-WATCH is early code on a computer: a Rust library and a command line (`status`, `hold`, `stop-all`, `login`, `logout`, `discover`, `scenarios`, `settings`) that show the state of the machines, can ask for a soft hold of a job and can ask for a pause of every job ("pause all", not an emergency stop). The hold and "pause all" are off by default and ask for a confirmation. The simulator is the default; the link to EH3D-SERVER (HTTPS, pinned certificate, registered station) was tried only against a server made by the tests. An application for Wear OS (folder `wear/`) runs the same logic; the CI builds it (debug APK and unsigned release APK), runs its tests and opens it on an emulator of a watch. Nothing was tried on a real watch, on a real server or on a machine.

## Capabilities

The official state of each capability is in `REQUIREMENTS.md`. The register has 29 requirements: 26 implemented, 1 prototype, 2 planned and 0 validated. By progress: 26 done, 1 partial, 0 pending and 2 blocked. This page never states a state that `REQUIREMENTS.md` does not.

## Open questions

* How typing the address, the fingerprint and the key feels on a real watch, and whether pairing by another way is worth it.
* Whether the application should look again by itself while it is open (it looks when it is opened and when asked).
* Whether a hold should also be offered for a job that waits for the operator.

## What it needs from other repositories

* EH3D-SERVER: the lists of machines and the pauses of jobs, which it follows (it does not use the stop of every machine). The server has no pause for the watched printers and the pick-and-place nodes, and the pause of a Bambu printer exists only for a simulated one. Its pause also needs a login with the role of operator and the scope `jobs:start` (`jobs:cancel` for a Bambu printer). The simulator reproduces their answers from the documented interface and has not been compared with a running server. EH3D-SERVER does not serve HTTPS itself: the proxy in front of it needs a certificate that does not change often, because the watch pins it (the internal certificates of the example proxy are renewed every few hours). Studio has to be able to register a station of the application `watch`.

## Known technical debt and omitted tests

* The tests build their own answers, also in the test server, and never touch a real EH3D-SERVER. The mDNS search on a real network is not tested here (it is tested in EH3D-COMMON).
* The application is only opened on an emulator: no test looks at its screens or talks to a server from it. The register names the tests that will show it on a real watch, a real server and a held job on a machine as `planned:`.
