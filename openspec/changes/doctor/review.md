---
verdict: approve
phase: plan
reviewed_at: 2026-12-20T14:15:35+00:00
head: 8f0e8a378024c4bf861c9bb139be666e6225ffcc
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | b1105b23c9c077035a89c2d8bfb027b434b1ae3f | e9539b529691880ecf2249db408cda935b25d5229d60234fd09ea78438ff4d84 | b44ea7a993d9 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | 8f0e8a378024c4bf861c9bb139be666e6225ffcc | 500b8c86d5df53b6bf67284c42250f284ecb9a8ad199752262380bf267b323d9 | c917b0c00769 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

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
| openspec/changes/doctor/design.md | 194c2684b9f228dc6febd0c74c88822926995f81 |  |
| openspec/changes/doctor/explore.md | 6b21f3744ce52be3bce426062e28c3e8e9903464 |  |
| openspec/changes/doctor/proposal.md | 37f66aa89611dae2455967d36326bbbff70147f5 |  |
| openspec/changes/doctor/specs/cli-entrypoint/spec.md | 56a5d8267e7a2b7d7a477037f04f87a7267781b2 |  |
| openspec/changes/doctor/specs/config-store/spec.md | 31f0cf8b7dadbd6331aa328c9abf25a8066fa61b |  |
| openspec/changes/doctor/specs/data-migration/spec.md | a3cda5d788aaf13a365cf8575db2ae25307f70fe |  |
| openspec/changes/doctor/specs/installation-doctor/spec.md | fbf5100b47e1224c8c2db3643a072d8b5bafce27 |  |
| openspec/changes/doctor/tasks.md | sha256:f3f0b882faaa6ef7fa5d6aa7bd728ae92bcc347711dbb886ad46fd23a7ea82b2 |  |
