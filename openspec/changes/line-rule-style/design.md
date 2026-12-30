# Design

## Context

The server runs the line rules one time, when a line comes, and stores the streams with the line (`crates/mu-core/src/rules.rs`, `crates/mu-core/src/session.rs`). The hash chain of the journal covers both. The client core `mu-model` turns the SGR codes of a line into `StyleRun` values, stores them in chunks, and gives a client pages of lines (`crates/mu-model/src/state/lines.rs`). The terminal client keeps a window of drawn lines for each pane (`crates/mu-tui/src/window.rs`).

`explore.md` holds the choices of the owner. The first one shapes the rest: the rules stay on the server, and each surface finds the text itself, in the client core.

Measured with `fancy-regex` in release mode on lines of 400 characters: one pattern finds all of its matches in 0.2 to 9 microseconds. A match that ends at the backtrack limit takes 16 milliseconds.

## Goals / Non-Goals

**Goals:**

- One finder that the server check, `mu world match --styles` and each client share.
- A changed rule acts on the lines that a pane already holds.
- A bad pattern costs a client one pause of about 1 second at most, and no more.

**Non-Goals:**

- To change what the server stores or when it runs a rule.
- To give the search view styles.

## Decisions

### D1: The client core finds the styles, and the store keeps only the style of the game

`mu-model` lays the styles over a line when it gives the line out, in a page and in a change with new lines. The chunks keep the runs of the game alone. So a changed rule needs no new parse and no second copy, and an older line follows the rule.

Other ways were a style that the server stores with the line, and a style that the server finds at each send, as it does for the names of players. The first needs a migration and fixes the look of old lines. The second leaves the lines on the screen as they are after a reload. The owner chose the client.

The match runs under the lock of the core. A page of the terminal client has 200 lines, so ten patterns take at most 18 milliseconds at the slowest measured cost, and less than 1 millisecond for a plain name. During a load, the core drops the lines of the journal from the change, so it matches only the lines of the pages that a client reads.

### D2: The pattern engine moves to `mu-config`

`mu-model` cannot depend on `mu-core`. So a new module `pattern` of `mu-config` takes what `rules.rs` holds today: the build of a regex with its limits, the trait `Guard` with `Watch`, `MatchGuard`, `RuleError`, `ErrorKind` and the cut of a long text. `MatchGuard` also gets the policy that `guarded_captures` of `player_names.rs` has today: an engine error turns the subject off, and the text of a panic does not go into the error, because it can quote the line. The name finder and the finder of the styles both call it. `mu-core` uses all of these from there, and `mu_core::rules` exports the public ones again, so its callers do not change. `fancy-regex` goes into the list of `mu-config` in `ALLOWED_CRATES`. The version stays the one of `[workspace.dependencies]`.

A copy of the engine in `mu-model` is the other way. Two copies of the limits can drift, and then `mu world match` lies about what a client does.

### D3: A module `line_style` of `mu-config` holds the rules, the checks and the finder

`LineStyle` holds a `mu_config::theme::Style`, `reset` and `on`. Its parser takes a color with `Color::parse` and an attribute as the theme does. It refuses `underline-color` and `leader`, because a line of the interface has neither, and it checks a group name against `Regex::capture_names`.

`StyleRule` is a name, a regex, `stop` and an optional `LineStyle`. `StyleRules` is the list with the `match_kib`. `StyleFinder` holds the `MatchGuard`. It gives for one plain text the spans in the order of the check, each with the bytes, the index of its rule and the style, and the errors. It takes all matches of one rule on one line inside one guarded call, so the limit of 250 milliseconds covers their sum. The loop over the matches also reads the time after each match, and ends when it passes the limit, so a line with many matches cannot hold the lock for longer. The texts of one rule on one line share no byte: a group in a lookaround can overlap an earlier one, and the finder joins the two. An engine error turns the rule off too, by the policy of D2, because each such line costs 16 milliseconds.

A pattern can stay just under each limit on every line, and a page then holds the lock for the sum. So the finder also adds up the time of each rule in one pass. A page is a pass. The new lines since the core last gave out its changes are a pass too, because the driver feeds up to 256 events, one step for each, before the screen gets a change. A page between two of these steps does not count in their pass. A rule that passes 1 second in a pass goes off, as `EXCLUDE_BUDGET` does for a search. The check comes after each line, so a pass can go over by one line. `mu world match --styles` has no such limit, because it holds no lock.

`Rule::compile` of `mu-core` calls the parser of `LineStyle` for the field `style`, adds the field to `FIELDS` and `ACTIONS`, and refuses it beside `until`. A rule keeps one struct field for each action, so #931 adds its own field and its own entry in the two lists. `RuleState::route_with` skips a rule that has neither `stream` nor `stop`, so a rule with only a style costs the server nothing.

### D4: `World` carries the style rules

`World` gets the field `line_styles`, a message with `match_kib` and the list of rules. A rule has `name`, `pattern`, `stop` and the style. The style is a map from each field, `reset` and `on` too, to its value as TOML text, and an empty map means no style. This is the form of the theme in `GetClientConfigResponse`. A map lets the one parser of a style read both. The fields come from `Style::values`. The two steps between a value and its text, which `Theme::to_reply` and `Theme::from_reply` hold inline today, become two helpers in `theme.rs` that both replies call.

The server builds the list one time for each configuration of a world: each rule with a style, and each rule with `stop` before the last of them. The value goes into `Published` of the session beside the quote values. So the comparison that exists today counts a change of the list, and each client asks for the worlds again.

A client that cannot read a rule, because the pattern does not compile or a field is unknown, counts it as a rule that failed (D7), and uses the other rules. A second rule with the name of an earlier one counts as such a rule too, because the finder turns a rule off by its name. A `match_kib` out of the range of the configuration counts as the nearest value in it. The server sends neither.

A client compiles a pattern that a server sent, and `fancy-regex` writes out each call of a group. Without a limit, the pattern `(a|b\g<1>c\g<1>)` takes seconds and much memory. So the builder of `mu_config::pattern` sets `max_prog_size` to 100,000 instructions, on the server too. A pattern of 40 KB with 3,000 lookaheads needs less than a fifth of it.

### D5: A record names the world whose rules apply

A line in a pane of many worlds holds only the label of its owner today, and a line of a script has the kind of a game line. So the record of a line gets an optional `WorldId`: the world, for an event of the kind line and the source game, and none for each other line. A lookup goes through `Session::moved`, so a world that got another id after a Reset keeps its styles.

### D6: Joined styles become plain runs

The core cuts the text at each end of a run and of a span. For each piece, it takes each field from the first span that sets it, applies `reset` to the run of the game, then the fields, and joins two equal neighbors. The result is a list of `StyleRun`, so the interface of a line keeps its shape, and each surface draws it with no new code. A text has at most one run for each character, as it has with the codes of a game.

The core matches the text that it shows. It has no control character and no hidden character. The TUI puts the style of the theme part `link` under the style of the line, so a color that a rule sets wins over the color of a link. The TUI reads the default color and an attribute that is off as not set, so these two leave the style of the link.

### D7: A failed rule goes off, for one world, with one warning

`mu-model` keeps one `StyleFinder` for each world. An error of the finder gives a warning notice with the name of the world and the text of the error. Only other style rules reset the finder. A connect does not, although it resets the line rules on the server: the pane still holds the line that failed, and the next read of the page would turn the rule off again with a new warning. A rule that is off gives no span, also not for the line that turned it off, so each read of a page gives the same result. The notice comes from `State::flush` for new lines and from the call `lines` for a page. The call wakes the driver only if an error came.

### D8: A number in `PaneInfo` tells a client to read its lines again

`PaneInfo` gets the field `styles`, a number that rises when the styles of lines in the pane can change: after other style rules, and after a rule goes off. The core marks each pane of the world, and each pane of an output with `worlds`. The terminal client keeps the number in its window, and drops its copies when the number differs, as it does for another look. The place of the reader does not move, because a style changes no width.

A change with the text of all lines is the other way. It can hold 100,000 lines for each pane, and a client shows a few of them.

### D9: A panic in a match does not run the hook of the terminal

The hook of `chain_panic_hook` restores the terminal and ends the client, also for a panic that `catch_unwind` catches. `Watch` sets a mark of the thread while a match runs, and `mu_config::pattern::in_match` reads it. The hook returns at once if the mark is set. A drop guard clears the mark, also after a panic. No other hook changes.

### D10: `mu world match --styles` uses the same finder

The flag takes the place of the streams, as `--names` and `--pages` do. The verb runs one `StyleFinder` over stdin and turns the bytes of a span into characters.

### What enforces each rule

Tests enforce each requirement, as `tasks.md` names them. `ALLOWED_CRATES` and `ALLOWED_EDGES` in `crates/mu-cli/tests/workspace_boundary.rs` enforce the edges of D2. The source rules in `crates/mu-cli/tests/source_rules.rs` check that the new field of D8 is an owned value. Review alone covers the pages.

### Telemetry

The change adds no entry point, no exit point and no seam. `ListWorlds` has its span. An error of a style is a notice of the client, as each other error of the client core is.

## Risks / Trade-offs

- [A slow pattern holds the lock of the core for up to 1 second and one line more] → the rule goes off after that line, and the warning names it.
- [An open pull request, #1031, edits `portal.proto`, `service.rs`, `crates/mu-cli/src/world.rs` and the configuration guide] → the code work starts after its merge.
- [The work on #997 edits `edge.rs` and `model.rs` in other places] → this change touches only the lines, `PaneInfo` and the window.
- [A color of 24 bits on a terminal with fewer colors] → it goes out as a color of the game does.

## Requirement map

| Requirement | Decision |
|---|---|
| A rule is a match part and actions | D3 |
| The action style is a table of fields | D3 |
| A rule with style takes no until | D3 |
| The field on chooses the text of a style | D3 |
| The styles of the rules follow the order of the check | D3, D4 |
| `mu world match --styles` shows the styles of each line | D10 |
| The form of a printed style | D10 |
| ListWorlds gives the style rules of a world | D4 |
| A change of the style rules counts in the watch | D4 |
| A line has a kind and no part of the theme | D1, D6 |
| A style of a rule changes only the fields that it names | D6 |
| The earlier rule wins each field | D6 |
| Only a line of the game gets the style of a rule | D5 |
| A change of the style rules changes the lines that a pane holds | D1, D8 |
| A pattern that fails turns its style off in the client | D3, D7 |
| The time of a style rule adds up over a page and over the new lines | D3, D7 |
| A failed rule stays off until the style rules change | D7 |
| A rule that the client cannot read is off | D4, D7 |
| A panic in a match does not end the client | D9 |
| Each part of the chrome has a style | D6 |

## Reuse

- The pattern engine `crates/mu-config/src/pattern.rs` (new) is the code of `crates/mu-core/src/rules.rs`, moved.
- The finder `crates/mu-config/src/line_style.rs` (new) follows `NameFinder` in `crates/mu-core/src/player_names.rs`.
- The policy for a failed pattern comes from `guarded_captures` in `crates/mu-core/src/player_names.rs`, and moves into `MatchGuard`.
- The limit of a pass follows `EXCLUDE_BUDGET` in `crates/mu-core/src/rules.rs`.
- The colors, the attributes and the text form of a style come from `crates/mu-config/src/theme.rs`.
- The text that a pattern sees comes from `plain` in `crates/mu-config/src/ansi.rs`.
- The way of the rules to a client follows the quote values: `crates/mu-core/src/session.rs`, `crates/mu-core/src/portal.rs`, `crates/mu-server/src/convert.rs`, `crates/mu-proto/proto/mu/v1/portal.proto` and `crates/mu-model/src/state/session.rs`.
- The joined runs in `crates/mu-model/src/state/line_styles.rs` (new) use the `StyleRun` of `crates/mu-model/src/edge.rs`.
- The new read of a window follows `set_look` in `crates/mu-tui/src/window.rs`.
- The flag follows `run_match_names` in `crates/mu-cli/src/world.rs`.

## Invariants

- I1: The text of a line is the same with and without style rules. Enforced: `crates/mu-model/src/state/line_styles.rs`. Test: `runs_cover_the_text`.
- I2: The runs of a styled line are in order, do not overlap, are not empty, and start and end at a character. Enforced: `crates/mu-model/src/state/line_styles.rs`. Test: `runs_cover_the_text`, a property test over texts, runs and spans.
- I3: A line with no matching rule has the runs that the game gave it. Enforced: `crates/mu-model/src/state/line_styles.rs`. Test: `no_span_keeps_the_runs`.
- I4: The style of a rule changes no stream and no stored event. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_style_changes_no_stream`.
- I5: A rule that is off runs no match until the style rules change. Enforced: `crates/mu-config/src/line_style.rs`. Test: `a_failed_rule_runs_no_more`.

## Not covered

- A hidden character inside a match: a client matches the text that it shows, and `mu world match` reads the text of stdin with its hidden characters. A game sends them seldom.
- A link: a field that a rule sets to `default` or `false` leaves the style of the theme part `link`, because the interface of a line does not tell such a field from one that is not set. The guide says so.
- A group with the name `line`: `on = "line"` means the whole line, so such a group cannot be chosen. The guide says so.
- The later lines of a capture of a rule with `stop`: the client does not follow captures, so a later rule still styles these lines.
- A rule that the server turned off for its streams: the client judges its patterns itself, so a rule with `stop` can be off on one side only.
- An older client or an older server: the field is optional, and the lines then keep the style of the game.
