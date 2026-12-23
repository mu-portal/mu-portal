# client-bootstrap Specification

## Purpose
Defines the values that a client needs before a server answers: the URL of the server with its connection options, and the name of the device. A client reads them from flags and the environment only.

## Requirements

### Requirement: The server URL
`mu client`, `mu config`, `mu world`, `mu layout`, `mu secret` and `mu journal` SHALL take the URL of the server from the flag `--server`, then from `MU_SERVER`. An empty `MU_SERVER` SHALL count as unset. With neither, and with no joined server, the URL SHALL be `unix://` and the default socket path of `mu server`. `MU_SOCKET` SHALL NOT change the URL of a client.

#### Scenario: The server flag wins
- **GIVEN** a server serves `<dir>/flag.sock`, nothing serves `<dir>/env.sock`, and `MU_SERVER` is `unix://<dir>/env.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/flag.sock --device laptop`
- **THEN** the exit status is 0

#### Scenario: The server variable
- **GIVEN** a server serves `<dir>/env.sock`, and `MU_SERVER` is `unix://<dir>/env.sock`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** the exit status is 0

#### Scenario: An empty server variable
- **GIVEN** `XDG_RUNTIME_DIR` is `<dir>`, `mu server` with no `--socket` serves, and `MU_SERVER` is the empty string
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** the exit status is 0

#### Scenario: The default
- **GIVEN** `XDG_RUNTIME_DIR` is `<dir>`, `mu server` with no `--socket` serves, the device joined no server, and neither `MU_SERVER` nor `--server` is given
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** the exit status is 0

#### Scenario: MU_SOCKET does not count
- **GIVEN** `XDG_RUNTIME_DIR` is `<dir>/run`, a server serves `<dir>/other.sock`, nothing serves the default socket, and `MU_SOCKET` is `<dir>/other.sock`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** the exit status is 1, and stderr names the default socket path

#### Scenario: The server variable for a world verb
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria` on `<dir>/env.sock`, and `MU_SERVER` is `unix://<dir>/env.sock`
- **WHEN** the user runs `mu world remove alpha/aria` with no `--server`
- **THEN** stdout is `alpha/aria: removed` and a line end, and the exit status is 0

### Requirement: A URL names a Unix socket
The URL of a server on this machine SHALL be `unix://`, then an absolute path, then an optional query. The path SHALL be decoded from percent escapes. A URL with a scheme other than `unix` and `mu` SHALL stop the command before it connects. So SHALL a `unix` URL with a relative path, a host, a user, a password or a fragment. The command SHALL exit with status 1, and stderr SHALL name the URL and the reason.

#### Scenario: A path with a space
- **GIVEN** a server serves `<dir>/a b/s.sock`
- **WHEN** the user runs `mu config show --server "unix://<dir>/a%20b/s.sock" --device laptop`
- **THEN** the exit status is 0

#### Scenario: Another scheme
- **WHEN** the user runs `mu config show --server https://example.com --device laptop`
- **THEN** the exit status is 1, and stderr contains `https` and `unix`

#### Scenario: A host
- **WHEN** the user runs `mu config show --server unix://host/tmp/s.sock --device laptop`
- **THEN** the exit status is 1, and stderr contains `unix://host/tmp/s.sock`

#### Scenario: A user
- **WHEN** the user runs `mu config show --server unix://me@/tmp/s.sock --device laptop`
- **THEN** the exit status is 1, and stderr contains `unix://me@/tmp/s.sock`

#### Scenario: A password
- **WHEN** the user runs `mu config show --server unix://me:pw@/tmp/s.sock --device laptop`
- **THEN** the exit status is 1, and stderr names the URL

#### Scenario: A fragment
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock#x" --device laptop`
- **THEN** the exit status is 1, and stderr contains `#x`

#### Scenario: No double slash
- **WHEN** the user runs `mu config show --server unix:/tmp/s.sock --device laptop`
- **THEN** the exit status is 1, and stderr contains `unix:/tmp/s.sock`

#### Scenario: A relative path
- **WHEN** the user runs `mu config show --server unix:s.sock --device laptop`
- **THEN** the exit status is 1, and stderr contains `unix:s.sock`

### Requirement: The connect_wait option
The query option `connect_wait` SHALL be the longest time, in seconds, that a client waits for a server to answer. It SHALL allow a fraction, and its default SHALL be 5 for a server on this machine and 15 for a joined server. A value that is 0 or less, not finite, or less than 1 ns SHALL stop the command. So SHALL a query option with any other name, and an option that is there twice. The command SHALL exit with status 1, and stderr SHALL name the option.

#### Scenario: A wait of zero
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock?connect_wait=0" --device laptop`
- **THEN** the exit status is 1, and stderr contains `connect_wait`

#### Scenario: A negative wait
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock?connect_wait=-1" --device laptop`
- **THEN** the exit status is 1, and stderr contains `connect_wait`

#### Scenario: A wait that is not a number
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock?connect_wait=nan" --device laptop`
- **THEN** the exit status is 1, and stderr contains `connect_wait`

#### Scenario: An infinite wait
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock?connect_wait=inf" --device laptop`
- **THEN** the exit status is 1, and stderr contains `connect_wait`

#### Scenario: A wait under one nanosecond
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock?connect_wait=1e-10" --device laptop`
- **THEN** the exit status is 1, and stderr contains `connect_wait`

#### Scenario: An unknown option
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock?colour=red" --device laptop`
- **THEN** the exit status is 1, and stderr contains `colour`

#### Scenario: An option twice
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock?connect_wait=1&connect_wait=2" --device laptop`
- **THEN** the exit status is 1, and stderr contains `connect_wait`

#### Scenario: A short wait
- **GIVEN** a test listens on `<dir>/s.sock`, accepts each connection and never answers
- **WHEN** the user runs `mu config show --server "unix://<dir>/s.sock?connect_wait=0.2" --device laptop`
- **THEN** the exit status is 1, and stderr contains `<dir>/s.sock` and `0.2`

### Requirement: The device name
`mu client` and `mu config` SHALL take the device name from the flag `--device`, then from `MU_DEVICE`. An empty `MU_DEVICE` SHALL count as unset. With neither, the device name SHALL be the host name of the machine in lowercase. A device name SHALL have 1 to 64 characters from `a` to `z`, `0` to `9`, `-`, `_` and `.`. Another name SHALL stop the command with exit status 1, and stderr SHALL name it.

#### Scenario: The device variable
- **GIVEN** `clients/devices/laptop.toml` holds `echo = "hide"`, a server serves that directory on `<dir>/s.sock`, and `MU_DEVICE` is `laptop`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/laptop.toml`

#### Scenario: The device flag wins
- **GIVEN** `clients/devices/laptop.toml` holds `echo = "hide"`, a server serves that directory on `<dir>/s.sock`, and `MU_DEVICE` is `desk`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/laptop.toml`

#### Scenario: An empty device variable
- **GIVEN** `<host>` is the host name of the test machine in lowercase, `clients/devices/<host>.toml` holds `echo = "hide"`, a server serves that directory on `<dir>/s.sock`, and `MU_DEVICE` is the empty string
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/<host>.toml`

#### Scenario: The host name
- **GIVEN** `<host>` is the host name of the test machine in lowercase
- **AND** `clients/devices/<host>.toml` holds `echo = "hide"`, and a server serves that directory on `<dir>/s.sock`
- **AND** neither `MU_DEVICE` nor `--device` is given
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/<host>.toml`

#### Scenario: A bad name
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device "my laptop"`
- **THEN** the exit status is 1, and stderr contains `my laptop`

#### Scenario: A name of 64 characters
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and `<name>` is 64 times the letter `a`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device <name>`
- **THEN** the exit status is 0

#### Scenario: A name of 65 characters
- **GIVEN** `<name>` is 65 times the letter `a`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device <name>`
- **THEN** the exit status is 1, and stderr contains `<name>`

#### Scenario: An empty device flag
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device ""`
- **THEN** the exit status is 1, and stderr contains `device`

### Requirement: The client names itself to the server
`mu client` SHALL ask the server for the configuration of the kind `tui`, the OS of the machine, and its device name. The OS SHALL be `macos` on macOS and `linux` on Linux.

#### Scenario: The kind layer applies
- **GIVEN** `clients/kinds/tui.toml` holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client --device laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `

#### Scenario: The device layer applies
- **GIVEN** `clients/devices/laptop.toml` holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client --device laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `

#### Scenario: The OS layer applies
- **GIVEN** `clients/os/<os>.toml` for the OS of the test holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client --device laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `

### Requirement: A URL names a joined server
A server URL SHALL also be `mu://`, then the name of a joined server, then an optional query with `connect_wait`. The name SHALL be the name in the pairing file. IF the pairing file holds no server with the name, THEN the command SHALL exit with status 1, and stderr SHALL name the URL and the joined servers. A path, a port, a user, a password or a fragment SHALL stop the command in the same way.

#### Scenario: A joined server
- **GIVEN** the device joined the server `desk`
- **WHEN** the user runs `mu config show --server mu://desk`
- **THEN** the exit status is 0

#### Scenario: An unknown name
- **GIVEN** the device joined the server `desk`
- **WHEN** the user runs `mu config show --server mu://attic`
- **THEN** the exit status is 1, and stderr contains `mu://attic` and `desk`

#### Scenario: A port
- **WHEN** the user runs `mu config show --server mu://desk:6874`
- **THEN** the exit status is 1, and stderr contains `mu://desk:6874`

#### Scenario: A link as the server
- **WHEN** the user runs `mu config show` with the link of `mu pair` as the value of `--server`
- **THEN** the exit status is 1, stderr names `mu join`, and stderr does not hold the link

### Requirement: A joined server is the default
WHERE the pairing file holds one server, and neither `--server` nor `MU_SERVER` is given, the URL of the client verbs SHALL be `mu://` and the name of that server. WHERE it holds two or more, the command SHALL exit with status 1, and stderr SHALL name each of them and `--server`.

#### Scenario: One joined server
- **GIVEN** the device joined the server `desk`, a server also serves the default socket, and neither `MU_SERVER` nor `--server` is given
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout shows the configuration of `desk`

#### Scenario: Two joined servers
- **GIVEN** the device joined the servers `desk` and `attic`
- **WHEN** the user runs `mu` in a terminal with no `--server` and no `MU_SERVER`
- **THEN** the exit status is 1, and stderr contains `desk`, `attic` and `--server`

#### Scenario: The local server of a joined device
- **GIVEN** the device joined the server `desk`, and a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stdout shows the configuration of the server on `<dir>/s.sock`

### Requirement: A joined server needs no socket
WHEN a verb uses a joined server, it SHALL check no socket directory, create no socket directory and start no server. The verbs `mu client`, `mu world`, `mu layout`, `mu config`, `mu secret` and `mu journal` SHALL work on a joined server, each within the scope of the device.

#### Scenario: A client on a joined server
- **GIVEN** the device joined a server with the fake world `alpha/aria`, and `XDG_RUNTIME_DIR` is an empty directory
- **WHEN** the user starts `mu client`, types `hello` and presses Enter
- **THEN** the screen shows the answer of the game, and `XDG_RUNTIME_DIR` is still empty

#### Scenario: A joined server that does not run
- **GIVEN** the device joined the server `desk`, and `desk` does not run
- **WHEN** the user runs `mu config show --server "mu://desk?connect_wait=1"`
- **THEN** the exit status is 1, stderr contains `mu://desk` and `1 s`, and no server starts

#### Scenario: An import into a joined server
- **GIVEN** the device joined a server that has the world `alpha/aria`, and the disk of the device has a file `alpha/borin.toml` at the path of the configuration directory of the server
- **WHEN** the user runs `mu world import` with a file that holds `alpha/aria` and `alpha/borin`
- **THEN** the server gets the world `alpha/borin`, and the output names `alpha/aria` as a world that is there
