# Spec Delta

## MODIFIED Requirements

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
