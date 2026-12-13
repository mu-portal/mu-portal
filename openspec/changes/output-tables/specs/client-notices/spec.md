# Spec Delta

## MODIFIED Requirements

### Requirement: No line has the mark of a notice
No line that the client adds SHALL hold the mark `-- ` in front of its text, also after the owner prefix of an output of all worlds.

#### Scenario: No mark
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.main]` `show = ["main"]` and `[outputs.notices]` `all_worlds = true`
- **AND** the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the commands `/nosuch` and `/layout list`, and sends `connect aria secret`
- **THEN** no row of the screen holds `-- `
