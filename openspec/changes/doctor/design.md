# Design

## Context

See proposal.md for the reason, and `explore.md` and `clarify.md` for the decisions of the owner. These facts of the code shape the approach:

- `mu_core::journal::migrate` has `state`, which reads the format from the SQLite header with no lock, and `run`, which needs the lock of the journal file. The server calls `run` at each open. A file of a later format, or a file that is not a journal, stops the start.
- The file of the pictures, `images.db`, uses `rusqlite_migration` too. It is a cache: the server replaces a damaged file or a file of a later format.
- A configuration file has no format number. `serde(deny_unknown_fields)` refuses a field of an old form, and the error names the file and the field. A bad world file or a bad `server.toml` stops the start, and a bad client layer is skipped with a notice.
- `crates/mu-server/src/write.rs` already edits TOML text with `toml_edit` and keeps comments. Its `read_whole` and `write_whole` read and write a file by the rules of links, modes and atomic renames that the spec config-store states.
- Outside `clients/`, the snapshot of the directory keeps only a name that ends in `.toml`. Under `clients/`, it keeps every file, and the store gives a notice for each file that is no layer (`kept` in `crates/mu-core/src/world/snapshot.rs`). So today a copy beside a client layer is a bad layer.
- `write_new` of `write.rs` writes a new file with the mode of its temporary file, 0600, and takes no mode.
- `mu-cli` links `mu-server`, and the verb `mu server` runs the server code in the process of `mu`. `Store::open` loads a directory and writes nothing, but it stops at the first bad world file. `WorldLoad::of` gives every error of the world files, `ClientPart::new(..).notices()` gives the notice of each client layer, and `server_config::check` in `crates/mu-cli/src/server_config.rs` checks `server.toml` for a start and for each reload.
- `ConfigArgs` and `JournalArgs` of `mu-cli` read `MU_CONFIG`, `MU_JOURNAL_KIND` and `MU_JOURNAL_FILE` through the `env` of clap, so a value of a variable looks like a flag to the code that reads them. The tests of `mu-cli` set `MU_JOURNAL_KIND` to `memory`.
- `GetServerStatus` gives the journal of a server, and `ListWorlds` gives its configuration directory.

## Goals / Non-Goals

**Goals:**

- One place for the migrations of the configuration, which #543 fills with its first step and its tests.
- The same runner in the server and in the verb, so a run with a server and a run with none give the same files.
- A failed run leaves the directory as it was, and a successful run can be put back by a command.

**Non-Goals:**

- A version key in a configuration file.
- A change of the journal migration or of its spec.
- A check that needs the network, a secret store or a terminal.

## Decisions

### D1: Two verbs and their flags

`mu doctor` and `mu migrate` are two new verbs of `crates/mu-cli/src/lib.rs`, in the new files `doctor_verb.rs` and `migrate_verb.rs`. Both take `--server`, `--config` and `--journal-file`. `mu doctor` takes `--fix`. `mu migrate` takes `--apply` and `--restore`.

`--apply` is the only flag that writes. `--restore` with no `--apply` lists the files that a restore can put back. The owner chose a dry run as the default in round 1 and the same rule for the restore in Q2.

Alternative: `mu config migrate` and `mu journal migrate`. The owner chose one verb for every kind.

### D2: The files that the verbs look at

Both verbs first call `GetServerStatus` and `ListWorlds` on the socket, with the `connect_wait` of the URL. They never start a server (Q1).

- When a server answers, the journal is the `journal` of the status, and the configuration directory is the `config_dir` of `ListWorlds`. A server with no `config_dir` has no directory, and the line of `configuration` is `ok` with `none`. The verb compares only a value that came from the command line, which it reads with `ArgMatches::value_source` of clap. A value of `MU_CONFIG`, `MU_JOURNAL_KIND` or `MU_JOURNAL_FILE` is ignored. If `--config` or `--journal-file` resolves to another path, the verb exits with status 2 and names both paths (Q3). A memory journal is `ok` and has nothing to migrate.
- When nothing answers, the verbs resolve the paths as `mu server` does, with `ConfigArgs` and `JournalArgs`: `--config`, `MU_CONFIG`, then the defaults, and `--journal-kind` and `--journal-file` with their variables, then the default file. The kind `memory` gives no file to check. The code of that resolution is the code of `mu server`, not a copy.
- When something listens and does not answer, the `server` line is a `problem`, and the verbs go on with the flags, as with no server. `mu migrate --apply` then refuses a configuration migration, because it cannot tell whether a server holds the files.

The paths compare after each symbolic link is resolved, as `config_dir` is.

### D3: The checks of mu doctor and the report

Each check gives a list of findings. A finding has a check name, a level (`ok`, `note` or `problem`) and a text. The verb prints `<check>: <level>: <text>` for each finding, in the order `journal`, `pictures`, `configuration`, `socket`, `server`. Each text passes through the filter of control characters of `mu server status`, because a path can hold one.

| Check | ok | note | problem |
|---|---|---|---|
| `journal` | current, missing, memory | | older format, with `mu migrate --apply`. Later format, or not a journal, with no command |
| `pictures` | current, missing | older, later, not a database: the server replaces or moves it | never |
| `configuration` | each file loads, or no directory | | each bad file with the reason of the server; an old form with its step and `mu migrate --apply` |
| `socket` | missing, or private | | another owner, or access for the group or for others. The text holds the mode, and `mu doctor --fix` for a directory of the user |
| `server` | same build | no server runs | another build (`mu server restart`), a listener that does not answer |

The exit status is 0 for a report with no `problem`, 1 for a report with one, and 2 for a usage error, through the parser of clap.

The check `configuration` builds a `DirSnapshot` of the directory and runs the three checks of a reload, so a bad file hides no other: `WorldLoad::of` for each error of the world files, `ClientPart::new(..).notices()` for the client layers, and `server_config::check` for `server.toml`. It does not call `Store::open`, which stops at the first bad world. Each error and each notice is one `problem`. The text of each finding is the text of the server, so D9 gives the old form in both places at once. The check also makes the plan of D7 with no write, and gives one `problem` for each file of the plan that no error already names. So an old form that still loads is reported too.

The check `pictures` reads the header of `images.db` with a new function `state` in `crates/mu-server/src/images/store.rs`. The read of the SQLite header (the magic, `user_version` at byte 60 and `application_id` at byte 68) moves out of `journal::migrate::state` into one function of `mu-core`, `sqlite_header`, and both `state` functions call it. The path is the one of `crates/mu-cli/src/journal.rs`. With a server, the path is the same, because the server takes it from the same environment. A server with another `XDG_CACHE_HOME` is under "Not covered".

The check `socket` calls `checked_dir` of `crates/mu-cli/src/socket.rs` with no change of the directory. A missing directory is `ok`. The check `server` uses the build compare of `mu server status`: the compare moves out of `Running::lines` of `crates/mu-cli/src/server_control.rs` into a function `build_of`, which both verbs call, and the doctor uses `filter` of that file for each text.

### D4: The fix mode of mu doctor

`mu doctor --fix` runs the checks, then the fixes, then the checks again, and prints only the second report, after one line for each fix that ran. The fixes are:

1. The migrations, by the code of `mu migrate --apply` (D5 to D8).
2. The mode 0700 on a socket directory that the user owns and that gives access to the group or to others.

A fix that fails prints its error, and the next fix still runs. The exit status comes from the second report.

### D5: The journal in mu migrate

`mu migrate` lists a journal of the state `Pending` with its two formats. `--apply` takes the lock of the journal file, as the server does at the open, and calls `journal::migrate::run`. So the checks, the copy `<file>.format-<n>`, the rename and the line of the server are the ones of the spec journal-migration. If the lock is held, the verb names the file and the lock and exits with status 1. A server that answers holds a current journal, so the verb has nothing to do for it.

### D6: The list of configuration steps

A new module `crates/mu-server/src/migrate.rs` holds the type `Step` and the constant `STEPS`, the list that the build ships. This change ships `STEPS` empty.

A `Step` has:

- `name`: lower case letters, digits and `-`. It names the copy and each line of output. A step that a release shipped keeps its name.
- `kind`: the kind of file that it reads: a world layer, `server.toml`, a client layer, or a layout file. The kinds follow the layout of the directory that `crates/mu-core/src/world/dir.rs` and the store define.
- `find`: a function from a `toml_edit::DocumentMut` to a bool, true for a file in the old form.
- `apply`: a function that edits the `DocumentMut` in place.
- `sample`: the text of a file in the old form, which the test of the step migrates.

A function `check_names` refuses a list with a name that is empty, a name outside the rule, or a name that comes twice. The unit test `the_names_of_the_steps` runs it on a bad list, which it must refuse, and on `STEPS`, so the step of #543 meets it.

A test helper `same_text_twice` runs each step of a list on each old file of its test twice, each time on a fresh `DocumentMut`, and compares the texts. The tests of the runner call it on the test steps, and a unit test calls it on `STEPS`, so the helper runs on real input before the first step ships.

The runner takes the list as an argument. The server host takes it from its builder, as it takes its other parts, and `mu server` gives `STEPS`. So the tests of the store and of the service run the runner and the server with a list of test steps, such as `echo-mode`, and the binary always runs the list of the build.

The steps run in the order of the list. For one file, each step after the first reads the text that the step before it gave.

Alternative: a library that versions a serde struct, such as `version-migrate`. It needs a version key in the file and drops the comments. The owner chose `toml_edit` and a list of the project in round 1 (explore C4).

### D7: A run of the migration

The runner first makes a plan with no write: for each `.toml` file of the snapshot whose kind a step names, the steps whose `find` is true, and the bytes that the file has. A step never reads a file of another kind. A dry run prints the plan.

A run with the apply then takes each file of the plan in the order of the paths:

1. Read the bytes with `read_whole`. If they differ from the bytes of the plan, fail.
2. Run each step of the file on a `DocumentMut`, and keep the text after each step.
3. Check the last text with the check of a load for its kind of file. A text that does not load fails the run.
4. For each step, write the text before it to `<file>.before-<step>` with a new function `write_copy` of `write.rs`. It writes as `write_new` does, with `persist_noclobber`, but sets the mode of the file on the temporary file before the rename, because `write_new` leaves 0600. If the copy exists with the same bytes, keep it, and do not count it as a copy of this run. If it exists with other bytes, fail and name it.
5. Read the file again, compare its bytes with the bytes of step 1, and write the new text with `write_whole`. So a link stays a link, and the mode stays.

The runner keeps an undo list: each file with its old bytes, and each copy that this run made. A copy that existed before the run is not on the list, so the undo keeps it. On a failure, it writes back each file in the reverse order and removes each copy of the run. The error names the file of the failure and the reason. If the undo itself fails at a file, the error names that file and its copy too, so the player can put it back by hand.

Each change of the run passes `write.rs`, so the rules of the spec config-store for links, modes and atomic renames hold for a migration too.

### D8: The restore

`--restore` reads the directory itself, because the snapshot leaves the copies out (D14). It looks for each file `<file>.before-<step>` whose step is in the list and whose `<file>` is a file of the configuration. For one file, it takes the copies in the reverse order of the list. The restore puts a copy back only if the step, run on the copy, gives the present bytes of the file. The restore then writes the copy with `write_whole`, and the next copy is compared with the new present bytes.

A file that fails the compare is named and left, and the exit status is 1. A copy of a step that is not in the list is ignored. The restore keeps the copies, as mu never deletes a copy of a successful run.

The compare needs `apply` to give the same text for the same input. Invariant I3 holds it.

### D9: The text of an old form in the store

The store gives the reason of a bad file today. For a bad file, the store now also runs `find` of each step of its list on the text of the file, through one function `old_forms` of `crates/mu-server/src/migrate.rs`. If one matches, the notice or the error ends with `old form, step <name>: run mu migrate --apply`. A bad file that no step matches keeps its text of today. The store never runs `apply`.

The error of `server.toml` does not come from the store. It comes from `server_config::check` in `crates/mu-cli/src/server_config.rs`, at a start and through the `ServerCheck` of each reload. That function takes the list of steps too and calls `old_forms` on a bad `server.toml`, so an old `server.toml` names its step at a start as well.

### D10: The API call

`portal.proto` gets the call `MigrateConfig`:

| Message | Fields |
|---|---|
| `MigrateConfigRequest` | `bool restore = 1` |
| `MigrateConfigResponse` | `repeated MigratedFile files = 1`, and `repeated Notice refused = 2`, each file that a restore leaves with its reason |
| `MigratedFile` | `string path = 1`, the path in the directory, `repeated string steps = 2` and `repeated string copies = 3` |

The call always writes. A dry run with a server reads the files in the process of the verb, because it writes nothing. The server runs D7 or D8 under the write lock of the store, then reloads as `ReloadConfig` does. If the caller goes away, the call still finishes its files and the reload, as other write calls do. A failure gives `failed_precondition` with the text of D7, which names the file.

The call needs the scope `owner` in the table of #296. Its row: `MigrateConfig | owner | writes configuration files`.

When nothing answers on the socket, `mu migrate --apply` runs the same runner in its own process, on the snapshot of the directory, with `STEPS`. The compare of step 5 of D7 refuses a file that a server on another socket changed in between.

### D11: Telemetry

The new call gets the span `mu.v1.PortalService/MigrateConfig` of each call. Each run of the runner with the apply makes one span `config.migration`, with the attributes `mu.config.migration.files`, the count of the files, and `mu.config.migration.restore`, a bool. It holds no path and no step name, as `journal.migration` holds no path. A run that fails sets the status `ERROR`. The verbs export no telemetry, as no verb of `mu` other than `mu server` does. `mu doctor` gets no span: it writes nothing and runs once.

### D12: The documents

- The contributing page `stored-data.md` states the exception for TOML files, the list `STEPS`, how to add a step and what a step must give: its name, its kind of file, its `find`, its `apply`, and a test of its own with an old file.
- The decision page `configuration-ownership.md` gets a part on a migration: who writes, the copy, the undo and the restore.
- The page `telemetry.md` gets the span `config.migration`.
- A new guide page `guides/doctor.md` describes the two verbs, their output and their exit status.

### D13: What #543 gets from this change

#543 adds the first step. It gets from this change:

- The place: one `Step` at the end of `STEPS` in `crates/mu-server/src/migrate.rs`, with the kind "layout file".
- The rules of D6 and D7: a name that never changes, a `find` on the content, an `apply` that gives the same text for the same input, and a new text that passes the check of a layout file.
- The text of D9, so the notice of a layout file with `all_worlds` names the step and `mu migrate --apply` with no work of #543.
- The tests that a step needs: one test of the step in `crates/mu-server/tests/config_migration.rs`, and one test of the built binary that runs `mu migrate --apply` on a layout file with `all_worlds = true`.

This change does not decide what the step does with `all_worlds = false`. #543 decides it. Its draft proposal says the same as this change about the verbs, so it needs no edit from this change.

### D14: A copy is no file of the configuration

The snapshot leaves out each file whose name has the form `<name>.before-<step>`, with a step name by the rule of D6, at any depth. The change is in `kept` of `crates/mu-core/src/world/snapshot.rs`. So a copy beside a client layer gives no notice, a reload with copies exits 0, and no other reader of the snapshot sees a copy. A file outside `clients/` with that name was already left out, because its name does not end in `.toml`.

## Risks / Trade-offs

- [Rule emdksk4pxe asks for an OSS migration library, and the steps of TOML files are code of the project] → The owner chose the exception. `toml_edit` does each edit, and the runner is small. D12 writes the exception into the rule page.
- [A step finds an old form by content alone, and a later change can need a form that content cannot show] → That change then adds a version key in its own design. No step of this change needs one.
- [Two servers on one directory, or an editor, change a file during a run] → Step 5 of D7 compares the bytes before the write. A change in the short time between the compare and the rename is lost, as with `SaveLayout`.
- [A comment that holds the old field, such as `# all_worlds = true`, stays] → A comment does not load, so the file is good. The step works on keys, not on text.
- [Copies pile up in the directory] → The player deletes them. mu never deletes a copy of a successful run, so a restore stays possible.
- [The undo of a failed run fails too, for example on a full disk] → The error names each file that is not back and its copy.

## Requirement map

| Requirement | Decision |
|---|---|
| mu doctor prints one line for each check | D3 |
| The exit status of mu doctor | D3, D4 |
| mu doctor changes nothing | D3 |
| mu doctor starts no server | D2 |
| The check of the journal reports its migration state | D3, D5 |
| The check of the pictures file reports and asks nothing | D3 |
| The check of the configuration reports each bad file and each old form | D3, D9 |
| The check of the socket directory | D3 |
| The check of the server | D3 |
| mu doctor checks the files of a running server | D2 |
| mu doctor --fix runs each fix that it can | D4 |
| mu migrate lists and writes nothing | D1, D7 |
| mu migrate --apply runs each pending migration | D1, D5, D7 |
| mu migrate starts no server and uses the files of a running server | D2 |
| The journal of a running server needs no migration by the verb | D5 |
| A step of the configuration finds an old form by the content of a file | D6 |
| A step keeps the comments and the layout of a file | D6, D7 |
| A migration of a file keeps a copy of the old file | D7, D14 |
| A migration never replaces a copy | D7 |
| A migration checks each new file before it writes it | D7 |
| A failed run puts back each file that it changed | D7 |
| A migration writes a file only if nobody changed it | D7 |
| mu migrate --restore puts back a migrated file | D8 |
| A running server runs the migration of its configuration | D10 |
| The release list of steps | D6 |
| One binary with verbs | D1 |
| An old form names the migration | D9 |
| The server never migrates a configuration file by itself | D9 |

## Reuse

- `crates/mu-cli/src/doctor_verb.rs` (new) follows `crates/mu-cli/src/server_control.rs`, the verb `mu server status`, for the call of the status, the build compare and the filter of control characters.
- `crates/mu-cli/src/migrate_verb.rs` (new) follows `crates/mu-cli/src/journal_verb.rs` and `crates/mu-cli/src/config_verb.rs` for a verb that calls the server.
- `crates/mu-cli/src/lib.rs` gets the two verbs in its list.
- `crates/mu-server/src/migrate.rs` (new) follows `crates/mu-core/src/journal/migrate.rs`: one ordered list, a plan, a copy beside the file, one rename per file.
- The edits of a step use `toml_edit`, as `crates/mu-server/src/write.rs` does in `edit_field` and `move_key`.
- The reads and the writes use `read_whole`, `write_whole` and `write_new` of `crates/mu-server/src/write.rs`. The copy uses `write_copy` (new) beside them.
- The call `MigrateConfig` follows `ReloadConfig` and `SaveLayout` in `crates/mu-server/src/service.rs` and `crates/mu-proto/proto/mu/v1/portal.proto`.
- The text of an old form joins the notices of `crates/mu-server/src/store.rs`.
- The check of the configuration uses `WorldLoad::of` of `crates/mu-core/src/world/dir.rs`, `ClientPart` of `crates/mu-server/src/store.rs`, `server_config::check` of `crates/mu-cli/src/server_config.rs` and `DirSnapshot` of `crates/mu-core/src/world/snapshot.rs`, as the reload of the store does.
- The state of the pictures file and of the journal share `sqlite_header` (new) in `crates/mu-core`, moved out of `state` of `crates/mu-core/src/journal/migrate.rs`.
- The check `server` and `mu server status` share `build_of` (new) and `filter` of `crates/mu-cli/src/server_control.rs`.
- The copies leave the snapshot through `kept` of `crates/mu-core/src/world/snapshot.rs`.
- The check of the socket uses `checked_dir` of `crates/mu-cli/src/socket.rs`.
- The list of steps reaches the server through `HostBuilder` of `crates/mu-server/src/host.rs`.
- The test of the verb list is `crates/mu-cli/tests/cli.rs`.

## Invariants

- I1: `mu doctor` with no `--fix` and `mu migrate` with no `--apply` write no file and change no mode. Enforced: `crates/mu-cli/src/doctor_verb.rs` and `crates/mu-cli/src/migrate_verb.rs`. Test: `doctor_changes_nothing` in `crates/mu-cli/tests/doctor.rs`, and `a_pending_journal_migration` in `crates/mu-cli/tests/migrate.rs`.
- I2: After a run of the migration that fails, each file of the directory holds the bytes that it held before the run, and no copy of the run is left. Enforced: `crates/mu-server/src/migrate.rs`. Test: `a_failed_run_puts_back_each_file` and `a_failed_run_keeps_an_earlier_copy` in `crates/mu-server/tests/config_migration.rs`.
- I3: A step gives the same text for the same input text, so a restore can compare. Enforced: review of each step, and `crates/mu-server/src/migrate.rs` runs `apply` on a fresh `DocumentMut` each time. Test: `each_step_gives_the_same_text_twice` in `crates/mu-server/tests/config_migration.rs`, which runs the helper `same_text_twice` on the test steps, and `the_steps_give_the_same_text_twice` in `crates/mu-server/src/migrate.rs`, which runs it on `STEPS`.
- I4: The server never runs `apply` outside the call `MigrateConfig`. Enforced: `crates/mu-server/src/store.rs` calls only `find`. Test: `a_start_keeps_the_old_file` in `crates/mu-server/tests/config_migration.rs`.
- I5: A migration never replaces a copy with other bytes. Enforced: `crates/mu-server/src/migrate.rs` through `write_new`. Test: `a_copy_of_other_bytes_stops_the_run` in `crates/mu-server/tests/config_migration.rs`.
- I6: The names of the steps of the build are unique and well formed. Enforced: `crates/mu-server/src/migrate.rs`. Test: `the_names_of_the_steps` in `crates/mu-server/src/migrate.rs`, on a bad list and on `STEPS`.
- I7: A copy `<file>.before-<step>` is no file of the configuration. Enforced: `kept` of `crates/mu-core/src/world/snapshot.rs`. Test: `a_copy_is_no_file_of_the_configuration` in `crates/mu-core/src/world/snapshot.rs`, and `a_reload_after_a_migration` in `crates/mu-cli/tests/config_store.rs`.
- I8: A step reads only files of its kind. Enforced: the plan of `crates/mu-server/src/migrate.rs`. Test: `a_file_of_another_kind` in `crates/mu-server/tests/config_migration.rs`.
- I9: With a server, only a flag on the command line is compared, and the same path through a link is the same path. Enforced: `crates/mu-cli/src/doctor_verb.rs` and `crates/mu-cli/src/migrate_verb.rs` through `value_source`. Test: `the_directory_of_the_server`, `a_flag_that_names_another_directory` and `a_flag_that_names_the_same_directory` in `crates/mu-cli/tests/doctor.rs`.

## Not covered

- No step ships in this change, so no test runs a configuration step through the built binary. The tests of the store and of the service run the runner with test steps. #543 adds the binary tests of its step.
- A server with another `XDG_CACHE_HOME` than the verb: the check `pictures` reads the file of the environment of the verb. The status of the server does not give that path.
- A change of a file by an editor in the short time between the compare and the rename of D7. The same gap exists for `SaveLayout`, and the decision page names it.
- A restore after `mu world rename` moved a file: the copy stays beside the old path, and the restore does not find it.
- A restore of a journal migration. The copy `<file>.format-<n>` stays, and no verb puts it back, because no downgrade is supported.
- A run of `mu migrate --apply` while a listener on the socket does not answer: the verb refuses the configuration migration, because it cannot tell whether a server holds the files.
- The scope check itself: #296 adds the layer that checks a scope. This change only names the scope of its call.
