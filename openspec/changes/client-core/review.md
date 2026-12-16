---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-16T13:59:18+00:00
head: e1c14d1f9c7b09419c5d81793ff0554b3aa4c239
round: 9
next_id: 41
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
| R-35 | verify | blocker | in-change | the requirement 'A lost stream gives a notice with its cause' is PARTIAL: The code holds for the whole sentence and for each scenario. The gap is one test. The scenario "The notice stays after the server starts again" says that "the outputs that show the stream `notices` still show the line". Its only test sends the first Reset of the model, which clears no pane, so the test passes with the replay of the kept notices removed (ver-1). The other five scenarios have a test that fails without the behavior. | review > requirement — "A lost stream gives a notice with its cause" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-36 | verify | blocker | in-change | A streaming call that the server refuses gives a client span with no status and no error code. The server of connectrpc answers a refused streaming call with HTTP 200 and puts the error in the end of the stream. So the open succeeds, `opened` sees no error, and the span ends as a success. The error comes only at the first `next`. An input is `backup_journal` on a server with a memory journal: the server refuses it with `failed_precondition`, its own span has the status ERROR, and the client span `mu.v1.PortalService/BackupJournal` has neither the status `error` nor `rpc.connect_rpc.error_code`. D12 ends only the spans of `Subscribe` and `WatchConfig` at the open, and it says that the client span has the attributes of the server span. | crates/mu-client/src/client.rs:616 — "Ok(BackupStream(opened("BackupJournal", open).await?))" | Read the first message of the backup stream inside the span of the call, keep it for the first `next`, and give an error there as the error of `backup_journal`. The doc comment of that method already promises this. Add a test to crates/mu-cli/tests/client_library.rs: `backup_journal` on a server with `--journal-kind memory`, and assert the status and `failed_precondition` on the span. Mark the span of a refused `Subscribe` in the same way. |  | severity? should-fix 0.82 | unmet-requirement |
| R-37 | verify | blocker | in-change | An open of the event stream that the server refuses gives one more `Lost` at each try. The refusal of `Subscribe` comes with HTTP 200 and an error at the end of the stream, before any `Hello`. So `Resume::open` keeps the stream as open, and the first read gives `Lost(Failed)` and counts one more loss. An input is a server whose journal file does not read: the live stream ends with `unavailable`, which is the first loss. Each later `Subscribe` then fails in `Subscription::open`, and the client reports a second loss, a third one and so on. The test `a_server_that_stays_away_reports_one_loss` covers only an open that finds no listener. | crates/mu-client/src/events.rs:274 — "Err(error) => return self.lost(LostCause::Failed(error.into()))," | In `Resume::next`, treat an error before the first message of a stream as a failed open: drop the stream, call `reopen.failed()` and continue, with no `Lost` and no count. Add a test in which the server refuses `Subscribe` after a loss, and assert one `Lost`. |  | severity? should-fix 0.80 | unmet-requirement |
| R-38 | verify | blocker | in-change | `a_send_makes_a_client_span` sends to `alpha/aria` directly after the server wrote its serving line, and asserts that the server took the send. The send needs the session of `alpha/aria` as connected, a state that the session task of the server holds. The serving line proves only that the socket is bound: the server writes it before it starts the portal and the connect of the worlds. The order that fails with correct code: the server writes the line, the API serves, the session handles the `Send` while its connect still runs, and it answers `NotConnected`. The answer is then `Refused`, and the assertion of `Taken` fails. | crates/mu-cli/tests/client_library.rs:217 — "server.client().send(&send).await" | Call `server.up("alpha/aria").await` before the send, as `Rig::send` of crates/mu-cli/tests/resume.rs does. It waits for the connected state of the session, and its calls make only `ListWorlds` spans. |  |  | false-test |
| R-39 | verify | blocker | in-change | `the_notice_of_a_loss_stays_after_a_reset` never reaches the code that brings the line back after a Reset. Its model got no Reset and no event before the loss, so `model.journal` is still `JournalLines::None`. The one Reset of the test then skips the branch that clears the panes and calls `replay_notices`. The line of the loss stays in `main` because nothing cleared it. With `replay_notices` removed from that branch, the test still passes, but a real client loses the line: its stream always starts with a Reset, so the Reset after a loss clears the panes. The fault of R-34, a count of the alert bar, is gone. This is another gap in the same test. | crates/mu-tui/tests/update.rs:5131 — "update(&mut model, Msg::Client(reset_to(1, 3)));" | Give the model a first journal before the loss: start the test with `catching_up(3)` and `replay(&mut model, 1..=3)`, then the loss, then the second Reset and its replay. Keep the assertion `(1, 1)`. Make sure that the test fails with `model.replay_notices()` removed from the Reset branch. |  | repeat? R-34 0.53 | false-test |
| R-40 | verify | blocker | in-change | the requirement 'A lost stream names its cause' is PARTIAL: The sentence says "an open that fails SHALL give no second report". Input: after a loss, the server refuses `Subscribe` because its journal does not read. The refusal comes with HTTP 200 and an error before any `Hello`, so the client takes the open as good and reports one more `Lost` at each try (ver-2). The three scenarios hold, and their tests assert them. | review > requirement — "A lost stream names its cause" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-28 | verify | blocker | the requirement 'The client library makes a span for each call' is PARTIAL: The sentence says "A call that fails SHALL have the status `error` and SHALL carry `rpc.connect_rpc.error_code`." Input: `backup_journal` on a server with a memory journal. The server refuses the call with `failed_precondition`, and the client span `mu.v1.PortalService/BackupJournal` ends with no status and no error code (ver-1). The four scenarios hold, and each call that names a world passes it to its span. | review > requirement — "The client library makes a span for each call" |

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | aba6e064b58b16ab3f96858ed4278fd203174cb5 | 98eea13d77a515678852f97f071c823511f29f3cc8eb8c9750131398e0989836 | 312d3129a942 | approve-with-notes | 11 | 0 | 0 | 0 |  |
| 2 | plan | check | 9006f83394d78d095baa5b003a6f5adf299baf47 | 2abce5ea7b6f613ed71b8f7188d0c2d967c41d64de7bd793688fe50593562e11 | 98dea39080f5 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | pass | e24809c5ba41239a746a7ec686997ad6c8010922 | 2abce5ea7b6f613ed71b8f7188d0c2d967c41d64de7bd793688fe50593562e11 | 98dea39080f5 | changes-requested | 13 | 0 | 0 | 11 | two telemetry requirements and eleven fixes came after the plan pass |
| 4 | plan | check | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 171bab120beb4f55d5e504c2a0e318cf701af883c408b68e19054b9f06f9fa88 | 19fc2b64a72b | approve | 0 | 0 | 0 | 0 |  |
| 5 | implementation | pass | 1ebb7252f625a0069a8f90141740f672e73938d9 | 9b697da98d4eed24e42bcb1c7521f8639b773c4bb3d4bd11d89fb310f5187b33 | 19fc2b64a72b | changes-requested | 4 | 0 | 0 | 13 |  |
| 6 | implementation | retry | 9a9a9972fa2981769314537f3290480d4b87085e | 9b697da98d4eed24e42bcb1c7521f8639b773c4bb3d4bd11d89fb310f5187b33 | 19fc2b64a72b | changes-requested | 4 | 0 | 1 | 3 |  |
| 7 | implementation | retry | 952e54cdda10777104fea95a708b550c1d9bab8b | 9b697da98d4eed24e42bcb1c7521f8639b773c4bb3d4bd11d89fb310f5187b33 | 19fc2b64a72b | approve | 0 | 0 | 0 | 5 |  |
| 8 | implementation | pass | 72bafa75ba75a292d7e97b0c81f541103d0d8ee1 | 9b697da98d4eed24e42bcb1c7521f8639b773c4bb3d4bd11d89fb310f5187b33 | 19fc2b64a72b | changes-requested | 3 | 0 | 0 | 0 | The merge of main into the branch changed four reviewed files after round 7 approved, so the archive gate refused |
| 9 | implementation | pass | e1c14d1f9c7b09419c5d81793ff0554b3aa4c239 | dfc1146f46ddbb5429723cd8b038a276379218985f7e5d3f7e99c39a8f3e7619 | 448742a5e0e9 | changes-requested | 5 | 1 | 1 | 2 |  |

## Judge

judge: 9 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The sends of one world go in order | MET | crates/mu-client/src/sends.rs:96 — "let released = queue.front().cloned().filter(\|_\| idle);"; crates/mu-client/src/sends.rs:145 — ".map_or(0, \|queue\| queue.len().saturating_sub(1))"; crates/mu-client/src/sends.rs:225 — "assert_eq!((one.as_deref(), two), (Some("one"), None));"; crates/mu-client/src/sends.rs:264 — "assert_eq!((before, sends.waiting(A), sends.released(A)), (2, 0, None));" |  | 9 |
| A send has an identity | MET | crates/mu-client/src/sends.rs:109 — ".find(\|(_, queue)\| queue.front().is_some_and(\|send\| send.id == id))"; crates/mu-client/src/sends.rs:275 — "assert_ne!(first.id(), second.id());"; crates/mu-client/src/sends.rs:288 — "assert_eq!(sends.released(A), Some(&one));"; crates/mu-client/src/sends.rs:302 — "assert_eq!(sends.released(A), Some(&two));" |  | 9 |
| A refused send returns the sends behind it | MET | crates/mu-client/src/sends.rs:122 — "SendAnswer::Refused(_) => Answered::GiveBack(queue.drain(..).collect()),"; crates/mu-client/src/sends.rs:310 — "assert_eq!(given_back(refuse(&mut sends, A)), ["two", "three"]);"; crates/mu-client/src/sends.rs:320 — "assert_eq!(text_of(take(&mut sends, B)), "b2");" |  | 9 |
| A lost stream returns the sends that wait | MET | crates/mu-client/src/sends.rs:136 — ".map(\|(world, queue)\| (world.clone(), queue.drain(1..).collect()))"; crates/mu-tui/src/update.rs:2108 — "return_waiting(model, "the server started again");"; crates/mu-client/src/sends.rs:347 — "assert_eq!(lost, [(A.to_owned(), texts(&["two", "three"]))]);"; crates/mu-client/src/sends.rs:357 — "assert_eq!(given_back(refuse(&mut sends, A)), ["one"]);"; crates/mu-tui/tests/app.rs:1403 — "assert_eq!(app.input(), "two");" |  | 9 |
| A call has a time limit | MET | crates/mu-client/src/client.rs:105 — "Some(limit) => within(limit, call)"; crates/mu-client/src/limit.rs:10 — "pub const CALL_LIMIT: Duration = Duration::from_secs(30);"; crates/mu-client/src/limit.rs:39 — "Err("the server gave no answer in 30 s".to_owned())"; crates/mu-cli/tests/client_library.rs:91 — ""the server gave no answer in 200 ms".to_owned(),"; crates/mu-cli/tests/client_library.rs:105 — "SendAnswer::Refused(ClientError::NoAnswer { limit: SHORT_LIMIT })" |  | 9 |
| An error names its kind | MET | crates/mu-client/src/error.rs:72 — "match Refusal::from_name(name) {"; crates/mu-client/src/error.rs:228 — "assert_eq!(refusals, expected);"; crates/mu-client/src/error.rs:248 — "assert_eq!(error.to_string(), "not_found: no world alpha/zed");" |  | 9 |
| A refusal shows the message of the server | MET | crates/mu-client/src/error.rs:43 — "Self::Refused { message, .. } if !message.is_empty() => message.clone(),"; crates/mu-client/src/error.rs:254 — "assert_eq!(error.reason(), "alpha/aria is not connected");"; crates/mu-client/src/error.rs:262 — "assert_eq!(error.reason(), "not_found: ");"; crates/mu-client/src/error.rs:268 — "assert_eq!(error.reason(), "unavailable: connection refused");" |  | 9 |
| The configuration fetch tries again | MET | crates/mu-client/src/config.rs:101 — "let wait = backoff().nth(self.failures).unwrap_or(LONGEST_WAIT);"; crates/mu-client/src/config.rs:97 — "let report = !std::mem::replace(&mut self.reported, true);"; crates/mu-client/src/config.rs:188 — "want.extend([200, 400, 800, 1600, 3200, 5000, 5000].map(\|wait\| (false, Some(wait))));"; crates/mu-client/src/config.rs:249 — "assert_eq!(millis(follow.failed()), (false, Some(200)));"; crates/mu-client/src/config.rs:263 — "assert_eq!((during.report, after.report), (true, false));" |  | 9 |
| The event stream starts from a position | MET | crates/mu-client/src/events.rs:348 — "let from = self.last.checked_add(1).unwrap_or_else(\|\| {"; crates/mu-client/src/events.rs:373 — "if id.is_some() && self.journal == id && last_seq >= self.last {"; crates/mu-cli/tests/resume.rs:305 — "assert_eq!((first, seq), (ClientEvent::Resumed { last_seq: 5 }, 4));"; crates/mu-cli/tests/resume.rs:316 — "assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");"; crates/mu-cli/tests/resume.rs:338 — "assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");" |  | 9 |
| A lost stream names its cause | PARTIAL | crates/mu-client/src/events.rs:273 — "Ok(None) => return self.lost(LostCause::Ended),"; crates/mu-client/src/events.rs:274 — "Err(error) => return self.lost(LostCause::Failed(error.into())),"; crates/mu-cli/tests/resume.rs:357 — "matches!(lost, ClientEvent::Lost(LostCause::Failed(_))),"; crates/mu-cli/tests/resume.rs:370 — "assert_eq!(lost, ClientEvent::Lost(LostCause::Ended));"; crates/mu-cli/tests/resume.rs:456 — "assert_eq!(losses, 1, "{seen:?}");" | The sentence says "an open that fails SHALL give no second report". Input: after a loss, the server refuses `Subscribe` because its journal does not read. The refusal comes with HTTP 200 and an error before any `Hello`, so the client takes the open as good and reports one more `Lost` at each try (ver-2). The three scenarios hold, and their tests assert them. | 9 |
| A transport opens a stream of bytes | MET | crates/mu-client/src/client.rs:61 — "Http2Connection::lazy_with_connector(connector, authority.clone()).shared(1024);"; crates/mu-client/src/transport.rs:87 — "match tokio::net::UnixStream::connect(&path).await {"; crates/mu-client/src/transport.rs:158 — "crate::api_transport_contract!(Unix);"; crates/mu-client/src/transport/contract.rs:103 — "matches!(open, Ok(Err(_))),"; crates/mu-cli/tests/client_library.rs:122 — "assert_eq!((ids, opens.load(Ordering::SeqCst)), (vec!["alpha/aria"], 1));" |  | 9 |
| The client library names no network transport | MET | crates/mu-client/Cargo.toml:24 — "hyper-util = { workspace = true }"; crates/mu-cli/tests/workspace_boundary.rs:836 — "forbidden_crate("mu-client", "rustls")"; crates/mu-cli/tests/workspace_boundary.rs:642 — "assert_eq!(violations(support::repo_root()), vec![]);"; crates/mu-cli/tests/workspace_boundary.rs:1298 — "assert_eq!(linked, Vec::<&str>::new());"; crates/mu-cli/tests/workspace_boundary.rs:1308 — "assert!(links(&graph, "mu-client", "rustls"));" |  | 9 |
| The verbs take the client rules from the client library | MET | crates/mu-cli/src/client.rs:78 — "mu_client::within(wait, call)"; crates/mu-cli/src/client.rs:160 — ".client_config(Kind::Tui.name(), Os::current().name(), device.as_str())"; crates/mu-cli/tests/source_rules.rs:58 — "const TUI_PARTS: [&str; 3] = ["run", "system_ms", "layout_file"];"; crates/mu-cli/tests/source_rules.rs:447 — "assert_eq!(hits, Vec::<String>::new());"; crates/mu-cli/tests/source_rules.rs:715 — "[tui_hit(2, "mu_tui::timed")]" |  | 9 |
| The client library makes a span for each call | PARTIAL | crates/mu-client/src/client.rs:101 — "let span = call_span(method, world);"; crates/mu-client/src/client.rs:616 — "Ok(BackupStream(opened("BackupJournal", open).await?))"; crates/mu-client/src/telemetry.rs:69 — "span.record("rpc.connect_rpc.error_code", error.code_name());"; crates/mu-cli/tests/client_library.rs:245 — "assert_eq!(failure_of(&span), (true, Some("not_found".to_owned())));"; crates/mu-cli/tests/client_library.rs:297 — "assert_eq!((spans.is_empty(), leaks), (false, Vec::<&String>::new()));" | The sentence says "A call that fails SHALL have the status `error` and SHALL carry `rpc.connect_rpc.error_code`." Input: `backup_journal` on a server with a memory journal. The server refuses the call with `failed_precondition`, and the client span `mu.v1.PortalService/BackupJournal` ends with no status and no error code (ver-1). The four scenarios hold, and each call that names a world passes it to its span. | 9 |
| The client library reports the opens and the losses | MET | crates/mu-client/src/client.rs:738 — "let span = open_span(self.0.name());"; crates/mu-client/src/client.rs:744 — "span.record("otel.status_code", "ERROR");"; crates/mu-client/src/client.rs:111 — "no_answer(method);"; crates/mu-client/src/events.rs:299 — "crate::telemetry::stream_lost(match cause {"; crates/mu-cli/tests/client_library.rs:313 — "(Some("unix".to_owned()), &Status::Unset)"; crates/mu-cli/tests/client_library.rs:370 — "memory.sum("mu.client.stream.losses", ("mu.stream.end", "failed")),"; crates/mu-cli/tests/client_library.rs:403 — "memory.sum("mu.client.calls.no_answer", ("rpc.method", "ListWorlds"))," |  | 9 |
| A lost stream gives a notice with its cause | PARTIAL | crates/mu-tui/src/update.rs:2136 — "model.notice(Level::Error, &text);"; crates/mu-tui/src/update.rs:2130 — "if !model.lost {"; crates/mu-cli/tests/client.rs:209 — "loss_rows(rows) == 1"; crates/mu-tui/tests/update.rs:5133 — "assert_eq!((losses(&model).len(), loss_rows(&mut model)), (1, 1));" | The code holds for the whole sentence and for each scenario. The gap is one test. The scenario "The notice stays after the server starts again" says that "the outputs that show the stream `notices` still show the line". Its only test sends the first Reset of the model, which clears no pane, so the test passes with the replay of the kept notices removed (ver-1). The other five scenarios have a test that fails without the behavior. | 9 |
| The terminal client limits each call | MET | crates/mu-cli/src/client.rs:144 — "let (client, steps) = terminal_clients(&socket);"; crates/mu-client/src/client.rs:64 — "limit: Some(CALL_LIMIT),"; crates/mu-client/src/limit.rs:10 — "pub const CALL_LIMIT: Duration = Duration::from_secs(30);"; crates/mu-cli/src/client.rs:322 — "(Some(mu_client::CALL_LIMIT), None)"; crates/mu-client/src/limit.rs:39 — "Err("the server gave no answer in 30 s".to_owned())" |  | 9 |
| The sends to a world go in order | MET | crates/mu-tui/src/update.rs:1968 — "model.sends.add(&world, [text]).map(Effect::Send)"; crates/mu-tui/src/update.rs:2296 — "let back = match model.sends.answered(reply.send, &reply.answer) {"; crates/mu-client/src/sends.rs:109 — ".find(\|(_, queue)\| queue.front().is_some_and(\|send\| send.id == id))"; crates/mu-tui/tests/app.rs:1142 — "[("alpha/aria", "two")]"; crates/mu-tui/tests/app.rs:1165 — "[("alpha/aria", "next")]"; crates/mu-tui/tests/app.rs:1188 — "[("alpha/aria", "two")]"; crates/mu-tui/tests/app.rs:1218 — "[("beta/bryn", "one")]"; crates/mu-tui/tests/app.rs:1203 — "assert_eq!(app.sends().released("alpha/aria"), Some(&second));" |  | 9 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Two sends of one world | crates/mu-client/src/sends.rs: two_sends_of_one_world | covered | pass | 9 |
| Several texts in one add | crates/mu-client/src/sends.rs: several_texts_in_one_add | covered | pass | 9 |
| A send to another world | crates/mu-client/src/sends.rs: a_send_to_another_world_goes_at_once | covered | pass | 9 |
| The count of the sends that wait | crates/mu-client/src/sends.rs: the_count_of_the_sends_that_wait | covered | pass | 9 |
| Two sends with the same text | crates/mu-client/src/sends.rs: two_sends_with_the_same_text_differ | covered | pass | 9 |
| An answer for a send that waits | crates/mu-client/src/sends.rs: an_answer_for_a_send_that_waits_changes_nothing | covered | pass | 9 |
| A second answer for one send | crates/mu-client/src/sends.rs: a_second_answer_changes_nothing | covered | pass | 9 |
| A send that the server refuses | crates/mu-client/src/sends.rs: a_refused_send_gives_back_the_sends_behind_it | covered | pass | 9 |
| A refusal leaves another world | crates/mu-client/src/sends.rs: a_refusal_leaves_another_world | covered | pass | 9 |
| A send after a refusal | crates/mu-client/src/sends.rs: a_send_after_a_refusal_goes_at_once | covered | pass | 9 |
| The stream ends while sends wait | crates/mu-client/src/sends.rs: a_lost_stream_gives_back_the_sends_that_wait | covered | pass | 9 |
| A refusal after the stream ended | crates/mu-client/src/sends.rs: a_refusal_after_the_stream_ended | covered | pass | 9 |
| The stream ends with no send that waits | crates/mu-client/src/sends.rs: a_lost_stream_with_no_send_that_waits | covered | pass | 9 |
| A call that never ends | crates/mu-client/src/limit.rs: a_call_that_never_ends_gets_no_answer | covered | pass | 9 |
| An answer near the limit | crates/mu-client/src/limit.rs: an_answer_near_the_limit | covered | pass | 9 |
| Several calls under one limit | crates/mu-client/src/limit.rs: several_calls_under_one_limit | covered | pass | 9 |
| A relay that forwards no byte | crates/mu-cli/tests/client_library.rs: a_call_through_a_stalled_relay_gets_no_answer | covered | pass | 9 |
| The text of a limit | crates/mu-client/src/error.rs: the_text_of_no_answer_names_the_limit | covered | pass | 9 |
| A send with no answer | crates/mu-cli/tests/client_library.rs: a_send_through_a_stalled_relay_is_refused | covered | pass | 9 |
| A code of a refusal | crates/mu-client/src/error.rs: each_refusal_code_is_a_refusal | covered | pass | 9 |
| A code of a failed call | crates/mu-client/src/error.rs: each_other_code_is_a_failed_call | covered | pass | 9 |
| The text of an error | crates/mu-client/src/error.rs: the_text_of_an_error_is_code_and_message | covered | pass | 9 |
| A refusal with a message | crates/mu-client/src/error.rs: a_refusal_with_a_message_shows_the_message | covered | pass | 9 |
| A refusal with no message | crates/mu-client/src/error.rs: a_refusal_with_no_message_shows_the_whole_text | covered | pass | 9 |
| A failed call | crates/mu-client/src/error.rs: a_failed_call_shows_the_whole_text | covered | pass | 9 |
| A new hash asks for a fetch | crates/mu-client/src/config.rs: a_new_hash_asks_for_a_fetch | covered | pass | 9 |
| Each failure waits longer | crates/mu-client/src/config.rs: each_failure_waits_longer | covered | pass | 9 |
| An apply starts the waits again | crates/mu-client/src/config.rs: an_apply_starts_the_waits_again | covered | pass | 9 |
| A failure of an applied hash | crates/mu-client/src/config.rs: a_failure_of_an_applied_hash_changes_nothing | covered | pass | 9 |
| The hash goes back to the applied one | crates/mu-client/src/config.rs: a_hash_back_to_the_applied_one_stops_the_fetch | covered | pass | 9 |
| A reply of an older hash | crates/mu-client/src/config.rs: a_reply_of_an_older_hash_is_not_applied | covered | pass | 9 |
| One wait at a time | crates/mu-client/src/config.rs: one_wait_at_a_time | covered | pass | 9 |
| A failure during a wait does not count | crates/mu-client/src/config.rs: a_failure_during_a_wait_does_not_count | covered | pass | 9 |
| A failure during a wait after an apply | crates/mu-client/src/config.rs: a_failure_during_a_wait_after_an_apply_is_reported_once | covered | pass | 9 |
| A position in the journal of the server | crates/mu-cli/tests/resume.rs: a_stream_from_a_position_resumes | covered | pass | 9 |
| A position of another journal | crates/mu-cli/tests/resume.rs: a_position_of_another_journal_starts_again | covered | pass | 9 |
| A position past the end of the journal | crates/mu-cli/tests/resume.rs: a_position_past_the_end_starts_again | covered | pass | 9 |
| A position at the largest number | crates/mu-cli/tests/resume.rs: a_position_at_the_largest_number_starts_again | covered | pass | 9 |
| No position | crates/mu-cli/tests/resume.rs: a_stream_with_no_position_starts_from_the_first_event | covered | pass | 9 |
| The connection is cut | crates/mu-cli/tests/resume.rs: a_cut_connection_names_an_error | covered | pass | 9 |
| The server ends the stream | crates/mu-cli/tests/resume.rs: a_clean_end_names_no_error | covered | pass | 9 |
| The server stays away | crates/mu-cli/tests/resume.rs: a_server_that_stays_away_reports_one_loss | covered | pass | 9 |
| Bytes in both directions | crates/mu-client/src/transport/contract.rs: bytes_arrive_in_order | covered | pass | 9 |
| Nothing listens | crates/mu-client/src/transport/contract.rs: nothing_listens_fails | covered | pass | 9 |
| An open after a close | crates/mu-client/src/transport/contract.rs: opens_again_after_a_close | covered | pass | 9 |
| Two streams of one transport | crates/mu-client/src/transport/contract.rs: two_streams_stay_apart | covered | pass | 9 |
| A socket path with no file | crates/mu-client/src/transport.rs: a_socket_path_with_no_file_fails | covered | pass | 9 |
| The text of a failed connect | crates/mu-client/src/client.rs: a_failed_connect_names_the_socket_path | covered | pass | 9 |
| A client over a transport of the caller | crates/mu-cli/tests/client_library.rs: a_client_over_a_transport_of_the_caller | covered | pass | 9 |
| A TLS library in the client library | crates/mu-cli/tests/workspace_boundary.rs: client_to_rustls_fails | covered | pass | 9 |
| The workspace as it is | crates/mu-cli/tests/workspace_boundary.rs: real_workspace_has_no_violation | covered | pass | 9 |
| A TLS library through another crate | crates/mu-cli/tests/workspace_boundary.rs: tls_through_another_crate_is_a_link | covered | pass | 9 |
| The client library links no transport library | crates/mu-cli/tests/workspace_boundary.rs: mu_client_links_no_network_transport | covered | pass | 9 |
| A client rule from the terminal client | crates/mu-cli/tests/source_rules.rs: a_client_rule_from_mu_tui_is_reported | covered | pass | 9 |
| A client rule in a group of imports | crates/mu-cli/tests/source_rules.rs: a_grouped_use_of_a_client_rule_is_reported | covered | pass | 9 |
| An import of each name | crates/mu-cli/tests/source_rules.rs: a_glob_of_mu_tui_is_reported | covered | pass | 9 |
| Another name for the terminal client | crates/mu-cli/tests/source_rules.rs: a_rename_of_mu_tui_is_reported | covered | pass | 9 |
| Another name inside a group | crates/mu-cli/tests/source_rules.rs: a_self_rename_in_a_group_is_reported | covered | pass | 9 |
| A part that the verbs can name | crates/mu-cli/tests/source_rules.rs: the_allowed_parts_of_mu_tui_pass | covered | pass | 9 |
| The source as it is | crates/mu-cli/tests/source_rules.rs: source_of_mu_cli_keeps_its_rules | covered | pass | 9 |
| The span of a send | crates/mu-cli/tests/client_library.rs: a_send_makes_a_client_span | covered | pass | 9 |
| The span of a refused call | crates/mu-cli/tests/client_library.rs: a_refused_call_marks_its_span | covered | pass | 9 |
| The span of a call with no answer | crates/mu-cli/tests/client_library.rs: a_call_with_no_answer_marks_its_span | covered | pass | 9 |
| No text in a field | crates/mu-cli/tests/client_library.rs: a_span_holds_no_text | covered | pass | 9 |
| The span of an open | crates/mu-cli/tests/client_library.rs: an_open_makes_a_span | covered | pass | 9 |
| The span of a failed open | crates/mu-cli/tests/client_library.rs: a_failed_open_marks_its_span | covered | pass | 9 |
| The count of a lost stream | crates/mu-cli/tests/client_library.rs: a_lost_stream_is_counted | covered | pass | 9 |
| The count of a stream that the server ends | crates/mu-cli/tests/client_library.rs: a_clean_end_is_counted | covered | pass | 9 |
| The count of a call with no answer | crates/mu-cli/tests/client_library.rs: a_call_with_no_answer_is_counted | covered | pass | 9 |
| A lost stream through a relay | crates/mu-cli/tests/client.rs: lost_stream_resumes_through_relay | covered | pass | 9 |
| The cause of an end with no error | crates/mu-tui/tests/update.rs: a_clean_end_names_the_closed_stream | covered | pass | 9 |
| The cause of an error | crates/mu-tui/tests/update.rs: an_error_of_the_stream_names_its_text | covered | pass | 9 |
| A second loss before the stream is back | crates/mu-tui/tests/update.rs: a_second_loss_adds_no_notice | covered | pass | 9 |
| A loss after a resume | crates/mu-tui/tests/update.rs: a_loss_after_a_resume_adds_a_notice | covered | pass | 9 |
| The notice stays after the server starts again | crates/mu-tui/tests/update.rs: the_notice_of_a_loss_stays_after_a_reset | partial | pass | 9 |
| The limit of the terminal client | crates/mu-cli/src/client.rs: the_terminal_client_has_the_default_limit | covered | pass | 9 |
| Two sends of Enter | crates/mu-tui/tests/app.rs: sends_to_a_world_go_one_at_a_time | covered | pass | 9 |
| A send while lines wait | crates/mu-tui/tests/app.rs: send_goes_after_the_lines_that_wait | covered | pass | 9 |
| A send of each line while a send waits | crates/mu-tui/tests/app.rs: lines_go_after_a_send_with_the_same_text | covered | pass | 9 |
| A send to another world | crates/mu-tui/tests/app.rs: send_to_another_world_does_not_wait | covered | pass | 9 |
| An answer names its send | crates/mu-tui/tests/app.rs: an_answer_names_its_send | covered | pass | 9 |

### Not run

None.

## Verification runs

- exit 0: `cargo tree -p mu-client --locked -i hyper-util`
- exit 0: `cargo nextest run -p mu-client --locked && cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(transport)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_client_over_a_transport_of_the_caller)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=client_to_rustls_fails) | test(=real_workspace_has_no_violation) | test(=tls_through_another_crate_is_a_link) | test(=mu_client_links_no_network_transport)'`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-client -p mu-tui --locked -E 'test(code) | test(refusal) | test(failed_call) | test(control) | test(no_answer)'`
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(limit)' && cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_through_a_stalled_relay_gets_no_answer)'`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(events::)' && cargo nextest run -p mu-cli --test resume --locked -E 'test(position)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(loss) | test(closed_stream) | test(error_of_the_stream)' && cargo nextest run -p mu-cli --test client --locked -E 'test(=lost_stream_resumes_through_relay)' && mise run lint:changes`
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(sends::)' && cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_send_through_a_stalled_relay_is_refused)'`
- exit 0: `cargo nextest run -p mu-tui --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-client --locked -E 'test(config::)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(hash) | test(fetch) | test(config)'`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(open) | test(counted) | test(metrics_target)'`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::two_sends_of_one_world$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::several_texts_in_one_add$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_send_to_another_world_goes_at_once$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::the_count_of_the_sends_that_wait$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::two_sends_with_the_same_text_differ$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::an_answer_for_a_send_that_waits_changes_nothing$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_second_answer_changes_nothing$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_refused_send_gives_back_the_sends_behind_it$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_refusal_leaves_another_world$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_send_after_a_refusal_goes_at_once$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_lost_stream_gives_back_the_sends_that_wait$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_refusal_after_the_stream_ended$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_lost_stream_with_no_send_that_waits$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_call_that_never_ends_gets_no_answer$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::an_answer_near_the_limit$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::several_calls_under_one_limit$/)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_through_a_stalled_relay_gets_no_answer)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::the_text_of_no_answer_names_the_limit$/)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_send_through_a_stalled_relay_is_refused)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::each_refusal_code_is_a_refusal$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::each_other_code_is_a_failed_call$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::the_text_of_an_error_is_code_and_message$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_refusal_with_a_message_shows_the_message$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_refusal_with_no_message_shows_the_whole_text$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_failed_call_shows_the_whole_text$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_new_hash_asks_for_a_fetch$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::each_failure_waits_longer$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::an_apply_starts_the_waits_again$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_failure_of_an_applied_hash_changes_nothing$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_hash_back_to_the_applied_one_stops_the_fetch$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_reply_of_an_older_hash_is_not_applied$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::one_wait_at_a_time$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_failure_during_a_wait_does_not_count$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_failure_during_a_wait_after_an_apply_is_reported_once$/)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_stream_from_a_position_resumes)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_of_another_journal_starts_again)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_past_the_end_starts_again)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_position_at_the_largest_number_starts_again)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_stream_with_no_position_starts_from_the_first_event)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_cut_connection_names_an_error)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_clean_end_names_no_error)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=a_server_that_stays_away_reports_one_loss)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::bytes_arrive_in_order$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::nothing_listens_fails$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::opens_again_after_a_close$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::two_streams_stay_apart$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_socket_path_with_no_file_fails$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/::a_failed_connect_names_the_socket_path$/)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_client_over_a_transport_of_the_caller)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=client_to_rustls_fails)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=real_workspace_has_no_violation)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=tls_through_another_crate_is_a_link)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=mu_client_links_no_network_transport)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_client_rule_from_mu_tui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_grouped_use_of_a_client_rule_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_glob_of_mu_tui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_rename_of_mu_tui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_self_rename_in_a_group_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_allowed_parts_of_mu_tui_pass)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=source_of_mu_cli_keeps_its_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_send_makes_a_client_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_call_marks_its_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_with_no_answer_marks_its_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_span_holds_no_text)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_open_makes_a_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_failed_open_marks_its_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_lost_stream_is_counted)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_clean_end_is_counted)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_with_no_answer_is_counted)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=lost_stream_resumes_through_relay)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_clean_end_names_the_closed_stream)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_error_of_the_stream_names_its_text)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_second_loss_adds_no_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_loss_after_a_resume_adds_a_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_notice_of_a_loss_stays_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/::the_terminal_client_has_the_default_limit$/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=sends_to_a_world_go_one_at_a_time)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=send_goes_after_the_lines_that_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_go_after_a_send_with_the_same_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=send_to_another_world_does_not_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_answer_names_its_send)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_added_world_marks_its_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_edit_of_a_layout_with_a_world_marks_its_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_edit_of_a_layout_with_no_world_has_no_world_in_its_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_layout_entry_of_a_world_marks_its_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_layout_entry_of_a_game_has_no_world_in_its_span)'`
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_renamed_world_marks_its_span_with_the_old_id)'`

## Dropped

None.

## Lens notes

- verify: Task 5.1 is done and names the unit test a_send_with_no_answer_is_refused. No file of crates/ holds a test with that name. The scenario A send with no answer keeps its proof: a_send_through_a_stalled_relay_is_refused asserts the refusal with NoAnswer of 200 ms through PortalClient::send.
- verify: unlisted-edge: the text of NoAnswer cuts a limit to whole milliseconds, so a limit under 1 ms reads `0 ms`. No caller in the repository sets such a limit on a PortalClient.
- verify: The open of BackupJournal has no limit of mu-client, as D5 says for the open of a stream. The part Not covered names only the event stream and the watch. The one caller, journal_verb.rs, bounds the open with the wait of the server.
- verify: Rows R-33, R-34 and R-35: at head the branch of ClientEvent::Lost calls model.notice, which takes the world in focus as the owner, and loss_rows of crates/mu-tui/tests/update.rs dismisses the alert bar before it counts. The batch of the requirement A lost stream gives a notice with its cause holds the grade.
- verify: tasks.md holds no read check, and apply.json lists each of the 22 tasks as done.
- verify: unlisted-edge: a call of a client with no limit inside `mu_client::within` of the caller, as the verbs use it, ends with NoAnswer and leaves its span with no status and the sum `mu.client.calls.no_answer` at 0. The call has no time limit of its own, so the requirement text does not clearly cover it.
- verify: The scenarios of the boundary check, the link check and the source rule name the check itself as their subject. So the tests of `links` and of the scan of `mu_tui` are graded as tests of the required gate, not as tests of a test helper.
- verify: The rows R-33, R-34 and R-35 belong to a requirement of another batch, so this batch did not grade them.
- verify: R-33 is fixed at head: the branch of ClientEvent::Lost calls model.notice, whose owner is the world in focus, so an output of that world shows the line.
- verify: R-34 as claimed is fixed: loss_rows dismisses the alert bar before it counts the rows of main. ver-1 is a different gap in the same test.
- verify: The code of the Reset branch is correct by reading: it clears the panes of the worlds, and then replay_notices adds each kept notice again. Only the test of that path for the loss is missing.
- verify: notice_shows_once_after_a_reset_that_follows_the_first_world_event in crates/mu-tui/tests/app.rs fails without replay_notices, but for another notice, the failed list of the worlds.
- verify: The three steps before the screen opens run on a client with no limit, under connect_wait, as D5 states. Each call of mu_tui::run uses the client with the default limit.
- verify: unlisted-edge: a Reset adds the line of the loss before the replay of the journal, so a replay longer than the pane puts the line above the visible rows, as for each other kept notice.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["proposal.md","What Changes"],"A crate is the unit of a layer. The table `ALLOWED_EDGES` holds each edge between two crates."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | D1 says ALLOWED_EDGES and real_workspace_has_no_violation enforce that a layer does not call the layer above it, and that a crate is the unit of a layer. But the transport layer and the connection layer are both in mu-client. No crate edge separates them, so the named test still passes if transport code calls the connection layer. |
| R-2 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["proposal.md","What Changes"],"A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The proposal's rule says that the connection layer gives a type of its own for each identity. D8 applies it only to the journal id. The store hash and the server instance id stay strings in ClientEvent, and ConfigFollow compares them. D11 removes only the send entry from the identity row of Seams, and no decision records why. #570 then builds its binding types on these string identities. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The client library names no network transport"],"The crate `mu-client` SHALL depend on no crate of a network transport, such as a TLS library, a tailnet library or iroh."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The requirement bars any network transport crate from mu-client, but ALLOWED_CRATES checks declared dependencies only. The client-tls feature of connectrpc brings rustls into mu-client and the check still passes. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I7: The event stream gives no event with a number at or below the last one."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The test named for I7 cannot fail without the guard. The resume asks the server for events from the next number, so resume_after_cut_connection never passes an event at or below the last one. As written, I7 is also false across a Reset, which sets the last number to 0. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The configuration fetch tries again"],"The first wait SHALL be 100 milliseconds, and each next wait SHALL be twice the wait before it."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? blocker 0.61 | No test fixes the wait that follows a failure during a running wait. config_failed, which D7 moves, counts that failure, so the wait after 100 ms is 400 ms. The requirement says it is twice the wait before it, which is 200 ms. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Scenario: A send with no answer"],"the answer of the send is a refusal, and its cause is the error of the limit"] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The test that covers the scenario A send with no answer is a_send_with_no_answer_is_refused, a unit test of a queue that does no IO. It cannot prove that PortalClient::send turns a stalled call into a refusal with NoAnswer. The test that proves this today, send_with_no_answer_is_refused, is removed together with reply_of. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"The source of `mu-cli` SHALL name only these parts of `mu-tui`: the run of the terminal client, its clock and the writer of a layout file."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The planned tests of the mu_tui allowlist pass only a plain path. Three imports are the edges a token scan misses: the group use mu_tui::{run, timed}, the glob use mu_tui::*, and the rename use mu_tui as tui. The existing scan reads a brace group as a separate stream. |
| R-8 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: The transport is a trait that opens a stream of bytes"],"The stream is a boxed value that reads and writes as the Tokio traits state."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | D2 adds a second trait named Transport that opens a boxed byte stream, beside mu-core's Transport and ByteStream, with no mention of the clash or why the boxed stream type is not shared. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"#291 is first in the plan. A comment on #294 says that its sub-model `session` waits."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? should-fix 0.81 | The mitigation of the #294 risk rests on a comment on #294, but no task in tasks.md posts that comment or names #294. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I6: At most one wait of the configuration retry runs. Enforced: `crates/mu-client/src/config.rs` (new). Test: `one_wait_at_a_time`."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | I6 must hold over any order of hashes, fetch replies, failures and wait ends, but one_wait_at_a_time checks only one order. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The error is an enum with three kinds"],"The text of `NoAnswer` is `the server gave no answer in <n> s`, which is the text of `within` today."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? should-fix 0.83 | The text of NoAnswer prints whole seconds, so the 200 ms limit of the relay scenario reads 'the server gave no answer in 0 s'. No scenario and no entry of Not covered names a limit under 1 s. |
| R-12 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The messages of a reply stay the types of `mu-proto`."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | No requirement carries this item of What Changes. It states what stays the same and asks for no behaviour. The non-goal of design.md records it, but no delta spec does. |
| R-13 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A new decision page, \\"Client layers\\", holds the table and the rules above."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | severity? should-fix 0.71 | No requirement carries the decision page Client layers. D11 and task 2.4 build it, but the layer rules that the goal asks to spec are only in that page and in D1, not in a delta spec. |
| R-14 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Reuse"],"The tests of the spans and the counts follow the test subscriber of `crates/mu-cli/tests/telemetry_engine.rs`."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | D12 and task 8.1 read the spans of mu-client with the test subscriber of telemetry_engine.rs. That subscriber's span layer takes only the targets mu_core, mu_server and mu_cli, and a test there asserts that a span of the target mu_client makes no span. So the span scenarios cannot hold under the cited subscriber, and no task changes the filter. |
| R-15 | 3 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The client applies the time limit"],"`crates/mu-cli/src/client.rs` and `crates/mu-cli/src/reached.rs` do that with `connect_wait`, on a client with no limit of its own."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | D5 says that client.rs of mu-cli uses a client with no limit of its own. At head, client.rs passes that same client to mu_tui::run, and run.rs of mu-tui loses its own limit in this change. As planned, the calls and sends of the terminal client then have no limit, and no test of the terminal client through mu-cli asserts the 30 s text. |
| R-16 | 3 | 5 | should-fix | in-change | wrong-behaviour | ["dependency",["connectrpc@0.10.0","src/client/http2.rs"],108] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | scope? deviates-design 0.66 | D2 replaces lazy_unix with lazy_with_connector as if no behaviour changes. But the connector of lazy_unix wraps a failed connect in a ConnectError that names the socket path. An open that gives a plain IO error becomes 'h2 connect failed: <error>', so the text of a failed connect changes. The proposal says that each other text stays the same. |
| R-17 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The configuration fetch tries again"],"It SHALL report only the first failure since the last apply."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | With the new rule a failure during a wait is not counted, so after an apply while a wait runs the count stays 0 and two failures of the next hash are each reported. No planned test feeds that order. |
| R-18 | 3 | 5 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: A call has a time limit"],"The text of the error SHALL give the limit in seconds, or in milliseconds for a limit that is not whole seconds."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | The text of NoAnswer is tested at 30 s and 200 ms only. A test of whole seconds that checks as_secs() == 0 passes both and prints 1 s for a limit of 1500 ms. |
| R-19 | 3 | 5 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-client/src/lib.rs",715] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | A position is now a number from the caller. The resume asks for last + 1, which overflows for a position at u64::MAX: a panic in a debug build, a request from 0 in a release build. No test gives that position. |
| R-20 | 3 | 5 | should-fix | in-change | false-test | ["artifact",["tasks.md","5. The queue of the sends"],"Add the property tests `one_send_of_a_world_is_released`, `each_send_ends_one_time`, `sends_of_a_world_keep_their_order` and `identities_do_not_repeat` of I1 to I4."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | Task 5.1 names the property tests of I1 to I4 but not the calls that they run. If the generator holds no lost(), no second answer and no answer for a send that waits, I2 and I1 hold trivially. |
| R-21 | 3 | 5 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I7: Since the last reset, the event stream gives no event with a number at or below the last one."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | I7 is a monotonic claim over any order of numbers and resets, and its planned test gives three fixed numbers. |
| R-22 | 3 | 5 | suggestion | in-change |  | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"The source of `mu-cli` SHALL name only these parts of `mu-tui`"] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | severity? should-fix 0.81 | The source rule plans tests for use mu_tui as tui, but a rename through a group, use mu_tui::{self as tui}, names the whole crate under another name and no test or Not covered entry names it. |
| R-23 | 3 | 5 | suggestion | in-change |  | ["path","crates/mu-cli/tests/workspace_boundary.rs",1161] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | severity? should-fix 0.80 | The link test reads the resolve of the whole workspace, whose features are the union of every member. If another member turns on server-tls of connectrpc in its own manifest, the test reports that mu-client links rustls. |
| R-24 | 3 | 5 | suggestion | in-change |  | ["artifact",["specs/client-connection/spec.md","Requirement: The client library reports the opens and the losses"],"with `mu.stream.end` equal to `ended` or `failed`."] | resolved | resolved in round 5 from fixed 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | severity? should-fix 0.66 | The sum mu.client.stream.losses has the value ended for a clean end, but no scenario and no planned test count a clean end, so a cause that always writes failed passes. |
| R-25 | 5 | 6 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/client.rs",312] | resolved | resolved in round 6 from fixed 79fc9471ef239e76315226b997eb4303151e48f5 | 5 |  | severity? should-fix 0.93 | The AddWorld call names a world in its request field world (`<game>/<character>`), but PortalClient::add_world passes None to the call function, so its client span carries no mu.world. The server span of the same call records mu.world, so this also departs from D12 (the client span has the attributes of the server span). |
| R-26 | 5 | 6 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/client.rs",566] | resolved | resolved in round 6 from fixed 79fc9471ef239e76315226b997eb4303151e48f5 | 5 |  | severity? should-fix 0.86 | EditLayoutRequest can name a world, in its field world (a world id, or empty for none). PortalClient::edit_layout passes None to the call function, so an EditLayout call with a world gives a span with no mu.world. The server does not record it either, so the code matches the server but does not meet the requirement sentence. |
| R-27 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1202] | resolved | resolved in round 6 from fixed 36f02b00cdd34071b6b2af00ed572fef7601ed3b | 5 |  | severity? should-fix 0.63 | The last assertion of an_answer_names_its_send cannot fail for its scenario. After the first answer, only the second send is in the queue and nothing waits behind it. A queue that took the duplicate answer as the answer of the second send, by world or by text and not by SendId, also gives no effect. So the assertion passes with the id check of Sends::answered removed. Only the unit test a_second_answer_changes_nothing of sends.rs, which asserts the released send after a duplicate answer, proves the rule. |
| R-28 | 5 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client library makes a span for each call"] | resolved | resolved in round 7 from fixed 2794bd708eb8c4df5cb84f4d6fb36352a080f229 | 6 |  |  | the requirement 'The client library makes a span for each call' is PARTIAL: The sentence says "A call that names a world SHALL carry `mu.world`." A call of PortalClient::add_world with the request field world set to alpha/aria gives a span named mu.v1.PortalService/AddWorld with no mu.world, because client.rs:312 passes None (ver-1). The same holds for edit_layout with a world (ver-2). The four scenarios hold and their tests assert them. |
| R-29 | 6 | 7 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/client.rs",552] | resolved | resolved in round 7 from fixed 2794bd708eb8c4df5cb84f4d6fb36352a080f229 | 6 |  | severity? should-fix 0.69 | UseLayoutRequest.key can name a world: the proto says it is a world id or the name of a game. The terminal client sends it from Choice::Entry. PortalClient::use_layout always passes None, so a call of use_layout("laptop", "default", Some("alpha/aria")) gives a UseLayout span with no mu.world. The sentence says a call that names a world SHALL carry mu.world. This is the same fault as R-26, at another call. |
| R-30 | 6 | 7 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/client.rs",529] | resolved | resolved in round 7 from fixed 2794bd708eb8c4df5cb84f4d6fb36352a080f229 | 6 |  | severity? should-fix 0.67 | SaveLayoutRequest.key can name a world: the proto says it is a world id or the name of a game. The terminal client sends it when a save also sets the entry of a world. PortalClient::save_layout always passes None, so save_layout with the key alpha/aria gives a SaveLayout span with no mu.world, which the requirement sentence forbids. |
| R-31 | 6 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run -p mu-tui -p mu-cli --locked"] | resolved | resolved in round 7 from fixed cbee60c96f55a3861c0e1bf631e323c6ed120a06 | 6 |  |  | a verification run failed and matches no matrix row: exit 100 |
| R-32 | 6 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run -p mu-tui --locked && cargo nextest run -p mu-cli --test client --locked"] | resolved | resolved in round 7 from fixed cbee60c96f55a3861c0e1bf631e323c6ed120a06 | 6 |  |  | a verification run failed and matches no matrix row: exit 100 |
| R-33 | 8 | 9 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/update.rs",2136] | resolved | resolved in round 9 from fixed c6495fc6c4509419016cf43423ed8a9becc603c5 | 8 |  | severity? should-fix 0.80 | The notice of a loss goes to the owner `Client`, also while a world has the focus. Its line then goes into the pane `main` of no world, and the screen draws only the panes of the world in focus. So with the layout `default` and `alpha/aria` in focus, no output shows the line. Only the alert bar shows it. After Esc, or after a second loss replaces the alert, the cause of the first loss is nowhere on the screen. The answer in clarify.md says that the line stays in the notices. The specs of the client say that a notice is a line for the world in focus, and that the outputs still show an error after Esc. |
| R-34 | 8 | 9 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",5129] | resolved | resolved in round 9 from fixed c6495fc6c4509419016cf43423ed8a9becc603c5 | 8 |  |  | `the_notice_of_a_loss_stays_after_a_reset` counts the rows of `main` that hold the loss, and expects 1. That one row is the alert bar, which a Reset does not remove and which covers the top row of `main`. The lines of a pane start at its bottom, so a line of the loss in the output would be a second row. The test passes while no output holds the line after the Reset. Its other value reads the list of kept notices in the model, which is not what a person sees. |
| R-35 | 8 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A lost stream gives a notice with its cause"] | fixed | 27884cace285f2f16c9a5f89e48cd01c702bf1fb | 9 |  |  | the requirement 'A lost stream gives a notice with its cause' is PARTIAL: The sentence says "the client SHALL add one notice of the level error", and a scenario says "the notices still hold the line of the loss". Input: the layout `default`, `alpha/aria` in focus, and the event stream ends. The line goes into the pane of no world, so no output on the screen holds it. After Esc, or after the next loss, the cause is gone from the screen (ver-1). The text, the level, the cause and the rule of one notice for each loss hold. |
| R-36 | 9 | 9 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/client.rs",616] | fixed | a81743bc30b84f169859b231fef692e19b76b049 | 9 |  | severity? should-fix 0.82 | A streaming call that the server refuses gives a client span with no status and no error code. The server of connectrpc answers a refused streaming call with HTTP 200 and puts the error in the end of the stream. So the open succeeds, `opened` sees no error, and the span ends as a success. The error comes only at the first `next`. An input is `backup_journal` on a server with a memory journal: the server refuses it with `failed_precondition`, its own span has the status ERROR, and the client span `mu.v1.PortalService/BackupJournal` has neither the status `error` nor `rpc.connect_rpc.error_code`. D12 ends only the spans of `Subscribe` and `WatchConfig` at the open, and it says that the client span has the attributes of the server span. |
| R-37 | 9 | 9 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/events.rs",274] | fixed | a81743bc30b84f169859b231fef692e19b76b049 | 9 |  | severity? should-fix 0.80 | An open of the event stream that the server refuses gives one more `Lost` at each try. The refusal of `Subscribe` comes with HTTP 200 and an error at the end of the stream, before any `Hello`. So `Resume::open` keeps the stream as open, and the first read gives `Lost(Failed)` and counts one more loss. An input is a server whose journal file does not read: the live stream ends with `unavailable`, which is the first loss. Each later `Subscribe` then fails in `Subscription::open`, and the client reports a second loss, a third one and so on. The test `a_server_that_stays_away_reports_one_loss` covers only an open that finds no listener. |
| R-38 | 9 | 9 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client_library.rs",217] | fixed | a81743bc30b84f169859b231fef692e19b76b049 | 9 |  |  | `a_send_makes_a_client_span` sends to `alpha/aria` directly after the server wrote its serving line, and asserts that the server took the send. The send needs the session of `alpha/aria` as connected, a state that the session task of the server holds. The serving line proves only that the socket is bound: the server writes it before it starts the portal and the connect of the worlds. The order that fails with correct code: the server writes the line, the API serves, the session handles the `Send` while its connect still runs, and it answers `NotConnected`. The answer is then `Refused`, and the assertion of `Taken` fails. |
| R-39 | 9 | 9 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",5131] | fixed | 27884cace285f2f16c9a5f89e48cd01c702bf1fb | 9 |  | repeat? R-34 0.53 | `the_notice_of_a_loss_stays_after_a_reset` never reaches the code that brings the line back after a Reset. Its model got no Reset and no event before the loss, so `model.journal` is still `JournalLines::None`. The one Reset of the test then skips the branch that clears the panes and calls `replay_notices`. The line of the loss stays in `main` because nothing cleared it. With `replay_notices` removed from that branch, the test still passes, but a real client loses the line: its stream always starts with a Reset, so the Reset after a loss clears the panes. The fault of R-34, a count of the alert bar, is gone. This is another gap in the same test. |
| R-40 | 9 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A lost stream names its cause"] | fixed | a81743bc30b84f169859b231fef692e19b76b049 | 9 |  |  | the requirement 'A lost stream names its cause' is PARTIAL: The sentence says "an open that fails SHALL give no second report". Input: after a loss, the server refuses `Subscribe` because its journal does not read. The refusal comes with HTTP 200 and an error before any `Hello`, so the client takes the open as good and reports one more `Lost` at each try (ver-2). The three scenarios hold, and their tests assert them. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261215-122527.062.yaml | af3404e1b362d887b62d0ecbe5277e708342547c | sha256:6492022dd7148428aaa7c4e8b1f9f63b64f112571fafd1bd3b1ea43b339c9913 |
| Cargo.lock | 5925469f51de7857eccb84c5b10371fbb00389d8 | sha256:e2b7fa3ccc8deccf7cae53b48201fbd74d253b42ea49017c20c78b94c1a82352 |
| Cargo.toml | 7e1f101222c137120acf24cd6e4ee2074ec99566 | sha256:0b57c20a8e6076b390fa5c79905db02220e0660cef65c5e6e7829ba6fa8b28f3 |
| architecture/target.c4 | 9155a83add3b97cd303bf4fb383f8b9a5fe7583a | sha256:c1267c84d634dfbab2742cb28411d916205e0a331328acbdefb2ba9db6adc712 |
| crates/mu-cli/src/client.rs | 319e097a2be26958312860ccae70d77ba4afc955 | sha256:6b39a771fd5b27b3c8cc5c21944dffe7b1ea99bec05bd1b81457f64ba568ce0d |
| crates/mu-cli/src/journal_verb.rs | c64f3d693c55e1a5bb22907390168f4e678f1537 | sha256:5727952d7283378687613ca9dcf05050b3c2ab13e4ae3f8c8eab37e3c2f5414d |
| crates/mu-cli/src/reached.rs | 5fbef5291fa3440172753346b1ea1e3f5b240e33 | sha256:440cd97729acffa8845403443ef548b7f00ce06b5722435c98951a0a94ccc689 |
| crates/mu-cli/src/remote.rs | 56fb513c116cebb4e85f3c7c53e145d7981f49d4 | sha256:83fe17846777d35261051a22f24e493606ed446e685e0aa4eee65681a3154060 |
| crates/mu-cli/src/server_control.rs | 6b4bfc47f36b9cbbcad918d98ae254640ee729bf | sha256:d3924613be13ed7769da59ae84566f7159481bf8374b3647546112a2206babd0 |
| crates/mu-cli/src/telemetry/pipeline.rs | 3f67d84e2c06c423614e0da21fcaa3109d2609bb | sha256:9a16e62fd85cead67b10adf2e5b017d724e87fd04605d222797049c8fb91b9e6 |
| crates/mu-cli/tests/client.rs | 790c2b01c284cb652906a1cfd89df5fd981731a2 | sha256:15c8b53043dcb69f54c4c740c49e1b1dd4d66a6504937830d3cba6935aaad8fb |
| crates/mu-cli/tests/client_library.rs | f3d9033ad21a65ed6ff7db234e2fd00e1a2849f3 | sha256:401d55ea90a06776a27bade31cceb9dddee30dbe14796f285274d1fd32aaa50a |
| crates/mu-cli/tests/connection.rs | 4162af1c65434aa3d9c1263631cb5e3f161ac906 | sha256:ff50e371c69561ee0bf7aa432866eceb261805e8a10c3983d39661157192024f |
| crates/mu-cli/tests/journal.rs | 9757bcd342a25029073445c48667ff35a5273d9a | sha256:6b2f18b2c0002480b16568e2130798dbf850a217c609c64a0126fcc96157d7d7 |
| crates/mu-cli/tests/journal_backup.rs | b2c1b03ef4b393c332ac437cffb1003bb82c69d5 | sha256:7dba191a6ea04bd85087b862403ff123728fa316e5599dd459c6e670a1eee900 |
| crates/mu-cli/tests/live_settings.rs | 5bd4462ed882b03c7e50fc7d4a9884394176855b | sha256:5fce898818a904290b603db4835e1a322deaca64c72f6bde46320244e374aef6 |
| crates/mu-cli/tests/resume.rs | e85c503be6d88df555c4fccf738e35a42c6a33b0 | sha256:d704befec56c8734fbc2e421247b44eaceac0fac747eb1ef233bc77ed0d62ffc |
| crates/mu-cli/tests/script_watch.rs | 593bbff42dc9c8b67ea523de2bec2aacc72cce29 | sha256:220c4b8ddd5de914b518a247857dabd2579cf5e59e67fdb3f20254c7f56d6565 |
| crates/mu-cli/tests/server.rs | 2272ddda3cadadca24d9c61546ee04a09f4afdc7 | sha256:227b2ba3d486a8ca4f4ce1b28cd774c09c43df83ef51f826d71f513f73a0f1d2 |
| crates/mu-cli/tests/source_rules.rs | ebdd5fd13a7581f1a28eefac57c0afd6f7ff06ac | sha256:e2ba0c4eef0858fe85e2d96d49b20991ffb8a6a1bb67880f9bb28b557a4598a4 |
| crates/mu-cli/tests/support/mod.rs | f3a6c249545420e7737a6d17a951202768cc8249 | sha256:c1edbcd2369b5fb55e3ab0a9b670dc654e7a3e6a8a6a09eb2cc3f7bc4c18a7d8 |
| crates/mu-cli/tests/support/process.rs | 48d80823fddb29d402d8574ddc517ca43ad68700 | sha256:9e6ea82e26ac6a58682fb07a5ff3ad284307ee511309b7ffc6b9139aae5e911f |
| crates/mu-cli/tests/telemetry.rs | 8bb4cec87e5a7c4f50acd7106f4e7166b639594a | sha256:f327949193ee8b54ce0aa54596eb2870c41b0af5eb053e0d7cc3f7e58d5facf3 |
| crates/mu-cli/tests/telemetry_engine.rs | a7950a1a786b9594ebf47d1a45f274e5fadd859f | sha256:07e771503a0026f4fa6be90e7b47a22ecc14fba636ff8a59f32e39117d9d7fb7 |
| crates/mu-cli/tests/tls.rs | 29e7c2b60b624edc8cb56594d04e4439e219ca58 | sha256:491f884a0af0dd215718a24eb90687f3028d5e965e073d41609dcd4561afab09 |
| crates/mu-cli/tests/workspace_boundary.rs | 2b12408f8122d7e5828998ac55cda554cf87b92f | sha256:5c69e835a0f12722577e4b73e8f0164c19a49eb29fb7ef573a47cc92d391304d |
| crates/mu-cli/tests/world_edit.rs | c97d3d70adffbc620274ff35e14039d9e806df01 | sha256:925bc3990da360a2d217ee846c76eabd9245d2e21095d74f0d573e2b5b6538d1 |
| crates/mu-cli/tests/world_reload.rs | b04554559c60df5f4d09e45ae377d77b5953f173 | sha256:28dcbaca5ce09e18cd5e31198909e492af1daf00f002f83d456a739a6d686a6b |
| crates/mu-cli/tests/world_rename.rs | 4af57af5056958c27322f6b8140cdbbba5bde64a | sha256:58413150c947b11a6f832a7641c481c41731d47862d34da529dcb0adb29c5976 |
| crates/mu-cli/tests/worlds.rs | cb2bd361500db4855b54227af1f915b23ca34fe0 | sha256:4b159f24d1578c50acf55e3b7076d26fc03abbc16a47a2d6caa580997e3e997c |
| crates/mu-client/Cargo.toml | 3c81ac6dc7a74476d3790aff68904d0e296c7038 | sha256:839e8ecf1119af7913bde340555895fe917a520349c9b1bae88b4828d260fb34 |
| crates/mu-client/proptest-regressions/config.txt | 275fb2f607ed894465a11b080b80d338817c224f | sha256:aa14bb1abcddb2a9f0974b80cd213343c5abe2d744c64f3d62794546fc0ed1a5 |
| crates/mu-client/proptest-regressions/sends.txt | ae6153c4be8bce06987d493ed23df1b939da5a8b | sha256:fcf5fc2ec8983fc589a43faa41cfef84b07f3572703f7a8b1531fca5076fbe9f |
| crates/mu-client/src/client.rs | 4f625fc8119c93839775c97430e3588782eddfcb | sha256:1e8d5e0cd82183c9ad70f0a69184f26c9d60adc9549aa1148843cabc52bcf5d2 |
| crates/mu-client/src/config.rs | 04f74a2f1e1b79d5ac4939261387a9d657d2e613 | sha256:ac064dd9c86da3803fe39e3a114a6f1ed794c3a7b654aa155b35118c2a4d9a0f |
| crates/mu-client/src/error.rs | f958ceab5f0057c310cc7848b54bf1d335329323 | sha256:3869d51af23e67e8466afb1ee868a823ec760832d8873d011712dcfd75e7b507 |
| crates/mu-client/src/events.rs | 11c70b85f082ee43dd47a41ecc79038bcf9528ea | sha256:158456e84361fe97be658b8d29f317025ea54cfa03e1e03c5aefc57fdf84d87a |
| crates/mu-client/src/lib.rs | 661affa494e4bde5dc3f6da04e920feab991d32c | sha256:cab7de96690a4f8bb1a97b8f49e4e93a34840e693e893ac51cff0466c7744b5a |
| crates/mu-client/src/limit.rs | 19f7ae4faa6d92a08b5134396444fc94770ecf85 | sha256:fbbbbe20775a46a02adb7586ffda53119cd25320a5bfbde42b2b64ce84a42b49 |
| crates/mu-client/src/sends.rs | fc39d204911507fd29351540a2a2f10f64efa700 | sha256:cb41aa83769c6db93b98e068dd20f1e4e7ca0f3a5e0b1ba8fd57b1e469a9ddcf |
| crates/mu-client/src/telemetry.rs | fd93772f85cc718e544d7dbbe6d5700236ca338e | sha256:c2788ed790e5de3c0bf7e6cb6d2dd398dbcaf3baf1cada98934467fde79a83f3 |
| crates/mu-client/src/transport.rs | 6ebf903182ae72526bd904f918b9d31468ab79c9 | sha256:dc337fc9ac229acfb45e783b844d633c8874a356e701c485d9965da7eb986db1 |
| crates/mu-client/src/transport/contract.rs | 36539fcf34b65762e052423adb8a25b1099fc29e | sha256:9dd2edd6a857ea52374b3e039a39dc0ea880fbb20f0b3c59c294059ced5fa9c4 |
| crates/mu-tui/src/config.rs | c6ebf955b9c855a7b68a79dbf2e34e7dc63fb34c | sha256:0ec92dbb1f1b698e1d0a0dad6a5d6bf68bf77e8adb1bd51237638a58dfa1f47b |
| crates/mu-tui/src/lib.rs | 93120d7baaadbd8deb30b025b4c743ac184ae31d | sha256:c5e87733eecfd344d386d0c652efa73cc5a78dea2ab5bfba59df90e2bfc05dff |
| crates/mu-tui/src/model.rs | be681252dc22a99fc503b6786b5f7fa36270ad7d | sha256:84cf6db698198d8387e4f17005a3ae6294ff2520ebed3042906c9d7e7702ea56 |
| crates/mu-tui/src/run.rs | 3d2eb5bfbcc1cf6365b41c7f4b0a572e735d5fe0 | sha256:df345838ac059ce51f6fcc2c260742a64f181d7259bcbd7420ca14a54879d637 |
| crates/mu-tui/src/update.rs | b14a8f1540e55184da9de735a662159a40dee457 | sha256:df47974b33421d15a28a24b8168e676272b87416e48fc564fca143141a240d24 |
| crates/mu-tui/src/view.rs | a189e265ae1de453c84b611f1af87e0b4f5bd960 | sha256:5bc9e8506e2e0c5614699c3579a9190d83faecbf4c7b1ce5af43de3ca17f7434 |
| crates/mu-tui/tests/app.rs | 77f7edcfde2274d4ba7171a032a2c0eb8159c158 | sha256:2013f7650a07c12d8181bf27fe1d055d7ce2922255233a5f161db62b88bd1297 |
| crates/mu-tui/tests/editor.rs | b1288908c6d35f2a87b70c64a648de73b8e6ab3f | sha256:aab9e7c6ea84cacba37eb2946a9ca9c9c3ff5d0c01e8b99c60788def203a04b3 |
| crates/mu-tui/tests/history_search.rs | 2a770d586af54a2f6da03afc9ba3f9d43e7858b0 | sha256:9f7d58af807a92df9df1cbd5267d4b69a4cc2450175c07ad7b8750c00f90b8fc |
| crates/mu-tui/tests/send.rs | cd4cd7e803245a8b5443e451a9e968fd89d678f4 | sha256:ceb7c15eb2c216d78740871a5a86a1bfd53474fbb655adedcc52256a13949837 |
| crates/mu-tui/tests/support/mod.rs | 6df6968580471b5f68e4cc4e6a692db04fa9d4aa | sha256:818cefec2b2b8d4ac930907d1e4c515be9ec852252d1cda89ea2c89d51043e46 |
| crates/mu-tui/tests/update.rs | c7063e3f1e3820692a8ed40b8d86048ac0be88a4 | sha256:81764dc02854f22ac5cba67f3f969f96c670c679d1be5fc9a8a49f5c19f08da4 |
| docs/src/assets/diagrams/target-state.dark.svg | a475c3a73bd7392473fd4d88d9448cf827ebe11c | sha256:cb31065bd7b6b4ed22da7bff692dfe0c4cf2bfa80bfcedf87ebb0ac10f9aae69 |
| docs/src/assets/diagrams/target-state.json | 42a98230c74a5c074d549deca614c9673f71528b | sha256:5bee4a1a88804c82f72fc1a6195f2150a222748d83111171fa692d0a168ab4b3 |
| docs/src/assets/diagrams/target-state.light.svg | 0f8be9c8ff4ec03de3ca90985a17547f3c3601d6 | sha256:cb31065bd7b6b4ed22da7bff692dfe0c4cf2bfa80bfcedf87ebb0ac10f9aae69 |
| docs/src/content/docs/architecture/terminal-client.mdx | cd2245eba4dadc06fa9f9f46ee43e8156ff4fe05 | sha256:d34d2297b123d5493c244cdeae122696bd55af4f159ccb802c9a4477a7600ac2 |
| docs/src/content/docs/contributing/workspace.md | c8bff26de79c9e062acc166af64c656d3e63ad78 | sha256:7a5c625582e87590e66078e233242b799f0ab3c04383d94851f8235d253a8a00 |
| docs/src/content/docs/decisions/client-layers.md | c37d98be17f277b79552eb35eb18683e62a30cc9 | sha256:e56f2bbd1ce7621bc96865afc2210cb95084251780fc07571869f136c94680b1 |
| docs/src/content/docs/decisions/telemetry.md | 2b432d3d7857de1b37fa467efa08d56f08b856f5 | sha256:a3e183db98fee016d46b709016a688e39133b07419af9ccce3afbe5cc647f7c5 |
| docs/src/content/docs/decisions/terminal-client-architecture.md | f62d328974cb6aa50fca8ec03a60d3c7927058c0 | sha256:2dafa057af930c7749e6f1e6d7701ace0ff21a47d1644c5b701c6b1ff8b4c881 |
| openspec/changes/client-core/.openspec.yaml | ddb68da65042b87b5ee2e2af19eed79033bc66e7 |  |
| openspec/changes/client-core/clarify.md | 80d5550a8eade88d53545fcc790726c695d4ad97 |  |
| openspec/changes/client-core/design.md | 2142beb5d05455c5b6cb2ceac3f2a95d3e21e861 |  |
| openspec/changes/client-core/proposal.md | 8dacf506c3fa1022e68a83b3c288978c05971ede |  |
| openspec/changes/client-core/specs/client-connection/spec.md | d2b253e4129a24df29640aa3cf46e5a5691c7c32 |  |
| openspec/changes/client-core/specs/terminal-client/spec.md | 71742c415a6de958a8e81b3049794df9b95108a6 |  |
| openspec/changes/client-core/tasks.md | sha256:a9230694a766642241d867f1495602ea6b84f072c94e2e512994ec5e224b7ebe |  |
| openspec/review.json | absent |  |
| spikes/Cargo.lock | 2991f2c27ffbd881d581678faf9c00d7a2960506 | sha256:2aeff0130dc09b2b0d5fd9781d20f3936b925a020792487a0630987ee96b996a |
| spikes/native-log/src/bin/nlog.rs | 8a85fd90a24954bf3430bb8c0557a8173869aed2 | sha256:35c4aa2150cfba9d4ad6d3d90bf8a1e1ceffdbce2e8424b306bf87311a1eb634 |
| spikes/native-log/src/lib.rs | 010451760572ecc559c1e179d95f1950d954aa9a | sha256:e49bba76d7a4254a1c0a4d9602117e5785e6c19b37a42720d22825df5e5e4a1a |

## Plan review (2026-12-15)

Verdict approve at head 476b57acd9dccc6570cd06d09318a1ff86fa5b20.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
