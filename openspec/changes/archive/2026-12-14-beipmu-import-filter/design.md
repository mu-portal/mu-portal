# Design

## Context

`mu_core::import::beipmu::plan` reads the file and gives a `Plan`: the worlds in file order,
the notes and the counts of what no world takes. `part` builds each id, and a second equal part
gets `-2`. `mu world import beipmu` in `crates/mu-cli/src/world_import.rs` prints the notes,
splits off the worlds that exist, asks for pins, and sends one `AddWorld` for each world.
The rules of mu compile their patterns with fancy-regex through `rules::compile`, which sets a
backtrack limit.

## Goals / Non-Goals

**Goals:**

- Choose the worlds of an import by a pattern on their id.
- Give the reason of each warning about a login or an anti-idle line, with no value of the file.
- Show the character set of each world in the preview.

**Non-Goals:**

- A filter by the original BeipMU names, or a display name that keeps them.
- A filter of the notes about a server or of the counts of triggers.

## Decisions

### D1: The filter is a type of the import module of mu-core

`mu_core::import::Filter::new(include, exclude)` compiles each pattern, and
`Filter::retain(items, id)` keeps the items whose id the filter takes, and reports the patterns
with no match and the failed ones. A world is kept when no include pattern is given or one matches, and no
exclude pattern matches. The CLI only passes the flag values. The importer of TinyFugue can use
the same type later.

Alternative: the CLI matches with its own regex. Rejected, because mu-cli only composes.

### D2: The patterns use the regex rules of the rules, with no regard to case

`rules::compile` and a new `compile_folded` call one private builder that takes the case flag,
so both keep the same backtrack limit. `compile_folded` sets `case_insensitive(true)`. A pattern matches anywhere in the id: `^` and `$`
anchor it. A match that fails at run time, such as one past the backtrack limit, counts as no
match for an include pattern and as a match for an exclude pattern. A warning names the pattern
and the error of its first failure, and the pattern is not also reported as matching no world.
So a failure takes no world that the other patterns would not take.

Alternative: a glob. Rejected, because the owner asked for a regex.

### D3: The filter runs on the plan, after the ids

`Plan::retain(&Filter)` removes the worlds that the filter does not keep, and each note about one
of those worlds. It returns the count of the worlds left out and the patterns that matched no
world. The plan builds every id first, so the filter changes no id and a second import with
another filter gives the same ids. The notes about a server and the counts stay, because they
are about the file.

`run` builds the filter before it reads the file. A pattern that does not compile fails the
command with the flag and the error of the regex, and with no text of the file. After the plan
it calls `retain`, then prints `left out by the filter: 1 world` or `left out by the filter: <n> worlds` when n
is over 0, and one warning for each pattern that matched no world. A pattern matches a world
when it matches its id, whatever the other patterns do. An empty pattern matches every id. When
the filter leaves no world, the command prints the count, reaches no server and succeeds. The rest of the import sees only the kept
worlds, so a world left out gets no `exists` line, no pin question and no call.

### D4: Each note of no login and no anti-idle line carries its reason

`Note::NoLogin` and `Note::AntiIdle` get a `reason` field, an enum with no text of the file:

| Note | Reason | Text |
|---|---|---|
| no login | `Connect` is a quoted value that the import cannot read | `the connect string is not text that the import can read` |
| no login | the connect string has no line | `the connect string is empty` |
| no login | the character has no name | `the character has no name` |
| no login | a line holds `%PASSWORD%`, and `Password` is empty | `the character has no stored password` |
| no login | each other case | `no line of the connect string has a form that mu can take` |
| no anti-idle | `IdleString` is a quoted value that the import cannot read | `it is not text that the import can read` |
| no anti-idle | `IdleString` is empty or absent | `it is empty` |
| no anti-idle | it has a line break | `it has a line break` |
| no anti-idle | it holds a password of the character | `it holds the password` |
| no anti-idle | `IdleTimeout` is no number or over 1440 | `its time is no number or over 1440 minutes` |

The checks run in the order of the table, and the first that fails gives the reason. A refusal
of the password guard of D4 of the first import gives the last reason of no login, so the
warning does not tell where the password is.

### D5: The preview prints the character set of each world

Each line of `--dry-run` is `<id>: <host>:<port>[, tls], <charset>, login|no login`.

## Risks / Trade-offs

- [A warning says that the anti-idle line holds the password] → It tells only that the line holds
  it. The owner set both values, and the line goes into no file.
- [The counts of triggers include the characters that the filter leaves out] → The guide states
  it, and a later import of rules will take the same filter.

## Requirement map

| Requirement | Decision |
|---|---|
| The import makes one world for each character | D3 |
| A filter chooses the worlds by their id | D1, D2, D3 |
| The login comes from the connect string | D4 |
| The import takes the connection settings | D4 |
| A dry run writes nothing | D3, D5 |

## Reuse

- `rules::compile` in `crates/mu-core/src/rules.rs`, for the regex and its backtrack limit.
- `Plan`, `Note` and `part` in `crates/mu-core/src/import/beipmu.rs`.
- `run`, `report` and `preview` in `crates/mu-cli/src/world_import.rs`.

## Invariants

- I1: No warning holds a password or the text of a connect string or an anti-idle line (D4).
  Enforced: `crates/mu-core/src/import/beipmu.rs`. Test: `no_output_and_no_file_holds_a_password`
  with one world for each reason.
- I2: The filter changes no id (D3). Enforced: `Plan::retain`. Test: `the_filter_changes_no_id`.
- I3: A world that the filter leaves out reaches no server and gets no line of output (D3). Enforced: `run` in
  `crates/mu-cli/src/world_import.rs`. Test: `a_world_that_is_left_out_is_not_named`.

## Not covered

- A pattern on the BeipMU names. The owner chose the ids.
- A way to see which patterns matched which world, past the warning for a pattern with no match.
  The dry run shows the result.
