# Design

## Context

The code of each scenario is merged. See proposal.md for the four places.

## Goals / Non-Goals

**Goals:** the four specs say what `mu` and its CI do.

**Non-Goals:** a change of behavior, and a change of a scenario that issue #1130 does not name.

## Decisions

### D1: The code decides the text

Each new or changed text states what the merged code does. The proposed text in a comment of a follow-up issue is a draft.

### D2: The entry-view requirement takes a new name

OpenSpec refuses a delta that changes the title of a scenario inside a modified requirement. So the delta removes "The filter ranks the entries that match" and adds "The filter shows the matches in one ranked list" with the same text. The other way is to keep the old title, which says the opposite of what the scenario shows.

### D3: The delay sentence is checked by review

A test enforces the step and the task of the slow-connect run. Review alone enforces the length of the delay, 100 ms (`DELAY` in `crates/mu-server/src/slow_connect.rs`), and that the feature delays only the connect step. The owner agreed on 2026-12-30 to review alone for the last step of the scenario. A test of the delay would sit in `mu-server`, and the slow-connect run of CI covers only `mu-cli`.

### D4: The test takes the name of the new title

`case_does_not_matter` becomes `an_uppercase_letter_makes_the_match_read_case`. Its body does not change.

## Risks / Trade-offs

- [The requirement of entry-view moves to the end of its spec] → No code and no page names the requirement by its place.

## Requirement map

| Requirement | Decision |
|---|---|
| A call that the server cannot finish exits with status 1 | D1 |
| The filter shows the matches in one ranked list | D1, D2, D4 |
| A reload applies changed scripts to the open session | D1 |
| CI runs the tasks | D1, D3 |

## Reuse

None. The change adds no component.

## Invariants

None.

## Not covered

- No test proves that the feature `slow-connect` delays a connect by 100 ms, or that it delays only the connect step, and not the login or a reload of the scripts. Review alone covers it (D3).
