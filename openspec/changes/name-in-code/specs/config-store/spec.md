## ADDED Requirements

### Requirement: The JSON of a layout holds the name and the kind of each block
With `--json`, `mu layout block-list <name>` SHALL print each entry with the name of its block under the key `name` and the kind of its block under the key `kind`. No entry SHALL hold the key `id`.

#### Scenario: The keys of an entry
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout block-list side --width 80 --height 24 --json`
- **THEN** the keys `name` of the five entries hold `main`, `tabs`, `editor`, `statusline` and `notices`, in that order
- **AND** the entry with the name `main` holds `output` under the key `kind`
- **AND** the entry with the name `notices` holds `output` under the key `kind`
- **AND** no entry holds the key `id`
