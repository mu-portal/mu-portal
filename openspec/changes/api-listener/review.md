---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-22T21:34:32+00:00
head: 6765ff6433011494e29d50b3390718a692af1a8e
round: 7
next_id: 23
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
| R-18 | verify | blocker | in-change | A SaveLayout with an old base version gets already_exists or failed_precondition, but the client library gives SaveError::Conflict. That error is none of the three kinds, holds no code, and its text is the message alone. The gap is older than this change, but the change states the requirement again as a MODIFIED one, and Not covered does not list it. | crates/mu-client/src/client.rs:754 — "Err(error) => Err(conflict.unwrap_or(SaveError::Call(error)))," | Correct the spec, not the code: state in the requirement that a save of a layout refused for its version gives a conflict with the existing version and the message in place of the three kinds, and exclude it from the first scenario. As an alternative, list this input under Not covered of design.md. |  | severity? should-fix 0.77 | unmet-requirement |
| R-19 | verify | blocker | in-change | The scenario 'The span of a search' states no kind of line, and then its count of 1 is not certain. The fake game answers `say marker-5` with a line that also holds `marker-5`, and a search with no kind reads the lines of the game and the sent lines. If the journal has that answer before the search, `mu.search.matches` is 2. The test avoids this with the kind LINE_KIND_SENT, which the scenario does not name. The spec text is wrong here, not the code. The gap is older than this change, but the change states the scenario again under a MODIFIED requirement. | specs/telemetry/spec.md > Scenario: The span of a search — "a client calls `SearchLines` for `alpha/aria` with the query `marker-5`" | In the WHEN step of the scenario in specs/telemetry/spec.md, name the kind: `with the query `marker-5` and the kind `LINE_KIND_SENT``. The code and the test stay as they are. |  | severity? should-fix 0.83 | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'An error names its kind' is PARTIAL: The three scenarios have tests, and permission_denied is a refusal as D6 says. One input breaks the sentence "The text of a refusal and of a failed call SHALL be `<code>: <message>`." A SaveLayout for an existing layout with no base version gets already_exists, and save_layout gives SaveError::Conflict with the text `a layout named mine exists` and no code (ver-1). The spec is wrong here, not the code: an earlier design (layout-versions) chose this error on purpose, and D6 wants the message alone for a person. The gap is older than this change. | review > requirement — "An error names its kind" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-22 | verify | blocker | in-change | the requirement 'The span of a search carries its counts' is PARTIAL: The code holds the whole SHALL sentence, and the scenario 'A search with a short word' holds. The scenario 'The span of a search' does not hold for each order of events: "that span has `mu.search.matches` equal to 1". Its search names no kind, so it reads the lines of the game too. If the journal has the answer `You say, "say marker-5"` before the search, the count is 2. The test names LINE_KIND_SENT, so it proves a narrower search than the scenario states. The spec is wrong here, not the code or the test: name the kind in the WHEN step (ver-1). | review > requirement — "The span of a search carries its counts" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-20 | verify | should-fix | in-change | delta scenario 'A caller with the scope read' has 1 matrix rows for 2 requirements | review > absent-row — "A caller with the scope read" | add the row with its covering task or test |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fc31d0c3ea283b3e56852b5c813ccf3399047c42 | 65c84ad89dd1756ecf7a239130c1eb2c9786764de2ffd3660fd07b4bff207f0b | 530b31c8af94 | approve-with-notes | 7 | 0 | 0 | 0 |  |
| 2 | plan | check | e0b4c5696a7cad98f669e33013cc0ebed83b8c10 | 673aca53d9841283c8c146380a8c0d7e4d10bfdded63ad73e02b148cf3debbf3 | 3179af307624 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 35bf0843ca1dc9eda708b6e401c3a995d530a7d8 | 71cf8252ac83ebafcaa67e2a7ba74a624ee4518a7627c917d9e0ad65d70e5a6a | 3179af307624 | changes-requested | 5 | 0 | 0 | 7 |  |
| 4 | implementation | retry | f8a6e31d9de11822578268d4df1f3dc4b801b89f | 4dee2662696d7f3ddc90b9085a82e9cfbd485661553ab805238f10955e76a6ca | 3179af307624 | changes-requested | 1 | 0 | 1 | 3 |  |
| 5 | implementation | retry | 3abf93a9543c15078770326f63d4510ca4aed0f2 | 2db0a37f9d42a537e713692d0913e9a051898807f2fb1020f3c9893fe167bce7 | 3179af307624 | changes-requested | 2 | 0 | 1 | 1 | escalated: the operator picks spec, code or test |
| 6 | implementation | pass | 1e6a0d69b598d92136e83dc4511a5bad0aa60046 | 24c217734d8f55e57c53bf707dfae788fff59b4bc7431f1e60961ade26d93197 | 977a0e25af0d | changes-requested | 2 | 0 | 0 | 3 |  |
| 7 | implementation | pass | 6765ff6433011494e29d50b3390718a692af1a8e | 1b8f3d8d795fe32f74be5b30194201d80f41b44f7e8345ccb25cb411df931934 | cb8ace4324d8 | changes-requested | 5 | 0 | 0 | 2 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each request has a caller with a scope | MET | crates/mu-server/src/listener.rs:139 — "let service = router.into_make_service_with_connect_info::<Caller>();"; crates/mu-server/src/access.rs:184 — "self.check(spec, Caller::of(head.extensions()))"; crates/mu-server/src/access.rs:198 — "Entity::new_no_attrs(owner, HashSet::from([play])),"; crates/mu-server/src/access/tests.rs:125 — "let expected = if rank(scope) >= rank(needed) {"; crates/mu-server/src/access/tests.rs:216 — "assert_eq!(error.code, ErrorCode::PermissionDenied);" |  | 7 |
| The Unix socket gives the scope owner | MET | crates/mu-server/src/access.rs:95 — "scope: Scope::Owner,"; crates/mu-server/src/serve.rs:180 — "let served = serve_on(listener, api.router(), stopped(stop_receiver));"; crates/mu-cli/tests/server_control.rs:466 — "exits(&output, 0);"; crates/mu-cli/tests/server_control.rs:468 — "assert!(server.wait_exit().await.success());" |  | 7 |
| The calls that need the scope read | MET | crates/mu-server/src/access/policy.cedar:10 — "action == Action::"mu.v1.ViewService","; crates/mu-proto/proto/mu/v1/portal.proto:11 — "service ViewService {"; crates/mu-server/src/access/tests.rs:130 — "assert_eq!(code, expected, "{path} at {scope:?}");" |  | 7 |
| The calls that need the scope play | MET | crates/mu-server/src/access/policy.cedar:17 — "action in [Action::"mu.v1.PlayService", Action::"mu.v1.LayoutService"],"; crates/mu-proto/proto/mu/v1/portal.proto:45 — "service PlayService {"; crates/mu-proto/proto/mu/v1/portal.proto:67 — "service LayoutService {"; crates/mu-server/src/access/tests.rs:130 — "assert_eq!(code, expected, "{path} at {scope:?}");" |  | 7 |
| The calls that need the scope owner | MET | crates/mu-server/src/access/policy.cedar:23 — "principal in Scope::"owner","; crates/mu-server/src/access/policy.cedar:26 — "Action::"mu.v1.SecretService","; crates/mu-server/src/access/tests.rs:128 — "Err(ErrorCode::PermissionDenied)"; crates/mu-server/src/access/tests.rs:130 — "assert_eq!(code, expected, "{path} at {scope:?}");" |  | 7 |
| A call with no rule is refused | MET | crates/mu-server/src/access.rs:143 — "None => "no scope allows this call".to_owned(),"; crates/mu-server/src/access.rs:181 — "let error = ConnectError::unimplemented(format!("method not found: {path}"));"; crates/mu-server/src/access/tests.rs:120 — "assert_eq!(served, named);"; crates/mu-server/src/access/tests.rs:143 — "Some("no scope allows this call")"; crates/mu-server/src/access/tests.rs:302 — "assert!(answer.contains(r#""code":"unimplemented""#), "{answer}");" |  | 7 |
| A request with no caller is refused | MET | crates/mu-server/src/access.rs:151 — "None => Some(ConnectError::unauthenticated("; crates/mu-server/src/access/tests.rs:162 — "ErrorCode::Unauthenticated,"; crates/mu-server/src/access/tests.rs:167 — "assert_eq!(spans.len(), 1, "{spans:?}");" |  | 7 |
| A refusal names both scopes | MET | crates/mu-server/src/access.rs:136 — ".find(\|&scope\| self.allows(Caller { scope, ..caller }, service));"; crates/mu-server/src/access.rs:139 — ""this needs the scope {}, and this client has the scope {}","; crates/mu-server/src/access/tests.rs:188 — "Some("this needs the scope play, and this client has the scope read")"; crates/mu-server/src/access/tests.rs:200 — "Some("this needs the scope owner, and this client has the scope play")" |  | 7 |
| A refused call has no effect | MET | crates/mu-server/src/service.rs:158 — "ConnectRpcService::new(Arc::new(self).calls()).with_interceptor(Access::new());"; crates/mu-server/src/access.rs:177 — "async fn intercept_head(&self, head: &mut RequestHead<'_>) -> Result<(), ConnectError> {"; crates/mu-server/src/access/tests.rs:228 — "assert!(api.control.accepted().now_or_never().is_none());"; crates/mu-server/src/access/tests.rs:250 — "while !answer.contains("permission_denied") {" |  | 7 |
| A stream keeps the scope of its start | MET | crates/mu-server/src/access.rs:177 — "async fn intercept_head(&self, head: &mut RequestHead<'_>) -> Result<(), ConnectError> {"; crates/mu-server/src/listener.rs:139 — "let service = router.into_make_service_with_connect_info::<Caller>();"; crates/mu-server/src/access/tests.rs:270 — "assert!(matches!(hello.message, Some(Message::Hello(_))));"; crates/mu-server/src/access/tests.rs:276 — "&& event.seq == seq" |  | 7 |
| An error names its kind | PARTIAL | crates/mu-client/src/error.rs:80 — "Some(refusal) => Self::Refused { refusal, message },"; crates/mu-client/src/error.rs:200 — "PermissionDenied => "permission_denied","; crates/mu-client/src/error.rs:281 — "assert_eq!(refusals, expected);"; crates/mu-client/src/error.rs:301 — "assert_eq!(error.to_string(), "not_found: no world alpha/zed");"; crates/mu-client/src/client.rs:754 — "Err(error) => Err(conflict.unwrap_or(SaveError::Call(error)))," | The three scenarios have tests, and permission_denied is a refusal as D6 says. One input breaks the sentence "The text of a refusal and of a failed call SHALL be `<code>: <message>`." A SaveLayout for an existing layout with no base version gets already_exists, and save_layout gives SaveError::Conflict with the text `a layout named mine exists` and no code (ver-1). The spec is wrong here, not the code: an earlier design (layout-versions) chose this error on purpose, and D6 wants the message alone for a person. The gap is older than this change. | 7 |
| The client library makes a span for each call | MET | crates/mu-client/src/telemetry.rs:15 — "otel.name = format!("{service}/{method}"),"; crates/mu-client/src/telemetry.rs:68 — "span.record("rpc.connect_rpc.error_code", error.code_name());"; crates/mu-client/src/client.rs:131 — "let span = call_span(spec, world);"; crates/mu-client/src/events.rs:328 — "proto::VIEW_SERVICE_SUBSCRIBE_SPEC,"; crates/mu-cli/tests/client_library.rs:246 — "let span = memory.span("mu.v1.PlayService/Send");"; crates/mu-cli/tests/client_library.rs:271 — "assert_eq!(failure_of(&span), (true, Some("not_found".to_owned())));"; crates/mu-cli/tests/client_library.rs:293 — "(true, Some("failed_precondition".to_owned()))"; crates/mu-cli/tests/client_library.rs:309 — "(true, Some("deadline_exceeded".to_owned()))"; crates/mu-cli/tests/client_library.rs:346 — "assert_eq!((spans.is_empty(), leaks), (false, Vec::<&String>::new()));" |  | 7 |
| An API span names its listener and its scope | MET | crates/mu-server/src/service.rs:622 — "mu.listener = caller.map(Caller::listener),"; crates/mu-server/src/service.rs:623 — "mu.scope = caller.map(Caller::scope),"; crates/mu-server/src/access.rs:81 — "ListenerKind::Unix => "unix","; crates/mu-cli/tests/telemetry.rs:983 — "assert_eq!(attribute(&span, "mu.listener").as_deref(), Some("unix"));"; crates/mu-cli/tests/telemetry.rs:1034 — "assert_eq!(attribute(&subscribe, "mu.scope").as_deref(), Some("owner"));" |  | 7 |
| A call that the server refuses for its scope leaves a span and a warning | MET | crates/mu-server/src/access.rs:158 — "let span = call_span(spec, caller);"; crates/mu-server/src/access.rs:163 — ""the server refused a call for its scope: service {}, method {}, listener {}, scope {}","; crates/mu-server/src/access/tests.rs:325 — "r#"rpc.connect_rpc.error_code="permission_denied""#,"; crates/mu-server/src/access/tests.rs:341 — "assert_eq!(warnings.len(), 1, "{warnings:?}");"; crates/mu-server/src/access/tests.rs:368 — "assert_eq!(logs.with("WARN"), Vec::<String>::new());" |  | 7 |
| A span for each API call | MET | crates/mu-server/src/service.rs:618 — "otel.name = format!("{service}/{method}"),"; crates/mu-server/src/service.rs:660 — "let result = call.instrument(span.clone()).await;"; crates/mu-server/src/service.rs:881 — "Span::current().record("mu.world", tracing::field::display(&world));"; crates/mu-cli/tests/telemetry.rs:973 — "assert_eq!(attribute(&span, "mu.world").as_deref(), Some("alpha/aria"));"; crates/mu-cli/tests/telemetry.rs:1025 — "subscribe.end_time_unix_nano <= send.start_time_unix_nano,"; crates/mu-cli/tests/telemetry.rs:1048 — "Some("not_found")"; crates/mu-server/src/service.rs:2270 — "assert!(span.contains("mu.world=alpha/aria"), "{call}: {span}");" |  | 7 |
| A span for each command of a world | MET | crates/mu-core/src/session.rs:714 — "mu.command = envelope.command.name(),"; crates/mu-core/src/session.rs:721 — "command.record("otel.status_code", "ERROR");"; crates/mu-core/src/command.rs:95 — "Self::Typed { .. } => "typed","; crates/mu-core/src/command.rs:193 — ""refresh-player-names","; crates/mu-cli/tests/telemetry.rs:1083 — "assert_eq!(command.parent_span_id, call.span_id);"; crates/mu-cli/tests/telemetry.rs:1097 — "Some("system")"; crates/mu-cli/tests/telemetry.rs:1140 — "assert!(is_error(&sends[0]), "{:?}", sends[0]);" |  | 7 |
| The span of a search carries its counts | PARTIAL | crates/mu-server/src/service.rs:1211 — "span.record("mu.search.matches", count(page.events.len()));"; crates/mu-server/src/service.rs:975 — "kinds = LineKinds::BOTH;"; crates/mu-cli/tests/telemetry.rs:1326 — "(Some(Value::IntValue(1)), Some(Value::BoolValue(true)))"; crates/mu-cli/tests/telemetry.rs:1340 — "Some(Value::BoolValue(false))"; crates/mu-cli/tests/telemetry.rs:1364 — "stays_out(&collector, &run, "marker-9c2e");" | The code holds the whole SHALL sentence, and the scenario 'A search with a short word' holds. The scenario 'The span of a search' does not hold for each order of events: "that span has `mu.search.matches` equal to 1". Its search names no kind, so it reads the lines of the game too. If the journal has the answer `You say, "say marker-5"` before the search, the count is 2. The test names LINE_KIND_SENT, so it proves a narrower search than the scenario states. The spec is wrong here, not the code or the test: name the kind in the WHEN step (ver-1). | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A higher scope includes the lower one | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 7 |
| A header does not raise the scope | crates/mu-server/src/access/tests.rs: a_header_does_not_raise_the_scope | covered | pass | 7 |
| A stop on the Unix socket | crates/mu-cli/tests/server_control.rs: stop_running_server | covered | pass | 7 |
| A caller with the scope read | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 7 |
| A caller with the scope play | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 7 |
| A caller with a lower scope | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 7 |
| Each call is in a table | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 7 |
| A service with no rule | crates/mu-server/src/access/tests.rs: a_service_with_no_rule_is_refused | covered | pass | 7 |
| An unknown path | crates/mu-server/src/access/tests.rs: an_unknown_path_is_unimplemented | covered | pass | 7 |
| A listener that gives no caller | crates/mu-server/src/access/tests.rs: a_request_with_no_caller_is_refused | covered | pass | 7 |
| A send with the scope read | crates/mu-server/src/access/tests.rs: a_refusal_names_both_scopes | covered | pass | 7 |
| A stop with the scope play | crates/mu-server/src/access/tests.rs: a_refusal_names_both_scopes | covered | pass | 7 |
| A refused stop | crates/mu-server/src/access/tests.rs: a_refused_stop_changes_nothing | covered | pass | 7 |
| A body that never comes | crates/mu-server/src/access/tests.rs: a_refusal_does_not_wait_for_the_body | covered | pass | 7 |
| A stream with the scope read | crates/mu-server/src/access/tests.rs: a_stream_keeps_its_scope | covered | pass | 7 |
| A code of a refusal | crates/mu-client/src/error.rs: each_refusal_code_is_a_refusal | covered | pass | 7 |
| A code of a failed call | crates/mu-client/src/error.rs: each_other_code_is_a_failed_call | covered | pass | 7 |
| The text of an error | crates/mu-client/src/error.rs: the_text_of_an_error_is_code_and_message | covered | pass | 7 |
| The span of a send | crates/mu-cli/tests/client_library.rs: a_send_makes_a_client_span | covered | pass | 7 |
| The span of a refused call | crates/mu-cli/tests/client_library.rs: a_refused_call_marks_its_span | covered | pass | 7 |
| The span of a refused stream | crates/mu-cli/tests/client_library.rs: a_refused_stream_marks_its_span | covered | pass | 7 |
| The span of a call with no answer | crates/mu-cli/tests/client_library.rs: a_call_with_no_answer_marks_its_span | covered | pass | 7 |
| No text in a field | crates/mu-cli/tests/client_library.rs: a_span_holds_no_text | covered | pass | 7 |
| A call on the Unix socket | crates/mu-cli/tests/telemetry.rs: span_of_a_send | covered | pass | 7 |
| A stream on the Unix socket | crates/mu-cli/tests/telemetry.rs: span_of_a_subscribe | covered | pass | 7 |
| The span of a refused call | crates/mu-server/src/access/tests.rs: a_refused_call_leaves_a_span | covered | pass | 7 |
| The warning of a refused call | crates/mu-server/src/access/tests.rs: the_warning_of_a_refusal_holds_no_text | covered | pass | 7 |
| An allowed call writes no warning | crates/mu-server/src/access/tests.rs: an_allowed_call_writes_no_warning | covered | pass | 7 |
| The span of a Send | crates/mu-cli/tests/telemetry.rs: span_of_a_send | covered | pass | 7 |
| The span of a Subscribe | crates/mu-cli/tests/telemetry.rs: span_of_a_subscribe | covered | pass | 7 |
| A failed call | crates/mu-cli/tests/telemetry.rs: span_of_a_failed_call | covered | pass | 7 |
| A command under its call | crates/mu-cli/tests/telemetry.rs: command_under_its_call | covered | pass | 7 |
| A command of the server | crates/mu-cli/tests/telemetry.rs: command_of_the_server | covered | pass | 7 |
| A command that fails | crates/mu-cli/tests/telemetry.rs: failed_command_span_is_error | covered | pass | 7 |
| The span of a search | crates/mu-cli/tests/telemetry.rs: the_span_of_a_search | partial | pass | 7 |
| A search with a short word | crates/mu-cli/tests/telemetry.rs: a_search_with_a_short_word | covered | pass | 7 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-server -p mu-client -p mu-cli --test telemetry --test client_library --locked` (round 7)
- exit 0: `cargo nextest run -p mu-client -p mu-model --locked` (round 7)
- exit 0: `cargo nextest run -p mu-server -p mu-cli --test host --test config_migration --test server --test server_control --test journal_backup --locked` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/access/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test server_control --test secret_verb --test world_edit --locked` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked` (round 7)
- exit 0: `cargo nextest run -p mu-cli --locked` (round 7)
- exit 0: `mise run check` (round 7)
- exit 0: `openspec validate api-listener --strict` (round 7)
- exit 0: `cargo deny --locked check` (round 7)
- exit 0: `mise run docs:check` (round 7)
- exit 0: `pnpm --dir docs model:check` (round 7)
- exit 0: `PR_TITLE="feat!: check the scope of each API call" mise run lint:change-note` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)each_call_has_the_scope_of_the_spec$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_header_does_not_raise_the_scope$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=stop_running_server)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_service_with_no_rule_is_refused$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_unknown_path_is_unimplemented$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_request_with_no_caller_is_refused$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refusal_names_both_scopes$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_stop_changes_nothing$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refusal_does_not_wait_for_the_body$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_stream_keeps_its_scope$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)each_refusal_code_is_a_refusal$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)each_other_code_is_a_failed_call$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)the_text_of_an_error_is_code_and_message$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_send_makes_a_client_span)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_call_marks_its_span)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_stream_marks_its_span)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_with_no_answer_marks_its_span)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_span_holds_no_text)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_send)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_subscribe)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_call_leaves_a_span$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_warning_of_a_refusal_holds_no_text$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_allowed_call_writes_no_warning$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_failed_call)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=command_under_its_call)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=command_of_the_server)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=failed_command_span_is_error)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_search)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_search_with_a_short_word)'` (round 7)

## Dropped

None.

## Lens notes

- verify: Each of the four read checks in tasks.md (one in 4.3, two in 5.1, one in 5.2) holds: the document makes the statement. Task 6.2, the only open task, is this review.
- verify: an_unknown_path_is_unimplemented also passes if intercept_head returns Ok for a request with no Spec, because connectrpc then answers with the same code and message. It fails if the check gives such a path another code, such as permission_denied, or if the old service returns. The scenario asks only for the code, so this is no finding.
- verify: unlisted-edge: a request with an unknown path through a listener that gives no caller gets unimplemented and not unauthenticated. Two requirements ask for different codes here, and step 1 of D5 puts the unknown path first. No product listener gives no caller.
- verify: The tests of the client library, the error kinds and the telemetry requirements belong to batches 2 and 3. This batch gives no grade for them.
- verify: Each of the 32 calls of portal.proto has one method in PortalClient, and each method passes the Spec of its own call to call_span. The resume of the event stream does the same.
- verify: Task 6.2 is open. Its only step is this review, so it is no finding.
- verify: Batch 2 did not read the read checks of tasks.md, and it leaves the requirements of api-access and telemetry to the other batches.
- verify: The defect of R-16 and R-17 is gone: the requirement now lists the eight values of mu.command that Command::name in crates/mu-core/src/command.rs gives.
- verify: Task 6.2 is open, and its only step is this review, so it gets no finding.
- verify: This batch read no read check of tasks.md, because batch 1 reads them.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["clarify.md","Q4: What does a caller with a scope that is too low get?"],"The terminal client shows a warning with the sentence alone."] | resolved | resolved in round 3 from fixed 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | pap-1: D6 says that a refusal shows the sentence alone, but the layout writes do not use `ClientError::reason`. A refused SaveLayout or UseLayout, both at the scope play, shows `permission_denied: ` in front of the sentence.; ped-2: A refusal by scope of SaveLayout, EditLayout or UseLayout still shows the code in front of the sentence in the terminal client, because the layout writes use text_of and not ClientError::reason. No task changes or tests it. |
| R-2 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for each API call"],"A call that names a world SHALL carry `mu.world` with the world id."] | resolved | resolved in round 3 from fixed 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | The modified telemetry requirement puts mu.world on the span of each call that names a world, but the check makes the span of a refused call before the body is read, so a refused Send can never carry it. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The listener is a value"],"The check of a journal that waits for a restore then runs after the bind. If it fails, the drop removes the file."] | resolved | resolved in round 3 from fixed 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | D2 moves the bind before the check of a journal that waits for a restore, so a failed check now depends on the drop of UnixSocket to remove the file. No task tests that the file is gone, and the test of that failure reads only the error text. |
| R-4 | 1 | 3 | should-fix | in-change | drift | ["artifact",["tasks.md","4. Telemetry"],"Add three tests to `crates/mu-server/src/access/tests.rs` that read the spans and the log of a served API."] | resolved | resolved in round 3 from fixed 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | The tests of access must read spans and log lines, but the plan moves only the served API to test_api.rs. It does not name the Logs capture of images/tests.rs, which is private there, so access/tests.rs would get another copy. |
| R-5 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D8: Telemetry"],"takes the `RequestContext` in place of the name of the method"] | resolved | resolved in round 3 from fixed 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  | severity? blocker 0.72 | D8 lets the check make its span with the same `call_span`, which takes a `RequestContext`. `intercept_head` gets a `RequestHead` and no `RequestContext`, so the check cannot call the function as D8 states it. |
| R-6 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: The listener is a value"],"It repeats the stop and the caller for each one, and it gives nothing back."] | resolved | resolved in round 3 from fixed 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | D2 rejects an own accept loop because it gives nothing back. It does give something: the loop can set the HTTP/2 keep-alive, which `axum::serve` cannot, as the risk list of the same design says. |
| R-7 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/telemetry/spec.md","Requirement: An API span names its listener and its scope"],"The span of each API call SHALL carry `mu.listener`, the listener that the call came through, and `mu.scope`, the scope of its caller."] | resolved | resolved in round 3 from fixed 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  | severity? should-fix 0.76 | A request with no caller has no listener and no scope, but the telemetry spec puts both on the span of each API call. The plan does not say what the span of this refusal holds, or if one exists. |
| R-8 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Reviews and checks"],"- [ ] 6.3 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed 1ee0f08cd28ba2f6ca4af484b3201a3cd7258720 | 3 |  |  | ver-1.1: Task 6.3 is not done: the suite review of the branch and the triage of its findings are still open. It is a different review from this one, so the exception for this review does not cover it.; ver-2.1: Task 6.3 is not done. It is not a task whose only step is this review, and it is not a proof task. The operation guidance of the project puts the suite review after this review, so the order of the steps, and not a defect in the code, can be the cause.; ver-3.3: Task 6.3 is not done: the suite review of the branch and the last run of every check. Its step is neither this review nor the archive, and it is not under a Post-merge heading. |
| R-9 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/service.rs",1499] | resolved | resolved in round 4 from fixed 06024b87a54606c199ca1fc065b542b91a303683 | 3 |  |  | No handler of LayoutService records mu.world. An allowed EditLayout with the world alpha/aria, or a SaveLayout or UseLayout with the key alpha/aria, gets a server span with no mu.world. The client span of the same calls has it. |
| R-10 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/service.rs",1551] | resolved | resolved in round 4 from fixed 06024b87a54606c199ca1fc065b542b91a303683 | 3 |  |  | add_world records mu.world only after add_request accepts the whole request. An allowed AddWorld for alpha/bryn with the port 70000 names a good world id, fails with invalid_argument, and its span has no mu.world. |
| R-11 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | refuted | The one failed test of that run was mu-cli::client a_reply_goes_to_the_world_of_the_tab, the flaky test of issue #749. The next run of mise run check on the same commit passed, and so did a later run on 11a4bdaf. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-12 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A span for each API call"] | resolved | resolved in round 6 from fixed e3a841d329275f94134b28c5189d55e98608bc9e | 5 |  |  | the requirement 'A span for each API call' is PARTIAL: The three scenarios hold and have tests. The code breaks the sentence "An allowed call that names a world SHALL carry `mu.world`." An EditLayout with the world alpha/aria on the Unix socket gets a server span with no mu.world (ver-1). So does an AddWorld for alpha/bryn with the port 70000 (ver-2). The gap is older than this change, but the change states the sentence again as a MODIFIED requirement. |
| R-13 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for each API call"],"The server SHALL make one span for each call of the API, named `mu.v1.<service>/<method>`."] | resolved | resolved in round 5 from fixed 3c676a5428599cdb1865be3bc89ca18afb612f08 | 4 |  | severity? should-fix 0.67 | An allowed call that connectrpc refuses after the check and before the handler leaves no span. A Send for alpha/aria with a text of 5 MB passes the check, fails with resource_exhausted at the 4 MB body limit, and no handler runs. The check makes a span only for a refusal, and each other span starts in a handler. A body that does not decode gives the same result with invalid_argument. |
| R-14 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for each API call"],"A call that fails SHALL have the status `error`, and SHALL carry `rpc.connect_rpc.error_code` with the name of its Connect error code."] | resolved | resolved in round 6 from fixed e3a841d329275f94134b28c5189d55e98608bc9e | 5 |  | severity? should-fix 0.68 | A call that fails at its deadline has no status error on its span. A SearchLines with the header connect-timeout-ms: 1 that runs longer passes the check, and connectrpc drops the handler and answers deadline_exceeded. traced never reaches ended, so the span closes with no status and no error code. If the time ends while the body arrives, no span exists at all. |
| R-15 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for each API call"],"The span of `Subscribe` SHALL cover the call up to the return of its stream."] | resolved | resolved in round 6 from fixed e3a841d329275f94134b28c5189d55e98608bc9e | 5 |  | severity? should-fix 0.73 | A BackupJournal that fails after its first message has a span with no error. The span ends when the handler returns the stream. If a later read of the journal file fails, the client gets unavailable, and the span has no status error and no error code. The requirement limits the span to the return of the stream for Subscribe alone. |
| R-16 | 6 | 7 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for each command of a world"],"The values of `mu.command` SHALL be `send`, `connect`, `disconnect`, `login`, `echo` and `emit`."] | resolved | resolved in round 7 from fixed e0c77712356f8b8ee471641689faf045c5c9b897 | 6 |  | severity? should-fix 0.67 | The requirement lists six values of mu.command, and the server writes two more. An allowed RecordTyped for alpha/aria makes a command span with mu.command equal to typed, and an allowed RefreshPlayerNames makes one with refresh-player-names. The gap is older than this change, but the change states the sentence again as a MODIFIED requirement. |
| R-17 | 6 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A span for each command of a world"] | resolved | resolved in round 7 from fixed e0c77712356f8b8ee471641689faf045c5c9b897 | 6 |  |  | the requirement 'A span for each command of a world' is PARTIAL: The three scenarios hold and have tests. The code breaks the sentence "The values of `mu.command` SHALL be `send`, `connect`, `disconnect`, `login`, `echo` and `emit`." An allowed RecordTyped for alpha/aria gives a command span with `mu.command` equal to `typed`, and RefreshPlayerNames gives `refresh-player-names` (ver-1). The spec is wrong here, not the code: an earlier design and a unit test name these values. The gap is older than this change, but the change states the sentence again as a MODIFIED requirement. |
| R-18 | 7 | 7 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/client.rs",754] | fixed | a994d5e82ffffca3c04dd59994d8dcfc72c57e0d | 7 |  | severity? should-fix 0.77 | A SaveLayout with an old base version gets already_exists or failed_precondition, but the client library gives SaveError::Conflict. That error is none of the three kinds, holds no code, and its text is the message alone. The gap is older than this change, but the change states the requirement again as a MODIFIED one, and Not covered does not list it. |
| R-19 | 7 | 7 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Scenario: The span of a search"],"a client calls `SearchLines` for `alpha/aria` with the query `marker-5`"] | fixed | a994d5e82ffffca3c04dd59994d8dcfc72c57e0d | 7 |  | severity? should-fix 0.83 | The scenario 'The span of a search' states no kind of line, and then its count of 1 is not certain. The fake game answers `say marker-5` with a line that also holds `marker-5`, and a search with no kind reads the lines of the game and the sent lines. If the journal has that answer before the search, `mu.search.matches` is 2. The test avoids this with the kind LINE_KIND_SENT, which the scenario does not name. The spec text is wrong here, not the code. The gap is older than this change, but the change states the scenario again under a MODIFIED requirement. |
| R-20 | 7 | 7 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A caller with the scope read"] | fixed | a994d5e82ffffca3c04dd59994d8dcfc72c57e0d | 7 |  |  | delta scenario 'A caller with the scope read' has 1 matrix rows for 2 requirements |
| R-21 | 7 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An error names its kind"] | fixed | a994d5e82ffffca3c04dd59994d8dcfc72c57e0d | 7 |  |  | the requirement 'An error names its kind' is PARTIAL: The three scenarios have tests, and permission_denied is a refusal as D6 says. One input breaks the sentence "The text of a refusal and of a failed call SHALL be `<code>: <message>`." A SaveLayout for an existing layout with no base version gets already_exists, and save_layout gives SaveError::Conflict with the text `a layout named mine exists` and no code (ver-1). The spec is wrong here, not the code: an earlier design (layout-versions) chose this error on purpose, and D6 wants the message alone for a person. The gap is older than this change. |
| R-22 | 7 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The span of a search carries its counts"] | fixed | a994d5e82ffffca3c04dd59994d8dcfc72c57e0d | 7 |  |  | the requirement 'The span of a search carries its counts' is PARTIAL: The code holds the whole SHALL sentence, and the scenario 'A search with a short word' holds. The scenario 'The span of a search' does not hold for each order of events: "that span has `mu.search.matches` equal to 1". Its search names no kind, so it reads the lines of the game too. If the journal has the answer `You say, "say marker-5"` before the search, the count is 2. The test names LINE_KIND_SENT, so it proves a narrower search than the scenario states. The spec is wrong here, not the code or the test: name the kind in the WHEN step (ver-1). |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261222-151352.027.yaml | 79a1a96426f52a253979357dd3ca50b436f347d9 | sha256:ebe4a14e113d0e87d3faaf119a7b29dcbb461b23bed67840f6270c095023f11b |
| .changes/unreleased/Changed-20261222-153046.725.yaml | ddbd8419ee4048ddfb3181d524624bb30b2a56d5 | sha256:15f31e096a321a902535b73e82d3b54232f6c8113dc30b97550a7835fff1a480 |
| .changes/unreleased/Changed-20261222-153047.738.yaml | e6c03324195a0ee2daef343330b1c6e08128af0d | sha256:a67d59d1e65f18817e973ca114138532eaf0829aedcc24c22eb848f2e93ae54a |
| Cargo.lock | 9223c6e12ce9f657f2777eea4fd1f7da3181d9a4 | sha256:bd3c4e008dae5ec554fb79b8078b23c07bda0344927bd57b3431b007fdc605e8 |
| Cargo.toml | 37f8ccf56e7d778566111edd313602c7f09cb404 | sha256:d32dcd0e60fd37f6260276f36a3f2a9f6fb508d02bd986d91de012b369a8a903 |
| architecture/target-views.c4 | b2bb190b184ba31e8415e506bfc4ef94480776cd | sha256:b6b3043a9bd6b4ef64806c33d78c10814739fa0af27faa2f6383295745d8ca9a |
| architecture/target.c4 | 234a147f0bb66a9d92b0641afab754a0826533e6 | sha256:c6c89d291e76c570e9ca291502a29fbb5848327e27cf28e3d001c06afe7ae922 |
| crates/mu-cli/src/server.rs | 5fa5d57880324befbec5092efebf18fc6fc635bb | sha256:fe5e9567a82f45d9fc28b4afaf1d7b7e84b947a8c83f4969142d7972e1633f31 |
| crates/mu-cli/src/server_control.rs | af807741b4f9bcf310b5dd7a01584eff93512af2 | sha256:42e18249f589b8f0a7d994a5451597be7d7201fc74c57fad81772accf38dc161 |
| crates/mu-cli/tests/client_library.rs | 998f688de5c6fce33b24f3fb718260c9bd5016d7 | sha256:aa1d42248420d7d8e2792ffe08902aa40e3133c1074bd19de07ddf8490970b14 |
| crates/mu-cli/tests/layout.rs | 14a68f6e6abdf65b4a63aeaff385f4e91ccc0649 | sha256:47e9ea59516952493cc09f04bece512ec6f3ecad139b647fa5c4bd1594c3de6f |
| crates/mu-cli/tests/telemetry.rs | 83fa538ad45231cd7771ba7364bcfaeff15fdbf4 | sha256:1f54e6a62d366ae11dd6faccea236e4f2ce651d42b329ea49877deda1a836c88 |
| crates/mu-cli/tests/workspace_boundary.rs | b1193d4acd54249d3fef8c1424c3189a863f399a | sha256:b88d6ba43d43b170abd0ee2589617895a825b67758dd6acde79b501cadf5ade0 |
| crates/mu-client/src/client.rs | c7de65ba36012cf19cf7158dd1b79c2aa62aefb1 | sha256:d91f8b8f30778ac25268c76f32c25c5e8b1e3b30576cfa55b4d14b6afe1dbd9d |
| crates/mu-client/src/error.rs | 1aece2e32c490e8949e6d9f228b814dd60de205c | sha256:4544bba857cfd793f699150aa7dfa38e9d96ae5fe78e6cf7923f9c1b44eff411 |
| crates/mu-client/src/events.rs | 175424e023937847fe75c89dee3c7ba7af041e03 | sha256:76fb5a3f05c6a98d004bc1e8bec1eaf33e43b688033d47cc83c8bd565fa6bc18 |
| crates/mu-client/src/telemetry.rs | 27463f5115e8ae01a4248a607e9be30afb557a27 | sha256:05dce7c82106a832048301f8f82ac41adbd0bfa56fbe4bbbded727e828f53603 |
| crates/mu-model/src/calls.rs | 0bc9ed7a826cdeaed7a927f91db0ca8722bb3dac | sha256:2f258a4aab4dede985edf6e4c0e1ab64e632250cc403a0049a4143a5673307e8 |
| crates/mu-proto/proto/mu/v1/portal.proto | 62b105e52dc0e092c3e4cf4b301f2d8022e79799 | sha256:78c7671ab0ba7c4cbdf9deff973934f52fd11271891b13355f6121310e2299b2 |
| crates/mu-server/Cargo.toml | 25b1eabf9bf1f00ed3343b5736c5c434bf62ab6c | sha256:bf7ecb8a07cfa1ce0932c8187b4eed55c8dd3d6f40da4a9f8b149bb47eccc7eb |
| crates/mu-server/src/access.rs | 6b6af9e0489d66c757e89f203f75e718293ea8ef | sha256:2eb2ec598ee8e5eb3107de3e5262e24bfd9e99b888ab0cc2beebeca736a9e56a |
| crates/mu-server/src/access/policy.cedar | 8dbe6ed473bb2a1d6cf96305ac78faab13207f8a | sha256:8c2b3e922b1d6d5fc0e37504ed5876f63fecc7a8eff6e19116af5ca0afccd51f |
| crates/mu-server/src/access/schema.cedarschema | 2553f4a4be74f878a1d55895ca38d60c68726394 | sha256:815190cd257056eaa5f4e4ae10f1089f84b1598de11cea4d31b7e2823e8b49cb |
| crates/mu-server/src/access/tests.rs | 8fb736a5c088d2cce6444deea2d48f09587b78e6 | sha256:8d6502684c08ec9446d81f73378d2c30d03deea5255d786924fd685b7511cd45 |
| crates/mu-server/src/host.rs | c6b7ee4a9d2c8fd133408e1682a3c2d3d7b987fe | sha256:8995d43f7ee97b2247f1b07453bffe2e796ddd5490b65c95714e4b61f21a6e97 |
| crates/mu-server/src/images/tests.rs | 6acbac2c5456ef1fb96afc8fef784b4119f09177 | sha256:a28a824272eca856f2000efd6da2abeea44322097e9f87cc68244631d5085159 |
| crates/mu-server/src/images/tests/call.rs | 00e898d4a9d0617bd6d8b3000eb5ffb4c27fe8a9 | sha256:8294d2b4a7ca51816a78973d5752bd6b5d08fb256c28e0a7c14539b8188f26c3 |
| crates/mu-server/src/lib.rs | 663c3a539abbf61c6be340dabfb0880ac6cf87ec | sha256:f52d1d4a562d6abd7ce70593f77d820f1b8ad915825e549eedcf72725f5e04fe |
| crates/mu-server/src/listener.rs | 7125a370e1e2590cb96994c18c06e87928180f1d | sha256:98ff9e733a0037e225987534bc5b4b7a1a4a48c3380dc2de3ad8c9260947a9ff |
| crates/mu-server/src/serve.rs | 6a72ce38e0a3627df9495c084f4dee497e147dc0 | sha256:f7449ca865227d32f08879e7c6b3d8b84dbd4e3bda70265ad0eba61314dbecf5 |
| crates/mu-server/src/service.rs | 343ed23dc25aa6ee965670e08c857c6ffc16ee2e | sha256:914498c990d878fdae20852c633942c20192425741276fb67ac4c29a9dd08f2d |
| crates/mu-server/src/test_api.rs | c5dd3341c6462083e9b4c7420eafa4be221f8437 | sha256:d67bc7144b4bd475ddc0fbced4b7df4f046bcad8aa89af4fb1c980d33baf6667 |
| crates/mu-server/tests/config_migration.rs | 3c031ff2f8d547cbd50e6f60b377cf6650443c35 | sha256:3eaccdf5d03716cd797968676d1fc7e7c2fcd4ee80b11e038a3af83347134d56 |
| crates/mu-server/tests/host.rs | 61a15bc6a1e2a12bc704b2fcec8bb55ab09ff0b0 | sha256:f5917a39b725539b14362e401ca0486b68fa4dbf0c7fdde5ca4986fa2dd35e5a |
| deny.toml | 96abcf8109a779cde85d34034383bd528f5c5f39 | sha256:86e74363216e596ce8808cf82f88cdfb6199b39fd6d23adfe27b2a448674c6b3 |
| docs/src/assets/diagrams/target-state.dark.svg | 9db57467a5cd3dad0063338bf240234a8ac5f38c | sha256:fa5fa0f03f30eb041c1249f7d4f4241422c23038e2b6ef91bb789bcd76471005 |
| docs/src/assets/diagrams/target-state.json | 3f1bc468ff9b2c16c83cdf6d4d43ca2be56a149a | sha256:92576b1009306b4192b5760f5c632541dd3fa9e553f201520b8b2ce48b670de0 |
| docs/src/assets/diagrams/target-state.light.svg | 3204b76f4fb9c899157dc42fd116a85c7a343c9e | sha256:4e5a0670fa9d00242c056760128b0b7dbdc73d8977934757c543a4d53bc8811e |
| docs/src/content/docs/architecture/target.mdx | eaed93617f267f29261f25c26f51409ea998af5b | sha256:805e87799cc8945242de7ba8257f4b22e7b81b68044249247dd5317b6cc8943b |
| docs/src/content/docs/decisions/api-access.md | 52bbc7ffee3f81a4a0971c0e4e80bf00e36703d2 | sha256:ed928f120b1441d656b5c098098866f98b00b443ff7d7a879870fa861cde4e97 |
| docs/src/content/docs/decisions/configuration-ownership.md | 376c60552f77496e69d336a68044faf36cda5710 | sha256:7377d112f997a095c1c345c516f09090ee157bc517553c74dec60098004e39c2 |
| docs/src/content/docs/decisions/telemetry.md | 741476d3da4601210f38fc87b65e7e1a842a6b9d | sha256:12b8649f98667df3e35ef26911eb3753b7a4569ddc4077e87cca13c3b4860df1 |
| openspec/changes/api-listener/.openspec.yaml | 0a6e775016a8b24c0a5f1aaeae80ad00c9768bbd |  |
| openspec/changes/api-listener/clarify.md | 238ccff3ae9a77a434a3695bbf6f48538e61ad22 |  |
| openspec/changes/api-listener/design.md | 8d548dad0ee4a73cd60a55c1173c7590f259cd32 |  |
| openspec/changes/api-listener/explore.md | b6f6000078aea0e011d1f820a9d693a6cf28b16e |  |
| openspec/changes/api-listener/proposal.md | 0879583b143162f1ce77f3d98f58af5d4fecd45e |  |
| openspec/changes/api-listener/specs/api-access/spec.md | e6d44f6ef6770f33ba0dbd352b7a250dacec7145 |  |
| openspec/changes/api-listener/specs/client-connection/spec.md | a2822dca83b92f46f3598ca8e4a472df27864f73 |  |
| openspec/changes/api-listener/specs/telemetry/spec.md | 7fac7e5f10d87e80ac96edacafeb58a5e2bdc3df |  |
| openspec/changes/api-listener/tasks.md | sha256:cdf2a234467f3fe5add838314205b13f9cf06e48eb977a4be360fdd31fea829b |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-22)

Verdict approve at head e0b4c5696a7cad98f669e33013cc0ebed83b8c10.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
