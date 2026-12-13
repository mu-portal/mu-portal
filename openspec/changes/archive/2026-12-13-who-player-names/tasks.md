# Tasks

## 1. Streams and configuration

- [x] 1.1 Add the internal stream `__player_names` to `mu-config`: the constant, the constructor for stored names in the reader of the wire and of the file journal, the refusal in `RuleState::hooked`, and globs that skip internal names, with: unit tests of the stream names and of a journal file that reads the stream back, the rule scenario in `mu-cli/tests/world_config.rs`, and the hook and capture scenarios in `mu-core/tests/scripts.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-config -p mu-core -p mu-cli --locked`. Covers: An internal stream belongs to mu
- [x] 1.2 Add `names.who` to `Names`: the layer fields, the merge, the checks, `mu world show`, with the tests of a part of the table, a row with no group and a changed field in `mu-cli/tests/world_config.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: A world describes the list of its game

## 2. Reading a reply

- [x] 2.1 Add the block reader `mu-core/src/who.rs` with unit tests of the first line, the rows, the last line, both sides of 500 lines and of 10 seconds, and the guarded match shared with the name patterns. Make sure that they pass. Verify with `cargo nextest run -p mu-core --lib --locked`. Covers: A reply has limits
- [x] 2.2 Use the reader in the name finder for typed and hidden replies, carry the row names in the new event field `listed_names`, and print them in `mu world match --names`, with the tests of a typed list and a row outside a list. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The rows of a list give names

## 3. The session and the call

- [x] 3.1 Send `command` after the login, tag the reply lines, skip hooks and rules, with session tests for each scenario of the connect, the hidden reply, a late reply and a drop in a reply. Make sure that they pass. Verify with `cargo nextest run -p mu-core --test player_list --locked`. Covers: mu asks for the list after a connect; The reply of a hidden command goes to an internal stream; A reply has limits
- [x] 3.2 Add `Command::RefreshPlayerNames`, the call `RefreshPlayerNames` and its errors, with tests of a request, a world with no list, a second request and a request after a silent game, on both sides of 10 seconds. Make sure that they pass. Verify with `cargo nextest run -p mu-core --test player_list --locked`. Covers: The client can ask for the list again

## 4. The client

- [x] 4.1 Add `/refresh-player-names`, drop internal streams from the missing-output notice and the `*` mark, with client tests of each, the `*` mark for a world out of focus, with a line of `main` as the control. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: The client can ask for the list again; An internal stream belongs to mu
- [x] 4.2 Keep the two ranks of names, with tests of a met name before a later list, a listed name then met, a met name then listed, the bound of 1000 with both kinds, and a person before the first page. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: Names of a list rank after met names

## 5. Built-in types and documentation

- [x] 5.1 Read the `WHO` format strings in the source of each server, then set `names.who` in the four type files other than `evennia.toml`, with one stock reply of each in a test. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The built-in types describe their lists
- [x] 5.2 After the Evennia page forms change merges, rebase, set `names.who` in `evennia.toml` with its stock reply in the same test, and describe `names.who`, the command and the internal stream in the configuration guide. Make sure that the test passes; review alone covers the guide. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The built-in types describe their lists
- [x] 5.3 Run every check. Make sure that it passes. Verify with `mise run check`. Covers: none
