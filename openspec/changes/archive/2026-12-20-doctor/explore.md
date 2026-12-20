---
name: doctor
mode: full
status: adopted
recall: done
---
# Exploration: doctor

## Problem

Question: What must `mu doctor` and the migration verb do, so that a player finds and fixes what is wrong with an installation, and so that a new build takes the stored data of an older one?

Why: From 0.1.0 each format change of stored data ships a migration (rule emdksk4pxe). The journal moves by itself at the open, but a configuration file in an old form is refused with an error, and the player must edit it by hand. #543 removes `all_worlds` and needs the first migration of a configuration file. No verb reports a fault of an installation.

If nothing is done: #543 cannot ship, because it would break each layout file with `all_worlds` with no migration. A player finds a fault only from an error at start or a notice.

- K1: `mu doctor` finds problems and fixes them, and the fixes include migrations (owner, issue #256 comment of 2026-12-12).
- K2: `mu doctor` reports the migration state of each kind of stored data, and its fix mode runs the pending migrations (owner, 2026-12-14, engram fgywxcwj4j).
- K3: The migrations also have their own verb or verbs, with no `doctor` (owner, 2026-12-14).
- K4: Each change to a stored format ships a migration through an existing OSS migration library, and no downgrade (rule emdksk4pxe).
- K5: This change does not write the `all_worlds` migration. It gives the place and the rules for it (owner brief).
- K6: Only the server writes the configuration files (page contributing/stored-data, decision configuration-ownership).
- K7: No sent line is treated as a possible password (engram zvtgrwe9b3).

## Parts

- The verb `mu doctor`: its checks, its report and its exit status.
- The fix mode of `mu doctor`.
- The migration verb: one place that runs each pending migration of each kind of stored data.
- The registry of configuration migrations: how an old form is found, where a migration is listed, what it keeps of the old file.
- What a start of the server does with a configuration file in an old form.
- The place of a fix in the API, if any, for the scopes of #296.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The server moves a journal file of format 1 or 2 to format 3 at the open, with no flag; it checks the old chain, writes `<file>.new`, keeps `<file>.format-<n>` (0600) and renames last. | openspec/specs/journal-migration/spec.md |
| F2 | `mu_core::journal::migrate::state` reads the format from the SQLite header with no lock; `run` needs the `FileLock` of the journal. States: Missing, Current, Pending, TooNew, NotAJournal. | crates/mu-core/src/journal/migrate.rs:123-206 |
| F3 | The journal and `images.db` use `rusqlite_migration`; `images.db` is a cache that the server replaces when it is bad or of a later format. | crates/mu-server/src/images/store.rs:1-50; docs/src/content/docs/contributing/stored-data.md |
| F4 | A configuration file has no format number. A field of an old form is refused by `serde(deny_unknown_fields)`, so the error names the file and the field. | crates/mu-config/src/layout/table.rs:27; crates/mu-config/src/layer.rs:72 |
| F5 | A bad world file or a bad `server.toml` stops the start of the server; a bad client layer, a layout file included, is skipped with one notice. | docs/src/content/docs/decisions/configuration-ownership.md (A bad client layer) |
| F6 | The server already edits TOML text with `toml_edit` and keeps comments: `edit_field`, `move_key`, `has_field`; writes are atomic and keep links and modes. | crates/mu-server/src/write.rs:27-320; openspec/specs/config-store/spec.md (A write checks first) |
| F7 | Only a file whose name ends in `.toml` counts in the configuration directory; any other `.toml` file is a stray-file error. | crates/mu-core/src/world/snapshot.rs:323-328; crates/mu-core/src/world/dir.rs:20-25 |
| F8 | The configuration directory has no lock of its own; the journal file has `<file>.lock`, and the socket has `<socket>.lock`. | crates/mu-core/src/journal/file.rs:715; crates/mu-server/src/serve.rs:60 |
| F9 | `mu server status` reports the process, the configuration directory, the connected worlds and whether the server runs the same build; exit 0, 3 for no server, 1 for no answer. | openspec/specs/server-process/spec.md (mu server status reports the server; Status says if the server runs this build) |
| F10 | The verbs of `mu` are client, config, journal, layout, secret, server, version and world. No `doctor` and no `migrate`. | crates/mu-cli/src/lib.rs:105-120 |
| F11 | #296 will give each API call a scope `read`, `play` or `owner`; it is not started; the Unix socket gives `owner`. | gh issue view 296 |
| F12 | The draft output-worlds says a layout file with `all_worlds` is bad until the migration runs, and that `mu doctor` fix mode and the migration verb change it to `worlds = ["*"]`. #543 also leaves `all_worlds = false` open. | openspec/changes/output-worlds/proposal.md; gh issue view 543 |
| F13 | Layout files are often edited by hand and hold comments; a layout version is the digest of the bytes, so any rewrite gives a new version. | openspec/specs/config-store/spec.md (Each layout has a version) |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The server code that edits configuration can run in the process of a verb with no server, as `mu world list --config` reads the configuration with no server. | C2 needs a running server for each fix, and an old world file blocks the fix. | tested | crates/mu-cli/Cargo.toml links mu-server, and the verb `mu server` runs the server code in the process of `mu`; `mu world list --config <dir>` loads the directory with no server (openspec/specs/world-config/spec.md) | none: a fact of the code, not a decision |
| A2 | A server can start while a configuration file is in an old form. | The verb cannot reach a server for an old world file. | broken | F5: a bad world file stops the start | none: broken, no record |
| A3 | Each old form of a configuration file can be found by its content alone, with no version key. | A step cannot tell an old file from a new one, and a later change needs a version key after all. | accepted | The first step looks for the field `all_worlds` (F12), which the new build refuses (F4). A later step that cannot be found by content needs its own change; the operator chose no version key in C4 | none: the design states it, so it has a home |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which checks does the first `mu doctor` run? | Four: the migration state of each kind of stored data, the configuration directory loads and each world resolves, the socket directory has the right owner and mode, a server on the socket answers and runs the same build. The `env:` secrets, the terminal and the game hosts wait for follow-up issues. | operator | no | yes | yes |
| C2 | What do checks and fixes do while a server runs? | Checks read the files with no lock and no write, and also ask a server that answers. A configuration fix goes through a new API call when a server answers, so the server writes under its write lock and reloads. With no server, the verb runs the same server code in its own process. A journal fix runs only when no server holds the journal lock. | operator | yes | yes | yes |
| C3 | What are the names of the verbs and of the fix mode? | `mu doctor` reports and never writes; `mu doctor --fix` runs each fix it can. `mu migrate` runs every pending migration of every kind, and by default it is a dry run: it prints what it would change. A flag makes it write. Exit status of doctor: 0 no problem, 1 a problem (with `--fix`, one that stays), 2 usage. | operator | yes | yes | yes |
| C4 | Which library runs a migration of a TOML configuration file? | An exception to rule emdksk4pxe for TOML files: `toml_edit` does each edit and keeps comments, and an ordered list of named steps in mu-server runs them. A step finds an old form by its content, so no file gets a version key. SQLite files keep `rusqlite_migration`. | operator | yes | yes | yes |
| C5 | Does the journal still move by itself at the open? | Yes. The spec journal-migration stays. `mu doctor` reports the format of the journal, and `mu migrate --apply` moves it with the same `run` when no server holds the journal. | operator | no | yes | yes |
| C6 | What does a start do with a configuration file in an old form? | The rules stay: an old world file or `server.toml` stops the start, and an old client layer, a layout file included, is skipped with its notice. The error or the notice names the old field and the command `mu migrate --apply`. The server never changes a configuration file by itself. | operator | yes | yes | yes |
| C7 | Who can run a fix through the API? | One new call with the scope `owner`, the scope of the other writes of configuration. Today only the private Unix socket reaches the server. | operator | yes | no | yes |
| C8 | What happens when a migration of the configuration fails in the middle? | One file at a time: edit, check with the check of a load, keep the old bytes as `<file>.before-<step>`, write with one rename. On a failure the run undoes each file that it changed, in the reverse order, so the directory is as it was, and it names the failed file. `mu migrate --restore` puts back each file from its copy, but only while the file still holds what the migration wrote. A copy with other bytes is never replaced. | operator | yes | yes | yes |
| C9 | Is there a dry run? | `mu migrate` with no flag is the dry run: it lists each file and step and changes nothing. `mu doctor` with no `--fix` lists what `--fix` would do. | operator | no | yes | yes |
| C10 | What does this change leave out? | The `all_worlds` migration itself and the decision on `all_worlds = false` (#543); the checks of `env:` secrets, the terminal and the game hosts; a migration verb per kind; a downgrade; a restore of a journal migration (the copy `<file>.format-<n>` stays, as today); any check of a sent line. | agent | no | yes | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C2 | API call when a server answers, in-process otherwise | A1 | crates/mu-server/src/write.rs |
| C2 | Offline only: a fix refuses while a server runs | none | docs/src/content/docs/decisions/configuration-ownership.md |
| C2 | Always through a server, started if needed | A2 | openspec/specs/server-process/spec.md |
| C3 | `mu doctor --fix` and `mu migrate` (dry run by default) | none | crates/mu-cli/src/lib.rs |
| C3 | `mu config migrate` and `mu journal migrate` | none | crates/mu-cli/src/lib.rs |
| C3 | `mu doctor fix` as a subverb | none | crates/mu-cli/src/lib.rs |
| C4 | `toml_edit` and a list of named steps, found by content | A3 | crates/mu-server/src/write.rs |
| C4 | version-migrate with a `format` key in each file | none | https://raw.githubusercontent.com/ynishi/version-migrate/HEAD/README.md |
| C6 | Keep the rules, and name the verb | A3 | docs/src/content/docs/decisions/configuration-ownership.md |
| C6 | The server migrates the configuration at start | none | openspec/specs/journal-migration/spec.md |
| C6 | Any old form stops the start | A3 | docs/src/content/docs/decisions/configuration-ownership.md |
| C7 | Scope `owner` | none | gh issue view 296 |
| C7 | The host alone, through the Unix socket | none | docs/src/content/docs/decisions/pairing.md |
| C8 | File by file with a copy beside, undo on failure, restore command | A3 | openspec/specs/journal-migration/spec.md |
| C8 | All files or none, with a swap at the end | none | crates/mu-server/src/write.rs |
| C8 | No copies | none | crates/mu-server/src/write.rs |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of a migration step, in the copy `<file>.before-<step>` and in the output of `mu migrate` | not supported: a step that a release shipped keeps its name, as a shipped SQLite migration never changes | the copy moves with its file only by hand; `--restore` looks beside the file | a copied directory holds the copies too, and `--restore` works on the copy | not supported: one step name for one change of form | a step that is removed and made again under the same name is refused by a unit test of the list, which needs unique names |
| N2 | The path of a configuration file, in the name of its copy | after a rename of a world (`mu world rename`), the old copy stays beside the old path, and `--restore` does not find it | as N1 | as N1 | not supported | a new file at the path has another content, so `--restore` refuses it |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Versioned migration of a TOML configuration file that keeps comments and hand layout | build | `rust crate versioned config file migration toml schema version upgrade` (developer index); `crates.io serde versioned struct migration obake OR magic_migrate OR version-migrate` | https://crates.io/api/v1/crates/version-migrate ; https://raw.githubusercontent.com/ynishi/version-migrate/HEAD/README.md ; https://raw.githubusercontent.com/doctorn/obake/HEAD/README.md ; https://crates.io/api/v1/crates/magic_migrate ; https://crates.io/api/v1/crates/serde-versioning | version-migrate 0.22.0 (MIT/Apache, Dec 2026), magic_migrate 2.0.0, obake 1.0.5 and serde-versioning each migrate a serde struct: the file needs a version key, and a write goes through serde, so comments and hand layout are lost. None edits TOML text. `toml_edit`, already in the workspace, edits the text and keeps comments, but it is no migration runner. |
| P2 | Pattern of a list of TOML migration steps keyed by a version | borrow | same as P1 | https://yerd.app/developer/crates/yerd-config | One ordered list of steps that each edit the parsed document; a later version is refused. The pattern needs a version key in each file. |
| P3 | SQLite schema migration | adopt | none: in the workspace | https://crates.io/api/v1/crates/rusqlite_migration | The journal and images.db already use `rusqlite_migration`; this change calls the existing functions. |

## Walkthrough

1. The player installs a new build. `mu client` starts a server, which moves the journal at open (C5) and skips the layout `mine`, whose table holds `all_worlds = true`. The notice says: `clients/layouts/mine.toml: the field all_worlds is old. Run mu migrate --apply` (C6).
2. The player runs `mu doctor`. It prints one line for each check with `ok` or `problem`: `journal: format 3, current`, `configuration: clients/layouts/mine.toml has an old form (step all-worlds); mu migrate --apply changes it`, `socket directory: ok`, `server: running, same build`. Exit status 1 (C1, C3).
3. The player runs `mu migrate`. It prints `would change clients/layouts/mine.toml (all-worlds)` and `nothing written; run mu migrate --apply`, exit 0 (C9).
4. The player runs `mu migrate --apply`. A server answers, so the verb calls the server (C2, C7). The server writes `mine.toml`, keeps `mine.toml.before-all-worlds`, reloads, and the verb prints `changed clients/layouts/mine.toml (all-worlds), copy mine.toml.before-all-worlds`.
5. `mu doctor` now prints no problem, exit 0. The comments of `mine.toml` are still there (C4).
6. If step 4 had failed on a second file, the verb prints the file and the reason, undoes `mine.toml`, and exits 1 (C8). `mu migrate --restore` puts each file back from its copy while the file still holds what the migration wrote.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | Two servers serve one configuration directory, and an in-process run with no server on one socket races a server on another socket. | designed-out | Each write compares the bytes of the file right before the rename, as SaveLayout does with its version (openspec/specs/config-store/spec.md, A save names the version), and refuses a changed file |
| R2 | A hand edit of a file between the dry run and `--apply`. | designed-out | `--apply` reads each file again and runs the step on the present text |
| R3 | The edited text keeps a comment that names the old field, such as `# all_worlds = true`. | accepted | A comment does not load; the check of a load decides an old form (F4), so a comment is no problem |
| R4 | The copy `<file>.before-<step>` is counted as a stray file. | designed-out | Only names that end in `.toml` count (F7); a design task makes sure of it under `clients/` too |
| R5 | Rule emdksk4pxe asks for an OSS migration library, and the TOML steps are code of the project. | accepted | The operator chose the exception in C4; the design and the page contributing/stored-data state it |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C2, C4, C8, N1, N2, R1, F8; crates/mu-core/src/world/snapshot.rs | O1 |
| old-data | C5, C6, F1, F3, F5; openspec/specs/journal-migration/spec.md | none |
| evidence | A1, A2, A3 against crates/mu-cli/Cargo.toml and F5; C3 and C8 against the answers of the operator in rounds 1 and 2 | none |
| cells | C1, C5, C7, C9, C10 | none |
| undecided | ## Walkthrough steps 1 to 6, ## Parts, R1 to R5 | none |
| unasked | ## Parts against the question and issue #256 | none |
| prior-art | P1, P2, P3 and their opened sources | none |
| contradiction | K6 against C2; C6 against C2; C8 against the round 2 question text | O1 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C2 | With no server, the verb runs the server code in its own process, so a process that is not the running server writes configuration files, against K6. | accepted | The operator chose C2 in round 1 with this fact in the question; `mu journal restore` sends the backup to the server, so it is no precedent; the verb runs the code of the store, the same code that the server runs, and `mu server` is that process too. The design states that the verb runs the code of the store, not code of its own | yes |

## Not yet specified

- The exact words of each line of `mu doctor` and `mu migrate`: the design writes them.
- Whether "no server runs" counts as a problem for the exit status of `mu doctor`: the design decides; the recommendation is no.
- Whether `mu migrate --restore` is a dry run without `--apply`, as `mu migrate` is: the design decides; the recommendation is yes, for one rule.
