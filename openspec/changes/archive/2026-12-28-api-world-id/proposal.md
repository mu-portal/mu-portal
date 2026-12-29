# Proposal

## Why

Since the change `world-id`, each world has an id from the system, and each answer of the API gives the id beside the name. But each request still names a world by its name, and the client core and the terminal client keep the lines, the input history and the current world by the name. So no client uses the id, and a rename by another client still takes the state of a world away from an attached client. The owner decided on 2026-12-27 that each request takes the id: an id that no request uses does no work.

Issue #924 tracks the work. It is the second change of the chain #905, #924, #923, #906, #907, #751 and #449.

## What Changes

- **BREAKING**: each request of the API that names a world that exists takes the id of the world, in a new field with a new number. The old field and its number are reserved. The requests are `SendRequest`, `RecordTypedRequest`, `ConnectRequest`, `DisconnectRequest`, `RefreshPlayerNamesRequest`, `RemoveWorldRequest`, `RenameWorldRequest`, `SetWorldPasswordRequest`, `GetSecretStoreRequest`, `SearchLinesRequest` and `ReportPresenceRequest` with its read positions.
- **BREAKING**: three requests in which no world was a legal value say so in a required choice. A search names one world or each world. A read of the secret store names one world or the general store. A report of the presence names its current world or no current world.
- A request that holds a new name, a key of the configuration or a pattern keeps the name.
- The schema holds the rule of each of these fields, in the form of protovalidate: a required id with the shape of a ULID, and a required choice. The server checks each such request against its rules before it reads it. A request that breaks a rule fails with `invalid_argument`. Its message names the field and the rule, holds no value of the request, and says that the client and the server can be different builds of mu. This is the error for a client of an older build.
- A call with an id that the server does not list fails with `not_found`, in each call. If the journal still knows the id, the message holds the name of the world. If not, it holds the id.
- **BREAKING**: `RemoveWorld` takes only the id of a listed world. It no longer removes a character file that the server lists no world for.
- The client library gets a type for the id of a world, `WorldId`. It takes only the 26 upper-case characters that mu writes. Each call of the client library that names a world takes it. A span of a client call holds `mu.world.id` beside `mu.world.name`.
- The client core keeps its state by the id of a world: the list of the worlds, the panes and their lines, the input history, the typed texts, the paced sends, the read positions, the searches and the current world. The client model interface takes and gives `WorldId`, and gives the name of each world for the screen. A command still takes the name that a person typed.
- A client does not list a world whose id is empty or has a wrong shape. One notice tells the person.
- `mu world remove`, `mu world rename` and `mu world password-set` read the list of the worlds and find the id for the typed name before their call.
- A span of the server holds the id that the request sent, and the name only for a listed world. The handlers of `RemoveWorld`, `RenameWorld`, `SetWorldPassword` and `GetSecretStore` record the id of their span after the store answered.
- The remove and the rename of the store compare the id of the request with the id of the name after they take their lock. A mismatch is `not_found`. The two calls of the password have no step in the store. Their handler compares the id again after its read of the store.
- The spike `spikes/native-log` gets the new calls.

## Not in this change

- A change of stored data. The journal, the presence file and each configuration file keep their format.
- The id of a device and the id of a block. #906 and #907 hold them. `ReportPresenceRequest` gets no field for a device here.
- An edit of a layout file at a rename. #923 holds it.
- A rename that keeps the world listed while it runs. The steps of a rename in the store stay as they are, so the server still lists a world under no name for a moment.
- A broken character file as a listed world with an id.
- A notice in the client for a rename.
- A search of a removed world by its id. A search of one world needs a listed world, as today.
- A rule of protovalidate for a request that this change does not touch.
- A new package version of the API, such as `mu.v2`, and a handshake of versions.
- A command or a verb that takes an id. A person types a name.
- The ids of `live_worlds` in the answer of a refused stop or restart. The field holds names for a text that a person reads.
- The key of a secret item of a world. It stays the name.

## Choices that the owner notices

- After a rename by another client, an attached client shows the same world under the new name. Its pane, its lines, its input history and its typed text stay. Before, the old name left and an empty world came.
- While a rename runs, the server lists the world under no name. A client that reads the list in that moment hides the world and makes the next world the current world, as for each world that leaves the list. The world comes back with its state at the next list, and the person chooses it again. The client does not return to it alone.
- The client writes no notice for a new name. The tab and each label show it.
- After a restore of a backup, a listed name can have another id. The client then starts its event stream again, and it keeps that world, its place as the current world and its typed text. With no such start, a new id for a name is a new world: this is the case after a rename, a remove and an add of the old name.
- A call that the server refuses because it no longer lists the world shows `<name>: the server no longer lists this world`, and the client reads the list again.
- `mu world remove <name>` of a name that the server does not list prints `<name>: the server lists no world of this name` on stderr and exits with the status 1. This also holds for a character file with an error and for a file that a person wrote before a reload. For such a file, the person deletes the file and its scripts by hand, or corrects the file and runs `mu config reload` first.
- `mu world rename` and `mu world password-set` print the same text for a name that the server does not list.
- A client and a server must be the same build after the second part of this change. A client of an older build on a new server gets `invalid_argument` for each line that it sends, each search and each report of its presence. The message says that the builds can differ.
- A client of the new build on a server of an older build gets `not_found` with `unknown world ""` for a line, and its search of one world reads each world. The owner accepted this on 2026-12-28. `mu server status`, `mu doctor` and the mise task `client` report a different build.
- A client of the new build on a server from before the change `world-id` lists no world. One notice says that the server gave no id, because it runs an older version of mu.
- An id in a request can be in lower case. The server reads it as the same id.
- A span of a client call holds `mu.world.id` and `mu.world.name`. A span of the server for an id that it does not list holds `mu.world.id` and no `mu.world.name`.
- The workspace gets two crates of one small project with one maintainer: `protovalidate-buffa` and its generator. A static security review of these versions found nothing hostile. The versions are exact. An update of `buffa` then waits for a release of these crates that fits.
- The work lands in two parts. The first changes only the clients and changes no request. The second changes the API.
- Untested items: the build of the two spikes is a task with a command and no test of the workspace. The words of the pages are read and not tested. No test proves that the handlers record the id of a span after the store answered and not before: both orders give the same span, and review alone covers the order.

## Where the change differs from the convention of the field

- The API design guide of Google names a thing in each request by its resource name, and gives an id of the system only in an answer. mu sends the id, because a person can change the name of a world while a client holds it.
- A protobuf reader takes a request with a missing field and reads the default. mu refuses it, by a rule in the schema, because an empty world had a meaning in three calls.
- protovalidate is most often used with a `buf` workflow and a macro on the service. mu has no `buf` step, and the macro of the crate needs another version of `connectrpc`. So the build script of `mu-proto` generates the validators, and each handler calls one helper.
- A project often keeps an old field for one release beside the new one. mu removes it at once, because no release exists.

## Documentation pages

This change adds no client command, no verb and no concept that a player meets, and it adds no word to the dictionary of the commands in `crates/mu-tui/src/dictionary.rs`. It changes these pages:

- Decision page: `docs/src/content/docs/decisions/ids-and-names.md`. A request takes the id, and a command takes the name.
- Decision page: `docs/src/content/docs/decisions/connectrpc-api.md`. The rules of a request are in the schema, and the server checks them.
- Decision page: `docs/src/content/docs/decisions/presence.md`. A report names a world by its id.
- Decision page: `docs/src/content/docs/decisions/telemetry.md`. The fields of a client span and of a server span for a world.
- Architecture page: `docs/src/content/docs/architecture/server-and-clients.mdx`. A client names a world by its id in each call.
- Guide: `docs/src/content/docs/guides/configuration.md`. The part of `mu world remove`, for a file that the server does not list.
- Guide: `docs/src/content/docs/guides/telemetry.md`. The fields of a client span.
- Contributing page: `docs/src/content/docs/contributing/workspace.md`. How to add a rule to a request.
- A change note for each part, with `changie new`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ids-and-names`: the requirement "The API gives the id of a world beside its name" no longer says that no request holds an id. New requirements state which request takes the id, the rules of a request, the error for an id that the server does not list, the check of the id in the store, and how a verb finds the id.
- `world-sessions`: the requirement "A command reaches only its world" names a world by its id.
- `line-search`: the requirement "A search reads one world or each world" gets the required choice. The requirements "SearchLines gives the lines that match" and "The exclude patterns of a world drop its lines" name the scope in place of a request with no world.
- `input-history`: the requirement "RecordTyped refuses a bad request" names a world by its id.
- `world-editing`: the requirement "A remove refuses a world that it cannot remove" gets the new error of the API and the text of the verb for a name that the server does not list. The requirement "A world call needs a configuration directory" keeps its error only for an add.
- `world-rename`: the requirement "A rename refuses a server that cannot do it" loses its error for a server with no configuration directory, because such a server lists no world.
- `device-presence`: the requirement "The server ignores a position that it cannot use" names a world by its id. A new requirement states the choice of the current world.
- `telemetry`: two scenarios of the requirements "A span for each API call" and "The telemetry of the server names a world by its id too" name a world by its id. A new requirement states the id on the span of a call by id. A scenario of the requirement "The telemetry holds no presence" also reads the id.
- `client-connection`: the requirement "The client library makes a span for each call" gets `mu.world.id`. New requirements state the type of the id, and the call that finds a listed world by its name.
- `client-model`: the requirement "A snapshot gives the id of each world" gets the case of a world with no id and of a new id for a name. A scenario of the requirement "The core searches the journal for a client" names the scope of each world. New requirements state the state by the id, a name that gets another id after a Reset, the name in a command, the id in each request, and a call that the server refuses for its id.
- `terminal-client`: new requirements state what the screen shows after a rename, and after a name gets another id.

## Impact

- Code: `mu-proto` (the schema, the build script, the helper of the rules), `mu-server` (each handler that names a world, the presence API, the remove, the rename and the password write of the store), `mu-client` (the type of the id, 11 calls, `Sends`, `PresenceState`, the spans, the fake of the API), `mu-model` (the client model interface, the state, the calls), `mu-tui` (each place that holds a world), `mu-cli` (`world.rs`, `client.rs`, the tests), and `spikes/native-log`.
- API: `crates/mu-proto/proto/mu/v1/portal.proto`. Eleven requests change, and no answer changes.
- Client model interface: `crates/mu-model/src/edge.rs` and `crates/mu-model/src/core.rs`. The terminal client and the later Mac app read it.
- Stored data: none.
- Architecture model: none. The target architecture has no planned part for the id of a world.
- Dependencies: `protovalidate-buffa` for `mu-proto`, and `protoc-gen-protovalidate-buffa` and `buffa-codegen` for its build script. The file `buf/validate/validate.proto` of protovalidate comes into the repository beside the schema. The list of the allowed crates in `crates/mu-cli/tests/workspace_boundary.rs` gets them.
- Telemetry: each span of a client call and of an API call with a world.
- Other work: #923, #906 and #932 change the same requests after this change. #967 to #970 change the store and the journal after it. No other change is open.
