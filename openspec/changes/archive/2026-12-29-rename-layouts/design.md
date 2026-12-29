# Design

## Context

See `proposal.md` for the reason. `explore.md` holds the choices C1 to C8 and the tests of the assumptions.

- `Store::rename_world` in `crates/mu-server/src/store/rename.rs` holds the lock `reload` for the whole rename. It checks the files on one snapshot of the directory, and then runs its steps. Each finished step puts its undo on a list. The rename in the journal is the last step with an undo.
- `layer_edits` gives a `LayerEdit` for each client layer whose table `[world-layouts]` names the world: the path, the old text and the new text. It skips each path that is no client layer, so it skips the layout files.
- `write::write_whole` writes a file as a whole, follows a link and keeps the permissions. It does not look at what it replaces.
- A layout file is TOML. A save writes it again from the model with `Layout::file_text`, which drops the comments. The step `output-worlds` of the migration edits the text with `toml_edit` and keeps them.
- `WorldPattern::new` turns each letter of a pattern to lower case. So `Alpha/Aria` in a file matches `alpha/aria`.
- `SaveLayout` and `EditLayout` hold the same lock `reload`. Each one compares the version of the file before its write, and keeps a `LayoutStep` in memory. A client follows the renames of blocks along these steps, from the version that it has to the version that it gets.
- After the steps, the rename reads the directory again. A layout file with other bytes wakes each client that follows the configuration.

## Goals / Non-Goals

**Goals:**

- No list of a layout file names the old name after a rename.
- No change of a person is lost: no comment, no line, and no edit that comes during the rename.
- One type for the edit of a file with its undo, which a later rename of another thing can use.

**Non-Goals:**

- A change of the client. It takes the new layout as it takes each other change of the file.
- A general search for names in the configuration. Each file kind has its own edit, because only that kind knows where a name is.

## Decisions

### D1: The edit changes the text and not the model

A new function `rename_in_worlds(text, old, new)` in `crates/mu-server/src/write.rs` parses the text with `toml_edit`. It goes through each table of `outputs`, as a table and as an inline table, and through each string of its array `worlds`. It reads each string with `WorldPattern::new`, which holds the rule for upper-case letters. A pattern whose text is `old` gets the value `new` and keeps its `decor`, which holds the spaces and the comments around it. The function gives none if it changed nothing, as `move_key` does.

The alternative is `Layout::file_text`. It drops each comment and orders the tables again, and the owner asked for the comments.

### D2: One type for an edit of a file

A new file `crates/mu-server/src/store/edit.rs` holds `FileEdit` with the path, the old text and the new text. It takes the place of `LayerEdit`. `Plan::layers` becomes `Plan::clients`, which holds the edits and the lines of D4, the step `Layers` becomes `Clients` with the text `writes the new name into the client files`, and `Undo::Layer` becomes `Undo::Edit`.

- A new function `replace_whole(target, shown, old, new)` in `write.rs` reads the file with `read_whole` and compares it with the old bytes and the new bytes. It writes the new bytes only over the old ones. It says which of the three it found: the old bytes, the new bytes, or something else. A file that is gone is something else.
- `FileEdit::write(root)` calls it. After the old bytes, the step has an undo. After the new bytes, the function wrote nothing, and the step has no undo. This is the case for a second name of the same file, such as a link. After anything else, the step fails with `<path>: the file changed during the rename`.
- `migrate_file` in `crates/mu-server/src/migrate.rs` compares and writes in the same way today, so it calls `replace_whole` too. It keeps its error for each file that does not hold the old bytes.
- `FileEdit::undo(root)` calls `replace_whole` with the two texts in the other order. So a file that a person changed after the write stays as it is, and the error of the rename names it among what the undo left.

`FileEdit` knows no world and no layout. `client_edits` in `rename.rs` replaces `layer_edits` and gives the edit of each path under `clients/`: `move_key` for a layer, and D1 for a layout file. #906 can add its own edits of the same type.

The check before the write closes the time in which the server reads and stores the password, which can take seconds. The alternative is a lock on the file. An editor of a person does not know such a lock.

### D3: A layout file that does not load stops the check

For each path that `layout_file` accepts, `client_edits` takes the state that a reload gives the file. For a bad file, it passes the notice through `with_note`, the part of `noted` for one notice, which adds the step of the migration, and refuses the rename with that text. This runs on the snapshot, before the first write and before the server reads a password.

`plan_rename` gets the steps of the store for this, because `with_note` needs them.

The snapshot holds an error entry for a directory that it cannot read, such as one with no read permission or a loop of links. An error entry at `clients/layouts` or at a directory of `layer_dirs` (`clients`, `clients/devices`, `clients/kinds` and `clients/os`) also refuses the rename, with the path and the reason, because the server then does not know which files name the world.

### D4: The lines for the outputs that lose the world

For each layout file, `client_edits` uses the layout that D3 loaded, which is the one before the edit. An output gets a line if all of these are true: a line of the layout places it (`Layout::holds`), its list matches the old name, no pattern of it is the old name, and no pattern of it matches the new name. D1 rewrites a pattern that is the old name, and the result matches the new name. So a list with such a pattern needs no line, and the check does not load the text after the edit.

The text is `<path>: outputs.<block>.worlds: <old> matched <patterns>, and <new> matches no pattern, so this output no longer shows the world`. `<patterns>` is each pattern that matched, in quotes, joined with `mu_config::listed`.

The plan holds these lines as `Notice` values, and `WorldRenamed` gives them as `unmatched`. A rename that fails gives none. `RenameWorldResponse` gets `repeated Notice unmatched = 4`. The field `failures` cannot carry them, because each failure gives the exit status 1.

### D5: A step for each changed layout

After the journal took the new name, and before the read of the directory, the store keeps a `LayoutStep` for each layout edit of the plan, with the version before, the version after and no rename of a block. `started_from` is the name of the layout. An edit that wrote nothing, because another name of the same file came first, gets a step too: the version of that layout also changed. Without this step, the chain of versions has a gap, and a client that was away then loses the lines of a block that a save renamed before.

A rename that stops keeps no step, because the undo gives the file its old bytes and its old version.

### D6: What enforces the rules, and the telemetry

Tests enforce each requirement, and `tasks.md` names them. Review alone covers the text of the pages and of the comment in the `.proto` file. The change adds no entry point, no exit point and no seam, so it adds no span and no metric. `RenameWorld` has its span. No format of stored data changes: a layout file has the same fields before and after, so there is no migration.

## Risks / Trade-offs

- [A broken layout file that nobody uses blocks each rename] → The error names the file. The issue states the rule, and the owner saw this effect on 2026-12-29.
- [The pane of a changed list starts empty in a running client] → The guide says so, and #1025 holds the work. The owner chose this on 2026-12-29.
- [A test of the write reads the version of `toml_edit`] → No test proves what `toml_edit` keeps in general. The tests compare the files of this project before and after the edit.

- [The steps of a rename take places of the last 32 steps of a layout] → A step with no rename still joins the chain, and a rename of a world is rare.

## Requirement map

| Requirement | Decision |
|---|---|
| A rename changes the lists of worlds of the layout files | D1, D2 |
| A rename refuses a layout file that does not load | D3 |
| A rename keeps a change that somebody makes meanwhile | D2 |
| A rename names each output that no longer shows the world | D4 |
| A rename of a world adds a step to each layout that it changes | D5 |
| The server passes the renames of a save | D5 |

## Reuse

- The edit of the text: `move_key` and `with_secret` in `crates/mu-server/src/write.rs`, and the walk through the outputs in `crates/mu-server/src/migrate/output_worlds.rs`.
- The edit of a file with its undo: `LayerEdit` of `crates/mu-server/src/store/rename.rs`, which moves into `crates/mu-server/src/store/edit.rs` (new).
- The compare before the write: `read_whole` and `write_whole` in `crates/mu-server/src/write.rs`, and the check at the end of `migrate_file` in `crates/mu-server/src/migrate.rs`, which moves into the shared function.
- The directories of the client layers: `layer_dirs` in `crates/mu-server/src/store.rs`.
- The state of a layout file and the note of an old form: `layout_state` and `noted`, with its new part `with_note`, in `crates/mu-server/src/store.rs`.
- The match of a name: `WorldPattern::new` and `WorldPatterns` in `crates/mu-config/src/world_name.rs`, and `Layout::holds` in `crates/mu-config/src/layout/mod.rs`.
- The list of the patterns in a text: `listed` in `crates/mu-config/src/names.rs`.
- The step of a layout: `keep_step` in `crates/mu-server/src/store.rs`.
- The line on stderr: `warn_failures` in `crates/mu-cli/src/world.rs`, which gets the name `warn_notices`, because the new lines are no failures.
- A journal that refuses a rename in a test: `NoRename` in `crates/mu-server/tests/store.rs`.

## Invariants

- I1: After a rename that succeeded, no list `worlds` of a layout file that the check of the rename read holds the old name. Enforced: `crates/mu-server/src/write.rs`. Test: `the_lists_of_a_layout_file_get_the_new_name` and `a_rename_in_a_layout_keeps_each_other_line`.
- I2: A rename that failed leaves each client file with the bytes that it had, or with the bytes that another writer wrote. Enforced: `crates/mu-server/src/store/edit.rs`. Test: `a_journal_that_refuses_the_rename_undoes_the_files`, `a_hand_edit_during_the_rename_stays` and `a_hand_edit_before_the_undo_stays`.
- I3: A layout file that does not load, or a directory of the client files that the server cannot read, stops the rename before its first write. Enforced: `crates/mu-server/src/store/rename.rs`. Test: `a_refused_rename_changes_nothing` and `a_locked_client_directory_refuses_the_rename`.
- I4: The steps of a layout have no gap at a rename of a world. Enforced: `crates/mu-server/src/store/rename.rs`. Test: `a_rename_of_a_world_keeps_the_chain_of_the_steps` and `a_failed_rename_keeps_no_step`.

## Migration Plan

None.

## Not covered

- A hand edit between the read of the file and its write, in the rename or in its undo. The two follow each other directly, and no file system call joins them. #1032 holds this limit.
- A layout file that a person adds during the rename, or one that did not name the world at the check and names it later. It keeps the old name, as a file that a person writes after the rename does.
- A stop of the server or of the machine during the rename. No undo runs. The guide lists the repair of each step.
- A layout file with the line ends of Windows. `toml_edit` writes the line ends of Unix, as in a client layer today.
- An output that starts to show the world, because a pattern matches the new name and did not match the old one. The rename prints nothing about it.
- A list with the old name and the new name. It holds the new name two times. A removal could drop a comment that belongs to the pattern.
- The pane of a changed list in a running client, and a key binding with the name. #1025 and #1026 hold them.
- A layout that a client shows and did not save. The client compares the versions at its save, and the server refuses the old one, as the spec `layout-editing` states.
