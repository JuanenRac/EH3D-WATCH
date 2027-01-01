# EH3D-WATCH: scope

Status: **early code**. EH3D-WATCH is a small library and command line that show the state of the machines of the workshop and can ask the server to hold a job or to pause the job of every machine. By default it runs against a simulator of the server; it can also talk to EH3D-SERVER over HTTPS, which was tried only against a server made by the tests. There is also an application for Wear OS that runs the same logic; it was built and opened on an emulator only. No real watch, no real EH3D-SERVER and no machine is involved. This page says what it is for, what it will not do and where it sits among the other programs of the suite.

## Purpose

The wrist screen of the workshop, deliberately small: look at the machines without taking out the phone, and, in a pinch, ask for a soft hold of a job or a pause of every job. It is the companion of the phone applications and talks to the server in the same way they do.

## What it does

* Reads the answer of the server about the fleet (the same one the phone applications read) within a size limit and shows a line for each machine: its name, what it is doing, how far its job is and whether the job is held.
* Tells a job that waits for the operator at the machine, and what it waits for (the tool, the spindle, a confirmation). The watch answers no question. The pause of that job can be asked, and "pause all" asks it, so that the machine does not move on when somebody answers; the watch still says to go to the machine.
* Shows the machines of the work queue, the printers and the nodes after those of the fleet, and says when one of those lists could not be read.
* Asks the server to hold a job: the `pause` of the active job of one machine, and nothing else. It is off unless the settings switch it on (`soft_hold_enabled = 1`) and it asks for a confirmation of the person every time unless the settings say otherwise.
* "Pause all" (`stop-all`): asks the server to pause the job of every machine, one request for each, with the pause the server offers for it: `POST /api/v1/jobs/{id}/pause` for the machines of the fleet, `POST /api/v1/work/jobs/{id}/pause` for the jobs of the work queue and `POST /api/v1/work/machines/{id}/bambu/print` (`pause`) for a Bambu printer whose settings take that order. **It is not an emergency stop.** It never cancels a job and never asks for a stop: on a laser the cancel of a job is an emergency stop that latches the machine. A machine with no pause (a watched printer, a pick-and-place node, a Bambu printer that takes no order) is sent nothing and is shown as such. It is off unless the settings switch it on (`software_stop_enabled = 1`), it always asks for a confirmation, and it shows how each machine ended, the unconfirmed ones first.
* Tells a refusal of the server, a failed link and an answer that cannot be read apart, in the language of the person (English, Spanish, German, French, Italian, Japanese, Chinese and European Portuguese).
* Keeps every tuned value (the width of the screen, the limits of what it reads, the hold switches) in a settings file with the safe value as the default.
* Runs, by default, against a simulator of the server that plays the situations a watch meets: idle, busy, waiting, held, no link, no login, a login that may only look, a job that cannot be held, an answer that is not JSON, a pause of everything that not every machine takes and a Bambu printer that takes a pause.
* With `transport = server`, talks to EH3D-SERVER directly: HTTPS only, to a certificate pinned by its fingerprint; the watch is a registered station of the application `watch`; a person logs in and only the session is kept, under the pinned fingerprint, so it is not sent to a server with another certificate; a request that failed on the network is tried again (a `POST` only when nothing was sent); and with `server_mdns = on` a server that cannot be connected to is looked for on the local network and used only if it proves the pinned certificate.
* On a watch (Wear OS 3 or later), the application shows the same machines and asks the same pauses, each off until switched on and confirmed on the screen. The set-up (address, fingerprint or `eh3d-pin:` text, key of a station of the application `watch`) is typed on the watch; the set-up and the session are sealed with the keystore of the watch. "Find the server" looks on the local network and offers only the addresses that prove the pin already written, with TLS handshakes that send nothing. If chosen (off at first), the application looks at the machines again every 15, 30 or 60 seconds while it is in front; that only reads. An `eh3d-pin:` pins a public key: before each request a TLS handshake that sends nothing finds the certificate that has it.

## What it will not do

* It is never an emergency stop and never replaces the stop button. A hold is a request: the machine may keep moving until the end of the hole or the path, and the sentence says so. After "pause all" it says that a job is paused only when the server answers so; a paused machine may keep its spindle turning or its heaters on. A failed pause says that it may not have arrived.
* It does not resume, cancel or start a job, it does not answer the question of a job that waits for the operator, and it does not release a latched machine.
* It never talks to a server without HTTPS and a pinned certificate, and no setting turns the pinning off.
* It never keeps a password. On a computer the session of the server is kept in one file of the user and the key of the station in the settings file; on a watch both are sealed with its keystore. `logout` removes the session.
* There is no watchOS application, and nothing was shown on a real watch.
* It does not claim that anything was proven on a real server or machine: the evidence of every capability is `simulator` or `host-test`.

## Where it sits

* **It reads:** an answer of the server or of the simulator, a settings file, the kept session and, for `login`, a password on the standard input.
* **It writes:** text to the standard output and to the standard error, and the file of the session.
* **It is read by:** nothing reads it.
* **It depends on:** at build time, the crate `eh3d-serverclient` of EH3D-COMMON; at run time, EH3D-SERVER (only when asked), whose `POST /api/v1/auth/login`, `/auth/refresh`, `/auth/logout`, `GET /api/v1/health`, `GET /api/v1/fleet`, `POST /api/v1/jobs/{id}/pause`, `GET /api/v1/work/machines`, `GET /api/v1/work/jobs/{id}`, `POST /api/v1/work/jobs/{id}/pause`, `POST /api/v1/work/machines/{id}/bambu/print`, `GET /api/v1/printers` and `GET /api/v1/pnp/nodes` it follows.

## What it never decides

The limits, the interlocks and the emergency stop of every machine belong to the machine and to the person at it. A pause or a hold sent from a watch depends on the network and on the server, and may arrive late or never: it is not a safety system and does not replace the physical stop. Nothing here starts a job, moves an axis or changes a setting of a machine.

The requirements of the program, with the state of each and the test that shows it, are in `REQUIREMENTS.md`; the state in a paragraph is in `STATUS.md`.
