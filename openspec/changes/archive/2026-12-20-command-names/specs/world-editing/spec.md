# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: mu world password stores a new password`
- TO: `### Requirement: mu world password-set stores a new password`

## MODIFIED Requirements

### Requirement: mu world password-set stores a new password
`mu world password-set <game>/<character>` SHALL ask for a password as an add asks. The server SHALL store it in place of the old one and print `<id>: password changed`. It SHALL work only for a world whose secret is an item that the server made. For another world, the command SHALL name the reference on stderr and exit with status 1, and ask nothing.

#### Scenario: A new password
- **GIVEN** a server with the Keychain in memory, and the world `alpha/aria` that an add gave the password `old-pw`
- **WHEN** the user runs `mu world password-set alpha/aria` with the stdin `new-pw`
- **THEN** stdout is `alpha/aria: password changed` and a line end
- **AND** a read of `keychain:mu/alpha/aria` gives `new-pw`

#### Scenario: A password in a variable
- **GIVEN** the world `alpha/aria` has `login.secret = "env:ARIA_PW"`
- **WHEN** the user runs `mu world password-set alpha/aria`
- **THEN** stderr names `env:ARIA_PW`, and the exit status is 1

#### Scenario: A world with no login
- **GIVEN** the world `alpha/aria` has no login
- **WHEN** the user runs `mu world password-set alpha/aria`
- **THEN** stderr names `alpha/aria` and says that it has no login, and the exit status is 1

### Requirement: The server knows the items that it made
The server SHALL count these items as made by the server for a world. The first is the Keychain item of the reference `keychain:mu/<game>/<character>` of that world. The second is a 1Password item with the tag `mu`, whose field `mu.world` holds the id of that world.

#### Scenario: A Keychain item of another world
- **GIVEN** the world `alpha/aria` has `login.secret = "keychain:mu/alpha/ann"`
- **WHEN** the user runs `mu world password-set alpha/aria`
- **THEN** stderr names `keychain:mu/alpha/ann`, and the exit status is 1
