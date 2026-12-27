# output-pane

## ADDED Requirements

### Requirement: A URL in a line is a link
The pane SHALL mark each URL with the scheme `http` or `https` in the text of a line as a link of the terminal, with the escape sequence OSC 8. Each row that holds a part of the URL SHALL have the link of the whole URL, and the rows of one URL SHALL have the same nonempty `id`. Two URLs in the lines on the screen SHALL NOT have the same `id`. The cells around the URL SHALL have no link. The unfinished line SHALL get its links in the same way.

#### Scenario: A URL in a line
- **GIVEN** a pane 60 columns wide that holds the line `See https://example.com/map, please`
- **WHEN** the client draws the screen
- **THEN** the terminal gets the characters `https://example.com/map` inside a link to `https://example.com/map`
- **AND** `See ` and `, please` are in no link

#### Scenario: A URL that wraps
- **GIVEN** a pane 20 columns wide that holds the line `https://example.com/a/long/path`
- **WHEN** the client draws the screen
- **THEN** each of the two rows is inside a link to `https://example.com/a/long/path`
- **AND** the two links have the same nonempty `id`

#### Scenario: Two lines with the same URL
- **GIVEN** a pane that holds two lines with the text `https://example.com/map`
- **WHEN** the client draws the screen
- **THEN** each row is inside a link to `https://example.com/map`, and the two links have different `id`s

#### Scenario: Another URL in the same cells
- **GIVEN** a pane shows the line `https://example.com/one` in its last row
- **WHEN** the pane shows the line `https://example.com/two` in that row
- **THEN** each cell of that row is in a link to `https://example.com/two`

#### Scenario: One URL two times in a line
- **GIVEN** a pane that holds the line `https://example.com/map https://example.com/map`
- **WHEN** the client draws the screen
- **THEN** the two links have different `id`s

#### Scenario: Two panes with the same line
- **GIVEN** a layout with two outputs that both show the line `https://example.com/map` of `main`
- **WHEN** the client draws the screen
- **THEN** the link in the first pane and the link in the second pane have different `id`s

#### Scenario: Another URL in the unfinished line
- **GIVEN** a pane shows the unfinished line `https://example.com/one`
- **WHEN** the unfinished line `https://example.com/two` takes its place
- **THEN** each cell of that row is in a link to `https://example.com/two`

#### Scenario: The unfinished line has a link
- **GIVEN** a pane whose unfinished line is `Visit https://example.com/map `
- **WHEN** the client draws the screen
- **THEN** `https://example.com/map` is inside a link to `https://example.com/map`

### Requirement: A link does not change its line
The text, the wrap, the selection and the copy of a line SHALL be the same with a link and with none. A click and a drag on a link SHALL do what they do on other text, and the client SHALL open no URL.

#### Scenario: The copy of a line with a link
- **GIVEN** a pane that holds the line `See https://example.com/map`, and a selection over the line
- **WHEN** the user copies the selection
- **THEN** the copy text is `See https://example.com/map`

### Requirement: Only a safe URL is a link
The target of a link SHALL be the URL as the line shows it, in its encoded form, which holds only the bytes 33 to 126. The pane SHALL show these as plain text with no link: a URL of another scheme, a URL that no parser accepts, a URL that holds a control character, and a URL whose encoded form is longer than 1,900 bytes. The pane SHALL look for URLs in the first 8 KiB of a line only, and a URL that this limit cuts SHALL have no link. No text of a game SHALL start, change or end a link.

#### Scenario: Another scheme
- **GIVEN** a pane that holds the line `file:///etc/passwd ftp://example.com/a javascript:alert(1)`
- **WHEN** the client draws the screen
- **THEN** no cell of that line is in a link

#### Scenario: A letter outside ASCII
- **GIVEN** a pane that holds the line `https://example.com/café`
- **WHEN** the client draws the screen
- **THEN** the terminal gets `https://example.com/café` inside a link to `https://example.com/caf%C3%A9`

#### Scenario: A control character in a URL
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `https://example.com/a` BEL `b`
- **THEN** no cell of that line is in a link

#### Scenario: A hidden character in a URL
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `https://example.com/a`, U+202E, `b`
- **THEN** the screen shows `https://example.com/ab` inside a link to `https://example.com/ab`

#### Scenario: A link of the game
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line ESC `]8;;https://evil.example/` ESC `\` `click` ESC `]8;;` ESC `\`
- **THEN** the screen shows `click`, and it is in no link

#### Scenario: The longest link
- **GIVEN** a pane that holds a line with a URL whose encoded form has 1,900 bytes and a line with one whose encoded form has 1,901 bytes
- **WHEN** the client draws the screen
- **THEN** the first URL is in a link, and the second URL is in none

#### Scenario: A URL at the end of the searched text
- **GIVEN** a pane that holds a line whose URL starts before the end of its first 8 KiB and ends after it
- **WHEN** the client draws the row of that URL
- **THEN** that URL is in no link

### Requirement: A picture is a link to its URL
The pane SHALL give each placeholder cell of an image the link of the URL of its image line. The rules for the scheme, the encoded form and the length of a link SHALL apply to that URL. The link SHALL NOT change the style of a placeholder cell.

#### Scenario: A drawn picture
- **GIVEN** a pane in a terminal with the kitty graphics protocol that shows the image of `https://example.com/map.png` in 2 rows
- **WHEN** the client draws the screen
- **THEN** the placeholder cells of the two rows are inside links to `https://example.com/map.png` with the same `id`
- **AND** the foreground color of each placeholder is the image id, and no placeholder is underlined

#### Scenario: A picture that failed
- **GIVEN** a pane that shows the reason of a failure and then `https://example.com/map.png` in the row of an image line
- **WHEN** the client draws the screen
- **THEN** `https://example.com/map.png` is inside a link to `https://example.com/map.png`, and the reason is in no link

#### Scenario: A drawn picture under a modal
- **GIVEN** a pane in a terminal with the kitty graphics protocol that shows a picture, and a theme whose `modal-backdrop` has a foreground color
- **WHEN** the user opens a modal
- **THEN** the foreground color of each placeholder is still the image id

#### Scenario: A picture with a long URL
- **GIVEN** a pane in a terminal with the kitty graphics protocol that shows the image of a URL whose encoded form has 1,901 bytes
- **WHEN** the client draws the screen
- **THEN** the pane shows the picture, and no placeholder is in a link
