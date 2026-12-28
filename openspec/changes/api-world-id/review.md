---
verdict: approve
phase: plan
reviewed_at: 2026-12-28T15:48:04+00:00
head: a99ede4b815de40b654363cd112ac281e64beea6
round: 3
next_id: 18
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| Each request that names a world that exists takes the id of the world. | goal | A request names a world that exists by its id; A command reaches only its world; A search reads one world or each world; RecordTyped refuses a bad request; The server ignores a position that it cannot use; A report says what its current world is; The core names a world by its id in each request |
| A request that holds a new name, a key or a pattern of the configuration keeps the name. | goal | A request names a world that exists by its id |
| Each answer keeps the id and the name. | goal | The API gives the id of a world beside its name |
| The client core keeps its state by the id of a world and shows the name. | goal | The core keeps the state of a world by its id; The screen follows a rename of a world; The core reads the list again after an unknown id |
| The client model interface takes and gives the id, for the TUI and the later Mac app. | goal | A snapshot gives the id of each world; The core keeps the state of a world by its id |
| A person types a name, and no command takes an id. | goal | A command takes the name of a world; A mu verb finds the id for a typed name |
| A client command and a `mu` verb find the id for the name before the call. | goal | A command takes the name of a world; A mu verb finds the id for a typed name; The client library finds a listed world by its name |
| The spans of a client get `mu.world.id` beside `mu.world.name`. | goal | The client library makes a span for each call |
| It still needs a clear error for a client and a server of different builds. | goal | The server refuses a request that breaks a rule of the schema; A snapshot gives the id of each world |
| If a text does not have the shape of a ULID, the client model does not keep it as an id. | goal | A snapshot gives the id of each world; The id of a world is a type of the client library |
| The id of a world is a type of its own in the client model, so that a name does not fit where an id belongs. | goal | The id of a world is a type of the client library |
| The handlers of `RemoveWorld`, `RenameWorld`, `SetWorldPassword` and the password status record the id of their span after the wait for the lock of the store, as `AddWorld` does. | goal | The span of a call carries the id of its request |
| BREAKING: each request of the API that names a world that exists takes the id of the world, in a new field with a new number. The old field and its number are reserved. | what-changes | A request names a world that exists by its id; A command reaches only its world; A search reads one world or each world; RecordTyped refuses a bad request; The server ignores a position that it cannot use; A report says what its current world is |
| BREAKING: three requests in which no world was a legal value say so in a required choice. | what-changes | A search reads one world or each world; A report says what its current world is; The server refuses a request that breaks a rule of the schema |
| A request that holds a new name, a key of the configuration or a pattern keeps the name. | what-changes | A request names a world that exists by its id |
| The schema holds the rule of each of these fields, in the form of protovalidate: a required id with the shape of a ULID, and a required choice. The server checks each such request against its rules before it reads it. | what-changes | The server refuses a request that breaks a rule of the schema |
| A call with an id that the server does not list fails with `not_found`, in each call. | what-changes | A call for an id that the server does not list fails with not_found; The core reads the list again after an unknown id |
| BREAKING: `RemoveWorld` takes only the id of a listed world. It no longer removes a character file that the server lists no world for. | what-changes | A remove refuses a world that it cannot remove; A call for an id that the server does not list fails with not_found; A mu verb finds the id for a typed name |
| The client library gets a type for the id of a world, `WorldId`. Each call of the client library that names a world takes it. A span of a client call holds `mu.world.id` beside `mu.world.name`. | what-changes | The id of a world is a type of the client library; The client library makes a span for each call |
| The client core keeps its state by the id of a world. The client model interface takes and gives `WorldId`, and gives the name of each world for the screen. A command still takes the name that a person typed. | what-changes | The core keeps the state of a world by its id; A snapshot gives the id of each world; The core names a world by its id in each request; A command takes the name of a world; The screen follows a rename of a world |
| A client does not list a world whose id is empty or has a wrong shape. One notice tells the person. | what-changes | A snapshot gives the id of each world |
| `mu world remove`, `mu world rename` and `mu world password-set` read the list of the worlds and find the id for the typed name before their call. | what-changes | A mu verb finds the id for a typed name; The client library finds a listed world by its name |
| A span of the server holds the id that the request sent, and the name only for a listed world. The handlers of `RemoveWorld`, `RenameWorld`, `SetWorldPassword` and `GetSecretStore` record the id of their span after the store answered. | what-changes | The span of a call carries the id of its request; The telemetry of the server names a world by its id too; A span for each API call |
| The remove and the rename of the store compare the id of the request with the id of the name after they take their lock. A mismatch is `not_found`. The two calls of the password have no step in the store. Their handler compares the id again after its read of the store. | what-changes | A call of the store changes only the world of its id; A call for an id that the server does not list fails with not_found |
| The spike `spikes/native-log` gets the new calls. | what-changes | The id of a world is a type of the client library |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | c1c9dbc51dab45d6671d874e70241b05687c46fb | ebe83a04f6d6f16da419daea5d49679c3fb8148aa78053b448844e2247f79a44 | acb3f73dcc63 | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 075c74d25c11994d755156d477936d3b7733402e76b2a9b667cb8630376624c2 | 32866b025078 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | a99ede4b815de40b654363cd112ac281e64beea6 | 70d48313879869a0e4de758dcdd9fb74ae3de4e75ee9e52707ebbf1ecf1dbd5f | 6d07538d1d4a | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The span of a call carries the id of its request"],"The span of a call whose request holds the id of a world SHALL carry that id in `mu.world.id`."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | pap-1: The new telemetry requirement asks for the world id on the span of each call whose request holds one. ReportPresence is such a call, and the main spec forbids its current world in telemetry. D7 and D8 give no exception.; ped-6: The new telemetry rule also reaches `ReportPresence`, whose request holds ids of worlds. An unchanged requirement forbids a current world in each span of the presence. The existing test of that rule reads only `mu.world.name`, so an id of the current world on the span passes it. |
| R-2 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"The client keeps that world, its place as the current world and its typed text."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | pap-2: After a restore, a replayed event can come before the new list. D11 then makes an unlisted world for the new id, so the list finds a held id, step 3 does not run, and the old world leaves with the current place and the typed text.; ped-2: No decision and no task keeps the typed text when a world gets another id. The terminal client holds the editors, the edits and the scroll places by the id, and nothing tells it that the core moved a world from one id to another. The editor of the new id is then empty. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: A mu verb finds the id for a typed name"],"IF the list holds no world with that name, THEN the verb SHALL make no other call"] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | On a server with no configuration directory, mu world remove now stops at the list and says that the server lists no world. The main requirement that this error says there is no configuration directory stays as it is and becomes false for a remove. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for each API call"],"If an allowed call names a world, it SHALL carry `mu.world.name`."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The delta changes the requirement for the API span but keeps the sentence that each allowed call that names a world carries the name. The new requirement and D7 record no name for an id that the server does not list, so the two requirements conflict. |
| R-5 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Requirement: A snapshot gives the id of each world"],"holds the name of that world under an id that the core does not hold, the core SHALL keep that world under the new id"] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | After a restore, the replayed events make the core hold the new id before the list comes. The move of the world to its new id then never runs: step 3 needs an id that the core does not hold. The held world leaves the list, and its place as the current world and its typed text go with it. The test feeds only two lists, so it passes. |
| R-6 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["explore.md","Choices"],"A client shows its own text with the name."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  | scope? in-change 0.85 | The owner chose in C5 that a client shows its own text with the name. The plan shows the message of the server with no reason. For an id that the journal does not know, as after a restore, that message puts an id on the screen, which the terminal-client spec forbids. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: A mu verb finds the id for a typed name"],"No verb SHALL take an id, and none SHALL print one."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The requirement says that no verb prints an id. The same capability requires mu world list --json to print it, and K5 lets a person see an id on request. |
| R-8 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D10: The client model interface"],"`send_paced`, `history`, `older`, `newer`, `walk_to`, `search`, `around` and `around_newest`."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  | scope? deviates-design 0.74 | D10 lists the methods of Core that take a world and leaves out quote and quote_plan, which both take the world as a String at head. The interface that the Mac app reads would keep a name there. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Scenario: A rename keeps the lines and the current world"],"the snapshot holds one world, with that id and the name `alpha/cara`, and it is the current world"] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | No test has a rename that moves a world past another one in the order of the list. The core keeps the current world as an index into the worlds sorted by name. The scenario for the current world has one world, and the others go from `alpha/aria` to `alpha/cara`, which stays before `beta/bryn`. An index that points at the wrong world after a new order passes each test. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The store compares the id under its lock"],"and then compares the id of the name again. A mismatch is `not_found`."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  | severity? blocker 0.69 | No task tests the second compare of the id in the handlers of `SetWorldPassword` and `GetSecretStore`. Without it, a password goes to the world that took the name while the call waited for the lock. The tests of task 6.3 use only an id that the server never lists, which the first read refuses. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/ids-and-names/spec.md","Scenario: Each call with a required id"],"each call fails with `invalid_argument`"] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The boundary test of I1 asserts only the code `invalid_argument` for a request with no field. An empty `RecordTypedRequest` also breaks the check of the empty text, and an empty `RenameWorldRequest` the check of the new name, with the same code. A handler that forgets `checked` can pass, and this test is the one guard against that. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: The core reads the list again after an unknown id"],"WHEN the server refuses a call of the core that names a world with `not_found`"] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The new read of the list after `not_found` holds for six calls, and only `Send` has a test. A connect, a disconnect and a request for the players lose the code before the core sees it: `ControlError::Refused` holds only a text. A core that reads the list again only after a send passes each planned test. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: A handler finds its world by the id"],"It reads `Portal::listed` and takes the name whose id is that id."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | D5 and D8 each build their own read from an id to a listed name over Portal::listed, one in the handler lookup and one in report_of. Nothing makes the two use one function, so the rule of which world an id names can change apart. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-cli/src/world.rs",194] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The new warning of the client core in mu-model texts.rs writes a second copy of the older-server sentence that listed_entry of mu world list already holds. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D11: The client core keeps its state by the id"],"An event whose id is no `WorldId` is dropped."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | D11 drops an event whose id is no `WorldId`. No scenario, no test and no line of `## Not covered` names it, and the person sees no sign of a dropped line. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D9: The type of the id in the client library"],"If the crate `ulid` reads a text and writes the same text again, that text gives a `WorldId`."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | `WorldId` has a round trip over all texts, and its planned tests are six fixed texts. None has 25 or 27 characters, and none is the highest id. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D11: The client core keeps its state by the id"],"An entry with a new id and the name of a held world whose id the list no longer holds moves that world to the new id."] | fixed | b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | A rename, a remove and an add of the old name can run between two lists of an attached client. The list then holds the old name under a new id and not the held id, as after a restore. The core gives the lines and the input history of the removed world to the new world. No scenario and no line of `## Not covered` names this case. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/api-world-id/.openspec.yaml | d2e6fe375d8d635a2af82e1984a46b7a98fa8598 |  |
| openspec/changes/api-world-id/clarify.md | 46c059f49494284b6a8eafd3a22aea384a1d80a2 |  |
| openspec/changes/api-world-id/design.md | 67499ba4219157739015dbd2c6a42bc78dd17044 |  |
| openspec/changes/api-world-id/explore.md | 7f97f31bc016b9bcd95ecb421683b6f788b22dd4 |  |
| openspec/changes/api-world-id/proposal.md | 41b3358cd76638da4a5c22d6e7bb0d4a8c5ce962 |  |
| openspec/changes/api-world-id/specs/client-connection/spec.md | 6d378ff83b8060544aedd3195c57b223ed81b8cd |  |
| openspec/changes/api-world-id/specs/client-model/spec.md | 4aac3273fb3a71b20e0fc6f58e2e92cd730eaa92 |  |
| openspec/changes/api-world-id/specs/device-presence/spec.md | 1a4cef04c618a0a3cd558ec1ebf36841bd5746f1 |  |
| openspec/changes/api-world-id/specs/ids-and-names/spec.md | 5324fca03d01f3ca7e0453aac60ae9a65eb26e20 |  |
| openspec/changes/api-world-id/specs/input-history/spec.md | 563549872db5912e46f2e4a34a385ff80e83b419 |  |
| openspec/changes/api-world-id/specs/line-search/spec.md | 97d13838ce91c4b4d25428debc2456fedd88407a |  |
| openspec/changes/api-world-id/specs/telemetry/spec.md | 1cae14eed5374fa4d16a998091b7b50f89f399e4 |  |
| openspec/changes/api-world-id/specs/terminal-client/spec.md | 66ae56b9336f55f534f6d2891a50462cc35fcc2a |  |
| openspec/changes/api-world-id/specs/world-editing/spec.md | 64fc55a649df0c97b9776a03fcb95ccb70c63ae3 |  |
| openspec/changes/api-world-id/specs/world-rename/spec.md | feb6c5f663c4fd522e76961be4c5b9bc9a447c54 |  |
| openspec/changes/api-world-id/specs/world-sessions/spec.md | 8f6f78a16eb54b264f79e3b255c39a6748261204 |  |
| openspec/changes/api-world-id/tasks.md | sha256:ff73c3e40180958c7dbea7a4a5a92349294237b9750c4d8b6cffa2e96e4e67e9 |  |
