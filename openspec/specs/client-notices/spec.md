# client-notices Specification

## Purpose

Defines how the terminal client shows its notices and the events of the system: the level of a notice, the leader and the style of each kind of line, and where each level shows. It also covers the statusline notice, the alert bar, their times, and `alert-dismiss`.

An info, warning, error or system line is a line of one of the four kinds of the requirement "Each kind of line has a leader and a style". A notice line is an info, warning or error line. "The warning line `x`" is the leader of `notice-warning`, one space and `x`.

## Requirements

### Requirement: A notice has a level
Each notice of the client SHALL have one level: info, warning or error. A notice of a bad layer from the server SHALL be a warning.

#### Scenario: A bad layer is a warning
- **GIVEN** `clients/devices/laptop.toml` holds `echo = `, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client --device laptop`
- **THEN** the screen shows a warning line that contains `clients/devices/laptop.toml`

### Requirement: The level follows the cause
The notice SHALL be a warning if the client or the server refuses what the user asked, if a command of the user runs but its result does not show, or if a layer or the terminal is in a bad state. If a call to the server fails, the server sends bad data, or the event stream ends, the notice SHALL be an error. A send that does not reach the game counts as a refused text, so its notice SHALL be a warning. Each other notice SHALL be info.

#### Scenario: A send with no reply is a warning
- **GIVEN** the user sent `hi` to `alpha/aria`
- **WHEN** the server gives no reply in 30 seconds
- **THEN** the pane of `main` shows a warning line that contains `no answer`

#### Scenario: A bad command is a warning
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the screen shows a warning line that contains `unknown command`

#### Scenario: A failed list is an error
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the reply to the list is the error `boom`
- **THEN** the screen shows an error line that contains `boom`

### Requirement: Each kind of line has a leader and a style
The client SHALL show a notice of the level info, warning or error with the part `notice-info`, `notice-warning` or `notice-error` of the theme. It SHALL show an event of the system or a credential with the part `system`. Such a line SHALL start with the `leader` of its part and one space, and the text SHALL follow. Each cell of the line SHALL have the style of the part.

#### Scenario: The leader and the style of a warning
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `truecolor`, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the pane of `main` shows a line that starts with `🔶 ` and contains `unknown command`
- **AND** the cells of that line have the foreground color red 229, green 192 and blue 123

#### Scenario: A system line
- **GIVEN** the current world is the fake world `alpha/aria`, and the configuration directory of the server holds no `clients` directory
- **WHEN** the user sends `connect aria secret`
- **THEN** the screen shows the line `🔌 connect aria ****`

### Requirement: An empty leader shows the text alone
With an empty `leader`, a line of that part SHALL be the text alone, with no space in front.

#### Scenario: An empty leader
- **GIVEN** `clients/global.toml` holds `[theme.notice-warning]` with `leader = ""`, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the pane of `main` shows a line that starts with `unknown command`

### Requirement: No line has the mark of a notice
No line that the client adds SHALL hold the mark `-- ` in front of its text, also after the owner prefix of an output of all worlds.

#### Scenario: No mark
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.main]` `show = ["main"]` and `[outputs.notices]` `all_worlds = true`
- **AND** the current world is the fake world `alpha/aria`
- **WHEN** the user runs the commands `/nosuch` and `/layout-list`, and sends `connect aria secret`
- **THEN** no row of the screen holds `-- `

### Requirement: A reply shows only in the notices output
A notice that answers a command of the user SHALL be a reply. The lines of `/layout-list` and `/plan-show` SHALL be replies. Help SHALL show in the help modal and SHALL add no reply. A reply SHALL be an info line in the outputs that show the stream `notices`. It SHALL NOT show in the statusline.

#### Scenario: The list of the layouts
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-list`
- **THEN** the pane of `main` shows an info line that contains `layouts:` and `default`
- **AND** the row of the statusline holds no `layouts:`

### Requirement: An info notice shows in the statusline
An info notice that is not a reply SHALL show in the segment `notice` of the statusline. It SHALL show with its leader and the style of `notice-info`. It SHALL show for 5 seconds by the clock of the client, from the moment the client adds it. A newer info notice SHALL replace it. The notice SHALL also be an info line in the outputs that show the stream `notices`.

#### Scenario: A rewritten plan
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices`, `editor at bottom` and `statusline below editor`
- **AND** `[statusline]` holds `left = ["notice"]` and `right = []`, and `COLORTERM` is `truecolor`
- **WHEN** the user runs the command `/block-hide notices`
- **THEN** the row of the statusline starts with `💬 ` and contains `plan`
- **AND** the cells of the notice in that row have the foreground color red 97, green 175 and blue 239
- **AND** the pane of `main` shows an info line that contains `plan`

#### Scenario: The notice goes after 5 seconds
- **GIVEN** the statusline shows an info notice that came at the time 0 of the clock of the client
- **WHEN** the clock of the client reaches 4999 milliseconds
- **THEN** the row of the statusline still holds the notice
- **AND** when the clock reaches 5000 milliseconds, the row of the statusline holds no text of that notice

### Requirement: A warning or an error shows in the alert bar
A warning or an error SHALL show in the alert bar: one row over the top row of the lines of the pane of the current world, as client-layout defines it. The alert bar SHALL show the leader and the text of the newest warning or error that the requirement "The alert bar keeps one notice for each world" lets show. Its cells SHALL have the style of the part of its level, with `reverse` added. The alert bar SHALL NOT move a pane or change its rows.

#### Scenario: A refused hide
- **GIVEN** the layout `default` is in use in a terminal of 80 columns and 24 rows
- **AND** the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/block-hide main`
- **THEN** the top row of the pane of `main` starts with `🔶 ` and contains `main`
- **AND** the cells of that row are reversed
- **AND** each other pane has the same rows as before the command

#### Scenario: A newer warning replaces the alert bar
- **GIVEN** the alert bar shows the warning of the command `/block-hide main`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the alert bar contains `unknown command` and not `main`

#### Scenario: A bad layer at the start
- **GIVEN** the first configuration of the server holds the notice `clients/devices/laptop.toml: echo is no string`
- **WHEN** the client starts
- **THEN** the alert bar of the first frame shows a warning that contains `clients/devices/laptop.toml`

#### Scenario: The alert bar in a layout with no main
- **GIVEN** the layout in use holds the lines `editor`, `output as chat above editor` and `output as side left of chat`, with `[outputs.chat]` `show = ["chan-*", "notices"]`, in a terminal of 80 columns and 24 rows
- **AND** the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the top row of the lines of the pane of `chat` starts with `🔶 ` and contains `unknown command`
- **AND** the pane of `side` has the same rows as before the command

#### Scenario: The alert bar after main is hidden
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `quiet = ["sent"]`, in a terminal of 80 columns and 24 rows
- **WHEN** the user runs the command `/block-hide main`, and then the command `/nosuch`
- **THEN** the top row of the lines of the pane of `notices` contains `unknown command`

### Requirement: The alert bar and the statusline notice belong to a world
Each warning or error in the alert bar, and each info notice in the statusline, SHALL belong to the world that was the current world when the notice came, or to no world when there was no current world. It SHALL show only while its world is the current world. A notice of no world SHALL show with each current world. The line of the notice SHALL stay in the notices output of its own world.

#### Scenario: A refused line of a world that lost the focus
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` as the current world
- **AND** the user sent a line to `alpha/aria`, and its reply did not come yet
- **WHEN** the current world changes to `beta/bryn`, and then the server refuses the line
- **THEN** no cell of the pane of `main` of `beta/bryn` is reversed
- **AND** when the current world changes back to `alpha/aria` within 10 seconds, the alert bar shows the warning of the refusal
- **AND** the notices output of `alpha/aria` holds the warning line

#### Scenario: A notice of no world
- **GIVEN** the client has no current world
- **WHEN** the user presses Enter with text in the editor
- **AND** the first list of the worlds then puts `alpha/aria` as the current world
- **THEN** the alert bar shows a warning line that contains `no current world`

### Requirement: The alert bar goes after its time or a dismiss
A warning SHALL leave the alert bar 10 seconds after the client adds it, by the clock of the client. An error SHALL stay in the alert bar until the user dismisses it. The entry `alert-dismiss` SHALL remove the warning or error that the alert bar shows. An older notice that it hid SHALL then show. Esc SHALL run it by default. With no alert bar, `alert-dismiss` SHALL do nothing. A line of the notices output SHALL stay after the alert bar goes.

#### Scenario: A warning goes after 10 seconds
- **GIVEN** the alert bar shows a warning that came at the time 0 of the clock of the client
- **WHEN** the clock of the client reaches 9999 milliseconds
- **THEN** the alert bar still shows the warning
- **AND** when the clock reaches 10000 milliseconds, the top row of the pane of `main` shows no alert bar

#### Scenario: An error stays
- **GIVEN** the alert bar shows an error that came at the time 0 of the clock of the client
- **WHEN** the clock of the client reaches 60 seconds
- **THEN** the alert bar still shows the error

#### Scenario: Esc dismisses the alert bar
- **GIVEN** the alert bar shows an error, and the editor holds `hi`
- **WHEN** the user presses Esc
- **THEN** the top row of the pane of `main` shows no alert bar
- **AND** the editor holds `hi`
- **AND** the outputs that show the stream `notices` still show the error line

#### Scenario: Esc with no alert bar
- **GIVEN** no alert bar shows, and the editor holds `hi`
- **WHEN** the user presses Esc
- **THEN** the editor holds `hi`, and each pane shows the same rows as before

#### Scenario: Esc keeps the alert bar of another world
- **GIVEN** the server refused a line of `alpha/aria` with the reason `down` while `beta/bryn` is the current world
- **WHEN** the user presses Esc, and then makes `alpha/aria` the current world
- **THEN** the alert bar shows the warning `down`

#### Scenario: Esc shows the older notice
- **GIVEN** `alpha/aria` is the current world, its alert bar holds an error, and a warning of no world came after it
- **WHEN** the user presses Esc
- **THEN** the alert bar shows the error of `alpha/aria`
- **AND** when the user presses Esc again, the top row of the pane of `main` shows no alert bar

### Requirement: The alert bar and the statusline notice do not come back
A Reset SHALL replay the kept notices into the outputs. Each SHALL keep its level. A Reset SHALL NOT show a replayed notice in the alert bar or the statusline again. A new notice that the Reset makes SHALL show as any other notice. An error of a call to the server SHALL be kept.

#### Scenario: A Reset after a dismiss
- **GIVEN** the server refused a line of `alpha/aria` with the reason `down`, and the user dismissed the alert bar
- **WHEN** the server sends a Reset
- **THEN** the pane of `main` shows the warning line `down` one time
- **AND** the top row of the pane of `main` shows no alert bar

#### Scenario: A Reset while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the server sends a Reset
- **THEN** the alert bar shows an error that contains `2 lines that waited`

#### Scenario: A failed connect after a Reset
- **GIVEN** a connect of `alpha/aria` failed with the reason `boom`, and the user dismissed the alert bar
- **WHEN** the server sends a Reset
- **THEN** the pane of `main` shows the error line `alpha/aria: boom` one time

### Requirement: The alert bar keeps one notice for each world
The alert bar SHALL keep one warning or error for each world, and one for no world. A new warning or error SHALL replace only the one of its own world, or the one of no world. With a current world, the alert bar SHALL show the newer of the notice of that world and the notice of no world, of the ones that still show by their time. If the two came at the same time, the notice of the world SHALL show.

#### Scenario: A warning of another world keeps an error
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, and the alert bar of `alpha/aria` holds an error that the user did not dismiss
- **WHEN** a warning of `beta/bryn` comes, and the current world then changes to `alpha/aria`
- **THEN** the alert bar shows the error of `alpha/aria`
- **AND** when the current world changes to `beta/bryn` within 10 seconds, the alert bar shows the warning of `beta/bryn`

#### Scenario: A newer notice of no world
- **GIVEN** `alpha/aria` is the current world, and its alert bar holds a warning that came at the time 0 of the clock of the client
- **WHEN** a warning of no world comes at the time 1000 of the clock of the client
- **THEN** the alert bar shows the warning of no world

#### Scenario: A newer notice of the world
- **GIVEN** `alpha/aria` is the current world, and a warning of no world came at the time 0 of the clock of the client
- **WHEN** a warning of `alpha/aria` comes at the time 1000 of the clock of the client
- **THEN** the alert bar shows the warning of `alpha/aria`

#### Scenario: An older error shows again
- **GIVEN** `alpha/aria` is the current world, and its alert bar holds an error that came at the time 0 of the clock of the client
- **WHEN** a warning of no world comes at the time 1000 of the clock of the client
- **THEN** at the time 10999 the alert bar shows the warning of no world
- **AND** at the time 11000 the alert bar shows the error of `alpha/aria`

#### Scenario: Two notices at the same time
- **GIVEN** `alpha/aria` is the current world
- **WHEN** a warning of no world and a warning of `alpha/aria` both come at the time 0 of the clock of the client
- **THEN** the alert bar shows the warning of `alpha/aria`

### Requirement: The hint of a quit is no notice
The hint of a quit, under the requirement "The first press of a quit shows a hint", SHALL cover the alert bar only while the quit is armed. It SHALL NOT take the place of a notice, and the time of a warning SHALL NOT apply to it. WHILE the hint shows, `alert-dismiss` SHALL end the quit and remove only the hint.

#### Scenario: Esc on the hint of a quit
- **GIVEN** the alert bar shows an error of no world, and the user pressed Ctrl+C
- **WHEN** the user presses Esc
- **THEN** the alert bar shows the error
- **AND** a Ctrl+C then shows `press ctrl+c again to quit`, and the client still runs

### Requirement: An older line takes the theme in use
WHEN the client applies a configuration with another theme, each notice line and each system line of a pane SHALL take its leader and its style. This SHALL also hold for a line that came before. The text and the colors that a game sent SHALL NOT change.

#### Scenario: A change of the theme changes an older line
- **GIVEN** a client shows the fake world `alpha/aria` with the built-in theme, and the pane of `main` shows the warning line of the command `/nosuch`
- **WHEN** the client applies a configuration with the leader `!!` and the color magenta for `notice-warning`
- **THEN** that line starts with `!! `, and its cells have the foreground color magenta

#### Scenario: A change of the theme leaves the text of a game
- **GIVEN** the pane of `main` shows a line of a game in red
- **WHEN** the client applies a configuration with another theme
- **THEN** the cells of that line keep the foreground color red

#### Scenario: A longer leader wraps an older line again
- **GIVEN** the pane of `main` shows a warning line that fills its row exactly
- **WHEN** the client applies a configuration with a leader for `notice-warning` that is two cells longer
- **THEN** the pane shows that line on two rows
