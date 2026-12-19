# Spec Delta

## ADDED Requirements

### Requirement: ListWorlds gives the quote values of each world
Each world of the reply of `ListWorlds` SHALL carry the quote values of its configuration: `prefix`, `escape`, `max_bytes` and `wait_ms`. A world whose configuration sets no `quote` SHALL carry an empty prefix, no escape, `max_bytes` 0 and `wait_ms` 1000. The reply SHALL NOT carry `quote.exclude`.

#### Scenario: A world of the type tinymux
- **GIVEN** the game `alpha` extends `tinymux`, and the character `alpha/aria` sets `quote.wait_ms = 500`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the prefix `@emit `, the escape `\%` for `%`, `max_bytes` 3000 and `wait_ms` 500

#### Scenario: A world with no quote table
- **GIVEN** a configured world `beta/bryn` whose user type sets no `quote`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `beta/bryn` with an empty prefix, no escape, `max_bytes` 0 and `wait_ms` 1000

#### Scenario: A wait of zero
- **GIVEN** `global.toml` sets `quote.wait_ms = 0`, and a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with `wait_ms` 0

#### Scenario: New values after a reload
- **GIVEN** a server runs with the world `alpha/aria`, whose game sets `quote.prefix = "say "`
- **WHEN** the user changes that value to `"pose "`, runs `mu config reload`, and a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the prefix `pose `

### Requirement: A reload applies the quote values of a changed world
A reload SHALL apply the changed `quote` values of a world at once, with no new connect. A change of `prefix`, `escape`, `max_bytes` or `wait_ms` SHALL count as a change of the list of the worlds. A change of `quote.exclude` alone SHALL also reach the server, and it SHALL apply to the next call of `SearchLines`.

#### Scenario: A client learns the new prefix
- **GIVEN** a client reads the stream of a server with the world `alpha/aria`, whose game sets `quote.prefix = "say "`
- **WHEN** the user changes that value to `"pose "` and runs `mu config reload`
- **THEN** the stream tells the client that the list of the worlds changed, and `alpha/aria` stays connected

### Requirement: A fake world has the quote table of the global layer
A fake world SHALL have the `quote` table that `global.toml` sets, and no other quote value.

#### Scenario: The global layer sets a prefix
- **GIVEN** `global.toml` sets `quote.prefix = "@emit "` and `quote.max_bytes = 100`, and a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the prefix `@emit `, `max_bytes` 100, no escape and `wait_ms` 1000

#### Scenario: No configuration directory
- **GIVEN** a server runs with the fake world `alpha/aria` and no configuration directory
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with an empty prefix, no escape, `max_bytes` 0 and `wait_ms` 1000
