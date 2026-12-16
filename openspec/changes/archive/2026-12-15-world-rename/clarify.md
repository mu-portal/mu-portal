# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

The owner made the other decisions of this change in an earlier session. The task of the change lists them, and the design records them. The questions below are the ones that the journal on `main` and the state of the crates raised after that session.

## Questions

### Q1: No migration crate supports `rusqlite` 0.44. `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43, and `refinery` 0.10.0 stops at `rusqlite` 0.40. Does the workspace pin `rusqlite` 0.43, or does the change wait for a new release?

**Answer:** Pin `rusqlite` 0.43. The owner set one condition: the move down must lose nothing major and must bring no bug.

The check of the release notes of `rusqlite` 0.44 found one loss. `rusqlite` 0.43 bundles SQLite 3.54.1, which compiles a cached statement again on each use. That costs time on a read of the journal, and it changes no result. The other entries of 0.44 are for features that mu does not use: virtual tables, the `pointer` feature, SQLCipher, WebAssembly and the time crates. The workspace used `rusqlite` 0.43 until two days before this change. The proposal lists the loss, and the owner accepts or refuses it at the plan review.

### Q2: The journal backup stores the hash of each event, and a restore keeps those hashes. Does a world that the journal already holds keep its old name as its key, so that no hash changes? Or does each world get a new key, so that each hash changes?

**Answer:** Each world gets a new key, a ULID. The migration computes each hash again. A restore of a version 1 backup checks the old chain and then computes the new one. So a journal that a version 1 backup restores does not have the hashes of that backup.

### Q3: The journal can already hold events under the id `<new>`, from a world that the player removed earlier. Two keys cannot show the same id. What does the rename do?

**Answer:** The rename refuses. It changes nothing, and its error says that the journal holds the history of an earlier world with that id.

### Q4: A new game part with no game file gets a copy of the old game file. Does the new game also get a copy of the directory `scripts/games/<old game>/`?

**Answer:** Yes. The rename copies that directory, so the renamed world runs the same scripts as before. The old game keeps its file and its scripts.
