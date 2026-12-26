# Proposal

## Why

Text from a game reaches the screen with few limits (#344). A game can send a line that looks like a line of the player or of mu. It can turn the order of a row around with hidden characters, make text blink, and use up the styles of a pane. A prompt also goes away when mu shows a line of its own. One change decides these rules together, because they meet in the same line.

This change closes #344, #122, #123, #124, #127 and #223. The sixth issue of the group, #836, is not part of it.

## What Changes

- **Status column (#124).** Each output pane keeps its leftmost column for the client. Text of a game never fills it. The source bar, a purple `▎`, shows there on each row of a system line, of a notice and of an echo. A line of the game has none. The leaders and the `> ` of an echo stay.
- **Hidden characters (#123).** The client core leaves out of each line the nine characters that turn the order of text around, and each tag character that is not part of the flag of England, Scotland or Wales. A game line `g`, a hidden character, `old` shows as `gold`. The status column then shows `�` on each row of that line. A copy and a quote hold `gold` too.
- **Blink (#223).** Text of a game does not blink. The new field `game-blink` of a client layer, `true` or `false`, turns blink on. The default is `false`.
- **Prompt (#122).** A prompt stays the last row when a system line, a notice or an anti-idle line comes. It goes when the pane gets a line of the game, a line of a script or the echo of a line that the player sent, when a new prompt comes, and when the world connects or disconnects.
- **Styles (#127).** A pane has no limit on the count of its styles. It frees the styles of old lines with the lines.
- **Search view.** Its empty left column becomes a status column with the same bar and the same sign.

### What the player notices

- The text of each output pane is one column narrower, also in a pane with no bar.
- The new theme part `source-bar` sets the style of the source bar and of the sign. Its default is `fg = "#c678dd"`. The two glyphs have no setting.
- A click or a drag that starts in the status column starts at the first character of that row. A copy never holds the bar or the sign.
- A change of `game-blink` applies to new lines, as a change of `echo` does.
- The echo of a sent line removes a prompt only in a pane that shows both. The layout `default` shows no echo, so the prompt stays there until the game answers.
- The sign shows only on a line of a game, a line of a script and a prompt. A line with the source bar never shows it.
- A line of a script has no source bar, because it goes to the pane like a line of the game.

### What a game can still do

- It can use each color and each other attribute of a style, and it can write `> ` or an emoji of a leader at the start of a line. The row then has no bar.
- It can draw its own `▎` in the first column of its text. That is one column further right.
- In a pane of several worlds, it can write a false `world: ` at the start of a row that wraps.
- It can send text in a script that goes from right to left, with the marks U+200E, U+200F and U+061C. The terminal decides how that text shows.

### Differences from the convention

- UTS #55 advises an editor to show a hidden character and to keep its effect. This client removes the effect, because the text comes from a stranger, and it marks the line.
- A terminal shows blink when a game asks for it. This client does not pass it on by default, because only the cursor blinks in `mu`.

### Not in this change

- #836, a growing editor that moves other panes. It is about the layout and not about game text, so it gets a small change of its own.
- #645, #646, #640, #641 and #642, pictures and links of a game. This change does not decide them.
- The journal, the rules, the search of the server and the stored search index. They keep the text as the game sent it. So a search for `gold` does not find a line with a hidden character inside that word.
- The control characters. They show as U+FFFD in the text, as today.

The implementation starts after the change `pane-scroll` (#829) is merged, because both change the output pane, the mouse and the theme.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-model`: the rule for hidden characters, the rule for blink, how long an unfinished line stays, and the styles of a pane with many styles.
- `output-pane`: the status column, the positions of its cells, and the place of the unfinished line.
- `terminal-client`: how a line shows its source, and when a prompt goes.
- `search-view`: the status column of the search view.
- `client-theme`: the part `source-bar`.
- `client-config`: the field `game-blink`.

## Impact

- **Code:** `mu-model` holds each rule about the text, so each client gets it. `mu-tui` draws the status column. `mu-config`, `mu-proto`, `mu-server` and `mu-cli` carry the new field.
- **Protocol:** one new field in `GetClientConfigResponse`. An old client ignores it. A new client with an old server reads `false`.
- **Stored data:** no change, so no migration. The rules change only what a client shows.
- **Dependencies:** none.
- **Docs:** the guide of the client, the decision pages about the output pane and the chrome, the style page of the terminal client, and the glossary with the new terms "status column" and "source bar". The change adds no command, so the command reference, the page "Command names" and the dictionary of the commands stay as they are.
