---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-22T20:29:14+00:00
head: 35bf0843ca1dc9eda708b6e401c3a995d530a7d8
round: 3
next_id: 13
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
| R-8 | verify | blocker | in-change | ver-1.1: Task 6.3 is not done: the suite review of the branch and the triage of its findings are still open. It is a different review from this one, so the exception for this review does not cover it.; ver-2.1: Task 6.3 is not done. It is not a task whose only step is this review, and it is not a proof task. The operation guidance of the project puts the suite review after this review, so the order of the steps, and not a defect in the code, can be the cause.; ver-3.3: Task 6.3 is not done: the suite review of the branch and the last run of every check. Its step is neither this review nor the archive, and it is not under a Post-merge heading. | tasks.md > 6. Reviews and checks — "- [ ] 6.3 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding." | ver-1.1: Run the suite review, fix or triage each blocker and major finding, run `mise run check`, and tick 6.3. The project guidance puts this step after this review and before the pull request, so the controller can treat it as the next step and not as a code fix.; ver-2.1: Run the suite review and `mise run check`, then tick task 6.3.; ver-3.3: Run the suite review, fix or triage its findings, run mise run check, and tick the box of 6.3. |  |  | unmet-requirement |
| R-9 | verify | blocker | in-change | No handler of LayoutService records mu.world. An allowed EditLayout with the world alpha/aria, or a SaveLayout or UseLayout with the key alpha/aria, gets a server span with no mu.world. The client span of the same calls has it. | crates/mu-server/src/service.rs:1499 — "let world = (!request.world.is_empty()).then_some(request.world.as_str());" | Record mu.world in the span in edit_layout for a world that is not empty, and in save_layout and use_layout for a key that is a world id. Record only a text that parses as a WorldId. Add a server test that reads mu.world from the span of an EditLayout with a world. |  |  | unmet-requirement |
| R-10 | verify | blocker | in-change | add_world records mu.world only after add_request accepts the whole request. An allowed AddWorld for alpha/bryn with the port 70000 names a good world id, fails with invalid_argument, and its span has no mu.world. | crates/mu-server/src/service.rs:1551 — "let request = add_request(request.to_owned_message())?;" | Record mu.world as soon as the id of the request parses, before the checks of the port, the login and the other fields. Add a test that reads mu.world from the server span of an AddWorld with a port out of range. |  |  | unmet-requirement |
| R-11 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "mise run check" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-12 | verify | blocker | in-change | the requirement 'A span for each API call' is PARTIAL: The three scenarios hold and have tests. The code breaks the sentence "An allowed call that names a world SHALL carry `mu.world`." An EditLayout with the world alpha/aria on the Unix socket gets a server span with no mu.world (ver-1). So does an AddWorld for alpha/bryn with the port 70000 (ver-2). The gap is older than this change, but the change states the sentence again as a MODIFIED requirement. | review > requirement — "A span for each API call" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each request has a caller with a scope | MET | crates/mu-server/src/listener.rs:138 — "let service = router.into_make_service_with_connect_info::<Caller>();"; crates/mu-server/src/access.rs:183 — "self.check(spec, Caller::of(head.extensions()))"; crates/mu-server/src/access/tests.rs:118 — "let expected = if rank(scope) >= rank(needed) {"; crates/mu-server/src/access/tests.rs:198 — "assert_eq!(error.code, ErrorCode::PermissionDenied);" |  | 3 |
| The Unix socket gives the scope owner | MET | crates/mu-server/src/access.rs:95 — "scope: Scope::Owner,"; crates/mu-cli/tests/server_control.rs:466 — "exits(&output, 0);"; crates/mu-cli/tests/server_control.rs:468 — "assert!(server.wait_exit().await.success());" |  | 3 |
| The calls that need the scope read | MET | crates/mu-server/src/access/policy.cedar:10 — "action == Action::"mu.v1.ViewService","; crates/mu-proto/proto/mu/v1/portal.proto:10 — "service ViewService {"; crates/mu-server/src/access/tests.rs:123 — "assert_eq!(code, expected, "{path} at {scope:?}");" |  | 3 |
| The calls that need the scope play | MET | crates/mu-server/src/access/policy.cedar:17 — "action in [Action::"mu.v1.PlayService", Action::"mu.v1.LayoutService"],"; crates/mu-server/src/access/tests.rs:123 — "assert_eq!(code, expected, "{path} at {scope:?}");" |  | 3 |
| The calls that need the scope owner | MET | crates/mu-server/src/access/policy.cedar:23 — "principal in Scope::"owner","; crates/mu-server/src/access/tests.rs:121 — "Err(ErrorCode::PermissionDenied)"; crates/mu-server/src/access/tests.rs:123 — "assert_eq!(code, expected, "{path} at {scope:?}");" |  | 3 |
| A call with no rule is refused | MET | crates/mu-server/src/access.rs:143 — "None => "no scope allows this call".to_owned(),"; crates/mu-server/src/access.rs:180 — "let error = ConnectError::unimplemented(format!("method not found: {}", head.path()));"; crates/mu-server/src/access/tests.rs:113 — "assert_eq!(served, named);"; crates/mu-server/src/access/tests.rs:136 — "Some("no scope allows this call")"; crates/mu-server/src/access/tests.rs:284 — "assert!(answer.contains(r#""code":"unimplemented""#), "{answer}");" |  | 3 |
| A request with no caller is refused | MET | crates/mu-server/src/access.rs:151 — "None => Some(ConnectError::unauthenticated("; crates/mu-server/src/access/tests.rs:153 — "ErrorCode::Unauthenticated," |  | 3 |
| A refusal names both scopes | MET | crates/mu-server/src/access.rs:139 — ""this needs the scope {}, and this client has the scope {}","; crates/mu-server/src/access/tests.rs:170 — "Some("this needs the scope play, and this client has the scope read")"; crates/mu-server/src/access/tests.rs:182 — "Some("this needs the scope owner, and this client has the scope play")" |  | 3 |
| A refused call has no effect | MET | crates/mu-server/src/service.rs:158 — "ConnectRpcService::new(Arc::new(self).calls()).with_interceptor(Access::new());"; crates/mu-server/src/access.rs:177 — "async fn intercept_head(&self, head: &mut RequestHead<'_>) -> Result<(), ConnectError> {"; crates/mu-server/src/access/tests.rs:210 — "assert!(api.control.accepted().now_or_never().is_none());"; crates/mu-server/src/access/tests.rs:232 — "while !answer.contains("permission_denied") {" |  | 3 |
| A stream keeps the scope of its start | MET | crates/mu-server/src/access.rs:183 — "self.check(spec, Caller::of(head.extensions()))"; crates/mu-server/src/listener.rs:138 — "let service = router.into_make_service_with_connect_info::<Caller>();"; crates/mu-server/src/access/tests.rs:258 — "&& event.seq == seq" |  | 3 |
| An error names its kind | MET | crates/mu-client/src/error.rs:200 — "PermissionDenied => "permission_denied","; crates/mu-client/src/error.rs:80 — "Some(refusal) => Self::Refused { refusal, message },"; crates/mu-client/src/error.rs:281 — "assert_eq!(refusals, expected);"; crates/mu-client/src/error.rs:291 — "matches!(error_of(code, "m"), ClientError::Failed { code: failed, .. } if failed.as_str() == code.as_str()),"; crates/mu-client/src/error.rs:301 — "assert_eq!(error.to_string(), "not_found: no world alpha/zed");" |  | 3 |
| The client library makes a span for each call | MET | crates/mu-client/src/telemetry.rs:15 — "otel.name = format!("{service}/{method}"),"; crates/mu-client/src/client.rs:131 — "let span = call_span(spec, world);"; crates/mu-client/src/telemetry.rs:68 — "span.record("rpc.connect_rpc.error_code", error.code_name());"; crates/mu-cli/tests/client_library.rs:246 — "let span = memory.span("mu.v1.PlayService/Send");"; crates/mu-cli/tests/client_library.rs:271 — "assert_eq!(failure_of(&span), (true, Some("not_found".to_owned())));"; crates/mu-cli/tests/client_library.rs:293 — "(true, Some("failed_precondition".to_owned()))"; crates/mu-cli/tests/client_library.rs:309 — "(true, Some("deadline_exceeded".to_owned()))"; crates/mu-cli/tests/client_library.rs:346 — "assert_eq!((spans.is_empty(), leaks), (false, Vec::<&String>::new()));" |  | 3 |
| An API span names its listener and its scope | MET | crates/mu-server/src/service.rs:622 — "mu.listener = caller.map(Caller::listener),"; crates/mu-server/src/service.rs:623 — "mu.scope = caller.map(Caller::scope),"; crates/mu-cli/tests/telemetry.rs:983 — "assert_eq!(attribute(&span, "mu.listener").as_deref(), Some("unix"));"; crates/mu-cli/tests/telemetry.rs:1034 — "assert_eq!(attribute(&subscribe, "mu.scope").as_deref(), Some("owner"));" |  | 3 |
| A call that the server refuses for its scope leaves a span and a warning | MET | crates/mu-server/src/access.rs:159 — "failed(&span, &error);"; crates/mu-server/src/access.rs:163 — ""the server refused a call for its scope: service {}, method {}, listener {}, scope {}","; crates/mu-server/src/access/tests.rs:303 — "r#"rpc.connect_rpc.error_code="permission_denied""#,"; crates/mu-server/src/access/tests.rs:319 — "assert_eq!(warnings.len(), 1, "{warnings:?}");"; crates/mu-server/src/access/tests.rs:346 — "assert_eq!(logs.with("WARN"), Vec::<String>::new());" |  | 3 |
| A span for each API call | PARTIAL | crates/mu-server/src/service.rs:618 — "otel.name = format!("{service}/{method}"),"; crates/mu-server/src/service.rs:1499 — "let world = (!request.world.is_empty()).then_some(request.world.as_str());"; crates/mu-server/src/service.rs:1551 — "let request = add_request(request.to_owned_message())?;"; crates/mu-cli/tests/telemetry.rs:973 — "assert_eq!(attribute(&span, "mu.world").as_deref(), Some("alpha/aria"));" | The three scenarios hold and have tests. The code breaks the sentence "An allowed call that names a world SHALL carry `mu.world`." An EditLayout with the world alpha/aria on the Unix socket gets a server span with no mu.world (ver-1). So does an AddWorld for alpha/bryn with the port 70000 (ver-2). The gap is older than this change, but the change states the sentence again as a MODIFIED requirement. | 3 |
| A span for each command of a world | MET | crates/mu-core/src/session.rs:711 — "parent: &span,"; crates/mu-core/src/session.rs:721 — "command.record("otel.status_code", "ERROR");"; crates/mu-cli/tests/telemetry.rs:1083 — "assert_eq!(command.parent_span_id, call.span_id);"; crates/mu-cli/tests/telemetry.rs:1140 — "assert!(is_error(&sends[0]), "{:?}", sends[0]);" |  | 3 |
| The span of a search carries its counts | MET | crates/mu-server/src/service.rs:1202 — "span.record("mu.search.examined", count(page.examined));"; crates/mu-server/src/service.rs:1204 — "span.record("mu.search.indexed", page.indexed);"; crates/mu-cli/tests/telemetry.rs:1326 — "(Some(Value::IntValue(1)), Some(Value::BoolValue(true)))"; crates/mu-cli/tests/telemetry.rs:1364 — "stays_out(&collector, &run, "marker-9c2e");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A higher scope includes the lower one | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A header does not raise the scope | crates/mu-server/src/access/tests.rs: a_header_does_not_raise_the_scope | covered | pass | 3 |
| A stop on the Unix socket | crates/mu-cli/tests/server_control.rs: stop_running_server | covered | pass | 3 |
| A caller with the scope read | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A caller with the scope play | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A caller with the scope read | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A caller with a lower scope | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| Each call is in a table | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A service with no rule | crates/mu-server/src/access/tests.rs: a_service_with_no_rule_is_refused | covered | pass | 3 |
| An unknown path | crates/mu-server/src/access/tests.rs: an_unknown_path_is_unimplemented | covered | pass | 3 |
| A listener that gives no caller | crates/mu-server/src/access/tests.rs: a_request_with_no_caller_is_refused | covered | pass | 3 |
| A send with the scope read | crates/mu-server/src/access/tests.rs: a_refusal_names_both_scopes | covered | pass | 3 |
| A stop with the scope play | crates/mu-server/src/access/tests.rs: a_refusal_names_both_scopes | covered | pass | 3 |
| A refused stop | crates/mu-server/src/access/tests.rs: a_refused_stop_changes_nothing | covered | pass | 3 |
| A body that never comes | crates/mu-server/src/access/tests.rs: a_refusal_does_not_wait_for_the_body | covered | pass | 3 |
| A stream with the scope read | crates/mu-server/src/access/tests.rs: a_stream_keeps_its_scope | covered | pass | 3 |
| A code of a refusal | crates/mu-client/src/error.rs: each_refusal_code_is_a_refusal | covered | pass | 3 |
| A code of a failed call | crates/mu-client/src/error.rs: each_other_code_is_a_failed_call | covered | pass | 3 |
| The text of an error | crates/mu-client/src/error.rs: the_text_of_an_error_is_code_and_message | covered | pass | 3 |
| The span of a send | crates/mu-cli/tests/client_library.rs: a_send_makes_a_client_span | covered | pass | 3 |
| The span of a refused call | crates/mu-cli/tests/client_library.rs: a_refused_call_marks_its_span | covered | pass | 3 |
| The span of a refused stream | crates/mu-cli/tests/client_library.rs: a_refused_stream_marks_its_span | covered | pass | 3 |
| The span of a call with no answer | crates/mu-cli/tests/client_library.rs: a_call_with_no_answer_marks_its_span | covered | pass | 3 |
| No text in a field | crates/mu-cli/tests/client_library.rs: a_span_holds_no_text | covered | pass | 3 |
| A call on the Unix socket | crates/mu-cli/tests/telemetry.rs: span_of_a_send | covered | pass | 3 |
| A stream on the Unix socket | crates/mu-cli/tests/telemetry.rs: span_of_a_subscribe | covered | pass | 3 |
| The span of a refused call | crates/mu-server/src/access/tests.rs: a_refused_call_leaves_a_span | covered | pass | 3 |
| The warning of a refused call | crates/mu-server/src/access/tests.rs: the_warning_of_a_refusal_holds_no_text | covered | pass | 3 |
| An allowed call writes no warning | crates/mu-server/src/access/tests.rs: an_allowed_call_writes_no_warning | covered | pass | 3 |
| The span of a Send | crates/mu-cli/tests/telemetry.rs: span_of_a_send | covered | pass | 3 |
| The span of a Subscribe | crates/mu-cli/tests/telemetry.rs: span_of_a_subscribe | covered | pass | 3 |
| A failed call | crates/mu-cli/tests/telemetry.rs: span_of_a_failed_call | covered | pass | 3 |
| A command under its call | crates/mu-cli/tests/telemetry.rs: command_under_its_call | covered | pass | 3 |
| A command of the server | crates/mu-cli/tests/telemetry.rs: command_of_the_server | covered | pass | 3 |
| A command that fails | crates/mu-cli/tests/telemetry.rs: failed_command_span_is_error | covered | pass | 3 |
| The span of a search | crates/mu-cli/tests/telemetry.rs: the_span_of_a_search | covered | pass | 3 |
| A search with a short word | crates/mu-cli/tests/telemetry.rs: a_search_with_a_short_word | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate api-listener --strict` (round 3)
- exit 0: `cargo deny --locked check` (round 3)
- exit 0: `cargo nextest run -p mu-server -p mu-client -p mu-cli --test telemetry --test client_library --locked` (round 3)
- exit 0: `cargo nextest run -p mu-client -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-server -p mu-cli --test host --test config_migration --test server --test server_control --test journal_backup --locked` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/access/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test server_control --test secret_verb --test world_edit --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `pnpm --dir docs model:check` (round 3)
- exit 0: `PR_TITLE="feat!: check the scope of each API call" mise run lint:change-note` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked` (round 3)
- exit 100: `mise run check` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)each_call_has_the_scope_of_the_spec$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_header_does_not_raise_the_scope$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=stop_running_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_service_with_no_rule_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_unknown_path_is_unimplemented$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_request_with_no_caller_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refusal_names_both_scopes$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_stop_changes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refusal_does_not_wait_for_the_body$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_stream_keeps_its_scope$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)each_refusal_code_is_a_refusal$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)each_other_code_is_a_failed_call$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)the_text_of_an_error_is_code_and_message$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_send_makes_a_client_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_call_marks_its_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_stream_marks_its_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_with_no_answer_marks_its_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_span_holds_no_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_subscribe)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_call_leaves_a_span$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_warning_of_a_refusal_holds_no_text$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_allowed_call_writes_no_warning$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_failed_call)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=command_under_its_call)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=command_of_the_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=failed_command_span_is_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_search_with_a_short_word)'` (round 3)

## Dropped

None.

## Lens notes

- verify: verification-runs.txt records `mise run check` twice: exit 100, then exit 0. It names no failed test, so this review could not read that test. No wait in the tests of access/tests.rs, test_api.rs or the changed part of host.rs showed an order of events that fails with correct code. The controller can look up the failed test in its own log.
- verify: an_unknown_path_is_unimplemented also passes if the check lets a request with no Spec through, because connectrpc gives the same code for a route miss. It fails if the check answers such a request with permission_denied or unauthenticated, which is the fault that this change can bring, so it is no masked-check finding.
- verify: unlisted-edge: a request with an HTTP method other than GET or POST gets 405 (or unimplemented for an unknown path) from connectrpc before the check, after a read of the body. No handler runs, and the call leaves no span and no warning.
- verify: Read checks: each of the four documents that tasks 4.3, 5.1 and 5.2 name makes its statement at head.
- verify: docs/src/content/docs/decisions/configuration-ownership.md, part `A migration`, still says that MigrateConfig stays behind a transport that only the owner can reach, as AddWorld does. The changed part above it now names the scope owner for AddWorld. No read check covers that sentence.
- verify: prior.json: the defects of R-1 to R-7 are gone in the artifacts and the code that this batch read. text_of gives ClientError::reason for a refusal, and a_wait_on_a_memory_journal_fails checks the socket file and the lock.
- verify: verification-runs.txt records `mise run check` two times: the first run ended with 100, and the next one with 0. The file names no failed test, so this batch could not read it. A test of the workspace can fail from time to time, and the output of the first run can name it.
- verify: This batch read each call of `crates/mu-client/src/client.rs` and `crates/mu-client/src/events.rs`: each of the 32 calls gives `call_span` the `Spec` of its own method.
- verify: R-1 is gone at the head: `text_of` in `crates/mu-model/src/calls.rs` uses `ClientError::reason`, and `a_refused_layout_write_shows_the_message_alone` tests it for each refusal.
- verify: This batch did not judge the read checks of tasks.md, which belong to batch 1, or the tests of `crates/mu-cli/tests/telemetry.rs`, which cover the requirements of batch 3.
- verify: verification-runs.txt line 14 says that mise run check exited with 100, and line 15 says that the next run exited with 0. The file names no failed test, so the cause is unknown and a test of the workspace can be flaky. The waits of the tests of this batch show no order of events that fails with correct code.
- verify: unlisted-edge: an allowed unary call whose body does not decode gets invalid_argument from connectrpc after the check and before the handler, so it leaves no span. Not covered of design.md lists only the request with an unknown content type. The spec does not say if such a request is a call of the API.
- verify: unlisted-edge: a client that sends a Connect timeout can make connectrpc end the call around the handler. The span then closes with no status error. The deadline code of connectrpc was read only at its call site.
- verify: Task 6.3 comes after this review by the operation guidance of apply.json, but the rule for open tasks excepts only this review, the archive and the proof tasks. The other batches can report the same task.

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
| R-8 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Reviews and checks"],"- [ ] 6.3 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding."] | fixed | 1ee0f08cd28ba2f6ca4af484b3201a3cd7258720 | 3 |  |  | ver-1.1: Task 6.3 is not done: the suite review of the branch and the triage of its findings are still open. It is a different review from this one, so the exception for this review does not cover it.; ver-2.1: Task 6.3 is not done. It is not a task whose only step is this review, and it is not a proof task. The operation guidance of the project puts the suite review after this review, so the order of the steps, and not a defect in the code, can be the cause.; ver-3.3: Task 6.3 is not done: the suite review of the branch and the last run of every check. Its step is neither this review nor the archive, and it is not under a Post-merge heading. |
| R-9 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/service.rs",1499] | fixed | 06024b87a54606c199ca1fc065b542b91a303683 | 3 |  |  | No handler of LayoutService records mu.world. An allowed EditLayout with the world alpha/aria, or a SaveLayout or UseLayout with the key alpha/aria, gets a server span with no mu.world. The client span of the same calls has it. |
| R-10 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/service.rs",1551] | fixed | 06024b87a54606c199ca1fc065b542b91a303683 | 3 |  |  | add_world records mu.world only after add_request accepts the whole request. An allowed AddWorld for alpha/bryn with the port 70000 names a good world id, fails with invalid_argument, and its span has no mu.world. |
| R-11 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | refuted | The one failed test of that run was mu-cli::client a_reply_goes_to_the_world_of_the_tab, the flaky test of issue #749. The next run of mise run check on the same commit passed, and so did a later run on 11a4bdaf. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-12 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A span for each API call"] | fixed | 06024b87a54606c199ca1fc065b542b91a303683 | 3 |  |  | the requirement 'A span for each API call' is PARTIAL: The three scenarios hold and have tests. The code breaks the sentence "An allowed call that names a world SHALL carry `mu.world`." An EditLayout with the world alpha/aria on the Unix socket gets a server span with no mu.world (ver-1). So does an AddWorld for alpha/bryn with the port 70000 (ver-2). The gap is older than this change, but the change states the sentence again as a MODIFIED requirement. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261222-151352.027.yaml | 79a1a96426f52a253979357dd3ca50b436f347d9 | sha256:ebe4a14e113d0e87d3faaf119a7b29dcbb461b23bed67840f6270c095023f11b |
| Cargo.lock | 9223c6e12ce9f657f2777eea4fd1f7da3181d9a4 | sha256:bd3c4e008dae5ec554fb79b8078b23c07bda0344927bd57b3431b007fdc605e8 |
| Cargo.toml | 37f8ccf56e7d778566111edd313602c7f09cb404 | sha256:d32dcd0e60fd37f6260276f36a3f2a9f6fb508d02bd986d91de012b369a8a903 |
| architecture/target-views.c4 | b2bb190b184ba31e8415e506bfc4ef94480776cd | sha256:b6b3043a9bd6b4ef64806c33d78c10814739fa0af27faa2f6383295745d8ca9a |
| architecture/target.c4 | cf80c3356fb6ef17677c6b07cd80b446384e9e08 | sha256:c4e061ce82cf3bb73e20e33b76d04809e86086dc04e05880a26cef5c42631e06 |
| crates/mu-cli/src/server.rs | d594814c6cefff799ba97560fc0e9d35a51083ee | sha256:4de0c22ac918c9727fac6c453a689b9049ece067b5fb730cc89931d1310905e3 |
| crates/mu-cli/src/server_control.rs | af807741b4f9bcf310b5dd7a01584eff93512af2 | sha256:42e18249f589b8f0a7d994a5451597be7d7201fc74c57fad81772accf38dc161 |
| crates/mu-cli/tests/client_library.rs | 998f688de5c6fce33b24f3fb718260c9bd5016d7 | sha256:aa1d42248420d7d8e2792ffe08902aa40e3133c1074bd19de07ddf8490970b14 |
| crates/mu-cli/tests/layout.rs | 14a68f6e6abdf65b4a63aeaff385f4e91ccc0649 | sha256:47e9ea59516952493cc09f04bece512ec6f3ecad139b647fa5c4bd1594c3de6f |
| crates/mu-cli/tests/telemetry.rs | 83fa538ad45231cd7771ba7364bcfaeff15fdbf4 | sha256:1f54e6a62d366ae11dd6faccea236e4f2ce651d42b329ea49877deda1a836c88 |
| crates/mu-cli/tests/workspace_boundary.rs | b1193d4acd54249d3fef8c1424c3189a863f399a | sha256:b88d6ba43d43b170abd0ee2589617895a825b67758dd6acde79b501cadf5ade0 |
| crates/mu-client/src/client.rs | c7de65ba36012cf19cf7158dd1b79c2aa62aefb1 | sha256:d91f8b8f30778ac25268c76f32c25c5e8b1e3b30576cfa55b4d14b6afe1dbd9d |
| crates/mu-client/src/error.rs | e6ab08c51cf792cfb6becd6da2ba6d3f3e33eb07 | sha256:a83a36f1953118dcd44d42d6b5efa6aa242428c1786aaae71778297071cffa70 |
| crates/mu-client/src/events.rs | 175424e023937847fe75c89dee3c7ba7af041e03 | sha256:76fb5a3f05c6a98d004bc1e8bec1eaf33e43b688033d47cc83c8bd565fa6bc18 |
| crates/mu-client/src/telemetry.rs | 27463f5115e8ae01a4248a607e9be30afb557a27 | sha256:05dce7c82106a832048301f8f82ac41adbd0bfa56fbe4bbbded727e828f53603 |
| crates/mu-model/src/calls.rs | 3987619c8963470b0ed357ae7f4665b35bf3e851 | sha256:a6c74d940e8554dcba7372255f957c0ed0f180dfd71dff0bfdf6b1782c915cb2 |
| crates/mu-proto/proto/mu/v1/portal.proto | 12cfb9333f7d49fecffca3db8cd9b4674070df0e | sha256:408dacae9d7b1d82136420e839310e5683aa09bd2140150bb65e74625417b98d |
| crates/mu-server/Cargo.toml | 25b1eabf9bf1f00ed3343b5736c5c434bf62ab6c | sha256:bf7ecb8a07cfa1ce0932c8187b4eed55c8dd3d6f40da4a9f8b149bb47eccc7eb |
| crates/mu-server/src/access.rs | 10e0d8eb78656fdf0543eec3eb9d8e72e891c5a5 | sha256:0173489f07d75ee7c761e99d58fda196cf80cb7dec866859e0c30dd23d625aff |
| crates/mu-server/src/access/policy.cedar | 8dbe6ed473bb2a1d6cf96305ac78faab13207f8a | sha256:8c2b3e922b1d6d5fc0e37504ed5876f63fecc7a8eff6e19116af5ca0afccd51f |
| crates/mu-server/src/access/schema.cedarschema | 2553f4a4be74f878a1d55895ca38d60c68726394 | sha256:815190cd257056eaa5f4e4ae10f1089f84b1598de11cea4d31b7e2823e8b49cb |
| crates/mu-server/src/access/tests.rs | c44055760e4767d333745d672b9ba78d7bc512ab | sha256:401b25ea97f1023c9d28b031838439e78c26245be2019634201e5c8ee2d6909d |
| crates/mu-server/src/host.rs | 4653fda539c69bbefd165188240ea4546613172f | sha256:67268a4ac6aee99b46a04c1ecf3facd3c35f62914b3d9d6a17793d997e1fb2f1 |
| crates/mu-server/src/images/tests.rs | 6acbac2c5456ef1fb96afc8fef784b4119f09177 | sha256:a28a824272eca856f2000efd6da2abeea44322097e9f87cc68244631d5085159 |
| crates/mu-server/src/images/tests/call.rs | 00e898d4a9d0617bd6d8b3000eb5ffb4c27fe8a9 | sha256:8294d2b4a7ca51816a78973d5752bd6b5d08fb256c28e0a7c14539b8188f26c3 |
| crates/mu-server/src/lib.rs | 663c3a539abbf61c6be340dabfb0880ac6cf87ec | sha256:f52d1d4a562d6abd7ce70593f77d820f1b8ad915825e549eedcf72725f5e04fe |
| crates/mu-server/src/listener.rs | e712defb5df4de3257037762b5b6b349024c80be | sha256:02be16ccbb6cf8ebc83d7cc321a0ddb3a48d787d4583bf1754da7a5a7589902d |
| crates/mu-server/src/serve.rs | 9cc6ae2f98a0994366a51eb4ad5a8dea6f523890 | sha256:829a7449424915d6c274b3f79bb3fcd6d3eb2bd86575a8429f58f1fe5431770f |
| crates/mu-server/src/service.rs | 0326b04f9fda3232bb2f1471cd7fa9588208a6e1 | sha256:552c1204fad874520c4094742937a26ce96ce9d4b724b909bca74eb8e4e3b456 |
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
| docs/src/content/docs/decisions/telemetry.md | 4a6ba96b1a85fc577731ee5d8c4f437489de53e1 | sha256:f9ba2c6a8dee74f334224b615429f510fdb23f2a23d62e29877b242046fc8851 |
| openspec/changes/api-listener/.openspec.yaml | 0a6e775016a8b24c0a5f1aaeae80ad00c9768bbd |  |
| openspec/changes/api-listener/clarify.md | 238ccff3ae9a77a434a3695bbf6f48538e61ad22 |  |
| openspec/changes/api-listener/design.md | 5fe9fbba581c84d1fdca6a0d2c918488892feebd |  |
| openspec/changes/api-listener/explore.md | b6f6000078aea0e011d1f820a9d693a6cf28b16e |  |
| openspec/changes/api-listener/proposal.md | 3cc219736807d427ea58ead0854df5a18fe158f9 |  |
| openspec/changes/api-listener/specs/api-access/spec.md | e6d44f6ef6770f33ba0dbd352b7a250dacec7145 |  |
| openspec/changes/api-listener/specs/client-connection/spec.md | a2822dca83b92f46f3598ca8e4a472df27864f73 |  |
| openspec/changes/api-listener/specs/telemetry/spec.md | bd9cd761bb3609e597def6670b5f825b27ad226c |  |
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
