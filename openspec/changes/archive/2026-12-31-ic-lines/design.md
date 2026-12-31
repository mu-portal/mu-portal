# Design

## Context

See `proposal.md` for the reason. A search for the IC lines runs in `search_page` of `crates/mu-server/src/service.rs`. `search_dropping` in `crates/mu-core/src/journal.rs` calls the journal, and gives each line that it found to a drop test. The drop test in `crates/mu-core/src/rules.rs` runs the exclude patterns of the world of the line, outside the lock of the journal.

These facts shape the approach:

- A drop test sees one line. The new definition also needs the events around the line: the last sent line, the last connect or disconnect, the next connect, and the nearest lines with text.
- The journal finds the events of a world by their number, with the index `events_world`. No index holds the kind of an event, and a new index changes the format of the journal.
- A search with a word of 3 characters or more takes its rows from the index of the text, so its lines can be far apart.
- The rules accumulate over the layers outside the merge. Each other list of a layer replaces the list before it.

## Goals / Non-Goals

**Goals:**

- One place decides whether a line is IC, for both journals.
- The verdict of a line does not depend on the direction of the search or on the size of its page.
- Each read of the journal for the context has a limit.

**Non-Goals:**

- A stored mark for an IC line, or a new index of the journal.
- A verdict in a client. A client asks the server, as before.

## Decisions

### D1: A search reads the events around a line through the search of the journal

The test for the one stream `main` in `SearchRequest::takes` becomes a function that the window calls too. `LineKinds` gets the field `other`, which stands for each event that is no line of the three kinds, and the constant `EVERY`. `Journal::search` with `EVERY` and an empty query gives the events of one world, back or forward from a number, with a step. So the seam gets no new function, both journals work, and one contract test covers the new kind for each of them.

A new method `read_world_back` was the other option. It needs code in both journals and in each test double, and it does what `search` does.

### D2: A window holds the events around the line as small rows

The new module `crates/mu-core/src/ic.rs` holds one window for each world of a call. A window is a run of events with no gap. A row has the number, the time and what the event is: a connect, a disconnect, a login line, a sent line that is a scene command, another sent line, a line of `main` with text, an empty line of `main`, or another event. A row holds no text. `LineKinds::holds` says whether an event is a line of the game or a sent line.

The window grows in the direction of the search, in blocks of 1024 rows. It holds at least 500 rows of the world after the line that the search judges, or the rows up to the end of the journal. Before the line, it grows only while a question is open:

- The answer and the time after a login need the rows back to the first one that is older than the longer of the two times.
- If a connect, a disconnect or the end of the journal comes within the 500 rows, the line can be part of a login screen. Then the last connect or disconnect before the line decides, and the window grows back to it. After a disconnect, the line is text of a login, whatever comes after it. With no such event before the line, the line is text of a login if a connect comes within the 500 rows after it, also behind a disconnect. If none of the three comes within the 500 rows, the line is no part of a login screen.
- An empty line needs the nearest row of `main` with text on each side.

A question looks at most 20,000 rows away from its line on each side, which is the step of a call today. The window grows in whole blocks, so it can read up to 1,023 rows more on a side. If a line is not next to the window, the window starts again at that line. The verdict uses only the rows inside the limits, also if the window holds more, so it is the same in both directions. The limits are values that a test can set. A question that is still open at the limit gives: no sent line, a world that connected long ago, or no neighbor.

All windows of one call together read at most 100,000 rows. A call that passes this stops after its line and names it as the place of the next call, as a call that passes the time of the patterns does. So each call judges one line or more.

The window answers two questions with its rows, the place of the line and the values of the table `ic`: whether the line is text of a login or the answer to a command, and which lines with text are next to an empty line. It reads a block only when an answer needs it. A question to the journal for each fact was the other option. It reads the same rows several times, and it reads far back in a world with few connects.

### D3: The patterns run before the window

The drop test runs the exclude patterns and then the patterns of the rules with `ic`, as today outside the lock. Only a line that stays asks the window. For an empty line, the text of each neighbor comes with a read of one row, and the drop test and the window judge it as each other line. The test keeps the verdict of a neighbor for its number, so a run of empty lines asks one time.

All matches of a call share one guard for each world and one sum of the times, so the limits of 250 ms and 1000 ms hold for the neighbors too.

### D4: `Rules::ic` gives the rules that decide, as `Rules::styles` does

`Rules::ic` and `Rules::styles` share one private function, whose parameter is the test for the action. `Rules::ic` gives each rule with `ic`, and each rule with `stop` before the last one of them, with the name, the pattern, `stop` and `ic`. The walk takes the first match with `ic`, or ends at a match with `stop`. If a rule has both, its `ic` decides. The name of the rule names the pattern in a warning in the log, as `rules.<name>`.

`Rule::compile` refuses `ic` beside `until`. `only_styles` gets the name `keeps_streams` and becomes true also for a rule with only `ic`, so such a rule does not run when a line comes.

### D5: The table `ic` is a type of its own, and its list stays out of the merge

`IcFields` holds the three fields of a layer. The check of `commands` calls `check_name_items`, and shares the check of the length of one command with `check_name_commands`. The check of the two times shares the loop over the ranges with `check_quote_numbers`. `answer_ms` and `login_ms` merge as each other field. `commands` does not serialize into the merge. `accumulate_scene_commands` in `crates/mu-core/src/world/resolve.rs` joins the lists of the chain, from the most general layer to the character, and compares in lower case.

The value `Ic` of a resolved world holds the joined list and the two times, and `Ic::is_scene` says whether a sent line is a scene command. The merge library can join lists, but only for all fields of a layer at once, and `names.commands` must still be replaced.

`LayerOrigin` gets the variant `Several` for a value from more than one layer. Its text is the text of each origin with a comma and a space between them. So `mu world show` prints the source with the code that it has.

### D6: The session publishes the values, and a search asks for them

`Exclude` becomes `IcSettings`, with the quote values, the rules of D4, the value `Ic` and `match_kib`. `Portal::exclude` becomes `Portal::ic_settings`. A world that is not in the configuration gets the default value: no pattern, no rule, no scene command, and the default times. `ResolvedWorld::changes_from` counts a change of `Ic` as a live change, so a reload reaches a connected world.

### D7: The built-in types hold the lists and the rules

The tables in `crates/mu-core/src/world/types/` get `ic.commands`, the rule `mux-connect`, and `mux-ooc` for `aresmush`. `Quirks` gets a table with only `commands`, as `QuirkAntiIdle` has only `command`. `rhostmush` takes `mux-connect` and the scene commands from `tinymux`. `pennmush` has its own, with the hidden notice. Three scenarios that turn off each built-in rule by its name also name `mux-connect`.

### D8: What enforces each rule

Tests enforce each requirement. A test with a time appends its events with a given time through a test function of the journal in memory, and waits for nothing. Review alone enforces that the notices and the commands of the types agree with the sources of the servers, because the project does not own them.

### D9: Telemetry

The change adds no entry point, no exit point and no seam. The span of `SearchLines` covers the reads for the window. A pattern of a rule that fails writes the same warning to the log as an exclude pattern, with the world and with no text of a line. So the change needs no new span and no new metric.

## Risks / Trade-offs

- [A call reads more rows, so it takes longer] → A dense search reads each row about one time more. The example `ic_search_cost` measures the calls again, and the decision page gets the new numbers.
- [A search with a word finds lines far apart, and each one starts a new window] → A window starts with about 1,500 rows, and a line that the window drops starts one too. The limit of 100,000 rows for one call holds this, and a page can then have fewer lines than its limit. The example measures a word whose lines the window drops.
- [Another thread appends while a search runs] → A window that reached the end of the journal does not see the new events. The next search does.

## Migration Plan

No stored data changes, so no migration runs. An older build refuses the table `ic` and the field `ic` of a rule with another action, and its server then does not start. To go back, remove each table `ic` and each field `ic` of a rule from the files of the layers, and then start the older build.

## Requirement map

| Requirement | Decision |
|---|---|
| A login screen is not IC | D1, D2 |
| The first lines after a login are not IC | D1, D2 |
| The answer to a command is not IC | D1, D2, D5 |
| A sent line matches a scene command by its mark or its first word | D5 |
| An empty line is IC only between two IC lines | D2, D3 |
| A request can ask for only the IC lines | D2, D3, D6 |
| The exclude patterns of a world drop its lines | D3, D6 |
| A pattern that fails counts as no match | D3, D4 |
| The limits of a call count the lines that a pattern drops | D3 |
| The exclude patterns of one call have a time limit | D3 |
| The field ic of a rule is true or false | D4 |
| A rule with ic takes no until | D4 |
| The first rule with ic that matches decides | D4 |
| A rule is a match part and actions | D4 |
| The table ic sets what counts as an IC line | D5 |
| The items of ic.commands | D5 |
| The scene commands of the layers add up | D5 |
| The scene commands of the built-in types | D7 |
| A default rule finds each connect notice | D7 |
| A default rule finds the OOC talk of AresMUSH | D7 |
| Built-in types set only quirks and line rules | D7 |
| The tables of a layer | D5 |
| The line rules of the built-in types | D7 |
| Rules and scripts accumulate | D7 |
| Disable names rules and scripts apart | D7 |
| `mu world match` shows the streams of each line | D7 |

## Reuse

- The window in `crates/mu-core/src/ic.rs` (new) read through `Journal::search` of `crates/mu-core/src/journal.rs`.
- The walk over the patterns extends the drop test of `crates/mu-core/src/rules.rs`, with `MatchGuard` of `crates/mu-config/src/pattern.rs`.
- `Rules::ic` follows `Rules::styles` in `crates/mu-core/src/rules.rs`.
- The value `Ic` in `crates/mu-core/src/world/ic.rs` (new) follows `crates/mu-core/src/world/quote.rs`.
- The checks of the table call the shared parts of `check_name_items`, `check_name_commands` and `check_quote_numbers` in `crates/mu-core/src/world/check.rs`.
- The join of the lists follows `accumulate_rules` in `crates/mu-core/src/world/resolve.rs`.
- The table of a type follows `QuirkAntiIdle` in `crates/mu-core/src/world/layer.rs`.
- The way of the values to a search follows the exclude patterns: `crates/mu-core/src/session.rs`, `crates/mu-core/src/portal.rs` and `crates/mu-server/src/service.rs`.
- An empty line comes from `has_visible_text` in `crates/mu-config/src/ansi.rs`.
- The measurement extends `crates/mu-core/examples/ic_search_cost.rs`.

## Invariants

- I1: A search for the IC lines gives only lines of the game whose one stream is `main`. Enforced: `crates/mu-core/src/journal.rs`. Test: `a_search_for_ic_lines_reads_only_main`.
- I2: The IC lines of a journal are the same from the newest line and from the oldest line, and for each size of the page and of the step. A pattern that is off for the rest of a call is the one exception: the lines that it no longer judges depend on where the call starts. Enforced: `crates/mu-core/src/ic.rs`. Test: `each_way_to_search_gives_the_same_lines`, a property test that compares the calls with a simple model over all events.
- I3: No match and no verdict runs under the lock of the journal. Enforced: `crates/mu-core/src/journal.rs`. Test: `a_match_outside_the_lock`.
- I4: A question about a line looks at most 20,000 rows away on each side, and its last block can read up to 1,023 rows more. The reads for a call take at most 100,000 rows before its last line. Enforced: `crates/mu-core/src/ic.rs`. Test: `a_window_has_a_limit`, `a_call_has_a_limit_of_rows`.
- I5: The rules with only `ic` change no stream. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_rule_with_ic_changes_no_stream`.

## Not covered

- A login screen of more than 500 events: its first lines have no end of the screen in the window, so they can be IC. A screen in the journal of the owner has about 55 lines.
- A server that ended with no disconnect in the journal: the next login screen follows a connect, so its lines can be IC. The owner accepted it.
- A world with no stored login: its connect comes before its login screen, so only `ic.login_ms` takes the screen out. The typed login line is a sent line as each other.
- A clock that goes back by some time while lines come: a sent line behind an event that is older than the two times does not count, although it can still be the last one.
- A line of a scene farther than 20,000 events from an empty line: the empty line is not IC.
- A connect notice with a mark before the name, such as `GAME: `, and a notice that a game changed. A player adds a rule.
- A line that comes while a search runs: the next search has it.
- Many lines in one answer window: the test of each line walks over the lines before it again. A search over 20,000 lines in one window took 0.7 seconds on a laptop, and it holds no lock during the walk. A game does not send lines that fast.
