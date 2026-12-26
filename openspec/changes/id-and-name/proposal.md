# Proposal

## Why

The word "id" has two meanings in mu. For the journal and for an event, an id is a value that the system gives, and it never changes. For a world, a block, a line rule and a script, the texts say "id" for a name that a person chose and can change. The owner decided that a world, a device, a block and a surface each get an id from the system. No text can say that clearly while "id" also means a name.

Issue #883 tracks the work. The owner split it into five changes. This change is the first one: the rule and the words. It moves no stored data.

## What Changes

- The rule gets one home. An id comes from the system and never changes. A name comes from a person, and the person can change it. The glossary gets the entries "id" and "name", and a new decision page, "Ids and names", holds the rule, the form of an id and the reasons.
- Each help text, notice and error of mu says "name" for the name of a world, of a block, of a line rule and of a script. `design.md` lists each text with its new words.
- The specs say "name" for these four names. 117 requirements in 26 capabilities change their words, and 12 of them get a new title. No requirement changes what mu does.
- The docs pages say "name" for these four names: the glossary, the guides, the start pages, the pages for other clients, one architecture page and six decision pages.
- A placeholder for a chosen name is `<world>`, `<block>`, `<script>` or `<name>`, and no longer `<id>`.
- A new capability, `ids-and-names`, holds the requirement that the texts of mu follow the rule. The later changes of #883 add the id of a world, of a device and of a block to it.

No item is **BREAKING**. No command, no verb, no flag, no key of a file and no field of the API changes its name.

## Not in this change

- The identifiers and the machine keys that say `id` for a name. They are the types `WorldId` and `BlockId`, the fields of the API, the keys of the JSON output, the key `id` of a script in the output of `mu world show`, the key `id` of the Lua table `mu.world`, the comments of the code and the names of the tests. #904 changes them.
- The id of a world. The journal holds a key for each world today, and the texts call it the "world key". #905 makes that key the id of the world, and changes the words then.
- The id of a device and `mu device rename`: #906. The glossary entry "device" stays as it is until then.
- The id of a block: #907.
- The id and the name of a surface: #751.
- The titles of 56 scenarios that say "id" for a name. OpenSpec cannot rename a scenario in a delta, so the titles stay. `design.md`, D4, holds the list and the choice for later.
- Stored data. This change edits no format, so it ships no migration.

## Choices that the owner notices

- The help of `mu world`, `mu layout` and `mu world import`, and the help of the client commands, say "name" and never "id".
- An error names the kind of name: "world name", "block name" in the hint of an argument, and "a name" in the errors of a layout line.
- The usage line of a verb shows `<WORLD>` or `<BLOCK>`, and no longer `<ID>`. The hidden flag `--fake-world` shows `WORLD=env:NAME`.
- The command reference shows `<block name>` for the argument of a block command, as the registry does. The guides show `<world>`, `<block>`, `<script>` and `<name>` in place of `<id>`.
- The glossary says "Do not say: id" for a chosen name. The entries "game", "character", "world", "block" and "output" change with it.
- The new decision page states that mu writes an id as 26 characters in upper case, that the short form is the last 8 characters, and that a person sees an id only on request.
- Untested items: the words of the docs pages and of the specs. A read checks them, and no test does. Eight texts of mu get a test with their exact words. One test reads the help text and the argument word of each entry of the command registry, and one test reads the help of each verb under `mu world` and `mu layout`. The other texts of D5 get no test of their own.
- Still "id" after this change, on purpose: each machine key of the list above, and the titles of 56 scenarios.

## Where the change differs from the convention of the field

- The rule itself is the convention. Docker, Kubernetes and git hosting each keep a fixed id apart from a name that a person can change.
- The short form of an id is its last 8 characters. Git and Docker show the first characters. A ULID starts with its time, so the first characters of two ids from the same minute are equal, and the last characters are the random part.
- mu shows no id unless a person asks. Docker and Kubernetes show an id in their default lists.

## Documentation pages

This change adds the concepts "id" and "name" that a player meets. It adds no command and no verb, and it adds no word to the dictionary of the commands in `crates/mu-tui/src/dictionary.rs`.

- Glossary: `docs/src/content/docs/glossary.md`.
- New decision page: `docs/src/content/docs/decisions/ids-and-names.md`.
- Decision page Command names, rule 4: `docs/src/content/docs/decisions/command-names.md`.
- Command reference: `docs/src/content/docs/guides/commands.md`.
- Guides: `client.md`, `configuration.md`, `layouts.md`, `journal-backup.md` and `secrets.md` under `docs/src/content/docs/guides/`.
- Start pages: `client.md`, `first-run.md` and `first-world.md` under `docs/src/content/docs/start/`.
- Other clients: `atlantis.md` and `tinyfugue.md` under `docs/src/content/docs/other-clients/`.
- Architecture: `docs/src/content/docs/architecture/server-and-clients.mdx`.
- Decision pages: `concurrent-worlds.md`, `configuration-ownership.md`, `journal-storage.md`, `layout-model.md` and `world-type-profiles.md` under `docs/src/content/docs/decisions/`.

## Capabilities

### New Capabilities

- `ids-and-names`: the words that mu uses for an id and for a name, and later the id of a world, of a device and of a block.

### Modified Capabilities

Each capability below changes only its words. "id" becomes "name" for the name of a world, of a block, of a line rule or of a script.

- `client-commands`, `command-completion`, `entry-view`, `layout-editing`: the name of a block as an argument.
- `client-layout`: the name of a block, and the name of a world in a list of worlds and in a tab label.
- `client-model`: the name of the block of a pane, and the name of an output as an argument.
- `client-overlay`, `client-statusline`, `search-view`, `terminal-client`, `output-pane`: the name of a world on the screen.
- `config-store`: the name of a world as a key of `[world-layouts]`, and the name of a block in a rename.
- `device-presence`: the name of a world in a position.
- `event-journal`, `journal-backup`, `journal-migration`: the name of a world beside its key.
- `line-rules`, `lua-scripts`, `mux-commands`: the name of a rule and of a script.
- `line-search`, `player-names`: the name of a world in a call and in a match.
- `world-config`: the name of a world, of a rule and of a script.
- `world-editing`, `world-import`, `world-rename`, `world-sessions`: the name of a world.

## Impact

- Code: string texts in `crates/mu-cli`, `crates/mu-config`, `crates/mu-core`, `crates/mu-model` and `crates/mu-server`, and the description of one field in the two JSON schemas of the backup. No type, no function and no field changes.
- Tests: four tests hold a text that changes. Four tests that exist get a new text in their list, and six new tests hold the other scenarios of `ids-and-names`.
- API, stored data, configuration files: no change.
- Docs: the pages of the list above, and one change note of the kind Changed.
- Other work: #888 edits the words of some of the same requirements. The change that lands second writes its deltas again from the new `main`.
