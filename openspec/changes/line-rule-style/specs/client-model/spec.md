# Spec Delta

## MODIFIED Requirements

### Requirement: A line has a kind and no part of the theme
Each line SHALL have a kind: a line of a game, an echo, a line of the system, a notice with its level, or an image with the number of its event. A line SHALL have its text and the styles of the game and of the line rules, but blink only with the setting `game-blink`. It SHALL hold neither a leader nor a style of the theme. A line in the pane of an output with `worlds` SHALL name its owner apart from the text.

#### Scenario: A notice
- **WHEN** the user runs the command `/nosuch`
- **THEN** the newest line of the pane of `main` has the kind warning and the text `unknown command /nosuch`

#### Scenario: A line with a color of the game
- **WHEN** the game sends `a`, the code for red, and `b`
- **THEN** the line has the text `ab`, and one style with the color red that starts at `b`

#### Scenario: A pane of all worlds
- **GIVEN** a layout with an output that shows `pages` and has `worlds = ["*"]`
- **WHEN** the game of `alpha/aria` sends the line `hi` in the stream `pages`
- **THEN** the line of that pane has the owner `alpha/aria` and the text `hi`

#### Scenario: A line with a color of a rule
- **GIVEN** the world `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { fg = "yellow" }`
- **WHEN** the game sends `Hi Aria`
- **THEN** the change with the new line and the newest page both have one style with the color yellow, from the byte 3 to the byte 7

## ADDED Requirements

### Requirement: A style of a rule changes only the fields that it names
The core SHALL lay the style of a rule over the style that the game gave the same text. A field that the style names SHALL replace the one of the game, `false` SHALL turn an attribute off, and `default` SHALL give the color of the terminal. Each other field SHALL stay. WITH `reset = true`, the core SHALL first clear each field that the game set.

#### Scenario: The background of the game stays
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { fg = "yellow", bold = true }`
- **WHEN** the game sends `Aria` in green on blue
- **THEN** `Aria` has the foreground yellow, the background blue, and bold

#### Scenario: One part goes
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { bg = "default", bold = false }`
- **WHEN** the game sends `Aria` in green on blue and bold
- **THEN** `Aria` has the foreground green, the default background, and no bold

#### Scenario: A reset
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { reset = true, fg = "yellow" }`
- **WHEN** the game sends `Aria` in green on blue, bold and crossed out
- **THEN** `Aria` has the foreground yellow, and each other field has its default

#### Scenario: A match over two styles of the game
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the game sends `Ar` in red and `ia` in blue
- **THEN** `Ar` is red and bold, and `ia` is blue and bold

### Requirement: The earlier rule wins each field
WHEN several rules style the same text, the core SHALL take each field, `reset` included, from the first of these rules in the order of the check that sets it.

#### Scenario: Two rules on one name
- **GIVEN** the rule `mine` with `pattern = 'Aria'` and `style = { fg = "red" }`, and after it the rule `all` with `pattern = 'Aria'` and `style = { fg = "yellow", bold = true }`
- **WHEN** the game sends `Aria`
- **THEN** `Aria` is red and bold

#### Scenario: A name in a styled line
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { fg = "red" }`, and after it the rule `row` with `pattern = 'Aria'` and `style = { on = "line", fg = "cyan", bg = "blue" }`
- **WHEN** the game sends `Hi Aria`
- **THEN** `Hi ` is cyan on blue, and `Aria` is red on blue

#### Scenario: A reset of a later rule
- **GIVEN** the rule `me` with `pattern = 'Aria'` and `style = { fg = "red" }`, and after it the rule `row` with `pattern = 'Aria'` and `style = { on = "line", reset = true }`
- **WHEN** the game sends `Aria` in green on blue
- **THEN** `Aria` is red, with the default background

### Requirement: Only a line of the game gets the style of a rule
The core SHALL give the styles of the rules of a world to each line that the game of that world sent, in each pane that shows the line. A prompt, an echo, a line of a script, a line of the system, a notice, an image, a line of a search and the lines around a line SHALL get none.

#### Scenario: A pane of two worlds
- **GIVEN** a pane of an output with `worlds = ["*"]`, and only the world `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the games of `alpha/aria` and `beta/bryn` each send `Aria`
- **THEN** the line of `alpha/aria` is bold, and the line of `beta/bryn` is not

#### Scenario: Lines that are not from the game
- **GIVEN** the world `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the player sends `Aria`, a script writes `Aria`, and the game sends the prompt `Aria`
- **THEN** none of the three texts is bold

#### Scenario: A line of a search
- **GIVEN** the world `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** a search and the lines around a line give the line `Aria`
- **THEN** the line has the default style in both

### Requirement: A change of the style rules changes the lines that a pane holds
WHEN a list of the worlds gives other style rules for a world, or a rule of that world goes off, the core SHALL give a change that names each pane that holds a line of that world. A page after it SHALL have the styles of the new rules, also for a line from before the change. A pane in a snapshot SHALL have a number that rises with each such change, so that a client reads the lines of that pane again.

#### Scenario: A new rule on an old line
- **GIVEN** the pane of `main` holds the line `Aria` of `alpha/aria`, and the world has no style rule
- **WHEN** a list of the worlds gives the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **THEN** the change names the pane, and its number is higher than before
- **AND** the page of the pane has the line `Aria` in bold

#### Scenario: A rule goes
- **GIVEN** the line `Aria` shows in bold through the rule `me`, and the game sent it in red
- **WHEN** a list of the worlds gives no style rule
- **THEN** the page has the line `Aria` in red and not bold

#### Scenario: Another cut
- **GIVEN** the pane holds a line of 9000 `a` characters and then `Aria`, and the rule `me` with `pattern = 'Aria'` does not see that far
- **WHEN** a list of the worlds gives the same rule with a `match_kib` of 32
- **THEN** the number of the pane is higher than before, and the page has `Aria` in the style of the rule

#### Scenario: A rule goes off
- **GIVEN** the pane of `main` holds the line `ab` in bold through the rule `slow` with `pattern = 'ab|^(a|aa)+\1c'`
- **WHEN** the game sends a line of 40 `a` characters
- **THEN** a change names the pane, and the page has the line `ab` with no style

#### Scenario: The same rules
- **GIVEN** the world `alpha/aria` has a style rule
- **WHEN** a list of the worlds gives the same rules
- **THEN** the core gives no change that names a pane

#### Scenario: A line on the screen
- **GIVEN** `mu client` shows the line `Aria` of the connected world `alpha/aria`
- **WHEN** `global.toml` gets the rule `me` with `pattern = 'Aria'` and `style = { fg = "magenta" }`, and a reload runs
- **THEN** the cells of `Aria` have the foreground color magenta, with no new line and no key press

### Requirement: A pattern that fails turns its style off in the client
IF a match ends with an error or a panic of the engine, THEN the core SHALL turn that rule off for the styles of its world. The core SHALL do the same if the matches of one rule take more than 250 ms on one line. It SHALL show one warning that names the world, the rule and the cause, and SHALL go on with the other rules. A rule that is off SHALL style no line, also not the line that turned it off.

#### Scenario: A pattern that backtracks too much
- **GIVEN** the world `alpha/aria` has the rule `slow` with `pattern = '^(a|aa)+\1b'` and `style = { bold = true }`, and after it the rule `all` with `pattern = 'a'` and `style = { fg = "red" }`
- **WHEN** the game sends two lines of 40 `a` characters
- **THEN** both lines are red and not bold
- **AND** exactly one warning shows, and its text contains `alpha/aria`, `slow` and `backtrack limit`

#### Scenario: A pattern that fails in a page
- **GIVEN** the pane of `main` holds a line of 40 `a` characters of `alpha/aria`, and a list of the worlds gives the rule `slow` with `pattern = '^(a|aa)+\1b'` and a style
- **WHEN** the client reads the page two times
- **THEN** the listener gets a change with no other input, and exactly one warning shows

#### Scenario: A slow match
- **GIVEN** the matches of the rule `me` on the line `a1` take more than 250 ms, and `me` matches `a` with `style = { bold = true }`
- **WHEN** the finder reads the lines `a1` and `a2`
- **THEN** neither line has a style
- **AND** one error contains `me` and `250 ms`

#### Scenario: A panic of the engine
- **GIVEN** a match of the rule `me` panics
- **WHEN** the finder reads two lines
- **THEN** one error names `me`, and the finder runs `me` no more

### Requirement: The time of a style rule adds up over a page and over the new lines
IF the matches of one rule take more than 1 second together in one page, THEN the core SHALL turn that rule off as after a pattern that fails. For new lines, the core SHALL add up the time of each rule until it gives out its changes, with the same limit. A page SHALL NOT count in the time of the new lines.

#### Scenario: A page that takes too long
- **GIVEN** the matches of the rule `me` take 200 ms on each line
- **WHEN** the finder reads the lines `a1` to `a7` for one page
- **THEN** the finder runs `me` on the first 6 lines only
- **AND** one error contains `me` and `1000 ms`

#### Scenario: A page at the limit
- **GIVEN** the matches of the rule `me` take 200 ms on each line
- **WHEN** the finder reads 5 lines for one page, and then 5 lines for the next page
- **THEN** the finder gives no error, and each line has its style

#### Scenario: New lines that take too long together
- **GIVEN** the matches of the rule `me` take 200 ms on each line
- **WHEN** 6 new lines come one after another, before the core gives out its changes
- **THEN** the rule `me` goes off with one error

#### Scenario: New lines after the changes went out
- **GIVEN** the matches of the rule `me` take 200 ms on each line, and 5 new lines came
- **WHEN** the core gives out its changes, and then 5 more new lines come
- **THEN** the finder gives no error

#### Scenario: A page between two new lines
- **GIVEN** the matches of the rule `me` take 200 ms on each line, and 5 new lines came
- **WHEN** a client reads a page of 2 lines, and then one more new line comes, before the core gives out its changes
- **THEN** the page gives no error, and the new line gives one

### Requirement: A failed rule stays off until the style rules change
WHEN a list of the worlds gives other style rules for a world, the core SHALL turn each rule of that world on again. Until then, a rule that is off SHALL stay off, also after a connect of the world and after a list with the same rules, and SHALL give no other warning.

#### Scenario: A connect keeps the rule off
- **GIVEN** the rule `slow` of `alpha/aria` is off after a line of 40 `a` characters, and that line is in the pane
- **WHEN** the world connects again, and the client reads the page
- **THEN** no other warning shows

#### Scenario: Another rule turns it on
- **GIVEN** the rule `slow` with `pattern = '^(a|aa)+\1b'` and `style = { bold = true }` is off, and the pane holds no line that it fails on
- **WHEN** a list of the worlds gives `slow` and one more rule, and the game sends the line `aab`
- **THEN** the text `aab` is bold

### Requirement: A rule that the client cannot read is off
IF a style rule of a list has a pattern that does not compile, a field that the client does not know or the name of an earlier rule, THEN the core SHALL show one warning that names the world and the rule, and SHALL use the other rules.

#### Scenario: Two bad rules and a good one
- **GIVEN** a list of the worlds gives `alpha/aria` the rule `one` with the pattern `(`, the rule `two` with the field `blink`, and the rule `me` with `pattern = 'Aria'` and a bold style
- **WHEN** the game sends `Aria`
- **THEN** `Aria` is bold, and one warning names `one` and one warning names `two`

#### Scenario: Two rules with one name
- **GIVEN** a list of the worlds gives `alpha/aria` two rules `me`, the first with `pattern = 'Aria'` and the second with `pattern = 'Bob'`, each with a bold style
- **WHEN** the game sends `Aria Bob`
- **THEN** only `Aria` is bold, and one warning says that an earlier rule has the same name

### Requirement: A panic in a match does not end the client
WHILE the client runs a match of a style rule, a panic of the engine SHALL neither restore the terminal nor end the client. Each other panic SHALL end the client as before.

#### Scenario: A panic in a match
- **GIVEN** the panic hook of the terminal client is in place
- **WHEN** a guarded match panics
- **THEN** the client records no panic, and the terminal keeps its modes

#### Scenario: A panic after a match
- **GIVEN** a guarded match panicked before
- **WHEN** other code of the client panics
- **THEN** the hook restores the terminal
