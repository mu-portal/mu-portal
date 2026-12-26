---
name: id-and-name
mode: full
status: adopted
recall: done
---
# Exploration: id-and-name

## Problem

Question: How does mu give a world, a device and a block an id from the system, apart from the name that a person chooses, and in which changes does that work land?

Why: The word "id" has two meanings in mu. For a world and a block it is a chosen name, and for the journal and an instance it is a value from the system. A device has only its name, and that name is the key of its records. The surface model of 2026-12-26 needs an id that never changes for a device and for a surface, and no text can say that while "id" also means a name. Issue #883 tracks the work.

If nothing is done: The change of the surfaces (#751) cannot start, because it stores the id of a device and the id of a surface. A rename of a device stays impossible, and each rename of a world keeps moving records that hold the name.

- K1: An id is a value that the system gives and that never changes. A name is what a person chooses and can change. (Sean, 2026-12-26)
- K2: A world, a device and a block each get an id from the system. The sentences of a layout plan keep the name.
- K3: A configuration file keeps the name. At the load of the file, the server resolves the name to the id.
- K4: The id and the name of a surface are not in this work (#751). The form of the id must allow: the device gives the id of a surface, the stored data holds two fields, and a person sees `device#surface`.
- K5: Each change to the format of stored data ships a migration through the library that the project uses, with a copy first and a test with old data. No downgrade.
- K6: The records of presence of a device never expire. A migration keeps each record.
- K7: The TUI and the later Mac app use one interface of the client model, so a change of a field there is a change for both.
- K8: No file under `openspec/specs/` changes before the archive of `change-divider-rows` is on `main`.
- K9: The second change does not start before the first one is merged and archived.

## Parts

- The rule and the words: the glossary, the docs, the specs, the help, the notices and the errors.
- The identifiers in the code and the fields of the API that hold a name under the word "id".
- The id of a world.
- The id of a device, and the rename of a device.
- The id of a block.

## Facts

| id | fact | source |
|---|---|---|
| F1 | Since format 2, the journal has a table `worlds(key BLOB 16, name TEXT UNIQUE)`. The key is a ULID. Each event stores `world_key`, and the name is only in `worlds.name`. The format is 4 today. | crates/mu-core/src/journal/migrate.rs:52, crates/mu-core/src/journal/file.rs:37 |
| F2 | The hash chain is one SHA3-512 chain for the whole file. It covers the 16 bytes of the world key and not the name. | crates/mu-core/src/journal/file.rs:271 |
| F3 | A rename of a world in the journal is one `UPDATE worlds SET name`. No event changes. | crates/mu-core/src/journal/file.rs:1447 |
| F4 | The journal makes the key of a world at its first event. A world with no event has no key. | crates/mu-core/src/journal/file.rs:1349 |
| F5 | No code deletes a row of `worlds`. A world that is removed and added again with the same name gets the same key and its old history. | report of the journal agent, which found no `DELETE FROM worlds` outside the tests |
| F6 | A migration of the journal format writes a new file, checks both chains and compares the events. Its time is linear in the events: 11 s for 1 million lines from format 2 to 3, and it needs free space for three files. | docs/src/content/docs/decisions/journal-storage.md:91 |
| F7 | A change of the value or of the bytes of the world key writes each hash again from the first changed event. | crates/mu-core/src/journal/file.rs:285 |
| F8 | The presence file holds the world name in `records.current_world` and `positions.world`. Its key of a record is `(kind, key)`: `host` and the device name, `paired` and the hex hash of the key, `person` and an empty text. Its format is 1. | crates/mu-server/src/presence/store.rs:18 |
| F9 | The device file has `devices(key_hash BLOB PRIMARY KEY, name TEXT UNIQUE, ...)` for paired devices only. A client on the host has no row there. Its format is 1. | crates/mu-server/src/devices/store.rs:25 |
| F10 | A client on the host gets its device name from `--device`, then `MU_DEVICE`, then the host name. No file on the host stores it. | crates/mu-cli/src/bootstrap.rs:174 |
| F11 | A paired device can have two names: the name on the server from the pairing, and its own device name, which picks its client layer. | docs/src/content/docs/guides/devices.md:68 |
| F12 | No verb renames a device. `mu device` has `list`, `revoke` and `forget`. | crates/mu-cli/src/device_verb.rs:36 |
| F13 | The configuration names a world by the path `characters/<game>/<character>.toml`, the directory `scripts/characters/<game>/<character>`, the keys of `[world-layouts]`, the patterns `worlds = [...]` of an output, and the layout file name `<device>.<game>.<character>.toml`. No world file holds an id field. | crates/mu-core/src/world/new_files.rs:22, crates/mu-config/src/world_id.rs:431 |
| F14 | `mu world rename` moves the keys of `[world-layouts]`. It does not change a pattern `worlds = [...]` of a layout file, and it does not rename a layout file whose name holds the world. | crates/mu-server/src/store/rename.rs:820 |
| F15 | The configuration names a device only by the file `clients/devices/<device>.toml`, and by a layout file name that starts with the device name. `server.toml` names no world and no device. | crates/mu-server/src/store.rs:328 |
| F16 | The secret item of a world has the world name as its key outside the files of mu: the account of the keychain item, and the field `world` of a 1Password item. | crates/mu-server/src/secrets.rs:433 |
| F17 | The API field `World.id` (field 1) holds the name. `DescribedBlock.id`, `OutputChange.id` and `SizeChange.id` hold a block name, and `DescribedBlock.name` holds the kind of the block. Each other field of a world is named `world`. The only id of a world in the API is `StoredEvent.world_key`. No field holds an id of a device, and `Device.key_hash` is empty for a client on the host. | crates/mu-proto/proto/mu/v1/portal.proto:278 |
| F18 | The API is binary protobuf with the package `mu.v1`. A field that keeps its number and its type can change its name with no change on the wire. The repository has no check for a breaking change. | crates/mu-proto/build.rs |
| F19 | The interface of the client model is `core.rs` and `edge.rs` of `mu-model`. A world there is a `String`, and `WorldInfo.id` holds the name. A block is a `BlockId`. No device name is in the interface. | crates/mu-model/src/edge.rs |
| F20 | The types that hold a name: `WorldId` (381 uses in 61 files), `BlockId` (279 uses in 42 files), `DeviceName` (132 uses). `DeviceId`, `WorldName` and `BlockName` do not exist. | crates/mu-config/src/world_id.rs:19, crates/mu-config/src/layout/step.rs:40 |
| F21 | Each stored id from the system is a ULID today: the journal id, the event id and the world key. A UUID v4 is used only for two values that are not stored. The workspace has `ulid` 3.0.0 and `uuid` 1.29.2 with the feature `v4`. | Cargo.toml:229, Cargo.toml:235 |
| F22 | A layout file holds `place` (the sentences), `quiet` and `[outputs.<block name>]`. It refuses an unknown field. The server writes the file again from the model and drops comments. The built-in layout is in the code and has no file. | crates/mu-config/src/layout/builtin.rs:14 |
| F23 | No file other than the layout file holds a block name. The server keeps the renames of a block in memory only, so that other clients follow a rename. | crates/mu-server/src/store.rs:105 |
| F24 | The name of an output decides its default streams. If two layouts have an output with the same name and the same list `worlds`, they share one pane. | crates/mu-config/src/layout/table.rs |
| F25 | Lua scripts read the world name as `mu.world.id`. `mu layout block-list --json` prints the block name under the key `id`. | crates/mu-core/src/lua.rs:865, crates/mu-cli/src/layout_verb.rs:542 |
| F26 | Counts of the words: "world id" 19 times in the docs and 28 times in the specs. The texts of the help and the errors that say "id" for a name are in mu-cli `world.rs`, `layout_verb.rs`, `world_import.rs`, in mu-config `world_id.rs` and `layout/`, in mu-model `commands.rs` and `layouts.rs`, and in mu-server `store/`. The help of the device verbs says "name" already. | report of the API agent |
| F27 | The backup of version 2 holds the name and the key of the world in each event line. A world with no event is not in a backup. | crates/mu-cli/src/backup_format.rs |
| F28 | The folder `openspec/changes/change-divider-rows` is on `main`, and no pull request of its archive is open. Issue #888 is Parked with no assignee. | `gh pr list`, `gh issue view 888` |

| F29 | The specs and the pages also say "id" for the chosen name of a line rule and of a script: the table `[rules.<id>]`, and the file name of a script without `.lua`. | openspec/specs/world-config/spec.md:118, docs/src/content/docs/guides/configuration.md:248 |
| F30 | The ULID specification lets a reader take lower case too. The name of a device can start with a digit, so a lower-case ULID fits the rule of a device name. | https://github.com/ulid/spec, crates/mu-config/src/names.rs:141 |
| F31 | The archive of `change-divider-rows` writes into the specs `client-config`, `client-model`, `client-theme` and `output-pane`. | openspec/changes/change-divider-rows/specs |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The world key of the journal is fit to be the id of a world: it is from the system, it never changes, and the stored events and the chain depend on it already. | The world needs a new id, and the journal moves to format 5 with each hash written again. | tested | F1, F2, F3, F21 | none: the code holds it |
| A2 | A ULID fits the id of a surface: a device can make one with no call to the server, and the text holds no `#` and no `/`. mu writes it in upper case, and a name holds no upper-case letter. The name of a world and of a block starts with a letter, and a ULID starts with a digit. | The form of the id changes before #751, and each stored id changes with it. | tested | https://github.com/ulid/spec (26 characters of Crockford base32, 48 bits of time and 80 random bits), crates/mu-config/src/names.rs:141, F21 | none: the design holds it |
| A3 | A field of the API can change its name and keep its number with no break for a client of another build. | The identifiers of the API stay, or the change needs a rule for two builds. | tested | F18 | none: the code holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | One change or several, and in which order? | Five changes: the rule and the words (#883), the names in the code and the API (#904), the id of a world (#905), the id of a device with `mu device rename` (#906), the id of a block (#907). Each one starts after the one before it is merged and archived. | operator | no | yes | yes |
| C2 | Which form does an id have? | A ULID, for a world, a device, a block and later a surface. mu writes it as 26 upper-case characters. The short form for a person is its last 8 characters. | operator | yes | yes | yes |
| C3 | Does a person see or type an id? | Only on request: in `--json` output and in the backup file. No command takes the id of a world, a device or a block. A thing with no name shows the short form. | operator | no | yes | yes |
| C4 | Do the identifiers of the code change with the words? | Yes, in #904: `WorldName`, `BlockName`, `name` in the API with the same field numbers, in the client model interface and in the JSON. Lua gets `mu.world.name`, and `mu.world.id` keeps the name for now. | operator | no | yes | yes |
| C5 | Which value is the id of a world? | The key that the journal holds for each world since format 2. The journal format does not change, and no hash changes. | agent | yes | no | yes |
| C6 | Which names does the first change cover? | Each chosen name that the texts call an id: a world, a block, a line rule and a script. The issue asks for "name" where a text says "id" for a chosen name. The operator confirmed it on 2026-12-26. | operator | no | yes | yes |
| C7 | Which word stands for an argument in the help? | `<world>` for the name of a world, `<block>` for the name of a block, and `<name>` for a new name. | agent | no | yes | yes |
| C8 | Where does the rule live? | In the glossary, as the entries "id" and "name", and on a new decision page "Ids and names" with the form of an id and what a person sees. | agent | no | yes | yes |
| C9 | What does the first change leave to #904? | Each machine key that says `id` for a name: the fields of the API, the JSON of `mu layout block-list --json`, the entries `scripts` of `mu world show`, and `mu.world.id` in Lua. | agent | no | yes | yes |
| C10 | Which words does the first change leave as they are? | The "world key" of the journal, until #905 makes it the id of a world. The entry "device" of the glossary, until #906. | agent | no | no | yes |
| C11 | What blocks the change of the surfaces? | #883 and #906. #751 stores the id of a device, so it starts after #906. | agent | no | yes | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C2 | A ULID, the form of each stored id today. | A1, A2 | F21, https://github.com/ulid/spec |
| C2 | A UUID of version 7. The key of each world changes, and the journal moves to a new format. | none | F7, https://www.rfc-editor.org/rfc/rfc9562.html |
| C2 | A UUID of version 4. The same cost as version 7, with no order by time. | none | F7, F21 |
| C5 | The key of the journal is the id. | A1 | F1, F2, F3 |
| C5 | A new id in the character file. A copy of the file by hand then gives two worlds one id. | none | F13, K3 |
| C5 | A new store beside the journal that maps each name to an id. The journal keeps its key, so the two must agree. | none | F1, F8 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of a world: `worlds.name` of the journal, the presence file, the paths of the configuration, the secret item | `mu world rename` changes one row of the journal, moves the files of the configuration and the secret item, and moves the names of the presence file. After #905 the presence file holds the id and needs no move. | A rename into another game is the same verb. It copies the game file if the game is new. | not supported: no verb copies a world. A copy of a character file by hand is a new world with its own name and its own id. | not supported: a rename refuses a name that the journal knows. | A world that is removed and added again with the same name gets the same key and its old history. #905 decides whether that stays. |
| N2 | The name of a device: the key of a presence record on the host, `devices.name`, the file `clients/devices/<name>.toml` | not supported: no verb renames a device today, and another name is another device. #906 adds `mu device rename`. | not supported: a pairing belongs to one server. | not supported: two clients on the host with one name are one device. | not supported: no verb joins two devices. | After `mu device forget`, the same name makes a new record with no positions. A device that pairs again with the same key keeps its record. |
| N3 | The name of a block: the sentences and the tables `[outputs.<name>]` of a layout file | `block-rename` changes the line, each anchor and the table. A rename by hand in the file moves no lines of a client. | A block that a line places at another side keeps its name and its table. | `layout-save` under a new name copies the names. A name is unique in one layout only. | not supported: a rename refuses a name that another block has. | A block that is hidden and placed again with the same name gets its table again. |
| N4 | The id of a world: `worlds.key` and `events.world_key` of the journal, `world_key` of a backup | not supported: an id never changes. | A backup and a restore keep each key. | A copy of the journal file keeps each key, and the journal id too. | not supported: a restore refuses a key with two names. | A restore of a backup of version 1 gives each world a new key. |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | A form for an id that a client can make with no call to a server, and that sorts by time. | adopt | the ULID specification and RFC 9562, opened by their known addresses | https://github.com/ulid/spec, https://www.rfc-editor.org/rfc/rfc9562.html | The crate `ulid` 3.0.0 is a dependency of the workspace already, and the journal makes each key with it, so nothing new is adopted. Each stored id is a ULID already. A UUID of version 7 has the same 48 bits of time and needs a new feature of the crate `uuid` and a migration of the journal. |
| P2 | A thing with an id from the system that never changes and a name from a person that can change, where files hold the name. | borrow | "design write-up on giving a resource an immutable system identifier apart from its mutable human-chosen name, where configuration files reference the name and the server resolves it to the id" | https://kubernetes.io/docs/concepts/overview/working-with-objects/names/, https://rfd.shared.oxide.computer/rfd/0192 | Kubernetes and Oxide both give each object a name from the client and an id from the system. Oxide resolves the name to the id at the start of a request and works with the id. Kubernetes warns that a thing made again under an old name looks like the old thing. mu takes the pattern and writes its own code. |

## Walkthrough

<!-- One real session of use from its first command, as a list, with each visible thing -->

1. After #883, the person runs `mu world --help`. The line of the verb reads `rename  Ask the server to give a disconnected world a new name`.
2. The person runs `mu world show nope/none`. stderr holds `nope/none: no configured world has this name`, and the exit status is 1, as before.
3. In the client, the person types `/block-size` with no argument. The notice reads `/block-size needs the name of a block and a size`.
4. The list of the commands shows `/block-rename <block> <name>`.
5. The glossary has the entries "id" and "name". The entry "world" says that the name of a world has the form `<game>/<character>`.
6. After #904, `mu layout block-list default --json` prints `"name": "main", "kind": "output"` for the main output.
7. After #905, `mu world list --json` prints the id of each world, such as `01JG3ZK0A1B2C3D4E5F6G7H8J9`. `mu world rename alpha/aria alpha/bryn` leaves that id as it is.
8. After #906, `mu device rename laptop desk` gives the device a new name. Its presence record and its read positions stay.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | Another change edits a requirement that the first change also modifies, so the delta of the first change replaces newer text at its archive. The archive of `change-divider-rows` and #888 are the known ones. | designed-out | F28, F31. The first task takes the new `main` and compares each modified requirement with it. The work stops if #888 starts. |
| R2 | A script of a person reads a text that the first change rewords. | designed-out | The change note lists the changed texts. No exit status and no line of stdout changes: the lines such as `alpha/aria: added` print the name itself, openspec/specs/config-store/spec.md:792. |
| R3 | The form of the id does not fit the surface of #751. | tested | A2, F30. The decision page says that mu writes an id in upper case, so a text is never both a name and an id. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C2, C5, the rows of Options, N1 to N4, F4, F5, F27, openspec/specs/device-presence/spec.md:184 | O1 |
| old-data | F1, F8, F9, K5, K6, N1, N2. The first change moves no stored data. The journal keeps its format in each later change. | none |
| evidence | A1 against crates/mu-core/src/journal/migrate.rs:52 and file.rs:271, A2 against crates/mu-config/src/names.rs:131 and world_id.rs:63, A3 against crates/mu-proto/build.rs. C1 to C4 against the four answers of the operator. | O2 |
| cells | C1, C3, C4, C6, C7, C9, C10 | none |
| undecided | The steps of the walkthrough, the five parts, R1 to R3, crates/mu-cli/src/world.rs:683 | O3 |
| unasked | C6, C8, C11 against the text of issue #883 | none |
| prior-art | P1 against the opened specification and Cargo.toml:229, P2 against the two opened pages | none |
| contradiction | C3 against the text of #751, C10 against C6, K9 against C1, F4 against C5 | none |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C5 | The id of a world lives in the journal. A new journal, a journal in memory or a restore gives a world another id, so a stored record with the old id points to no world. | fixed | The presence file is the only record that will hold the id of a world, and the server already drops its positions when the journal has another id, openspec/specs/device-presence/spec.md:184. #905 lists the case of a record whose current world has an id that the journal does not hold. | yes |
| O2 | A2 | The first text of A2 said that a ULID never matches a name. A lower-case ULID fits the rule of a device name. | fixed | A2 and F30 now say that mu writes an id in upper case, and the decision page of the first change states it. | yes |
| O3 | C9 | `mu world show` prints each script as an entry with the key `id`, and the text of #904 did not list it. | fixed | crates/mu-cli/src/world.rs:683. The text of #904 lists it now. | yes |

## Not yet specified

- The open points of #904: the keys of `mu layout block-list --json`, how long `mu.world.id` holds the name, and the names that leave `WorldId` free.
- The open points of #905: a record whose current world has an id that the journal does not hold, a world that is removed and added again, the key of the secret item, the migration of the presence file, the worlds of a backup, and which calls take the id.
- The open points of #906: the default device name after a rename, the place of the record of a client on the host, the two names of a paired device, and a device that pairs again.
- The open points of #907: the place of the id of a block, the built-in layout, a copy of a layout, and a rename by hand.
