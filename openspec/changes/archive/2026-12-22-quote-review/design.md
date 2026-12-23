# Design

## Context

See `proposal.md` for the reason, and `explore.md` for the choices of the owner. Four facts of the code shape this design:

- The core makes the texts of a quote in one function, `quote` in `crates/mu-model/src/quote.rs`. `Core::quote` sends them, and `Core::quote_plan` counts them. Both call that function, so the counts are always those of the send.
- The client gives the core the prefix that it shows. The plan carries the prefix of the world, so that the client has a first value. The function `follow_search` in `crates/mu-tui/src/update.rs` asks for the plan again after each change.
- The review step of `crates/mu-tui/src/search_view.rs` puts copies of the marked lines in the place of the lines of the view, and it keeps the lines of the view in `Behind`. Each row on the screen comes from a `Shown`, which holds a `FoundLine`.
- The marks are a map from the event of a line to the line. The review step sends the marks and not its rows.

## Goals / Non-Goals

**Goals:**

- The rows that the review step shows are the texts that go.
- The rules of the header and the footer are in the core, so a later client gets them with no copy.

**Non-Goals:**

- A general list of texts around a quote. There is one header and one footer.
- A change of the paced send.

## Decisions

### D1: Two fields of the table `quote`

`QuoteFields`, `QuoteFile` and `Quote` of `mu-core` get `header` and `footer`, two texts. The defaults, the list `FIELD_PATHS` and `mu world show` get them too. The merge of the layers needs no change, because it replaces a text whole. `QuirkQuote` does not get them, so a built-in type that sets one does not load.

The prefix has at most 64 characters and the two new fields 256. A header is a sentence and not a command, so 64 characters are too few. The limits and their check are in `mu-config`, because `mu-core` checks the configuration, `mu-model` checks a quote, and both use that crate:

```rust
/// The most characters of the prefix of a quote.
pub const QUOTE_PREFIX_MAX: usize = 64;
/// The most characters of the header and of the footer of a quote.
pub const QUOTE_END_MAX: usize = 256;

/// Why a text around a quote is refused.
pub enum QuoteTextError {
    /// The text has this count of characters, which is too high.
    Long(usize),
    /// The text holds a control character.
    Control,
}

pub fn check_quote_text(text: &str, most: usize) -> Result<(), QuoteTextError>;
```

Today `mu-core`, `mu-model` and `mu-tui` each hold the limit of the prefix, and the first two each hold its check. This change removes these copies. The messages of the prefix stay as they are.

A header has no line break, because a control character is refused. A header of several lines needs the line break of the world and a place in a group, and the owner did not ask for it.

### D2: Two fields of the message `QuoteValues`

`header = 5` and `footer = 6`, both `string`, and empty means none. `quote_values` in `crates/mu-server/src/convert.rs` fills them. An older server sends none, so a new client shows none. The equality of `Quote` compares them, so a reload counts a change of them as a change of the list.

### D3: The client gives the header and the footer with each quote

A new type of `crates/mu-model/src/edge.rs` holds both texts:

```rust
/// The texts around the lines of a quote. An empty text means none.
pub struct QuoteEnds {
    pub header: String,
    pub footer: String,
}
```

`Core::quote` and `Core::quote_plan` take a `QuoteEnds` after the prefix. `QuotePlan` gets the field `ends` with the texts of the world. This is the way of the prefix, for the same reason: what the client shows is what goes, also after a reload of the configuration during the review step.

Two flags, such as `keep_header`, were the alternative. Then the core sends the text of the world at the time of the send, and the player can send a text that the review step did not show.

The type has names for its two texts, because two more `String` arguments beside the prefix are easy to swap.

### D4: The core puts them around the groups

The function `quote` checks the limits of both texts where it checks the prefix, and it calls `check_quote_text` of D1 for all three. One variant of `Refusal` takes the name of the text and the `QuoteTextError`, in the place of the two variants of the prefix. It then makes the groups as before. After that it puts the header before the first text and the footer after the last text, each with the prefix. `Quote::lines` counts each one as a line.

So the rules of the groups do not see the header and the footer. The escape does not see them either. A quote with no line to send is refused before this step, so a header never goes alone.

A quote has at most 1002 texts, and a paced send takes 10,000.

### D5: A row of the review step knows what it is

`Shown` holds a `Source` in the place of its `FoundLine`:

```rust
enum Source {
    Line(FoundLine),
    Header,
    Footer,
}
```

`Shown::line` gives the line, or none for the header and the footer. `SearchView::lines` and `SearchView::selected_line` use it. Outside the review step each row is a `Line`, so the finds, the ranges and the marks work as before.

A `FoundLine` with a made-up event number was the alternative. Each reader of an event number would then have to know that number.

The part of a header row has one span with the style `modal-filter`. The view has no theme, so `ShownRow` says whether the row is a line of the journal, and `draw_found` in `crates/mu-tui/src/view.rs` gives the other rows the style `styles.filter`. `modal-selected` goes on top of it, as for each row. No theme part is new.

### D6: The view keeps the header and the footer of the open review step

`SearchView` gets `ends: Option<QuoteEnds>`. `review` sets it to none, so each opening starts with the texts of the world. `take_quote`, which asks for the plan, and `quote`, which the send reads, give the core the ends with the lines and the prefix. If the prefix or the ends are none, `follow_search` first asks for a plan to learn the value of the world. `set_plan` takes the ends of the first plan and adds a row for each text that is not empty. The header goes in front of the rows, so the place of the selected row moves down by one, and the oldest marked line stays selected.

`fit` keeps the selected row on the screen. If the rows fit, the header shows. If not, Up brings it in.

### D7: `search-mark` drops a row

`SearchView::mark` calls the new function `drop_row` in the review step. For a line it removes the mark of its event. For the header or the footer it empties that text of `ends`. Then:

1. If no mark is left, it calls `end_review`, which brings the lines of the view back.
2. Otherwise it removes the row, selects by the rule of the spec, and sets `plans`, so that `follow_search` asks for the new counts.

The help text of the entry `search-mark` in `crates/mu-tui/src/registry.rs` gets the words for the review step. The entry, its key and its context do not change.

A new entry, such as `search-quote-drop`, was the alternative. It needs a key of its own, and the player already knows Ctrl+T as the key that takes a mark away.

### D8: No migration step

The rule on migrations in `docs/src/content/docs/contributing/stored-data.md` covers the configuration files, and this change alters their format. The four items of that rule:

1. The migration: there is no step. The old format is a `quote` table with no `header` and no `footer`. It is good in the new format with the same meaning, and no value is lost. So `find` of a step in `crates/mu-server/src/migrate.rs` would have nothing to find.
2. The library: none, for that reason.
3. The copy of the journal: none, because the journal does not change.
4. The test with old data: `a_game_with_its_own_escape` and `a_character_turns_the_groups_off` in `crates/mu-cli/tests/world_config.rs` load files with a `quote` table of the older build. They stay as they are and must pass.

An older build refuses a file with a new field. The rule supports no downgrade.

### D9: No new span and no metric

The change adds no entry point, no exit point and no seam. Each text goes through the paced send and the call `Send`, which have their spans.

### D10: The documents

- `docs/src/content/docs/guides/configuration.md`, the part "Quotes of the log": the two fields, that they are sends of their own, that the escape table does not apply, the count of the values that `mu world show` prints, and the fields that no built-in type sets. The row of `quote` in the table of the fields names them too.
- `docs/src/content/docs/architecture/server-and-clients.mdx`: the list of the quote values that `ListWorlds` gives.
- `docs/src/content/docs/guides/client.md`: the part "The review step" and the sentence about the keys that do nothing, the row of `search-mark` in the table of the entries, and the row of `modal-filter` in the table of the theme.
- `docs/src/content/docs/guides/commands.md`: the description of `search-mark`.
- `docs/src/content/docs/glossary.md`: an entry "quote" that also says what its header and its footer are.

## Risks / Trade-offs

- [A header on a world with no prefix runs as a command of the game] → The configuration guide says so beside the fields. The same holds for each quoted line today.
- [A player holds Ctrl+T and drops more lines than wanted] → Esc goes back, and the lines can take a mark again. No text goes without Enter.
- [`device-pairing` edits `portal.proto` and `guides/client.md` at the same time] → The two changes edit other parts. The change that merges second repairs a conflict.
- [Two more sends make a quote with a long wait slower] → The player drops the header or the footer for one quote, or sets a shorter wait.

## Requirement map

| Requirement | Decision |
|---|---|
| A key marks a line of the game | D7 |
| A key opens the review step | D5, D6 |
| The review step names what goes to the game | D3, D4, D6 |
| Enter in the review step sends the quote | D3, D6, D7 |
| The review step moves with the selection | D6 |
| Esc drops an open range and leaves the review step | D7 |
| A key drops a row in the review step | D7 |
| A drop selects a marked line | D7 |
| The review step closes with its last marked line | D7 |
| The review step shows the header and the footer | D5, D6 |
| A quote says its counts before it goes | D3, D4 |
| A quote can have a header and a footer | D3, D4 |
| A header and a footer have limits | D4 |
| The fields of the tables names and quote | D1 |
| The table quote sets how a world takes a quote | D1 |
| A later layer replaces a field of quote | D1, D8 |
| The quote values of the built-in types | D1 |
| The header and the footer of a quote | D1 |
| ListWorlds gives the quote values of each world | D2 |
| A reload applies the quote values of a changed world | D2 |

## Reuse

- The fields, the check and the default of the table `quote`: the field `prefix` in `crates/mu-core/src/world/layer.rs`, `crates/mu-core/src/world/check.rs`, `crates/mu-core/src/world/quote.rs` and `crates/mu-core/src/world/resolve.rs`.
- The output of `mu world show`: the arm of `quote.prefix` in `crates/mu-cli/src/world.rs`.
- The values for a client: `quote_values` in `crates/mu-server/src/convert.rs` and the message in `crates/mu-proto/proto/mu/v1/portal.proto`.
- `QuoteEnds`: the prefix of `QuotePlan` in `crates/mu-model/src/edge.rs`, which goes to the client and comes back the same way.
- The limits and the check of the three texts: `crates/mu-config/src/quote_text.rs` (new), after `crates/mu-config/src/reply_form.rs`, which holds the limit of a text that the server and the client check.
- The refusals of a header and a footer: `Refusal` in `crates/mu-model/src/quote.rs`.
- The send: the paced send in `crates/mu-model/src/texts.rs`, with no change.
- The drop of a row: `end_review` and `take_quote` in `crates/mu-tui/src/search_view.rs`.
- The style of a header row: `styles.filter`, which `crates/mu-tui/src/view.rs` uses for `no prefix`.
- The tests: the helpers `reviewed` in `crates/mu-tui/tests/search_view.rs`, `aria` and `Case` in `crates/mu-model/tests/quote.rs`, `with_quote` in `crates/mu-cli/tests/world_config.rs`, and `quote_of` in `crates/mu-cli/tests/worlds.rs`.

## Invariants

- I1: The plan of a quote gives the counts of the texts that go, for each header and each footer. Enforced: `crates/mu-model/src/quote.rs`. Test: `the_plan_counts_the_texts_of_the_quote` in `crates/mu-model/tests/quote.rs`, whose cases get a header and a footer.
- I2: The texts between the header and the footer are those of the same quote with none. Enforced: `crates/mu-model/src/quote.rs`. Test: `a_header_and_a_footer_change_no_other_text` in `crates/mu-model/tests/quote.rs`.
- I3: After a drop, a marked line is selected or the review step is closed. Enforced: `crates/mu-tui/src/search_view.rs`. Test: `each_drop_selects_a_marked_line_or_closes_the_review_step` in `crates/mu-tui/tests/search_view.rs`, which drops each row from each start of a review step with no text, only a header, only a footer, and both. It draws the screen after each drop.
- I4: The header and the footer that go are those that the review step shows. Enforced: `crates/mu-tui/src/search_view.rs`. Test: `the_configuration_changes_during_the_review_step` in `crates/mu-tui/tests/search_view.rs`.

## Not covered

- A header or a footer that holds only white space. It goes to the game as it is, because the player wrote it.
- A header that the game reads in a way that the player did not expect, such as a wrong color code. mu does not know the code of a game, and the player reads the text in the review step.
- A header, with its prefix, that is longer than the buffer of the game. The limit of 256 characters is far below the buffer of each built-in type.
- A paced send that stops after the header went. The game then shows a header with no footer. The notice of the stop gives the counts, as for each quote.
- The groups, the wait and the escape after a reload during the review step. The core uses the values of the time of the send, as before this change.
