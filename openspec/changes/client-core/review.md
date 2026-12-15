---
verdict: approve
phase: plan
reviewed_at: 2026-12-15T01:23:32+00:00
head: 9006f83394d78d095baa5b003a6f5adf299baf47
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | aba6e064b58b16ab3f96858ed4278fd203174cb5 | 98eea13d77a515678852f97f071c823511f29f3cc8eb8c9750131398e0989836 | 312d3129a942 | approve-with-notes | 11 | 0 | 0 | 0 |  |
| 2 | plan | check | 9006f83394d78d095baa5b003a6f5adf299baf47 | 2abce5ea7b6f613ed71b8f7188d0c2d967c41d64de7bd793688fe50593562e11 | 98dea39080f5 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["proposal.md","What Changes"],"A crate is the unit of a layer. The table `ALLOWED_EDGES` holds each edge between two crates."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | D1 says ALLOWED_EDGES and real_workspace_has_no_violation enforce that a layer does not call the layer above it, and that a crate is the unit of a layer. But the transport layer and the connection layer are both in mu-client. No crate edge separates them, so the named test still passes if transport code calls the connection layer. |
| R-2 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["proposal.md","What Changes"],"A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The proposal's rule says that the connection layer gives a type of its own for each identity. D8 applies it only to the journal id. The store hash and the server instance id stay strings in ClientEvent, and ConfigFollow compares them. D11 removes only the send entry from the identity row of Seams, and no decision records why. #570 then builds its binding types on these string identities. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The client library names no network transport"],"The crate `mu-client` SHALL depend on no crate of a network transport, such as a TLS library, a tailnet library or iroh."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The requirement bars any network transport crate from mu-client, but ALLOWED_CRATES checks declared dependencies only. The client-tls feature of connectrpc brings rustls into mu-client and the check still passes. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I7: The event stream gives no event with a number at or below the last one."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The test named for I7 cannot fail without the guard. The resume asks the server for events from the next number, so resume_after_cut_connection never passes an event at or below the last one. As written, I7 is also false across a Reset, which sets the last number to 0. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The configuration fetch tries again"],"The first wait SHALL be 100 milliseconds, and each next wait SHALL be twice the wait before it."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? blocker 0.61 | No test fixes the wait that follows a failure during a running wait. config_failed, which D7 moves, counts that failure, so the wait after 100 ms is 400 ms. The requirement says it is twice the wait before it, which is 200 ms. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Scenario: A send with no answer"],"the answer of the send is a refusal, and its cause is the error of the limit"] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The test that covers the scenario A send with no answer is a_send_with_no_answer_is_refused, a unit test of a queue that does no IO. It cannot prove that PortalClient::send turns a stalled call into a refusal with NoAnswer. The test that proves this today, send_with_no_answer_is_refused, is removed together with reply_of. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"The source of `mu-cli` SHALL name only these parts of `mu-tui`: the run of the terminal client, its clock and the writer of a layout file."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The planned tests of the mu_tui allowlist pass only a plain path. Three imports are the edges a token scan misses: the group use mu_tui::{run, timed}, the glob use mu_tui::*, and the rename use mu_tui as tui. The existing scan reads a brace group as a separate stream. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: The transport is a trait that opens a stream of bytes"],"The stream is a boxed value that reads and writes as the Tokio traits state."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | D2 adds a second trait named Transport that opens a boxed byte stream, beside mu-core's Transport and ByteStream, with no mention of the clash or why the boxed stream type is not shared. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"#291 is first in the plan. A comment on #294 says that its sub-model `session` waits."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? should-fix 0.81 | The mitigation of the #294 risk rests on a comment on #294, but no task in tasks.md posts that comment or names #294. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I6: At most one wait of the configuration retry runs. Enforced: `crates/mu-client/src/config.rs` (new). Test: `one_wait_at_a_time`."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | I6 must hold over any order of hashes, fetch replies, failures and wait ends, but one_wait_at_a_time checks only one order. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The error is an enum with three kinds"],"The text of `NoAnswer` is `the server gave no answer in <n> s`, which is the text of `within` today."] | fixed | 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? should-fix 0.83 | The text of NoAnswer prints whole seconds, so the 200 ms limit of the relay scenario reads 'the server gave no answer in 0 s'. No scenario and no entry of Not covered names a limit under 1 s. |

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
