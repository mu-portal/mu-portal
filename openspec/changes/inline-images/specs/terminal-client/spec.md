# Spec Delta

## ADDED Requirements

### Requirement: The client asks for the pictures on the screen
WHERE the terminal has the kitty graphics protocol, the client SHALL draw pictures. It SHALL ask for a picture only after a frame showed its image line. WHERE the terminal has no kitty graphics protocol, the client SHALL show no image line and ask for no picture.

#### Scenario: A line on the screen
- **GIVEN** a terminal with the kitty graphics protocol
- **WHEN** an event names a picture, and a frame shows its image line
- **THEN** the client asks for the picture

#### Scenario: A line above the screen
- **GIVEN** a terminal with the kitty graphics protocol, and a pane whose image line is above the top row since its first frame
- **WHEN** the pane renders
- **THEN** the client asks for no picture
- **AND** after a scroll to the line, the client asks for it

#### Scenario: Five pictures on one screen
- **GIVEN** a frame that shows five image lines with five URLs
- **WHEN** the client asks for four of them, and the first answer comes
- **THEN** the client draws no frame for the fifth one before that answer, and then asks for it

#### Scenario: A terminal without the protocol
- **GIVEN** a terminal without the kitty graphics protocol
- **WHEN** an event names a picture
- **THEN** the pane shows only the text line, and the client asks for no picture

### Requirement: The terminal gets a picture before the frame that shows it
WHEN a picture comes, the client SHALL send it to the terminal before the first frame with its placeholders. Two image lines with the same content id SHALL use one picture of the terminal, and the client SHALL send it one time.

#### Scenario: A picture comes
- **GIVEN** an image line that shows its URL
- **WHEN** the client takes the answer with the picture
- **THEN** the update gives the effect that sends the picture, and the next frame shows its placeholders with the same image id

#### Scenario: The client lost a change
- **GIVEN** an answer waits in the core, and the queue of the client dropped the change that names it
- **WHEN** the client takes a new snapshot
- **THEN** the client takes the answer and sends the picture

#### Scenario: One picture at two URLs
- **GIVEN** two image lines with different URLs, whose answers have the same content id
- **WHEN** both answers come
- **THEN** the client sends one picture, and both lines show the same image id

### Requirement: A picture has a size in cells
The client SHALL show a picture at its size in pixels, and it SHALL round each side up to whole cells. It SHALL make a larger picture smaller, with its proportions, to at most 40 columns and 20 rows. IF the terminal does not give the size of a cell, THEN the client SHALL use 10 by 20 pixels.

#### Scenario: A small picture
- **GIVEN** a cell of 10 by 20 pixels
- **WHEN** a picture of 95 by 41 pixels comes
- **THEN** it takes 10 columns and 3 rows

#### Scenario: A wide picture
- **GIVEN** a cell of 10 by 20 pixels
- **WHEN** a picture of 960 by 480 pixels comes
- **THEN** it takes 40 columns and 10 rows

#### Scenario: A high picture
- **GIVEN** a cell of 10 by 20 pixels
- **WHEN** a picture of 400 by 800 pixels comes
- **THEN** it takes 20 columns and 20 rows

#### Scenario: A thin picture
- **GIVEN** a cell of 10 by 20 pixels
- **WHEN** a picture of 960 by 1 pixels comes
- **THEN** it takes 40 columns and 1 row

#### Scenario: No cell size
- **GIVEN** a terminal that does not give the size of a cell
- **WHEN** a picture of 100 by 100 pixels comes
- **THEN** it takes 10 columns and 5 rows

### Requirement: An error of the terminal shows
IF the terminal answers a picture with an error, THEN each image line of that picture SHALL show its URL with the error as the reason. The client SHALL remember the last 512 refused pictures and SHALL NOT send one of them again. No part of the answer SHALL act as a key.

#### Scenario: A refused picture
- **GIVEN** the client sent a picture with the id 300
- **WHEN** the terminal answers ESC `_Gi=300;ENOMEM:no space` ESC `\`, and then the answer to the device attributes
- **THEN** the row shows `no picture, the terminal refused it (ENOMEM:no space)` and the URL
- **AND** the editor gets no text

#### Scenario: An accepted picture
- **GIVEN** the client sent a picture
- **WHEN** the terminal answers only the device attributes
- **THEN** the line still shows the picture

#### Scenario: Two pictures in a row
- **GIVEN** the client sent the pictures 300 and 301
- **WHEN** the device attributes come for the first, and then an error for 301 and the device attributes again
- **THEN** only the line of 301 shows a reason

#### Scenario: A key between two answers
- **GIVEN** the client sent a picture and waits for the answer
- **WHEN** the user types `a`
- **THEN** the editor holds `a`

#### Scenario: A long answer
- **WHEN** the terminal answers a picture with an error text of 600 characters, and then the answer to the device attributes
- **THEN** the line shows its URL and the start of the error, and the editor gets no text

#### Scenario: The refused picture at another URL
- **GIVEN** the terminal refused a picture
- **WHEN** an answer for another URL has the same content id
- **THEN** the client sends nothing, and the line shows the same reason

#### Scenario: An answer for an unknown picture
- **WHEN** the terminal answers with an error for an image id that the client did not send
- **THEN** no line changes, and the editor gets no text

### Requirement: The client asks again only if that can help
IF an answer says that a later request cannot work, THEN the client SHALL NOT ask for that URL again while it holds the failure. IF a later request can work, THEN the client SHALL ask again with the first frame that shows the line at least 60 seconds after the answer. The client SHALL hold at most 512 failures, and the oldest one SHALL go first.

#### Scenario: A failure that stays
- **GIVEN** an answer that the address is not public
- **WHEN** frames show the line for 10 minutes
- **THEN** the client asks no second time

#### Scenario: A failure that can pass
- **GIVEN** an answer that says that a later request can work
- **WHEN** a frame shows the line after 59 seconds and another one after 60 seconds
- **THEN** the client asks again only with the second frame

### Requirement: The terminal holds few pictures
The client SHALL keep at most 64 pictures in the terminal. WHEN one more comes, the client SHALL delete the picture whose lines were on the screen the longest time ago, and those lines SHALL show their URL. It SHALL NOT delete a picture of the last frame. WHILE the last frame shows 64 pictures, the client SHALL ask for no other one. WHEN the line of a deleted picture is on the screen again, the client SHALL ask for it again. At its end, the client SHALL delete each picture that it sent.

#### Scenario: One more picture
- **GIVEN** 64 pictures in the terminal, and the first one is on the screen
- **WHEN** one more picture comes
- **THEN** the client deletes the picture that was on the screen the longest time ago, and not the first one

#### Scenario: More than 64 pictures on one screen
- **GIVEN** a frame that shows 65 image lines with 65 pictures
- **WHEN** 64 pictures are in the terminal, and more frames follow
- **THEN** the last line shows its URL, the client deletes no picture, and it makes no new request

#### Scenario: Back to a deleted picture
- **GIVEN** the client deleted a picture from the terminal
- **WHEN** a frame shows its line again
- **THEN** the line shows its URL, and the client asks for the picture

#### Scenario: The end of the client
- **GIVEN** the client sent 2 pictures
- **WHEN** the user quits
- **THEN** the terminal gets the command that deletes each of the 2 pictures
