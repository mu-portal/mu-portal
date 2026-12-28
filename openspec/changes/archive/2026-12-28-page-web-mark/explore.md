---
name: page-web-mark
mode: short
status: adopted
recall: done
---
# Exploration: page-web-mark

## Problem

Question: How does a name of a page list lose the web mark `[Web]` that AresMUSH writes after a person who is only on the web portal?

Why: a page to such a person gets no page name, so a pane with a tab for each person gives that person no tab. Issue 975.

If nothing is done: the line stays in `pages` with no tab for the person.

- K1: the change touches the page list and its tests. It changes no name pattern of a world type unless the fix is as small as the bug.
- K2: no result of a test of another game type changes.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | AresMUSH writes at most one mark after a name of a page list: `[Web]`, `<Off>`, `<AFK>`, an idle time in angle brackets, or nothing | a name with two marks keeps one and gives no name | tested | `format_recipient_indicator` in `plugins/page/helpers.rb` and `web_char_marker` in `plugins/website/public/website_api.rb` of AresMUSH at 83cedb05 | none: a fact of the source |
| A2 | No name pattern of the type `aresmush` reads a name from a room, `where` or channel line, which also carry the web mark | a second fix is needed | tested | `crates/mu-core/src/world/types/aresmush.toml`; `mu world match --names` on lines of the forms of `room.erb`, the `where` templates and `channel_who_cmd.rb` prints no name | none: a fact of the code |
| A3 | A last part in square brackets is never a part of a player name | a real name loses its end | tested | a `[` is in `NO_NAME` of `crates/mu-config/src/player_name.rs`, so such a text gives no name today | none: a fact of the code |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which last part does a name of a page list also lose? | A last part in `[...]`, for each game type, as for `(...)` and `<...>` | operator | no | yes | yes |
| C2 | Do the other name patterns of `aresmush` change? | No. None reads a name from a line with the web mark, so none has the bug | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the page names of an event are found when the server sends it, and are not written to the journal |
| adds | no | the list already drops two forms of a last part |
| hard | no | a later release changes it, and no stored data depends on it |
| visible | yes | |
| breaks | no | a name with such a part gave no name before, so no result that had a name changes |

## Walkthrough

A player on an AresMUSH game sends a page to two persons, one of them on the web portal only.

```text
<PM> (to Ann<2h>, Bob[Web]) Jo waves.   -> page names Ann, Bob, Jo
```

The line shows in the tab `Ann+Bob+Jo` of a pane with a tab for each person (C1).

## Not yet specified

None.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A2, A3; no name is stored by the change | none |
| old-data | C1; page names are not stored, so an old line gets the names when the server sends it again | none |
| evidence | A1 and A2 against the read source and the trial; C1 and C2 against the text of the issue and the brief of the operator | none |
| cells | C1 and C2: each can change in a later release | none |
| undecided | the walkthrough against C1 and C2 | none |
| unasked | C2 is a part of the ask of the issue | none |
| prior-art | no search: no trigger asks for one | none |
| contradiction | C1 against C2 and the question | none |

## Objections

None.
