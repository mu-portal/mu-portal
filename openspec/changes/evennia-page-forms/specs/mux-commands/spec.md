# Spec Delta

## ADDED Requirements

### Requirement: Evennia gets a pose to the last accounts paged
WHEN a line is `p` or `page` in any case, spaces and a text that starts with `;` and holds no `=`, the scripts of `evennia` SHALL send `page :` and the text after the `;`. Each other line that `mux.page` does not read SHALL pass as typed.

#### Scenario: A pose with no space and no name on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p ;'s hat`, `PAGE  ;s hat`, `p ;`, `p :waves`, `p ;'s a=b` and `w ;'s hat`
- **THEN** stdout is the lines `page :'s hat`, `page :s hat`, `page :`, `p :waves`, `page ;'s,a = b` and `w ;'s hat`
- **AND** stderr is empty
