# Proposal

## Why

From 0.1.0, a new build of mu opens the stored data of each older build, so each change to a stored format ships a migration. When the server opens the journal, the journal already moves by itself. A configuration file in an old form does not: mu refuses it with an error that names the file and the field, and the player edits it by hand. The change output-worlds (#543) removes the layout field `all_worlds` and needs the first migration of a configuration file, so it waits for this change. No verb today reports what is wrong with an installation.

The change is tracked by issue #256, in Phase 2. It blocks #543.

## What Changes

- A new verb `mu doctor` runs four checks and prints one line for each: the migration state of each kind of stored data, the load of the configuration directory, the socket directory, and the server on the socket. It changes nothing.
- `mu doctor --fix` runs each fix that it can. In this change these are the run of the pending migrations, as `mu migrate --apply` does, and the mode 0700 on a socket directory of the user that gives access to others.
- A new verb `mu migrate` lists each pending migration of each kind of stored data and changes nothing. `mu migrate --apply` runs them. `mu migrate --restore` lists each configuration file that it can put back from its copy, and `mu migrate --restore --apply` puts them back.
- The server gets an ordered list of named migration steps for the configuration files. A step finds an old form by the content of a file, such as a field, and edits the text with `toml_edit`, so comments and the hand layout of the file stay. No configuration file gets a version key. This change ships the list with no step. #543 adds the first one.
- A migration of the configuration runs one file at a time. It keeps the old bytes beside each file as `<file>.before-<step>`. If one file fails, the run puts back each file that it changed, so the directory is as before the run.
- When a server answers on the socket, `mu migrate --apply` asks it through a new API call, and the server writes the files and reloads. When no server answers, the verb runs the same code of the store in its own process.
- The journal still moves by itself at the open. `mu doctor` reports its format. If no server holds the journal, `mu migrate --apply` moves it.
- An error or a notice of the server for a file in an old form names the step and the command `mu migrate --apply`.
- The verb list of `cli-entrypoint` gets `doctor` and `migrate`. It also gets `journal`. The spec left that verb out.

What you notice:

- The exit status of `mu doctor` is 0 for no problem, 1 for a problem, and 2 for a usage error. With `--fix`, the status is 1 for a problem that stays after the fix.
- `mu doctor` and `mu migrate` never start a server. If a server answers, they look at the configuration directory and the journal file of that server. With no server, they take `--config` and `--journal-file`, then the environment and the defaults. A flag that names another directory or file than the running server uses is a usage error.
- A server that does not run is no problem for `mu doctor`. A server that runs another build than `mu` is one.
- `mu migrate` with no flag writes nothing and prints `nothing written`, with the command that writes. Its exit status is 0, also for a pending migration.
- The exit status of `mu migrate --apply` is 0 if every pending migration ran or none was pending. It is 1 if one failed or was refused.
- A migration of a configuration file leaves a copy `<file>.before-<step>` beside the file. mu never deletes it. The server ignores it, because its name does not end in `.toml`.
- A copy that exists with other bytes is never replaced. The run stops, names the copy, and changes nothing.
- `mu migrate --restore --apply` puts a file back only while the file still holds what the migration wrote. A file that you edited after the migration is refused and named.
- A start of the server keeps its rules: an old form in a world file or in `server.toml` stops the start, and an old form in a client layer, such as a layout file, skips that layer. The message now names `mu migrate --apply`.
- The server never changes a configuration file by itself.
- The new API call needs the scope `owner` in the table of #296. Today only the private Unix socket reaches the server, and it gives that scope.
- Untested: no step exists in this change, so no test runs a real configuration step through the built binary. Unit tests of the store run the runner with a list of test steps. #543 adds the binary tests of its step.

Differs from the convention of the field:

- The rule of the project asks for an existing open-source migration library. The libraries that exist for configuration files rebuild a file from a struct: they need a version key in the file and they drop its comments. So the steps for TOML files are code of the project, and `toml_edit` does each edit. The SQLite files keep `rusqlite_migration`. The owner chose this exception.
- A tool such as `brew doctor` only reports. Here the fix mode is part of the same verb, and a separate verb runs the migrations too.
- A migration tool usually writes at each call. `mu migrate` with no flag is a dry run, and `--apply` writes.

Not in this change:

- The migration of `all_worlds`, and the decision on `all_worlds = false`. #543 holds both.
- The checks of the `env:` secrets, of the terminal and of the game hosts. Follow-up issues hold them.
- A migration verb for each kind of stored data, such as `mu config migrate`.
- A downgrade, and a restore of a journal migration. The copy `<file>.format-<n>` of the journal stays, as today.
- A migration of `images.db` by the verb. The file is a cache, and the server replaces it. `mu doctor` reports its state only.
- The scope layer of #296. This change only names the scope of its call.
- A check of a line that the player sent.

## Capabilities

### New Capabilities

- `installation-doctor`: the verb `mu doctor`, its checks, its report, its exit status and its fix mode.
- `data-migration`: the verb `mu migrate`, the list of configuration steps, the copies, the undo of a failed run, the restore, the API call, and the run of a journal migration by the verb.

### Modified Capabilities

- `cli-entrypoint`: the list of verbs holds `doctor`, `journal` and `migrate`.
- `config-store`: the error of a world file or `server.toml` in an old form, and the notice of a client layer in an old form, name the step and `mu migrate --apply`.

## Impact

- `crates/mu-cli`: the verbs `doctor` and `migrate`, and the verb list.
- `crates/mu-server`: the list of configuration steps and their runner, the copies, the restore, the new call in the service, and the text of an old form in the store.
- `crates/mu-core`: no change of `journal::migrate`. The verbs call `state` and `run`.
- `crates/mu-proto`: one new call and its messages in `portal.proto`.
- Docs: the contributing page of stored data, the decision page of configuration ownership, the telemetry page, and a guide for the two verbs.
- No new dependency. `toml_edit` is in the workspace already.
