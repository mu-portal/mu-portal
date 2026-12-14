# Proposal

## Why

The first dry run of `mu world import beipmu` on a real BeipMU file planned 82 worlds. Seven of
them come from characters that still have the BeipMU default name `Unnamed`, and the owner cannot
leave them out. The warnings say that a world logs in by hand, but not why, so the owner cannot
tell what to set. Issue #565 tracks the change, a follow-up of #547.

## What Changes

- Two new flags, `--include <REGEX>` and `--exclude <REGEX>`, choose the worlds to import by
  their id. Each flag can be given more than once. `--exclude` wins.
- The warning of a world with no login names its reason. The warning of an anti-idle line that
  is not imported names its reason. No warning shows a value of the file.
- Each preview line of `--dry-run` prints the character set, also `iso-8859-1`.
- The configuration guide says how a name becomes an id part, and how two names that give the
  same id are numbered.

Choices that the owner notices in use:

| Choice | Value |
|---|---|
| Flags | `--include <REGEX>` and `--exclude <REGEX>`, each more than once |
| What a pattern matches | The world id as the output prints it, `<game>/<character>` |
| Match | Anywhere in the id, with no regard to case. `^` and `$` anchor it |
| Syntax | The regex syntax of the rules of mu |
| No `--include` | Every world is included |
| Both match | `--exclude` wins |
| A bad pattern | The command stops before it reads the file, and names the flag |
| An empty pattern | It matches every id |
| Every world left out | The import reaches no server, and succeeds |
| A pattern that matches no world | A warning names it, and the import goes on |
| The worlds left out | stderr gives their count. They get no note and no `exists` line, and reach no server |
| The ids | The filter changes no id: `-2` comes from the whole file |
| Reasons of no login | The import cannot read the connect string; it is empty; the character has no name; the character has no stored password; no line has a form that mu can take |
| Reasons of no anti-idle line | The import cannot read the line; it is empty; it has a line break; it holds the password; its time is no number or over 1440 minutes |
| A match that fails | It counts as no match for `--include` and as a match for `--exclude`, and a warning says so |
| Untested | A real BeipMU file. The owner runs that test |

Where the change differs from the convention of the field: most filters of a command match a
name with regard to case. The ids of mu are in lowercase, so a pattern in another case would
match nothing.

Not in the change:

- A filter by the original BeipMU names.
- A display name for a world that keeps the BeipMU name.
- A note about a server, such as a bad host, and the counts of triggers: they are about the file,
  so the filter does not remove them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-import`: the filter, the reasons of two warnings and the character set in the preview.

## Impact

- `mu-core`: the filter and the reasons, in the BeipMU module.
- `mu-cli`: the two flags, the count of the worlds left out and the preview line.
- Docs: the configuration guide.
- No new third-party dependency.
