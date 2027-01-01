# Spec Delta

## MODIFIED Requirements

### Requirement: The client names itself to the server
`mu client` SHALL ask the server for the configuration of the kind `tui` and the OS of the machine. The request SHALL hold no name of a device. WHERE the client runs a surface, the request SHALL hold the id of that surface. The OS SHALL be `macos` on macOS and `linux` on Linux.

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
