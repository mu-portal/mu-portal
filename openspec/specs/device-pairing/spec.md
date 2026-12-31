# device-pairing Specification

## Purpose

Defines how a device on another machine pairs with a server, how both sides prove their keys on each connection, what each side stores, and how the owner lists and removes a paired device.

## Requirements

### Requirement: mu pair opens one pairing
`mu pair` SHALL ask the server on the Unix socket of this machine to open one pairing, and it SHALL wait for its end. IF a pairing is open, THEN a second `mu pair` SHALL exit with status 1, and stderr SHALL say that a pairing is open. WHEN `mu pair` ends before a device is stored, the server SHALL close the pairing. IF no server runs, THEN `mu pair` SHALL start one, as `mu client` does.

#### Scenario: A pairing from start to end
- **GIVEN** a server with a journal file, and `server.toml` holds `relays = []` in the table `[iroh]`
- **WHEN** the user runs `mu pair`, gives its link to `mu join --device laptop` on a second data directory, and answers `y` to `mu pair`
- **THEN** both commands exit with status 0
- **AND** `mu device list` shows `laptop` with the scope `play`

#### Scenario: Two pairings at once
- **GIVEN** `mu pair` waits for a device
- **WHEN** the user runs a second `mu pair`
- **THEN** the second one exits with status 1, and stderr contains `a pairing is open`

#### Scenario: A pairing that the user stops
- **GIVEN** `mu pair` showed a link, and the user stopped it with SIGINT
- **WHEN** a device gives that link to `mu join`
- **THEN** `mu join` exits with status 1, and `mu device list` shows no device

### Requirement: The link and the QR code
`mu pair` SHALL write the link to stdout as one line that starts with `mu://pair/`. The link SHALL hold a version, the hash of the server key, the iroh key of the server, a way to reach it, a random token of 128 bits and the name of the server. WHERE stdout is a terminal, `mu pair` SHALL also show the link as a QR code. IF the terminal has too few columns or rows for the code, THEN `mu pair` SHALL show the link alone and say why.

#### Scenario: Stdout is no terminal
- **WHEN** the user runs `mu pair` with stdout in a pipe
- **THEN** stdout holds one line that starts with `mu://pair/`, and no QR code

#### Scenario: The code holds the link
- **WHEN** the user runs `mu pair` in a terminal of 100 columns and 60 rows
- **THEN** the screen shows a QR code whose text is the link

#### Scenario: A narrow terminal
- **WHEN** the user runs `mu pair` in a terminal of 40 columns
- **THEN** the screen shows the link and no QR code, and it says that the terminal is too small for the code

### Requirement: mu join reads the link from stdin
`mu join` SHALL read the link from stdin, and it SHALL take no link as an argument. WHERE stdin is a terminal, it SHALL ask for the link first. IF the text is no link of a pairing, or the version of the link is unknown, THEN `mu join` SHALL connect to nothing and exit with status 1. The error SHALL NOT hold the text.

#### Scenario: A link in a pipe
- **WHEN** the user runs `mu join` with the link and a line end on stdin
- **THEN** `mu join` connects to the server of the link

#### Scenario: A text that is no link
- **WHEN** the user runs `mu join` with `hello-7d1c` on stdin
- **THEN** the exit status is 1, stderr says that the text is no link of `mu pair`, and stderr does not hold `hello-7d1c`

#### Scenario: A link of a later version
- **WHEN** the user runs `mu join` with a link whose version is 2
- **THEN** the exit status is 1, and stderr says that a newer `mu` made the link

#### Scenario: A link as an argument
- **WHEN** the user runs `mu join mu://pair/abc`
- **THEN** the exit status is 2

### Requirement: Both sides show the same code
WHEN a device brought the right token, `mu pair` and `mu join` SHALL each show a code of six digits. The code SHALL come from the TLS connection between the two sides, so two connections have different codes except by chance. No message SHALL carry the code.

#### Scenario: The same code
- **WHEN** a device joins with the link of `mu pair`
- **THEN** the six digits on stderr of `mu join` are the six digits in the question of `mu pair`

#### Scenario: Another connection
- **GIVEN** two connections between the same two keys
- **WHEN** a test computes the code of each
- **THEN** the two sides of one connection have the same code, and the bytes behind the codes of the two connections differ

### Requirement: The owner answers on the host
`mu pair` SHALL ask one question with the name of the device and the code. Only the answer `y` or `yes` SHALL store the device. Any other answer, the end of stdin, or two minutes with no answer SHALL refuse the device and end the pairing. After a refusal, both commands SHALL exit with status 1, and `mu join` SHALL store no server. IF the device goes away before the answer, THEN `mu pair` SHALL say so and exit with status 1.

#### Scenario: The owner says no
- **GIVEN** `mu pair` asks about the device `laptop`
- **WHEN** the owner answers `n`
- **THEN** both commands exit with status 1, and stderr of `mu join` says that the host refused the device
- **AND** `mu device list` shows no device, and the pairing file of the device holds no server

#### Scenario: No answer
- **GIVEN** `mu pair` runs with an empty stdin
- **WHEN** a device joins with the link
- **THEN** the server stores no device

#### Scenario: Two minutes with no answer
- **GIVEN** a server with a clock of the test, and `mu pair` asks about the device `laptop`
- **WHEN** the clock moves by two minutes and one second
- **THEN** the server refuses the device, and the pairing ended

#### Scenario: A device that goes away
- **GIVEN** `mu pair` asks about the device `laptop`
- **WHEN** the connection of `laptop` ends before the answer
- **THEN** `mu pair` exits with status 1, and the server stores no device

### Requirement: A link pairs one device within five minutes
A link SHALL work for five minutes and for one device. WHILE a device that brought the token is connected, the server SHALL refuse each other one. IF the time is over, the token is used or wrong, or the server does not answer, THEN `mu join` SHALL exit with status 1. Stderr SHALL say that the link can be too old or used, and that `mu pair` makes a new one. WHEN the time is over with no device, `mu pair` SHALL exit with status 1.

#### Scenario: A link after five minutes
- **GIVEN** a server with a clock of the test, a paired device, and an open pairing
- **WHEN** the clock moves by five minutes and one second, and a second device brings the token
- **THEN** the server refuses it, and the pairing ended

#### Scenario: A link that was used
- **GIVEN** a device paired with a link
- **WHEN** a second device gives the same link to `mu join`
- **THEN** its exit status is 1, and stderr contains `too old or used`

#### Scenario: An old link and no paired device
- **GIVEN** a server with no paired device, and its `mu pair` ended
- **WHEN** a device gives that link to `mu join`
- **THEN** the exit status is 1, and stderr contains `too old or used` and `mu pair`

#### Scenario: A second device during the pairing
- **GIVEN** `mu pair` asks about the device `laptop`
- **WHEN** a second device gives the same link to `mu join`
- **THEN** its exit status is 1, and the question about `laptop` stays open

#### Scenario: A wrong token
- **GIVEN** an open pairing
- **WHEN** a device connects with the right hash of the server key and another token
- **THEN** the server refuses the device, and the pairing stays open for the right token

### Requirement: A pairing needs iroh and a journal file
IF iroh is off in `server.toml`, or the journal is in memory, THEN `mu pair` SHALL show no link and exit with status 1. Stderr SHALL name the cause. IF no relay answers within 10 seconds, THEN `mu pair` SHALL warn on stderr, name the relays, and show a link with the addresses of the machine.

#### Scenario: iroh is off
- **GIVEN** `server.toml` holds `enabled = false` in the table `[iroh]`
- **WHEN** the user runs `mu pair`
- **THEN** the exit status is 1, and stderr contains `iroh` and `server.toml`

#### Scenario: A journal in memory
- **GIVEN** a server that runs with `--journal-kind memory`
- **WHEN** the user runs `mu pair`
- **THEN** the exit status is 1, and stderr contains `journal`

#### Scenario: No relay answers
- **GIVEN** `server.toml` names one relay, and nothing listens there
- **WHEN** the user runs `mu pair`
- **THEN** stderr holds a warning that names the relay, and stdout holds a link that `mu join` on the same machine can use

### Requirement: The name of a paired device
The name of a paired device SHALL be the value of `mu join --device`, or the host name of its machine in lowercase. IF another device of the server has that name, the host included, THEN the server SHALL refuse the name before it shows a code, and it SHALL wait for another name on the same connection. A refused name SHALL NOT use up the link.

#### Scenario: A name that is taken
- **GIVEN** the device `laptop` is paired
- **WHEN** another device runs `mu join --device laptop` with a new link, and the user accepts the offered name
- **THEN** stderr of `mu join` says that `laptop` is in use, and both commands show the same code
- **AND** after a yes on the host, `mu device list` shows `laptop` and the offered name

#### Scenario: A taken name and no answer
- **GIVEN** the device `laptop` is paired, and `mu join --device laptop` of another device ended at the question for a name
- **WHEN** that device runs `mu join --device tablet` with the same link
- **THEN** both commands show the same code

### Requirement: A device that pairs again
WHEN a device pairs again with the same key, the server SHALL replace its name, its scope and its day, and it SHALL end the open connections of the device. A client that runs on the device SHALL connect again and have the new scope.

#### Scenario: The same device again
- **GIVEN** the device `laptop` is paired with the scope `play`
- **WHEN** the same device joins again with the link of `mu pair --scope read`
- **THEN** `mu device list` shows one device, `laptop`, with the scope `read`

#### Scenario: A client that runs during the new pairing
- **GIVEN** the device `laptop` is paired with the scope `read`, and its client reads the event stream
- **WHEN** the same device joins again with the link of `mu pair --scope play`
- **THEN** the client connects again, and it can send a line

### Requirement: The name of the server in the link
The name of the server in the link SHALL be the name of its host. `mu pair --device <name>` SHALL set that name. IF the host has no name yet and the host name of the machine is no valid device name, THEN `mu pair` SHALL offer a name before it opens the pairing. The server SHALL keep the accepted name for each later pairing.

#### Scenario: The host name
- **GIVEN** the host has the name `desk`
- **WHEN** a device joins with the link of `mu pair`
- **THEN** the pairing file of the device holds the server `desk`

#### Scenario: A host name that is no device name
- **GIVEN** the host name is `my desk!`, the host has no name yet, and `--device` is not given
- **WHEN** the user runs `mu pair` and accepts the offered name
- **THEN** the device that joins knows the server by the offered name
- **AND** the next `mu pair` uses that name and asks no question about it

### Requirement: The offer of a name
IF `mu pair` or `mu join` takes its name from a host name that is no valid device name, or IF the name of `mu join` is in use, THEN the command SHALL say why on stderr, offer a random name of two words with a hyphen, and ask. An empty line, `y` or `yes` SHALL take the offer. Another valid name SHALL take its place. At `n`, `no` or the end of stdin, the command SHALL exit with status 1 and name the flag that sets the name.

#### Scenario: The user accepts the offer
- **GIVEN** a name that is in use
- **WHEN** `mu join` offers `brave-otter`, and the user presses Enter
- **THEN** `mu join` goes on with the name `brave-otter`

#### Scenario: The user types another name
- **GIVEN** a name that is in use
- **WHEN** `mu join` offers a name, and the user types `tablet`
- **THEN** `mu join` goes on with the name `tablet`

#### Scenario: The user says no
- **GIVEN** a name that is in use
- **WHEN** `mu join` offers a name, and the user types `n`
- **THEN** the exit status is 1, and stderr contains `--device`

#### Scenario: A bad name as the answer
- **GIVEN** a name that is in use
- **WHEN** `mu join` offers a name, and the user types `My Tablet`
- **THEN** `mu join` says which characters a name can have, and it asks again

### Requirement: The scope of a paired device
`mu pair` SHALL give the device the scope of `--scope`, which is `read`, `play` or `owner`. With no `--scope`, the scope SHALL be `play`. Another value SHALL be a usage error with exit status 2.

#### Scenario: The default scope
- **GIVEN** a device that paired with `mu pair`
- **WHEN** it runs `mu config reload`, and then `mu world remove alpha/aria`
- **THEN** the first command exits with status 0
- **AND** the second one exits with status 1, and stderr contains `this needs the scope owner, and this client has the scope play`

#### Scenario: The scope owner
- **GIVEN** a device that paired with `mu pair --scope owner`
- **WHEN** it runs `mu world remove alpha/aria`
- **THEN** the exit status is 0

#### Scenario: An unknown scope
- **WHEN** the user runs `mu pair --scope admin`
- **THEN** the exit status is 2

### Requirement: The server keeps its keys and its devices in one private file
The server SHALL keep its ML-DSA-65 key, its iroh key, the host and its paired devices in the file `<journal>.devices`, with the mode 0600. It SHALL make the file at the first pairing or when the host becomes a device, whichever comes first. For each device it SHALL store the id and the name. For a paired device it SHALL also store the public key, the kind of the key, the scope and the time of the pairing. The file SHALL hold a format version.

#### Scenario: The file of the first pairing
- **GIVEN** a server with the journal `<dir>/journal.db`, and no file `<dir>/journal.db.devices`
- **WHEN** the user runs `mu pair`
- **THEN** the file `<dir>/journal.db.devices` exists with the mode 0600

#### Scenario: The file of the first client
- **GIVEN** a server with the journal `<dir>/journal.db`, and no file `<dir>/journal.db.devices`
- **WHEN** the user starts `mu client` on the Unix socket
- **THEN** the file `<dir>/journal.db.devices` exists with the mode 0600

#### Scenario: The devices after a restart
- **GIVEN** the device `laptop` is paired
- **WHEN** the user runs `mu server restart`, and `laptop` runs `mu config show`
- **THEN** the exit status of `mu config show` is 0

### Requirement: A device file that the server cannot use
IF `<journal>.devices` has a later format, is damaged, is of another kind, or gives access to the group or to others, THEN the server SHALL leave it as it is, log one warning that names it, and take no device. `mu pair` and each verb of `mu device` SHALL then exit with status 1 and name the file.

#### Scenario: A file of a later format
- **GIVEN** `<dir>/journal.db.devices` has a format version that this build does not know
- **WHEN** the server starts
- **THEN** its worlds connect, stderr holds one warning that names the file, and the bytes of the file do not change

#### Scenario: A file that others can read
- **GIVEN** `<dir>/journal.db.devices` has the mode 0644
- **WHEN** the server starts, and the user runs `mu device list`
- **THEN** the exit status of `mu device list` is 1, and stderr contains `journal.db.devices` and `0644`

#### Scenario: A damaged file
- **GIVEN** `<dir>/journal.db.devices` holds 4096 random bytes
- **WHEN** the server starts, and the user runs `mu pair`
- **THEN** the exit status of `mu pair` is 1, and the bytes of the file do not change

### Requirement: A device keeps its key and its servers in one private file
`mu join` SHALL keep the key of the device and each joined server in the file `mu/pairing.db` under `XDG_DATA_HOME`, else under `~/.local/share`, with the mode 0600. For each server it SHALL store a name, the hash of the server key, the iroh key and the ways to reach it. The file SHALL hold a format version. `mu` SHALL refuse a file whose mode gives access to the group or to others, a symbolic link, and a file of a later format.

#### Scenario: The file of the first join
- **GIVEN** no file `<data>/mu/pairing.db`
- **WHEN** a device pairs
- **THEN** the file exists with the mode 0600, and `<data>/mu` has the mode 0700

#### Scenario: A pairing file that others can read
- **GIVEN** the pairing file has the mode 0644
- **WHEN** the user runs `mu config show`
- **THEN** the exit status is 1, and stderr names the file and its mode

#### Scenario: The same key for two servers
- **GIVEN** a device joined the server `desk`
- **WHEN** it joins the server `attic`
- **THEN** both servers show the same key hash for the device in `mu device list`

### Requirement: The name of a joined server
`mu join` SHALL give the server the name of `--name`, else the name in the link. A name SHALL follow the rule of a device name. IF the pairing file holds another server with that name, THEN `mu join` SHALL offer another name before it connects. WHEN the device joins the same server again, `mu join` SHALL replace its entry.

#### Scenario: Two servers with one name
- **GIVEN** a device joined a server with the name `desk`
- **WHEN** it runs `mu join` with the link of another server whose name is `desk`, and the user accepts the offered name
- **THEN** the pairing file holds `desk` and the offered name, and `desk` is still the first server

#### Scenario: A name from the flag
- **WHEN** a device joins with `mu join --name attic`
- **THEN** `mu config show --server mu://attic` exits with status 0

### Requirement: mu leave forgets a server
`mu leave <name>` SHALL remove the server from the pairing file, print `<name>: left` and exit with status 0. It SHALL need no connection. It SHALL say that the server still knows the device until the owner revokes it. IF no server has the name, THEN it SHALL exit with status 1 and name the servers of the file.

#### Scenario: A server that is left
- **GIVEN** a device joined the server `desk`, and the server does not run
- **WHEN** the user runs `mu leave desk`
- **THEN** stdout contains `desk: left`, and the exit status is 0
- **AND** the default server of `mu config show` is the default socket again

#### Scenario: An unknown server
- **GIVEN** a device joined the server `desk`
- **WHEN** the user runs `mu leave attic`
- **THEN** the exit status is 1, and stderr contains `attic` and `desk`

### Requirement: mu device revoke removes a device
`mu device revoke <name>` SHALL remove the device from the store, print `<name>: revoked` and exit with status 0, unless a copy of the device file stays. IF no device has the name, THEN it SHALL exit with status 1 and name the device. A revoked device SHALL NOT connect again without a new pairing, also after a restart of the server.

#### Scenario: A revoked device
- **GIVEN** the device `laptop` is paired
- **WHEN** the user runs `mu device revoke laptop --yes` on the host, and then `laptop` runs `mu config show`
- **THEN** stdout of the first command is `laptop: revoked` and a line end
- **AND** the second command exits with status 1

#### Scenario: An unknown device
- **WHEN** the user runs `mu device revoke tablet`
- **THEN** the exit status is 1, and stderr contains `tablet`

### Requirement: A revoke ends the connections of the device
WHEN the owner revokes a device, the server SHALL close each open connection of the device before `mu device revoke` ends, also one with an open stream. It SHALL close no connection of another device. A connection whose handshake ends during the revoke SHALL be closed too.

#### Scenario: An open stream
- **GIVEN** the devices `laptop` and `tablet` each read the event stream
- **WHEN** the owner revokes `laptop`, and the journal then records an event
- **THEN** the stream of `laptop` ended and did not give the event, and the stream of `tablet` gives it

#### Scenario: A revoke during a handshake
- **GIVEN** a connection of `laptop` whose key the server accepted, and which the server did not register yet
- **WHEN** the owner revokes `laptop`, and the server then registers the connection
- **THEN** the server closes the connection, and no call of it reaches a handler

### Requirement: Both sides prove their keys on each connection
On each connection over iroh, both sides SHALL prove an ML-DSA-65 key in a TLS 1.3 handshake with the key exchange X25519MLKEM768. The server SHALL accept only the key of a paired device, and the device SHALL accept only the key whose hash is in its pairing file. The server SHALL send no session ticket. An iroh key SHALL NOT count as a proof.

#### Scenario: A device that is not paired
- **WHEN** a device with an ML-DSA-65 key that is not in the store connects
- **THEN** the server refuses the handshake, and no call reaches the API

#### Scenario: Another server
- **GIVEN** a server that has the iroh key of `desk` and another ML-DSA-65 key
- **WHEN** a device that joined `desk` connects
- **THEN** the device refuses the server, and it sends no call

#### Scenario: Another kind of key
- **WHEN** a device with an Ed25519 key connects
- **THEN** the server refuses the handshake

#### Scenario: Another key exchange
- **WHEN** a client that offers only X25519 connects
- **THEN** the server refuses the handshake

#### Scenario: No ticket
- **GIVEN** a paired device that connected one time
- **WHEN** the owner revokes it, and it connects again with everything that it kept from the first connection
- **THEN** the server refuses the handshake

### Requirement: A pairing connection reaches no call
WHILE a pairing is open, the server SHALL also accept a connection with an ML-DSA-65 key that it does not know, for the messages of the pairing alone. Such a connection SHALL reach no call of the API, also after the owner said yes. WHILE no pairing is open, the server SHALL refuse a pairing connection in the handshake.

#### Scenario: A call over a pairing connection
- **GIVEN** an open pairing
- **WHEN** a device opens a pairing connection and sends an HTTP/2 request for `ListWorlds`
- **THEN** the server closes the connection, and no handler runs

#### Scenario: A call after the yes
- **GIVEN** the owner said yes to the device on a pairing connection
- **WHEN** the device sends an HTTP/2 request for `ListWorlds` on the same connection
- **THEN** the server closes the connection, and no handler runs

#### Scenario: No open pairing
- **GIVEN** a server with a paired device and no open pairing
- **WHEN** a device opens a pairing connection
- **THEN** the handshake fails, and `mu join` says that the link can be too old or used

### Requirement: The server uses iroh only for a device or a pairing
WHILE no device is paired and no pairing is open, the server SHALL open no network socket for iroh and contact no relay. WHEN a pairing opens, or WHEN the server starts with a paired device, it SHALL start iroh. WHEN the last device is revoked and no pairing is open, it SHALL stop iroh.

#### Scenario: A server with no device
- **WHEN** a server with no paired device runs, and the user runs `mu server status`
- **THEN** stdout holds the line `iroh:    idle`

#### Scenario: From the pairing to the last revoke
- **GIVEN** a server with no paired device
- **WHEN** `laptop` pairs, and the owner then revokes it
- **THEN** `mu server status` shows `iroh:    on` after the pairing and `iroh:    idle` after the revoke

#### Scenario: A pairing with no device
- **GIVEN** a server with no paired device, and `mu pair` ended with no device
- **WHEN** the user runs `mu server status`
- **THEN** stdout holds the line `iroh:    idle`

### Requirement: The table [iroh] of server.toml
The table `[iroh]` of `server.toml` SHALL hold `enabled` and `relays`. `enabled` SHALL be `true` by default. `relays` SHALL be a list of `https://` URLs. With no `relays`, the server SHALL use the default relays of its build. With an empty list, it SHALL use no relay and only the addresses of the machine. A value of another form SHALL stop the start of the server, and the error SHALL name the field. The table SHALL apply at the start of the server.

#### Scenario: A relay of the owner
- **GIVEN** `server.toml` holds `relays = ["https://relay.example.org"]`
- **WHEN** a test reads the relays of the server
- **THEN** they are `https://relay.example.org/` alone

#### Scenario: No relay
- **GIVEN** `server.toml` holds `relays = []`
- **WHEN** a device on the same machine pairs and runs `mu config show`
- **THEN** the exit status is 0

#### Scenario: A relay that is no https URL
- **GIVEN** `server.toml` holds `relays = ["http://relay.example.org"]`
- **WHEN** the user runs `mu server`
- **THEN** the exit status is 1, and stderr contains `iroh.relays`

#### Scenario: iroh off with a paired device
- **GIVEN** the device `laptop` is paired, and `server.toml` then holds `enabled = false`
- **WHEN** the server starts again
- **THEN** `mu server status` shows `iroh:    off`, and `mu device list` still shows `laptop`

### Requirement: iroh on the loopback address
WHERE the environment of the server sets `MU_IROH_SOCKETS=loopback`, the server SHALL open its iroh socket on `127.0.0.1` alone. Another value SHALL stop the start of the server, and the error SHALL name the variable. `mu server --help` SHALL NOT name the variable. IF a device knows an address of its server, and each address and each relay of the server is on `127.0.0.1`, THEN a device SHALL open its iroh socket on `127.0.0.1` alone.

#### Scenario: A link of a server on the loopback address
- **GIVEN** a server with `relays = []` and `MU_IROH_SOCKETS=loopback`
- **WHEN** a test reads the link of `mu pair`
- **THEN** the link holds an address, and each address of it is `127.0.0.1`

#### Scenario: A server without the variable
- **GIVEN** a server on a machine with a network, with `relays = []` and no `MU_IROH_SOCKETS`
- **WHEN** a test reads the link of `mu pair`
- **THEN** the link holds an address other than `127.0.0.1`

#### Scenario: Another value of the variable
- **WHEN** the user runs `mu server` with `MU_IROH_SOCKETS=every`
- **THEN** the exit status is 1, and stderr contains `MU_IROH_SOCKETS`

#### Scenario: A device on the machine of the server
- **GIVEN** a server whose only address is `127.0.0.1`, with no relay
- **WHEN** a device starts its iroh endpoint for the server
- **THEN** each socket of the endpoint is on `127.0.0.1`

#### Scenario: The help does not name the sockets
- **WHEN** the user runs `mu server --help`
- **THEN** stdout does not contain `MU_IROH_SOCKETS`

### Requirement: A device keeps up with its server
WHEN the server accepts a device, it SHALL first send its current iroh key, relays and addresses, and the device SHALL store them in its pairing file. A device SHALL try the stored addresses and relays. Only for a server that uses the default relays of its build, it SHALL also try those of its own build. For a server with no relay, it SHALL contact no relay. After a restart, the server SHALL have the same iroh key. If its last port is free, it SHALL also have the same port.

#### Scenario: New relays
- **GIVEN** a device that joined a server with the relays `A`
- **WHEN** the server starts again with the relays `A` and `B`, and the device connects
- **THEN** the pairing file of the device holds `A` and `B`

#### Scenario: A new default relay
- **GIVEN** a device whose server used the default relay `A` of its build, and the build of the device has the default relay `B`
- **WHEN** the device makes the address that it dials
- **THEN** the address holds `A` and `B`

#### Scenario: A server that names its relay
- **GIVEN** a device whose server names the relay `A` in `server.toml`, and the build of the device has the default relay `B`
- **WHEN** the device makes the address that it dials
- **THEN** the address holds `A` and not `B`

#### Scenario: A server with no relay
- **GIVEN** a device whose server has `relays = []`
- **WHEN** the device starts its iroh endpoint and makes the address that it dials
- **THEN** the endpoint and the address hold no relay

#### Scenario: A restart with no relay
- **GIVEN** `server.toml` holds `relays = []`, and `laptop` is paired
- **WHEN** the server starts again, and `laptop` runs `mu config show`
- **THEN** the exit status is 0

### Requirement: A refused device names the repair
IF the server refuses the key of a device, THEN each command of the device SHALL exit with status 1 and write `the server <name> does not accept this device: run mu pair on its host, and then mu join here`. IF the refusal comes while `mu client` runs, THEN the client SHALL show that text as a warning and SHALL NOT connect again by itself.

#### Scenario: A verb of a revoked device
- **GIVEN** `laptop` and `tablet` joined `desk`, and the owner revoked `laptop`
- **WHEN** `laptop` runs `mu config show`
- **THEN** the exit status is 1, and stderr contains `the server desk does not accept this device`

#### Scenario: A client that runs
- **GIVEN** `mu client` runs on `laptop` with the server `desk`
- **WHEN** the owner revokes `laptop`
- **THEN** the screen shows `the server desk does not accept this device`
- **AND** the server gets no further connection of the client

#### Scenario: Another server at the address
- **GIVEN** a server that has the iroh key of `desk` and another ML-DSA-65 key
- **WHEN** a device that joined `desk` runs `mu config show`
- **THEN** the exit status is 1, and stderr says that the key is not the key of `desk`

### Requirement: Limits for handshakes
The server SHALL end a connection that does not finish its handshake within 10 seconds. It SHALL run at most 32 handshakes at once, and it SHALL refuse a connection above that number. A handshake that waits SHALL NOT delay the calls of a connected device or the handshake of another one.

#### Scenario: A connection that sends nothing
- **GIVEN** a server with a clock of the test, and a connection that opens a stream and sends no TLS message
- **WHEN** 10 seconds pass
- **THEN** the server closes the connection

#### Scenario: A silent connection and a paired device
- **GIVEN** a connection that opened a stream and sends no TLS message
- **WHEN** a paired device connects and lists the worlds
- **THEN** it gets the list before the silent connection ends

#### Scenario: Too many handshakes
- **GIVEN** 32 connections that send no TLS message
- **WHEN** one more connection comes
- **THEN** the server closes the new one, and the 32 others stay open

### Requirement: An error of iroh does not stop the server
IF iroh cannot start, or loses its relay, THEN the server SHALL log one warning for each failure and keep its worlds and its Unix socket. It SHALL try to start iroh again WHILE a device is paired.

#### Scenario: iroh cannot start
- **GIVEN** a server with a paired device, and an iroh endpoint that fails to bind on the first try
- **WHEN** the server starts
- **THEN** `ListWorlds` on the Unix socket answers, and the log holds one warning
- **AND** after the second try, the device connects

#### Scenario: A lost relay
- **GIVEN** a server with a paired device and a connected relay
- **WHEN** the relay goes away, stays away for two tries, comes back and goes away again
- **THEN** the log holds two warnings that name the relay
- **AND** `ListWorlds` on the Unix socket answers after each of them

### Requirement: A line of mu device list shows the presence
A line of `mu device list` SHALL show `attached`, or `last used` with the local date and time. For a paired device that never attached, it SHALL show `not attached`. It SHALL then show the current world of the record, or `-`. For the host, it SHALL show `host` as the scope, and `-` for the day and the hash.

#### Scenario: A client on the host
- **GIVEN** a client on the device `desk` ran on the host with the current world `alpha/aria`, and left
- **WHEN** the user runs `mu device list`
- **THEN** stdout holds one line with `desk`, `host`, `last used` and `alpha/aria`

#### Scenario: A paired device that never attached
- **GIVEN** the device `laptop` is paired, and only `mu world list` ran on it
- **WHEN** the user runs `mu device list` on the host
- **THEN** stdout holds one line with `laptop` and `not attached`

### Requirement: A revoke leaves no copy of the device file
WHEN the owner revokes a device, the server SHALL also delete each copy of the device file that a move to a later format left, `<journal>.devices.format-<n>` and the same name with `.2`, `.3` and so on, and the part file of a stopped copy. It SHALL leave each other thing at such a path as it is. IF it cannot delete a copy, THEN the revoke SHALL still take effect, and `mu device revoke` SHALL exit with status 1, say that the device is revoked, and name each copy that stays.

#### Scenario: Two copies
- **GIVEN** the device `laptop` is paired, and `<journal>.devices.format-1` and `<journal>.devices.format-1.2` are copies of the device file
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** stdout is `laptop: revoked` and a line end, and none of the two copies exists

#### Scenario: A device file of another name
- **GIVEN** the device `laptop` is paired, `<journal>.devices.format-1` is a text file, and `<journal>.devices.old` is a copy of the device file
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** the exit status is 0, and both files are still there

#### Scenario: A copy that stays
- **GIVEN** the device `laptop` is paired, and `<journal>.devices.format-1` is a file that the server cannot read
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** the exit status is 1, and stderr says that `laptop` is revoked and names `<journal>.devices.format-1`
- **AND** `mu device list` does not show `laptop`, and `laptop` cannot connect

#### Scenario: A revoke that fails
- **GIVEN** the device `laptop` is paired, `<journal>.devices.format-1` is a file that the server cannot read, and the server cannot write the device file
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** the exit status is 1, and stderr names `<journal>.devices` and does not say that `laptop` is revoked

### Requirement: mu device list shows the devices
`mu device list` SHALL print one line for the host, if it is a device, and for each paired device, in the order of the names. A line SHALL hold the name, the scope, the day of the pairing, the presence, and the first 16 characters of the hash of the key. With no line, it SHALL print `no devices`. IF the server cannot read its device file, THEN the verb SHALL exit with status 1 and name the file.

#### Scenario: A connected device
- **GIVEN** the device `laptop` is paired with the scope `play`, and `mu client` runs on it with the current world `alpha/aria`
- **WHEN** the user runs `mu device list` on the host
- **THEN** stdout holds one line with `laptop`, `play`, `attached` and `alpha/aria`

#### Scenario: No device
- **WHEN** the user runs `mu device list` on a server with no paired device, on whose host no client ever ran
- **THEN** stdout is `no devices` and a line end, and the exit status is 0
