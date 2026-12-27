# Spec Delta

## MODIFIED Requirements

### Requirement: A default rule finds each channel line
The rule `mux-channel` SHALL give the streams `chan-<name>` and `main` to a line that starts with `[<name>] ` on `tinymux`, `rhostmush` and `evennia`, or with `<<name>> ` on `pennmush` and `aresmush`. `<name>` SHALL be 1 to 59 letters, digits, `-`, `_` and spaces, with no space first or last. A stream of more than 64 characters is a bad name. Any other line SHALL get no stream from this rule and no script error. On `aresmush`, `PM`, `OOC`, `FS3` and `FS3Combat` SHALL NOT be a `<name>`.

#### Scenario: Channels of TinyMUX
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `[Public] Bob says, “hi”`
  - `[Public] Bob has connected.`
  - `[Weather] Rain`
- **THEN** the first fields of the lines on stdout are, in order: `chan-public,main`, `chan-public,main`, `chan-weather,main`

#### Scenario: Channels of RhostMUSH
- **GIVEN** the game `alpha` extends `rhostmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `[Public] Bob says, "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `chan-public,main`

#### Scenario: Channels of Evennia
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `[Public] Bob: hi`
- **THEN** the first fields of the lines on stdout are, in order: `chan-public,main`

#### Scenario: Channels of PennMUSH
- **GIVEN** the game `alpha` extends `pennmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `<Public> Bob says, "hi"`
  - `<Chat | Public> Bob has connected.`
  - `[Weather] Rain`
- **THEN** the first fields of the lines on stdout are, in order: `chan-public,main`, `main`, `main`

#### Scenario: Channels of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `<Chat> Bob says, "hi"`
  - `<Chat, Public> Bob has connected.`
  - `<PM-Help> hi`
- **THEN** the first fields of the lines on stdout are, in order: `chan-chat,main`, `main`, `chan-pm-help,main`

#### Scenario: A page of AresMUSH is no channel
- **GIVEN** the game `alpha` extends `aresmush`, and `global.toml` sets `disable.rules = ["mux-page"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `<PM> (to Aria) Bob says, "hi"`
- **THEN** the first field of the line on stdout is `main`

#### Scenario: A name that spaces make too long
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[<name>] hi`, where `<name>` is 30 times the letter `a` with a space between each two
- **THEN** the first field of the line on stdout is `main`
- **AND** stderr holds one line that contains `mux-channel`

#### Scenario: The edges of a channel name
- **GIVEN** the games `alpha`, `beta`, `gamma` and `delta` extend `tinymux`, `evennia`, `pennmush` and `aresmush`
- **WHEN** the user runs `mu world match` for a character of each game with one line for each of these names: empty, `a`, `RP-Help`, `RP_request`, `RP Requests`, 59 letters `a`, 60 letters `a`, `Ch@t`, `Café`, `Pub` with a space before it and `Pub` with a space after it
- **AND** each line is `[<name>] hi` for `alpha` and `beta`, and `<<name>> hi` for `gamma` and `delta`
- **THEN** for each game, the first fields are `main`, `chan-a,main`, `chan-rp-help,main`, `chan-rp_request,main`, `chan-rp__requests,main`, `chan-` with the 59 letters and `,main`, and then `main` five times
- **AND** stderr is empty

#### Scenario: Lines of AresMUSH that are no channel
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `<OOC> Bob says, "hi"`
  - `<FS3> Bob rolls Alertness: Good (8 3 2)`
  - `<FS3Combat> Bob attacks Carol.`
  - `<Chat> <FS3> Bob rolls Alertness: Good (8 3 2)`
  - `<Ooc> Bob says, "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`, `main`, `chan-chat,main`, `chan-ooc,main`
