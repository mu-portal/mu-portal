---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-28T20:01:31+00:00
head: e6842da322578632991f47b35fd5fae05ffd7a2a
round: 4
next_id: 32
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-18 | verify | blocker | in-change | The page server-and-clients.mdx contradicts the statement of its read check. Its first paragraph now says that a client names a world by its id, but the part on the start of a client still says that a client names a world by its name in each other call. A reader learns two opposite rules. | tasks.md > 9. Part 2: the pages and the note — "a reader learns that a client names a world by its id in each call and shows the name" | Change line 87: say that ListWorlds gives each world with its id and its name, and that a client names a world by that id in each call for a world that exists. Remove the sentence about the name. |  | severity? should-fix 0.88 | unmet-requirement |
| R-19 | verify | blocker | in-change | A list that the core asked for after a Reset does not end the open state of a world when a change of the list, a connect event or a not_found came while that list was out. The flag that keeps the worlds open is AskedBeforeChange, which each of these sets, and not only a Reset. Order: Reset; the core asks for the list; another client removes alpha/aria and adds it again, so ListChanges comes; the first reply still names the old id; the second reply gives alpha/aria a new id. The core then moves the old world, with its place and its typed text, to the new world. The spec asks for a new world and no move, because a list named the old id after the Reset. | crates/mu-model/src/state/session.rs:650 — "let again = self.listing == Listing::AskedBeforeChange;" | Keep in Listing whether a Reset came while the list was out, apart from the other changes, also when the list was already AskedBeforeChange. Give learn closes = false only for such a list. Add a test to crates/mu-model/tests/world_ids.rs: a Reset, a ListChanges, a list with the old id, then a list with the other id gives a new world and no move. |  | severity? should-fix 0.67 | wrong-behaviour |
| R-20 | verify | blocker | in-change | The test of invariant I1 passes for a handler that forgets `checked`. For an empty `world_id`, `asked_world` parses the text itself and gives the same code and the same sentence through `unfit`, with `world_id` and `different builds` in it. The rule id is the only difference (`required` against `string.ulid`), and the test does not read it. A handler with no `checked` also takes a text such as `81JG3ZK0A1B2C3D4E5F6G7H8J9`, because the crate `ulid` shifts the first character out, so the call works on the world of another id. No test of a handler fails then. | crates/mu-cli/tests/worlds.rs:206 — "async fn each_call_with_a_required_id() {" | Assert in `each_call_with_a_required_id` that each message contains `world_id: required`. Only `checked` gives that rule, so the test then fails for each handler that does not call it. |  |  | false-test |
| R-21 | verify | blocker | in-change | A verb prints an id when the server no longer knows the id that the verb read from the list. Example: on a server that waits for a restore, `mu world password-set alpha/aria` waits at its prompt, and a restore gives `alpha/aria` another id. The call then fails with `unknown world "<id>"`, and the verb prints that message of the server. `mu world remove` and `mu world rename` print it in the same way for a restore between their list and their call. | specs/ids-and-names/spec.md > Requirement: A mu verb finds the id for a typed name — "None of these verbs SHALL take an id, and none of them SHALL print one." | In the calls by id of the three verbs in `crates/mu-cli/src/world.rs`, turn a `not_found` into a text with the typed name, such as `<name>: the server no longer lists this world`, as the client core does. Add a test with a call that the server refuses for an id that it does not know. |  |  | unmet-requirement |
| R-22 | verify | blocker | in-change | The span of SetWorldPassword or GetSecretStore loses mu.world.id when its caller leaves while the call waits for the lock of the store. asked_world records the name first, then password_world awaits login_of in the future of the call, and only then records the id. A dropped call ends its span with mu.world.name of a listed world and no mu.world.id. The add, the remove and the rename avoid this with a task of their own. | crates/mu-server/src/service.rs:184 — "let found = self.login_of(&name, id).await;" | Make the record of the id survive a dropped call: run login_of and record_this_id in a task in the current span, as written does, or record the id from a guard on drop. Add a test beside an_add_whose_caller_leaves_marks_its_span_with_the_id that holds the lock of the store, polls a password call one time, drops it, and reads mu.world.id on its span. |  | severity? should-fix 0.78 | unmet-requirement |
| R-25 | verify | blocker | in-change | covered row 'A server with no store for passwords' failed its verification run | review > verification-failed — "A server with no store for passwords: crates/mu-cli/tests/world_rename.rs: a_server_with_no_store_refuses_a_made_item; c" | fix the test or the code, then rerun the review |  |  | unmet-requirement |
| R-26 | verify | blocker | in-change | the requirement 'A world keeps its state when a Reset gives its name another id' is PARTIAL: The four scenarios hold and have tests. The code breaks "each world that the core held SHALL be open until an event or a list names its id, or until the core applied the next list". Input: a Reset, then a ListChanges while the list that the core asked for after the Reset is out, then the reply with the old id of alpha/aria, then a list with another id for alpha/aria. The core moves the old world to the new id. The requirement asks for a new world and no move. See ver-1. | review > requirement — "A world keeps its state when a Reset gives its name another id" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-27 | verify | blocker | in-change | the requirement 'The server ignores a position that it cannot use' is PARTIAL: The code holds. No test proves 'the call is still open' for the scenarios 'A world that another client removed' and 'An unknown current world'. Both tests work on the state with no call of ReportPresence, and no test of a real server reports an id that the server does not list. A handler that ends the call with not_found for such an id passes each test (ver-1, ver-2). | review > requirement — "The server ignores a position that it cannot use" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'The server refuses a request that breaks a rule of the schema' is PARTIAL: The code holds: each handler calls `checked` first. But the only test of the scenario "Each call with a required id" is masked (ver-1). It passes for a handler with no `checked`, because `asked_world` gives `invalid_argument` with the same words for an empty id. | review > requirement — "The server refuses a request that breaks a rule of the schema" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'A mu verb finds the id for a typed name' is PARTIAL: Each scenario holds and has a test. The code breaks the sentence "None of these verbs SHALL take an id, and none of them SHALL print one." Input: `mu world password-set alpha/aria` waits at its prompt while a restore gives the world another id. The verb then prints `unknown world "<id>"` (ver-2). | review > requirement — "A mu verb finds the id for a typed name" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-30 | verify | blocker | in-change | the requirement 'The telemetry of the server names a world by its id too' is PARTIAL: Each scenario holds and has a test. The sentence 'Each span and each metric of the server that carries `mu.world.name` for a listed world SHALL carry `mu.world.id`' does not hold for one input: a SetWorldPassword or GetSecretStore call for a listed world whose caller leaves while the call waits for the lock of the store. Its span has mu.world.name and no mu.world.id. See ver-1. | review > requirement — "The telemetry of the server names a world by its id too" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'The span of a call carries the id of its request' is PARTIAL: Each scenario holds and has a test. The sentence 'The span of a call other than `ReportPresence` whose request holds the id of a world SHALL carry that id in `mu.world.id`' does not hold for one input: a SetWorldPassword or GetSecretStore call whose caller leaves while the call waits for the lock of the store, such as during a rename. The future is dropped at service.rs:184, before the record at service.rs:185. See ver-1. | review > requirement — "The span of a call carries the id of its request" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-23 | verify | should-fix | in-change | The test of 'A world that another client removed' never asserts that the call is still open. It calls report_of and Presence::attach directly and opens no call of ReportPresence. If the handler ended the call with not_found for a position with an unlisted id, as each other call does for such an id, this test and each other test would pass. | crates/mu-server/src/presence/tests.rs:290 — "let _client = rig.attach(host("desk"), rig.read(report));" | Add a test to crates/mu-server/tests/presence.rs that sends the positions of the id of alpha/aria and of support::NO_WORLD through Server::report. Assert the one position 10 and the attached record, and then that leave() gives Ok(()), as a_report_with_no_current_world does. |  |  | false-test |
| R-24 | verify | should-fix | in-change | The test of 'An unknown current world' stands in for an open call with is_attached, but the test itself holds the Attached value, so the record stays attached whatever the handler does. If the handler ended the call with not_found for an unlisted current world, this test and each other test would pass. | crates/mu-server/src/presence/tests.rs:246 — "assert!(rig.record(&desk).unwrap().is_attached);" | Add a test to crates/mu-server/tests/presence.rs that reports alpha/aria and then support::NO_WORLD as the current world on one call. Assert the empty current world and the attached record, and then that leave() gives Ok(()). |  |  | false-test |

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
| 4 | implementation | pass | e6842da322578632991f47b35fd5fae05ffd7a2a | 40f33c9e503892d056682f695660a2da26b0d29dd28eedd6477d18c063df52fa | f3213e04d41e | changes-requested | 14 | 0 | 0 | 17 |  |

## Judge

judge: 14 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client library makes a span for each call | MET | crates/mu-client/src/telemetry.rs:36 — "span.record("mu.world.id", tracing::field::display(world.id()));"; crates/mu-client/src/telemetry.rs:85 — "span.record("rpc.connect_rpc.error_code", error.code_name());"; crates/mu-cli/tests/client_library.rs:313 — "Some(id.to_string()),"; crates/mu-cli/tests/client_library.rs:331 — "assert_eq!(failure_of(&span), (true, Some("not_found".to_owned())));"; crates/mu-cli/tests/client_library.rs:406 — "assert_eq!((spans.is_empty(), leaks), (false, Vec::<&String>::new()));" |  | 4 |
| The id of a world is a type of the client library | MET | crates/mu-client/src/world_id.rs:24 — "(*id.array_to_str(&mut written) == *text).then_some(Self(id))"; crates/mu-client/src/client.rs:309 — "pub async fn connect(&self, world: &NamedWorld) -> Result<(), ClientError> {"; crates/mu-client/src/world_id.rs:87 — "assert_eq!(WorldId::parse(&ID.to_lowercase()), None);"; crates/mu-client/src/world_id.rs:102 — "assert_eq!(WorldId::parse("81JG3ZK0A1B2C3D4E5F6G7H8J9"), None);" |  | 4 |
| The client library finds a listed world by its name | MET | crates/mu-client/src/client.rs:1107 — "let world = worlds.into_iter().find(\|world\| world.name == name)?;"; crates/mu-cli/tests/client_library.rs:102 — "Some((listed[0].id.clone(), "alpha/aria".to_owned()))"; crates/mu-cli/tests/client_library.rs:110 — "assert_eq!(found, Ok(None));" |  | 4 |
| A snapshot gives the id of each world | MET | crates/mu-model/src/server.rs:482 — "let with_id = \|world: ProtoWorld\| Some((WorldId::parse(&world.id)?, world));"; crates/mu-model/src/server.rs:520 — "self.hint(Level::Warning, &no_world_id());"; crates/mu-model/src/state.rs:430 — "id: world.id(),"; crates/mu-model/tests/snapshot.rs:100 — "(Some("01JG3ZK0A1B2C3D4E5F6G7H8JA"), Some(ARIA))"; crates/mu-model/tests/snapshot.rs:130 — "(vec![BRYN.to_owned()], vec![NO_ID.to_owned()])" |  | 4 |
| The core searches the journal for a client | MET | crates/mu-model/src/core.rs:305 — "let call = state.searches.search(world, text, kinds);"; crates/mu-client/src/client.rs:390 — "None => proto::EachWorld::default().into(),"; crates/mu-model/tests/search.rs:162 — "vec![call("dragon", SearchFrom::Newest, 100)],"; crates/mu-model/tests/search.rs:178 — "scope: Some(EachWorld::default().into()),"; crates/mu-model/tests/search.rs:197 — "(vec!["a dragon".to_owned()], Vec::new())" |  | 4 |
| The core keeps the state of a world by its id | MET | crates/mu-model/src/server.rs:237 — "let Some(id) = WorldId::parse(&event.world_id) else {"; crates/mu-model/src/state/session.rs:503 — "let named = NamedWorld::new(self.worlds[index].id(), name);"; crates/mu-model/tests/world_ids.rs:88 — "vec![world(id(ARIA), CARA)],"; crates/mu-model/tests/world_ids.rs:108 — "(vec!["hello".to_owned()], vec!["there".to_owned()])"; crates/mu-model/tests/world_ids.rs:188 — "(vec!["hello".to_owned()], vec![world(id(ARIA), ARIA)])" |  | 4 |
| A world keeps its state when a Reset gives its name another id | PARTIAL | crates/mu-model/src/server.rs:223 — "return Some(self.move_world(index, id));"; crates/mu-model/src/server.rs:451 — "Ok(worlds) => self.learn(worlds, !again),"; crates/mu-model/src/state/session.rs:650 — "let again = self.listing == Listing::AskedBeforeChange;"; crates/mu-model/tests/world_ids.rs:225 — "vec![first_move()]"; crates/mu-model/tests/world_ids.rs:321 — "(vec![world(other_id(ARIA), ARIA)], vec![], vec![])" | The four scenarios hold and have tests. The code breaks "each world that the core held SHALL be open until an event or a list names its id, or until the core applied the next list". Input: a Reset, then a ListChanges while the list that the core asked for after the Reset is out, then the reply with the old id of alpha/aria, then a list with another id for alpha/aria. The core moves the old world to the new id. The requirement asks for a new world and no move. See ver-1. | 4 |
| A rename that gives another layout ends a layout edit | MET | crates/mu-model/src/server.rs:536 — "let ended = if focused && !stays {"; crates/mu-model/src/server.rs:551 — "self.say_ended("the current world has another name", ended);"; crates/mu-model/tests/layout_edit.rs:103 — "assert_dropped(&rig, &other, ARIA, "the current world has another name");" |  | 4 |
| A list from before a Reset moves a world or changes nothing | MET | crates/mu-model/src/state/session.rs:591 — "world.open &= !closes;"; crates/mu-model/src/server.rs:118 — "let goes = self.session.ask_again();"; crates/mu-model/tests/world_ids.rs:263 — "vec![first_move()]" |  | 4 |
| The texts and the swaps of a world follow its move | MET | crates/mu-model/src/state/session.rs:514 — "self.sends.move_world(from, &named);"; crates/mu-model/src/texts.rs:323 — "given.insert(world, held.world);"; crates/mu-model/src/state/layout_set.rs:285 — "key.owner = to.clone();"; crates/mu-model/tests/world_ids.rs:280 — "(vec![], vec![(other_id(ARIA), "two".to_owned())])"; crates/mu-model/tests/world_ids.rs:299 — "assert_eq!(rig.core.take_returned(vec![held]), [back]);"; crates/mu-model/tests/layout_edit.rs:131 — "assert_eq!((of(id(ARIA)), of(other_id(ARIA))), (false, true));" |  | 4 |
| A command takes the name of a world | MET | crates/mu-model/src/commands.rs:657 — "let index = self.session.find_named(&world);"; crates/mu-model/src/state/session.rs:418 — "let named = \|\| self.shown().filter(\|(_, world)\| world.name() == name);"; crates/mu-model/tests/world_ids.rs:335 — "world_id: id(ARIA).to_string(),"; crates/mu-model/tests/world_ids.rs:349 — "Some(notice(Level::Warning, "no world is named alpha/aria"))"; crates/mu-model/tests/world_ids.rs:359 — "let warning = format!("no world is named {}", id(BRYN));" |  | 4 |
| The core names a world by its id in each request | MET | crates/mu-client/src/client.rs:264 — "world_id: send.world().id().to_string(),"; crates/mu-client/src/client.rs:389 — "Some(world) => SearchScope::WorldId(world.id().to_string()),"; crates/mu-client/src/presence.rs:61 — "None => proto::NoCurrentWorld::default().into(),"; crates/mu-model/src/calls.rs:709 — "(Sent::Taken, ARIA, "look")"; crates/mu-model/src/calls.rs:730 — "Some(Scope::WorldId(ARIA.to_owned())),"; crates/mu-model/tests/drive.rs:333 — "&Some(Current::CurrentWorldId(aria.clone())),"; crates/mu-model/tests/drive.rs:348 — "assert_eq!(report.current, Some(NoCurrentWorld::default().into()));" |  | 4 |
| The core reads the list again after an unknown id | MET | crates/mu-model/src/server.rs:589 — "let goes = self.session.ask_again();"; crates/mu-model/src/server.rs:610 — "refusal: Refusal::NotFound,"; crates/mu-model/src/state/fill.rs:367 — "if result.as_ref().is_err_and(CallError::is_not_found) {"; crates/mu-model/src/state/fill.rs:508 — "Some(world) if error.is_not_found() => {"; crates/mu-model/tests/world_ids.rs:414 — "vec![NOT_LISTED.to_owned()],"; crates/mu-model/tests/world_ids.rs:426 — "(vec![NOT_LISTED.to_owned()], vec![Effect::ListWorlds])"; crates/mu-model/tests/world_ids.rs:452 — "(vec!["beta/bryn: the world is gone".to_owned()], vec![])" |  | 4 |
| The server ignores a position that it cannot use | PARTIAL | crates/mu-server/src/presence/api.rs:135 — "let world_of = \|id: &str\| names.get(&id.parse().ok()?).cloned();"; crates/mu-server/src/presence.rs:575 — "if seq == 0 \|\| seq > last {"; crates/mu-server/src/presence.rs:569 — "if report.journal != Some(self.journal) {"; crates/mu-server/src/presence/tests.rs:294 — "assert_eq!(worlds.keys().collect::<Vec<_>>(), [&rig.id(ARIA)]);"; crates/mu-server/src/presence/tests.rs:245 — "assert_eq!(rig.current_world(&desk), None);"; crates/mu-server/src/presence/tests.rs:303 — "assert_eq!(rig.person("chat"), None);"; crates/mu-server/src/presence/tests.rs:315 — "assert_eq!(rig.person("main"), None);" | The code holds. No test proves 'the call is still open' for the scenarios 'A world that another client removed' and 'An unknown current world'. Both tests work on the state with no call of ReportPresence, and no test of a real server reports an id that the server does not list. A handler that ends the call with not_found for such an id passes each test (ver-1, ver-2). | 4 |
| A report says what its current world is | MET | crates/mu-proto/proto/mu/v1/portal.proto:1013 — "option (buf.validate.oneof).required = true;"; crates/mu-proto/proto/mu/v1/portal.proto:995 — "string world_id = 4 [(buf.validate.field).required = true, (buf.validate.field).string.ulid = true];"; crates/mu-server/src/presence/api.rs:90 — "checked(request.view())?;"; crates/mu-server/src/presence/api.rs:141 — "Some(Current::NoCurrentWorld(_)) \| None => None,"; crates/mu-server/tests/presence.rs:998 — "assert_eq!(desk.leave().await, Ok(()));"; crates/mu-server/tests/presence.rs:1019 — "Err((ErrorCode::InvalidArgument, unfit("current: required")))"; crates/mu-server/tests/presence.rs:1023 — "assert_eq!(current_of(&message, "desk"), current);"; crates/mu-server/tests/presence.rs:1039 — "unfit("positions[0].world_id: required")"; crates/mu-server/tests/presence.rs:1043 — "assert_eq!(state.positions(), [""; 0]);" |  | 4 |
| The API gives the id of a world beside its name | MET | crates/mu-server/src/convert.rs:144 — "world_id: world_id(event.world_id),"; crates/mu-server/src/presence/api.rs:203 — "current_world_id: convert::world_id(world.map(\|world\| world.id)),"; crates/mu-cli/tests/worlds.rs:1285 — "assert_eq!((event.world.as_str(), &event.world_id), ("alpha/aria", &id));"; crates/mu-server/tests/presence.rs:936 — "assert_eq!(message.positions, [seen]);"; crates/mu-cli/tests/journal_backup.rs:442 — "(Some(WORLD), Some(id.as_str()))" |  | 4 |
| A request names a world that exists by its id | MET | crates/mu-server/src/service.rs:1059 — "if let Some(name) = listed_names(portal).remove(&id) {"; crates/mu-cli/tests/worlds.rs:156 — "raw.play.send(send_of(&id, "one")).await.unwrap();"; crates/mu-cli/tests/worlds.rs:171 — "let id = id_of(&session.client, "alpha/aria").await.to_lowercase();"; crates/mu-cli/tests/world_rename.rs:379 — "assert_eq!(listed, [("alpha/bryn".to_owned(), aria.id().to_string())]);" |  | 4 |
| The server refuses a request that breaks a rule of the schema | PARTIAL | crates/mu-server/src/service.rs:1026 — "pub(crate) fn checked(message: &impl proto::Rules) -> Result<(), ConnectError> {"; crates/mu-server/src/service.rs:1058 — "let id: Ulid = text.parse().map_err(\|_\| unfit("world_id: string.ulid"))?;"; crates/mu-cli/tests/worlds.rs:271 — "*code != ErrorCode::InvalidArgument" | The code holds: each handler calls `checked` first. But the only test of the scenario "Each call with a required id" is masked (ver-1). It passes for a handler with no `checked`, because `asked_world` gives `invalid_argument` with the same words for an empty id. | 4 |
| A call for an id that the server does not list fails with not_found | MET | crates/mu-server/src/service.rs:1071 — "Err(stored.map_or_else(\|\| unknown_world(id), unknown_world))"; crates/mu-cli/tests/worlds.rs:326 — "("not_found", "unknown world \\"01JG3ZK0A1B2C3D4E5F6G7H8J9\\"")"; crates/mu-cli/tests/worlds.rs:342 — "("not_found", "unknown world \\"alpha/bryn\\"")"; crates/mu-cli/tests/worlds.rs:359 — "("not_found", "not_found", vec!["alpha/aria"])" |  | 4 |
| A call of the store changes only the world of its id | MET | crates/mu-server/src/store/worlds.rs:312 — "still_named(&portal, &name, id)?;"; crates/mu-server/src/store/rename.rs:183 — "still_named(&portal, &old, id)?;"; crates/mu-server/src/service.rs:205 — ".filter(\|_\| self.portal.ids().held(name) == Some(id))"; crates/mu-server/tests/store.rs:2279 — "assert_eq!(error, WriteError::OtherWorld(aria.clone()));"; crates/mu-server/tests/store.rs:2305 — "assert_eq!(error, WriteError::OtherWorld(aria));"; crates/mu-server/src/service.rs:2984 — "(ErrorCode::NotFound, Some("unknown world \\"alpha/aria\\""))" |  | 4 |
| A mu verb finds the id for a typed name | PARTIAL | crates/mu-cli/src/reached.rs:133 — ".ok_or_else(\|\| format!("{name}: the server lists no world of this name"))?;"; crates/mu-cli/src/world.rs:380 — "Err(error) => fail(&error),"; crates/mu-cli/tests/world_edit.rs:807 — "&["alpha/bad: the server lists no world of this name"],"; crates/mu-cli/tests/world_edit.rs:827 — "assert!(!shown.contains("password for"), "{shown}");" | Each scenario holds and has a test. The code breaks the sentence "None of these verbs SHALL take an id, and none of them SHALL print one." Input: `mu world password-set alpha/aria` waits at its prompt while a restore gives the world another id. The verb then prints `unknown world "<id>"` (ver-2). | 4 |
| RecordTyped refuses a bad request | MET | crates/mu-server/src/service.rs:1623 — "let world = world_of(&self.portal, request.world_id)?;"; crates/mu-server/src/service.rs:1624 — "check_typed(request.text)?;"; crates/mu-server/src/service.rs:1071 — "Err(stored.map_or_else(\|\| unknown_world(id), unknown_world))"; crates/mu-server/src/service.rs:1111 — "if text.is_empty() {"; crates/mu-server/src/service.rs:1114 — "if text.len() > TYPED_MAX {"; crates/mu-server/src/service.rs:1121 — ".any(\|c\| c.is_control() && c != '\\n' && c != '\\t')"; crates/mu-cli/tests/typed.rs:107 — "refused(&session, &unlisted("zeta/zed"), "look").await,"; crates/mu-cli/tests/typed.rs:115 — "writes_no_event(&session, "").await;"; crates/mu-cli/tests/typed.rs:44 — "assert_eq!(after, before + 1);"; crates/mu-cli/tests/typed.rs:124 — "writes_no_event(&session, &"x".repeat(65_537)).await;"; crates/mu-cli/tests/typed.rs:130 — "writes_no_event(&session, "one\\rtwo").await;"; crates/mu-cli/tests/typed.rs:98 — "assert_eq!(typed_texts(&session).await, ["a\\tb"]);" |  | 4 |
| A search reads one world or each world | MET | crates/mu-server/src/service.rs:1419 — "checked(request.view())?;"; crates/mu-server/src/service.rs:1147 — "let world = world_of(portal, text)?;"; crates/mu-server/src/service.rs:1153 — "Some(SearchScope::EachWorld(_)) => None,"; crates/mu-server/src/service.rs:1071 — "Err(stored.map_or_else(\|\| unknown_world(id), unknown_world))"; crates/mu-cli/tests/search.rs:519 — "assert_eq!(texts(&reply), ["a dragon"]);"; crates/mu-cli/tests/search.rs:531 — "assert_eq!(lines, [("two dragons", BRYN), ("a dragon", ARIA)]);"; crates/mu-cli/tests/search.rs:539 — "assert_eq!(refusal, Refusal::NotFound)"; crates/mu-cli/tests/search.rs:551 — "assert!(message.contains("scope"), "{message}");" |  | 4 |
| SearchLines gives the lines that match | MET | crates/mu-proto/proto/mu/v1/portal.proto:1264 — "oneof scope {"; crates/mu-server/src/service.rs:1457 — "Response::ok(proto::SearchLinesResponse {"; crates/mu-cli/tests/search.rs:244 — "assert_eq!(reply.events, [streamed]);"; crates/mu-cli/tests/search.rs:262 — "assert_eq!(texts(&reply), ["a \\x1b[31mred\\x1b[0m dragon"]);"; crates/mu-cli/tests/search.rs:269 — "assert_eq!(reply.journal_id, journal_id(&session.server).await);" |  | 4 |
| The exclude patterns of a world drop its lines | MET | crates/mu-server/src/service.rs:1231 — "let mut test = drop_test(\|world\| portal.exclude(world));"; crates/mu-core/src/rules.rs:848 — "let text = cut(&plain, exclude.match_kib);"; crates/mu-cli/tests/search.rs:1060 — "assert_eq!(ic_lines(&global, &lines).await, ["Bob waves."]);"; crates/mu-cli/tests/search.rs:1066 — "assert_eq!(ic_lines(&excluding("['^<OOC>']"), &lines).await, [""; 0]);"; crates/mu-cli/tests/search.rs:1082 — "assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));"; crates/mu-cli/tests/search.rs:1099 — "assert_eq!(lines, [("<OOC> hi", BRYN)]);"; crates/mu-cli/tests/search.rs:1116 — "assert_eq!(texts(&reply), ["<OOC> hi"]);"; crates/mu-cli/tests/search.rs:1123 — "assert_eq!(ic_lines(&global, &[&long, "the END"]).await, [long]);" |  | 4 |
| A span for each API call | MET | crates/mu-server/src/service.rs:714 — "otel.name = format!("{service}/{method}"),"; crates/mu-server/src/service.rs:741 — "span.record("rpc.connect_rpc.error_code", error.code.as_str());"; crates/mu-server/src/service.rs:1060 — "Span::current().record("mu.world.name", tracing::field::display(&name));"; crates/mu-cli/tests/telemetry.rs:987 — "let span = one_span(&collector, "mu.v1.PlayService/Send");"; crates/mu-cli/tests/telemetry.rs:1044 — "subscribe.end_time_unix_nano <= send.start_time_unix_nano,"; crates/mu-cli/tests/telemetry.rs:1069 — "Some("not_found")" |  | 4 |
| The telemetry of the server names a world by its id too | PARTIAL | crates/mu-server/src/service.rs:1078 — "record_this_id(id);"; crates/mu-core/src/session.rs:110 — "mu.world.id = %id,"; crates/mu-server/src/service.rs:184 — "let found = self.login_of(&name, id).await;"; crates/mu-cli/tests/telemetry.rs:1091 — "assert_eq!(attribute(&span, "mu.world.id"), Some(id));"; crates/mu-cli/tests/telemetry_engine.rs:756 — "assert_eq!((disconnected(old), disconnected(new)), (Some(0), Some(1)));" | Each scenario holds and has a test. The sentence 'Each span and each metric of the server that carries `mu.world.name` for a listed world SHALL carry `mu.world.id`' does not hold for one input: a SetWorldPassword or GetSecretStore call for a listed world whose caller leaves while the call waits for the lock of the store. Its span has mu.world.name and no mu.world.id. See ver-1. | 4 |
| The telemetry holds no presence | MET | crates/mu-server/src/presence/api.rs:135 — "let world_of = \|id: &str\| names.get(&id.parse().ok()?).cloned();"; crates/mu-server/src/service.rs:1037 — "pub(crate) fn listed_names(portal: &Portal) -> HashMap<Ulid, WorldName> {"; crates/mu-cli/tests/telemetry.rs:1893 — "otter.states.borrow().current_world.is_some(),"; crates/mu-cli/tests/telemetry.rs:1903 — "attribute(&report, "mu.world.id")"; crates/mu-cli/tests/telemetry.rs:1910 — "assert!(!has_word(&export, word), "the export holds {word}");" |  | 4 |
| The span of a call carries the id of its request | PARTIAL | crates/mu-server/src/service.rs:1063 — "record_this_id(id);"; crates/mu-server/src/service.rs:1093 — "record_this_id(done.as_ref().ok().and_then(id_of).unwrap_or(asked));"; crates/mu-server/src/service.rs:185 — "record_this_id(id);"; crates/mu-cli/tests/telemetry.rs:1230 — "(Some("alpha/bryn"), Some(bryn.id().to_string()))"; crates/mu-cli/tests/telemetry.rs:1244 — "assert_eq!(attribute(&span, "mu.world.id"), Some(bryn.id().to_string()));"; crates/mu-cli/tests/telemetry.rs:1275 — "[Some(aria.id().to_string()), Some(aria.id().to_string())]"; crates/mu-cli/tests/telemetry.rs:1297 — "(Some("invalid_argument"), None, None)" | Each scenario holds and has a test. The sentence 'The span of a call other than `ReportPresence` whose request holds the id of a world SHALL carry that id in `mu.world.id`' does not hold for one input: a SetWorldPassword or GetSecretStore call whose caller leaves while the call waits for the lock of the store, such as during a rename. The future is dropped at service.rs:184, before the record at service.rs:185. See ver-1. | 4 |
| The screen follows a rename of a world | MET | crates/mu-model/src/server.rs:541 — "let index = self.session.rename(index, name);"; crates/mu-tui/src/geometry.rs:280 — "let label = world.name.parse::<WorldName>().map_or_else("; crates/mu-tui/src/statusline.rs:40 — "Segment::World => Some(clean(&world.name)),"; crates/mu-model/src/state.rs:341 — "tabs.infos(\|world\| tab_lead(self.session.name_of(world)))"; crates/mu-tui/tests/app.rs:287 — "assert_eq!(top(&mut app), "[alpha/cara] beta/bryn");"; crates/mu-tui/tests/app.rs:289 — "assert_eq!(block_rows(&mut app, "editor"), ["draft"]);"; crates/mu-cli/tests/client.rs:1200 — "rows.first().is_some_and(current) && holds_the_line(rows)"; crates/mu-model/tests/world_ids.rs:125 — "assert_eq!(rig.core.history(id(ARIA)), ["look"]);" |  | 4 |
| The screen keeps a world whose name gets another id | MET | crates/mu-tui/src/model.rs:269 — "self.editors.move_world(each.from, each.to);"; crates/mu-tui/src/model.rs:275 — "before = Some(each.to);"; crates/mu-model/src/server.rs:499 — "Some(index) => self.move_world(index, id),"; crates/mu-tui/tests/app.rs:303 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:304 — "assert_eq!(block_rows(&mut app, "editor"), ["draft"]);" |  | 4 |
| A remove refuses a world that it cannot remove | MET | crates/mu-cli/src/reached.rs:133 — ".ok_or_else(\|\| format!("{name}: the server lists no world of this name"))?;"; crates/mu-server/src/store/worlds.rs:409 — "if self.fake_worlds.contains(world) {"; crates/mu-server/src/store/worlds.rs:535 — ""{world}: {deleted} is a directory, not a character file""; crates/mu-server/src/store/worlds.rs:545 — ""{world}: no configured world has this name: {deleted} does not exist""; crates/mu-server/src/service.rs:1881 — "checked(request.view())?;"; crates/mu-cli/tests/world_edit.rs:623 — "&["alpha/nobody: the server lists no world of this name"],"; crates/mu-cli/tests/world_edit.rs:636 — "assert_eq!(names(&server).await, ["alpha/aria"]);"; crates/mu-cli/tests/world_edit.rs:994 — "&["characters/alpha/aria.toml is a directory, not a character file"],"; crates/mu-cli/tests/world_edit.rs:1010 — "assert_eq!(code, ErrorCode::InvalidArgument);"; crates/mu-cli/tests/world_edit.rs:1011 — "assert!(message.contains("world_id"), "{message}");" |  | 4 |
| A world call needs a configuration directory | MET | crates/mu-server/src/store/worlds.rs:415 — "WriteError::Refused("the server has no configuration directory".to_owned())"; crates/mu-server/src/store/worlds.rs:227 — "let root = store.world_root(&request.name)?;"; crates/mu-cli/tests/world_edit.rs:713 — "assert!(exists(&conf, "characters/alpha/aria.toml"));"; crates/mu-cli/tests/world_edit.rs:725 — "exits_naming(&output, 1, &["no configuration directory"]);"; crates/mu-server/tests/store.rs:1626 — "WriteError::Refused("the server has no configuration directory".to_owned())" |  | 4 |
| A rename refuses a server that cannot do it | MET | crates/mu-server/src/service.rs:1922 — "return Err(marked(convert::status(&PortalError::WaitsForRestore)));"; crates/mu-server/src/convert.rs:23 — "\| PortalError::WaitsForRestore => ConnectError::failed_precondition(message),"; crates/mu-server/src/store/rename.rs:353 — "if self.secrets.store_kind().is_none() {"; crates/mu-server/src/store/rename.rs:358 — "let password = load_password(self.secrets.as_ref(), reference)"; crates/mu-cli/src/world.rs:457 — "Err(error) => fail(&error),"; crates/mu-cli/tests/world_rename.rs:533 — "exits_naming(&output, 1, &["waits for a restore"]);"; crates/mu-cli/tests/world_rename.rs:555 — "exits_naming(&output, 1, &["no store for passwords"]);"; crates/mu-server/tests/store.rs:1820 — "names: "no store for passwords","; crates/mu-server/tests/store.rs:1852 — "assert_eq!(tree(dir.path()), before, "{:?}", refusal.worlds);"; crates/mu-cli/tests/world_rename.rs:642 — "exits_naming(&output, 1, &["op://MUSH/abc123/password"]);"; crates/mu-cli/tests/world_rename.rs:653 — "reads == 1 && op_run(&runs[before..], "create", \|_\| true).is_none()," |  | 4 |
| A command reaches only its world | MET | crates/mu-server/src/service.rs:1602 — "let world = world_of(&self.portal, request.world_id)?;"; crates/mu-server/src/service.rs:1059 — "if let Some(name) = listed_names(portal).remove(&id) {"; crates/mu-server/src/service.rs:1071 — "Err(stored.map_or_else(\|\| unknown_world(id), unknown_world))"; crates/mu-server/src/service.rs:1609 — "seq: seq.map(\|seq\| seq.0),"; crates/mu-server/src/convert.rs:19 — "PortalError::NotConnected(_)"; crates/mu-cli/tests/worlds.rs:127 — "assert!(ash.into_iter().all(\|event\| !event.text.contains("one")));"; crates/mu-cli/tests/worlds.rs:136 — "assert_eq!(error.unwrap_err().code_name(), "not_found");"; crates/mu-cli/tests/worlds.rs:393 — "assert_eq!(error.code_name(), "failed_precondition");"; crates/mu-core/tests/portal.rs:76 — "Err(PortalError::NotConnected(world_name("alpha/aria")))"; crates/mu-core/tests/connection.rs:725 — "matches!(refused, Err(PortalError::NotConnected(_))),"; crates/mu-server/src/convert.rs:180 — "ErrorCode::FailedPrecondition,"; crates/mu-core/tests/portal.rs:90 — "assert_eq!(game.wait_for_lines(2).await[1], "");"; crates/mu-core/tests/scripts.rs:140 — "Ok(None)" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The span of a send | crates/mu-cli/tests/client_library.rs: a_send_makes_a_client_span | covered | pass | 4 |
| The span of a refused call | crates/mu-cli/tests/client_library.rs: a_refused_call_marks_its_span | covered | pass | 4 |
| The span of a refused stream | crates/mu-cli/tests/client_library.rs: a_refused_stream_marks_its_span | covered | pass | 4 |
| The span of a call with no answer | crates/mu-cli/tests/client_library.rs: a_call_with_no_answer_marks_its_span | covered | pass | 4 |
| A report of the presence makes no client span | crates/mu-cli/tests/client_library.rs: a_report_of_the_presence_makes_no_client_span | covered | pass | 4 |
| No text in a field | crates/mu-cli/tests/client_library.rs: a_span_holds_no_text | covered | pass | 4 |
| The text that mu writes | crates/mu-client/src/world_id.rs: the_text_that_mu_writes | covered | pass | 4 |
| A text in lower case | crates/mu-client/src/world_id.rs: a_text_in_lower_case | covered | pass | 4 |
| A name | crates/mu-client/src/world_id.rs: a_name | covered | pass | 4 |
| An empty text | crates/mu-client/src/world_id.rs: an_empty_text | covered | pass | 4 |
| A first character above 7 | crates/mu-client/src/world_id.rs: a_first_character_above_7 | covered | pass | 4 |
| A letter that the alphabet does not have | crates/mu-client/src/world_id.rs: a_letter_that_the_alphabet_does_not_have | covered | pass | 4 |
| A listed name | crates/mu-cli/tests/client_library.rs: a_listed_name | covered | pass | 4 |
| A name with another case | crates/mu-cli/tests/client_library.rs: a_name_with_another_case | covered | pass | 4 |
| The id of a world | crates/mu-model/tests/snapshot.rs: the_id_of_a_world | covered | pass | 4 |
| A new list gives another id | crates/mu-model/tests/snapshot.rs: a_new_list_gives_another_id | covered | pass | 4 |
| A server that gives no id | crates/mu-model/tests/snapshot.rs: a_server_that_gives_no_id | covered | pass | 4 |
| A text that is no id | crates/mu-model/tests/snapshot.rs: a_text_that_is_no_id | covered | pass | 4 |
| Two worlds with no id give one warning | crates/mu-model/tests/snapshot.rs: two_worlds_with_no_id_give_one_warning | covered | pass | 4 |
| A search | crates/mu-model/tests/search.rs: a_search | covered | pass | 4 |
| A search of all worlds | crates/mu-model/tests/search.rs: a_search_of_all_the_worlds | covered | pass | 4 |
| A new search replaces the one before it | crates/mu-model/tests/search.rs: a_new_search_replaces_the_one_before_it | covered | pass | 4 |
| A rename keeps the lines and the current world | crates/mu-model/tests/world_ids.rs: a_rename_keeps_the_lines_and_the_current_world | covered | pass | 4 |
| A rename that changes the order | crates/mu-model/tests/world_ids.rs: a_rename_that_changes_the_order | covered | pass | 4 |
| A rename of another world that changes the order | crates/mu-model/tests/world_ids.rs: a_rename_of_another_world_that_changes_the_order | covered | pass | 4 |
| A rename keeps the input history | crates/mu-model/tests/world_ids.rs: a_rename_keeps_the_input_history | covered | pass | 4 |
| An event after a rename | crates/mu-model/tests/world_ids.rs: an_event_after_a_rename | covered | pass | 4 |
| A list in the middle of a rename | crates/mu-model/tests/world_ids.rs: a_list_in_the_middle_of_a_rename | covered | pass | 4 |
| A rename and an add of the old name | crates/mu-model/tests/world_ids.rs: a_rename_and_an_add_of_the_old_name | covered | pass | 4 |
| An event with a name that the list does not have yet | crates/mu-model/tests/world_ids.rs: an_event_with_a_name_that_the_list_does_not_have_yet | covered | pass | 4 |
| An event with no id | crates/mu-model/tests/world_ids.rs: an_event_with_no_id | covered | pass | 4 |
| A restore with the list first | crates/mu-model/tests/world_ids.rs: a_restore_with_the_list_first | covered | pass | 4 |
| A restore with events before the list | crates/mu-model/tests/world_ids.rs: a_restore_with_events_before_the_list | covered | pass | 4 |
| A Reset that keeps the ids | crates/mu-model/tests/world_ids.rs: a_reset_that_keeps_the_ids | covered | pass | 4 |
| Another world takes a name with no Reset | crates/mu-model/tests/world_ids.rs: another_world_takes_a_name_with_no_reset | covered | pass | 4 |
| A rename that gives another layout ends an edit | crates/mu-model/tests/layout_edit.rs: a_rename_that_gives_another_layout_ends_an_edit | covered | pass | 4 |
| A restore with a list from before the Reset | crates/mu-model/tests/world_ids.rs: a_restore_with_a_list_from_before_the_reset | covered | pass | 4 |
| A text after a restore waits for the answer before it | crates/mu-model/tests/world_ids.rs: a_text_after_a_restore_waits_for_the_answer_before_it | covered | pass | 4 |
| A returned text after a restore | crates/mu-model/tests/world_ids.rs: a_returned_text_after_a_restore_names_the_id_of_its_editor | covered | pass | 4 |
| A swap of a world that moves | crates/mu-model/tests/layout_edit.rs: a_swap_of_a_world_that_moves_names_its_new_id | covered | pass | 4 |
| The new name after a rename | crates/mu-model/tests/world_ids.rs: the_new_name_after_a_rename | covered | pass | 4 |
| The old name after a rename | crates/mu-model/tests/world_ids.rs: the_old_name_after_a_rename | covered | pass | 4 |
| An id as the argument | crates/mu-model/tests/world_ids.rs: an_id_as_the_argument | covered | pass | 4 |
| A send | crates/mu-model/src/calls.rs: a_send | covered | pass | 4 |
| A search of one world and of each world | crates/mu-model/src/calls.rs: a_search_of_one_world_and_of_each_world | covered | pass | 4 |
| A report with no current world | crates/mu-model/tests/drive.rs: a_report_with_no_current_world | covered | pass | 4 |
| A send to a world that another client removed | crates/mu-model/tests/world_ids.rs: a_send_to_a_world_that_another_client_removed | covered | pass | 4 |
| A connect to a world that another client removed | crates/mu-model/tests/world_ids.rs: a_connect_to_a_world_that_another_client_removed | covered | pass | 4 |
| A search of a world that another client removed | crates/mu-model/tests/world_ids.rs: a_search_of_a_world_that_another_client_removed | covered | pass | 4 |
| A refusal with another code | crates/mu-model/tests/world_ids.rs: a_refusal_with_another_code | covered | pass | 4 |
| A world that another client removed | crates/mu-server/src/presence/tests.rs: a_world_that_another_client_removed | partial | pass | 4 |
| An unknown current world | crates/mu-server/src/presence/tests.rs: an_unknown_current_world | partial | pass | 4 |
| The last event | crates/mu-server/src/presence/tests.rs: the_last_event_and_the_one_after_it | covered | pass | 4 |
| A position past the last event | crates/mu-server/src/presence/tests.rs: the_last_event_and_the_one_after_it | covered | pass | 4 |
| A report about another journal | crates/mu-server/src/presence/tests.rs: a_report_about_another_journal | covered | pass | 4 |
| A report with no current world | crates/mu-server/tests/presence.rs: a_report_with_no_current_world | covered | pass | 4 |
| A report that says nothing about its current world | crates/mu-server/tests/presence.rs: a_report_that_says_nothing_about_its_current_world | covered | pass | 4 |
| A position with no id | crates/mu-server/tests/presence.rs: a_position_with_no_id | covered | pass | 4 |
| The id of an event | crates/mu-cli/tests/worlds.rs: the_id_of_an_event | covered | pass | 4 |
| The id of an added world | crates/mu-cli/tests/worlds.rs: the_id_of_an_added_world | covered | pass | 4 |
| The id of the current world of a device | crates/mu-server/tests/presence.rs: the_id_of_the_current_world_of_a_device | covered | pass | 4 |
| A record with no current world | crates/mu-server/tests/presence.rs: a_record_with_no_current_world | covered | pass | 4 |
| The id in a line of a backup | crates/mu-cli/tests/journal_backup.rs: the_id_in_a_line_of_a_backup | covered | pass | 4 |
| A send by the id | crates/mu-cli/tests/worlds.rs: a_send_by_the_id | covered | pass | 4 |
| A rename by the id and the new name | crates/mu-cli/tests/world_rename.rs: a_rename_by_the_id_and_the_new_name | covered | pass | 4 |
| An id in lower case | crates/mu-cli/tests/worlds.rs: an_id_in_lower_case | covered | pass | 4 |
| A request with no id | crates/mu-cli/tests/worlds.rs: a_request_with_no_id | covered | pass | 4 |
| A name in the place of an id | crates/mu-cli/tests/worlds.rs: a_name_in_the_place_of_an_id | covered | pass | 4 |
| Each call with a required id | crates/mu-cli/tests/worlds.rs: each_call_with_a_required_id | partial | pass | 4 |
| A read of the secret store with no choice | crates/mu-cli/tests/worlds.rs: a_read_of_the_secret_store_with_no_choice | covered | pass | 4 |
| A read of the general store | crates/mu-cli/tests/worlds.rs: a_read_of_the_general_store | covered | pass | 4 |
| A password stays out of the message | crates/mu-cli/tests/worlds.rs: a_password_stays_out_of_the_message | covered | pass | 4 |
| An id that the journal does not know | crates/mu-cli/tests/worlds.rs: an_id_that_the_journal_does_not_know | covered | pass | 4 |
| A call with the id of a removed world | crates/mu-cli/tests/worlds.rs: a_call_with_the_id_of_a_removed_world | covered | pass | 4 |
| A remove and a rename of an id that the server does not list | crates/mu-cli/tests/worlds.rs: a_remove_and_a_rename_of_an_id_that_the_server_does_not_list | covered | pass | 4 |
| A password for an id that the server does not list | crates/mu-cli/tests/worlds.rs: a_password_for_an_id_that_the_server_does_not_list | covered | pass | 4 |
| A remove for an id that the name no longer has | crates/mu-server/tests/store.rs: a_remove_for_an_id_that_the_name_no_longer_has | covered | pass | 4 |
| A rename for an id that the name no longer has | crates/mu-server/tests/store.rs: a_rename_for_an_id_that_the_name_no_longer_has | covered | pass | 4 |
| A password call for an id that the name no longer has | crates/mu-server/src/service.rs: a_password_call_for_an_id_that_the_name_no_longer_has | covered | pass | 4 |
| A character file that the server does not list | crates/mu-cli/tests/world_edit.rs: a_character_file_that_the_server_does_not_list | covered | pass | 4 |
| A good file before its reload | crates/mu-cli/tests/world_edit.rs: remove_a_world_before_its_reload | covered | pass | 4 |
| A rename of a name that the server does not list | crates/mu-cli/tests/world_rename.rs: a_rename_of_a_name_that_the_server_does_not_list | covered | pass | 4 |
| A password for a name that the server does not list | crates/mu-cli/tests/world_edit.rs: a_password_for_a_name_that_the_server_does_not_list | covered | pass | 4 |
| An id in the place of a name | crates/mu-cli/tests/world_edit.rs: an_id_in_the_place_of_a_name | covered | pass | 4 |
| An unknown world | crates/mu-cli/tests/typed.rs: an_unknown_world | covered | pass | 4 |
| An empty text | crates/mu-cli/tests/typed.rs: an_empty_text | covered | pass | 4 |
| A text at the size limit | crates/mu-cli/tests/typed.rs: a_text_at_the_size_limit | covered | pass | 4 |
| A carriage return | crates/mu-cli/tests/typed.rs: a_carriage_return | covered | pass | 4 |
| A tab is kept | crates/mu-cli/tests/typed.rs: a_tab_is_kept | covered | pass | 4 |
| One world | crates/mu-cli/tests/search.rs: one_world | covered | pass | 4 |
| Each world | crates/mu-cli/tests/search.rs: each_world | covered | pass | 4 |
| An unknown world | crates/mu-cli/tests/search.rs: an_unknown_world | covered | pass | 4 |
| A request with no scope | crates/mu-cli/tests/search.rs: a_request_with_no_scope | covered | pass | 4 |
| A line of an earlier run of the server | crates/mu-cli/tests/search.rs: a_line_of_an_earlier_run_of_the_server | covered | pass | 4 |
| The line keeps its colors | crates/mu-cli/tests/search.rs: the_line_keeps_its_colors | covered | pass | 4 |
| The reply names the journal | crates/mu-cli/tests/search.rs: the_reply_names_the_journal | covered | pass | 4 |
| A pattern drops a line | crates/mu-cli/tests/search.rs: a_pattern_drops_a_line | covered | pass | 4 |
| A line with a color | crates/mu-cli/tests/search.rs: a_line_with_a_color | covered | pass | 4 |
| A pattern that comes after the line | crates/mu-cli/tests/search.rs: a_pattern_that_comes_after_the_line | covered | pass | 4 |
| Each world has its own patterns | crates/mu-cli/tests/search.rs: each_world_has_its_own_patterns | covered | pass | 4 |
| A world that the configuration no longer has | crates/mu-cli/tests/search.rs: a_world_that_the_configuration_no_longer_has | covered | pass | 4 |
| A pattern sees only the first KiB | crates/mu-cli/tests/search.rs: a_pattern_sees_only_the_first_kib | covered | pass | 4 |
| The span of a Send | crates/mu-cli/tests/telemetry.rs: span_of_a_send | covered | pass | 4 |
| The span of a Subscribe | crates/mu-cli/tests/telemetry.rs: span_of_a_subscribe | covered | pass | 4 |
| A failed call | crates/mu-cli/tests/telemetry.rs: span_of_a_failed_call | covered | pass | 4 |
| The id on the span of a send | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_send | covered | pass | 4 |
| The id on the span of a command and of a connection | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_command_and_of_a_connection | covered | pass | 4 |
| The id on a metric of the journal | crates/mu-cli/tests/telemetry.rs: the_id_on_a_metric_of_the_journal | covered | pass | 4 |
| The gauge after a restore | crates/mu-cli/tests/telemetry_engine.rs: the_gauge_after_a_restore | covered | pass | 4 |
| The id on the span of an add | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_an_add | covered | pass | 4 |
| A call for an unknown world | crates/mu-cli/tests/telemetry.rs: a_call_for_an_unknown_world | covered | pass | 4 |
| A report in the export | crates/mu-cli/tests/telemetry.rs: a_report_leaves_no_trace_in_the_export | covered | pass | 4 |
| The id on the span of a remove | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_remove | covered | pass | 4 |
| The id on the span of a rename | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_rename | covered | pass | 4 |
| The id on the span of a password call | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_password_call | covered | pass | 4 |
| A text that is no id | crates/mu-cli/tests/telemetry.rs: a_text_that_is_no_id | covered | pass | 4 |
| A renamed world keeps its screen | crates/mu-tui/tests/app.rs: a_renamed_world_keeps_its_screen | covered | pass | 4 |
| A rename by a verb while a client is attached | crates/mu-cli/tests/client.rs: a_rename_by_a_verb_while_a_client_is_attached | covered | pass | 4 |
| A world with another id keeps its typed text | crates/mu-tui/tests/app.rs: a_world_with_another_id_keeps_its_typed_text | covered | pass | 4 |
| An unknown world | crates/mu-cli/tests/world_edit.rs: remove_an_unknown_world | covered | pass | 4 |
| A fake world | crates/mu-cli/tests/world_edit.rs: remove_a_fake_world | covered | pass | 4 |
| A directory at the character path | crates/mu-cli/tests/world_edit.rs: remove_a_directory_at_the_character_path | covered | pass | 4 |
| The API refuses a bad id | crates/mu-cli/tests/world_edit.rs: the_api_refuses_a_bad_id | covered | pass | 4 |
| A missing directory | crates/mu-cli/tests/world_edit.rs: a_missing_directory_is_made | covered | pass | 4 |
| No directory | crates/mu-cli/tests/world_edit.rs: no_directory_is_refused | covered | pass | 4 |
| A server that waits for a restore | crates/mu-cli/tests/world_rename.rs: a_server_that_waits_for_a_restore_refuses | covered | pass | 4 |
| A server with no store for passwords | crates/mu-cli/tests/world_rename.rs: a_server_with_no_store_refuses_a_made_item; crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing | covered | fail | 4 |
| A password that the server cannot read | crates/mu-cli/tests/world_rename.rs: a_password_that_the_server_cannot_read_is_refused | covered | pass | 4 |
| Two characters on one game | crates/mu-cli/tests/worlds.rs: two_characters_on_one_game | covered | pass | 4 |
| An unknown world | crates/mu-cli/tests/worlds.rs: send_to_unknown_world | covered | pass | 4 |
| A world that is not connected | crates/mu-cli/tests/worlds.rs: send_to_disconnected_world | covered | pass | 4 |
| A world that is still connecting | crates/mu-core/tests/portal.rs: send_to_connecting_world | covered | pass | 4 |
| A world that waits to reconnect | crates/mu-core/tests/connection.rs: send_to_reconnecting_world | covered | pass | 4 |
| An empty line | crates/mu-cli/tests/worlds.rs: empty_send_reaches_game | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `git merge-base --is-ancestor origin/main HEAD` (round 4)
- exit 0: `mise run deny` (round 4)
- exit 0: `cargo nextest run -p mu-proto --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --test typed --test search --locked` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --test world_rename --test world_edit --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --test world_edit --locked` (round 4)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(a_password_call_for_an_id_that_the_name_no_longer_has)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(presence)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked` (round 4)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --test world_rename --locked` (round 4)
- exit 0: `mise run test` (round 4)
- exit 0: `cargo build --manifest-path spikes/native-log/Cargo.toml --locked` (round 4)
- exit 0: `cargo build --manifest-path spikes/mldsa-handshake/Cargo.toml --locked` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_send_makes_a_client_span)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_call_marks_its_span)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_stream_marks_its_span)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_with_no_answer_marks_its_span)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_report_of_the_presence_makes_no_client_span)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_span_holds_no_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)the_text_that_mu_writes$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_text_in_lower_case$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_name$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)an_empty_text$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_first_character_above_7$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_letter_that_the_alphabet_does_not_have$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_listed_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_name_with_another_case)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_server_that_waits_for_a_restore_refuses)'` (round 4)
- exit 4: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_server_with_no_store_refuses_a_made_item)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_refused_rename_changes_nothing)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_password_that_the_server_cannot_read_is_refused)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=two_characters_on_one_game)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=send_to_unknown_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=send_to_disconnected_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=send_to_connecting_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=send_to_reconnecting_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=empty_send_reaches_game)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_id_of_a_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_new_list_gives_another_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_server_that_gives_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_text_that_is_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=two_worlds_with_no_id_give_one_warning)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_search)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_search_of_all_the_worlds)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_new_search_replaces_the_one_before_it)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_rename_keeps_the_lines_and_the_current_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_rename_that_changes_the_order)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_rename_of_another_world_that_changes_the_order)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_rename_keeps_the_input_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=an_event_after_a_rename)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_list_in_the_middle_of_a_rename)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_rename_and_an_add_of_the_old_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=an_event_with_a_name_that_the_list_does_not_have_yet)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=an_event_with_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_restore_with_the_list_first)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_restore_with_events_before_the_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_reset_that_keeps_the_ids)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=another_world_takes_a_name_with_no_reset)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_rename_that_gives_another_layout_ends_an_edit)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_restore_with_a_list_from_before_the_reset)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_text_after_a_restore_waits_for_the_answer_before_it)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_returned_text_after_a_restore_names_the_id_of_its_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=a_swap_of_a_world_that_moves_names_its_new_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=the_new_name_after_a_rename)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=the_old_name_after_a_rename)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=an_id_as_the_argument)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_send$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_search_of_one_world_and_of_each_world$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test drive --locked -E 'test(=a_report_with_no_current_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_send_to_a_world_that_another_client_removed)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_connect_to_a_world_that_another_client_removed)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_search_of_a_world_that_another_client_removed)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=a_refusal_with_another_code)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_world_that_another_client_removed$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_unknown_current_world$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_last_event_and_the_one_after_it$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_report_about_another_journal$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_report_with_no_current_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_report_that_says_nothing_about_its_current_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_position_with_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_an_event)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_an_added_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_id_of_the_current_world_of_a_device)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_record_with_no_current_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_id_in_a_line_of_a_backup)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_send_by_the_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_rename_by_the_id_and_the_new_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=an_id_in_lower_case)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_request_with_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_name_in_the_place_of_an_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=each_call_with_a_required_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_read_of_the_secret_store_with_no_choice)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_read_of_the_general_store)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_password_stays_out_of_the_message)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=an_id_that_the_journal_does_not_know)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_call_with_the_id_of_a_removed_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_remove_and_a_rename_of_an_id_that_the_server_does_not_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_password_for_an_id_that_the_server_does_not_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_remove_for_an_id_that_the_name_no_longer_has)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_rename_for_an_id_that_the_name_no_longer_has)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_password_call_for_an_id_that_the_name_no_longer_has$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_character_file_that_the_server_does_not_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_world_before_its_reload)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_rename_of_a_name_that_the_server_does_not_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_password_for_a_name_that_the_server_does_not_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_id_in_the_place_of_a_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test typed --locked -E 'test(=an_unknown_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test typed --locked -E 'test(=an_empty_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test typed --locked -E 'test(=a_text_at_the_size_limit)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test typed --locked -E 'test(=a_carriage_return)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test typed --locked -E 'test(=a_tab_is_kept)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=one_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=each_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=an_unknown_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_request_with_no_scope)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_of_an_earlier_run_of_the_server)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_line_keeps_its_colors)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_reply_names_the_journal)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_drops_a_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_a_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_comes_after_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=each_world_has_its_own_patterns)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_world_that_the_configuration_no_longer_has)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_sees_only_the_first_kib)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_send)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_subscribe)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_failed_call)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_send)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_command_and_of_a_connection)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_a_metric_of_the_journal)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=the_gauge_after_a_restore)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_an_add)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_call_for_an_unknown_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_report_leaves_no_trace_in_the_export)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_remove)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_rename)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_password_call)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_text_that_is_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_renamed_world_keeps_its_screen)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_rename_by_a_verb_while_a_client_is_attached)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_world_with_another_id_keeps_its_typed_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_an_unknown_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_fake_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_directory_at_the_character_path)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=the_api_refuses_a_bad_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_missing_directory_is_made)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=no_directory_is_refused)'` (round 4)

## Dropped

None.

## Lens notes

- verify: Task 10.2 is open. Its check needs the verdict of this review, and its pull request comes after it, so it is no open-task finding. The controller must still see that the skill brand-compliance and the suite review of that task run.
- verify: The other seven read checks of the tasks 9.1 and 9.2 hold.
- verify: The pages decisions/telemetry.md (line 62) and guides/telemetry.md (line 72) say that the span of each client call that names a world holds both fields. The client span of AddWorld and of a layout entry holds only mu.world.name, because the client sends a name there.
- verify: This batch read the build script and the checks of mu-proto, the new crates and the entries of deny.toml and renovate.json against D3, D4 and D18, and found no drift. The server, the client core, the terminal client and the verbs belong to the other batches.
- verify: unlisted-edge: a command with the name of a world that only an event gave, and that no list held yet, acts on that world, because find_named falls back to it.
- verify: The tests of the driver wait for a request in the channel of the fake server, or for the answer in the channel of the replies. Each one is the state that the next step reads, so no wait is unproven.
- verify: The one open task, 10.2, holds only the reviews and the pull request, so it gives no finding.
- verify: This batch checked the decisions that its two requirements rest on: D8, and the parts of D1 to D5, D7 and D9 that a report uses. The code follows them. The other batches hold the rest.
- verify: The code of 'The server ignores a position that it cannot use' holds in each scenario. Only the proof that the call stays open is missing.
- verify: unlisted-edge: a report that arrives while a rename lists its world under no name loses the position of that world, and the client does not send the same number again on that call.
- verify: Task 10.2 is open. It holds this review, and its verification reads the verdict of this review, so it cannot close before the merge of the round. It also names the brand check, the suite review and the pull request.
- verify: The tests a_request_with_no_id, a_name_in_the_place_of_an_id and a_read_of_the_secret_store_with_no_choice also pass with no `checked` in their handler, because the handler has a second refusal with the same words. The behavior of their scenarios still holds then, so they count as covered.
- verify: The tests an_unknown_world_is_refused and a_rename_of_a_name_that_the_server_does_not_list in crates/mu-cli/tests/world_rename.rs make the same call, and the second one asserts all that the first one asserts.
- verify: The test an_unknown_world asserts the code not_found and does not assert that no event is written. The scenario does not ask for it, and the handler returns before it reaches the engine.
- verify: Task 10.2 is open in apply.json. It is the task of this review and of the steps that wait for its verdict, so it is no open-task finding.
- verify: The read checks of tasks.md belong to batch 1 and were not read here.
- verify: Scope of this batch: only the code and the tests of the three line-search requirements. The other batches read the other requirements, decisions and read checks.
- verify: Task 10.2 is open. It holds this review and the steps that follow it (the suite review, the pull request and its label), so it is no open-task finding.
- verify: search_of refuses a request with no scope with the same code and message as checked does (service.rs:1154). So a_request_with_no_scope proves the behavior of the call, and not that the handler calls checked. The schema rule itself has the test a_choice_with_no_value_breaks_the_rule in mu-proto.
- verify: unlisted-edge: search_of turns the id into a name, and the journal then searches by that name. If a rename of the world lands between the two steps, the search reads the old name. D5 states that a handler works by the name after the lookup.
- verify: Waits read: Session::line reads an event of the stream, which the journal already holds, and SETTINGS_APPLIED is recorded after the session published its new patterns (session.rs on_replace). Both prove the state that the next search needs.
- verify: Task 10.2 is open. It holds this review, the suite review and the pull request, and its own verification is the approval of this review, so this batch writes no open-task finding for it.
- verify: ver-1 rests on a read of the code and not on a run. The documentation of connectrpc 0.10.0 (src/deadline.rs) says that a cancelled handler cancels what it awaits, and the test an_add_whose_caller_leaves_marks_its_span_with_the_id drops a call the same way.
- verify: D7 holds in the four handlers of a normal call: each one records the id after the store answered or after the read of the store and the second compare.
- verify: I6 and I9 hold in crates/mu-server/src/service.rs: checked runs before each read of a field, and the functions that record a world are private to that file, so the handler of the reports cannot call them.
- verify: The test the_gauge_after_a_restore changes the id through Portal::refresh_ids and not through a restore of a backup. It asserts both values of the gauge that the scenario names.
- verify: The test a_world_with_another_id_keeps_its_typed_text uses beta/bryn, the second world, in place of alpha/aria. This is stronger: a core that loses the current world falls back to alpha/aria, and the assertion of the top row then fails.
- verify: No test of the terminal client asserts that no row holds an id. By a read, the tabs, the statusline and the tab leads use the name, and a not_found of a send, a control call, a typed text and a search shows the text of the client with the name.
- verify: The read checks of tasks.md belong to batch 1. This batch did not read them.
- verify: remove_a_fake_world (crates/mu-cli/tests/world_edit.rs:628, not changed by the diff) has no character file, so the missing-file refusal of delete_character would also satisfy it. The shared fake check of world_root is held by an_add_of_a_fake_world_is_refused in the same file, which fails without it. No test removes a fake world that also has a character file.
- verify: the_api_refuses_a_bad_id proves the refusal and not which layer makes it: without `checked` in the RemoveWorld handler, the parse in asked_world (crates/mu-server/src/service.rs:1058) gives the same code and a message with `world_id`. The caller sees the same behavior, so this is no finding here. The same holds for the RemoveWorld and RenameWorld entries of each_call_with_a_required_id, the test of I1, which another batch grades.
- verify: unlisted-edge: a server with no configuration directory and a fake world does list a world, although the requirement says that such a server lists none. A remove there still fails, with the text for a fake world, which names the world.
- verify: The one open task, 10.2, is the review and the pull request, so it gives no finding.
- verify: The test a_server_with_no_store_refuses_a_made_item has cfg(not(target_os = "macos")), so a verification run on macOS does not compile it. The grade rests on a_refused_rename_changes_nothing of the store for that platform, and the Linux job of CI runs the test of the verb.
- verify: No test asserts the code failed_precondition of a rename while the server waits for a restore. The scenario asks only for the text and the exit status, and the code comes from convert.rs line 23.
- verify: Task 10.2 is open. Its steps are the reviews and the pull request after them, so it gets no open-task finding.
- verify: This batch read the tests of its own requirement and the shared helpers that they use. The other changed tests belong to the batches of their requirements.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The span of a call carries the id of its request"],"The span of a call whose request holds the id of a world SHALL carry that id in `mu.world.id`."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | pap-1: The new telemetry requirement asks for the world id on the span of each call whose request holds one. ReportPresence is such a call, and the main spec forbids its current world in telemetry. D7 and D8 give no exception.; ped-6: The new telemetry rule also reaches `ReportPresence`, whose request holds ids of worlds. An unchanged requirement forbids a current world in each span of the presence. The existing test of that rule reads only `mu.world.name`, so an id of the current world on the span passes it. |
| R-2 | 1 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"The client keeps that world, its place as the current world and its typed text."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | pap-2: After a restore, a replayed event can come before the new list. D11 then makes an unlisted world for the new id, so the list finds a held id, step 3 does not run, and the old world leaves with the current place and the typed text.; ped-2: No decision and no task keeps the typed text when a world gets another id. The terminal client holds the editors, the edits and the scroll places by the id, and nothing tells it that the core moved a world from one id to another. The editor of the new id is then empty. |
| R-3 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: A mu verb finds the id for a typed name"],"IF the list holds no world with that name, THEN the verb SHALL make no other call"] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | On a server with no configuration directory, mu world remove now stops at the list and says that the server lists no world. The main requirement that this error says there is no configuration directory stays as it is and becomes false for a remove. |
| R-4 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for each API call"],"If an allowed call names a world, it SHALL carry `mu.world.name`."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The delta changes the requirement for the API span but keeps the sentence that each allowed call that names a world carries the name. The new requirement and D7 record no name for an id that the server does not list, so the two requirements conflict. |
| R-5 | 1 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Requirement: A snapshot gives the id of each world"],"holds the name of that world under an id that the core does not hold, the core SHALL keep that world under the new id"] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | After a restore, the replayed events make the core hold the new id before the list comes. The move of the world to its new id then never runs: step 3 needs an id that the core does not hold. The held world leaves the list, and its place as the current world and its typed text go with it. The test feeds only two lists, so it passes. |
| R-6 | 1 | 4 | should-fix | deviates-design | unmet-requirement | ["artifact",["explore.md","Choices"],"A client shows its own text with the name."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  | scope? in-change 0.85 | The owner chose in C5 that a client shows its own text with the name. The plan shows the message of the server with no reason. For an id that the journal does not know, as after a restore, that message puts an id on the screen, which the terminal-client spec forbids. |
| R-7 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: A mu verb finds the id for a typed name"],"No verb SHALL take an id, and none SHALL print one."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The requirement says that no verb prints an id. The same capability requires mu world list --json to print it, and K5 lets a person see an id on request. |
| R-8 | 1 | 4 | should-fix | in-change | next-change | ["artifact",["design.md","D10: The client model interface"],"`send_paced`, `history`, `older`, `newer`, `walk_to`, `search`, `around` and `around_newest`."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  | scope? deviates-design 0.74 | D10 lists the methods of Core that take a world and leaves out quote and quote_plan, which both take the world as a String at head. The interface that the Mac app reads would keep a name there. |
| R-9 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Scenario: A rename keeps the lines and the current world"],"the snapshot holds one world, with that id and the name `alpha/cara`, and it is the current world"] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | No test has a rename that moves a world past another one in the order of the list. The core keeps the current world as an index into the worlds sorted by name. The scenario for the current world has one world, and the others go from `alpha/aria` to `alpha/cara`, which stays before `beta/bryn`. An index that points at the wrong world after a new order passes each test. |
| R-10 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The store compares the id under its lock"],"and then compares the id of the name again. A mismatch is `not_found`."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  | severity? blocker 0.69 | No task tests the second compare of the id in the handlers of `SetWorldPassword` and `GetSecretStore`. Without it, a password goes to the world that took the name while the call waited for the lock. The tests of task 6.3 use only an id that the server never lists, which the first read refuses. |
| R-11 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/ids-and-names/spec.md","Scenario: Each call with a required id"],"each call fails with `invalid_argument`"] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The boundary test of I1 asserts only the code `invalid_argument` for a request with no field. An empty `RecordTypedRequest` also breaks the check of the empty text, and an empty `RenameWorldRequest` the check of the new name, with the same code. A handler that forgets `checked` can pass, and this test is the one guard against that. |
| R-12 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: The core reads the list again after an unknown id"],"WHEN the server refuses a call of the core that names a world with `not_found`"] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The new read of the list after `not_found` holds for six calls, and only `Send` has a test. A connect, a disconnect and a request for the players lose the code before the core sees it: `ControlError::Refused` holds only a text. A core that reads the list again only after a send passes each planned test. |
| R-13 | 1 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D5: A handler finds its world by the id"],"It reads `Portal::listed` and takes the name whose id is that id."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | D5 and D8 each build their own read from an id to a listed name over Portal::listed, one in the handler lookup and one in report_of. Nothing makes the two use one function, so the rule of which world an id names can change apart. |
| R-14 | 1 | 4 | should-fix | in-change | drift | ["path","crates/mu-cli/src/world.rs",194] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | The new warning of the client core in mu-model texts.rs writes a second copy of the older-server sentence that listed_entry of mu world list already holds. |
| R-15 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D11: The client core keeps its state by the id"],"An event whose id is no `WorldId` is dropped."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | D11 drops an event whose id is no `WorldId`. No scenario, no test and no line of `## Not covered` names it, and the person sees no sign of a dropped line. |
| R-16 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D9: The type of the id in the client library"],"If the crate `ulid` reads a text and writes the same text again, that text gives a `WorldId`."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | `WorldId` has a round trip over all texts, and its planned tests are six fixed texts. None has 25 or 27 characters, and none is the highest id. |
| R-17 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D11: The client core keeps its state by the id"],"An entry with a new id and the name of a held world whose id the list no longer holds moves that world to the new id."] | resolved | resolved in round 4 from fixed b8994a430b1ed7c8c8f993c6e3c5137f900319da | 1 |  |  | A rename, a remove and an add of the old name can run between two lists of an attached client. The list then holds the old name under a new id and not the held id, as after a restore. The core gives the lines and the input history of the removed world to the new world. No scenario and no line of `## Not covered` names this case. |
| R-18 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","9. Part 2: the pages and the note"],"a reader learns that a client names a world by its id in each call and shows the name"] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  | severity? should-fix 0.88 | The page server-and-clients.mdx contradicts the statement of its read check. Its first paragraph now says that a client names a world by its id, but the part on the start of a client still says that a client names a world by its name in each other call. A reader learns two opposite rules. |
| R-19 | 4 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/session.rs",650] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  | severity? should-fix 0.67 | A list that the core asked for after a Reset does not end the open state of a world when a change of the list, a connect event or a not_found came while that list was out. The flag that keeps the worlds open is AskedBeforeChange, which each of these sets, and not only a Reset. Order: Reset; the core asks for the list; another client removes alpha/aria and adds it again, so ListChanges comes; the first reply still names the old id; the second reply gives alpha/aria a new id. The core then moves the old world, with its place and its typed text, to the new world. The spec asks for a new world and no move, because a list named the old id after the Reset. |
| R-20 | 4 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/worlds.rs",206] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | The test of invariant I1 passes for a handler that forgets `checked`. For an empty `world_id`, `asked_world` parses the text itself and gives the same code and the same sentence through `unfit`, with `world_id` and `different builds` in it. The rule id is the only difference (`required` against `string.ulid`), and the test does not read it. A handler with no `checked` also takes a text such as `81JG3ZK0A1B2C3D4E5F6G7H8J9`, because the crate `ulid` shifts the first character out, so the call works on the world of another id. No test of a handler fails then. |
| R-21 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: A mu verb finds the id for a typed name"],"None of these verbs SHALL take an id, and none of them SHALL print one."] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | A verb prints an id when the server no longer knows the id that the verb read from the list. Example: on a server that waits for a restore, `mu world password-set alpha/aria` waits at its prompt, and a restore gives `alpha/aria` another id. The call then fails with `unknown world "<id>"`, and the verb prints that message of the server. `mu world remove` and `mu world rename` print it in the same way for a restore between their list and their call. |
| R-22 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/service.rs",184] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  | severity? should-fix 0.78 | The span of SetWorldPassword or GetSecretStore loses mu.world.id when its caller leaves while the call waits for the lock of the store. asked_world records the name first, then password_world awaits login_of in the future of the call, and only then records the id. A dropped call ends its span with mu.world.name of a listed world and no mu.world.id. The add, the remove and the rename avoid this with a task of their own. |
| R-23 | 4 | 4 | should-fix | in-change | false-test | ["path","crates/mu-server/src/presence/tests.rs",290] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | The test of 'A world that another client removed' never asserts that the call is still open. It calls report_of and Presence::attach directly and opens no call of ReportPresence. If the handler ended the call with not_found for a position with an unlisted id, as each other call does for such an id, this test and each other test would pass. |
| R-24 | 4 | 4 | should-fix | in-change | false-test | ["path","crates/mu-server/src/presence/tests.rs",246] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | The test of 'An unknown current world' stands in for an open call with is_attached, but the test itself holds the Attached value, so the record stays attached whatever the handler does. If the handler ended the call with not_found for an unlisted current world, this test and each other test would pass. |
| R-25 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","verification-failed"],"A server with no store for passwords: crates/mu-cli/tests/world_rename.rs: a_server_with_no_store_refuses_a_made_item; crates/mu-server/tests/store.rs: a_refused_rename_changes_nothing"] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | covered row 'A server with no store for passwords' failed its verification run |
| R-26 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A world keeps its state when a Reset gives its name another id"] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | the requirement 'A world keeps its state when a Reset gives its name another id' is PARTIAL: The four scenarios hold and have tests. The code breaks "each world that the core held SHALL be open until an event or a list names its id, or until the core applied the next list". Input: a Reset, then a ListChanges while the list that the core asked for after the Reset is out, then the reply with the old id of alpha/aria, then a list with another id for alpha/aria. The core moves the old world to the new id. The requirement asks for a new world and no move. See ver-1. |
| R-27 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The server ignores a position that it cannot use"] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | the requirement 'The server ignores a position that it cannot use' is PARTIAL: The code holds. No test proves 'the call is still open' for the scenarios 'A world that another client removed' and 'An unknown current world'. Both tests work on the state with no call of ReportPresence, and no test of a real server reports an id that the server does not list. A handler that ends the call with not_found for such an id passes each test (ver-1, ver-2). |
| R-28 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The server refuses a request that breaks a rule of the schema"] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | the requirement 'The server refuses a request that breaks a rule of the schema' is PARTIAL: The code holds: each handler calls `checked` first. But the only test of the scenario "Each call with a required id" is masked (ver-1). It passes for a handler with no `checked`, because `asked_world` gives `invalid_argument` with the same words for an empty id. |
| R-29 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A mu verb finds the id for a typed name"] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | the requirement 'A mu verb finds the id for a typed name' is PARTIAL: Each scenario holds and has a test. The code breaks the sentence "None of these verbs SHALL take an id, and none of them SHALL print one." Input: `mu world password-set alpha/aria` waits at its prompt while a restore gives the world another id. The verb then prints `unknown world "<id>"` (ver-2). |
| R-30 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The telemetry of the server names a world by its id too"] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | the requirement 'The telemetry of the server names a world by its id too' is PARTIAL: Each scenario holds and has a test. The sentence 'Each span and each metric of the server that carries `mu.world.name` for a listed world SHALL carry `mu.world.id`' does not hold for one input: a SetWorldPassword or GetSecretStore call for a listed world whose caller leaves while the call waits for the lock of the store. Its span has mu.world.name and no mu.world.id. See ver-1. |
| R-31 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The span of a call carries the id of its request"] | fixed | 2c44afc7f0b0590a936f1253fe3779094d779e84 | 4 |  |  | the requirement 'The span of a call carries the id of its request' is PARTIAL: Each scenario holds and has a test. The sentence 'The span of a call other than `ReportPresence` whose request holds the id of a world SHALL carry that id in `mu.world.id`' does not hold for one input: a SetWorldPassword or GetSecretStore call whose caller leaves while the call waits for the lock of the store, such as during a rename. The future is dropped at service.rs:184, before the record at service.rs:185. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261228-135252.801.yaml | 03e754d8d966c52de99af3b1d65f800ae8ce7a1f | sha256:ba10b578f7a6d52e7ff9f33d66fe4c53f9ac24c2a1fd52d035b6626dd82eac66 |
| Cargo.lock | 43a67cdb4107fb76e5acefc896d7281833b92f73 | sha256:9e8f5144cbeb2d44e4507c9984b148fa3f92ecc58b4919c820157e7a68b0773b |
| Cargo.toml | 488146f87cbfdffc8f5cd08d8da4233e4c0a2ec4 | sha256:83e72ff9803f512acb12d2084aeb8220a275f37c1504725c6eb538e90077eba0 |
| crates/mu-cli/src/client.rs | c29b1c2f79558976747c97608f07422d0fb528de | sha256:193859aabd32e7f3875a3f18afed1f43f8e8db745123bd3957b455e73155240f |
| crates/mu-cli/src/reached.rs | 7b3c4c7dd9827c5c532f27e8ef64045984050344 | sha256:1a66d95eff3b6de19ed7bb7b2c2c35ed19e2bb1342e20282e55326566330b5c5 |
| crates/mu-cli/src/world.rs | b94844abddf9810f67f3a457856b34770c9131b5 | sha256:001c621f5d95230cf04fe7c7e060f3fd619fe3c82901bcce6757fcf6fd2347f0 |
| crates/mu-cli/tests/client.rs | df922416a512683de3d1a1df7c3b4d4b7a325f7e | sha256:c64b41d18c0ca9ab66143898b5c5a3d9edbb5ac47b2ec47b4bd45a13ed86a421 |
| crates/mu-cli/tests/client_library.rs | f559ce6bfacd81e236eb78f9bc1202ca84432d52 | sha256:45354bfef63c46ebcf7c42a9ea4d352887b728256becc19032be698839f96cda |
| crates/mu-cli/tests/connection.rs | 9733b51743acda40a9f359de1b77722fa1119baa | sha256:0d39949610766fd1b1cfb2016e0236ce46f164b369bfd8f12025d39419838dc6 |
| crates/mu-cli/tests/images.rs | 45383ab4b89e618cc2d13255164f1948a7ed0cb4 | sha256:117f46c29d415d79ffb309a71d2930198c2514123a3fc3469604101b2b01114c |
| crates/mu-cli/tests/journal.rs | 120bb79a172afaab5e2fb448a6cca105f4533838 | sha256:edf5ba60a7402a374e727a51fcbcae92627b7f7c724882e34386bf34d77b96eb |
| crates/mu-cli/tests/journal_backup.rs | bd1ce2630d9f1a9e441cf0044fcdeca6e20e7907 | sha256:ffcbedbc55d10ebe33bff0b85387e1d0ba24b0b92b5058651d79d68b5e7b4c40 |
| crates/mu-cli/tests/journal_migration.rs | bb4c208d4d1b3ab96591cca7a155c3939f8c9685 | sha256:b6c166ccbc9fafb073abb03fc246fcacb8eec057b768d6a19a693a42c7a8cbd7 |
| crates/mu-cli/tests/live_settings.rs | 20a46a76dec0b0ccfb753b20d7b147db3ba45772 | sha256:2cb18a351c514956ac3f9450df79b31d7f6b79a5090679decc00f3d56bca0aac |
| crates/mu-cli/tests/script_watch.rs | fb249da4101fbcc87672cfe5acc40eb3aa71e2f3 | sha256:883ddaebbcc152f9dd0072948e3f691ad2b8dff3a0506d60bb0470b6ca97c387 |
| crates/mu-cli/tests/search.rs | 30c890ef07a5cb36693c5144dc82e3d3057ceb36 | sha256:d32ed623e625d3eeff744afea9dd1ff555f455e76bf831d09aaa96686b03ac7f |
| crates/mu-cli/tests/secret_verb.rs | a8736b8e849583754d07492c7a19b64fbc942e4d | sha256:81cd39c17879a2db9a4dc1c79d383a10b56d6e3bf7b085eecbb77d186e2af793 |
| crates/mu-cli/tests/server.rs | f9aa7a89ad4a985f49ca08cf261586fd74917381 | sha256:03ffc521b50ad74bccc9c8e4a6ecaa62b1b4d52e1e760bfbf4e63008aeca95e7 |
| crates/mu-cli/tests/server_control.rs | a2e97a2aef7d879084fbf7d8ac1893e5df15c66e | sha256:56f96b0b064f2a21fdf6b18aeac3e659f889067f67ad5b8f240fe946aaaea74b |
| crates/mu-cli/tests/support/mod.rs | 7995f69fd1c320992977deb1a1fe90d9c4571bfc | sha256:07a54b0ddf88d235e52270cdee5dccd795b8b12483ca69b7b5488edc91954605 |
| crates/mu-cli/tests/support/presence.rs | 5172d5666069d133d81188f2a97f78238b8ee0d4 | sha256:44ce8afa4e1845153f917b05446ac284a8375a607698641923f44ba467046622 |
| crates/mu-cli/tests/support/process.rs | 6b60450fdbc023d94ebbf8fb4cddc2daeeedcd61 | sha256:cdcc7cd3475bed1e0eccf4ea3b8efcbde177b0766676eb6c13efbc0199e0f9ca |
| crates/mu-cli/tests/telemetry.rs | 6997b72b522f899e950df84aa4d3cf14053999be | sha256:d891404348ec1d9f615825594988aca9aa12732c6769c34749ece8521419b2a5 |
| crates/mu-cli/tests/tls.rs | 2a8c31172e3d99afdfbf85c79bafe20039569840 | sha256:85b830441847de8e13ce58dfb1893a7b37442bdc9b96ad04883898ee6158279c |
| crates/mu-cli/tests/typed.rs | e8eca3ee347530b0f988089e8bd67f6e043fc5ba | sha256:95ceb2aee54921abeb56941a2ffc26be0ced242eb9faffd728fe72b59f510530 |
| crates/mu-cli/tests/workspace_boundary.rs | c00094e0daad7caea5b1ef393725ef6f6a2148cb | sha256:fae460391192a8b18524bf3c7ba3b46e5ef73265abfb15b32a12379e977a3ee0 |
| crates/mu-cli/tests/world_edit.rs | ae3d61e9ece1979d713e6b9035af70b772c79e80 | sha256:7bc9f99847f5455bf1a8db6834aedaaa7cdc88b5c82bfa13ca5695892f4afc62 |
| crates/mu-cli/tests/world_import.rs | 55ed3b2122851ca6614a8c8427d55a9465b19905 | sha256:527c115d8d55576c784f8cbcc3d1489af2e5ce37280787b554a3cb219f4fad28 |
| crates/mu-cli/tests/world_reload.rs | b06ef3c502689f8943fdf4b09895cbea994ba185 | sha256:955c8bc5a69d8678b123074618b10bb63d5c8774b45f25a5da3771a64fff7abd |
| crates/mu-cli/tests/world_rename.rs | a33db68ab52df66084e0692f94ed81fba60158a5 | sha256:9d6bc9ccb135dc14bcff95bb859c7b00c1986b234c99263f0d85e7e1330e8844 |
| crates/mu-cli/tests/worlds.rs | 83010644cd3d13cdaacff3ef1497b45d5d21e4ec | sha256:304e6bd93ae5913b01c29ac494859d184fb26bcb673c2c140d4a6b60ad4840dd |
| crates/mu-client/src/client.rs | f884b2c3fdc8c45d93e83a1c2d5de2ebe6e3d6ac | sha256:63bf42a3c4fc16b26686765600cb314c418b02ffa49dff6e303adeb997d90a05 |
| crates/mu-client/src/fake.rs | 89951e496c4e308d35d1e8b57eea21bcbc270a1c | sha256:213a0b5e20107646c8805a6cdfba13d40f86f7eac8278bb106a23e11d4f1009a |
| crates/mu-client/src/presence.rs | 7f44d48f32670b068d9dac683fe61ef796a0220f | sha256:4ab6bda42586741776ee2b681cd0d756dcc4e03fffb3e1abb819e79be495dfec |
| crates/mu-client/src/telemetry.rs | 2c08a54eceb83633a484cfac1c902966f7badf70 | sha256:2ff39a7d31dcd2606435e4ed1c9352f22159cbd70ab8b7e3efef803fd88d2864 |
| crates/mu-client/src/world_id.rs | 56ded3b34fcd88f0b3e5ecf6c790b8d98178eb2f | sha256:3c34f38a5a027f047933a9f2a728e6d5ce4f4e10d16998ff37c3af8dcb0a0263 |
| crates/mu-model/src/calls.rs | 0026b91796694a3e07c409fe64a05eb6cd37157b | sha256:b5eabab63e29671d4ff674679f677453798847f1e46f47fbc3dfe73d1fd5280f |
| crates/mu-model/src/state.rs | 9841a8e430d92ae3562bd17e865a91cb51e69ffb | sha256:ce351360efdbc5ce2e9ad0c42e4dc1be3c8b512a8da090e00d2b3fc750d79bab |
| crates/mu-model/src/state/sight.rs | 87f7b5e4ebc1ec3bb0ed4bea933b32f543e13115 | sha256:71db3e855281ba1f69c8f8853b3c9891d11bc0a387016e6adbf963878c4874e1 |
| crates/mu-model/tests/drive.rs | 8d2a5590915b9a5764a52bc4146c802f2bc11d39 | sha256:d11a44f03debc8296362e571630ad4ff4c2323ef28ba96fb177787d79ee0b078 |
| crates/mu-model/tests/search.rs | 9767db716638764463daa25ee6d1761fc4efa100 | sha256:a58f129acb56f599543bbbcd46253eb1ac51bcac93772233976ef2bb1db24cb1 |
| crates/mu-model/tests/support/mod.rs | 3ea71a376e4d4f379ec3462a82ecbae0e827accc | sha256:24c46c32cf9deac9938831268c8417086c57630972898766c396d678e56b3101 |
| crates/mu-model/tests/world_ids.rs | 56f436e814bc9c49985371b93c9ca636be190be0 | sha256:d362680c29d408b08a011b5d2f0146bd8b9f56ce08a0da69ae04d873ce78e7ef |
| crates/mu-proto/Cargo.toml | 40d991463a08a5b19290973820f686ee79ff7d5e | sha256:c54551576fd1e8c90d33a0caf36d87cb33ee4e113d9c6984027c2f42d04e3110 |
| crates/mu-proto/build.rs | 6fd9dc7edb42cf8edd63099db516c7aac192cdf9 | sha256:40e11dfd7bc9304ab512ac423d08a332c4ece7fc0b2205056fcf7992744f7547 |
| crates/mu-proto/proto/buf/validate/validate.proto | 56117c88fc56c7f86e579918937f6869d19a291e | sha256:1dfc08844c0c49d5f505a207cb94e92a0b36d4fd15f8b9041028b5de056185d5 |
| crates/mu-proto/proto/mu/v1/portal.proto | 2a913f57589d0a13ecee87f60d81d3ba099c5105 | sha256:8f9588f4759f8e8391cddcf15150c4ac9e2238e13b4634a776cd8cffc8a342cc |
| crates/mu-proto/src/lib.rs | 9c0f7aee0e39b4ac504584e34253139af688a542 | sha256:ced8d5d276d0a056b8eb0d63fe73d784285e641d699730e1c04d4e29a43795ab |
| crates/mu-server/src/access/tests.rs | 57fcb0ab5bcd5af8ec3d4b8cd7776c493d2077bb | sha256:fceed36f6bd73d92ea2b0368ca4eb7b469b6489c8df85a4cf244d951360e2079 |
| crates/mu-server/src/presence.rs | c1457f45d87fc7bfa87dd374b94bf9fc76511059 | sha256:dc8d2b0eec77fc07c5d8b2d5bf407a681c402fe67f02de7858681dd7847b62e3 |
| crates/mu-server/src/presence/api.rs | 2889da40aa144481a164047491334837794e8fa7 | sha256:542eccb3e229850c46a11b238d438422ebb8b0ef4f144892fd5885cbf7e4153c |
| crates/mu-server/src/presence/tests.rs | 3f8576dd58fd2f04d5b98d6fc97ac3f2a4df8797 | sha256:4e8a64a1bc23d50b470d292a4c92de446da7a2fc7d55060bcf9b3d2d5255a971 |
| crates/mu-server/src/service.rs | 13ad0ebfa75db7d2cf5c4765d5a7da7342c78bfa | sha256:6c99384c6e9c5def967acf2cbfc5576b64162d4b86c3fed665bc6684c5c82dcf |
| crates/mu-server/src/store.rs | 0ce48f4e87909e4fe6277c427342c38ca98a8bcf | sha256:54dc90e17cbde0d975fd646765fc6741cbbc3e3c97c15b62fecf6a7d08414c48 |
| crates/mu-server/src/store/rename.rs | 2d150bc3a08aefaa36d433949e8af23d1d666bd6 | sha256:87a3f160ef550cc4b2e39a700d12b78ae955bdd6224c9e04de15088d697685e6 |
| crates/mu-server/src/store/worlds.rs | dd925de7181130c5c984f8b9fbc21cccf064638c | sha256:98acc035582c84bf2e109500edf8bf5997efdd3da60a934b0bd0fc855f036998 |
| crates/mu-server/tests/devices.rs | fdbcc6904be13a8fe4796061ac019a6f5f4ef1de | sha256:6e0de403685aa266afee84dbc18c9d407e674d62bad87720be1f75168c950102 |
| crates/mu-server/tests/host.rs | f5ffd1e45dcc5d8aaebef24a03904016f82a9bc2 | sha256:26cb38a294a7e5625141998cfc4795b9d5e9ef2f3960dc046844795f163490ef |
| crates/mu-server/tests/presence.rs | 5751925a46e4d732819f68c7b72328214c773a85 | sha256:1e1d87436dcc493954b112a926e3065f421ccdde00783ebc7d35399c48fea70a |
| crates/mu-server/tests/store.rs | 468d2e1d9241481f914b95d069ed59772647731f | sha256:66c81dbe36be20b89630ef44f94ed08324be2ea0f638edf817e7b30a62dda4bb |
| crates/mu-server/tests/support/mod.rs | e629882e24bca840ecba930994ca06cfb1511e07 | sha256:1f7a5ec2ddafe19d9332b82fccd0ccc5a348dc1f70fdb6805361a9989e47baf2 |
| deny.toml | 3a5866cff62e8e9fac59658f869dc651dd017fd1 | sha256:5e819bfeb7a428af37fac76303cf9e740393fd2990f548ea331fee49642d2780 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 460826ccc622ec16ce53030a8bff50860342f37c | sha256:fd71f1f162367f952ce113f9347e499f75190c7a7de1adfab66faf66928550b9 |
| docs/src/content/docs/contributing/workspace.md | 062762790555d081c2b1f979d67ee4c191e3379a | sha256:0a8e5a85ec758c6449ed80b476484d6442aebe6281797428644dc02c10d8d5ec |
| docs/src/content/docs/decisions/connectrpc-api.md | 3ac03ed478c3b1b9008d1962f4abe1d42110ce8d | sha256:fdd7ca5faa94ffb0b049b2479eaf33fcb8fc4ff8e9fc78e7baa3c98965bccffd |
| docs/src/content/docs/decisions/ids-and-names.md | b3ea37be107d586a9518d0b49c10eff9d4091e69 | sha256:b445837c6d3a44dc3baea2f85dfb61a58cf789c2e6cbdf599a20bbbc6c98ecf7 |
| docs/src/content/docs/decisions/presence.md | deabd31d7b2cf9155ec49b5f1e50ac5314e01ede | sha256:8046370fa83eefd21e9a4ed5821572c0b0ec61f066e2a08dcf3f33aa443b0c03 |
| docs/src/content/docs/decisions/telemetry.md | f8042f750f24e789d38bc8f3904e7b2d288f6345 | sha256:09a773994d69e738f199f52805120e4911a21280063e246b1fc635ec84290f1e |
| docs/src/content/docs/guides/configuration.md | 66c36765338153097fa2aecc2a259ad9fb1e9ef1 | sha256:da09f82fbe2f5d7656743284512ee0f80feebcad91b2676454defda5875efb86 |
| docs/src/content/docs/guides/telemetry.md | 805dbe989d3b9e3016e47a65249d3357503a6f0d | sha256:2e776e3f59fcde32b7e4e2237beb38ea70f75752c304493a9cad21eed66df2ff |
| openspec/changes/api-world-id/.openspec.yaml | d2e6fe375d8d635a2af82e1984a46b7a98fa8598 |  |
| openspec/changes/api-world-id/clarify.md | 46c059f49494284b6a8eafd3a22aea384a1d80a2 |  |
| openspec/changes/api-world-id/design.md | 1e2df6038837fa53ef723da8276f7b767ecbc4d6 |  |
| openspec/changes/api-world-id/explore.md | 7f97f31bc016b9bcd95ecb421683b6f788b22dd4 |  |
| openspec/changes/api-world-id/proposal.md | 41b3358cd76638da4a5c22d6e7bb0d4a8c5ce962 |  |
| openspec/changes/api-world-id/specs/client-connection/spec.md | 6d378ff83b8060544aedd3195c57b223ed81b8cd |  |
| openspec/changes/api-world-id/specs/client-model/spec.md | 812841061b28a15c0029cc288150754325b2dd56 |  |
| openspec/changes/api-world-id/specs/device-presence/spec.md | 1a4cef04c618a0a3cd558ec1ebf36841bd5746f1 |  |
| openspec/changes/api-world-id/specs/ids-and-names/spec.md | 5324fca03d01f3ca7e0453aac60ae9a65eb26e20 |  |
| openspec/changes/api-world-id/specs/input-history/spec.md | 563549872db5912e46f2e4a34a385ff80e83b419 |  |
| openspec/changes/api-world-id/specs/line-search/spec.md | 97d13838ce91c4b4d25428debc2456fedd88407a |  |
| openspec/changes/api-world-id/specs/telemetry/spec.md | 1cae14eed5374fa4d16a998091b7b50f89f399e4 |  |
| openspec/changes/api-world-id/specs/terminal-client/spec.md | 66ae56b9336f55f534f6d2891a50462cc35fcc2a |  |
| openspec/changes/api-world-id/specs/world-editing/spec.md | 64fc55a649df0c97b9776a03fcb95ccb70c63ae3 |  |
| openspec/changes/api-world-id/specs/world-rename/spec.md | feb6c5f663c4fd522e76961be4c5b9bc9a447c54 |  |
| openspec/changes/api-world-id/specs/world-sessions/spec.md | 8f6f78a16eb54b264f79e3b255c39a6748261204 |  |
| openspec/changes/api-world-id/tasks.md | sha256:d7ea189a7eb14d2fe7b1be41f27328eac94e9494e61b697d98d3dd210ba2a637 |  |
| openspec/review.json | absent |  |
| packaging/licenses/about.toml | 4d14ba90d891533e6667acc8ee9d6defeefe12c7 | sha256:6418feb29778e3d1d10584ed612563476c9eae58c7b503743643a3d21647a9a7 |
| renovate.json | cd4e5dfcc104f8205ad3037b93975f1672054fad | sha256:10729f433948bca19eddf4fd00132d032127a96d579b9fddb6dfe396bedd7e88 |
| spikes/Cargo.lock | af0edc7e04e9b5676b24f4036c06195bd2d287da | sha256:6b1b319ae2b4411e6a91ade4b2abd0e8f4d28af1bbc56566c8ffe8a4caca6b56 |
| spikes/native-log/src/bin/nlog.rs | 11d68b8770e1cc8d01def671c92d2e0ba4c474da | sha256:e9b5672caf31a69a7b7acd5043cc0aa385ef029ceeaad79070f1fae1a8e03784 |
| spikes/native-log/src/lib.rs | 8da804bcadcfc74c7eeb74a0e39f9080f3523dca | sha256:73b83ad9218b224dded913e5d9bfc1c36b09053b3d97439145d323b398b0cdee |

## Plan review (2026-12-28)

Verdict approve at head a99ede4b815de40b654363cd112ac281e64beea6.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
