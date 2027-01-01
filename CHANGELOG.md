# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.0.7] - A pause that names the job seen, and clearer set-up and search

**Orders:** a pause is sent only for the job that was on the screen (simulator and test server only, not tried on a watch).

**Fixes:** a set-up that cannot be kept is said, a search can be given up, every address of a name is tried and more sentences are in the eight languages.

### Changed

- **A pause of one machine is sent only for the job that was on the screen (changes behaviour, simulator and test server only, not tried on a watch):** when the machine has another job by the time it is confirmed, nothing is paused and the watch says to look again.

### Fixed

- **Wear OS: a set-up or session that cannot be kept is said on the screen, and what was kept before stays (fix, not tried on a watch):** it was deleted without a word.
- **The sentences that existed only in English are in the eight languages (fix):** a request that is not understood, and what `login` and `logout` answer. Technical details of errors stay in English.
- **A name with several addresses is tried address by address when the public key pin is read (fix, tried on this computer's sockets only):** only the first one was tried.
- **Wear OS: "Find the server" offers a server found by another address than the name in the pairing text (fix, simulator and test server only):** the key it proves says which server it is; choosing it keeps the key without the name.
- **Wear OS: the set-up screen says it is working during a search, and the back gesture gives the search up (fix, not tried on a watch).**

### Documentation

- `AGENTS.md`, the manifest and the banner describe the Wear OS application and the link to the server; duplicated headings and blocks are removed, and the Gradle wrapper checks the sum of the distribution it downloads.

## [0.0.6] - Honest orders, renewed sessions and every machine on the screen (not tried on a watch)

### Changed

- **A job that waits for the operator is sent the pause (changes behaviour, simulator and test server only):** `hold`, the application and "pause all" asked for nothing, and the machine moved on as soon as somebody answered at it. The question itself is still answered only at the machine, and the watch says to go there.
- **The screen shows every machine (simulator and test server only):** after the fleet come the machines of the work queue, the printers and the nodes, and a list that could not be read is told. Before, a workshop with no drilling machine was shown as having none.

### Added

- **Wear OS: the age of what is on the screen (not tried on a watch):** the list says how long ago it was read and marks it as old after a time chosen under Options (60 seconds at first).
- **Wear OS: the permission of the local network of Android 17 (not tried on a watch):** declared, asked for when the application opens and said on the screen when a failed link may be for the lack of it.
- **Wear OS: the Wi-Fi of the watch (not tried on a watch):** an option, off at first, that asks for the Wi-Fi of the watch while the application is in front, instead of the link through the phone.

### Fixed

- **Wear OS: the answer of an order is kept when the screen is closed or made again (fix):** the session and the result could be lost. If the application ends before the answer, the next start says that an order got no answer.
- A change of documents only now runs the tests that read the documents.
- **A "pause all" that reached nobody is a failure on the screen (fix, simulator and test server only):** it was drawn like a good result, and a session that had ended did not lead to the login.
- **A 5xx answer to the pause of a machine says that the pause may not have arrived (fix, simulator and test server only):** a 502 or 504 was told as a refusal only.
- **Wear OS: the session is renewed again after an hour (fix, not tried on a watch):** it was renewed once for each start of the application, so an application that stayed alive ended at the login.

### Security

- **Wear OS: a new set-up closes the session of the old one on its server (fix, not tried on a watch):** it stayed valid until it ended by itself.

- **The saved session belongs to one server (changes behaviour):** the session file of `eh3d-watch` is kept under the fingerprint of the certificate, so settings with the fingerprint of another server do not send it there. A server that moved and proves the same certificate keeps the session. **The session saved by an earlier version is not read: log in once more** (`eh3d-watch login`). The application on the watch keeps its session as before.
- **Shared server client:** one try has one time limit and an answer cut short is an error.

## [0.0.5] - Watch: waiting-operator view and server discovery

### Added

- **Wear OS: a job that waits for the operator has its own screen (simulator and test server only, not tried on a watch):** the list says what it waits for (tool change, spindle start, confirmation to go on, to switch on or to take the tool down), marks the machine and counts how many wait. It is a notice only: no order can be asked for that job, nothing is answered from the watch and "pause all" sends it nothing and says so. The command line says the same (`status`, `hold`, `stop-all`).
- **Wear OS: "Find the server" in the set-up (not tried on a watch or a real network):** with the fingerprint or the `eh3d-pin:` text of pairing written, the watch looks on the local network (and at the host the text names, if it names one) and offers only the addresses that prove the pin. Only TLS handshakes are made: nothing of the person or of the station is sent.
- **Wear OS: the machines are looked at again while the application is in front, if chosen (not tried on a watch):** off (the value it starts with), every 15, 30 or 60 seconds under Options. It only reads, stops when the application is not in front and runs only on the list of machines.

### Changed

- **A job that waits for the operator is no longer shown as held (changes behaviour):** before, the question of a tool change or of the spindle was shown as "held", `hold` said it was held already and "pause all" counted it as paused already. Now it is told as waiting, `hold` sends nothing and says to go to the machine, and "pause all" lists it first as waiting. A job paused by the operator is still shown as held.

### Fixed

- **`scenarios` and `settings` with a surplus argument are a wrong use (fix, changes behaviour):** they ignored it and ended with 0; they now say so and end with 2.

## [0.0.4] - Finds a server that announces HTTPS (not tried on a watch)

- The third-party notices list every dependency of this version again.

### Fixed

- **A server found on the local network that announces HTTPS is tried at the address and port it announces (tried against doubles only, not on a watch or a real server):** before, its `https://` address was not understood and the port of the settings was used. An older server that announces `host:port` is tried with the port of the settings, as before. The certificate has to be the pinned one in both cases. The CI builds against the commit of EH3D-COMMON that reads the announcement.

## [0.0.3] - Wear OS application: machine status and pause requests from the watch (not tried on a watch)

### Added

- **An application for Wear OS (built and opened on an emulator by the CI, not tried on a real watch or against a real server).** It runs the same Rust logic as the command line: the state of the machines, a soft pause of one job and "pause all", both off until switched on and always confirmed on the screen; no order starts, resumes, moves, heats or fires anything. The watch is set up with the address of the server, the certificate fingerprint (or the `eh3d-pin:` text of pairing) and the key of a station of the application `watch`; the set-up and the session are sealed with the keystore of the watch and the password is not kept. The application is in the eight languages. The CI builds a debug APK and an unsigned release APK.
- **The pin can be given as `eh3d-pin:<base64>` (the public key of a certificate):** a TLS handshake that sends no request finds the certificate that has that key, which is then pinned by its fingerprint. A key of an authority of the chain counts only for a certificate it really signed.

### Changed

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

### Added

- **The watch can talk to EH3D-SERVER directly (tried against a server of the tests only, not on a watch or a real server).** With `transport = server` it connects over HTTPS to a certificate pinned by its fingerprint, with the client of EH3D-COMMON. The watch is a station of the application `watch`: its key goes with the login of the person (`login`, `logout`), only the session is kept, a key registered for another application is refused, a dropped link is tried again and, with `server_mdns = on`, a server that moved is looked for (`discover`) and used only if it proves the pinned certificate. The hold and "pause all" keep their switches and confirmations, and no request starts, resumes or moves anything. The simulator stays the default; the error `EH3D-WATCH-005` is retired and `EH3D-WATCH-006` (no session) is new. Building now needs EH3D-COMMON beside this repository.

## [0.0.2] - Stop-all from the watch only asks for pauses, never an emergency stop (not tried on a watch)

### Added

- The manifest of the project gives it the role `ui`, the one the updater of the suite accepts for a client. It no longer carries an empty list of dependencies.
- **"Pause all", against the simulator only:** `eh3d-watch stop-all --yes` asks the server to pause the job of every machine, one request for each, with the pause the server offers: the machines of the fleet, the jobs of the work queue and a Bambu printer whose settings take the order. **It is not an emergency stop and does not replace the stop button of the machine.** It never cancels a job and never asks for a stop, an emergency stop or a latch. A machine with no pause (a watched printer, a pick-and-place node, a Bambu printer that takes no order) is sent nothing and is shown as such. It is off unless the settings say `software_stop_enabled = 1` and it always needs `--yes`; no setting removes the confirmation. The answer is shown machine by machine, the ones that are not confirmed first and each line starting with the outcome; a job is only shown as paused when the server says so, a list that cannot be read is told, and the command ends with 1 unless every machine is paused or has no job. A paused machine may keep its spindle turning or its heaters on, and the screen says it. Every new sentence is in the eight languages, the simulator gains the scenarios `stop_partial` and `bambu` and the errors `EH3D-WATCH-013` and `EH3D-WATCH-014` are new. The pause needs a login that may operate. Nothing was tried on a watch, on a real server or on a machine.

## [0.0.1] - First version: a minimal app against a simulator of the server

### Added

- **The common structure of the suite:** the shared repository checks in `tools/` with a CI workflow that runs them, the README layout of the suite in the eight languages, a banner, the Architecture and Repository Structure pictures, contribution, support and conduct documents, and the issue and pull request templates. The security policy now describes the code that exists.

- A project manifest (`eh3d.project.json`) and the version row of the eight READMEs in the form the release tools read.

- **The minimal app, against a simulator of the server only:** a Rust library and a command line (`eh3d-watch status`, `hold`, `scenarios`, `settings`) that read the fleet of the server (`GET /api/v1/fleet`) with limits and show one short line for each machine (its name, what it is doing, how far its job is and whether it is held), in the eight languages. The identifiers of the machines and jobs are checked to be safe before they go into an address, a damaged answer is an error with a stable code (`EH3D-WATCH-001` to `-020`) and the exit codes follow the convention of the suite (0 done, 1 a failure of the work, 2 a wrong use). The simulator plays idle, busy, waiting, held, no link, no login, a login that may only look, a job that cannot be held and an answer that is not JSON. 54 tests; nothing was tried on a watch, on a real server or on a machine, and the settings accept only the simulator.
- **A soft hold of a job:** `eh3d-watch hold MACHINE --yes` asks the server to pause the active job of one machine (`POST /api/v1/jobs/{id}/pause`) and nothing else: it never sends the stop of a machine or an emergency stop, it says that it was asked and that it is not an emergency stop, and it shows a refusal of the server as a refusal. It is off unless the settings say `soft_hold_enabled = 1` and it asks for a confirmation unless they say `confirm_required = 0`.
- **Every tuned value is in `watch.default.cfg`** (width of the screen, limits of what is read, the two switches of the hold, the source of the answers and the scenario of the simulator); a key that is not known or a value out of its range is refused with its line, and a test keeps the file equal to the defaults of the code.
- **The documents of the project:** `docs/SCOPE.md`, `docs/REQUIREMENTS.md` (15 requirements, 12 implemented and 3 blocked, each with the test that shows it), `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`, checked by `tests/reqs.rs`, and a workflow that runs the format, the lints and the tests on Linux and Windows.

### Changed

- The README in the eight languages tells what the app does and does not do (status table, scope, safety note and links to the documents) instead of saying that nothing is written.

- The README says that the first version will be a minimal app that runs only against a simulator of the server, not against a real server or machine.

- The README now starts with the name and e-mail of the author.

- **First files of the repository (documentation only, no code yet):** README in eight languages that says what is planned and that nothing runs today, GPL-3.0 licence, security policy and this changelog.
