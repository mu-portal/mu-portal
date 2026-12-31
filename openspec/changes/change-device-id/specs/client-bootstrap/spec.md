## MODIFIED Requirements

### Requirement: The client names itself to the server
`mu client` SHALL ask the server for the configuration of the kind `tui` and the OS of the machine. The request SHALL hold no name of a device. The OS SHALL be `macos` on macOS and `linux` on Linux.

#### Scenario: The kind layer applies
- **GIVEN** `clients/kinds/tui.toml` holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client` on the device `laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `

#### Scenario: The device layer applies
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client` on the device `laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `

#### Scenario: The OS layer applies
- **GIVEN** `clients/os/<os>.toml` for the OS of the test holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client` on the device `laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `

### Requirement: A joined server needs no socket
WHEN a verb uses a joined server, it SHALL check no socket directory, create no socket directory and start no server. The verbs `mu client`, `mu world`, `mu layout`, `mu config`, `mu secret`, `mu journal` and `mu device` SHALL work on a joined server, each within the scope of the device.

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

## REMOVED Requirements

### Requirement: The device name
**Reason**: No client gives the name of its device. The server knows the host from its socket and a paired device from its key.

**Migration**: A second client on the host shares the settings of the host. `mu config show --device <name>` shows another device.
