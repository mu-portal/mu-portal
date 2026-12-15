---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-15T01:33:10+00:00
head: e24809c5ba41239a746a7ec686997ad6c8010922
round: 3
next_id: 25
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
| Spec the separation properly: traits vs concrete layers | goal | A transport opens a stream of bytes; The sends of one world go in order; The configuration fetch tries again; The client library names no network transport |
| Well defined APIs | goal | An error names its kind; A refusal shows the message of the server; A send has an identity; A call has a time limit; The event stream starts from a position; A lost stream names its cause |
| Proper isolation | goal | The client library names no network transport; The verbs take the client rules from the client library |
| A crate holds one or more whole layers. The table `ALLOWED_EDGES` holds each edge between two crates. | what-changes | The client library names no network transport |
| A trait is only at a seam where more than one implementation ships. Each other layer is a concrete type. | what-changes | A transport opens a stream of bytes |
| A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare. | what-changes | An error names its kind; A send has an identity; The event stream starts from a position |
| A layer does not call the layer above it. It gives events to a caller that asks for them. | what-changes | The event stream starts from a position; A lost stream names its cause |
| `mu-client` owns the order of the sends of one world, as a queue type with no IO. The queue releases a text only after the server answered the text before it. A world that waits does not delay another world. | what-changes | The sends of one world go in order; A refused send returns the sends behind it; A lost stream returns the sends that wait |
| A send has an identity of its own type. The reply to a send names that identity, not the text. | what-changes | A send has an identity |
| `mu-client` owns the time limit of a call. It owns the retry of the configuration fetch, as a type with no IO. | what-changes | A call has a time limit; The configuration fetch tries again |
| The error of a call holds its code as an enum. A refusal for what the user asked is one variant, and a failed call is another. | what-changes | An error names its kind; A refusal shows the message of the server |
| `events` takes the sequence number to start from. A caller that kept a number resumes after it. | what-changes | The event stream starts from a position |
| `Lost` holds its cause. | what-changes | A lost stream names its cause |
| The transport is a trait in `mu-client`. It opens a stream of bytes, and `mu-client` runs HTTP/2 over that stream. The Unix socket is its one implementation in this change. Contract tests take each implementation of the trait. | what-changes | A transport opens a stream of bytes |
| `mu-client` names no crate of a network transport. A later network transport is a crate of its own. | what-changes | The client library names no network transport |
| `mu-client` makes a span for each call and for each open of a transport. It counts the lost streams and the calls with no answer. It uses `tracing`, as `mu-core` does. The export from the process of a client and the trace context to the server stay with #579. | what-changes | The client library makes a span for each call; The client library reports the opens and the losses |
| The messages of a reply stay the types of `mu-proto`. The layer of the screen rules makes its own types for the binding, so a second set here converts each message twice. | what-changes | none |
| The client stays a concrete type with no trait over it. The model takes messages and returns effects, so its tests need no client. | what-changes | A transport opens a stream of bytes |
| The model of `mu-tui` holds the queue type and the retry type of `mu-client`. It keeps what it shows of a send that waits. It takes the order, the time limit and the refusals from `mu-client`. | what-changes | The sends to a world go in order; The configuration fetch tries again |
| `mu-cli` imports no client rule from `mu-tui`. A source rule test enforces this with a list of the parts of `mu-tui` that `mu-cli` can name. | what-changes | The verbs take the client rules from the client library |
| A new decision page, "Client layers", holds the table and the rules above. | what-changes | none |
| When the event stream ends, a notice line names the cause, one time for each loss: `the client lost the server: <cause>`. The line stays in the notices. The top row still shows `disconnected`. | what-changes | A lost stream gives a notice with its cause |
| Each other text of the terminal client and of the verbs stays the same. A late call still reads `the server gave no answer in 30 s`. | what-changes | A call has a time limit; An error names its kind |
| The time limit of a call stays 30 seconds, and `connect_wait` does not change. | what-changes | A call has a time limit |
| The waits between two tries stay the same: from 100 milliseconds, twice as long each time, to at most 5 seconds. One case changes: a failure while a wait runs no longer makes the next wait longer. | what-changes | The configuration fetch tries again |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-12 | plan-approach | blocker | in-change | No requirement carries this item of What Changes. It states what stays the same and asks for no behaviour. The non-goal of design.md records it, but no delta spec does. | proposal.md > What Changes — "The messages of a reply stay the types of `mu-proto`." | Move the sentence from What Changes to the list 'Not in this change' of proposal.md, where a statement of what stays belongs, or add a requirement that the replies of mu-client are the mu-proto types. |  |  | unmet-requirement |
| R-13 | plan-approach | blocker | in-change | No requirement carries the decision page Client layers. D11 and task 2.4 build it, but the layer rules that the goal asks to spec are only in that page and in D1, not in a delta spec. | proposal.md > What Changes — "A new decision page, "Client layers", holds the table and the rules above." | Move the page to Impact of proposal.md, which names it already, and keep it out of What Changes. Or add a requirement whose scenario is a check that D1 names, such as the boundary check. |  | severity? should-fix 0.71 | unmet-requirement |
| R-14 | plan-approach | should-fix | in-change | D12 and task 8.1 read the spans of mu-client with the test subscriber of telemetry_engine.rs. That subscriber's span layer takes only the targets mu_core, mu_server and mu_cli, and a test there asserts that a span of the target mu_client makes no span. So the span scenarios cannot hold under the cited subscriber, and no task changes the filter. | design.md > Reuse — "The tests of the spans and the counts follow the test subscriber of `crates/mu-cli/tests/telemetry_engine.rs`." | State in D12 how a test sees the target mu_client: add mu_client to CRATES and change crate_with_a_longer_name_makes_no_span, or build a test layer with no target filter. Name that step in task 8.1. |  |  | unmet-requirement |
| R-15 | plan-approach | should-fix | in-change | D5 says that client.rs of mu-cli uses a client with no limit of its own. At head, client.rs passes that same client to mu_tui::run, and run.rs of mu-tui loses its own limit in this change. As planned, the calls and sends of the terminal client then have no limit, and no test of the terminal client through mu-cli asserts the 30 s text. | design.md > D5: The client applies the time limit — "`crates/mu-cli/src/client.rs` and `crates/mu-cli/src/reached.rs` do that with `connect_wait`, on a client with no limit " | Say in D5 and task 3.3 that client.rs gives mu_tui::run a client with the default limit, such as a clone with with_limit(CALL_LIMIT). Add a test that a call of the terminal client through a stalled relay ends with the limit. |  |  | wrong-behaviour |
| R-16 | plan-approach | should-fix | in-change | D2 replaces lazy_unix with lazy_with_connector as if no behaviour changes. But the connector of lazy_unix wraps a failed connect in a ConnectError that names the socket path. An open that gives a plain IO error becomes 'h2 connect failed: <error>', so the text of a failed connect changes. The proposal says that each other text stays the same. | connectrpc@0.10.0:src/client/http2.rs:108 — "ConnectError::unavailable_from_transport(" | Say in D2 that the connector wraps a failed open of UnixTransport in ConnectError::unavailable_from_transport with the text of today, unix socket connect to <path> failed. Add a test that asserts that text for a socket path with no file. |  | scope? deviates-design 0.66 | wrong-behaviour |
| R-17 | plan-edges | should-fix | in-change | With the new rule a failure during a wait is not counted, so after an apply while a wait runs the count stays 0 and two failures of the next hash are each reported. No planned test feeds that order. | specs/client-connection/spec.md > Requirement: The configuration fetch tries again — "It SHALL report only the first failure since the last apply." | In D7 keep whether a failure was reported since the last apply apart from the count. Add the unit test a_failure_during_a_wait_after_an_apply_is_reported_once to crates/mu-client/src/config.rs (hash h2, fail, hash h3, fetched h3, hash h4, fail, wait_ended, fail: one report), and make at_most_one_wait_runs also assert at most one report between two applies or two returns to the applied hash. Verify with cargo nextest run -p mu-client --locked -E 'test(config::)'. |  |  | unmet-requirement |
| R-18 | plan-edges | should-fix | in-change | The text of NoAnswer is tested at 30 s and 200 ms only. A test of whole seconds that checks as_secs() == 0 passes both and prints 1 s for a limit of 1500 ms. | specs/client-connection/spec.md > Requirement: A call has a time limit — "The text of the error SHALL give the limit in seconds, or in milliseconds for a limit that is not whole seconds." | In task 3.1 add the cases 1 s (the server gave no answer in 1 s), 1500 ms (in 1500 ms) and 999 ms (in 999 ms) to the_text_of_no_answer_names_the_limit in crates/mu-client/src/error.rs. Verify with cargo nextest run -p mu-client --locked -E 'test(no_answer)'. |  |  | false-test |
| R-19 | plan-edges | should-fix | in-change | A position is now a number from the caller. The resume asks for last + 1, which overflows for a position at u64::MAX: a panic in a debug build, a request from 0 in a release build. No test gives that position. | crates/mu-client/src/lib.rs:715 — "let from = self.last + 1;" | In task 4.1 make the resume start again for a position whose next number does not fit (saturating_add or checked_add), and add the test a_position_at_the_largest_number_starts_again to crates/mu-cli/tests/resume.rs, or a unit test of the resume in crates/mu-client/src/events.rs. Verify with cargo nextest run -p mu-cli --test resume --locked -E 'test(position)'. |  |  | wrong-behaviour |
| R-20 | plan-edges | should-fix | in-change | Task 5.1 names the property tests of I1 to I4 but not the calls that they run. If the generator holds no lost(), no second answer and no answer for a send that waits, I2 and I1 hold trivially. | tasks.md > 5. The queue of the sends — "Add the property tests `one_send_of_a_world_is_released`, `each_send_ends_one_time`, `sends_of_a_world_keep_their_order`" | In task 5.1 state the generator, as task 6.1 does: random orders of add for two worlds (with one and several texts), answered taken, answered refused, answered with an id that waits or that the queue holds no longer, and lost(). Use proptest in the form of the_latest_hash_wins in crates/mu-tui/tests/update.rs. Verify with cargo nextest run -p mu-client --locked -E 'test(sends::)'. |  |  | false-test |
| R-21 | plan-edges | suggestion | in-change | I7 is a monotonic claim over any order of numbers and resets, and its planned test gives three fixed numbers. | design.md > Invariants — "I7: Since the last reset, the event stream gives no event with a number at or below the last one." | Add the proptest events_rise_between_resets to crates/mu-client/src/events.rs: random numbers and Hello messages into the method of the resume with no IO, and assert that the given numbers rise strictly between two resets. Form: the_latest_hash_wins in crates/mu-tui/tests/update.rs. |  |  |  |
| R-22 | plan-edges | suggestion | in-change | The source rule plans tests for use mu_tui as tui, but a rename through a group, use mu_tui::{self as tui}, names the whole crate under another name and no test or Not covered entry names it. | specs/client-connection/spec.md > Requirement: The verbs take the client rules from the client library — "The source of `mu-cli` SHALL name only these parts of `mu-tui`" | Add a_self_rename_in_a_group_is_reported to crates/mu-cli/tests/source_rules.rs for use mu_tui::{self as tui}; and extern crate mu_tui as tui;, or list the form in Not covered. |  | severity? should-fix 0.81 |  |
| R-23 | plan-edges | suggestion | in-change | The link test reads the resolve of the whole workspace, whose features are the union of every member. If another member turns on server-tls of connectrpc in its own manifest, the test reports that mu-client links rustls. | crates/mu-cli/tests/workspace_boundary.rs:1161 — "enabled: enabled_dependencies(package, &node.features)," | Name in Not covered of design.md that the link test reads the union of the features of the workspace, so a TLS feature of connectrpc turned on by mu-server for #296 fails it; or read the graph of mu-client alone with cargo tree -p mu-client -e normal,build. |  | severity? should-fix 0.80 |  |
| R-24 | plan-edges | suggestion | in-change | The sum mu.client.stream.losses has the value ended for a clean end, but no scenario and no planned test count a clean end, so a cause that always writes failed passes. | specs/client-connection/spec.md > Requirement: The client library reports the opens and the losses — "with `mu.stream.end` equal to `ended` or `failed`." | Add a_clean_end_is_counted to crates/mu-cli/tests/client_library.rs: the server stops in order, and the sum is 1 with mu.stream.end equal to ended. Verify with cargo nextest run -p mu-cli --test client_library --locked -E 'test(counted)'. |  | severity? should-fix 0.66 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | aba6e064b58b16ab3f96858ed4278fd203174cb5 | 98eea13d77a515678852f97f071c823511f29f3cc8eb8c9750131398e0989836 | 312d3129a942 | approve-with-notes | 11 | 0 | 0 | 0 |  |
| 2 | plan | check | 9006f83394d78d095baa5b003a6f5adf299baf47 | 2abce5ea7b6f613ed71b8f7188d0c2d967c41d64de7bd793688fe50593562e11 | 98dea39080f5 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | pass | e24809c5ba41239a746a7ec686997ad6c8010922 | 2abce5ea7b6f613ed71b8f7188d0c2d967c41d64de7bd793688fe50593562e11 | 98dea39080f5 | changes-requested | 13 | 0 | 0 | 11 | two telemetry requirements and eleven fixes came after the plan pass |

## Judge

judge: 26 questions, 0.002 USD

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

- plan-approach: The goal also asks whether #291 belongs early in phase 2. That is a matter of order and tracking, not built behaviour, so the intent map leaves it out. The proposal answers it: this change is the first of three.
- plan-approach: pap-4 and pap-5 come from the rule that a part with no requirement is an unaddressed blocker. A non-goal (pap-4) and D11 (pap-5) produce each item, and neither item asks for behaviour, so the smallest fix is to move each sentence out of What Changes.
- plan-approach: D12 says the counts take the form that the server's metrics layer reads. That layer takes only the target mu::metrics, which mu-core defines, and mu-client has no edge to mu-core. So mu-client must write the target a second time. This is for the plan-fit lens, and this lens does not weigh it.
- plan-approach: D7 makes the store hash a type, but D11 still removes only the entry for the sends from the identity row of Seams. Its last column still names the store hash. This is a small documentation point, below a finding.
- plan-edges: I1: At most one send of a world is released and not answered \| enforced at crates/mu-client/src/sends.rs (new) \| boundary test one_send_of_a_world_is_released (property, generator not named: ped-4)
- plan-edges: I2: Each added send ends in exactly one way \| enforced at crates/mu-client/src/sends.rs (new) \| boundary test each_send_ends_one_time, a_second_answer_changes_nothing
- plan-edges: I3: The sends of one world leave in the order of the adds \| enforced at crates/mu-client/src/sends.rs (new) \| boundary test sends_of_a_world_keep_their_order, several_texts_in_one_add
- plan-edges: I4: No two sends of one queue share an identity \| enforced at crates/mu-client/src/sends.rs (new) \| boundary test identities_do_not_repeat, two_sends_with_the_same_text_differ
- plan-edges: I5: No wait of the configuration retry is over 5 s \| enforced at backoff in crates/mu-client/src/lib.rs (with_max_delay) \| boundary test each_failure_waits_longer (3200 then 5000, 5000) and the existing backoff_runs_past_four_tries (100 tries)
- plan-edges: I6: At most one wait of the retry runs \| enforced at crates/mu-client/src/config.rs (new) \| boundary test at_most_one_wait_runs (property), one_wait_at_a_time
- plan-edges: I7: Since the last reset no event at or below the last number \| enforced at the method of the resume in crates/mu-client/src/events.rs (new), today crates/mu-client/src/lib.rs:703 \| boundary test an_event_at_or_below_the_last_one_is_dropped (at, below, above)
- plan-edges: I8: mu-client depends on no crate outside ALLOWED_CRATES \| enforced at crates/mu-cli/tests/workspace_boundary.rs \| boundary test client_to_rustls_fails, real_workspace_has_no_violation
- plan-edges: I9: mu-cli names only run, system_ms and layout_file of mu-tui \| enforced at crates/mu-cli/tests/source_rules.rs \| boundary test plain, group, glob, rename and allowed cases of task 7.1 (group self rename missing: ped-6)
- plan-edges: I10: mu-client links no network transport library \| enforced at crates/mu-cli/tests/workspace_boundary.rs (links over the resolve) \| boundary test tls_through_another_crate_is_a_link, mu_client_links_no_network_transport. cargo tree -i rustls at head shows no path from mu-client
- plan-edges: I11: A failure during a wait does not lengthen the next wait \| enforced at crates/mu-client/src/config.rs (new) \| boundary test a_failure_during_a_wait_does_not_count (200 ms)
- plan-edges: I12: No span or count field holds the text of a send or an error message \| enforced at the one call function of crates/mu-client/src/client.rs (new) \| boundary test a_span_holds_no_text
- plan-edges: I13 (unlisted): Only the first failure since the last apply is reported \| enforced at crates/mu-client/src/config.rs (new) \| boundary test none for a failure during a wait after an apply (ped-1)
- plan-edges: I14 (unlisted): An answer near the limit splits at the limit \| enforced at within in crates/mu-client/src/limit.rs (new) \| boundary test an_answer_near_the_limit (1 ms before and after)
- plan-edges: The requirement says to report only the first failure since the last apply, but the scenario The hash goes back to the applied one reports a failure after h3 with no apply between. The requirement text needs the return to the applied hash as a second start.
- plan-edges: The equality edge of a position at the last event of the journal is held by the existing unit test a_new_instance_with_the_same_journal_resumes (last_seq 6 against 6), which moves to events.rs, so no finding.
- plan-edges: No probe was run: every enforcement point of this change is a Rust test, and the agent runs no test. cargo tree and cargo metadata were read instead.
- plan-fit: The ApiTransport trait repeats the form of mu-core Transport and ByteStream. D2 names the pattern and gives the reason (no ALLOWED_EDGES edge from mu-client to mu-core), so it is not a finding.
- plan-fit: Each timeout copy in crates/mu-tui/src/run.rs (within, timed, control_of, reply_of) is moved or removed by tasks 3.2 and 3.3.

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
| R-12 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The messages of a reply stay the types of `mu-proto`."] |  |  |  |  |  | No requirement carries this item of What Changes. It states what stays the same and asks for no behaviour. The non-goal of design.md records it, but no delta spec does. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A new decision page, \\"Client layers\\", holds the table and the rules above."] |  |  |  |  | severity? should-fix 0.71 | No requirement carries the decision page Client layers. D11 and task 2.4 build it, but the layer rules that the goal asks to spec are only in that page and in D1, not in a delta spec. |
| R-14 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Reuse"],"The tests of the spans and the counts follow the test subscriber of `crates/mu-cli/tests/telemetry_engine.rs`."] |  |  |  |  |  | D12 and task 8.1 read the spans of mu-client with the test subscriber of telemetry_engine.rs. That subscriber's span layer takes only the targets mu_core, mu_server and mu_cli, and a test there asserts that a span of the target mu_client makes no span. So the span scenarios cannot hold under the cited subscriber, and no task changes the filter. |
| R-15 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The client applies the time limit"],"`crates/mu-cli/src/client.rs` and `crates/mu-cli/src/reached.rs` do that with `connect_wait`, on a client with no limit of its own."] |  |  |  |  |  | D5 says that client.rs of mu-cli uses a client with no limit of its own. At head, client.rs passes that same client to mu_tui::run, and run.rs of mu-tui loses its own limit in this change. As planned, the calls and sends of the terminal client then have no limit, and no test of the terminal client through mu-cli asserts the 30 s text. |
| R-16 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["dependency",["connectrpc@0.10.0","src/client/http2.rs"],108] |  |  |  |  | scope? deviates-design 0.66 | D2 replaces lazy_unix with lazy_with_connector as if no behaviour changes. But the connector of lazy_unix wraps a failed connect in a ConnectError that names the socket path. An open that gives a plain IO error becomes 'h2 connect failed: <error>', so the text of a failed connect changes. The proposal says that each other text stays the same. |
| R-17 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The configuration fetch tries again"],"It SHALL report only the first failure since the last apply."] |  |  |  |  |  | With the new rule a failure during a wait is not counted, so after an apply while a wait runs the count stays 0 and two failures of the next hash are each reported. No planned test feeds that order. |
| R-18 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: A call has a time limit"],"The text of the error SHALL give the limit in seconds, or in milliseconds for a limit that is not whole seconds."] |  |  |  |  |  | The text of NoAnswer is tested at 30 s and 200 ms only. A test of whole seconds that checks as_secs() == 0 passes both and prints 1 s for a limit of 1500 ms. |
| R-19 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-client/src/lib.rs",715] |  |  |  |  |  | A position is now a number from the caller. The resume asks for last + 1, which overflows for a position at u64::MAX: a panic in a debug build, a request from 0 in a release build. No test gives that position. |
| R-20 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","5. The queue of the sends"],"Add the property tests `one_send_of_a_world_is_released`, `each_send_ends_one_time`, `sends_of_a_world_keep_their_order` and `identities_do_not_repeat` of I1 to I4."] |  |  |  |  |  | Task 5.1 names the property tests of I1 to I4 but not the calls that they run. If the generator holds no lost(), no second answer and no answer for a send that waits, I2 and I1 hold trivially. |
| R-21 | 3 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I7: Since the last reset, the event stream gives no event with a number at or below the last one."] |  |  |  |  |  | I7 is a monotonic claim over any order of numbers and resets, and its planned test gives three fixed numbers. |
| R-22 | 3 | 3 | suggestion | in-change |  | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"The source of `mu-cli` SHALL name only these parts of `mu-tui`"] |  |  |  |  | severity? should-fix 0.81 | The source rule plans tests for use mu_tui as tui, but a rename through a group, use mu_tui::{self as tui}, names the whole crate under another name and no test or Not covered entry names it. |
| R-23 | 3 | 3 | suggestion | in-change |  | ["path","crates/mu-cli/tests/workspace_boundary.rs",1161] |  |  |  |  | severity? should-fix 0.80 | The link test reads the resolve of the whole workspace, whose features are the union of every member. If another member turns on server-tls of connectrpc in its own manifest, the test reports that mu-client links rustls. |
| R-24 | 3 | 3 | suggestion | in-change |  | ["artifact",["specs/client-connection/spec.md","Requirement: The client library reports the opens and the losses"],"with `mu.stream.end` equal to `ended` or `failed`."] |  |  |  |  | severity? should-fix 0.66 | The sum mu.client.stream.losses has the value ended for a clean end, but no scenario and no planned test count a clean end, so a cause that always writes failed passes. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/client-core/.openspec.yaml | ddb68da65042b87b5ee2e2af19eed79033bc66e7 |  |
| openspec/changes/client-core/clarify.md | 80d5550a8eade88d53545fcc790726c695d4ad97 |  |
| openspec/changes/client-core/design.md | d591796e65f5303db2b15977acea44a1b93c162d |  |
| openspec/changes/client-core/proposal.md | 52a9c66c817bf447840b86248dfe3784cafe607d |  |
| openspec/changes/client-core/specs/client-connection/spec.md | 048d6e78bee1530dd585e9162f086aecdf360277 |  |
| openspec/changes/client-core/specs/terminal-client/spec.md | 289ae3bf727ad838fdf060cd5cf4c7914b1e416a |  |
| openspec/changes/client-core/tasks.md | sha256:0af8dacec0f511f0fdfc7ff362188d5a2e15b9d21c1e7a5a2d3217c7b3984455 |  |
