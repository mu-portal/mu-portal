# Spec Delta

## ADDED Requirements

### Requirement: Evennia gets a pose to the last accounts paged
WHEN a line is `p` or `page` in any case, spaces and a text that starts with `;` and holds no `=`, the scripts of `evennia` SHALL send `page :` and the text after the `;`. Each other line that `mux.page` does not read SHALL pass as typed.

#### Scenario: A pose with no space and no name on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p ;'s hat`, `PAGE  ;s hat`, `p ;`, `p :waves`, `p ;'s a=b`, `w ;'s hat` and ` p ;x`
- **THEN** stdout is the lines `page :'s hat`, `page :s hat`, `page :`, `p :waves`, `page ;'s,a = b`, `w ;'s hat` and ` p ;x`
- **AND** stderr is empty

## MODIFIED Requirements

### Requirement: A line that is not a clear form passes each type
WHEN a line that is not a clear form reaches the scripts of a built-in type, the game SHALL get the line as typed, except a line that the requirement "Evennia gets a pose to the last accounts paged" rewrites. No script error SHALL come from the scripts of the type. This SHALL hold for a line of any length that `mu world input` takes.

#### Scenario: Other lines on each type
- **GIVEN** five configurations, where `games/alpha.toml` sets `extends` to `tinymux`, `pennmush`, `rhostmush`, `aresmush` or `evennia`
- **AND** the stdin lines are: `p`, `p hi`, `p =hi`, `p , ,=hi`, `page/noeval Bob=hi`, `w hi`, `r Bob=hi`, `emit`, `emitter hi`, `@emit/room hi`, `;s here` and `pose Bob=hi`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with those lines on each configuration
- **THEN** stdout is each line as typed, in the same order
- **AND** stderr is empty

#### Scenario: A long line on each type
- **GIVEN** the same five configurations
- **AND** the stdin lines are 65,536 letters `a`, and `p Bob=` and letters `a` to a length of 65,536 characters
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with those lines on each configuration
- **THEN** stdout holds the first line as typed, and the second line as typed or as the type rewrites a page
- **AND** stderr is empty
