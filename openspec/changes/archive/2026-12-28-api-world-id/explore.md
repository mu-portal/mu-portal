---
name: api-world-id
mode: full
status: adopted
recall: done
---
# Exploration: api-world-id

## Problem

Question: How does each request of the API name a world by its id, and how does each client keep its state by that id, so that a rename moves no state of a client and a person still types only a name?

Why: Since #905, each world has an id and each answer of the API gives it beside the name. But each request still names a world by its name, and the client core and the terminal client keep the lines, the input history, the current world and the focus by the name. So no client uses the id, and a rename still moves the state of each client. The owner decided on 2026-12-27 that each request takes the id: an id that no request uses does no work. Issue #924 tracks the work. It is the second of the chain #905, #924, #923, #906, #907, #751 and #449.

If nothing is done: The id stays a value that a client only shows. A rename keeps moving the state of each client, and a client that misses the change keeps a dead name. The changes of the surfaces (#751) and of the world tabs (#449) must store the name of a world, or wait.

- K1: An id comes from the system and never changes. A name comes from a person. (Sean, 2026-12-26, decisions/ids-and-names.md)
- K2: Each request that names a world that exists takes the id of the world. A request that holds a new name, a key of the configuration or a pattern keeps the name. (Sean, 2026-12-27, choice C4 of the exploration `world-id`; issue #924, Ask 1 and 2)
- K3: Each answer keeps the id and the name, as #905 gives them. (issue #924, Ask 3; choices C9 and C13 of the exploration `world-id`)
- K4: The client core keeps its state by the id and shows the name. The terminal client and the later Mac app use one client model interface, so a new field or type of that interface is a change for both. (issue #924, Ask 4; engram k8z6psssy9)
- K5: A person types a name. No command takes an id, and a person sees an id only on request, in `--json` output. (Sean, 2026-12-26, decisions/ids-and-names.md; issue #924, Ask 5)
- K6: The spans of a client get `mu.world.id` beside `mu.world.name`. (issue #924, Ask 6)
- K7: No release exists, so the API can break. A client and a server of different builds still get a clear error. (Sean, task of 2026-12-28)
- K8: The change has no change of stored data. If it needs one, the work stops and the owner decides. (issue #924, Not in this change)
- K9: The id of a device and the id of a block are not in this change. #906 changes `ReportPresenceRequest` next, and #932 adds a field to `SearchLinesRequest`. This change makes no decision that they must undo. (issue #924; task of 2026-12-28)
- K10: The steps of a rename and of a restore in the store of the server, `crates/mu-core/src/world_ids.rs` and the old texts of `crates/mu-core/src/journal/file.rs` belong to #967 to #970 and to #923. This change calls the store from the handlers and changes nothing below them. (task of 2026-12-28)
- K11: Three findings of the review of `world-id` are part of the work: the client model keeps a text as an id only if it has the shape of a ULID, the id of a world is a type of its own in the client model, and the handlers of `RemoveWorld`, `RenameWorld`, `SetWorldPassword` and the password status record the id of their span after the wait for the lock of the store. (comment of issue #924)
- K12: Read a column or a field by its name, never by its number. (rule nqxggcyg05)
- K13: Reuse first: the crate `ulid` of the workspace gives the shape of an id. (rule 5rk42v8qs1)

## Parts

- The API: the fields of each request that names a world, and the error for a client and a server of different builds.
- The server: each handler finds its world by the id.
- The client library and the `mu` verbs: a typed name becomes an id before the call.
- The client core and the client model interface: the state by the id, and a type for the id.
- The terminal client: it holds a world by the id and shows the name.
- The three findings of the review of `world-id`.
- The users of the API outside the workspace checks: the fake server and the spike `spikes/native-log`.
- The pages, the specs and the change note.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | These requests name a world that exists by the text field `world`, number 1: `SendRequest`, `RecordTypedRequest`, `ConnectRequest`, `DisconnectRequest`, `RefreshPlayerNamesRequest`, `RemoveWorldRequest`, `RenameWorldRequest`, `SetWorldPasswordRequest` and `SearchLinesRequest`. `GetSecretStoreRequest.world` is `optional`. `ReportPresenceRequest.current_world` is `optional`, number 4. | crates/mu-proto/proto/mu/v1/portal.proto:320, :332, :343, :349, :355, :1082, :1097, :1117, :1129, :1195, :988 |
| F2 | `GetImageRequest` names no world. It holds `seq` and `url`, and the handler takes the world from the event. | crates/mu-proto/proto/mu/v1/portal.proto:1164, crates/mu-server/src/service.rs:1244 |
| F3 | `SaveLayoutRequest.key` and `UseLayoutRequest.key` hold a world name or the name of a game, and `EditLayoutRequest.world` holds a world name. Each one is a key of `[world-layouts]`. The server checks only the form of the key, so a key can name a world that does not exist. | crates/mu-proto/proto/mu/v1/portal.proto:611, :641, :653, crates/mu-server/src/store.rs:372 |
| F4 | `ReadPosition` is one message for a report and for an answer. It holds `world`, number 1, and `world_id`, number 4. The server reads no id of a report today. | crates/mu-proto/proto/mu/v1/portal.proto:971 |
| F5 | The API runs on `connectrpc` with `buffa`, with no JSON form. A field that the reader does not know is kept and not read, so no handler sees it. No stored file holds a request message. | Cargo.toml:48, Cargo.toml:52, crates/mu-proto/build.rs |
| F6 | A handler turns the text of `world` into a `WorldName`. A text that is no world name is `not_found` with `unknown world "<text>"`, and a name that the server does not list is `not_found` too. `RemoveWorld` and `RenameWorld` differ: both cases are `invalid_argument` there. | crates/mu-server/src/service.rs:996, :176, :188, :1770, :1798, crates/mu-server/src/convert.rs:18 |
| F7 | An empty `world` is no error in three calls. `SearchLines` then reads each world of the journal. `GetSecretStore` with no world gives the general answer. `ReportPresence` drops a value that it cannot use, with no error and no log. | crates/mu-server/src/service.rs:1041, :1836, crates/mu-server/src/presence/api.rs:119 |
| F8 | The server has no lookup from an id to a listed world. The registry of the portal and the applied set of the store have the name as their key, and `WorldIds` gives the id for a name. `Journal::worlds` gives each name by its id, also for a removed world. It copies its map under the lock of the journal and reads no disk. | crates/mu-core/src/registry.rs:47, crates/mu-core/src/world_ids.rs, crates/mu-core/src/journal.rs:519, crates/mu-core/src/journal/file.rs:1525 |
| F9 | The check of the scope runs before the server reads the body of a request. A caller with the scope `read` gets each name and each id from `ListWorlds`. | crates/mu-server/src/access.rs:268, docs/src/content/docs/decisions/api-access.md:81 |
| F10 | A client and a server have no handshake of a version. Only `mu server status`, `mu doctor` and the mise task `client` compare the builds, by the size and the time of the binary on the host. `mu world list --json` has a text for a server that gives no id: "the server gave no id, because it runs an older version of mu; start the server again". | crates/mu-cli/src/server_control.rs:273, crates/mu-cli/src/world.rs:194, docs/src/content/docs/contributing/build.md:116 |
| F11 | The schema marks a removed field with `reserved <number>` and `reserved "<name>"`. Two tests hold the number of a renamed field. No `buf` check and no lint of the schema runs. | crates/mu-proto/proto/mu/v1/portal.proto:479, :514, :900, :1060, crates/mu-proto/src/lib.rs:69, :90 |
| F12 | A world name holds a `/`. An id is 26 characters of the Crockford alphabet and holds none. So a text is never both the name and the id of a world. | crates/mu-config/src/world_name.rs:30, docs/src/content/docs/decisions/ids-and-names.md:54 |
| F13 | The decoder of the crate `ulid` 3.0.0 refuses only a wrong length and a wrong character. It takes lower case, and it takes a first character above `7`, so more than one text gives one id. | ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ulid-3.0.0/src/base32.rs:101 |
| F14 | After a removal, the journal keeps the row of the world, so the server can still give the name for the id. Another client gets only a higher count of the list changes. | crates/mu-server/src/store/worlds.rs:321, crates/mu-core/src/registry.rs:86 |
| F15 | A rename keeps the id. From its retire to its add, the server lists the world under neither name. Only the caller gets a `WorldChange` of the kind `renamed`. Another client gets a higher count of the list changes and no message with the two names. | crates/mu-server/src/store/rename.rs:192, :210, :617 |
| F16 | After a restore, each open `Subscribe` stream ends. The client subscribes again, reads another journal id in `Hello`, drops the lines that it holds and reads the list again. A listed name can have another id then, and the server no longer knows the id of before. | crates/mu-server/src/service.rs:2076, crates/mu-core/src/world_ids.rs:167, crates/mu-client/src/events.rs:396, crates/mu-model/src/server.rs:83 |
| F17 | `RemoveWorld` also removes a character file that the server lists no world for: a file with an error, or a file that a person wrote before a reload. Such a file has no world in `ListWorlds`, so a client has no id for it. `RenameWorld` and the two calls of the password need a loaded world. | crates/mu-server/src/store/worlds.rs:365, :520, crates/mu-server/src/store/rename.rs:280, openspec/specs/world-editing/spec.md:201, :207 |
| F18 | The store reads the id of its world while it holds its lock, and gives it back in `WorldAdded.id`, `WorldRemoved.id` and `WorldRenamed.id`. The handler of `AddWorld` records the id of its span from that result. The handlers of `RemoveWorld`, `RenameWorld`, `SetWorldPassword` and `GetSecretStore` record the name and the id before the wait for that lock. `Store::applied_world` gives no id. A second record of one field adds a second attribute to the span. | crates/mu-server/src/service.rs:981, :1736, :1773, :1804, crates/mu-server/src/store/worlds.rs:168, crates/mu-server/src/store/rename.rs:27, crates/mu-server/src/store.rs:1491 |
| F19 | The client core keeps each state by the name of a world: the list of the worlds and its order, the panes and their lines, the input history, the fills, the paced sends, the read positions, the searches and the notices. It stores the id of a world and gives it in the snapshot, and reads it nowhere. It takes the world of an event from `Event.world` and never from `Event.world_id`. | crates/mu-model/src/state/session.rs:18, :380, crates/mu-model/src/state/fill.rs:30, crates/mu-model/src/state/paced.rs:119, crates/mu-model/src/state/sight.rs:179, crates/mu-model/src/server.rs:211 |
| F20 | The client core has no code for a rename of a world. An attached client sees the old name leave the list and a new world come. The lines stay in the pane of the old name, and the current world moves to the next world of the list with a warning. | crates/mu-model/src/state/session.rs:467, crates/mu-model/src/server.rs:406, crates/mu-model/src/state.rs:598 |
| F21 | `World.learn` keeps each non-empty `World.id` of the server, with no check of its shape. `WorldInfo.id` and `World.id` are `Option<String>`. | crates/mu-model/src/state/session.rs:188, crates/mu-model/src/edge.rs:472 |
| F22 | `rg -n "world: (String\|&str\|Option<String>)" crates/mu-model/src crates/mu-tui/src` gives 103 lines in 21 files. About 100 more places hold a world name in another form, such as a key of a map or `Owner::World(String)`. `Owner` is in 14 source files of `mu-model` and 4 of `mu-tui`, and it is the key of a pane, the owner of a notice and the source of the prefix of a line at one time. `crates/mu-model/src/calls.rs` is the one file of `mu-model` that builds a request. | the `rg` command, crates/mu-model/src/edge.rs:34, crates/mu-model/src/calls.rs:178 |
| F23 | Some parts of the client core need the name of a world also after this change: the choice of a layout by `[world-layouts]`, a pattern of `worlds`, the order of the worlds, the label of a world tab, the argument of a command and its completion. A command finds its world by the exact name. | crates/mu-model/src/state/layout_set.rs:133, crates/mu-model/src/state.rs:953, crates/mu-model/src/state/session.rs:268, crates/mu-model/src/commands.rs:448 |
| F24 | The client library has 11 methods that name a world that exists, by `&str` or inside a request. `Sends` and `PresenceState` keep a world by its name. `call_span` records only `mu.world.name`. `list_worlds` exists, and no helper gives the id for a name. | crates/mu-client/src/client.rs:162, :251, :277, :298, :317, :371, :391, :499, :522, :548, :571, crates/mu-client/src/sends.rs:73, crates/mu-client/src/presence.rs:17, crates/mu-client/src/telemetry.rs:11 |
| F25 | Three `mu` verbs name a world that exists in a call: `mu world remove`, `mu world rename` and `mu world password-set`. Each one calls `ListWorlds` before its call already and drops the answer. No verb sends a line, connects or searches. The verbs of `mu layout` send a key of the configuration. | crates/mu-cli/src/world.rs:359, :419, :436, crates/mu-cli/src/client.rs:231, crates/mu-cli/src/layout_verb.rs:465 |
| F26 | Four client commands take a world name: `world-switch`, `world-connect`, `world-disconnect` and `players-refresh`. | crates/mu-model/src/commands.rs:92 |
| F27 | `mu-model` can use `mu-client`, `mu-config` and `mu-proto`. The list of the allowed crates has `ulid` for `mu-core`, `mu-client` and `mu-cli`, and not for `mu-model` or `mu-tui`. The public parts of `core.rs` and `edge.rs` hold owned values only. | crates/mu-cli/tests/workspace_boundary.rs:20, :63, crates/mu-cli/tests/source_rules.rs:72 |
| F28 | The crate `mu-fake-server` is a fake game. It uses no crate of the API. The one fake of the API is `FakeServer` of `mu-client`, behind the feature `fake`. It serves three calls, and `crates/mu-model/tests/drive.rs` is its one user. Both are in the workspace checks. | crates/mu-fake-server/Cargo.toml, crates/mu-client/src/fake.rs:37, crates/mu-model/tests/drive.rs:205 |
| F29 | The spike `spikes/native-log` is outside the workspace, and no CI step builds it. It uses `mu-client` by its path: it sends a line and connects by the name, lists the worlds, and compares `Event.world` with a name. The change `name-in-code` edited it and built it with `cargo build --manifest-path spikes/native-log/Cargo.toml --locked`. The spike `spikes/mldsa-handshake` uses `mu-client` too, with no call that names a world. The page for spikes says that a spike stays while a change depends on its evidence, and gives no rule for a change of the API. | spikes/native-log/src/lib.rs:162, :254, spikes/native-log/src/bin/nlog.rs:117, spikes/mldsa-handshake/src/main.rs:250, docs/src/content/docs/contributing/spikes.md, openspec/changes/archive/2026-12-27-name-in-code/tasks.md |
| F30 | About 93 calls of the tests of `mu-cli` name a world by a text through the client library. The tests of `mu-model` and of `mu-tui` build their worlds and events through shared helpers, with about 30 literals outside them. | crates/mu-cli/tests, crates/mu-model/tests/support/mod.rs:22, crates/mu-tui/tests/support/mod.rs:139 |
| F31 | Each event that a journal of this format stored holds the id of its world. The test `a_new_list_gives_another_id` holds that one name can get another id and stay the current world. | openspec/changes/archive/2026-12-28-world-id/design.md (D3), crates/mu-model/tests/snapshot.rs:55 |
| F32 | These sentences say that a request holds no id: the page `decisions/ids-and-names.md` line 48, `decisions/presence.md` line 46, `decisions/telemetry.md` lines 62 and 84, `architecture/server-and-clients.mdx` line 87, the spec `ids-and-names` line 104 and the spec `client-model` line 1947. Specs hold the code for an unknown world: `world-sessions` line 73, `line-search` line 104, `world-editing` line 207, `world-rename` line 181 and `telemetry` line 729. | docs/src/content/docs, openspec/specs |
| F33 | The guide of the protocol says: never use the number of a field again, and reserve the number of a deleted field. | https://protobuf.dev/best-practices/dos-donts/ |
| F34 | protovalidate has the rule `string.ulid`, the rule `required` and a required oneof. `string.ulid` takes lower case and refuses an empty text. | https://github.com/bufbuild/protovalidate/blob/main/proto/protovalidate/buf/validate/validate.proto (line 3997), https://protovalidate.com/schemas/standard-rules/ |
| F35 | The crate `protovalidate-buffa` 0.9.3 generates a `validate` function for each buffa message, from the rules of the schema. Its license is Apache-2.0 OR MIT, and its last release is of 2026-12-23. Its generator `protoc-gen-protovalidate-buffa` 0.13.2 is also a library that a build script calls. Its feature `connect` needs `connectrpc` 0.9, and the workspace has 0.10.0, so mu uses it with no default feature and calls `validate` itself. | https://github.com/mathematic-inc/protovalidate-buffa, https://crates.io/crates/protovalidate-buffa, Cargo.toml:52 |
| F36 | A trial crate built with `connectrpc-build` 0.10.0, `buffa` 0.9.2 and the two crates, with the generator in the build script. A `SendRequest` of an older client, with a name in the field 1, fails with `world_id: value is required`. A name in `world_id` fails the rule `string.ulid`. A search with no scope and a report with a position by name fail the rule `required`. A second run built the validators for the whole schema of mu with one rule on `SetWorldPasswordRequest`. The text of its error holds the field and the rule, and not the password. | a trial crate in the scratch directory of the session, `cargo test` on 2026-12-28: 4 passed with a small schema, and 1 passed with `crates/mu-proto/proto/mu/v1/portal.proto` |
| F37 | A static security review of the four crates at the tags of 0.9.3 and 0.13.2 found nothing hostile: no build script, no `unsafe`, no network and no subprocess. Its verdict is use with mitigations. The generator does not enforce `required` on a plain number, bool or enum. One owner holds the crates. An advisory about memory and time is fixed in exactly these versions. | the review of the skill `fable-security-review` on 2026-12-28, GHSA-h4gq-9pxm-w77m |
| F38 | The update of `buffa` to 0.10.0 fails its checks on its pull request today, before this change. The validator needs the same minor version of `buffa` as the generated code. | `gh pr view 965`, https://github.com/mathematic-inc/protovalidate-buffa (Compatibility) |
| F39 | A world is listed only with an id: an add that cannot store the id does not list the world. The remove, the rename and the reload of the store take one lock, `reload`, inside the store, so a handler cannot hold it. | crates/mu-server/src/store.rs:1235, crates/mu-server/src/store/worlds.rs:304, crates/mu-server/src/store/rename.rs:179 |
| F40 | No source file of `mu-model`, `mu-tui` or `mu-client` writes a file. | `rg -n "fs::write\|File::create\|OpenOptions" crates/mu-model/src crates/mu-tui/src crates/mu-client/src` gives no line |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The validators of `protovalidate-buffa` can be generated in the build of `mu-proto`, and they refuse a request of an older client. | The rules of the schema do nothing, and each handler needs a check by hand. | tested | F35, F36 | none: the trial and the tasks of the change hold it |
| A2 | A text is never both the name and the id of a world. | A typed name could be read as an id. | tested | F12 | none: the decision page holds it |
| A3 | No stored data holds a request message, and no client stores the name of a world. | The change needs a migration, and K8 stops the work. | tested | F5, F40 | none: the code holds it |
| A4 | Each world that the server lists has an id. | A handler could not find a listed world by an id, and a client could not hold it. | tested | F39 | none: the code holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which field of a request holds the id of a world? | A new field with a new number, and the old number and the old name are reserved. The operator said on 2026-12-28: no change of the meaning of a field in place, and a proper evolution of the API. | operator | yes | no | yes |
| C2 | How does a server refuse a request of an older client, or a bad request? | With protovalidate. The schema holds the rules of each request that this change touches: a required id with the rule `string.ulid`, and a required oneof where an empty field had a meaning. One hook validates each call, and a call that breaks a rule fails with `invalid_argument` and the field. The package stays `mu.v1`. | operator | no | yes | yes |
| C3 | What happens to a new client on an older server? | The gap is accepted. An older server cannot validate, so the client gets `unknown world ""`, and its search reads each world. `mu server status`, `mu doctor` and the mise task `client` report a different build. | operator | no | yes | yes |
| C4 | What does an empty world of `SearchLinesRequest` become? | An explicit scope in a required oneof: the id of one world, or each world of the journal. So the server refuses a request of an older client, which holds neither. | operator | no | no | yes |
| C5 | What does the server answer for an id that names no listed world? | One rule for each call. A text that is no id is `invalid_argument`. An id with no listed world is `not_found`, also in `RemoveWorld` and `RenameWorld`. The message gives the name when the journal still knows the id, and the id otherwise. A client shows its own text with the name. | operator | no | yes | yes |
| C6 | What does `RemoveWorld` take for a character file that the server lists no world for? | Only an id. `mu world remove` of a name with no listed world says that the server lists no world of this name. The person deletes such a file and its scripts by hand and runs `mu config reload`. The store keeps its remove by the name, and only the API loses that use. | operator | no | yes | yes |
| C7 | What does a client do when a list gives the name of a held world under an id that it does not know? | The same name is the same world. If the new list no longer holds the id of a world, and holds its name under an id that the client does not know, the client moves that world to the new id. The current world and the typed text stay. A rename is not this case, because its id stays in the list. | operator | no | yes | yes |
| C8 | Where does the type of the id of a world live? | In `mu-client`, as `WorldId`. It takes only the 26 upper-case characters that mu writes: it parses the text with the crate `ulid` and compares it with the text that the crate writes. `mu-model` gives the type in its interface, so `mu-model` and `mu-tui` need no new crate. | agent | no | no | yes |
| C9 | What does a client do with a listed world whose id is empty or has a wrong shape? | It does not list the world, and one notice says that the server runs an older version of mu. | agent | no | yes | yes |
| C10 | How does a `mu` verb find the id for a typed name? | One helper of the client library reads `ListWorlds` and gives the listed world of the name. `mu world remove`, `mu world rename` and `mu world password-set` use it. For a name with no listed world the verb prints `<name>: the server lists no world of this name` and ends with the status 1. A client command finds its world by the exact name in the list that the core holds, as today. | agent | no | yes | yes |
| C11 | Which requests keep a name? | `AddWorldRequest.world`, `RenameWorldRequest.new_world`, `EditLayoutRequest.world`, `SaveLayoutRequest.key`, `UseLayoutRequest.key` and each pattern of `worlds`. The lists `live_worlds` keep names only. `GetImageRequest` names no world. | agent | no | no | yes |
| C12 | How does a report of the presence name a world? | `ReportPresenceRequest` gets a required choice with new numbers: the current world by its id, or no current world. The old field is reserved. A position of a report holds the id in the field `world_id` that `ReadPosition` has, and a rule requires it in a report. The field `world` of `ReadPosition` stays for an answer. The server ignores an id that it does not list, as it ignores an unknown name today. The operator chose the explicit value on 2026-12-28. | operator | no | no | yes |
| C13 | How does a handler find its world? | The handler reads the listed worlds of the portal and takes the name whose id is the id of the request. This read is code of `mu-server` above the store, and `world_ids.rs` gets no new function. The handler then works by the name, as today. The remove and the rename of the store take the expected id, and compare it with the id of the name after they take their lock and before their first step. A mismatch is `not_found`. No step of a rename or of a restore changes or moves. The operator allowed this check below the handlers on 2026-12-28. The two calls of the password have no step in the store: their handler reads the world from the store, which waits for that lock, and compares the id after that read. | operator | no | no | yes |
| C14 | What do the spans hold? | A span of a client call holds `mu.world.id` and `mu.world.name`, so a call of the client library takes both. A span of the server holds the id that the request sent, and the name only for a listed world. The handlers of the store calls record the id after the store answers. | agent | no | yes | yes |
| C15 | What does a client do after `not_found` for an id? | It shows the error with the name, and it reads the list of the worlds again. | agent | no | no | yes |
| C16 | What does an attached client show after a rename by another client? | The same world: its pane, its lines, its input history and its typed text stay, and each label shows the new name. The client writes no notice for the new name. While a rename runs, the server lists the world under no name (F15). A client that reads the list in that moment hides the world and makes the next world the current world, as for each world that leaves the list. The next list brings the world back with its state, and the person chooses it again. A rename that keeps the world listed is work of the store and is not in this change. | agent | no | yes | yes |
| C17 | What happens to the users of the API outside the workspace checks? | The crate `mu-fake-server` is a fake game and does not change. The fake of the API in `mu-client` changes with the workspace. The spike `spikes/native-log` gets the new calls, and a task builds it and `spikes/mldsa-handshake`. | agent | no | no | yes |
| C18 | How does the work land? | As one change with a plan pull request, two implementation pull requests in a fixed order, and the archive. The first keeps the client state by the id, with the type of the id, and changes no request, so each build works with each server of today. The second changes the schema, the server, the client library, the verbs, the spans, the spike and the pages, and closes the issue. The operator chose this split on 2026-12-28. | operator | no | yes | yes |
| C19 | Which mitigations of the security review does the change take? | The exact versions `=0.9.3` and `=0.13.2`. No rule `required` on a number, a bool or an enum. Each handler validates through one helper of mu, and a test sends a request with no field to each call that has a rule. The message of a refusal holds the field and the rule, and never the value. | agent | no | no | yes |
| C20 | What is not in the change? | A broken character file as a listed world with an id. A notice for a rename. A search of a removed world by its id. Rules of protovalidate for a request that this change does not touch. A new package version `mu.v2`. The id of a device and of a block. | agent | no | yes | yes |
| C21 | What does `GetSecretStoreRequest` take? | A required choice: one world by its id, or the general store. So the server refuses a request of an older client, which holds neither. The operator chose the explicit value on 2026-12-28. | operator | no | no | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C1 | A new field with a new number, and the old number and name reserved. The convention of the protocol. A request of an older client then looks empty, so each request needs a rule that refuses an empty id. | A1 | F33, F11 |
| C1 | The old number with the new meaning and the new name `world_id`. A name holds a `/` and an id holds none, so the server can refuse a name with a clear text, in both directions and with no new dependency. It breaks the rule of the protocol guide. | none | F12, F33 |
| C1 | A new number, and the old field stays as a deprecated field, only so that a new server sees an older client. Each request keeps a dead field. | none | F5 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The id of a world, as a request holds it and as a client keeps it in memory. | The id stays, and the client keeps the world and shows the new name (C16). | not supported: a world has no other place than its journal. | A restore of a backup gives a listed name another id, and the client moves the world to it (C7). | not supported: mu has no merge of two worlds. | A remove and an add of the same name give the same id again, because the journal keeps the id of a name. The client then shows the lines that it kept. Between the two, a request with the id is `not_found` (C5), and the client reads the list again (C15). |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | A field of a message that gets another meaning. | borrow | The page of the best practices of the protocol, opened by its address | https://protobuf.dev/best-practices/dos-donts/ | The guide says: never use a number again, and reserve the number and the name of a deleted field. The change follows it (C1). |
| P2 | A server that refuses a request with a missing or bad field, with the rule in the schema. | adopt | "protovalidate Rust crate buf.validate runtime validation prost buffa connectrpc"; the documentation of protovalidate, asked for the rules `string.ulid`, `required` and a required oneof | https://github.com/mathematic-inc/protovalidate-buffa, https://crates.io/crates/protovalidate-buffa, https://github.com/bufbuild/protovalidate/blob/main/proto/protovalidate/buf/validate/validate.proto | `protovalidate-buffa` 0.9.3, Apache-2.0 OR MIT, last release 2026-12-23, fits `buffa` 0.9.2. The trial F36 shows the behavior, and the review F37 gives the mitigations. `prost-protovalidate` needs `prost` and is no fit. |
| P3 | A request that names a thing by an id from the system or by a name from a person. | build | The page of the API design guide for resource names, opened by its address | https://google.aip.dev/122 | The guide names a thing by its resource name in each request, and gives a system id only in an answer. mu differs on purpose: a person can change the name of a world, so the id is the one value that stays (K1, K2). The proposal names this difference. |

## Walkthrough

<!-- One real session of use from its first command, as a list, with each visible thing -->

1. The person installs the new build, starts the server and the terminal client. The world tabs show `alpha/aria` and `beta/bryn`, as before. No id shows.
2. The person types a line. The client sends it with the id of `alpha/aria`. A span of the client reads `mu.world.id=01JG3ZK0A1B2C3D4E5F6G7H8J9 mu.world.name=alpha/aria`.
3. In another terminal the person disconnects the world and runs `mu world rename alpha/aria alpha/cara`. The verb reads the list, finds the id of `alpha/aria` and sends it with the new name. It prints what it prints today.
4. The terminal client reads the list again. If it read the list while the rename ran, it hid the world for that moment, and the next world is the current world. The world tab now reads `alpha/cara`. Its lines, its input history and its typed text are there. The client writes no notice for the new name.
5. `/world-connect alpha/cara` connects the world. `/world-connect alpha/aria` says `no world is named alpha/aria`.
6. `mu world remove alpha/zed` prints `mu world remove: alpha/zed: the server lists no world of this name`, and the status is 1. The same holds for a character file with an error, which the server does not list.
7. A terminal client of an older build is still attached. Its next line fails with `invalid_argument` and a message that names the field `world_id` and the rule `required`. Its search and its presence report fail the same way.
8. A client of the new build attaches to a server of an older build. A line fails with `unknown world ""`, and a search reads each world. `mu server status` prints `build:   different`.
9. On a new machine the person restores a backup. The client reads the list again and finds `alpha/cara` under another id. It keeps the world tab, the current world and the typed text.
10. A second client removes `beta/bryn` while the first one sends a line to it. The first client shows `beta/bryn: the server no longer lists this world`, and reads the list again.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | The validators cannot be generated in the build of `mu-proto`, or they let a request of an older client pass. | tested | F36, A1 |
| R2 | The crate of the validators holds hostile code, or a later release does. | designed-out | F37 and C19: a static review of these versions, exact versions in `Cargo.toml`, and the committed lock file. |
| R3 | A rule `required` on a number, a bool or an enum does nothing. | designed-out | F37 and C19: the change puts `required` only on a text and on a oneof, and a test sends a request with no field to each call with a rule. |
| R4 | The validator needs the same minor version of `buffa` as `connectrpc`, so an update of one waits for the other. | accepted | F38: the update of `buffa` fails today with no validator. The operator chose the dependency on 2026-12-28. |
| R5 | A new client on an older server gets an unclear error, and its search reads each world. | accepted | C3: the operator accepted the gap on 2026-12-28. |
| R6 | Between the read of the id and the lock of the store, a rename and an add give the name to another world, and a remove deletes the wrong world. | designed-out | C13: the store compares the id under its lock, before its first step. |
| R7 | A world is listed under neither name during its rename, so a call by its id fails. | designed-out | F15, C5 and C15: the call is `not_found` with the name, and the client reads the list again. |
| R8 | The change is too large for one review. | designed-out | F22, F30 and C18: two implementation pull requests, and the first changes no request. |
| R9 | #906 or #932 must undo a field of this change. | designed-out | C12 and C4: `ReportPresenceRequest` gets one new field for the world, and `SearchLinesRequest` gets a oneof for its scope. Neither touches a device or a stream. |
| R10 | A person can no longer remove a character file with an error through the verb. | accepted | C6: the operator chose the id only on 2026-12-28. The verb says that the server lists no such world. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | Options of C1, A1 to A4, F7, F8, F17 and F39; `crates/mu-core/src/world_ids.rs`; the messages `GetSecretStoreRequest` and `ReportPresenceRequest` of the schema | O1, O3 |
| old-data | F5, F31, F40, N1 and the design of the change `world-id`: the journal, the presence file and the configuration keep their format, and no client stores a file | none |
| evidence | A1 with F35 and F36, A3 with F5 and F40, R1 to R10, and each row with `operator` against the two rounds of 2026-12-28. The first trial used a small schema, so a second run built the whole schema of mu (F36). Each row with `operator` holds what the operator answered. | none |
| cells | Each row of Choices. C8 changes the client model interface, and no data and no release depend on it. C12 and C21 change only a request of this build. | none |
| undecided | The ten steps of the walkthrough, the eight parts and R1 to R10. The exact text of a notice and the place of a search hit of an unlisted world are for the builder. | none |
| unasked | The parts against the question and K1 to K13. protovalidate and the explicit values come from the answers of the operator. C20 lists what stays out. | none |
| prior-art | P1 with the page of the guide, P2 with the repository, the registry page, the trial F36 and the review F37, P3 with the page of the guide | none |
| contradiction | K10 against C13, C3 against C4, C5 against F6 and F32, C6 against F17 | O2 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C2 | Each option of C1 takes for granted that a request with no world is an error. In `GetSecretStore` and `ReportPresence` no world is a legal value, so a request of an older client passes: it gets the general status for a world, and it reports no current world. | fixed | C12 and C21: the operator chose a required choice in both requests on 2026-12-28. | yes |
| O2 | C13 | K10 says that nothing below the handlers changes. But a handler cannot hold the lock of the store (F39), so only the store can compare the id at the right time, and without it a remove can delete another world (R6). | accepted | The operator allowed the compare in the store on 2026-12-28. C13 says what the store gets and what stays. | yes |
| O3 | C13 | The first text of C13 gave the registry of the ids a new read from an id to a name. That file belongs to later work (K10). | fixed | C13: the handler reads the listed worlds of the portal, in `mu-server`. | no |

## Not yet specified

<!-- What is still open, as a list. None. when nothing is -->

- How the build of `mu-proto` mounts the validators beside the generated types: one file for the package, or one for each source file. The trial used one file for the package.
- The exact text of each new notice and each new error of a client and of a verb.
- Whether the read from an id to a listed name needs a cache. The server has tens of worlds, and the read is one pass over the listed worlds.
- Where a client shows a search hit or an event of a world that it does not list. The answer holds the name beside the id.
- The numbers of the new fields. A test holds each one after the schema has it.
- Whether the server takes an id in lower case. The rule `string.ulid` takes it, the crate `ulid` reads it as the same id, and a span records the upper-case text.
