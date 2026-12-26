## MODIFIED Requirements

### Requirement: The top row of the frame names the world, the kinds and the time
The top row of the frame SHALL hold the title `Search`, the name of the world, the kinds, and the date and the time of the selected line. The kinds SHALL be `all lines`, `game lines`, `IC lines` or `sent lines`. The date and the time SHALL be in the time zone of the system of the client, as `YYYY-MM-DD HH:MM`. With no selected line, the top row SHALL hold no date.

#### Scenario: The world and the kinds
- **GIVEN** the client runs with the fake world `alpha/aria` as the current world
- **WHEN** the user presses Ctrl+F
- **THEN** the top row of the frame holds `Search`, `alpha/aria` and `all lines`

#### Scenario: The time of a line
- **GIVEN** the client runs in a time zone that is 5 hours behind UTC, and the journal holds one line of the game for `alpha/aria` with the time 2026-11-30 02:14 UTC
- **WHEN** the user presses Ctrl+F
- **THEN** the top row of the frame holds `2026-11-29 21:14`

#### Scenario: The date follows the selection
- **GIVEN** the client runs in the time zone UTC, and the journal holds two lines of the game for `alpha/aria`, with the times 2026-11-28 09:30 UTC and 2026-11-29 21:14 UTC
- **WHEN** the user presses Ctrl+F, and then Up
- **THEN** the top row of the frame holds `2026-11-29 21:14` first, and `2026-11-28 09:30` after Up

### Requirement: The review step names what goes to the game
The top row of the frame of the review step SHALL hold `Quote`, the name of the world, the count of the lines that go, the count of the sends, and the wait in milliseconds. The counts SHALL be those that the core gives for the marked lines, the prefix, the header and the footer of the review step. One line SHALL show as `1 line`, and one send as `1 send`.

#### Scenario: Two groups
- **GIVEN** `global.toml` sets `quote.prefix = "@emit "`, `quote.max_bytes = 20` and `quote.wait_ms = 500`, and the user marked the lines `aaaa`, `bbbb` and `cccc` of the fake world `alpha/aria`
- **WHEN** the user presses Alt+Enter
- **THEN** the top row of the frame holds `Quote`, `alpha/aria`, `3 lines`, `2 sends` and `wait 500 ms`

#### Scenario: One line
- **GIVEN** the fake world `alpha/aria` has no quote value, and the user marked the line `one`
- **WHEN** the user presses Alt+Enter
- **THEN** the top row of the frame holds `1 line`, `1 send` and `wait 1000 ms`

#### Scenario: The counts with a header and a footer
- **GIVEN** `global.toml` sets `quote.header = "replay starts"` and `quote.footer = "replay ends"`, and the user marked the lines `one` and `two` of the fake world `alpha/aria`
- **WHEN** the user presses Alt+Enter
- **THEN** the top row of the frame holds `4 lines` and `4 sends`
