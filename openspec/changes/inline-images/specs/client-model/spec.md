# Spec Delta

## MODIFIED Requirements

### Requirement: A line has a kind and no part of the theme
Each line SHALL have a kind: a line of a game, an echo, a line of the system, a notice with its level, or an image with the number of its event. A line SHALL have its text and the styles that the game gave it. It SHALL hold neither a leader nor a style of the theme. A line in a pane of all worlds SHALL name its owner apart from the text.

#### Scenario: A notice
- **WHEN** the user runs the command `/nosuch`
- **THEN** the newest line of the pane of `main` has the kind warning and the text `unknown command /nosuch`

#### Scenario: A line with a color of the game
- **WHEN** the game sends `a`, the code for red, and `b`
- **THEN** the line has the text `ab`, and one style with the color red that starts at `b`

#### Scenario: A pane of all worlds
- **GIVEN** a layout with an output that shows `pages` of all worlds
- **WHEN** the game of `alpha/aria` sends the line `hi` in the stream `pages`
- **THEN** the line of that pane has the owner `alpha/aria` and the text `hi`

### Requirement: Each other change names its parts
WHEN something other than a new line changes, the core SHALL give the listener one change with the names of the parts that changed. The parts SHALL be the worlds, the focus, the layout, the edit of the layout and the notices that show. They SHALL also be the load of the journal, the configuration of the client, the returned texts, the pictures that wait for the client, and one pane.

#### Scenario: The focus moves
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, where `beta/bryn` is unseen
- **WHEN** the focus moves from `alpha/aria` to `beta/bryn`
- **THEN** the change names the focus and the worlds, and it names no pane

#### Scenario: A prompt changes
- **WHEN** the game sends a prompt
- **THEN** the change names the pane that shows the prompt

#### Scenario: The theme changes
- **WHEN** the core applies a configuration with another theme
- **THEN** the change names the configuration of the client

#### Scenario: A notice goes after its time
- **GIVEN** a warning shows, and its time ends after 10 seconds
- **WHEN** 10 seconds pass
- **THEN** the change names the notices, and a new snapshot holds no warning

#### Scenario: A notice shows until its time
- **GIVEN** a warning shows, and its time ends after 10 seconds
- **WHEN** 1 millisecond less than 10 seconds pass
- **THEN** the listener gets no change, and a new snapshot holds the warning

#### Scenario: A picture comes
- **GIVEN** the client asked for a picture
- **WHEN** the server answers with it
- **THEN** the change names the pictures, and it names no pane

## ADDED Requirements

### Requirement: A picture gets an image line under its text line
WHERE the client said that it draws pictures, the core SHALL add one image line for each picture that an event names. The image lines SHALL come directly after the text line, in the order of the event, in each pane that shows the text line. The text of an image line SHALL be the URL. An image line SHALL NOT mark its world as unseen a second time.

#### Scenario: Two pictures
- **GIVEN** a client that draws pictures
- **WHEN** an event with the number 7 names the pictures `https://example.com/a.png` and `https://example.com/b.png`
- **THEN** the pane gets the text line, an image line with the first URL and one with the second, and both have the event number 7

#### Scenario: A client that draws no pictures
- **GIVEN** a client that did not say that it draws pictures
- **WHEN** an event names a picture
- **THEN** the pane gets only the text line

#### Scenario: Two panes
- **GIVEN** a client that draws pictures, and a layout with two outputs that show the stream `pages`
- **WHEN** an event in that stream names a picture
- **THEN** each of the two panes gets the text line and directly after it the image line

#### Scenario: A line that no pane shows
- **GIVEN** a client that draws pictures
- **WHEN** an event in a stream that no pane shows names a picture
- **THEN** no pane gets a line

#### Scenario: A load of the journal
- **GIVEN** a client that draws pictures
- **WHEN** the journal loads with an event that names a picture
- **THEN** a page of the pane holds the text line and directly after it the image line

### Requirement: The core asks for a picture only when the client asks
WHEN the client asks for the picture of an event and a URL, the core SHALL call the server for it. While a call for that URL runs, or its answer waits for the client, a second request for the URL SHALL make no call. The core SHALL have at most 4 such calls and waiting answers. A request past that SHALL make no call, and the core SHALL say so to the client.

#### Scenario: No request
- **WHEN** an event names a picture, and the client does not ask for it
- **THEN** the server gets no call for a picture

#### Scenario: Two requests for one URL
- **WHEN** the client asks for one URL two times before the answer
- **THEN** the server gets one call

#### Scenario: Five requests
- **WHEN** the client asks for five URLs before the first answer
- **THEN** the server gets four calls, and the core refuses the fifth request

#### Scenario: A request after an answer
- **GIVEN** four calls run
- **WHEN** one answer comes, the client takes it, and the client asks for the fifth URL
- **THEN** the server gets a call for the fifth URL

### Requirement: The client takes each answer one time
The core SHALL keep the answer for a picture until the client takes it, and then it SHALL keep no part of it. An answer SHALL be the picture with its content id and its size in pixels, or a reason and whether a later request can work. A call that failed SHALL give a reason, and a later request can work.

#### Scenario: A picture
- **WHEN** the server answers with a picture, and the client takes the answers two times
- **THEN** the first time gives the picture, and the second time gives nothing

#### Scenario: A failure
- **WHEN** the server answers that the address is not public
- **THEN** the client gets that reason, and that a later request cannot work

#### Scenario: The server is gone
- **WHEN** the call for a picture fails because the server is gone
- **THEN** the client gets a reason, and that a later request can work

#### Scenario: A snapshot before the client reads the change
- **GIVEN** the server answered with a picture, and the listener did not get the change yet
- **WHEN** the client takes a snapshot, and then takes the answers
- **THEN** the snapshot says that one answer waits, and the client gets the picture
