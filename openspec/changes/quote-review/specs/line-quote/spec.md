# Spec Delta

## MODIFIED Requirements

### Requirement: A quote says its counts before it goes
WHEN a client asks for the plan of a quote with a world, lines, a prefix, a header and a footer, the core SHALL give the count of the lines that go, the count of the texts, and the wait, the prefix, the header and the footer of the world, and it SHALL send nothing. The counts SHALL be those of the quote that the same values give. The header and the footer SHALL count as one line and one text each.

#### Scenario: The plan of a quote
- **GIVEN** the world `alpha/aria` has the line break `%r`, `max_bytes` 20, the prefix `@emit ` and the wait 500 ms
- **WHEN** the client asks for the plan of a quote with the lines `aaaa`, `bbbb`, `cccc` and an empty line, and the prefix `@emit `
- **THEN** the plan holds 3 lines, 2 texts, the wait 500 ms and the prefix `@emit `
- **AND** the server gets no call of `Send`

#### Scenario: An empty line inside a group counts
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 100
- **WHEN** the client asks for the plan of a quote with the lines `one`, an empty line and `two`, and an empty prefix
- **THEN** the plan holds 3 lines and 1 text

#### Scenario: A world with no quote value
- **GIVEN** the world `alpha/aria` has no quote value
- **WHEN** the client asks for the plan of a quote with the line `one` and an empty prefix
- **THEN** the plan holds 1 line, 1 text, the wait 1000 ms and an empty prefix

#### Scenario: A world with the wait 0
- **GIVEN** the reply of `ListWorlds` gave `alpha/aria` quote values with `wait_ms` 0
- **WHEN** the client asks for the plan of a quote with the line `one` and an empty prefix
- **THEN** the plan holds the wait 0 ms

#### Scenario: The plan of a quote with a header and a footer
- **GIVEN** the world `alpha/aria` has the line break `%r`, `max_bytes` 20, the header `replay starts` and the footer `replay ends`
- **WHEN** the client asks for the plan of a quote with the lines `aaaa`, `bbbb` and `cccc`, the prefix `@emit `, that header and that footer
- **THEN** the plan holds 5 lines and 4 texts, the header `replay starts` and the footer `replay ends`

#### Scenario: The plan without the header of the world
- **GIVEN** the world `alpha/aria` has the header `replay starts`
- **WHEN** the client asks for the plan of a quote with the line `one`, and an empty prefix, header and footer
- **THEN** the plan holds 1 line and 1 text, and the header `replay starts`

## ADDED Requirements

### Requirement: A quote can have a header and a footer
A client SHALL give the core a header and a footer with each quote, and an empty text SHALL mean none. The header SHALL be the first text of the quote and the footer the last one, each with the prefix before it. The core SHALL NOT join them with a line or with a group, and it SHALL NOT replace a character of them by the escape table.

#### Scenario: A header and a footer around two lines
- **GIVEN** the world `alpha/aria` has no quote value
- **WHEN** the client gives a quote with the lines `one` and `two`, the prefix `@emit `, the header `replay starts` and the footer `replay ends`
- **THEN** the texts of the quote are `@emit replay starts`, `@emit one`, `@emit two` and `@emit replay ends`, in this order

#### Scenario: A header with groups
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 100
- **WHEN** the client gives a quote with the lines `one` and `two`, an empty prefix, the header `replay starts` and an empty footer
- **THEN** the texts of the quote are `replay starts`, and then `one`, a line feed and `two`

#### Scenario: A header that is longer than the size limit
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 10
- **WHEN** the client gives a quote with the line `one`, an empty prefix, a header of 30 letters `x` and an empty footer
- **THEN** the texts of the quote are the 30 letters `x`, and `one`

#### Scenario: A header with a key of the escape table
- **GIVEN** the world `alpha/aria` has the escape table `%` to `\%`
- **WHEN** the client gives a quote with the line `5%`, an empty prefix, the header `%chreplay` and an empty footer
- **THEN** the texts of the quote are `%chreplay` and `5\%`

#### Scenario: The header of the world and a quote with none
- **GIVEN** the world `alpha/aria` has the header `replay starts`
- **WHEN** the client gives a quote with the line `one`, and an empty prefix, header and footer
- **THEN** the one text of the quote is `one`

### Requirement: A header and a footer have limits
A header and a footer SHALL each hold at most 256 characters and no control character. IF one of them breaks a limit, or none of the lines of the quote holds a character other than white space, THEN the core SHALL NOT take the quote, and it SHALL give a warning that names the reason. The header and the footer SHALL NOT count for the limit of 1000 lines.

#### Scenario: The edges of a header and a footer
- **WHEN** the client gives quotes whose header is 256 letters `é`, 257 letters `é`, or `a` with a tab, and quotes whose footer is each of these texts
- **THEN** the core took the two quotes with 256 letters, and it did not take the other four
- **AND** the warning of each refused quote names `header` or `footer`, the text that breaks the limit

#### Scenario: 1000 lines with a header and a footer
- **WHEN** the client gives a quote with 1000 lines, a header and a footer
- **THEN** the core took the quote

#### Scenario: Only empty lines between a header and a footer
- **WHEN** the client gives a quote with an empty line, a header and a footer
- **THEN** the core did not take the quote, and a warning contains `no line to send`
