# EH3D-WATCH: requirements

This register is the single source of the state of each capability: `STATUS.md` and the README files cite it and never state a state that it does not. A state is one of `planned`, `prototype`, `implemented` and `validated`. `validated` means that a person has run the capability on a real machine and saw it work; nothing here is validated.

The register has 21 requirements: 18 implemented, 0 prototype, 3 planned and 0 validated. By progress: 18 done, 0 partial, 0 pending and 3 blocked. High coverage is not proof of correctness, so each row says how it is checked: the test that names it, and what it shows.

## How to read the register

* **ID:** `WATC-NNN`, never reused and never renumbered; a new capability takes the next number.
* **State:** `implemented` is code that is complete and tested on a computer, `prototype` is part of the capability, `planned` is not written.
* **Progress:** `done`, `partial`, `pending` (can be written without hardware) or `blocked` (waits for hardware or for another program of the suite).
* **Evidence:** `simulator` when the test runs against the simulator of the server, `host-test` when it checks a reader or a screen-less piece, `none` when nothing is written yet.
* **Test:** the acceptance criterion: `file::name` is the test `name` of `tests/file.rs` (`src/file::name` is a test inside `src/file.rs`), which must exist. For a capability that is not written the cell says `planned:` and the name of the test that will show it; the day that test exists, the row must say more than planned.
* **Limits:** what is not done or not proven; a row that is `partial` or `blocked` always says it.

The check is `tests/reqs.rs`: it reads this table, finds each test and fails when a state, a test or a count does not agree.

## The watch

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| WATC-001 | Show the state of every machine in one short line each. | implemented | done | simulator | `src/watch::the_screen_shows_each_machine_in_one_short_line` | - |
| WATC-002 | Read the answer of the fleet with limits; a damaged one is an error and never a guess. | implemented | done | host-test | `src/fleet::damaged_answers_are_errors_and_never_a_guess` | - |
| WATC-003 | Refuse an identifier that could leave the address of a request. | implemented | done | host-test | `src/fleet::an_identifier_that_could_leave_an_address_is_refused` | - |
| WATC-004 | The soft hold is off by default and nothing is sent while it is off. | implemented | done | simulator | `src/watch::the_hold_is_off_by_default_and_nothing_is_sent` | - |
| WATC-005 | The soft hold asks for a confirmation when the settings say so. | implemented | done | simulator | `src/watch::the_hold_needs_a_confirmation_when_the_settings_ask_for_it` | - |
| WATC-006 | A hold sends only the pause of the job of that machine, never a stop. | implemented | done | simulator | `src/watch::a_hold_sends_the_pause_of_the_job_of_that_machine_and_nothing_else` | - |
| WATC-007 | A refusal of the server is shown as a refusal and never as a hold. | implemented | done | simulator | `src/watch::what_the_server_refuses_is_shown_as_a_refusal_and_never_as_a_hold` | - |
| WATC-008 | A failed link, a refusal and an unreadable answer are told apart. | implemented | done | simulator | `src/watch::the_failures_of_the_link_and_the_server_are_told_apart` | - |
| WATC-009 | Every sentence of the screen has a text in each of the eight languages. | implemented | done | host-test | `src/lang::every_sentence_has_a_text_in_each_of_the_eight_languages` | - |
| WATC-010 | Every tuned value is in a settings file, with the safe value as the default. | implemented | done | host-test | `src/config::the_file_of_the_default_settings_is_the_default` | - |
| WATC-011 | The command line ends with 0, 1 or 2 by the convention of the suite. | implemented | done | simulator | `src/cli::a_wrong_use_ends_with_2` | - |
| WATC-012 | Only the simulator of the server can be used in this version. | implemented | done | host-test | `src/config::a_real_server_is_not_available_in_this_version` | - |
| WATC-013 | The app runs on a watch. | planned | blocked | none | `planned:hardware::the_app_runs_on_a_watch` | No Wear OS or watchOS code exists and the platform is not chosen; it needs a watch and a person who looks at it. |
| WATC-014 | The watch talks to a real server with its own login. | planned | blocked | none | `planned:server::the_watch_talks_to_a_real_server` | Needs a way to keep a login on a watch that nobody has decided, and a server that is tested with it. |
| WATC-015 | A held job stops at the end of its hole or path on a real machine. | planned | blocked | none | `planned:machine::a_held_job_stops_at_the_end_of_the_hole` | Needs a real machine; the hold was only played against the simulator. |
| WATC-016 | "Pause all" is off by default and nothing is sent while it is off. | implemented | done | simulator | `src/watch::the_stop_is_off_by_default_and_nothing_is_sent` | - |
| WATC-017 | "Pause all" always needs a confirmation, and no setting removes it. | implemented | done | simulator | `src/watch::the_stop_always_needs_a_confirmation` | - |
| WATC-018 | "Pause all" shows how each machine ended, the unconfirmed ones first, and never calls one of them paused. | implemented | done | simulator | `src/watch::what_is_not_confirmed_comes_first_and_is_never_called_stopped` | - |
| WATC-019 | A "pause all" that fails says that it may not have arrived. | implemented | done | simulator | `src/watch::a_failed_pause_of_everything_says_that_it_may_not_have_arrived` | - |
| WATC-020 | "Pause all" asks only for pauses, never a stop, an emergency stop or a cancel. | implemented | done | simulator | `src/watch::no_scenario_ever_asks_for_a_stop_or_a_cancel` | - |
| WATC-021 | A list of machines that cannot be read is told and does not hold the others back. | implemented | done | simulator | `src/watch::a_list_that_cannot_be_read_does_not_hold_the_others_back_and_is_told` | - |
