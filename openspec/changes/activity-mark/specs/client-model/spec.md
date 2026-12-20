## ADDED Requirements

### Requirement: A shown line gives the unseen mark
WHEN a world that is not the current world gets a line of the game, a prompt with visible text, a custom event or an echo event from a script, and an output of the layout of that world shows it in a stream that is neither quiet nor a stream of mu, the core SHALL mark that world as unseen. An output of all worlds SHALL count for a line and SHALL NOT count for a prompt, because it shows no prompt.

#### Scenario: A line in main
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line of another shown stream
- **GIVEN** the output `main` shows the streams `main` and `chat`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A shown line of a quiet stream
- **GIVEN** the output `main` shows the streams `main` and `chat`, the layout makes `chat` quiet, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A line of a quiet stream and a stream that is not quiet
- **GIVEN** the output `main` shows the streams `main` and `chat`, the layout makes `chat` quiet, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the streams `chat` and `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that only an output of all worlds shows
- **GIVEN** the output `main` shows the stream `main`, the output `all` shows the stream `chat` with `all_worlds = true`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A prompt with text
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> `
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A prompt that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A prompt that only an output of all worlds shows
- **GIVEN** the output `main` shows the stream `main`, the output `all` shows the stream `chat` with `all_worlds = true`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A custom event of a script
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records a custom event in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A custom event that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records a custom event in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: An echo event of a script
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records an echo event in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

### Requirement: Other events give no unseen mark
The core SHALL NOT mark a world as unseen for a connect, a login, a message, a script error, the echo of a send from any client, a send of a script, an echo event of the player, an anti-idle input or a typed text, whatever the layout shows.

#### Scenario: A connect
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** `beta/bryn` connects
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A login
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the stream gives the login event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A message
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a message event
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A script error
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the stream gives a script error of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: The echo of a send
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the stream gives the input event of a send of the player to `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: The echo of a send that an output shows
- **GIVEN** the output `main` shows the streams `main` and `sent`, no stream is quiet, and `alpha/aria` is the current world
- **WHEN** the stream gives the input event of a send of the player to `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: The send of a script
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the stream gives an input event of `beta/bryn` with the source `script` in the stream `main`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: An echo event of the player
- **GIVEN** the output `main` shows the streams `main` and `sent`, no stream is quiet, and `alpha/aria` is the current world
- **WHEN** the stream gives an echo event of `beta/bryn` with the source `player`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: A lost connection gives the unseen mark
WHEN a world that is not the current world gets a disconnect event while the core holds it as connected, the core SHALL mark that world as unseen, whatever the layout shows. IF the core does not hold the world as connected, THEN a disconnect event SHALL NOT mark it.

#### Scenario: The connection drops
- **GIVEN** `alpha/aria` is the current world, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A lost connection that no output shows
- **GIVEN** the output `main` shows only the stream `chat`, `alpha/aria` is the current world, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn` in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A list that is older than a connect
- **GIVEN** `alpha/aria` is the current world, `beta/bryn` disconnected and has no mark, the list of the worlds that the disconnect asked for is still with the server when `beta/bryn` connects again, and its reply says that `beta/bryn` reconnects
- **WHEN** the next list says that `beta/bryn` is connected, and then the stream gives a disconnect event of `beta/bryn`
- **THEN** the core asked for that next list after the old reply
- **AND** the snapshot marks `beta/bryn` as unseen

#### Scenario: A failed attempt to reconnect
- **GIVEN** `beta/bryn` connected and then disconnected, the user made `beta/bryn` and then `alpha/aria` the current world, and `beta/bryn` has no mark
- **WHEN** the stream gives another disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A world that never connected
- **GIVEN** `alpha/aria` is the current world, and no connect event of `beta/bryn` came
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: A returned send gives the unseen mark
WHEN the core keeps a returned text of a world that is not the current world, it SHALL mark that world as unseen.

#### Scenario: A refused send of a world that is not the current world
- **GIVEN** the client sent `look` to `alpha/aria`, and then made `beta/bryn` the current world
- **WHEN** the server refuses `look`
- **THEN** the snapshot marks `alpha/aria` as unseen

### Requirement: The mark reads the streams as the outputs show them
IF an output omits one of the streams of an event, THEN the core SHALL NOT count that output for the unseen mark. The core SHALL read the streams of an event as it routes them to the outputs: a list that is empty or holds a bad name counts as the stream `main`.

#### Scenario: A line that an omit hides
- **GIVEN** the output `main` shows the streams `main` and `chat` and omits `chat`, the layout makes `chat` quiet, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the streams `main` and `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A line with a bad stream name
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `Bad Name!`
- **THEN** the snapshot marks `beta/bryn` as unseen

### Requirement: A prompt with no visible text gives no unseen mark
IF the text of a prompt holds no character but white space after the core removes the escape codes, THEN that prompt SHALL NOT mark its world as unseen.

#### Scenario: An empty prompt
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a prompt with no text
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A prompt of only a color code
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a prompt whose text is only the escape code of bold
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: The current world never gets the unseen mark
The core SHALL NOT mark the current world as unseen, whatever event the world gets.

#### Scenario: A line of the current world
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `alpha/aria` sends a line in the stream `main`
- **THEN** the snapshot does not mark `alpha/aria` as unseen

#### Scenario: The connection of the current world drops
- **GIVEN** `beta/bryn` is the current world, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen
