# Spec Delta

## MODIFIED Requirements

### Requirement: A warning or an error shows in the alert bar
A warning or an error SHALL show in the alert bar: one row over the top row of the lines of the pane of the world in focus, as client-layout defines it. The alert bar SHALL show the leader and the text of the newest warning or error that the requirement "The alert bar keeps one notice for each world" lets show. Its cells SHALL have the style of the part of its level, with `reverse` added. The alert bar SHALL NOT move a pane or change its rows.

#### Scenario: A refused hide
- **GIVEN** the layout `default` is in use in a terminal of 80 columns and 24 rows
- **AND** the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/pane hide main`
- **THEN** the top row of the pane of `main` starts with `🔶 ` and contains `main`
- **AND** the cells of that row are reversed
- **AND** each other pane has the same rows as before the command

#### Scenario: A newer warning replaces the alert bar
- **GIVEN** the alert bar shows the warning of the command `/pane hide main`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the alert bar contains `unknown command` and not `main`

#### Scenario: A bad layer at the start
- **GIVEN** the first configuration of the server holds the notice `clients/devices/laptop.toml: echo is no string`
- **WHEN** the client starts
- **THEN** the alert bar of the first frame shows a warning that contains `clients/devices/laptop.toml`

#### Scenario: The alert bar in a layout with no main
- **GIVEN** the layout in use holds the lines `editor`, `output as chat above editor` and `output as side left of chat`, with `[outputs.chat]` `show = ["chan-*", "notices"]`, in a terminal of 80 columns and 24 rows
- **AND** the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the top row of the lines of the pane of `chat` starts with `🔶 ` and contains `unknown command`
- **AND** the pane of `side` has the same rows as before the command

#### Scenario: The alert bar after main is hidden
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `quiet = ["sent"]`, in a terminal of 80 columns and 24 rows
- **WHEN** the user runs the command `/pane hide main`, and then the command `/nosuch`
- **THEN** the top row of the lines of the pane of `notices` contains `unknown command`
