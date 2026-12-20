## ADDED Requirements

### Requirement: A shown line gives the unseen mark
WHEN a world without the focus gets a line of the game, a prompt with text, a custom event or an echo event from a script, and a pane of the layout of that world shows it in a stream that is neither quiet nor a stream of mu, the core SHALL mark that world as unseen. A pane of all worlds SHALL count for a line and SHALL NOT count for a prompt, because it shows no prompt.

#### Scenario: A line in main
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a line in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line of another shown stream
- **GIVEN** the output `main` shows the streams `main` and `chat`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that no pane shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A shown line of a quiet stream
- **GIVEN** the output `main` shows the streams `main` and `chat`, the layout makes `chat` quiet, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A line of a quiet stream and a stream that is not quiet
- **GIVEN** the output `main` shows the streams `main` and `chat`, the layout makes `chat` quiet, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a line in the streams `chat` and `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that only a pane of all worlds shows
- **GIVEN** the output `main` shows the stream `main`, the output `side` shows the stream `chat` with `all_worlds = true`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A prompt with text
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends the prompt `> `
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: An empty prompt
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a prompt with no text
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A prompt that no pane shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A prompt that only a pane of all worlds shows
- **GIVEN** the output `main` shows the stream `main`, the output `side` shows the stream `chat` with `all_worlds = true`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A custom event of a script
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** a script of `beta/bryn` records a custom event in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A custom event that no pane shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` has the focus
- **WHEN** a script of `beta/bryn` records a custom event in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: An echo event of a script
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** a script of `beta/bryn` records an echo event in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

### Requirement: Other events give no unseen mark
The core SHALL NOT mark a world as unseen for a connect, a login, a message, a script error, the echo of a send from any client, an echo event of the player, an anti-idle input or a typed text, whatever the layout shows.

#### Scenario: A connect
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** `beta/bryn` connects
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A login
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** the stream gives the login event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A message
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a message event
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A script error
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** the stream gives a script error of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: The echo of a send
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** the stream gives the input event of a send of the player to `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: The echo of a send that a pane shows
- **GIVEN** the output `main` shows the streams `main` and `sent`, no stream is quiet, and `alpha/aria` has the focus
- **WHEN** the stream gives the input event of a send of the player to `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: An echo event of the player
- **GIVEN** the layout `default`, and `alpha/aria` has the focus
- **WHEN** the stream gives an echo event of `beta/bryn` with the source `player`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: A lost connection gives the unseen mark
WHEN a world without the focus gets a disconnect event while the core holds it as connected, the core SHALL mark that world as unseen, whatever the layout shows. IF the core does not hold the world as connected, THEN a disconnect event SHALL NOT mark it.

#### Scenario: The connection drops
- **GIVEN** `alpha/aria` has the focus, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A failed attempt to reconnect
- **GIVEN** `beta/bryn` connected and then disconnected, the player moved the focus to `beta/bryn` and back to `alpha/aria`, and `beta/bryn` has no mark
- **WHEN** the stream gives another disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A world that never connected
- **GIVEN** `alpha/aria` has the focus, and no connect event of `beta/bryn` came
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: A returned send gives the unseen mark
WHEN the core keeps a returned text of a world without the focus, it SHALL mark that world as unseen.

#### Scenario: A refused send of a world without the focus
- **GIVEN** the client sent `look` to `alpha/aria`, and then moved the focus to `beta/bryn`
- **WHEN** the server refuses `look`
- **THEN** the snapshot marks `alpha/aria` as unseen
