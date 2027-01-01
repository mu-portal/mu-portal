# Spec Delta

## MODIFIED Requirements

### Requirement: An info notice shows in the statusline
An info notice that is not a reply SHALL show in the segment `notice` of the statusline. It SHALL show with its leader and the style of `notice-info`. It SHALL show for 5 seconds by the clock of the client, from the moment the client adds it. A newer info notice SHALL replace it. The notice, except one of line-notifications, SHALL also be an info line in the outputs that show the stream `notices`.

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

### Requirement: The alert bar and the statusline notice belong to a world
Each warning or error in the alert bar, and each info notice in the statusline, SHALL belong to the world that was the current world when the notice came, or to no world when there was no current world. It SHALL show only while its world is the current world. The notice of a notification (line-notifications) SHALL show with each current world. A notice of no world SHALL show with each current world. The line of the notice SHALL stay in the notices output of its own world.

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
