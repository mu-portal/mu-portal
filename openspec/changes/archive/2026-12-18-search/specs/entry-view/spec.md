## ADDED Requirements

### Requirement: A name that is nearer to the filter ranks first
Among the entries whose name matches the filter, a name equal to the filter SHALL rank first, then each name that starts with it, then each other name. Among the other names, a word of the filter at the start of a word of the name SHALL rank before a word in its middle. The entries of which only the name with the description matches SHALL have the same order of ranks among them.

#### Scenario: A name that starts with the filter
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `conn`
- **THEN** the row of `connect` is above the row of `disconnect`

#### Scenario: An equal name
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `focus`
- **THEN** the first row of entries starts with `focus` and a space, and the row of `focus-next` is below it

## MODIFIED Requirements

### Requirement: The filter ranks the entries that match
IF the filter holds text, THEN each layout SHALL show one flat list of the entries that match it, with no heading. An entry SHALL match when the filter matches its name, or its name with its description after it, by the rule of the capability `text-match`. The list SHALL be in the order of the rank: the entries whose name matches, and then the others. The match SHALL ignore case, unless the filter holds an uppercase letter. Rows with the same rank SHALL keep the order of the registry.

#### Scenario: A filter in the help
- **GIVEN** the view is open in the help layout
- **WHEN** the user types `discon`
- **THEN** the first row of entries starts with `disconnect`
- **AND** no row of the view holds `Worlds` alone

#### Scenario: Case does not matter
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `UNDO`, and then removes it and types `undo`
- **THEN** after `UNDO` the list shows `no match`
- **AND** after `undo` the first row of entries starts with `undo`

#### Scenario: Two words of a name
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `foc nex`
- **THEN** the first row of entries starts with `focus-next`

#### Scenario: No loose match
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `fcsnx`
- **THEN** the list shows the one row `no match`
