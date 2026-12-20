---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-20T13:34:17+00:00
head: b1105b23c9c077035a89c2d8bfb027b434b1ae3f
round: 1
next_id: 19
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| `mu` gets a verb `doctor` that finds what is wrong with an installation | goal | mu doctor prints one line for each check; The exit status of mu doctor; mu doctor changes nothing; mu doctor starts no server; The check of the journal reports its migration state; The check of the pictures file reports and asks nothing; The check of the configuration reports each bad file and each old form; The check of the socket directory; The check of the server; mu doctor checks the files of a running server; One binary with verbs |
| and fixes what it can | goal | mu doctor --fix runs each fix that it can; The exit status of mu doctor |
| and one or more verbs that run the migrations of stored data | goal | mu migrate lists and writes nothing; mu migrate --apply runs each pending migration; mu migrate starts no server and uses the files of a running server; The journal of a running server needs no migration by the verb; A step of the configuration finds an old form by the content of a file; A step keeps the comments and the layout of a file; A migration of a file keeps a copy of the old file; A migration never replaces a copy; A migration checks each new file before it writes it; A failed run puts back each file that it changed; A migration writes a file only if nobody changed it; mu migrate --restore puts back a migrated file; A running server runs the migration of its configuration; The release list of steps; One binary with verbs |
| A new verb `mu doctor` runs four checks and prints one line for each: the migration state of each kind of stored data, the load of the configuration directory, the socket directory, and the server on the socket. It changes nothing. | what-changes | mu doctor prints one line for each check; The exit status of mu doctor; mu doctor changes nothing; mu doctor starts no server; The check of the journal reports its migration state; The check of the pictures file reports and asks nothing; The check of the configuration reports each bad file and each old form; The check of the socket directory; The check of the server; mu doctor checks the files of a running server |
| `mu doctor --fix` runs each fix that it can. In this change these are the run of the pending migrations, as `mu migrate --apply` does, and the mode 0700 on a socket directory of the user that gives access to others. | what-changes | mu doctor --fix runs each fix that it can |
| A new verb `mu migrate` lists each pending migration of each kind of stored data and changes nothing. `mu migrate --apply` runs them. `mu migrate --restore` lists each configuration file that it can put back from its copy, and `mu migrate --restore --apply` puts them back. | what-changes | mu migrate lists and writes nothing; mu migrate --apply runs each pending migration; mu migrate starts no server and uses the files of a running server; mu migrate --restore puts back a migrated file |
| The server gets an ordered list of named migration steps for the configuration files. A step finds an old form by the content of a file, such as a field, and edits the text with `toml_edit`, so comments and the hand layout of the file stay. No configuration file gets a version key. This change ships the list with no step. #543 adds the first one. | what-changes | A step of the configuration finds an old form by the content of a file; A step keeps the comments and the layout of a file; The release list of steps |
| A migration of the configuration runs one file at a time. It keeps the old bytes beside each file as `<file>.before-<step>`. If one file fails, the run puts back each file that it changed, so the directory is as before the run. | what-changes | A migration of a file keeps a copy of the old file; A migration never replaces a copy; A migration checks each new file before it writes it; A failed run puts back each file that it changed; A migration writes a file only if nobody changed it |
| When a server answers on the socket, `mu migrate --apply` asks it through a new API call, and the server writes the files and reloads. When no server answers, the verb runs the same code of the store in its own process. | what-changes | A running server runs the migration of its configuration; mu migrate starts no server and uses the files of a running server |
| The journal still moves by itself at the open. `mu doctor` reports its format. If no server holds the journal, `mu migrate --apply` moves it. | what-changes | The check of the journal reports its migration state; mu migrate --apply runs each pending migration; The journal of a running server needs no migration by the verb |
| An error or a notice of the server for a file in an old form names the step and the command `mu migrate --apply`. | what-changes | An old form names the migration; The server never migrates a configuration file by itself |
| The verb list of `cli-entrypoint` gets `doctor` and `migrate`. It also gets `journal`. The spec left that verb out. | what-changes | One binary with verbs |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | Under clients/ the store counts every file, so a copy such as clients/global.toml.before-echo-mode is a bad layer with a notice, and mu config reload exits 1. No decision changes that, and the design's fact that other names are ignored is false for clients/. | specs/data-migration/spec.md > Scenario: A reload after a migration — "**THEN** stderr holds neither copy, and the exit status is 0" | Add a decision that the client part of the store skips a name `<layer>.toml.before-<step>` under clients/, add a MODIFIED config-store requirement for it, and a task with a test of a copy under clients/layouts and clients/devices. |  | severity? should-fix 0.67 | unmet-requirement |
| R-2 | plan-approach,plan-edges | blocker | in-change | pap-2: A file with no write right is still replaced by write_whole: it writes a temporary file in the directory and renames it over the file. So the second file of the scenario migrates, and the run does not fail.; ped-1: A read-only file does not make write_whole fail, because it renames a new file over it, so the planned failure at the second file never happens. | specs/data-migration/spec.md > Scenario: A failure at the second file — "`<dir>/clients/devices/laptop.toml` holds `echo_mode = "show"` and has no right to write for the user" | pap-2: Take the write right from the directory `clients/devices` in the GIVEN and in task 1.2, so the write of the copy fails there, or name another failure that D7 meets.; ped-1: Make the directory clients/devices mode 0500 with the probe of read_only in crates/mu-cli/tests/world_edit.rs, in the scenario and in task 1.2. |  |  | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | D2 reuses the resolution code of mu server, whose clap field merges MU_CONFIG into --config (and MU_JOURNAL_FILE into --journal-file). With MU_CONFIG set to another directory the verb sees a named directory unlike the server's and exits 2. | specs/installation-doctor/spec.md > Scenario: The directory of the server — "with `MU_CONFIG` set to the empty directory `<dir>/other`" | State in D2 that the compare takes only a value whose source is the command line (clap ValueSource), and that a variable is ignored while a server answers. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | D3 runs Store::open, which stops at the first world error before it reads the client layers and never runs the check of server.toml. So two bad world files give one line, a bad world hides each bad client layer, and a bad server.toml gives none. | specs/installation-doctor/spec.md > Requirement: The check of the configuration reports each bad file and each old form — "It SHALL print one `problem` line for each bad file, with the path of the file and the reason that the server gives." | Make D3 collect the notices as reload_from does (WorldLoad errors, the check of server.toml, then ClientPart notices) through a public function of the store, and add a scenario with two bad files. |  | severity? should-fix 0.64 | wrong-behaviour |
| R-5 | plan-approach | should-fix | in-change | D9 puts the old-form text into the store, but at a start the error of server.toml comes from server_config::check in mu-cli, outside the store. So an old server.toml stops the start with no step and no mu migrate --apply. | specs/config-store/spec.md > Requirement: An old form names the migration — "an old world file or `server.toml` stops the start, and an old client layer is skipped." | Name in D9 the start check of `crates/mu-cli/src/server_config.rs` too, give it the list of steps, and add a test of an old server.toml at start. |  |  | wrong-behaviour |
| R-6 | plan-approach | should-fix | in-change | D7 writes the copy with write_new and the mode of the file, but write_new takes no mode and leaves the mode of its temporary file, 0600. The copy of a 0640 file gets 0600. | specs/data-migration/spec.md > Scenario: The copy of a migrated file — "**THEN** `<dir>/clients/global.toml.before-echo-mode` holds `echo_mode = "hide"` and has the mode 0640" | Say in D7 that write_new gets a mode argument and sets it on the temporary file before persist_noclobber, and name the change in task 1.2. |  |  | unmet-requirement |
| R-7 | plan-edges | should-fix | in-change | The requirement makes a memory journal ok, and no planned test runs mu doctor against a server whose status gives the journal `memory`. | specs/installation-doctor/spec.md > Requirement: The check of the journal reports its migration state — "A current file or a missing one SHALL be `ok`, and a memory journal SHALL be `ok`." | Add a_memory_journal to crates/mu-cli/tests/doctor.rs: a server under the test environment (memory journal) serves <dir>/s.sock; assert the journal line holds ok and memory, not a path. |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | The snapshot keeps every file under clients/, and the store marks a non-layer file bad, so a copy of a client layer gives a notice; no task changes that. | specs/data-migration/spec.md > Requirement: A migration of a file keeps a copy of the old file — "The server SHALL count no such copy as a file of the configuration." | Add to task 2.1 the rule that the store (or the snapshot) skips `<name>.toml.before-<step>` under clients/, so a_reload_after_a_migration of task 2.3 and the doctor check stay free of a copy; correct the fact in design.md Context. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | No test runs a failed run with an equal copy that existed before it, so an undo that removes that copy too passes every planned test. | specs/data-migration/spec.md > Requirement: A failed run puts back each file that it changed — "The directory SHALL then hold the bytes that it held before the run." | Add to crates/mu-server/tests/config_migration.rs a test a_failed_run_keeps_an_earlier_copy: an equal clients/global.toml.before-echo-mode exists, the second file fails; assert the copy still exists with its bytes. |  |  | false-test |
| R-10 | plan-edges | should-fix | in-change | The test of I6 reads STEPS, which this change ships empty, so it passes with no name check at all and never sees a bad name. | design.md > Invariants — "Test: `the_names_of_the_steps` in `crates/mu-server/src/migrate.rs`." | Put the check in a function over a list of names and have the_names_of_the_steps also assert that it refuses a duplicate pair, `Echo`, an empty name, `a.b` and `a/b`, and takes `echo-mode`; keep the call on STEPS. |  |  | false-test |
| R-11 | plan-edges | should-fix | in-change | The test of I3 runs each step of STEPS, which is empty here, so it passes without any run of apply; the test steps never pass through it. | design.md > Invariants — "which runs each step of `STEPS` on the old files of its own test" | Make the check a helper over a list of steps and old files, and call it in crates/mu-server/tests/config_migration.rs on echo-mode and echo-show with the old files of their tests, beside the call on STEPS. |  |  | false-test |
| R-12 | plan-edges | should-fix | in-change | Only the unequal side of the path compare is tested; the same directory given through a link or an unresolved path, which must not exit 2, has no test. | design.md > D2: The files that the verbs look at — "The paths compare after each symbolic link is resolved, as `config_dir` is." | Add a_flag_that_names_the_same_directory to crates/mu-cli/tests/doctor.rs (--config through a link to the server's directory; on macOS the /var temp path is one already) and the same for --journal-file in crates/mu-cli/tests/migrate.rs; assert the status is not 2. |  |  | false-test |
| R-13 | plan-edges | should-fix | in-change | D2 resolves the journal with no MU_JOURNAL_KIND, which every verb test sets to memory; a test with no --journal-file reaches the default journal of the developer, and --fix can migrate it. | specs/installation-doctor/spec.md > Requirement: mu doctor checks the files of a running server — "WHERE no server answers, it SHALL take `--config`, then `--journal-file`, then the environment and the defaults, as `mu " | State in D2 how the verbs read MU_JOURNAL_KIND (memory gives ok, and a --journal-file flag wins or is refused), and make each test with --journal-file remove MU_JOURNAL_KIND; assert in a_fix_of_an_open_socket_directory that no default journal is touched. |  |  | wrong-behaviour |
| R-14 | plan-edges | should-fix | in-change | No test puts an old form in a file of another kind than the step names, so a runner that ignores the kind of a step passes every planned test. | specs/data-migration/spec.md > Requirement: A step of the configuration finds an old form by the content of a file — "A step SHALL name the kind of file that it reads" | Add a_file_of_another_kind to crates/mu-server/tests/config_migration.rs: echo-mode (client layer) and clients/layouts/mine.toml or characters/alpha/aria.toml holding echo_mode; assert its bytes stay and no copy exists. |  |  | unmet-requirement |
| R-15 | plan-edges | should-fix | in-change | The call MigrateConfig with restore = true, the path of --restore --apply with a server, has no test; task 2.2 tests only the apply. | design.md > D10: The API call — "`MigrateConfigRequest` \| `bool restore = 1`" | Add a_restore_through_the_server to crates/mu-server/tests/config_migration.rs: migrate through the call, call again with restore = true; assert the reply lists clients/global.toml and the file holds echo_mode = "hide" again. |  |  | unmet-requirement |
| R-16 | plan-fit | should-fix | in-change | The new images::store::state re-writes the SQLite header read of journal::migrate::state (magic, user_version at 60, application_id at 68) for a second file kind. | design.md > D3: The checks of mu doctor and the report — "with a new function `state` in `crates/mu-server/src/images/store.rs`, in the shape of `journal::migrate::state`" | Name in D3 a shared header reader in mu-core (file path to application_id and user_version) that journal::migrate::state and the pictures state both call, each adding only its own format and application id. |  | severity? suggestion 0.66 | drift |
| R-17 | plan-fit | should-fix | in-change | The build compare and control-character filter that D3 says doctor 'uses' are inline in the private Running::lines of server_control.rs, so a new doctor_verb.rs can only copy them unless the design extracts them. | design.md > D3: The checks of mu doctor and the report — "The check `server` uses the build compare of `mu server status`." | Add to D3 or the Reuse row a step that extracts the build compare (same, different, unknown) into a function that both status and doctor call. |  | severity? suggestion 0.68 | drift |
| R-18 | plan-approach | suggestion | in-change | Task 4.3 names the test help_lists_the_verbs, but the test at head is help_lists_verbs. | tasks.md > 4. The verb mu doctor — "Change the expected list of `help_lists_the_verbs` in `crates/mu-cli/tests/cli.rs` to the ten verbs" | Write `help_lists_verbs` in task 4.3. |  | severity? should-fix 0.65 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | b1105b23c9c077035a89c2d8bfb027b434b1ae3f | e9539b529691880ecf2249db408cda935b25d5229d60234fd09ea78438ff4d84 | b44ea7a993d9 | changes-requested | 18 | 0 | 0 | 0 |  |

## Judge

judge: 36 questions, 0.002 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The intent map takes the nine top-level items of What Changes. The bullets under 'What you notice' were read as detail of those items; 'Differs' and 'Not in this change' are not asks.
- plan-approach: D7 step 3 needs the check of a load for a server.toml step, which lives in mu-cli and cannot be called from mu-server/src/migrate.rs without injection; no step of this change targets server.toml, so no finding.
- plan-approach: ListWorlds sets no config_dir for a server with no directory; D2 does not say what the verbs check then.
- plan-edges: I1: mu doctor without --fix and mu migrate without --apply write nothing \| enforced at doctor_verb.rs, migrate_verb.rs \| boundary test doctor_changes_nothing; the named migrate_lists_and_writes_nothing is in no task (a_pending_journal_migration covers its THEN).
- plan-edges: I2: a failed run leaves the directory as before \| enforced at migrate.rs undo list \| boundary test a_failed_run_puts_back_each_file, whose fault does not fault (ped-1) and which lacks an earlier copy (ped-3).
- plan-edges: I3: apply gives the same text for the same input \| enforced at review of each step \| boundary test each_step_gives_the_same_text_twice, vacuous on empty STEPS (ped-5).
- plan-edges: I4: the server never runs apply outside MigrateConfig \| enforced at store.rs calls only find \| boundary test a_start_keeps_the_old_file.
- plan-edges: I5: a copy of other bytes is never replaced \| enforced at write_new (persist_noclobber) \| boundary tests a_copy_of_other_bytes_stops_the_run and an_equal_copy_lets_the_run_go_on, both sides.
- plan-edges: I6: step names unique and well formed \| enforced at a test over STEPS only \| boundary test the_names_of_the_steps, vacuous (ped-4).
- plan-edges: I7: a copy is no file of the configuration \| enforced at none under clients/ (ped-2); outside clients/ at snapshot.rs:328 \| boundary test a_reload_after_a_migration.
- plan-edges: I8: a flag that names another path than the server is exit 2, the same path is not \| enforced at D2 compare after link resolution \| boundary test only the unequal side (ped-6).
- plan-edges: I9: a step reads only files of its kind \| enforced at the runner (D6 files) \| boundary test none (ped-8).
- plan-edges: I10: restore puts a copy back only if apply(copy) equals the present bytes \| enforced at D8 \| boundary tests a_file_edited_after_the_migration, a_restore_of_two_steps.
- plan-edges: Past the cap of 10, not written as findings: property-candidate for the round trip migrate then restore gives the old bytes, and for a file no step matches stays byte-equal, with proptest as in crates/mu-server/tests/store.rs:388.
- plan-edges: Past the cap: no test of a missing configuration directory (spec: ok) or a missing socket directory (checked_dir gives NotFound, which the check must map to ok); no test of a group-only socket mode such as 0750.
- plan-edges: Past the cap, unlisted-edge: a server whose ListWorlds sets no config_dir; an old form that still loads gets no notice under D9, so doctor would not report it; a copy of a step not in the list (D8 ignores it) has no test.
- plan-edges: No enforcement point of this change exists as a script, so no probe ran; findings rest on reads of write.rs, snapshot.rs, store.rs, journal.rs and tests/support/mod.rs.
- plan-fit: Other Reuse rows (write.rs helpers, checked_dir, Store::open, journal state and run, ReloadConfig pattern) point at fitting code.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Scenario: A reload after a migration"],"**THEN** stderr holds neither copy, and the exit status is 0"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? should-fix 0.67 | Under clients/ the store counts every file, so a copy such as clients/global.toml.before-echo-mode is a bad layer with a notice, and mu config reload exits 1. No decision changes that, and the design's fact that other names are ignored is false for clients/. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Scenario: A failure at the second file"],"`<dir>/clients/devices/laptop.toml` holds `echo_mode = \\"show\\"` and has no right to write for the user"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | pap-2: A file with no write right is still replaced by write_whole: it writes a temporary file in the directory and renames it over the file. So the second file of the scenario migrates, and the run does not fail.; ped-1: A read-only file does not make write_whole fail, because it renames a new file over it, so the planned failure at the second file never happens. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/installation-doctor/spec.md","Scenario: The directory of the server"],"with `MU_CONFIG` set to the empty directory `<dir>/other`"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | D2 reuses the resolution code of mu server, whose clap field merges MU_CONFIG into --config (and MU_JOURNAL_FILE into --journal-file). With MU_CONFIG set to another directory the verb sees a named directory unlike the server's and exits 2. |
| R-4 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/installation-doctor/spec.md","Requirement: The check of the configuration reports each bad file and each old form"],"It SHALL print one `problem` line for each bad file, with the path of the file and the reason that the server gives."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? should-fix 0.64 | D3 runs Store::open, which stops at the first world error before it reads the client layers and never runs the check of server.toml. So two bad world files give one line, a bad world hides each bad client layer, and a bad server.toml gives none. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/config-store/spec.md","Requirement: An old form names the migration"],"an old world file or `server.toml` stops the start, and an old client layer is skipped."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | D9 puts the old-form text into the store, but at a start the error of server.toml comes from server_config::check in mu-cli, outside the store. So an old server.toml stops the start with no step and no mu migrate --apply. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Scenario: The copy of a migrated file"],"**THEN** `<dir>/clients/global.toml.before-echo-mode` holds `echo_mode = \\"hide\\"` and has the mode 0640"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | D7 writes the copy with write_new and the mode of the file, but write_new takes no mode and leaves the mode of its temporary file, 0600. The copy of a 0640 file gets 0600. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/installation-doctor/spec.md","Requirement: The check of the journal reports its migration state"],"A current file or a missing one SHALL be `ok`, and a memory journal SHALL be `ok`."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The requirement makes a memory journal ok, and no planned test runs mu doctor against a server whose status gives the journal `memory`. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Requirement: A migration of a file keeps a copy of the old file"],"The server SHALL count no such copy as a file of the configuration."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The snapshot keeps every file under clients/, and the store marks a non-layer file bad, so a copy of a client layer gives a notice; no task changes that. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/data-migration/spec.md","Requirement: A failed run puts back each file that it changed"],"The directory SHALL then hold the bytes that it held before the run."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | No test runs a failed run with an equal copy that existed before it, so an undo that removes that copy too passes every planned test. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"Test: `the_names_of_the_steps` in `crates/mu-server/src/migrate.rs`."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The test of I6 reads STEPS, which this change ships empty, so it passes with no name check at all and never sees a bad name. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"which runs each step of `STEPS` on the old files of its own test"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The test of I3 runs each step of STEPS, which is empty here, so it passes without any run of apply; the test steps never pass through it. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The files that the verbs look at"],"The paths compare after each symbolic link is resolved, as `config_dir` is."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | Only the unequal side of the path compare is tested; the same directory given through a link or an unresolved path, which must not exit 2, has no test. |
| R-13 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/installation-doctor/spec.md","Requirement: mu doctor checks the files of a running server"],"WHERE no server answers, it SHALL take `--config`, then `--journal-file`, then the environment and the defaults, as `mu server` does."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | D2 resolves the journal with no MU_JOURNAL_KIND, which every verb test sets to memory; a test with no --journal-file reaches the default journal of the developer, and --fix can migrate it. |
| R-14 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Requirement: A step of the configuration finds an old form by the content of a file"],"A step SHALL name the kind of file that it reads"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | No test puts an old form in a file of another kind than the step names, so a runner that ignores the kind of a step passes every planned test. |
| R-15 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D10: The API call"],"`MigrateConfigRequest` \| `bool restore = 1`"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The call MigrateConfig with restore = true, the path of --restore --apply with a server, has no test; task 2.2 tests only the apply. |
| R-16 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The checks of mu doctor and the report"],"with a new function `state` in `crates/mu-server/src/images/store.rs`, in the shape of `journal::migrate::state`"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? suggestion 0.66 | The new images::store::state re-writes the SQLite header read of journal::migrate::state (magic, user_version at 60, application_id at 68) for a second file kind. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The checks of mu doctor and the report"],"The check `server` uses the build compare of `mu server status`."] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? suggestion 0.68 | The build compare and control-character filter that D3 says doctor 'uses' are inline in the private Running::lines of server_control.rs, so a new doctor_verb.rs can only copy them unless the design extracts them. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","4. The verb mu doctor"],"Change the expected list of `help_lists_the_verbs` in `crates/mu-cli/tests/cli.rs` to the ten verbs"] | fixed | a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? should-fix 0.65 | Task 4.3 names the test help_lists_the_verbs, but the test at head is help_lists_verbs. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/doctor/.openspec.yaml | 8f4116dd8cb9234ff7f841a74c21125299386b86 |  |
| openspec/changes/doctor/clarify.md | 33ef1b2c68bdaa708636d70830caf43739ac8145 |  |
| openspec/changes/doctor/design.md | 98fa0d148476018acd8cfc5fd7b247e8ebad0fab |  |
| openspec/changes/doctor/explore.md | 6b21f3744ce52be3bce426062e28c3e8e9903464 |  |
| openspec/changes/doctor/proposal.md | 37f66aa89611dae2455967d36326bbbff70147f5 |  |
| openspec/changes/doctor/specs/cli-entrypoint/spec.md | 56a5d8267e7a2b7d7a477037f04f87a7267781b2 |  |
| openspec/changes/doctor/specs/config-store/spec.md | 3b909b0c1b233e879d49626b090daff0bc8b8a9f |  |
| openspec/changes/doctor/specs/data-migration/spec.md | 2a58569ae5f6a308500b1ef00c3983b3d78afe39 |  |
| openspec/changes/doctor/specs/installation-doctor/spec.md | 8e2630b37176b06e5d30bebcfc9b89a0316e2c43 |  |
| openspec/changes/doctor/tasks.md | sha256:181f6fb034e239420be4004e1012a50a0d964645cb333ee5e8404e6f5be7e0c7 |  |
