# Spec Delta

## REMOVED Requirements

### Requirement: The filter ranks the entries that match
**Reason**: One scenario gets a new title, and OpenSpec refuses a delta that changes the title of a scenario inside a requirement.
**Migration**: The requirement "The filter shows the matches in one ranked list" holds the same text and each scenario.

## ADDED Requirements

### Requirement: The filter shows the matches in one ranked list
IF the filter holds text, THEN each layout SHALL show one flat list of the entries that match it, with no heading. An entry SHALL match when the filter matches its name, or its name with its description after it, by the rule of the capability `text-match`. The list SHALL be in the order of the rank: the entries whose name matches, and then the others. The match SHALL ignore case, unless the filter holds an uppercase letter. Rows with the same rank SHALL keep the order of the registry.

#### Scenario: A filter in the help
- **GIVEN** the view is open in the help layout
- **WHEN** the user types `discon`
- **THEN** the first row of entries starts with `world-disconnect`
- **AND** no row of the view holds `Worlds` alone

#### Scenario: An uppercase letter makes the match read case
- **GIVEN** the view is open in the palette layout with an empty filter, and the registry holds the entry `editor-undo`
- **WHEN** the user types `UNDO`, then presses Backspace four times and types `editor-undo`
- **THEN** after `UNDO` the list shows the one row `no match`
- **AND** after `editor-undo` the first row of entries starts with `editor-undo`

#### Scenario: Two words of a name
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `wor nex`
- **THEN** the first row of entries starts with `world-next`

#### Scenario: No loose match
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `wdcnt`
- **THEN** the list shows the one row `no match`
