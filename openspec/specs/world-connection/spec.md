# world-connection Specification

## Purpose
Defines how a configured world reaches its game: the TCP connection, the read of the secret, the moment of the login, the keepalive and the reconnect after a drop.

## Requirements

### Requirement: A configured world connects over TCP
`Connect` on a configured world SHALL open a TCP connection to its `host` and `port`. The server SHALL resolve the host again at each attempt. A connect that does not end in 10 seconds SHALL fail. A failed connect SHALL record a disconnect event whose text starts with `the connect failed:` and names the cause.

#### Scenario: A world reaches its game
- **GIVEN** a fake game on TCP at `127.0.0.1:<port>`, and a configured world `alpha/aria` with that host and port and no login
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`
- **AND** `ListWorlds` returns `alpha/aria` in the state `connected`

#### Scenario: Nothing listens on the port
- **GIVEN** a configured world `alpha/aria` whose port on `127.0.0.1` has no listener, and `reconnect.mode = "off"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`
- **AND** `ListWorlds` returns `alpha/aria` in the state `disconnected`

#### Scenario: A connect that hangs
- **GIVEN** a world on a paused clock whose transport never ends its connect, and `reconnect.mode = "off"`
- **WHEN** the world connects, and the clock passes 10 seconds
- **THEN** the journal holds a disconnect event whose text starts with `the connect failed:` and names the timeout

### Requirement: A write that hangs ends the connection
A write to the game that does not end in 10 seconds SHALL end the connection as a drop that the player did not ask for. Its disconnect event SHALL start with `the connection failed:` and name the timeout.

#### Scenario: A write that hangs
- **GIVEN** a connected world on a paused clock whose transport never ends a write, and `reconnect.mode = "off"`
- **WHEN** the player sends a line, and the clock passes 10 seconds
- **THEN** the send fails because the world is not connected
- **AND** the journal holds a disconnect event whose text starts with `the connection failed:` and names the timeout
- **AND** the world is in the state `disconnected`

### Requirement: A configured world speaks telnet in its character set and window size
A configured world SHALL read and write the game through the telnet protocol. It SHALL decode and encode text in its `charset`, and SHALL report its `columns` and `rows` as its window size.

#### Scenario: A Latin-1 game
- **GIVEN** a configured world `alpha/aria` with `charset = "iso-8859-1"`, connected to a fake game on TCP
- **WHEN** the game sends the bytes `63 61 66 e9 0d 0a`, and a client sends `café` to `alpha/aria`
- **THEN** the stream holds a game event with the text `café`
- **AND** the game gets the bytes `63 61 66 e9 0d 0a`

#### Scenario: The window size of the world
- **GIVEN** a configured world `alpha/aria` with `columns = 100` and `rows = 30`, connected to a fake game on TCP
- **WHEN** the game sends `IAC DO NAWS`
- **THEN** the game gets `IAC WILL NAWS` and `IAC SB NAWS 0 100 0 30 IAC SE`

### Requirement: The secret is read at each connect
The server SHALL read the secret of a world at the start of each connect of that world, and not before. Each automatic attempt is a connect. If the secret of a `Connect` call cannot be read, the call SHALL fail with `failed_precondition`. The message SHALL name the secret reference, and the server SHALL record no event.

#### Scenario: A missing variable
- **GIVEN** a configured world `alpha/aria` with `login.secret = "env:ARIA_PW"`, and `ARIA_PW` is not set
- **WHEN** the server starts, and a client calls `Connect` for `alpha/aria`
- **THEN** the start succeeds
- **AND** the call fails with `failed_precondition`, and the message contains `ARIA_PW`
- **AND** the server records no event

#### Scenario: A missing 1Password field
- **GIVEN** a configured world `alpha/aria` with `login.secret = "op://MUSH/aria/password"`, a service account, and a fake `op` that exits with status 1
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the call fails with `failed_precondition`, and the message contains `op://MUSH/aria/password`
- **AND** the server records no event

#### Scenario: The login line hides the password
- **GIVEN** a configured world `alpha/aria` with `login.name = "Aria"`, `login.secret = "env:ARIA_PW"` and `ARIA_PW` set to `s3cret-pw`, connected to a fake game on TCP
- **WHEN** the world logs in
- **THEN** the game gets the login line with `s3cret-pw`
- **AND** no event of the journal contains `s3cret-pw`

### Requirement: A reconnect stops when the secret is gone
IF an automatic attempt cannot read the secret for a cause that only the user can repair, THEN the world SHALL go to the state `disconnected`, record a disconnect event that names the secret reference, and make no more attempts. These causes are: the variable or the Keychain item is missing, the password is empty, is not Unicode, holds a line break or cannot be masked, and the server has no Keychain or the Keychain asks for a person. The same causes count for the token of 1Password.

#### Scenario: A secret that is gone at a reconnect
- **GIVEN** a world on a paused clock with a login, whose secret store gives the secret once and then fails
- **WHEN** the world connects, and the game closes the connection
- **THEN** the journal holds a disconnect event that names the secret reference
- **AND** the world is in the state `disconnected`
- **AND** the game saw exactly 1 connect

#### Scenario: Each cause that only the user can repair
- **GIVEN** a world on a paused clock with a login, whose secret store gives the secret once and then fails with one of these causes: missing, empty, not Unicode, a line break, a password of four stars, and a store that refuses the access
- **WHEN** the world connects, and the game closes the connection
- **THEN** for each cause, the journal holds a disconnect event that names the secret reference, and the world is in the state `disconnected`
- **AND** the game saw exactly 1 connect

#### Scenario: A token of 1Password that cannot be used
- **GIVEN** a fake `op`, and a token of the service account that is empty in the Keychain, holds a line break, or is four stars
- **WHEN** a test reads `op://MUSH/aria/password`
- **THEN** in each case the read fails with an error that needs a person, and `op` does not run

#### Scenario: The token of 1Password is gone at a reconnect
- **GIVEN** a server with the Keychain in memory that holds the token of the service account, a fake `op`, and a world with `login.secret = "op://MUSH/aria/password"` that is connected
- **WHEN** the user runs `mu secret remove op-service-account`, and the game closes the connection
- **THEN** the stream holds a disconnect event that names `op://MUSH/aria/password`, and the world is in the state `disconnected`

### Requirement: The login waits until the game is quiet
A configured world with a login SHALL wait for a quiet second before its login line. A quiet second is 1 second with no byte from the game, from the connect or from the last byte. The world SHALL send the line at the latest 10 seconds after the connect. Until the login line goes out, the world SHALL stay in the state `connecting`. In that time, it SHALL send the game only the replies of the telnet protocol. At the open of the connection, a world with no login SHALL go to the state `connected`.

#### Scenario: A banner and then quiet
- **GIVEN** a world with a login on a paused clock, and a fake game that sends a banner of three lines
- **WHEN** the world connects
- **THEN** the game gets the login line 1 second after the last line of the banner
- **AND** the game got no line before the login line

#### Scenario: A silent game
- **GIVEN** a world with a login on a paused clock, and a fake game that sends nothing
- **WHEN** the world connects
- **THEN** the game gets the login line 1 second after the connect

#### Scenario: A game that never goes quiet
- **GIVEN** a world with a login on a paused clock, and a fake game that sends one line each half second
- **WHEN** the world connects
- **THEN** the game gets the login line 10 seconds after the connect

#### Scenario: A send during the quiet second
- **GIVEN** a world with a login on a paused clock, and a fake game that sends nothing
- **WHEN** the world connects, and a client sends `hello` to the world half a second later
- **THEN** the call fails with `failed_precondition`
- **AND** the first line that the game gets is the login line
- **AND** the game gets no `hello`

#### Scenario: A world that logs in by hand
- **GIVEN** a configured world with no login, connected to a fake game on TCP on a paused clock
- **WHEN** 20 seconds pass
- **THEN** the game got no line

### Requirement: The keepalive keeps an idle world connected
A world with `keepalive.mode = "idle"` SHALL send the telnet bytes `IAC NOP` each time `keepalive.seconds` pass with no write to the game. Each write to the game, a line or a NOP, SHALL start that time again. With `off`, it SHALL send none. At the move of the world to the state `connected`, the time SHALL start. The keepalive SHALL send no game line. The journal SHALL NOT record a NOP.

#### Scenario: Idle
- **GIVEN** a world on a paused clock with `keepalive.mode = "idle"` and `keepalive.seconds = 60`, connected and logged in at the time 0
- **WHEN** a client sends `hello` at the time 30, and the clock reaches 200
- **THEN** the game gets the bytes `IAC NOP` at the times 90 and 150, and at no other time
- **AND** the game gets no line but `hello`

#### Scenario: Interval
- **GIVEN** the game `alpha` sets `keepalive.mode = "interval"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `keepalive.mode`
- **AND** the exit status is 1

#### Scenario: Off
- **GIVEN** the same world with `keepalive.mode = "off"`
- **WHEN** the clock reaches 200
- **THEN** the game gets no `IAC NOP`

#### Scenario: The journal holds no keepalive
- **GIVEN** the world with `keepalive.mode = "idle"` after the clock reached 200
- **WHEN** a test reads the journal of the world
- **THEN** the journal holds no event with a time after 30

#### Scenario: No keepalive before the login
- **GIVEN** a world on a paused clock with a login, `keepalive.seconds = 1`, and a fake game that sends one line each half second
- **WHEN** the world connects
- **THEN** the first bytes that the game gets are the login line, 10 seconds after the connect

### Requirement: A world reconnects after a drop
With `reconnect.mode = "backoff"`, a world SHALL connect again after a drop that the player did not ask for, and after a failed connect. A drop that the player asked for is a `Disconnect` call, a disconnect from a handler, or a close after a quit command. The world SHALL NOT reconnect after such a drop, after a connect or a read of the secret that only the user can repair, or at the stop of the server. With `reconnect.mode = "off"`, the world SHALL NOT reconnect.

#### Scenario: The game closes the connection
- **GIVEN** a configured world `alpha/aria` with the default reconnect, connected to a fake game on TCP
- **WHEN** the game closes the connection
- **THEN** `ListWorlds` returns `alpha/aria` in the state `reconnecting`
- **AND** the stream later holds a connect event for `alpha/aria`

#### Scenario: The player disconnects
- **GIVEN** a configured world `alpha/aria` with the default reconnect, connected
- **WHEN** a client calls `Disconnect` for `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`
- **AND** the fake game gets no new connection

#### Scenario: Reconnect off
- **GIVEN** a configured world `alpha/aria` with `reconnect.mode = "off"`, connected
- **WHEN** the game closes the connection
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`

#### Scenario: A refused certificate
- **GIVEN** a fake game over TLS with a self-signed certificate for `other.example.org`, and a configured world `alpha/aria` with `host = "127.0.0.1"`, `tls.enabled = true` and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`

#### Scenario: A TLS host that is not a valid server name
- **GIVEN** a configured world `alpha/aria` with `host = "bad host"`, `tls.enabled = true` and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`

### Requirement: The wait before each attempt grows
After a drop or a failed connect, the wait before attempt `k`, from 1, SHALL be `min(initial * 2^(k-1), max)` seconds, plus a random extra time. `k` counts the drops and the failed connects in a row. A `Connect` call that starts a connect, a stable connection and a failed read of the secret SHALL start `k` again. The extra time SHALL be at least 0 and at most `min(0.05 * k, 0.20)` times that wait. The wait SHALL be defined for every `k`, with no overflow.

#### Scenario: The waits of a game that refuses every connect
- **GIVEN** a world on a paused clock with `reconnect.initial = 1`, `reconnect.max = 60` and `reconnect.attempts = 10`, whose game refuses every connect
- **WHEN** the world connects and the clock runs until the world stops
- **THEN** the wait before attempt `k` is at least `min(2^(k-1), 60)` seconds and at most 1 + `min(0.05 * k, 0.20)` times that

#### Scenario: The extra time at its cap
- **GIVEN** the pairs `initial = 1` with `max = 60`, and `initial = 3600` with `max = 86400`
- **WHEN** a test asks the wait policy 1000 times for each attempt from 4 up to the largest attempt number, with each pair
- **THEN** no wait is outside the bounds above, and no call panics
- **AND** for attempts from 4 on, the extra time reaches above 15% of the wait in at least one draw

### Requirement: A world stops after its last attempt
An attempt SHALL count as failed unless its connection stays up for `reconnect.max` seconds. A world SHALL stop after `reconnect.attempts` failed attempts in a row. Then it SHALL go to the state `disconnected` and record a disconnect event whose text names the count. `reconnect.attempts = 0` SHALL mean no limit. A connection that stays up for `reconnect.max` seconds SHALL start the count and the wait again from attempt 1.

#### Scenario: The last attempt
- **GIVEN** a world on a paused clock with `reconnect.attempts = 3`, whose game refuses every connect
- **WHEN** the world connects and the clock runs until the world stops
- **THEN** the game saw exactly 4 connects: the first and 3 attempts
- **AND** the journal holds a disconnect event that contains `3 attempts`
- **AND** the world is in the state `disconnected`

#### Scenario: A game that closes each connection after the login
- **GIVEN** a world on a paused clock with a login and `reconnect.attempts = 3`, whose game closes each connection 2 seconds after the login line
- **WHEN** the world connects and the clock runs until the world stops
- **THEN** the game saw exactly 4 connects
- **AND** the journal holds a disconnect event that contains `3 attempts`

#### Scenario: No limit
- **GIVEN** a world on a paused clock with `reconnect.attempts = 0` and `reconnect.max = 60`, whose game refuses every connect
- **WHEN** the clock runs through 40 attempts
- **THEN** the world is in the state `reconnecting`

#### Scenario: A stable connection starts the count again
- **GIVEN** a world on a paused clock with `reconnect.initial = 1` and `reconnect.max = 60`, which reconnected after 3 failed attempts
- **WHEN** the connection stays up for 60 seconds, and then the game closes it
- **THEN** the wait before the next attempt is at most 1.05 seconds

#### Scenario: A short connection keeps the count
- **GIVEN** the same world, which reconnected after 3 failed attempts
- **WHEN** the connection stays up for 59 seconds, and then the game closes it
- **THEN** the wait before the next attempt is at least 8 seconds

### Requirement: Connect and Disconnect act on a world that waits
While a world is in the state `reconnecting`, `Connect` SHALL start a connect at once and set the count of failed attempts to 0. A `Connect` call is not an attempt, so the wait after a failed `Connect` is the wait before attempt 1. `Disconnect` SHALL end the wait, and the world SHALL go to the state `disconnected`.

#### Scenario: Connect during a wait
- **GIVEN** a world with `reconnect.initial = 1` in the state `reconnecting` before attempt 5, whose game refuses every connect
- **WHEN** a client calls `Connect` for the world
- **THEN** the fake game gets a connection before the clock passes 1 second
- **AND** the wait after that refused connect is at most 1.05 seconds

#### Scenario: Disconnect during a wait
- **GIVEN** a world in the state `reconnecting`
- **WHEN** a client calls `Disconnect` for the world, and the clock passes 120 seconds
- **THEN** the world is in the state `disconnected`
- **AND** the fake game gets no new connection

### Requirement: A world does not reconnect after a journal halt
A world that the journal halted SHALL NOT connect again by itself, with any reconnect mode. This rule takes precedence over the requirement "A world reconnects after a drop". A `Connect` call SHALL connect the world again.

#### Scenario: A journal that fails for too long
- **GIVEN** a configured world `alpha/aria` with the default reconnect, connected, and a journal that fails each record
- **WHEN** the game sends a line, and the retry of its record runs out
- **THEN** the state of `alpha/aria` is `disconnected`
- **AND** the world makes no new attempt to connect

#### Scenario: A connect after a halt
- **GIVEN** the world `alpha/aria` that the journal halted, and a journal that works again
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the state of `alpha/aria` becomes `connected`

### Requirement: The anti-idle line keeps the game from booting an idle player
A world with `anti_idle.mode = "idle"` SHALL send the anti-idle line each time `anti_idle.seconds` pass with no line written to the game. Each line written to the game, the anti-idle line included, SHALL start that time again. A NOP SHALL NOT start it again. With `off`, the world SHALL send no anti-idle line. At the move of the world to the state `connected`, the time SHALL start. The requirement "The idle functions decide the anti-idle line" of `lua-scripts` gives the line.

#### Scenario: Anti-idle after a send
- **GIVEN** a world on a paused clock with `keepalive.mode = "off"`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 600`, connected at the time 0
- **WHEN** a client sends `hello` at the time 30, and the clock reaches 1300
- **THEN** the game gets `@@` at the times 630 and 1230, and at no other time

#### Scenario: A NOP does not delay the anti-idle line
- **GIVEN** a world on a paused clock with `keepalive.seconds = 60`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 600`, connected at the time 0
- **WHEN** the clock reaches 700
- **THEN** the game gets `@@` at the time 600 and no other line

#### Scenario: The anti-idle line starts the keepalive time again
- **GIVEN** a world on a paused clock with `keepalive.seconds = 60`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 90`, connected at the time 0
- **WHEN** the clock reaches 200
- **THEN** the game gets `IAC NOP` at the times 60 and 150
- **AND** the game gets `@@` at the times 90 and 180

#### Scenario: Anti-idle is off by default
- **GIVEN** a world on a paused clock of the type `tinymux`, with no `anti_idle.mode` in any layer, connected at the time 0
- **WHEN** the clock reaches 1300
- **THEN** the game gets no `@@`

#### Scenario: No anti-idle line before the login
- **GIVEN** a world on a paused clock with a login, `anti_idle.mode = "idle"`, `anti_idle.seconds = 1`, and a fake game that sends one line each half second
- **WHEN** the world connects
- **THEN** the first line that the game gets is the login line, 10 seconds after the connect

### Requirement: The journal records each anti-idle line
The journal SHALL record each anti-idle line that the game gets as an `input` event with the source `system` and the text of the line. The input functions of the scripts SHALL NOT run on an anti-idle line. An anti-idle line that the idle functions skip SHALL make no event.

#### Scenario: An anti-idle line in the journal
- **GIVEN** a world on a paused clock with `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 600`, connected at the time 0
- **WHEN** the clock reaches 700, and a test reads the journal of the world
- **THEN** the journal holds one `input` event with the source `system` and the text `@@`, at the time 600

#### Scenario: The input functions do not see an anti-idle line
- **GIVEN** the same world, and `scripts/global/a.lua` refuses every line in its input function
- **WHEN** the clock reaches 700
- **THEN** the game gets `@@` at the time 600
- **AND** the journal holds no script error

### Requirement: A failed read of the secret gets more attempts
IF an automatic attempt cannot read the secret for a cause that is not one of the requirement "A reconnect stops when the secret is gone", THEN the attempt SHALL count as a failed attempt, and the world SHALL stay in the state `reconnecting` until its next attempt. Each failed run of `op` and each read that runs out of time SHALL be such a cause, whatever text `op` gives.

#### Scenario: A store that cannot be reached for a moment
- **GIVEN** a world on a paused clock with a login, whose secret store gives the secret once, then fails 2 times with an error of the store, and then gives the secret again
- **WHEN** the world connects, and the game closes the connection
- **THEN** the world connects again after the failed reads, and the game gets a second login line

#### Scenario: An op that fails at a reconnect
- **GIVEN** a server with a service account, and a connected world with `login.secret = "op://MUSH/aria/password"`
- **AND** the fake `op` now writes `item not found` to stderr and exits with status 1
- **WHEN** the game closes the connection
- **THEN** the stream holds a disconnect event that names `op://MUSH/aria/password` and `item not found`, and the world is in the state `reconnecting`
- **AND** after the fake `op` gives the password again, the stream holds a connect event for the world

#### Scenario: A read that runs out of time
- **GIVEN** a world on a paused clock with a login, whose secret store gives the secret once and then never ends a read
- **WHEN** the world connects, the game closes the connection, and the clock passes the wait and 60 seconds
- **THEN** the journal holds a disconnect event that names the secret reference and says that the time ran out
- **AND** the world is in the state `reconnecting`

#### Scenario: The last attempt is a failed read
- **GIVEN** a world on a paused clock with a login and `reconnect.attempts = 3`, whose secret store gives the secret once and then fails with an error of the store
- **WHEN** the world connects, the game closes the connection, and the clock runs until the world stops
- **THEN** the journal holds 3 disconnect events that name the secret reference, and the last one contains `3 attempts`
- **AND** the world is in the state `disconnected`, and the game saw exactly 1 connect

#### Scenario: Failed reads and failed connects share the limit
- **GIVEN** a world on a paused clock with a login and `reconnect.attempts = 3`
- **AND** after its first connection, its secret store fails 2 times with an error of the store and then gives the secret, and its game refuses each connect
- **WHEN** the clock runs until the world stops
- **THEN** the game refused exactly 1 connect, and the last disconnect event contains `3 attempts`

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

### Requirement: The event of a failed read names the next attempt
WHEN a world waits after a failed read of the secret, its disconnect event SHALL name the secret reference and the cause, and SHALL end with `the next attempt is in <time>`. The time SHALL be the wait in whole seconds, such as `64 s`. From 120 seconds on, it SHALL be in whole minutes, such as `10 min`. Both SHALL be rounded to the nearest number.

#### Scenario: A short and a long wait
- **GIVEN** a world on a paused clock with a login and the default reconnect, whose secret store gives the secret once and then fails with the error `cannot reach the store`
- **WHEN** the world connects, the game closes the connection, and the clock runs through 6 failed reads
- **THEN** the event of the first failed read contains the secret reference and `cannot reach the store`, and ends with `the next attempt is in 1 s`
- **AND** the event of the sixth ends with `the next attempt is in ` and a number from 10 to 12, and ` min`

#### Scenario: The edge between seconds and minutes
- **WHEN** a test asks for the text of 119.4, 119.6, 149, 151 and 600 seconds
- **THEN** the texts are `119 s`, `2 min`, `2 min`, `3 min` and `10 min`

### Requirement: A command ends a read of the secret at a reconnect
WHILE an automatic attempt reads the secret, the world SHALL be in the state `reconnecting` and SHALL answer each request. `Disconnect` SHALL end the read at once, and the world SHALL go to the state `disconnected`. `Connect` SHALL read the secret itself, and a connect that starts SHALL end the running read. If the read of the `Connect` fails, the call SHALL fail, and the attempt SHALL go on.

#### Scenario: Disconnect during a read
- **GIVEN** a world on a paused clock with a login, whose secret store gives the secret once and then never ends a read
- **AND** the world connected, the game closed the connection, and the second read runs
- **WHEN** a client calls `Disconnect` for the world
- **THEN** the call ends with no move of the clock, and the world is in the state `disconnected`
- **AND** the store sees that its read ended, and the game gets no new connection in 1200 seconds

#### Scenario: Connect during a read
- **GIVEN** the same world, whose store gives the secret at the third read
- **WHEN** a client calls `Connect` for the world while the second read runs
- **THEN** the world connects with no move of the clock before the connect

#### Scenario: Connect during a read, with a store that fails
- **GIVEN** the same world, whose store fails the third read with an error of the store
- **WHEN** a client calls `Connect` for the world while the second read runs
- **THEN** the call fails and names the secret reference, and the world is in the state `reconnecting`
- **AND** after the clock passes 60 seconds, the journal holds a disconnect event that says that the time ran out

#### Scenario: A send during a read
- **GIVEN** the same world while the second read runs
- **WHEN** a client sends `hello` to the world
- **THEN** the call fails with no move of the clock, because the world is not connected

#### Scenario: The end of an attempt during a read
- **GIVEN** the same world while the second read runs
- **WHEN** the world leaves the configuration, or the server stops, or a new configuration sets `reconnect.mode = "off"`
- **THEN** in each case the store sees that its read ended, with no move of the clock

#### Scenario: New settings during a read
- **GIVEN** the same world while the second read runs, and a new configuration whose secret store gives the secret
- **WHEN** the server gives the world the new configuration
- **THEN** the world connects with the secret of the new store, with no move of the clock before the connect

### Requirement: A close after a quit command is a wish of the player
WHEN the game closes the connection, or the connection is lost, at most 10 seconds after a quit command, the world SHALL go to the state `disconnected` and SHALL NOT reconnect. A quit command is a line of a player or a handler that matches `quit_pattern`, as the game gets it after the input functions of the scripts. A later line SHALL NOT change the 10 seconds, unless it is a quit command too. A line that the server sends on its own SHALL NOT count.

#### Scenario: The player quits
- **GIVEN** a configured world `alpha/aria` of the type `tinymux` with the default reconnect, connected to a fake game on TCP that closes the connection after the line `QUIT`
- **WHEN** a client sends `QUIT` to `alpha/aria`
- **THEN** the stream holds a disconnect event with the text `the game closed the connection`
- **AND** `ListWorlds` returns `alpha/aria` in the state `disconnected`, and the fake game gets no new connection

#### Scenario: The edge of the time
- **GIVEN** a world on a paused clock with `quit_pattern = "(?i)^quit$"` and the default reconnect, connected
- **WHEN** a client sends `QUIT`, and the game closes the connection 10 seconds later, or 11 seconds later
- **THEN** the world goes to `disconnected` after 10 seconds, and to `reconnecting` after 11 seconds

#### Scenario: Another line after the quit command
- **GIVEN** the same world
- **WHEN** a client sends `QUIT` and then `look`, and the game closes the connection
- **THEN** the world is in the state `disconnected`

#### Scenario: Later lines and the time
- **GIVEN** the same world
- **WHEN** a client sends `QUIT`, then `look` 6 seconds later, and the game closes the connection 12 seconds after `QUIT`
- **THEN** the world is in the state `reconnecting`
- **AND** with a second `QUIT` in place of `look`, the world is in the state `disconnected`

#### Scenario: A line that only holds the word
- **GIVEN** the same world
- **WHEN** a client sends `say quit`, and the game closes the connection
- **THEN** the world is in the state `reconnecting`

#### Scenario: An alias of a script
- **GIVEN** the same world with a script whose input function changes `q` to `QUIT`
- **WHEN** a client sends `q`, and the game closes the connection
- **THEN** the world is in the state `disconnected`

#### Scenario: A script that changes the quit command
- **GIVEN** the same world with a script whose input function changes `quit` to `say bye`
- **WHEN** a client sends `quit`, and the game closes the connection
- **THEN** the world is in the state `reconnecting`

#### Scenario: A handler quits
- **GIVEN** the same world with a handler that sends `QUIT` after the line `Good night.` of the game
- **WHEN** the game sends `Good night.`, gets `QUIT` and closes the connection
- **THEN** the world is in the state `disconnected`

#### Scenario: The connection is lost after the quit command
- **GIVEN** a world with `quit_pattern = "(?i)^quit$"` and the default reconnect, on a transport whose next write fails
- **WHEN** a client sends `QUIT`
- **THEN** the journal holds a disconnect event whose text starts with `the connection failed:`, and the world is in the state `disconnected`

#### Scenario: The write of the quit command hangs
- **GIVEN** a world with `quit_pattern = "(?i)^quit$"` and the default reconnect, on a transport whose next write never ends
- **WHEN** a client sends `QUIT`, and the write runs out of time
- **THEN** the world is in the state `disconnected`

#### Scenario: A line of the server is no quit command
- **GIVEN** a world on a paused clock with `quit_pattern = "(?i)^quit$"`, the default reconnect, `anti_idle.mode = "idle"` and `anti_idle.command = "QUIT"`
- **WHEN** the anti-idle line goes out, and the game closes the connection
- **THEN** the world is in the state `reconnecting`

#### Scenario: A world with no quit pattern
- **GIVEN** a world with no `quit_pattern` and the default reconnect, connected
- **WHEN** a client sends `QUIT`, and the game closes the connection
- **THEN** the world is in the state `reconnecting`

#### Scenario: A quit command on an earlier connection
- **GIVEN** the world of the scenario "The edge of the time" that is `disconnected` after `QUIT`
- **WHEN** a client calls `Connect`, and the game closes the new connection 1 second after its open
- **THEN** the world is in the state `reconnecting`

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

### Requirement: A connect by the server gets attempts after a failed read
The server can connect a world by itself: at its start, after a restore, an add or a rename, and when a reload turns `autoconnect` on. IF such a connect cannot read the secret for a cause that the user need not repair, THEN the world SHALL be `reconnecting`, record a disconnect event, and get the attempts of a reconnect. This connect SHALL NOT count as an attempt. IF only the user can repair the cause, or `reconnect.mode` is `off`, THEN the world SHALL stay `disconnected` with no event.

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
