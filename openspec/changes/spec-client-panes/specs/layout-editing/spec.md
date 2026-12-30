# Spec Delta

## MODIFIED Requirements

### Requirement: The same save again replaces the layout
WHEN the next save after that warning has the same name, the same content and the same choice, the client SHALL replace the layout that exists. IF another save or another choice of a layout comes between the two, THEN the next save SHALL wait for a confirmation again. IF the layout that exists changed after the warning, THEN the server SHALL keep it, and the warning SHALL come again.

#### Scenario: The same change again
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/block-hide tabs` on the layout `default`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: The same name with another content
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/block-hide tabs` on the layout `default`
- **WHEN** the user runs the command `/block-hide statusline`
- **THEN** the layout `laptop` is as before, and the warning comes again

#### Scenario: A choice in between
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/block-hide tabs` on the layout `default`
- **WHEN** the user runs the command `/layout-use default` and then the command `/block-hide tabs` again
- **THEN** the layout `laptop` is as before, and the warning comes again

#### Scenario: The layout changed after the warning
- **GIVEN** the client warned that the layout `laptop` exists, and then another device saved another content of `laptop`
- **WHEN** the user makes the same change again
- **THEN** the layout `laptop` has the content of the other device, and the warning comes again
- **AND** the same change a third time replaces it

## ADDED Requirements

### Requirement: Before the warning, a choice counts and a save does not
The server refuses a first save whose name is taken, and the client then warns. A choice that the user makes after the first save and before its warning shows SHALL count as one between the first save and the next one, so the next save SHALL wait for a confirmation again. A save that the user makes in that time is dropped and SHALL NOT count.

#### Scenario: A choice before the warning shows
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client --device laptop` shows the layout `default`
- **AND** the user ran the command `/block-hide tabs`, then ran `/layout-use default` before the server answered, and then got the warning `a layout named laptop exists. Do the same again to replace it, or use /layout-save <name>`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** the same warning comes again
- **AND** `clients/layouts/laptop.toml` still holds its two lines

#### Scenario: A save before the warning shows
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client --device laptop` shows the layout `default`
- **AND** the user ran the command `/block-hide tabs`, then ran `/block-hide statusline` before the server answered, and then got the warning `a layout named laptop exists. Do the same again to replace it, or use /layout-save <name>`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
