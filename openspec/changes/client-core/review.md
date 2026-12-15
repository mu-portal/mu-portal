---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-15T01:13:41+00:00
head: aba6e064b58b16ab3f96858ed4278fd203174cb5
round: 1
next_id: 12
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
| Let's make sure we are specing the separation properly, traits vs concrete layers | goal | A transport opens a stream of bytes; The client library names no network transport; The sends of one world go in order; The configuration fetch tries again |
| well defined apis | goal | A send has an identity; An error names its kind; A refusal shows the message of the server; A call has a time limit; The event stream starts from a position; A lost stream names its cause |
| proper isolation | goal | The client library names no network transport; The verbs take the client rules from the client library |
| A crate is the unit of a layer. The table `ALLOWED_EDGES` holds each edge between two crates. | what-changes | The client library names no network transport |
| A trait is only at a seam where more than one implementation ships. Each other layer is a concrete type. | what-changes | A transport opens a stream of bytes; The sends of one world go in order; The configuration fetch tries again |
| A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare. | what-changes | A send has an identity; An error names its kind; The event stream starts from a position |
| A layer does not call the layer above it. It gives events to a caller that asks for them. | what-changes | The client library names no network transport; A lost stream names its cause |
| `mu-client` owns the order of the sends of one world, as a queue type with no IO. The queue releases a text only after the server answered the text before it. A world that waits does not delay another world. | what-changes | The sends of one world go in order; A refused send returns the sends behind it; A lost stream returns the sends that wait |
| A send has an identity of its own type. The reply to a send names that identity, not the text. | what-changes | A send has an identity |
| `mu-client` owns the time limit of a call. It owns the retry of the configuration fetch, as a type with no IO. | what-changes | A call has a time limit; The configuration fetch tries again |
| The error of a call holds its code as an enum. A refusal for what the user asked is one variant, and a failed call is another. | what-changes | An error names its kind; A refusal shows the message of the server |
| `events` takes the sequence number to start from. A caller that kept a number resumes after it. | what-changes | The event stream starts from a position |
| `Lost` holds its cause. | what-changes | A lost stream names its cause |
| The transport is a trait in `mu-client`. It opens a stream of bytes, and `mu-client` runs HTTP/2 over that stream. The Unix socket is its one implementation in this change. Contract tests take each implementation of the trait. | what-changes | A transport opens a stream of bytes |
| `mu-client` names no crate of a network transport. A later network transport is a crate of its own. | what-changes | The client library names no network transport |
| The client stays a concrete type with no trait over it. The model takes messages and returns effects, so its tests need no client. | what-changes | A transport opens a stream of bytes |
| The model of `mu-tui` holds the queue type and the retry type of `mu-client`. It keeps what it shows of a send that waits. It takes the order, the time limit and the refusals from `mu-client`. | what-changes | The sends to a world go in order; The configuration fetch tries again; A call has a time limit |
| `mu-cli` imports no client rule from `mu-tui`. A source rule test enforces this with a list of the parts of `mu-tui` that `mu-cli` can name. | what-changes | The verbs take the client rules from the client library |
| When the event stream ends, a notice line names the cause, one time for each loss: `the client lost the server: <cause>`. The line stays in the notices. The top row still shows `disconnected`. | what-changes | A lost stream gives a notice with its cause; A lost stream names its cause |
| Each other text of the terminal client and of the verbs stays the same. A late call still reads `the server gave no answer in 30 s`. | what-changes | A call has a time limit |
| The time limit of a call stays 30 seconds, and `connect_wait` does not change. | what-changes | A call has a time limit |
| The waits between two tries stay the same: from 100 milliseconds, twice as long each time, to at most 5 seconds. | what-changes | The configuration fetch tries again |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | should-fix | in-change | D1 says ALLOWED_EDGES and real_workspace_has_no_violation enforce that a layer does not call the layer above it, and that a crate is the unit of a layer. But the transport layer and the connection layer are both in mu-client. No crate edge separates them, so the named test still passes if transport code calls the connection layer. | proposal.md > What Changes — "A crate is the unit of a layer. The table `ALLOWED_EDGES` holds each edge between two crates." | In D1 and on the decision page, state that the transport and connection layers share mu-client. Say that module privacy and review alone hold the edge between them: transport.rs names nothing of client.rs, sends.rs, config.rs or events.rs. Restate the rule as 'a crate holds one or more whole layers'. |  |  | false-test |
| R-2 | plan-approach | should-fix | in-change | The proposal's rule says that the connection layer gives a type of its own for each identity. D8 applies it only to the journal id. The store hash and the server instance id stay strings in ClientEvent, and ConfigFollow compares them. D11 removes only the send entry from the identity row of Seams, and no decision records why. #570 then builds its binding types on these string identities. | proposal.md > What Changes — "A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare." | Give the store hash and the instance id types of their own in D7 and D8, and use them in ConfigFollow. Or record in D7 why they stay strings in this change, and name the issue that changes them. |  |  | next-change |
| R-3 | plan-edges | should-fix | in-change | The requirement bars any network transport crate from mu-client, but ALLOWED_CRATES checks declared dependencies only. The client-tls feature of connectrpc brings rustls into mu-client and the check still passes. | specs/client-connection/spec.md > Requirement: The client library names no network transport — "The crate `mu-client` SHALL depend on no crate of a network transport, such as a TLS library, a tailnet library or iroh." | In task 2.3, add a test `mu_client_links_no_tls` on `resolved_graph`, in the form of `mu_links_no_ring`, that asserts mu-client links none of rustls, tokio-rustls and hyper-rustls. Add a fixture test that sets `features = ["client-tls"]` on the connectrpc entry of mu-client and expects a violation. Add both names to the Verify line of 2.3. |  |  | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | The test named for I7 cannot fail without the guard. The resume asks the server for events from the next number, so resume_after_cut_connection never passes an event at or below the last one. As written, I7 is also false across a Reset, which sets the last number to 0. | design.md > Invariants — "I7: The event stream gives no event with a number at or below the last one." | Restate I7 as holding since the last Reset. In task 4.1, add a unit test in crates/mu-client/src/events.rs, for example `an_event_at_or_below_the_last_one_is_dropped`, after moving the guard into a pure method of Resume. It gives the resume an event equal to the last number, one above it and one below it, and asserts that only the one above comes out. Verify with `cargo nextest run -p mu-client --locked -E 'test(events::)'`. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | No test fixes the wait that follows a failure during a running wait. config_failed, which D7 moves, counts that failure, so the wait after 100 ms is 400 ms. The requirement says it is twice the wait before it, which is 200 ms. | specs/client-connection/spec.md > Requirement: The configuration fetch tries again — "The first wait SHALL be 100 milliseconds, and each next wait SHALL be twice the wait before it." | State in D7 whether a failure during a running wait counts. Extend `one_wait_at_a_time` in task 6.1: after the second failure, call `wait_ended()`, fail once more, and assert that the wait is 200 ms. Verify with `cargo nextest run -p mu-client --locked -E 'test(config::)'`. |  | severity? blocker 0.61 | unmet-requirement |
| R-6 | plan-edges | should-fix | in-change | The test that covers the scenario A send with no answer is a_send_with_no_answer_is_refused, a unit test of a queue that does no IO. It cannot prove that PortalClient::send turns a stalled call into a refusal with NoAnswer. The test that proves this today, send_with_no_answer_is_refused, is removed together with reply_of. | specs/client-connection/spec.md > Scenario: A send with no answer — "the answer of the send is a refusal, and its cause is the error of the limit" | Add the test `a_send_through_a_stalled_relay_is_refused` to crates/mu-cli/tests/client_library.rs in task 3.2. It uses a client with a limit of 200 ms and `Relay::stall`, calls `PortalClient::send` with `one`, and asserts `SendAnswer::Refused(ClientError::NoAnswer { .. })` holding 200 ms. Add it to the Verify line with `-E 'test(=a_send_through_a_stalled_relay_is_refused)'`. |  |  | unmet-requirement |
| R-7 | plan-edges | should-fix | in-change | The planned tests of the mu_tui allowlist pass only a plain path. Three imports are the edges a token scan misses: the group use mu_tui::{run, timed}, the glob use mu_tui::*, and the rename use mu_tui as tui. The existing scan reads a brace group as a separate stream. | specs/client-connection/spec.md > Requirement: The verbs take the client rules from the client library — "The source of `mu-cli` SHALL name only these parts of `mu-tui`: the run of the terminal client, its clock and the writer" | Add three tests to task 7.1. `a_grouped_use_of_a_client_rule_is_reported`: `use mu_tui::{run, timed};` reports `timed`. `a_glob_of_mu_tui_is_reported`: `use mu_tui::*;` is reported. `a_rename_of_mu_tui_is_reported`: `use mu_tui as tui;` is reported. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. |  |  | false-test |
| R-8 | plan-fit | should-fix | in-change | D2 adds a second trait named Transport that opens a boxed byte stream, beside mu-core's Transport and ByteStream, with no mention of the clash or why the boxed stream type is not shared. | design.md > D2: The transport is a trait that opens a stream of bytes — "The stream is a boxed value that reads and writes as the Tokio traits state." | Name the existing mu-core Transport and ByteStream in D2 and Reuse. Either give the mu-client type a distinct name (for example ConnectionTransport) and say why the mu-core type cannot be used (mu-client has no edge to mu-core), or share one ByteStream definition. Do not leave two traits with the same name and the same blanket-impl shape. |  |  | drift |
| R-9 | plan-approach | suggestion | in-change | The mitigation of the #294 risk rests on a comment on #294, but no task in tasks.md posts that comment or names #294. | design.md > Risks / Trade-offs — "#291 is first in the plan. A comment on #294 says that its sub-model `session` waits." | Add a task that posts the comment on #294. If the comment already exists, link it in the risk. |  | severity? should-fix 0.81 |  |
| R-10 | plan-edges | suggestion | in-change | I6 must hold over any order of hashes, fetch replies, failures and wait ends, but one_wait_at_a_time checks only one order. | design.md > Invariants — "I6: At most one wait of the configuration retry runs. Enforced: `crates/mu-client/src/config.rs` (new). Test: `one_wait_" | In task 6.1, add a proptest `at_most_one_wait_runs` in crates/mu-client/src/config.rs, in the form of `the_latest_hash_wins` in crates/mu-tui/tests/update.rs. It runs random sequences of `hash`, `fetched`, `failed` and `wait_ended`, and asserts that no `failed` gives a wait while one runs and that no wait is over 5 s. Verify with `cargo nextest run -p mu-client --locked -E 'test(config::)'`. |  |  |  |
| R-11 | plan-edges | suggestion | in-change | The text of NoAnswer prints whole seconds, so the 200 ms limit of the relay scenario reads 'the server gave no answer in 0 s'. No scenario and no entry of Not covered names a limit under 1 s. | design.md > D4: The error is an enum with three kinds — "The text of `NoAnswer` is `the server gave no answer in <n> s`, which is the text of `within` today." | State in D4 the text for a limit under 1 s, for example in milliseconds, or list such a limit under Not covered. Assert the text in `a_call_through_a_stalled_relay_gets_no_answer`. |  | severity? should-fix 0.83 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | aba6e064b58b16ab3f96858ed4278fd203174cb5 | 98eea13d77a515678852f97f071c823511f29f3cc8eb8c9750131398e0989836 | 312d3129a942 | approve-with-notes | 11 | 0 | 0 | 0 |  |

## Judge

judge: 22 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The goal asks to do #291 early in phase 2, so that later work builds around it. That is a scheduling ask that no spec can state. The proposal ('This change is the first of three') and the design risk ('#291 is first in the plan') carry it, so the intent map has no entry for it. pap-3 covers the one action it needs.
- plan-approach: Some items of What Changes are not in the intent map because they ask for no behaviour. The decision page is held by review alone: D11, following the specs rule for documentation. 'The messages of a reply stay the types of mu-proto' is a design Non-Goal. 'Differs from the convention' and 'Not tested' are statements. The lists 'Not in this change' and the open points state what does not change.
- plan-approach: D5 has crates/mu-cli/src/client.rs and reached.rs use mu_client::within on their steps. Those steps give String errors (start_server, the socket check, private_dir), not ClientError, and D5 does not say how within takes them. A careful author can wrap them, so this is no finding.
- plan-approach: Facts checked against connectrpc 0.10.0 (crates.io registry source): Http2Connection::lazy_with_connector exists and takes a tower::Service<Uri> whose response is hyper::rt::Read + Write. establishment_timeout bounds a custom connector, as D5 says. CallOptions::with_timeout sends connect-timeout-ms, so the rejected alternative of D5 holds.
- plan-approach: D7's claim that tower-service is a dependency of connectrpc holds only transitively: the lock file lists tower and hyper-util under connectrpc, and tower-service under hyper-util. Both crates are in Cargo.lock, so the plan is unaffected.
- plan-approach: The existing source rule test source_of_mu_cli_keeps_its_rules scans only src/, so the uses of mu_tui::plan_message and mu_tui::convert in the tests of mu-cli do not break the D10 allowlist.
- plan-edges: I1: At most one send of a world is released and not answered \| enforced at crates/mu-client/src/sends.rs (new) \| boundary test one_send_of_a_world_is_released (proptest)
- plan-edges: I2: Each added send ends one time, taken or given back \| enforced at crates/mu-client/src/sends.rs (new) \| boundary test each_send_ends_one_time (proptest). This holds for the queue only. For NoAnswer the game can still have the line, which Not covered lists
- plan-edges: I3: The sends of one world leave in the order of the adds \| enforced at crates/mu-client/src/sends.rs (new) \| boundary test sends_of_a_world_keep_their_order (proptest)
- plan-edges: I4: No two sends of one queue share an identity \| enforced at crates/mu-client/src/sends.rs (new) \| boundary test identities_do_not_repeat (proptest), two_sends_with_the_same_text_differ
- plan-edges: I5: No retry wait is over 5 s \| enforced at crates/mu-client/src/config.rs (new) through backoff \| boundary test each_failure_waits_longer (3200 to 5000 to 5000 crosses the cap)
- plan-edges: I6: At most one retry wait runs \| enforced at crates/mu-client/src/config.rs (new) \| boundary test one_wait_at_a_time (see ped-6)
- plan-edges: I7: No event at or below the last number \| enforced at crates/mu-client/src/lib.rs:703, moved to events.rs \| boundary test none that passes the edge (see ped-2)
- plan-edges: I8: mu-client uses only the crates in its ALLOWED_CRATES list \| enforced at crates/mu-cli/tests/workspace_boundary.rs \| boundary test client_to_rustls_fails, real_workspace_has_no_violation. Transitive crates are not checked (see ped-1)
- plan-edges: I9: mu-cli names only mu_tui::run, system_ms and layout_file \| enforced at crates/mu-cli/tests/source_rules.rs (new rule) \| boundary test a_client_rule_from_mu_tui_is_reported, the_allowed_parts_of_mu_tui_pass (see ped-5)
- plan-edges: I10: Each wait is twice the one before, from 100 ms \| enforced at crates/mu-client/src/config.rs (new) \| boundary test each_failure_waits_longer. No test covers a failure during a wait (see ped-3)
- plan-edges: I11: A call ends with NoAnswer at its limit and not before it \| enforced at crates/mu-client/src/limit.rs (new) \| boundary test an_answer_near_the_limit, at 1 ms on each side
- plan-edges: I12: The five refusal codes are Refused, and each other code is Failed \| enforced at crates/mu-client/src/error.rs (new) \| boundary test each_refusal_code_is_a_refusal, each_other_code_is_a_failed_call
- plan-edges: I13: One loss notice until a resume, a reset or an event \| enforced at the model.lost guard in crates/mu-tui/src/update.rs \| boundary test a_second_loss_adds_no_notice, a_loss_after_a_resume_adds_a_notice
- plan-edges: I14: A position resumes only on the same journal, at or below its last event \| enforced at the hello rule, crates/mu-client/src/lib.rs:740 \| boundary test the existing unit tests a_new_instance_with_the_same_journal_resumes (equal) and a_journal_behind_the_client (below), lib.rs:825 and 872, which must move to events.rs with the resume
- plan-edges: No probe ran. Each enforcement point is a Rust test, and running one would run the repository's tests, which this lens must not do.
- plan-edges: Task 1.2 adds proptest as a dev-dependency of mu-client but adds only hyper-util and tower-service to that crate's ALLOWED_CRATES list. The list applies to every dependency table (workspace_boundary.rs:47), so the Verify line of 1.2 fails until proptest joins the list.
- plan-edges: Three tests in crates/mu-tui/tests/update.rs, at lines 1820, 1835 and 1845, send a refusal with no send before it. Under D6 the queue gives nothing for that reply, so task 5.2 must make a send in each before the refusal.
- plan-edges: The requirement that an open with nothing listening SHALL NOT wait with no end has no time bound in the planned contract test nothing_listens_fails. A later transport whose open hangs would make the test hang rather than fail.
- plan-fit: Other Reuse rows hold: backoff stays in mu-client, transport_contract! macro exists in mu-fake-server, within/timed/REFUSALS move rather than copy.
- plan-fit gap: specs/**/spec.md, tasks.md and clarify.md not read; the hyper-util and tower-service adapter claim not checked against their sources.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["proposal.md","What Changes"],"A crate is the unit of a layer. The table `ALLOWED_EDGES` holds each edge between two crates."] |  |  |  |  |  | D1 says ALLOWED_EDGES and real_workspace_has_no_violation enforce that a layer does not call the layer above it, and that a crate is the unit of a layer. But the transport layer and the connection layer are both in mu-client. No crate edge separates them, so the named test still passes if transport code calls the connection layer. |
| R-2 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["proposal.md","What Changes"],"A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare."] |  |  |  |  |  | The proposal's rule says that the connection layer gives a type of its own for each identity. D8 applies it only to the journal id. The store hash and the server instance id stay strings in ClientEvent, and ConfigFollow compares them. D11 removes only the send entry from the identity row of Seams, and no decision records why. #570 then builds its binding types on these string identities. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The client library names no network transport"],"The crate `mu-client` SHALL depend on no crate of a network transport, such as a TLS library, a tailnet library or iroh."] |  |  |  |  |  | The requirement bars any network transport crate from mu-client, but ALLOWED_CRATES checks declared dependencies only. The client-tls feature of connectrpc brings rustls into mu-client and the check still passes. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I7: The event stream gives no event with a number at or below the last one."] |  |  |  |  |  | The test named for I7 cannot fail without the guard. The resume asks the server for events from the next number, so resume_after_cut_connection never passes an event at or below the last one. As written, I7 is also false across a Reset, which sets the last number to 0. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The configuration fetch tries again"],"The first wait SHALL be 100 milliseconds, and each next wait SHALL be twice the wait before it."] |  |  |  |  | severity? blocker 0.61 | No test fixes the wait that follows a failure during a running wait. config_failed, which D7 moves, counts that failure, so the wait after 100 ms is 400 ms. The requirement says it is twice the wait before it, which is 200 ms. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Scenario: A send with no answer"],"the answer of the send is a refusal, and its cause is the error of the limit"] |  |  |  |  |  | The test that covers the scenario A send with no answer is a_send_with_no_answer_is_refused, a unit test of a queue that does no IO. It cannot prove that PortalClient::send turns a stalled call into a refusal with NoAnswer. The test that proves this today, send_with_no_answer_is_refused, is removed together with reply_of. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"The source of `mu-cli` SHALL name only these parts of `mu-tui`: the run of the terminal client, its clock and the writer of a layout file."] |  |  |  |  |  | The planned tests of the mu_tui allowlist pass only a plain path. Three imports are the edges a token scan misses: the group use mu_tui::{run, timed}, the glob use mu_tui::*, and the rename use mu_tui as tui. The existing scan reads a brace group as a separate stream. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: The transport is a trait that opens a stream of bytes"],"The stream is a boxed value that reads and writes as the Tokio traits state."] |  |  |  |  |  | D2 adds a second trait named Transport that opens a boxed byte stream, beside mu-core's Transport and ByteStream, with no mention of the clash or why the boxed stream type is not shared. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"#291 is first in the plan. A comment on #294 says that its sub-model `session` waits."] |  |  |  |  | severity? should-fix 0.81 | The mitigation of the #294 risk rests on a comment on #294, but no task in tasks.md posts that comment or names #294. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I6: At most one wait of the configuration retry runs. Enforced: `crates/mu-client/src/config.rs` (new). Test: `one_wait_at_a_time`."] |  |  |  |  |  | I6 must hold over any order of hashes, fetch replies, failures and wait ends, but one_wait_at_a_time checks only one order. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The error is an enum with three kinds"],"The text of `NoAnswer` is `the server gave no answer in <n> s`, which is the text of `within` today."] |  |  |  |  | severity? should-fix 0.83 | The text of NoAnswer prints whole seconds, so the 200 ms limit of the relay scenario reads 'the server gave no answer in 0 s'. No scenario and no entry of Not covered names a limit under 1 s. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/client-core/.openspec.yaml | ddb68da65042b87b5ee2e2af19eed79033bc66e7 |  |
| openspec/changes/client-core/clarify.md | 80d5550a8eade88d53545fcc790726c695d4ad97 |  |
| openspec/changes/client-core/design.md | 08a32ab92ced3ee91c91db0ed28f7a59f263ed66 |  |
| openspec/changes/client-core/proposal.md | cdcc69828a3ef4cdef02f24ac5e65778939b9aea |  |
| openspec/changes/client-core/specs/client-connection/spec.md | fa772f2b1829eaa3dd5b8b6434a29279eb12a9a5 |  |
| openspec/changes/client-core/specs/terminal-client/spec.md | 289ae3bf727ad838fdf060cd5cf4c7914b1e416a |  |
| openspec/changes/client-core/tasks.md | sha256:389d4696fef9873468520df55102e01b7b53a9473dc8be1634cf9dd8b3502aa3 |  |
