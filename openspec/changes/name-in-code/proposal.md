# Proposal

## Why

Since the change `id-and-name`, the pages, the specs and the help say "name" for a name that a person chose. The code and the keys that a program reads still say `id` for that name: the types `WorldId` and `BlockId`, four fields of the API, one field of the client model interface, the keys of the one JSON output, one key of the output of `mu world show`, and one key of the Lua table `mu.world`. The next three changes give a world, a device and a block an id from the system, and each of them needs the word `id` in these places.

Issue #904 tracks the work. It is the second of the five changes of issue #883. It moves no stored data.

## What Changes

- The types `WorldId`, `BadWorldId` and `BlockId` become `WorldName`, `BadWorldName` and `BlockName`. Their modules, their constants, their functions and their test helpers change with them.
- Each field, variable, parameter and comment of the code that says id for the chosen name of a world, of a block, of a line rule or of a script says name, or the word of the thing, such as `world` or `block`.
- Four fields of the API get the name `name`: `World.id`, `OutputChange.id`, `SizeChange.id` and `DescribedBlock.id`. `DescribedBlock.name`, which holds the kind of the block, becomes `kind`. Each field keeps its number and its type, so the bytes on the wire stay the same.
- In the client model interface, `WorldInfo.id` becomes `name`, and `PaneKey.id` becomes `block`.
- **BREAKING**: `mu layout block-list --json` prints the name of a block under the key `name` and its kind under the key `kind`. It prints no key `id`. Before, `id` held the name and `name` held the kind.
- **BREAKING**: `mu world show` prints the name of a script under the key `name` of its entry in `scripts`. Before, the key was `id`.
- The Lua table `mu.world` gets the key `name`. The key `id` stays and holds the same text, so no script breaks.
- The decision page "Ids and names" loses the part "The machine keys that keep `id`". It says that the code and each machine key say name, and it names `mu.world.id` as the one old key.
- Two change notes that are not released yet say "id" for the name of a world. They get the word "name".

## Not in this change

- The id of a world, of a device and of a block. #905, #906 and #907 hold them.
- Stored data. No file, no column and no byte on the wire changes, so the change ships no migration.
- The end of `mu.world.id`. The change of the id of a world decides whether the key gets the id or goes.
- `WorldKey` of `mu-config`. It is the key of an entry of `[world-layouts]`, a world or a game, and it holds no word `id`. The words "world key" of the journal belong to #905.
- The field names of the logs and of the spans. None of them says id for a name: a world is `mu.world`, and a script is `mu.script`.
- The titles of 56 scenarios that say "id" for a name. OpenSpec cannot rename a scenario in a delta.
- The files of archived changes under `openspec/changes/archive/`.
- Each real id keeps its word: the journal id, the event id, the instance id, the id of a pairing question, and the types such as `PaneId`, `TabId` and `LayoutId`.

## Choices that the owner notices

- The keys of `mu layout block-list --json` switch at once, with no release that prints both forms. A script that reads `id` fails on the missing key. A script that reads `name` for the kind gets the name of the block with no error. The change note says so.
- `mu world show` prints `name = "<script>"` in each entry of `scripts`. mu never reads this output back.
- `mu.world` holds six keys: `name`, `id`, `game`, `character`, `types` and `login`. The guide calls `id` the old key, and says that a later version changes or removes it.
- A client of an older build works with a server of the new build, and the other way too, because no field number and no field type changes.
- The text output of `mu layout block-list` without `--json` does not change.
- No text on the screen of the client changes.
- Untested items: the words of the comments, of the variables and of the documentation pages. A search and a read check them, and no test does. The compiler checks each type, each field and each function.
- Still `id` after this change, on purpose: the key `mu.world.id`, and each real id.

## Where the change differs from the convention of the field

- A project that renames a key of its machine output often prints the old key and the new key for one release. mu switches at once, because the key `name` changes its meaning, so no output can hold both forms.
- A project often keeps an old API field as deprecated and adds a new field with a new number. mu renames the field and keeps the number, because the API is binary and no client reads a field by its name.

## Documentation pages

This change adds no command, no verb and no concept that a player meets, and it adds no word to the dictionary of the commands in `crates/mu-tui/src/dictionary.rs`. It changes these pages:

- Decision page: `docs/src/content/docs/decisions/ids-and-names.md`.
- Decision page: `docs/src/content/docs/decisions/concurrent-worlds.md`, which names the type `WorldId`.
- Guide: `docs/src/content/docs/guides/configuration.md`, the row `mu.world` of the Lua table and the text about `mu world show`.
- Guide: `docs/src/content/docs/guides/layouts.md`, the row `mu layout block-list`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ids-and-names`: a new requirement says that the API names a chosen name `name`.
- `config-store`: a new requirement states the keys `name` and `kind` of the JSON document that `mu layout block-list --json` prints.
- `lua-scripts`: the requirement "A script knows its world and the origin of a line" adds the key `name` and keeps `id` with the same text.
- `world-config`: the requirement "Show lists the scripts of a world in their run order" states the key `name`.

## Impact

- Code: about 150 files in `mu-config`, `mu-core`, `mu-server`, `mu-model`, `mu-tui`, `mu-cli`, `mu-client`, `mu-fake-server` and `mu-proto`. `WorldId` has 381 uses in 61 files, and `BlockId` has 279 uses in 42 files. The spike `spikes/native-log` uses `mu_core::WorldId` and is outside the workspace.
- API: `crates/mu-proto/proto/mu/v1/portal.proto`. Five fields get a new name. No number and no type changes.
- Client model interface: `crates/mu-model/src/edge.rs`. The terminal client and the later Mac app read it.
- Output: `mu layout block-list --json` and `mu world show`.
- Lua: `crates/mu-core/src/lua.rs`.
- Stored data: none.
- Dependencies: none.
- Other work: issue #888 edits the same files. It has no assignee on 2026-12-26. If it starts while this change is open, the work stops and the owner decides.
