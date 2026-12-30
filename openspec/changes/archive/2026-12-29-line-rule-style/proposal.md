# Proposal

## Why

A player cannot make a word or a line stand out. The use that the owner named is the name of his character in a color, in each pose of a scene, on five games of the kinds MUSH, MUX, AresMUSH and Evennia. Other clients have such highlights, and the docs pages say that mu has none yet. Issue #930 tracks this change, in Phase 2, and the change closes it.

## What Changes

- A line rule gets the action `style`, in each layer that can hold a rule: the character, the game, a type and `global.toml`.
- The style applies to each match of the pattern, to the whole line, or to one named group of the pattern.
- A style can replace, add or remove a part of the style of the game, or reset it.
- The client finds the text when it shows a line in an output pane. So the style also shows on lines from before the rule, and a reload changes the lines on the screen at once.
- `mu world match --styles` prints the styles that the rules give to each line.

This is one rule for the use above:

```toml
# global.toml
[rules.me]
pattern = '\b(Aria|Bryn)\b'
style = { fg = "#e5c07b", bold = true }
```

## Choices that the owner notices

- The rules stay in the layers on the server. Each client gets them and finds the text itself, so each surface that uses the client core shows the same styles.
- A field that a style does not name keeps the value of the game. `reset = true` first clears each part that the game set. `false` turns an attribute off, and the color `default` is the color of the terminal.
- The fields are `fg`, `bg`, `bold`, `dim`, `italic`, `underline`, `reverse`, `reset` and `on`. A color has the values of a theme color.
- `on` is absent for each match, `line` for the whole line, or the name of a group. `line` always means the whole line, also if a group has that name.
- If two rules set the same field of the same text, the earlier rule in the order of the check wins.
- `stop = true` also ends the check for styles. A rule with `stop` and `until` does this only on the line that its `pattern` matches.
- `style` and `until` in one rule are an error at the load.
- A style shows in the output panes only. The search view and the lines around a line keep the colors of the game. This leaves out one point of the ask of the issue, and the owner chose it.
- A prompt, the echo of a sent line, a line of a script and a line of mu get no style.
- If a pattern fails in the engine, or takes more than 250 ms on one line or more than 1 second on one page or on the new lines of one update of the screen, the client turns the style of that rule off and shows one warning. The style stays off until the style rules of the world change or the client starts again. A connect does not turn it on. The streams of the rule stay.
- A rule can give a link another color, but `default` and `false` do not remove the color and the underline of a link.
- `mu world match --styles` counts characters from 0, and the end is one past the last character.

Not tested against a live game. The styles do not depend on a game.

## Differences from the convention of the field

- TinyFugue and TinTin++ run a highlight when a line comes, so an older line keeps its look. Here a rule also acts on older lines.
- In Mudlet, a trigger that colors a line changes what later triggers see. Here no rule sees a style of another rule.

## Compatibility

A rule with a field `style` and no other action did nothing before, and mu did not check it. It is now a rule with an action, so a wrong field in it is an error at the load. No stored data changes its form, so no migration is needed. An older client ignores the styles, and an older server gives none.

## Not in this change

- A notice, a bell or a notification for a match: #931. Its action goes beside `style`.
- A gag, and a trigger that sends text: #59.
- A color for each learned name of a player: #506.
- What counts as an IC line, and the streams of older lines: #984 and #985.
- A style that names a part of the client theme. A text in place of the table can add it later.
- A style for the lines of a capture with `until`.

## Documentation

- `guides/configuration.md`: the action `style`, its fields, and `mu world match --styles`.
- `guides/client.md`: the theme part says that a line rule colors a line of the game.
- `decisions/client-chrome.md` and `decisions/client-layers.md`: which side finds the styles, and why.
- `glossary.md`: the entry of the line rule.
- `index.mdx`, `other-clients/index.md`, `other-clients/atlantis.md` and `other-clients/tinyfugue.md`: highlights exist now.

The change adds no client command and no verb, so the dictionary of the commands does not change. It gets one change note of the kind Added.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-rules`: the action `style`, its checks, how the styles of several rules join, and `mu world match --styles`.
- `config-store`: `ListWorlds` gives the style rules of a world, and a change of them reaches an open client.
- `client-model`: a line of an output pane has the styles of the rules, a change of the rules changes the lines that a pane holds, and a pattern that fails goes off.
- `client-theme`: the lines of a game can also have the style of a line rule.

## Impact

`mu-config` gets the pattern engine that `mu-core` has today, and the finder of the styles. `mu-core`, `mu-server`, `mu-proto`, `mu-model`, `mu-tui` and `mu-cli` change. `fancy-regex` becomes a dependency of `mu-config`; the workspace has it already. The API gets one new field of `World`. The journal does not change.
