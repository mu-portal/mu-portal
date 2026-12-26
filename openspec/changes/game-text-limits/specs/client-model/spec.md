# Spec Delta

## ADDED Requirements

### Requirement: The core leaves hidden characters out of a line
The core SHALL leave these hidden characters out of each text that it gives as a line, as an unfinished line or as a line of a search: U+202A to U+202E, U+2066 to U+2069, and each character from U+E0000 to U+E007F that is not part of a flag. A flag here is U+1F3F4 and directly after it the tag characters `gbeng`, `gbsct` or `gbwls` and U+E007F. The core SHALL keep each other character, and each style SHALL stay on its characters.

#### Scenario: A character that turns the order around
- **WHEN** the game sends the line `g`, U+202E, `old`
- **THEN** the line has the text `gold`

#### Scenario: Each direction character
- **WHEN** the game sends one line for each of the nine characters U+202A to U+202E and U+2066 to U+2069, with the character between `a` and `b`
- **THEN** each of the nine lines has the text `ab`

#### Scenario: Hidden tag characters
- **WHEN** the game sends the line `hi` and after it the tag characters of `secret`
- **THEN** the line has the text `hi`

#### Scenario: The three flags
- **WHEN** the game sends a line with the flags of England, Scotland and Wales
- **THEN** the text of the line holds the three flags with each of their characters

#### Scenario: A flag that is not one of the three
- **WHEN** the game sends the line U+1F3F4, the tag characters `ustx` and U+E007F
- **THEN** the text of the line is U+1F3F4 alone

#### Scenario: A hidden character inside a flag
- **WHEN** the game sends the flag of Wales with U+202E between two of its tag characters
- **THEN** the text of the line is U+1F3F4 alone

#### Scenario: Characters that stay
- **WHEN** the game sends a line with U+200B, U+200C, U+200D, U+200E, U+200F, U+061C, U+2060 and U+FEFF
- **THEN** the text of the line holds each of them

#### Scenario: The style after a hidden character
- **WHEN** the game sends `a`, U+202E, the code for red, and `b`
- **THEN** the line has the text `ab`, and one style with the color red that starts at `b`

#### Scenario: A prompt
- **WHEN** the game sends the prompt `HP`, U+202E, `>`
- **THEN** the unfinished line has the text `HP>`

#### Scenario: A line of a search
- **GIVEN** the journal holds the game line `g`, U+202E, `old` with the code for red before `old`
- **WHEN** a client opens the newest lines of that world
- **THEN** the page gives that line with the text `gold`, and the color red on `old`

#### Scenario: A quote
- **GIVEN** the world `alpha/aria` has no quote value, and a page of a search gave the game line `g`, U+202E, `old`
- **WHEN** the client gives a quote with that line and an empty prefix
- **THEN** the one text of the quote is `gold`

### Requirement: A line says that hidden characters were left out
Each line, each unfinished line and each line of a search SHALL say whether the core left a hidden character out of it. A line of a picture, a line of the system, a notice and an echo SHALL always say no.

#### Scenario: A line with a hidden character
- **WHEN** the game sends the line `g`, U+202E, `old`
- **THEN** the line says that a hidden character was left out

#### Scenario: A line with none
- **WHEN** the game sends the line `gold`, and then a line with the flag of Wales
- **THEN** neither line says that a hidden character was left out

#### Scenario: A line of only hidden characters
- **WHEN** the game sends a line of only U+202E
- **THEN** the line has an empty text, and it says that a hidden character was left out

#### Scenario: A sent line
- **WHEN** the player sends `g`, U+202E, `old`, and an output shows the stream `sent`
- **THEN** the echo has the text `> gold`, and it does not say that a hidden character was left out

#### Scenario: A notice and a line of the system
- **WHEN** the user runs the command `/no`, U+202E, `such`, and the event of a login comes whose text holds U+202E
- **THEN** neither the text of the notice nor the text of the line of the system holds U+202E
- **AND** neither line says that a hidden character was left out

#### Scenario: A line of a picture
- **GIVEN** the client draws pictures
- **WHEN** an event of a game line names a picture whose URL holds U+202E
- **THEN** the line of the picture does not say that a hidden character was left out

### Requirement: A picture keeps the URL that the event names
The core SHALL ask the server for a picture with the URL as the event names it, also if that URL holds a hidden character.

#### Scenario: A URL with a hidden character
- **GIVEN** the client draws pictures, and an event of a game line names a picture whose URL holds U+202E
- **WHEN** the client asks for the picture of the line of that URL
- **THEN** the server gets a call with the URL as the event names it

### Requirement: A prompt of only hidden characters changes nothing
IF the text of a prompt holds no character but white space after the core removes the escape codes and the hidden characters, THEN the core SHALL keep the unfinished line of each pane, and the prompt SHALL NOT mark its world as unseen.

#### Scenario: A pane with a prompt
- **GIVEN** a pane with the unfinished line `HP: 10>`
- **WHEN** the game sends a prompt of only U+202E
- **THEN** the newest page still holds the unfinished line `HP: 10>`

#### Scenario: No unseen mark
- **GIVEN** the current world is `alpha/aria`, and `beta/bryn` has no unseen mark
- **WHEN** the game of `beta/bryn` sends a prompt of U+202E and a space
- **THEN** `beta/bryn` has no unseen mark

### Requirement: What ends an unfinished line
An unfinished line SHALL stay WHILE only lines of the system, notices and anti-idle lines come to its pane. WHEN the pane gets a line of a game, a line of a script or the echo of a line that the player sent, the unfinished line SHALL go. WHEN a world connects or disconnects, the unfinished line of each pane of that world SHALL go.

#### Scenario: A notice
- **GIVEN** the pane of `main` has the unfinished line `HP: 10>`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the newest page holds the notice, and still the unfinished line `HP: 10>`

#### Scenario: A line of the system
- **GIVEN** the pane of `main` has the unfinished line `HP: 10>`
- **WHEN** the event of a login comes for that world
- **THEN** the newest page holds the line of the system, and still the unfinished line `HP: 10>`

#### Scenario: An anti-idle line
- **GIVEN** an output shows the streams `main` and `sent`, and its pane has the unfinished line `HP: 10>`
- **WHEN** mu sends an anti-idle line to the game
- **THEN** the newest page of that pane holds the echo, and still the unfinished line `HP: 10>`

#### Scenario: The echo in the same pane
- **GIVEN** an output shows the streams `main` and `sent`, and its pane has the unfinished line `HP: 10>`
- **WHEN** the player sends `look`
- **THEN** the newest page of that pane holds `> look`, and no unfinished line

#### Scenario: The echo in another pane
- **GIVEN** one output shows `main`, another one shows `sent`, and the pane of `main` has the unfinished line `HP: 10>`
- **WHEN** the player sends `look`
- **THEN** the newest page of the pane of `main` still holds the unfinished line `HP: 10>`

#### Scenario: A line of a script
- **GIVEN** the pane of `main` has the unfinished line `HP: 10>`
- **WHEN** a script records an echo event in the stream `main` of that world
- **THEN** the newest page holds the line of the script, and no unfinished line

#### Scenario: A disconnect
- **GIVEN** the world `alpha/aria` has two panes, for `main` and for `chat`, each with an unfinished line
- **WHEN** the world disconnects
- **THEN** neither pane has an unfinished line, and a change names each of the two panes

#### Scenario: A connect
- **GIVEN** the pane of `main` of `alpha/aria` has the unfinished line `HP: 10>`
- **WHEN** the event of a connect of that world comes
- **THEN** the newest page holds the line of the connect, and no unfinished line

#### Scenario: Another world disconnects
- **GIVEN** the pane of `main` of `alpha/aria` has the unfinished line `HP: 10>`
- **WHEN** the world `beta/bryn` disconnects
- **THEN** the newest page of that pane still holds the unfinished line `HP: 10>`

### Requirement: A change with lines says if it ends the unfinished line
Each change with new lines of a pane SHALL say whether these lines end the unfinished line of the pane. If one line of the change ends it, the change SHALL say so.

#### Scenario: Only a notice
- **GIVEN** the pane of `main` has an unfinished line
- **WHEN** the user runs the command `/nosuch`
- **THEN** the listener gets a change with the notice that does not end the unfinished line

#### Scenario: A line of the game and a line of the system in one change
- **GIVEN** the pane of `main` has an unfinished line, and the listener did not take a change yet
- **WHEN** the game sends a line, and then the event of a login comes for that world
- **THEN** the listener gets one change with both lines, and that change ends the unfinished line

### Requirement: The core gives blink only with the setting
The styles of a line, of an unfinished line and of a line of a search SHALL hold no slow blink and no rapid blink WHILE the configuration of the client has `game-blink` off. A change of the setting SHALL act on each line that comes after it, and SHALL NOT change a line that a pane holds.

#### Scenario: Blink is off
- **GIVEN** the configuration of the client has `game-blink` off
- **WHEN** the game sends a line with the text `x` in red with SGR 5, and a line with the text `y` with SGR 6
- **THEN** the style of `x` has the color red and no blink, and `y` has the default style

#### Scenario: Blink is on
- **GIVEN** the configuration of the client has `game-blink` on
- **WHEN** the game sends `x` with SGR 5, and `y` with SGR 6
- **THEN** `x` has slow blink, and `y` has rapid blink

#### Scenario: A change between two lines
- **GIVEN** the configuration has `game-blink` off, and the game sent the line `one` with SGR 5 and no reset
- **WHEN** the client gets a configuration with `game-blink` on, and the game sends the line `two`
- **THEN** `one` has no blink, and `two` has slow blink

### Requirement: A pane has no limit of styles
Each line of a pane SHALL have the styles that it came with, whatever the number of different styles in that pane is.

#### Scenario: More than 65536 styles
- **WHEN** the game sends 70000 lines, each with another 24-bit color
- **THEN** the last line has its own color

#### Scenario: More than 65536 styles in a few lines
- **WHEN** the game sends 4000 lines of 20 letters, each letter with another 24-bit color
- **THEN** each letter of the last line has its own color

#### Scenario: The same style in lines that follow each other
- **WHEN** the game sends 5000 lines, each with the color red
- **THEN** each of the 5000 lines has the color red

#### Scenario: The first line after a reset
- **GIVEN** a pane with a line in red
- **WHEN** the journal of the server resets, and the game then sends a line in red
- **THEN** the new line has the color red

#### Scenario: The same style in many lines
- **GIVEN** a pane that dropped its oldest lines
- **WHEN** a client reads the page of the oldest lines that the pane still holds
- **THEN** each of these lines has the styles that it came with

## MODIFIED Requirements

### Requirement: The newest page holds the unfinished line
WHILE a pane has an unfinished line, the page of its newest lines SHALL hold that line apart from the other lines, with no number. WHEN the next line of the game comes to the pane, the unfinished line SHALL go.

#### Scenario: A prompt
- **GIVEN** a pane with the line 0
- **WHEN** the game sends the prompt `HP: 10>`
- **THEN** the newest page holds the line 0 and the unfinished line `HP: 10>`

#### Scenario: The line after a prompt
- **GIVEN** a pane with the unfinished line `HP: 10>`
- **WHEN** the game sends the line `You rest.`
- **THEN** the newest page holds that line, and no unfinished line

### Requirement: A line has a kind and no part of the theme
Each line SHALL have a kind: a line of a game, an echo, a line of the system, a notice with its level, or an image with the number of its event. A line SHALL have its text and the styles that the game gave it, but blink only with the setting `game-blink`. It SHALL hold neither a leader nor a style of the theme. A line in the pane of an output with `worlds` SHALL name its owner apart from the text.

#### Scenario: A notice
- **WHEN** the user runs the command `/nosuch`
- **THEN** the newest line of the pane of `main` has the kind warning and the text `unknown command /nosuch`

#### Scenario: A line with a color of the game
- **WHEN** the game sends `a`, the code for red, and `b`
- **THEN** the line has the text `ab`, and one style with the color red that starts at `b`

#### Scenario: A pane of all worlds
- **GIVEN** a layout with an output that shows `pages` and has `worlds = ["*"]`
- **WHEN** the game of `alpha/aria` sends the line `hi` in the stream `pages`
- **THEN** the line of that pane has the owner `alpha/aria` and the text `hi`
