# EH3D-WATCH: scope

Status: **early code**. EH3D-WATCH is a small library and command line that show the state of the machines of the workshop and can ask a server to hold a job or to stop every machine by software, against a simulator of the server only. It has been tried on a computer with data made by its own tests; no watch, no real server and no machine is involved. This page says what it is for, what it will not do and where it sits among the other programs of the suite.

## Purpose

The wrist screen of the workshop, deliberately small: look at the machines without taking out the phone, and, in a pinch, ask for a soft hold of a job or a stop of every machine by software. It is the companion of the phone applications and talks to the server in the same way they do.

## What it does

* Reads the answer of the server about the fleet (the same one the phone applications read) within a size limit and shows a line for each machine: its name, what it is doing, how far its job is and whether the job is held.
* Asks the server to hold a job: the `pause` of the active job of one machine, and nothing else. It is off unless the settings switch it on (`soft_hold_enabled = 1`) and it asks for a confirmation of the person every time unless the settings say otherwise.
* Asks the server to stop every machine by software (`stop-all`). **It is a stop by software, not a hardware emergency stop.** It is off unless the settings switch it on (`software_stop_enabled = 1`), it always asks for a confirmation, and it shows how each machine ended, the unconfirmed ones first.
* Tells a refusal of the server, a failed link and an answer that cannot be read apart, in the language of the person (English, Spanish, German, French, Italian, Japanese, Chinese and European Portuguese).
* Keeps every tuned value (the width of the screen, the limits of what it reads, the hold switches) in a settings file with the safe value as the default.
* Runs against a simulator of the server that plays the situations a watch meets: idle, busy, waiting, held, no link, no login, a login that may only look, a job that cannot be held and an answer that is not JSON.

## What it will not do

* It is never an emergency stop. A hold is a request: the machine may keep moving until the end of the hole or the path, and the sentence says so. After a stop it says that a machine is stopped only when the server answers so for that machine; a failed stop says that it may not have arrived.
* It does not release a machine that a stop left latched: an administrator does that on the server.
* It does not connect to a real server or to a real machine in this version: the settings accept only the simulator as the source of the answers.
* It does not keep a login, a token or a password anywhere.
* It is not an application for a watch yet: no Wear OS or watchOS code exists, and nothing was shown on a watch.
* It does not claim that anything was proven on a real server or machine: the evidence of every capability is `simulator` or `host-test`.

## Where it sits

* **It reads:** an answer of the server (in this version, the one of the simulator) and a settings file.
* **It writes:** text to the standard output and to the standard error; it writes no file.
* **It is read by:** nothing reads it.
* **It depends on:** nothing of the suite at build time; at run time, later, EH3D-SERVER, whose `GET /api/v1/fleet`, `POST /api/v1/jobs/{id}/pause` and `POST /api/v1/stop-all` it follows.

## What it never decides

The limits, the interlocks and the emergency stop of every machine belong to the machine and to the person at it. A stop or a hold sent from a watch depends on the network and on the server, and may arrive late or never: it is not a safety system and does not replace the physical stop. Nothing here starts a job, moves an axis or changes a setting of a machine.

The requirements of the program, with the state of each and the test that shows it, are in `REQUIREMENTS.md`; the state in a paragraph is in `STATUS.md`.
