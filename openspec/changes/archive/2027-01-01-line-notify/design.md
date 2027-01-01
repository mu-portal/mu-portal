# Design

## Context

See `proposal.md` for the reason. The page `decisions/path-of-a-line` calls a notification a reaction: it runs one time at most, after the view of a new line, and never for an older line.

These facts shape the approach:

- `RuleState` in `crates/mu-core/src/rules.rs` judges each line of the game. It skips a rule that can change no stream. The pass over the older lines in `crates/mu-core/src/judge.rs` uses the same state.
- The journal stores an event and then sends it to the live subscribers. A subscription reads the backlog from the journal and the rest from the live channel. `Event::streams` is the precedent for a field that is no part of the stored event.
- `Sight` in `crates/mu-model/src/state/sight.rs` knows the panes that show their newest row, the focus of the window, the last use and the read positions of the other clients. A Reset of the streams clears its list of the unseen events.
- The client core has one timer, `next_end`, and gets a tick at that time. It has a queue that the client empties, `take_pictures`, which a part of the state announces.
- The probe in `crates/mu-tui/src/probe.rs` frames the answers that start with ESC `[` and ESC `_`, and knows no answer that starts with ESC `]`.

## Goals / Non-Goals

**Goals:**

- The server finds a match one time, and each client decides about it alone.
- Each time of a test comes from the clock of the test.
- A native app needs no code of the terminal client for its notifications.

**Non-Goals:**

- A call from a client to the server, or a message between clients. The read positions carry what the other clients need.
- A new stored value.

## Decisions

### D1: The ways are a small set type in `mu-config`

`Ways` holds three truth values, `notice`, `bell` and `desktop`, and `Way` names one of them. The server, the configuration and the client core all need it, and each of them depends on `mu-config`. `Ways` joins with another set, takes out the ways that a device turns off, and prints the names in the fixed order with commas. A list of texts in each crate was the other option. It needs the order and the names in several places.

### D2: A rule with `notify` runs in the walk that finds the streams

`Rule::compile` reads `notify`, and `FIELDS` and `ACTIONS` get the name. `Route` gets the field `ways`. The walk also runs a rule that has only `notify`. `apply` tells the walk whether the line starts a match or belongs to an open capture, and only a start adds the ways of the rule.

`notify` takes a text or a list of texts, as `stream` does. One function reads both, `texts`, which comes out of `templates`.

An open capture of a rule with only `notify` goes on over a reload, so its later lines do not notify. A reload has two ways. If the fingerprint changes, the pass over the older lines builds the state again. It runs these rules too, and ignores the ways. If the fingerprint stays the same, `RuleState::follow` carries the captures. Today it pairs the rules that decide a stream by their place. For a rule with only `notify`, it finds the rule with the same name and the same match part in the new rules. The cost is one more pattern for each such rule in a pass. The fingerprint of the rules does not hold `notify`, and it leaves out a rule with only `notify`, because neither changes a stream. So a change of `notify` starts no pass and sends no Reset.

### D3: The live event holds the ways, and the stored event does not

`NewEvent` and `Event` get the field `ways`, as they have `streams`. The session fills it from the route of the line. The journal in memory stores the event with an empty set and sends it with its ways. The journal file writes no column for it, and its hash does not cover it. Each read gives an empty set.

The schema message `Event` gets a repeated enum field with the ways. An older client does not read it, and a newer client skips a value that it does not know. A separate message for a notification was the other option. It needs its own order and its own rule for a lost connection, and the client then has to find the line for it.

### D4: The waiting lines are a part of the client core

The new module `crates/mu-model/src/state/notify.rs` holds the lines that wait and the time of the last notification of each world. A waiting line has its world, its number, its streams, its text, its ways, its time of arrival and a mark for a seen line. The module knows neither the clock nor the focus, as `Notices` does not, so its caller gives both.

A line counts as seen in one of two ways:

- `look` of the state finds that a visible pane shows its streams, while the rules of `[seen]` let a line count. The same function decides for the unseen marks. A seen line stays seen.
- The read position of the person in one of its streams covers its number, for the same journal.

The line keeps its own mark for this, because a Reset of the streams clears the list of `Sight`, and that list has a limit. When a replay gives the event again with other streams, the waiting line takes them.

### D5: One function decides when a world notifies

A world is due at the later of two times: 2 seconds after its oldest waiting line came, and 10 seconds after its last notification. At that time, the lines whose wait is over leave the queue. The function drops the seen ones and the ones with no way left after the table `[notify]`. If any line stays, the newest one gives the text, the others give the count, and all of them give the ways.

Each move of the clock and the end of each load ask the function. `next_end` gives the earlier of the end of a notice and the next due time. While a journal loads, the panes do not draw and the seen marks stand still, so the queue waits for the end of the load. Then `look` runs first. If the clock goes back, the times of the queue move back with it, as the last use does.

If a world leaves the list, its waiting lines go. The time of its last notification stays until the 10 seconds end, so a world that comes back keeps the limit. A world that gets another id takes its lines and its time along. Another journal empties the queue, and an older copy of the same journal drops the lines after its end.

### D6: The text comes from the text of the game, and not from a row of a pane

A pane shows U+FFFD for a control character. A notification leaves the character out, because the mark helps nobody there. So the function walks the text with `walk` of `crates/mu-config/src/ansi.rs` and a sink of its own. Today `walk` writes U+FFFD for a control character before the sink gets it, and the sink cannot tell it from a U+FFFD of the game. So the trait `Sink` gets a method for a control character, whose default adds U+FFFD as today. The sink of a notification adds nothing there. A tab is a space in both, and a U+FFFD of the game stays. Then `hidden_in` finds the hidden characters, as for the panes. A character is one Unicode scalar value, as in the limits of the other texts. At the moment of the notification, the name of the world joins the text.

### D7: The core shows the notice, and the client does the rest

`take_notifications` gives the notifications that wait for the client, each one time, as `take_pictures` does. A new part of the state says that some wait. Each has the id and the name of the world, the text, the count and the ways. The core itself shows the way `notice`, so each client gets it with no code:

- The text with the name of the world goes to the statusline with no owner. Such a notice shows with each current world.
- The text alone is a kept notice of the world. A kept notice gets a mark that says which outputs take it. For a notification, these are the outputs whose `show` holds the name `notices` itself, and an output `notices` with no `show`. A pattern such as `*` does not count, because such an output already shows the line of the game. After a Reset, the line comes back by the same mark.

### D8: The terminal client writes the sequences in one module

The new module `crates/mu-tui/src/notify.rs` holds the query, the form of its answer and the bytes of each way. It gives bytes and writes nothing. The update turns each notification into one effect with its bytes, and the loop writes them between two frames, as it writes the clipboard. The number in the id of OSC 99 counts up in the model.

The text holds no control character. A valid name of a world holds none and starts with a letter, but the client does not check a name that the server sends. So the module leaves out each control character and each hidden character, and the text of OSC 9 starts at its first ASCII letter. Then no text can end a sequence early, and a name such as `4;1;50` cannot be a progress bar.

### D9: The probe learns one more kind of answer

The query goes before the query of the device attributes, in the one write of the probe. The framer gets a third kind of sequence, which starts with ESC `]` and ends with ESC `\` or BEL. An answer with the id `mu` sets a fact in `Outcome`. Another one is dropped.

If the time of the probe ends inside such an answer, its bytes stay in `Outcome::open`, and `LateReplies` takes the keys of the rest, as it does for a cut graphics answer. The rest ends with Alt+`\`, or with Ctrl+G for a BEL. It also ends after 256 characters, so an answer with no end does not take more of what the player types. Such an answer came too late, so it sets no fact. `Skip` gets a state for a sequence of this kind that passes the limit of the framer, and it ends at the same two ends. Alt+`]` from the player during the probe stays a key, because the next sequence ends the open one as broken.

### D10: The table `[notify]` follows `[time-dividers]`

The layer gets a table with three optional truth values and no unknown field. The store merges it, the reply of the client configuration gets a message for it, and `mu config show` prints its defaults for an older server. The core keeps the value as `Ways`.

### D11: `mu world match --notify` prints the route

The verb runs the same walk as with no flag, and prints `Route::ways` in the first field. Clap refuses the other three flags beside it.

### D12: What enforces each rule

Tests enforce each requirement. The tests of the core give it the time and the input, so they wait for nothing. Tests on the built binary read the bytes that the client writes to a pseudo terminal. The owner looks at a real notification in Rex on macOS, because the project does not own the terminal.

### D13: Telemetry

The change adds no entry point, no exit point and no seam. The match runs inside the span of the read of a connection. A rule that fails writes the same script error as today. The client sends no telemetry. So the change needs no new span and no new metric.

### D14: The architecture model

The part `reactions` stays planned for a command and a timer. Its description says that a notification exists, and the relation to the API and the one to the client become built. The view of the path of a line takes the new state.

## Risks / Trade-offs

- [A terminal shows nothing for the sequence that the client chose] → The client cannot find out. The guide says which terminals document which sequence, and tells the user of tmux to add `bell`.
- [Two places hold what is seen] → The waiting line uses the routing and the rules of `Sight`, and only the mark is its own. I3 holds the two together.
- [A game sends many lines that match] → The player gets at most one notification in 10 seconds for each world. The queue has no limit in number, but outside a load a line stays in it for 12 seconds at most.

## Migration Plan

No stored data changes, so no migration runs. An older build refuses `notify` in a rule with another action and the table `[notify]`. To go back, remove both from the files, and then start the older build.

## Requirement map

| Requirement | Decision |
|---|---|
| The field notify is a list of ways | D1, D2 |
| A line has the ways of each rule that applies | D2 |
| A capture has ways only on its first line | D2 |
| `mu world match --notify` shows the ways of each line | D1, D11 |
| A rule is a match part and actions | D2 |
| The table notify turns each way off | D10 |
| The fields of a client layer | D10 |
| mu config show prints the defaults of a table that the server does not send | D10 |
| An info notice shows in the statusline | D7 |
| The alert bar and the statusline notice belong to a world | D7 |
| A line stays in the output where it arrived | D7 |
| Only a new line has ways | D3 |
| A line waits two seconds before it notifies | D4, D5 |
| A world notifies one time in ten seconds | D5 |
| A way that is off does not count | D5, D10 |
| A waiting line follows its world | D4, D5 |
| The text of a notification is safe and short | D6 |
| The way notice shows in the statusline | D7 |
| The line of the notice goes to an output for the notices | D7 |
| The way bell rings the terminal | D8 |
| The client asks the terminal for OSC 99 | D9 |
| The way desktop writes one notification | D8 |
| The client core gives each notification one time | D7 |
| The sub-models of the terminal client keep their fields private | D4 |

## Reuse

- `Ways` in `crates/mu-config/src/ways.rs` (new) follows the small types of `crates/mu-config/src/layer.rs`.
- The action follows `stream` in `crates/mu-core/src/rules.rs`, and shares `texts`, the reader of a text or a list of texts.
- The field of the event follows `streams` in `crates/mu-core/src/event.rs`, and its way to a client follows `crates/mu-server/src/convert.rs`.
- The queue in `crates/mu-model/src/state/notify.rs` (new) follows `crates/mu-model/src/state/notices.rs` for its times and `crates/mu-model/src/state/pictures.rs` for the queue of the client.
- The seen rule uses `crates/mu-model/src/state/sight.rs`.
- The text uses `walk` of `crates/mu-config/src/ansi.rs` and the function of `crates/mu-model/src/hidden.rs`.
- The table follows `TimeDividersTable` of `crates/mu-config/src/layer.rs`, through `crates/mu-server/src/store.rs`, `crates/mu-model/src/configure.rs` and `crates/mu-cli/src/config_verb.rs`.
- The sequences in `crates/mu-tui/src/notify.rs` (new) follow `crates/mu-tui/src/kitty.rs`, with the crate `base64` of the workspace.
- The query and its answer extend `crates/mu-tui/src/probe.rs` and `crates/mu-tui/src/model/late_replies.rs`.
- The flag follows `run_match` in `crates/mu-cli/src/world.rs`.

## Invariants

- I1: An event that a journal reads has no way. Enforced: `crates/mu-core/src/journal.rs`, `crates/mu-core/src/journal/file.rs`. Test: `the_journal_keeps_no_way`, a contract test for both journals.
- I2: A change of `notify` changes no fingerprint of the rules. Enforced: `crates/mu-core/src/rules.rs`. Test: `notify_is_no_part_of_the_fingerprint`.
- I3: A line that the player saw on this client, so that it gives no unseen mark, gives no notification. Enforced: `crates/mu-model/src/state.rs`. Test: `the_player_looks_at_the_pane`.
- I4: Two notifications of one world are at least 10 seconds apart, and each waiting line counts in one notification at most. Enforced: `crates/mu-model/src/state/notify.rs`. Test: `each_line_counts_one_time`, a property test over lines, times and seen marks.
- I5: The text of a notification holds no control character and at most 200 characters before the count. Enforced: `crates/mu-model/src/state/notify.rs`. Test: `the_text_is_safe_for_any_line`, a property test.
- I6: The time of the probe can cut an answer to the query of OSC 99 at any byte, and no byte of the answer reaches the editor. Enforced: `crates/mu-tui/src/model/late_replies.rs`. Test: `an_osc_answer_cut_at_each_byte`.

## Not covered

- At the moment of its connect, or with too many live events for it, a client can read a new line from the journal. Then the line has no way, and the client does not notify.
- While a journal loads, no notification shows. The wait of each line lasts until the end of the load.
- A terminal that answers the query of OSC 99 after 500 milliseconds gets OSC 9. The documents of kitty and foot, which know OSC 99, also give OSC 9.
- A client that starts again in the same window of a terminal uses the same ids of OSC 99 again. Its notification can replace one of the client before it.
- A client keeps the newest 100,000 lines of the notifications of a world, as many as a pane holds. After a Reset, an older one does not come back.
- The lines that wait have no limit in number. While a journal loads, their wait has no limit in time, so a hostile `mu` server can fill the memory of the client.
- The 10 seconds count for each world. A hostile `mu` server can list many worlds, and each of them can notify.
- If an answer about OSC 99 that the probe cut goes on for more than 256 characters, the rest reaches the editor.
- A matched line with no text, such as an empty line, gives a notification with only the name of the world.
- The cut at 200 characters can fall inside a character that the screen joins from several ones, such as some emoji.
- A terminal that shows no notification, and a desktop that hides it, such as in a focus mode.
