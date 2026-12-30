# Spec Delta

## MODIFIED Requirements

### Requirement: The waits after a failed read of the secret
After the `n`-th failed read of the secret in a row that gets more attempts, the wait SHALL be `min(initial * secret_factor^(n-1), secret_max)` seconds, with the values of the table `reconnect`. The random extra time of the requirement "The wait before each attempt grows" SHALL come on top, with `n` in place of `k`. A drop, a failed connect, a `Connect` call that starts a connect and a connect that the server makes by itself SHALL start `n` again.

#### Scenario: The waits with the defaults
- **GIVEN** a world on a paused clock with a login and the default reconnect, whose secret store gives the secret once and then fails with an error of the store
- **WHEN** the world connects, the game closes the connection, and the clock runs through 7 failed reads
- **THEN** the waits after them start at 1, 4, 16, 64, 256, 600 and 600 seconds, and none is more than 1.2 times its start

#### Scenario: A first wait over the cap of a failed read
- **GIVEN** a wait policy with `initial = 3600`, `max = 3600` and `secret_max = 600`
- **WHEN** a test asks for the wait after the first failed read
- **THEN** the wait is from 600 to 630 seconds

#### Scenario: The largest values
- **GIVEN** a wait policy with `initial = 3600`, `max = 86400`, `secret_factor = 10` and `secret_max = 86400`
- **WHEN** a test asks for the wait after each count of failed reads from 1 to 100 and after the largest count
- **THEN** no wait is more than 1.2 times 86400 seconds, and no call panics

#### Scenario: A failed connect after failed reads
- **GIVEN** a world on a paused clock with a login and `reconnect.initial = 1`, whose last 5 attempts failed at the read of the secret
- **WHEN** the next read gives the secret, and the game refuses the connect
- **THEN** the wait before the next attempt is at most 1.05 seconds

#### Scenario: A failed read after failed connects
- **GIVEN** a world on a paused clock with a login and `reconnect.initial = 1`, whose attempts failed 3 times at the read of the secret and then 2 times at the connect
- **WHEN** the next read of the secret fails with an error of the store
- **THEN** the wait before the next attempt is at most 1.05 seconds

#### Scenario: A failed read after a Connect call
- **GIVEN** a world on a paused clock with a login and `reconnect.initial = 1`, whose last 3 attempts failed at the read of the secret
- **WHEN** a client calls `Connect`, the world connects, the game closes the connection, and the next read fails with an error of the store
- **THEN** the wait before the next attempt is at most 1.05 seconds

#### Scenario: The values of a layer
- **GIVEN** a game file with `secret_factor = 3` and `secret_max = 50` in the table `reconnect`
- **WHEN** a test resolves the world and asks for the waits after 1 to 5 failed reads, with no extra time
- **THEN** the waits are 1, 3, 9, 27 and 50 seconds

#### Scenario: A failed read of a connect by the server
- **GIVEN** a world on a paused clock with a login, `reconnect.initial = 1` and `reconnect.attempts = 3`, whose secret store fails each read with an error of the store
- **AND** the world is in the state `disconnected`, because its last attempt failed
- **WHEN** the server connects the world by itself, and the read of the secret fails
- **THEN** the wait before the next attempt is at most 1.05 seconds
- **AND** the world makes 3 more attempts, and its last disconnect event contains `3 attempts`

### Requirement: A quit pattern that fails counts as no match
IF a match of `quit_pattern` fails or takes too long, THEN the line SHALL go to the game, and it SHALL NOT count as a quit command. The journal SHALL hold one script error that names `quit_pattern` and not the line, and the pattern SHALL stay off until the world connects again or a reload changes `quit_pattern`.

#### Scenario: A pattern over the limit of steps
- **GIVEN** a connected world whose `quit_pattern` passes the limit of steps on a long line of `a`
- **WHEN** a client sends that line 2 times
- **THEN** the game gets both lines, the first one before the journal gets the script error
- **AND** the journal holds exactly one script error that contains `quit_pattern`, and it does not hold the line

#### Scenario: A reload turns a corrected quit pattern on
- **GIVEN** a connected world with the default reconnect and `quit_pattern = '^(a|aa)+\1b'`, which is off because it passed the limit of steps on a line of 40 letters `a`
- **WHEN** a reload sets `quit_pattern = '(?i)^quit$'` with no new connection, a client sends `QUIT`, and the game closes the connection
- **THEN** the world is in the state `disconnected`, and does not reconnect

## ADDED Requirements

### Requirement: A connect by the server gets attempts after a failed read
The server connects a world by itself at its start, after a restore, and at a reload that adds it or turns `autoconnect` on. IF such a connect cannot read the secret for a cause that the user need not repair, THEN the world SHALL go to the state `reconnecting`, record a disconnect event, and get the attempts of a reconnect. This connect SHALL NOT count as an attempt. IF only the user can repair the cause, or `reconnect.mode` is `off`, THEN the world SHALL stay `disconnected` with no event.

#### Scenario: A store that cannot be reached at the start
- **GIVEN** a world on a paused clock with a login, `autoconnect = true` and `reconnect.initial = 1`, whose secret store fails the first 2 reads because it cannot be reached, and then gives the secret
- **WHEN** the server starts
- **THEN** after the first read, the world is in the state `reconnecting`, and the journal holds a disconnect event that contains `the next attempt is in`
- **AND** the second read starts 1 to 1.05 seconds after the first one
- **AND** after the third read, the world connects with no call of a client

#### Scenario: The first read is no attempt
- **GIVEN** a world on a paused clock with a login, `autoconnect = true` and `reconnect.attempts = 3`, whose secret store cannot be reached
- **WHEN** the server starts, and the clock runs until the world stops
- **THEN** the journal holds 4 disconnect events: one for the connect at the start, and one for each of the 3 attempts
- **AND** the last event contains `3 attempts`, and the world is in the state `disconnected`

#### Scenario: A missing secret at the start
- **GIVEN** a world with a login, `autoconnect = true` and `reconnect.mode = "backoff"`, whose secret names a variable that is not set
- **WHEN** the server starts
- **THEN** the world is in the state `disconnected`, and the journal holds no event of the world

#### Scenario: A failed read at the start with reconnect off
- **GIVEN** a world with a login, `autoconnect = true` and `reconnect.mode = "off"`, whose secret store cannot be reached
- **WHEN** the server starts
- **THEN** the world is in the state `disconnected`, and the journal holds no event of the world
