# Design

## Context

The change `id-and-name` gave the word "id" one meaning in each text that a person reads. The code still says `id` for a name that a person chose. The inventory at commit `73043c72` of `main` found these places:

- The type `WorldId` of `crates/mu-config/src/world_id.rs` has 381 uses in 61 files. `BadWorldId` has 8 uses. The type `BlockId` of `crates/mu-config/src/layout/step.rs` has 279 uses in 42 files.
- Four fields of `crates/mu-proto/proto/mu/v1/portal.proto` have the name `id` and hold a name: `World.id`, `OutputChange.id`, `SizeChange.id` and `DescribedBlock.id`. `DescribedBlock.name` holds the kind of the block.
- `WorldInfo.id` and `PaneKey.id` of `crates/mu-model/src/edge.rs` are parts of the client model interface.
- `crates/mu-cli/src/layout_verb.rs` prints the keys `id` and `name` in the JSON document of `mu layout block-list --json`. It is the only `--json` output of mu.
- `crates/mu-cli/src/world.rs` prints the key `id` in each entry of `scripts` of `mu world show`.
- `crates/mu-core/src/lua.rs` sets the key `id` of the Lua table `mu.world`.
- The fields `id` of `Rule`, `Entry`, `Script`, `ScriptFile` and `Loaded` in `crates/mu-core` hold the name of a line rule or of a script.
- About 450 lines of comments, and many variables and parameters, say id for one of these names.

No file on disk, no SQL column and no field of a log or of a span holds one of these words. `crates/mu-proto/build.rs` sets `.generate_json(false)`, so the API has no JSON form, and no part of mu reads a field of the API by its name.

The next three changes give a world, a device and a block an id from the system. Each of them needs the word `id` to be free in these places.

## Goals / Non-Goals

**Goals:**

- After the change, the code says `id` only for a value that the system gives.
- Each key that a program reads says `name` for a chosen name, and `kind` for the kind of a block.
- No stored data changes, and no byte on the wire changes.
- No Lua script of a person breaks.

**Non-Goals:**

- The id of a world, of a device and of a block.
- The end of the Lua key `mu.world.id`.
- A new title for a scenario.
- A new name for `WorldKey` of `mu-config`, or for the words "world key" of the journal.

## Decisions

### D1: One table of rules gives each new name

A builder applies these rules, and no list of each identifier exists. "A chosen name" means the name of a world, of a block, of a line rule or of a script.

| What holds a chosen name | New form | Example |
|---|---|---|
| A type with `Id` in its name | `Name` in place of `Id` | `WorldId` to `WorldName` |
| A module or a file with `id` in its name | `name` in place of `id` | `world_id.rs` to `world_name.rs` |
| A field `id` that holds the name of its own struct | `name` | `Rule.id` to `Rule.name` |
| A field `id` that holds the name of another thing | The word of that thing | `PaneKey.id` to `PaneKey.block` |
| A function, a constant or a macro with `id` or `ids` in its name | `name` or `names` | `Layout::ids_of` to `Layout::names_of` |
| A variable or a parameter `id` | `name`, or the word of the thing | `id: &WorldId` to `world: &WorldName` |
| A variant of an enum | `Name` in place of `Id` | `LineRef::Id` to `LineRef::Name` |
| A comment | The word "name" | "The id of the block" to "The name of the block" |

Where a function takes an old name and a new name, the parameters are `old` and `new`, or `from` and `to`, as the function has them today for its other parameter.

Enforced by: the compiler, for each use of an item that the builder renamed. The compiler accepts an item that nobody renamed. So review alone enforces that no item, no variable, no parameter and no comment is left, with the search of task 6.1.

Alternative: one list of each identifier with its new name. The list has more than a thousand lines, and a reviewer cannot read it. The rules give the same result.

### D2: The types and the modules

| Today | After the change |
|---|---|
| `mu_config::WorldId` | `mu_config::WorldName` |
| `mu_config::BadWorldId` | `mu_config::BadWorldName` |
| `mu_config::BlockId` | `mu_config::BlockName` |
| module `world_id` of `mu-config` | module `world_name` |
| module `id` of `mu-core`, which exports the world types again | module `world_name` |
| `ID_MAX`, `id_max!`, `id_chars!`, `is_id_byte` of `layout/step.rs` | `NAME_MAX`, `name_max!`, `name_chars!`, `is_name_byte` |
| `BlockKind::default_id`, `new_block_id` | `BlockKind::default_name`, `new_block_name` |
| `Model::input_id`, `Model::world_ids` of `mu-tui` | `Model::input_block`, `Model::world_names` |
| `HostBuilder::fake_ids` | `HostBuilder::fake_names` |
| `check_ids` of `world/check.rs` | `check_names` |

`BlockName::new` keeps its return type. No new error type appears.

`mu_config::PlayerName` and `PLAYER_NAME_MAX` exist today. They hold the name of a player on a game, and they do not collide with the new names.

None of the files that get a new name has a proptest regression file, so no such file moves. Two regression files hold the old type names in comments that proptest wrote: `crates/mu-config/tests/layout.proptest-regressions` and `crates/mu-core/proptest-regressions/journal/file.txt`. They stay as they are.

Enforced by: the compiler.

### D3: A struct that holds `id` beside `name` or `kind`

Three structs and one message hold the name of a block in `id` and another text in `name`. A rename of one field at a time can leave a value under the wrong name with no error of the compiler, because both fields hold text. Each of them changes in one commit, in this way:

| Struct | Today | After the change |
|---|---|---|
| `Described` of `layout/solve.rs` | `id: BlockId`, `name: &'static str` (the kind) | `name: BlockName`, `kind: &'static str` |
| `DescribedBlock` of the schema | `id = 1`, `name = 2` (the kind) | `name = 1`, `kind = 2` |
| `BlockRow` of `layout/block.rs` | `kind: BlockKind`, `name` (the word of the kind in a sentence), `id` (the name of a block with no `as`) | `kind: BlockKind`, `word`, `default_name` |
| `LayoutCommand::BlockRename` of `mu-cli` | `id` (the block), `name` (the new name) | `block`, `name` |

For `Described`, the two fields have different types after the change, so the compiler finds a swap. For `DescribedBlock`, both are strings, and three places read them: the JSON document, the text output of `mu layout block-list`, and the server that fills the message. A test reads both values of one entry in each place. The block `main` has the kind `output`, so the two values differ.

Enforced by: three tests of `crates/mu-cli/tests/layout.rs`. `the_name_and_the_kind_of_a_block_of_a_layout` reads the message. `describe_gives_each_block` reads the JSON document. `the_data_source_of_a_table` reads the text output, whose line of the block `main` starts with `1. main (output): `.

### D4: The API keeps each number and each type

The five fields of D3 and of the context get a new name in `portal.proto`. No field gets a new number or a new type, and no field is added or removed. Each comment of the schema that says "id" for a name says "name".

Some other fields hold a name and do not say `id`: `Rename.from`, `Rename.to`, the field `hide` of a change, the field `key` of a layout entry, and each field `world`. They keep their names, and only their comments change.

The generated Rust code follows the names of the schema, so each use site changes with the field: `crates/mu-server/src/convert.rs`, `crates/mu-server/src/service.rs`, `crates/mu-cli/src/world_import.rs`, `crates/mu-cli/src/layout_verb.rs`, `crates/mu-model/src/server.rs` and `crates/mu-model/src/state/session.rs`. The spike `spikes/native-log/src/bin/nlog.rs` reads `World.id` too, outside the workspace.

A client of an older build and a server of the new build agree on each byte. The API is binary protobuf, which carries the number of a field and not its name.

Enforced by: the test `the_renamed_fields_keep_their_numbers` in the test module of `crates/mu-proto/src/lib.rs`. It decodes fixed bytes with `decode_from_slice`. The bytes of a `DescribedBlock` hold `main` in field 1 and `output` in field 2, and the test reads `name` and `kind`. The bytes of a `World`, of an `OutputChange` and of a `SizeChange` hold a text in field 1, and the test reads `name`. So a swap of two numbers fails the test, which a client and a server of one build cannot see. The function is `buffa::Message::decode_from_slice`, read in `src/message.rs` of the source of buffa 0.9.2, the version that the workspace pins. The reviewer also runs `git diff origin/main -- crates/mu-proto/proto/mu/v1/portal.proto` and reads that each changed line of a field differs only in the name of the field. The compiler enforces each use site of the workspace.

Alternative: add new fields with new numbers and mark the old fields as deprecated. Then the wire format changes, each side fills two fields, and the word `id` stays in the schema, which the next change needs free.

### D5: The client model interface

`WorldInfo.id` becomes `WorldInfo.name`. `PaneKey.id`, which holds the name of a block, becomes `PaneKey.block`. The terminal client reads both through the one interface of `crates/mu-model/src/edge.rs`. The later Mac app reads the same interface, so it never sees the old names.

Enforced by: the compiler.

### D6: The printed keys switch at once

`mu layout block-list --json` prints `name` for the name of a block and `kind` for its kind, and no key `id`. The other keys stay: `line`, `x`, `y`, `width`, `height`, `front` and `data_source`. The text output without `--json` does not change.

`mu world show` prints `name = "<script>"` in each entry of `scripts`. A rule still prints as the table `[rules.<name>]`, which holds no key for its name.

No release prints both forms. The key `name` of the JSON document changes its meaning, so no output can hold the old form and the new form together. The owner chose the switch at once on 2026-12-26.

Enforced by: the test `describe_gives_each_block` in `crates/mu-cli/tests/layout.rs`, and the test `the_run_order_and_the_sources` in `crates/mu-cli/tests/world_config.rs`.

### D7: Lua gets `name`, and `id` stays

`mu.world` gets the key `name` with the name of the world. The key `id` stays and holds the same text. The table has six keys: `name`, `id`, `game`, `character`, `types` and `login`.

The guide of the configuration lists `name`, and it says that `id` is the old key for the same text and that a later version changes or removes it. The change that gives a world its id decides the end of the key.

Enforced by: the tests `the_fields_of_the_world`, `the_old_key_of_the_name_of_the_world` and `the_keys_of_the_world_table` in `crates/mu-cli/tests/world_input.rs`.

### D8: The names of a line rule and of a script

The fields `id` of `Rule`, `Entry`, `Script`, `ScriptFile` and `Loaded` become `name`. The method `Rule::id` becomes `Rule::name`. The helpers of the tests, such as `script_ids` and `run_ids`, follow D1. A line rule and a script get no id from the system, so nothing collides there later. The owner added them on 2026-12-26, so that the code keeps one meaning of the word.

No log field changes: a script is `mu.script` in a span today.

Enforced by: the compiler.

### D9: The names of the tests

A test that has the name of its scenario keeps that name, because the scenario keeps its title. Such a test can hold the word `id`, as `an_id_twice` does. Each other test with `id` in its name for a chosen name gets the word `name`.

Enforced by: review alone.

### D10: What keeps the word `id`

- Each value that the system gives: the id of the journal, of an event and of a start of the server, the id of a pairing question, and the types `JournalId`, `InstanceId`, `PaneId`, `TabId`, `AlertId`, `LayoutId`, `EditId`, `StyleId`, `LineId`, `EntryId`, `SendId` and `DirId`.
- The key `id` of the backup file and of its two schemas, which holds the id of an event.
- The key `"id"` that mu reads from the output of the 1Password program, or writes to it.
- The two proptest regression files of D2.
- The Lua key `mu.world.id`, as D7 says.
- `mu_config::WorldKey`, `BadWorldKey` and `WORLD_KEY_MAX`. They name the key of an entry of `[world-layouts]`, which is a world or a game.
- The column `world_key` of the journal and the field of the API with that name. The change of the id of a world decides their words.
- The titles of 56 scenarios, and the tests of D9.
- Each file under `openspec/changes/archive/`.

Enforced by: review alone.

### D11: The documentation and the change notes

- The decision page `decisions/ids-and-names.md` loses the part "The machine keys that keep `id`" and the line of its consequences that names those keys. A new part says that the code and each key that a program reads say name for a chosen name, and that `mu.world.id` is the one old key. The old part listed the field names of the logs and of the spans, but none of them says `id` for a name. The new part says so in one sentence.
- The decision page `decisions/concurrent-worlds.md` names the type `WorldName` in place of `WorldId`.
- The guide `guides/configuration.md` lists `name` in the row `mu.world`, as D7 says.
- The guide `guides/layouts.md` lists the keys of the JSON document in the row `mu layout block-list`.
- One change note of the kind "Changed" names the two outputs with their old and new keys, says which script must change, and names `mu.world.name`.
- Two older change notes say "id" for the name of a world: `.changes/unreleased/Added-20261214-110911.718.yaml` and `.changes/unreleased/Added-20261215-112435.910.yaml`. They stay as they are. The page `contributing/changelog.md` says that a merged note is a record in the words of its time, and the new note says what changed.

Enforced by: review alone. `mise run docs:check` checks the form of the pages.

### D12: One pull request, one commit for each step

The code change is one pull request. A rename that stops halfway leaves both words in the code, and each later change conflicts with it. The commits follow the groups of the tasks, and each commit builds and passes the tests.

The change moves no stored data, so it ships no migration, and the page `contributing/stored-data` asks for nothing. The change adds no entry point, no exit point and no seam, so it needs no new span and no new metric. No diagram of the architecture names a type of this change.

Issue #888 edits the same files. On 2026-12-26 it has no assignee. The first task takes the new `main`. If #888 or another change starts on these files while this change is open, the work stops and the owner decides the order.

Enforced by: review alone.

## Risks / Trade-offs

- [A script reads the key `name` of the JSON document for the kind of a block, and gets the name of the block with no error] → The owner accepted it. The change note names both keys. A script that reads `id` fails on the missing key.
- [A variable or a comment keeps the word id for a name] → Task 6.1 searches fixed patterns, and a reader checks each hit. A hit that the search misses stays until a reader reports it.
- [Another change edits the same files] → D12. The rename is mechanical, so the work can run again on a newer `main`.
- [A value lands under the wrong one of two text fields] → D3 changes each such struct in one commit, and a test reads both values in each place that prints or fills them.
- [The spike `spikes/native-log` uses `mu_core::WorldId` and the field `World.id`, and it is outside the workspace, so the checks of the workspace do not build it] → Tasks 2.3 and 3.1 each change their use and build the spike.
- [A review of about 150 files costs much] → Each commit holds one kind of rename, and the compiler checks most of it.

## Migration Plan

None for data. A person who reads the JSON document of `mu layout block-list --json` or the output of `mu world show` with a script changes the script, as the change note says. A revert of the pull request restores each name.

## Open Questions

None.

## Requirement map

| Requirement | Decision |
|---|---|
| The API says name for a name that a person chose | D3, D4 |
| The JSON of a layout holds the name and the kind of each block | D3, D6 |
| A script knows its world and the origin of a line | D7 |
| Show lists the scripts of a world in their run order | D6, D8 |

## Reuse

- The change adds no dependency, no component and no pattern.
- The scenario "The name of a world in the list of the worlds" needs no new test. The test `a_client_over_a_transport_of_the_caller` of `crates/mu-cli/tests/client_library.rs` lists the one world of its server and reads its name. It reads the field `name` after the change.
- The scenario "The keys of an entry" needs no new test. The test `describe_gives_each_block` of `crates/mu-cli/tests/layout.rs` has the same layout file and the same command. It reads the key `name`, and it gets the two checks of the kind and the check for no key `id`.
- The test `the_name_and_the_kind_of_a_block_of_a_layout` follows the test `describe_refuses_a_width_over_65535` of `crates/mu-cli/tests/layout.rs`.
- The test `the_renamed_fields_keep_their_numbers` goes into the test module that `crates/mu-proto/src/lib.rs` has today.
- The test `the_old_key_of_the_name_of_the_world` follows the test `a_world_with_no_login` of `crates/mu-cli/tests/world_input.rs`.
- The change note comes from `changie new`.

## Invariants

- I1: No field of `portal.proto` changes its number or its type, and no field is added or removed. Enforced: `crates/mu-proto/proto/mu/v1/portal.proto`. Test: `the_renamed_fields_keep_their_numbers` in `crates/mu-proto/src/lib.rs`.
- I2: An entry of the JSON document of `mu layout block-list --json` holds the name of its block under `name` and the kind under `kind`, and no key `id`. Enforced: `crates/mu-cli/src/layout_verb.rs`. Test: `describe_gives_each_block` in `crates/mu-cli/tests/layout.rs`.
- I3: `mu.world.id` and `mu.world.name` hold the same text. Enforced: `crates/mu-core/src/lua.rs`. Test: `the_old_key_of_the_name_of_the_world` and `the_fields_of_the_world` in `crates/mu-cli/tests/world_input.rs`.
- I5: The text output of `mu layout block-list` prints the name of a block and then its kind in brackets, as before the change. Enforced: `crates/mu-cli/src/layout_verb.rs`. Test: `the_data_source_of_a_table` in `crates/mu-cli/tests/layout.rs`.
- I4: The change edits no format of stored data. Enforced: `crates/mu-core/src/journal/migrate.rs`. Test: none: the change edits no such file, and the review reads the list of the changed files.

## Not covered

- A function, a constant, a variable, a parameter or a comment that says id for a name and that the search of task 6.1 does not find.
- The words of a script that a person wrote. mu does not edit them. A script that reads `mu.world.id` keeps working.
- A program of a person that reads the API with its own copy of the schema. Its field names are its own, and the bytes stay the same.
- The titles of 56 scenarios.
