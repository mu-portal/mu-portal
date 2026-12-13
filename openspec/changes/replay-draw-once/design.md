# Design

## Context

See proposal.md for the reason. `event_loop` in `crates/mu-tui/src/run.rs` draws a frame before it waits for each message, so each replayed event costs one whole frame. `PortalClient::events` in `crates/mu-client/src/lib.rs` gives the replay and the live events as one stream of `ClientEvent`. It reads the first message of each `Subscribe` stream, the `Hello`, and drops its last sequence number after a comparison. `on_client` in `crates/mu-tui/src/update.rs` clears the panes at a Reset.

A scratch program outside the repository measured the cost on 2026-12-12. It gave synthetic game lines of three worlds to `update_at`, with `view` on a test screen of 160 by 50:

| Events | Draw after each event | Development build | Release build |
|---|---|---|---|
| 5,658 | yes | 32.7 s | 1.9 s |
| 5,658 | no | 0.23 s | 0.015 s |
| 100,000 | no | 4.1 s | 0.27 s |

One frame after the replay of 100,000 events took 6 ms in the development build. The numbers do not include the stream and the terminal. So the draws are the cost, and the work of `update` is small.

## Goals / Non-Goals

**Goals:**

- One value in the model says whether a catch-up runs. The loop, the handlers and `view` read it.
- The rule "does this message draw a frame" is a function that a test can call with no terminal.
- No test sleeps or reads the wall clock to decide a catch-up.

**Non-Goals:**

- No draw limit for live events. A burst of live lines still draws one frame for each event.
- No change of the server, of the `Subscribe` call or of the journal.

## Decisions

### D1: The stream reports a Reset only for the journal that it then reads

`ClientEvent::Reset` gets the fields `first_seq` and `last_seq`, and `ClientEvent::Resumed` gets the field `last_seq`. Each value comes from the `Hello` of the stream that gives the next events.

Today a change of the journal yields the Reset at the `Hello` of the old position, and then the client subscribes from 1. The flag `quiet_hello` swallows the second `Hello`. If the server restarts between the two with a memory journal, the last number of the first `Hello` belongs to a journal that is gone. A catch-up to that number can then wait with no end.

So the order changes. A stream from a later number can give the `Hello` of another journal, or of the same journal id with a lower last number. In both cases `Resume` forgets its journal, sets its last number to 0, drops the stream and yields nothing. The stream from 1 then always yields the Reset, because no journal is known. The flag `quiet_hello` goes away.

Alternative: keep the order and yield a second item for the second `Hello`. Rejected: the model then needs a rule for a Reset whose numbers change, and the flag stays.

### D2: The catch-up is one optional value of the model

A new file `crates/mu-tui/src/catch_up.rs` holds the struct `CatchUp`. Its fields are the first number, the last number, the number of the last event read, and the edit that the start ended. `Model::catch_up` is an `Option<CatchUp>`.

- A Reset to a journal with an event sets it. A Reset to a journal with no event removes it. Such a journal has `first_seq` 0. Its `last_seq` can be greater than 0 if an archive took its events, so the client reads `first_seq`.
- An event ends it if its number is equal to the last number or greater. The client compares with "or greater" so that no fault of a stream can leave the box on the screen while live events arrive.
- A `Resumed` sets the last number to its `last_seq`, and ends the catch-up if the client already read that number. With no catch-up, it starts none.
- A `Lost` changes nothing in it.

The catch-up always starts at the Reset and not at the start of the process. So a client whose stream never opens shows its layout and takes keys, as now. A paste during the width queries comes before the Reset, so the requirement "A paste during the width queries is one paste" stays true.

Live events need no rule of their own. The sequence numbers are one order for all worlds, and the stream sends them in that order. An event that a world sends during the catch-up has a number after the last number of the `Hello`. The server holds up to 1,024 of them for a client that still reads the backlog. If there are more, the server ends the stream after the backlog, and the client resumes with no Reset.

Alternative: a marker from the server at the live point. Rejected by the owner in #416, because the `Hello` already carries the number.

### D3: A wait of 100 milliseconds decides each frame of a catch-up

The start of a catch-up returns `Effect::Wait` for a new `Timer::Loading`, with the constant `LOADING_FRAME` of 100 milliseconds. Its end comes back as `Msg::Loading`. While the catch-up runs, `Msg::Loading` asks for the same wait again. A flag in the model keeps it to one wait at a time, as `TickWait` does for the tick.

`run::needs_frame(model, loading)` is true if no catch-up runs, or if the message was `Msg::Loading`. The loop draws only if it is true. So a key, a reply or an event during the catch-up draws nothing, and the next frame shows its effect within 100 milliseconds. The message that ends the catch-up draws, because the catch-up no longer runs.

A catch-up under 100 milliseconds never shows the box. If the stream stops, the wait still ends, so the box shows and follows a resize, a quit and a lost stream.

A wait that is still open at the live point ends later. It then draws one more frame and starts no new wait.

Alternatives:

- A frame after each 500 events. Rejected: a stream that stops between two frames shows an old count, and a small journal shows a flash of the box.
- A frame only when no event is ready. Rejected: it also changes how live events draw. The stream can also be empty for a moment in the middle of the replay, and then the log scrolls past in steps.

### D4: The input goes to its handlers, and the handlers drop it

The loop reads the terminal in the same `tokio::select!` as now. With no `biased`, it starts each poll at a random branch, so a stream that is always ready does not starve the terminal. Each input reaches `update`:

- `dispatch_key` checks the catch-up after the check of a screen under the minimum. It takes a key sequence through `Keymap::next` of the keymap of the panes, and a single key through `Keymap::get`. A key that gives `Next::Wait` adds its step and leaves an armed quit, as in the panes. Only the entries `quit` and `leader` run, through `run_key_entry`. The entry `leader` starts the wait of a sequence such as `leader q`, and it also leaves an armed quit. Each other key clears the waiting steps and cancels the quit.
- `on_paste` and `mouse_event` return with no effect, next to their checks of a small screen.

The check is in `dispatch_key` and not in `on_key`, because `on_key` first takes the late answers of the terminal. These answers arrive as keys, and they still must not reach the editor after the live point.

Alternative: stop reading the terminal until the live point. Rejected: the reports of the mouse then fill the input buffer of the terminal, which is a cause of #473, and the keys act after the live point.

### D5: The start of a catch-up leaves the edits as a small screen does

The mouse events of a catch-up are lost, so a drag never gets its release. `Model::shrink` in `crates/mu-tui/src/config.rs` already closes the modal and ends arrange mode, a drag, a selection and a key sequence. Its body moves to a method that `shrink` and the start of a catch-up both call. The start and the end of a catch-up both clear the waiting steps and cancel an armed quit, also one that `/quit` armed. So no key of the catch-up acts together with a key after the live point. The end also calls `Model::say_ended` with `the journal loaded again`.

A second Reset during a catch-up keeps the edit that the first one ended, so the notice still comes.

Alternative: end only the drag. Rejected: it is a second rule for the same case.

### D6: The box is a framed view with the line gauge of ratatui

`view` draws the box after the check of a small screen and before the layout. It draws no other part and sets no cursor. The box is 44 columns wide, or the width of the screen if that is less, and 5 rows high. So it fits in 40 by 8. Its rows inside the frame are the bar, the count, and one row for the hint of a quit or `disconnected`. The hint comes first, in the short form of `HintForm::Row`.

`list_frame` in `crates/mu-tui/src/view.rs` draws the frame and the title, in `modal-frame` and `modal-title`. `LineGauge` of `ratatui` draws the bar, with an empty label. The widget leaves one column free after its label. That column falls on the space between the frame and the text, so the bar is as wide as the text. The bar has `█` in `modal-title` for the full part and `░` in `modal-frame` for the rest. The count takes `modal`, and the last row takes `notice-warning`.

The count of all events is the last number less the first number plus 1. The count read is the number of the last event read, counted the same way. With no event read since the Reset, it is 0. So it needs no counter, and it stays right after a resume that skips dropped events. `CatchUp` clamps the ratio between 0 and 1, because `LineGauge` panics outside of it.

### D7: The documentation

`docs/src/content/docs/guides/client.md` gets the part "The loading of the journal" after "The smallest screen". It tells what the box shows, which keys act, that typed text and a paste are lost, and what happens with no server. `docs/src/content/docs/architecture/terminal-client.mdx` gets the part "The replay of the journal", which tells the rule of the frames and the live point.

## Enforcement

| Rule | Enforced by |
|---|---|
| The binary writes no line of the replay that is not in the last frame | `the_replay_is_drawn_once` in `crates/mu-cli/tests/client.rs` |
| A frame of a catch-up comes only after the wait | The property test of I3 |
| The end of the catch-up | The property test of I1, and tests in `crates/mu-tui/tests/update.rs` |
| Only `quit` acts | The property test of I2, and tests on the binary with a stopped stream |
| The client reads its input during the catch-up | `a_thousand_mouse_reports_during_a_catch_up` in `crates/mu-cli/tests/client.rs` |
| A Reset names the journal that the client then reads | Unit tests in `crates/mu-client/src/lib.rs` |
| The text of the guide and of the architecture page | Review alone. No test reads a documentation page |
| The time of a catch-up | The measurement of one task. No test reads a clock |

## Risks / Trade-offs

- [A user types during a short catch-up, sees no box, and the text is lost] → The time with no box is at most 100 milliseconds. The owner chose that keys do nothing.
- [The server is gone in the middle of a catch-up, and the user wants to read the lines] → The box says `disconnected`. The server brings the lines when it is back, and a quit works.
- [The wait of the box ends late because the loop is busy] → The stream, the replies and the terminal share one `select!` with a random start. The wait comes through the channel of the replies.
- [A test on the binary types before the live point, and its keys are lost] → The tests wait for a line of the replay on the screen first. A full run of the test suite shows the rest.
- [A very large journal still takes long in a development build] → 100,000 events take about 4 seconds, and the box shows the progress. #428 starts if a measured start is too slow.

## Requirement map

| Requirement | Decision |
|---|---|
| The client draws the replay of the journal once | D2, D3 |
| A box shows the progress of a catch-up | D3, D6 |
| Only quit acts during a catch-up | D4, D6 |
| The client reads its input during a catch-up | D4, D5 |
| A catch-up ends an edit on the screen | D5 |
| A catch-up goes on after a lost stream | D1, D2, D6 |
| A resume with no Reset starts no catch-up | D2 |
| The client follows the server | D2, D6 |
| A client resumes without a gap | D1 |

The main spec also holds "The top row shows the first list" and "The first press of a quit shows a hint". This change does not modify them. The new requirement "Only quit acts during a catch-up" names the exception, as "A small screen shows the hint of a quit" of `client-layout` does.

## Reuse

- `CatchUp` is a small state type with its own file, `crates/mu-tui/src/catch_up.rs` (new), as `Search` is in `crates/mu-tui/src/history_search.rs`.
- `Timer::Loading` and `Msg::Loading` follow `Timer::Tick` and `TickWait` in `crates/mu-tui/src/update.rs` and `crates/mu-tui/src/model.rs`, and `ended` in `crates/mu-tui/src/run.rs`.
- The branch of the keys follows the branch of a small screen in `dispatch_key` in `crates/mu-tui/src/update.rs`. It calls `run_key_entry` and `quit_key`, which the change of #422 made for this use.
- The end of the edits is the body of `Model::shrink` in `crates/mu-tui/src/config.rs`.
- The frame of the box is `list_frame` in `crates/mu-tui/src/view.rs`. The bar is `LineGauge` of the crate `ratatui` in `Cargo.toml`.
- The hint is `Model::quit_hint` in `crates/mu-tui/src/model.rs`.
- The relay that stops at a text extends `Relay` in `crates/mu-cli/tests/support/process.rs`.
- The property tests follow `no_input_acts_below_the_minimum` in `crates/mu-tui/tests/update.rs`.

## Invariants

- I1: Only a Reset starts a catch-up. It runs until the client read the last number that the newest first message gave, or until a Reset to a journal with no event. Enforced: `crates/mu-tui/src/catch_up.rs`. Test: `a_catch_up_ends_at_the_last_number` in `crates/mu-tui/tests/update.rs`, a property test over Resets, resumes, losses and events.
- I2: No input of a catch-up other than a quit changes the editor, the focus or the scroll position, and none gives an effect. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_input_acts_during_a_catch_up` in `crates/mu-tui/tests/update.rs`, a property test.
- I3: While a catch-up runs, no message but the end of the wait needs a frame. With no catch-up, each message needs one. Enforced: `crates/mu-tui/src/run.rs`. Test: `frames_during_a_catch_up` in `crates/mu-tui/tests/update.rs`, a property test.
- I4: At most one wait of the box is open at a time. Enforced: `crates/mu-tui/src/update.rs`. Test: `one_wait_of_the_box_at_a_time` in `crates/mu-tui/tests/update.rs`.
- I5: The numbers of a Reset come from the first message of the stream that gives the next event. Enforced: `crates/mu-client/src/lib.rs`. Test: `the_journal_changes_again_before_the_new_subscribe` in `crates/mu-client/src/lib.rs`.
- I6: No waiting step and no armed quit crosses the start or the end of a catch-up. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_key_crosses_the_live_point` in `crates/mu-tui/tests/update.rs`.

## Not covered

- The time of a catch-up. It depends on the machine and the build, so no test asserts it.
- A `Hello` that never comes, such as from a server that accepts the call and then stops. The client shows its layout or its last frame, as now, because no catch-up started.
- A large gap after a lost stream with no Reset. Each event draws a frame, as now. A gap is small in use, because the client opens the stream again within 5 seconds after the server is back.
- A mouse report that splits after its ESC during the catch-up. Its rest arrives as keys, and the catch-up drops them. After the live point, the fault of #473 stays.
- A wheel step that a layer binds to `quit`. It does nothing during a catch-up, because the mouse does nothing.
