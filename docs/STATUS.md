# EH3D-WATCH: status

## Current state

EH3D-WATCH is early code on a computer: a Rust library and a command line (`status`, `hold`, `stop-all`, `scenarios`, `settings`) that show the state of the machines, can ask for a soft hold of a job and can ask for a pause of every job ("pause all", not an emergency stop), against a simulator of the server. The hold and "pause all" are off by default and ask for a confirmation. Nothing was tried on a watch, on a real server or on a machine, and the settings accept only the simulator as the source of the answers.

## Capabilities

The official state of each capability is in `REQUIREMENTS.md`. The register has 21 requirements: 18 implemented, 0 prototype, 3 planned and 0 validated. By progress: 18 done, 0 partial, 0 pending and 3 blocked. This page never states a state that `REQUIREMENTS.md` does not.

## Open questions

* Which watch platform the first real application targets, and how a login is kept on it.
* Whether a hold should also be offered for a job that waits for the operator.

## What it needs from other repositories

* EH3D-SERVER: the lists of machines and the pauses of jobs, which it follows (it does not use the stop of every machine). The server has no pause for the watched printers and the pick-and-place nodes, and the pause of a Bambu printer exists only for a simulated one. Its pause also needs a login with the role of operator and the scope `jobs:start` (`jobs:cancel` for a Bambu printer). The simulator reproduces their answers from the documented interface and has not been compared with a running server.

## Known technical debt and omitted tests

* The tests build their own answers and never touch a real server.
* No test shows a screen of a watch: there is none. The register names the tests that will show an application on a watch, a real server and a held job on a machine as `planned:`.
