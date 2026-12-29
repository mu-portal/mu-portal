# Design

## Context

See `proposal.md` for the reason. `explore.md` holds the facts (F1 to F40), the choices (C1 to C21) and the risks.

The state of the code:

- Eleven requests name a world that exists by a text field, and the server turns that text into a world name (F1, F6).
- The server keeps its worlds by the name. `Portal::listed` gives each listed world with its name and its id, and `Journal::worlds` gives the name for each id that the journal knows (F8).
- The remove and the rename of the store take the lock `reload` inside the store, so a handler cannot hold it (F39).
- The client library has 11 calls that take a world name, and its spans hold only the name (F24).
- The client core and the terminal client keep each state of a world by the name (F19, F22). The client core has no code for a rename (F20).
- The schema marks a removed field with `reserved`, and tests hold the number of a field (F11).

The constraints K1 to K13 of `explore.md` bind each decision. The most important ones are: a person types a name (K5), the change stores nothing new (K8), and the steps of a rename and of a restore do not change (K10).

## Goals / Non-Goals

**Goals:**

- One way for a handler to find its world from an id, with one error for each case.
- The rules of a request are in the schema, and one helper checks them.
- One type for the id in each client, so that a name does not fit where an id belongs.
- Two parts that each leave a working build.

**Non-Goals:**

- A check of an answer against rules. A client trusts the server.
- A cache for the read from an id to a name. A server has tens of worlds.
- A handshake of versions between a client and a server.
- A change of a step of a rename, of a restore or of the journal.

## Decisions

### D1: The fields of the requests

Each request that names a world that exists gets a text field `world_id` with a new number. The old field `world`, or `current_world`, is reserved by its number and by its name. A choice with no world is a `oneof` whose second member is an empty message. An empty message has no value that a client can set wrong, which a `bool` has.

| Request | New field | Number | Reserved |
|---|---|---|---|
| `SendRequest` | `world_id` | 3 | 1, `world` |
| `RecordTypedRequest` | `world_id` | 3 | 1, `world` |
| `ConnectRequest` | `world_id` | 2 | 1, `world` |
| `DisconnectRequest` | `world_id` | 2 | 1, `world` |
| `RefreshPlayerNamesRequest` | `world_id` | 2 | 1, `world` |
| `RemoveWorldRequest` | `world_id` | 2 | 1, `world` |
| `RenameWorldRequest` | `world_id` | 3 | 1, `world` |
| `SetWorldPasswordRequest` | `world_id` | 3 | 1, `world` |
| `SearchLinesRequest` | `oneof scope`: `world_id`, `each_world` | 8, 9 | 1, `world` |
| `GetSecretStoreRequest` | `oneof scope`: `world_id`, `general` | 2, 3 | 1, `world` |
| `ReportPresenceRequest` | `oneof current`: `current_world_id`, `no_current_world` | 6, 7 | 4, `current_world` |

`ReadPosition` keeps its fields. A report fills its `world_id`, number 4, and leaves `world` empty. An answer fills both, as today.

`AddWorldRequest.world`, `RenameWorldRequest.new_world`, `EditLayoutRequest.world`, `SaveLayoutRequest.key`, `UseLayoutRequest.key` and each pattern of `worlds` do not change. The lists `live_worlds` keep names.

Alternatives: the old number with the new meaning needs no rule for an older client, because a name is never an id (F12). The owner refused it on 2026-12-28: it changes the meaning of a field in place, against the guide of the protocol (F33). A deprecated old field beside the new one keeps a dead field in each request.

### D2: The rules are in the schema

Each field `world_id` of D1 that is not in a `oneof` has the rules `(buf.validate.field).required = true` and `(buf.validate.field).string.ulid = true`. Each `world_id` in a `oneof` has the rule `string.ulid`, and each `oneof` of D1 has `(buf.validate.oneof).required = true`. `ReadPosition.world_id` has `required` and `string.ulid`. Only a request is checked, so an answer needs no change.

No rule `required` stands on a number, a `bool` or an enum, because the generator does not enforce it there (F37).

The file `buf/validate/validate.proto` of protovalidate comes into the repository at `crates/mu-proto/proto/buf/validate/validate.proto`, with its license header. The schema imports it. A copy in the repository keeps the build free of a download.

### D3: The build makes the validators

The build script of `mu-proto` makes the validators with the library of the crate `protoc-gen-protovalidate-buffa`, as the trial did (F36):

1. `connectrpc-build` compiles the schema as today, and also writes its descriptor set with `emit_descriptor_set`.
2. The script decodes that set with `buffa-codegen`, and gives it to `scan::gather` and `emit::render_with_options` of the generator.
3. The script writes the validators into `OUT_DIR`, and `crates/mu-proto/src/lib.rs` includes them in the module of the generated types.
4. The script reads `compile_error` of each message that `scan::gather` gives, and fails the build for a message that has one. It also fails the build if the text of the validators holds `__cel_runtime_error__`. A rule that the generator cannot build then stops the build, and not a call (F37). The script does not search the text for `compile_error`, because the validator of a message with a message inside always holds that name.

The trial used one file for each package. If the layout of today, with `include_file`, cannot take the validators beside the types, the build moves to one file for each package. The public names of `mu-proto` do not change in both cases.

The crate `protovalidate-buffa` comes with no default feature. Its feature `connect` and its macro need `connectrpc` 0.9, and the workspace has 0.10 (F35).

Alternative: the plugin binary of the generator, with `protoc`. It needs one more tool in `mise.toml` and a second `protoc` run. The library needs neither.

### D4: One helper checks a request

`mu-proto` gives one function that checks a request against its rules. It gives each broken rule as the path of the field and the id of the rule, and never a value. `mu-proto` gives the trait of the validators again under its own name, so `mu-server` needs no new crate.

`mu-server` has one function, `checked`, that calls it and makes the error:

`invalid_argument`: `the request does not fit this server (<field>: <rule>). The client and the server can be different builds of mu.`

Each handler of a request of D1 calls `checked` as its first step inside `traced`, before it reads a field. The handler of `ReportPresence` calls it for each message of its stream. The check of the scope still runs before the handler (F9), so a caller with the wrong scope gets `permission_denied` first.

Alternative: the macro `#[connect_impl]` of the crate. It needs the feature `connect` (D3), and it skips a handler that it does not know with no error (F37).

### D5: A handler finds its world by the id

`mu-server` gets one function for each handler of D1. It replaces `world` and `named_world` of `crates/mu-server/src/service.rs`:

1. It reads the text as a ULID with the crate `ulid`. `checked` already refused a text that is no ULID. A text in lower case gives the same id.
2. It takes the name of that id from one function of `crates/mu-server/src/service.rs`, which gives the listed names by their id from one read of `Portal::listed`. The read of a report (D8) calls the same function, so one rule says which world an id names.
3. If no listed world has the id, the error is `not_found`. The function asks `Journal::worlds` for the name of the id. With a name, the message is `unknown world "<name>"`. With no name, it is `unknown world "<id>"`, with the id in upper case.

The handler then works by the name, as today. `RemoveWorld` and `RenameWorld` now give `not_found` for an id that the server does not list. Before, they gave `invalid_argument` for an unknown name.

`SearchLines` with `each_world` reads each world of the journal, as an empty `world` did. `GetSecretStore` with `general` gives the answer that a request with no world gave.

`crates/mu-core/src/world_ids.rs` gets no new function (K10). The read is one pass over the listed worlds. The read of `Journal::worlds` runs only for an error.

### D6: The store compares the id under its lock

`remove_world` in `crates/mu-server/src/store/worlds.rs` and `rename_world` in `crates/mu-server/src/store/rename.rs` take the id that the request holds. After the store has its lock `reload`, and before its first check, it compares that id with `portal.ids().held(&name)`. If they differ, the call ends with a new case of `WriteError`, and the handler makes `not_found` with `unknown world "<name>"` from it. The owner allowed this check below the handlers on 2026-12-28 (C13). No step of a remove, of a rename or of a restore changes or moves.

`remove_world` takes the id as an option. The API always gives one. With none, the store removes by the name, as today. The requirement "mu world remove deletes the character file" of the spec `world-editing` keeps a scenario of the store for a file that the server does not list, and its test keeps that path.

`SetWorldPassword` and `GetSecretStore` have no step in the store. Their handler finds the name (D5). One function of `crates/mu-server/src/service.rs` takes the name and the id of the request, reads the world of that name from the store, which waits for the lock `reload`, and then compares the id of the name again. A mismatch is `not_found` with `unknown world "<name>"`. Both handlers call this function, and a test calls it with an id that the name does not have.

Alternative: the handler alone, with no check below it. Two queued calls of another client can then give the name to another world, and a remove deletes that world (R6).

### D7: The fields of a server span

- A request that `checked` refused records no world.
- The handler of `ReportPresence` records no id and no name of a world, as the requirement "The telemetry holds no presence" of the spec `telemetry` says for a current world.
- A handler records `mu.world.id` one time, with the id in upper case.
- A handler records `mu.world.name` only for a listed world.
- The handlers of `RemoveWorld` and `RenameWorld` record the id after the store answered: the id of `WorldRemoved` or `WorldRenamed` for a success, and the id of the request for a failure. The handlers of `SetWorldPassword` and `GetSecretStore` record it after the read of the store and the second compare of D6. This is the third finding of the review of `world-id`.

Review alone covers the order of the last item. Both orders give the same span, so no test can tell them apart.

### D8: A report of the presence

`report_of` in `crates/mu-server/src/presence/api.rs` reads the id of the current world and the id of each position. It finds each name with the function of D5, with one read of `Portal::listed` for each message. It ignores an id that the server does not list, as it ignores an unknown name today. `no_current_world` gives a record with no current world.

A message that breaks a rule ends the call with `invalid_argument` (D4), and the server takes no value of that message. The values of the messages before it stay.

### D9: The type of the id in the client library

`mu-client` gets `WorldId` in a new file, `crates/mu-client/src/world_id.rs`. It holds a `Ulid`. If the crate `ulid` reads a text and writes the same text again, that text gives a `WorldId`. Each other text gives none. So it refuses lower case and a first character above `7`, which the crate reads (F13). It gives its text of 26 upper-case characters. It is `Copy`, and it can be the key of a map.

`mu-client` gets `NamedWorld`, with the id and the name of one world. Each call that names a world that exists takes a `NamedWorld`. The request holds the id. The span holds both (D15). A person reads the name in an error of the client.

`PortalClient` gets one call that reads the list of the worlds and gives the `NamedWorld` of exactly a given name, or none. `Sends` and `PresenceState` keep a world by `WorldId`.

Alternative: the type in `mu-model`. `mu-model` cannot use `ulid` (F27), and `mu-cli` needs the type with no client core.

### D10: The client model interface

`mu-model` gives `WorldId` and `NamedWorld` of `mu-client` again, so `mu-tui` needs no new crate. These parts of `crates/mu-model/src/edge.rs` and `crates/mu-model/src/core.rs` change:

- `Owner::World` holds a `WorldId`. `Owner::Worlds` keeps its patterns, and `CLIENT_OWNER` does not change.
- `TabKey.world`, the world of a tab, `Snapshot.focus`, `Seen.focus` and `Seen.worlds` hold a `WorldId`.
- `WorldInfo.id` is a `WorldId`, and no option. `WorldInfo.name` stays.
- `Held.world` and `Returned.world` hold a `WorldId`. `ReturnedFor` and `FoundLine` hold the `WorldId` and the name, because their world can be one that the list does not hold.
- Each method of `Core` that takes a world takes a `WorldId`: `send_paced`, `history`, `older`, `newer`, `walk_to`, `search`, `around`, `around_newest`, `quote` and `quote_plan`.
- `Snapshot` gets one method that gives the `WorldInfo` of a `WorldId`.
- The part of the worlds gets the moves of D11: each one holds a number, the id before and the id after. This is the form of `PaneSwap` in the layout, which gives each rename of a block with a number, so that a client applies each one one time.
- A `Command` keeps the name that the person typed, and `LayoutUseWorld` keeps its key.

The later Mac app reads the same interface, so it gets the id and the name of each world from the first day (K4).

### D11: The client core keeps its state by the id

The session of `crates/mu-model/src/state/session.rs` and each state beside it have `WorldId` as their key. A world holds its name. The core applies a list in this order:

1. An entry whose id is no `WorldId` is not listed. The core shows one warning for a list with such an entry: `the server gave no id for a world, because it runs an older version of mu; start the server again`. The part after the comma is one constant of `mu-client`, beside `WorldId`. `listed_entry` of `crates/mu-cli/src/world.rs` builds its text from the same constant, and its text does not change.
2. An entry with a held id updates the name and the state of that world. This is a rename.
3. An entry with a new id and the name of an open world moves that world to the new id. This is the case after a restore (C7).
4. Each other entry is a new world.
5. A held world whose id the list does not hold leaves the list, as today.

A world is open after a Reset. After a restore, each stream of the events ends, and the client gets a Reset before the events and the list of the other journal (F16). At a Reset, the core marks each world that it holds as open. An event or an entry of a list that names the id of an open world ends that state for the world, and the first list that the core applies after the Reset ends it for each world. An open world that this list does not hold leaves, as step 5 says. With no Reset, no world is open: a new id with the name of a held world is then a new world, as after a rename, a remove and an add of the old name.

The core puts an event to the world of `Event.world_id`. An event with an id that the core does not hold and the name of an open world moves that world to the id, as step 3 does, so the order of the events and the list after a restore does not matter. An event with another id that the core does not hold makes a world that is not listed, with the name of the event, as an event of an unknown name does today. An event whose id is no `WorldId` is dropped.

A move changes the key of each state that the core holds for the world: its place as the current world, its tab, its layout, the texts that wait and the texts that came back. The lines and the input history are empty after the Reset, and the replay fills them under the new id. The core adds one move to the part of the worlds (D10).

The parts that need a name read it from the world: the choice of a layout by `[world-layouts]`, a pattern of `worlds`, the order of the worlds, a label, and the argument of a command and its completion (F23). When a name changes, the core chooses the layout of the world again by the new name.

The core has no state for "the current world left for a moment". A list in the middle of a rename hides the world and makes the next world the current world, as the requirement "A world that leaves the list leaves the screen" of the spec `terminal-client` says for each world that leaves.

### D12: The requests of the client core

In the first part, `crates/mu-model/src/calls.rs` sends the name of the world, which each effect holds beside the id. In the second part, it sends the id (D9). A search of each world sends `each_world`, and a report with no current world sends `no_current_world`.

When a call that names a world fails with `not_found`, the core shows `<name>: the server no longer lists this world`, with the name that it holds for the id, and not the message of the server. The owner chose a text of the client with the name (C5), and the message of the server can hold an id. For the rest, the core handles the refusal as today, and then asks for the list of the worlds. The calls are `Send`, `RecordTyped`, `Connect`, `Disconnect`, `RefreshPlayerNames` and `SearchLines` for one world. `ControlError::Refused` of `crates/mu-model/src/input.rs` and the error of a search keep the code of the refusal, so the core knows a `not_found` of each of these calls. A refusal with another code shows the message of the server and asks for no list.

### D13: The terminal client

The model of `mu-tui` keeps each state of a world by `WorldId`: the editors, the edits, the scroll places and the search view. To draw, it reads each name from the snapshot. It applies each move of a world that it did not see yet, as `follow_swaps` of `crates/mu-tui/src/model.rs` applies each rename of a block: the editors, the edits and the scroll places of the id before go to the id after. A test builds a world through the shared helpers of `crates/mu-tui/tests/support/mod.rs` and `crates/mu-tui/tests/support/client.rs`, which give each test world a fixed id.

### D14: The verbs

`mu world remove`, `mu world rename` and `mu world password-set` already read the list of the worlds before their call and drop the answer (F25). They now use the call of D9 and keep the `NamedWorld`. For a name with no listed world, the verb makes no other call, prints `<name>: the server lists no world of this name` on stderr, and exits with the status 1. A server with no configuration directory lists no world, so a remove or a rename there prints this text, and only an add still says that the directory is missing.

### D15: The span of a client call

`call_span` of `crates/mu-client/src/telemetry.rs` takes the `NamedWorld` of the call and records `mu.world.id` and `mu.world.name`.

### D16: The users of the API outside the workspace checks

- `mu-fake-server` is a fake game. It uses no crate of the API and does not change (F28).
- `FakeServer` of `crates/mu-client/src/fake.rs` is in the workspace checks. It reads the id of a request.
- `spikes/native-log` gets the new calls. A task builds it and `spikes/mldsa-handshake` with `cargo build --manifest-path <spike>/Cargo.toml --locked`. No CI step builds a spike, so this build is a task and no test. The spikes share `spikes/Cargo.lock`, which holds the crates of `mu-proto` and `mu-client`. The task that adds a crate to one of them writes that file again.

### D17: Two parts

- Part 1, `Part of #924`: D9 without the change of a request, D10, D11, D12 for the first part, and D13. No file of `mu-proto` and of `mu-server` changes. A client of this build works with each server since the change `world-id`.
- Part 2, `Closes #924`: D1 to D8, the requests of D9 and D12, D14, D15, D16 and D18.

Each part gets its change note and its own checks. Part 2 starts from the `main` that holds part 1.

### D18: The new crates

`[workspace.dependencies]` gets `protovalidate-buffa = "=0.9.3"` with no default feature, `protoc-gen-protovalidate-buffa = "=0.13.2"`, and `buffa-codegen` at the version of `buffa`. The list of `mu-proto` in `crates/mu-cli/tests/workspace_boundary.rs` gets the three names. `cargo-deny` checks their licenses and their duplicates with `deny.toml`. `protovalidate-buffa` needs `fluent-uri`, which needs `borrow-or-share` under the license `MIT-0`. `deny.toml` allows that license for that one crate. The owner allowed this exception on 2026-12-28.

The validators need the same minor version of `buffa` as the generated types. So an update of `buffa` waits for a release of these crates that fits (R4). The file `renovate.json` puts `buffa`, `buffa-codegen`, `connectrpc`, `connectrpc-build` and the two new crates in one group, so that they move in one pull request.

A static security review read these versions on 2026-12-28 and found nothing hostile (F37). The exact versions keep a later release out until a person reads it.

## Risks / Trade-offs

- [The generator fails on the real schema, or lets an older request pass] → The trial built the whole schema and refused the requests of an older client (F36). The first tasks of part 2 run the same check in the workspace.
- [A later release of the validator crates is hostile, or stops] → Exact versions, the committed lock file, and a small use. If the crates stop, `mu-proto` can check the two rules by hand.
- [An update of `buffa` waits] → Accepted by the owner (R4). The update of `buffa` already fails today for another reason (F38).
- [A new client on an older server gets an unclear error] → Accepted by the owner (C3).
- [The change of the interface touches about 200 places] → Part 1 is a change of types with no change of a request. The compiler finds each place, and the shared test helpers hold most test worlds (F30).
- [#923, #906 and #932 change the same requests next] → Each new field of D1 leaves the numbers after it free, and no field here names a device or a stream.
- [The current world moves during a rename] → Named in the proposal and under Not covered. A rename that keeps the world listed is work of the store.

## Requirement map

| Requirement | Decision |
|---|---|
| The API gives the id of a world beside its name | D1, D8 |
| A request names a world that exists by its id | D1, D5 |
| The server refuses a request that breaks a rule of the schema | D2, D3, D4 |
| A call for an id that the server does not list fails with not_found | D5 |
| A call of the store changes only the world of its id | D6 |
| A mu verb finds the id for a typed name | D9, D14 |
| A command reaches only its world | D5 |
| A search reads one world or each world | D1, D2, D5 |
| SearchLines gives the lines that match | D1, D2 |
| The exclude patterns of a world drop its lines | D5 |
| RecordTyped refuses a bad request | D5 |
| A remove refuses a world that it cannot remove | D4, D5, D14 |
| A world call needs a configuration directory | D14 |
| A rename refuses a server that cannot do it | D14 |
| The server ignores a position that it cannot use | D8 |
| A report says what its current world is | D1, D2, D8 |
| A span for each API call | D5, D7 |
| The telemetry holds no presence | D7, D8 |
| The telemetry of the server names a world by its id too | D7 |
| The span of a call carries the id of its request | D7 |
| The client library makes a span for each call | D15 |
| The id of a world is a type of the client library | D9 |
| The client library finds a listed world by its name | D9 |
| A snapshot gives the id of each world | D10, D11 |
| The core keeps the state of a world by its id | D10, D11 |
| A world keeps its state when a Reset gives its name another id | D10, D11 |
| A rename that gives another layout ends a layout edit | D11 |
| A list from before a Reset moves a world or changes nothing | D11 |
| The texts and the swaps of a world follow its move | D10, D11 |
| A command takes the name of a world | D10, D11 |
| The core names a world by its id in each request | D12 |
| The core searches the journal for a client | D12 |
| The core reads the list again after an unknown id | D12 |
| The screen follows a rename of a world | D13 |
| The screen keeps a world whose name gets another id | D13 |

## Reuse

- `crates/mu-client/src/world_id.rs` (new): a checked text type, as `crates/mu-config/src/world_name.rs` is one, with the crate `ulid` of `Cargo.toml`.
- `crates/mu-proto/proto/buf/validate/validate.proto` (new): the file of protovalidate, with no change.
- The validators in `crates/mu-proto/build.rs`: the build of today in the same file, and the library of the generator.
- The numbers of the new fields: the tests `the_renamed_fields_keep_their_numbers` and `the_field_world_id_keeps_its_number` in `crates/mu-proto/src/lib.rs`.
- The read from an id to a world: `Portal::listed` in `crates/mu-core/src/portal.rs`, and the functions `world` and `named_world` in `crates/mu-server/src/service.rs`, which it replaces.
- The compare in the store: the read `portal.ids().held` that `crates/mu-server/src/store/worlds.rs` and `crates/mu-server/src/store/rename.rs` already make under the lock.
- The read of a report: `report_of` in `crates/mu-server/src/presence/api.rs`.
- The call that finds a world by its name: `list_worlds` in `crates/mu-client/src/client.rs`, and the read of the list that `crates/mu-cli/src/client.rs` makes for each world verb.
- The text of a verb for a server that gives no id: `listed_entry` in `crates/mu-cli/src/world.rs`. Its cause and its advice become one constant of `mu-client`, which the warning of the core also uses.
- The moves of a world: `PaneSwap` in `crates/mu-model/src/edge.rs`, and `follow_swaps` in `crates/mu-tui/src/model.rs`.
- The span of a client call: `call_span` in `crates/mu-client/src/telemetry.rs`.
- The warning for an unknown name: `crates/mu-model/src/texts.rs`.
- The test worlds: `crates/mu-model/tests/support/mod.rs`, `crates/mu-tui/tests/support/mod.rs`, `crates/mu-tui/tests/support/client.rs` and `crates/mu-cli/tests/support/process.rs`.

## Invariants

- I1: A request that breaks a rule of the schema changes nothing and reads no world. Enforced: `crates/mu-server/src/service.rs`. Test: `each_call_with_a_required_id` in `crates/mu-cli/tests/worlds.rs`.
- I2: The message of a refused request holds no value of the request. Enforced: `crates/mu-proto/src/lib.rs`. Test: `a_password_stays_out_of_the_message` in `crates/mu-cli/tests/worlds.rs`.
- I3: A `WorldId` holds only the text that mu writes for a ULID. Enforced: `crates/mu-client/src/world_id.rs` (new). Test: `a_text_in_lower_case` in the test module of that file.
- I4: A remove and a rename of the store change only the world whose id the request holds. Enforced: `crates/mu-server/src/store/worlds.rs`, `crates/mu-server/src/store/rename.rs`. Test: `a_remove_for_an_id_that_the_name_no_longer_has` in `crates/mu-server/tests/store.rs`.
- I5: No removed field gives its number to a new field. Enforced: `crates/mu-proto/proto/mu/v1/portal.proto`. Test: `the_id_fields_have_their_numbers` in `crates/mu-proto/src/lib.rs`.
- I6: A span holds no text that broke a rule. Enforced: `crates/mu-server/src/service.rs`. Test: `a_text_that_is_no_id` in `crates/mu-cli/tests/telemetry.rs`.
- I7: The client core lists no world without a `WorldId`. Enforced: `crates/mu-model/src/state/session.rs`. Test: `a_server_that_gives_no_id` in `crates/mu-model/tests/snapshot.rs`.
- I8: A password call works only on the world whose id the request holds. Enforced: `crates/mu-server/src/service.rs`. Test: `a_password_call_for_an_id_that_the_name_no_longer_has` in the test module of that file.
- I9: A span of `ReportPresence` holds no id and no name of a world. Enforced: `crates/mu-server/src/service.rs`. Test: `a_report_leaves_no_trace_in_the_export` in `crates/mu-cli/tests/telemetry.rs`.
- I10: After a Reset, a held world whose name gets another id keeps its place as the current world, in each order of the events and the list. Enforced: `crates/mu-model/src/state/session.rs`. Test: `a_restore_with_events_before_the_list` in `crates/mu-model/tests/world_ids.rs`.

## Not covered

- A client of the new build on a server of an older build. The server cannot check a rule, so a line fails with `unknown world ""`, and a search of one world reads each world. The owner accepted this (C3).
- The current world during a rename. The server lists the world under no name for a moment, so the current world of a client can move to the next world. The client does not return alone.
- A rename between the read of the list by a verb and its call. The verb sends the id of the typed name. If another client gave that world a new name in between, the verb still acts on that world.
- A rename between the read of the store and the write of the secret in `SetWorldPassword`. This window exists today, and the store has no step for a password.
- The order in which a handler records the id of its span. Review alone covers it (D7).
- A client of an older build after a refused report. Whether and how often it tries again is a behavior of that build.
- An answer that breaks a rule. Only a request is checked.
- The build of the two spikes in CI. A task builds them one time.
- A list that gives a held name another id with no Reset before it, after a restore. The server ends each stream at a restore (F16), so the client gets the Reset first. If it did not, the world is a new world, and the typed text of the old one goes.
- A search hit or an event of a world that the client does not list. It shows with the name that the answer gives, as today.
- The label of a line in a pane that shows more than one world. A line keeps the name of the world that its event came with, so a line from before a rename shows the old name.
