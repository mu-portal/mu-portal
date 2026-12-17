# Spec Delta

## MODIFIED Requirements

### Requirement: An image falls back to its URL
An image line SHALL hold the URL of its image. In a terminal without the kitty graphics protocol, and for an image that the terminal does not hold, the pane SHALL show an image line as one text row that holds the URL. After a failure, the row SHALL start with the reason. The URL SHALL show each control character as U+FFFD. The copy text of an image line SHALL be the URL in every terminal.

#### Scenario: No kitty graphics
- **GIVEN** a pane in a terminal without the kitty graphics protocol
- **AND** an image line of 4 rows and 10 columns with the URL `https://example.com/map.png`
- **WHEN** the pane renders
- **THEN** the image line takes one row that shows `https://example.com/map.png`

#### Scenario: A URL with control characters
- **GIVEN** a pane in a terminal without the kitty graphics protocol, and an image line with the URL `https://x/` ESC `[2J` BEL
- **WHEN** the pane renders
- **THEN** the row shows `https://x/` U+FFFD `[2J` U+FFFD

#### Scenario: The copy of an image
- **GIVEN** a pane in a terminal with the kitty graphics protocol, and a selection over an image line with the URL `https://example.com/map.png`
- **WHEN** the user copies the selection
- **THEN** the copy text is `https://example.com/map.png`

#### Scenario: An image that the terminal does not hold yet
- **GIVEN** a pane in a terminal with the kitty graphics protocol, and an image line whose picture did not come yet
- **WHEN** the pane renders
- **THEN** the image line takes one row that shows its URL, and no cell is a placeholder

#### Scenario: An image that failed
- **GIVEN** an image line with the URL `https://example.com/map.png`, whose picture failed with the reason `the host answered with the status 404`
- **WHEN** the pane renders
- **THEN** the row shows `no picture, the host answered with the status 404: https://example.com/map.png`
- **AND** the copy text of the line is `https://example.com/map.png`

#### Scenario: An image in a pane of all worlds
- **GIVEN** a pane of all worlds with an image line of `alpha/aria` and the URL `https://example.com/map.png`
- **WHEN** the pane renders before the picture comes and after it
- **THEN** the first frame shows `alpha/aria: https://example.com/map.png`, and the second one shows the picture with no owner
- **AND** the copy text of the line is `https://example.com/map.png` in both

## ADDED Requirements

### Requirement: A picture that comes does not move the place of the reader
WHEN an image line changes between its URL and its picture, a pane at the bottom SHALL stay at the bottom, and a scrolled pane SHALL keep its top line. IF the top line is the image line itself, THEN its first row SHALL be the top row. A selection SHALL keep its copy text.

#### Scenario: A pane at the bottom
- **GIVEN** a pane at the bottom whose last line is an image line that shows its URL
- **WHEN** the picture of 5 rows comes
- **THEN** the last row of the picture is the last row of the pane

#### Scenario: A scrolled pane
- **GIVEN** a scrolled pane whose top line is `first`, with an image line under it
- **WHEN** the picture of 5 rows comes
- **THEN** the top line is still `first`

#### Scenario: The image line is the top line
- **GIVEN** a scrolled pane whose top row is the row 3 of a picture
- **WHEN** the terminal drops the picture, and the line shows its URL
- **THEN** the URL is the top row

#### Scenario: A selection over an image line
- **GIVEN** a selection from a text line before an image line to a text line after it
- **WHEN** the picture comes
- **THEN** the copy text does not change
