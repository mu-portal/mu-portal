# Spec Delta

## MODIFIED Requirements

### Requirement: A line is a line of the game or a sent line
The call SHALL read the events of the kinds `line` from the game, `input` from the player, and `typed`, and no other event. A request SHALL name the kinds of line that it wants. A request that names no kind SHALL get the lines of the game and the sent lines. IF a request names the kind `LINE_KIND_UNSPECIFIED`, or a kind that the API does not have, THEN the call SHALL fail with `invalid_argument`.

#### Scenario: Two kinds named
- **GIVEN** the game of `alpha/aria` sent the line `Bob waves.`, and a client called `Send` for `alpha/aria` with the text `wave bob`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `bob` and the kinds `LINE_KIND_GAME` and `LINE_KIND_SENT`
- **THEN** the reply holds both lines

#### Scenario: An unspecified kind
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the kind `LINE_KIND_UNSPECIFIED`
- **THEN** the call fails with `invalid_argument`

#### Scenario: An unknown kind
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the kind 7, which the API does not have
- **THEN** the call fails with `invalid_argument`

#### Scenario: A sent line
- **GIVEN** a client called `Send` for `alpha/aria` with the text `say marker-11`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `marker-11` and no kind
- **THEN** the reply holds one event with the kind `input`, the source `player` and the text `say marker-11`

#### Scenario: Only the lines of the game
- **GIVEN** the game of `alpha/aria` sent the line `Bob waves.`, and a client called `Send` for `alpha/aria` with the text `wave bob`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `bob` and the kind of the lines of the game
- **THEN** the reply holds the line `Bob waves.` and no other line

#### Scenario: Only the sent lines, from the newest one
- **GIVEN** the game of `alpha/aria` sent the line `Bob waves.`, and a client called `Send` for `alpha/aria` with `one` and then with `two`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and the kind of the sent lines
- **THEN** the reply holds the events `two` and `one`, in this order, and no other event

#### Scenario: A prompt is no line
- **GIVEN** the game of `alpha/aria` sent the prompt `HP 20>` with no line end
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `HP 20`
- **THEN** the reply holds no event

#### Scenario: The login line is no line
- **GIVEN** the fake world `alpha/aria` reads its password from `ALPHA_PW`, and the world logged in
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and no kind
- **THEN** no event of the reply has the kind `login`

#### Scenario: Only the typed texts
- **GIVEN** a client called `Send` for `alpha/aria` with `/me waves`, and `RecordTyped` for `alpha/aria` with `//me waves`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and the kind `LINE_KIND_TYPED`
- **THEN** the reply holds one event, with the kind `typed`, the source `player` and the text `//me waves`

#### Scenario: A query finds a typed text
- **GIVEN** a client called `RecordTyped` for `alpha/aria` with `//me waves`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `waves` and the kind `LINE_KIND_TYPED`
- **THEN** the reply holds the `typed` event `//me waves`

#### Scenario: IC lines with the typed kind
- **WHEN** a client calls `SearchLines` with `ic` and the kind `LINE_KIND_TYPED`
- **THEN** the call fails with `invalid_argument`

#### Scenario: No kind gives no typed text
- **GIVEN** a client called `RecordTyped` for `alpha/aria` with `look`, and no client sent a line
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and no kind
- **THEN** the reply holds no event
