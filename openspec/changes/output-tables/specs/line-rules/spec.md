# Spec Delta

## MODIFIED Requirements

### Requirement: A stream name is an id
A stream name SHALL be lower case. Before mu checks a name, it SHALL turn each upper-case letter to lower case. A stream name SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. It SHALL start with a letter, and SHALL NOT be a word of the layout sentences. These are the rules of a block id, so a stream name can also be the id of an `output`.

#### Scenario: A name that is a word of the sentences
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = "with"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `with`
- **AND** the exit status is 1

#### Scenario: The length of a name
- **GIVEN** `global.toml` has the rule `long` with `pattern = '^(\w+)$'` and `stream = "$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with a line of 64 letters `a` and a line of 65 letters `b`
- **THEN** the first fields of the two lines on stdout are the 64 letters `a` and `main`

#### Scenario: A word that the sentences no longer use
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = "showing"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0
