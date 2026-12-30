# Spec Delta

## MODIFIED Requirements

### Requirement: A call that the server cannot finish exits with status 1
IF an add or a remove changed the files, but the server could not apply the world or could not read the configuration directory again, THEN the command SHALL print the lines of the change, write each notice to stderr, and exit with status 1.

#### Scenario: A remove that cannot read the directory again
- **GIVEN** the test runs as a user that is not root, and a server serves `<dir>/conf` with the world `alpha/aria`
- **AND** `<dir>/conf` has mode 0300, so the server can reach a file in it but cannot list it
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** stdout is `alpha/aria: removed` and a line end
- **AND** stderr contains `could not read the configuration directory again`, and the exit status is 1

#### Scenario: An add that cannot read the directory again
- **GIVEN** the test runs as a user that is not root, and a server with the Keychain in memory serves `<dir>/conf` with `games/alpha.toml` and the world `alpha/aria`
- **AND** when the Keychain stores a password, it sets `<dir>/conf` to mode 0300, so the server can write a file under it but cannot list it
- **WHEN** the user runs `mu world add alpha/bryn --login-name Bryn` with the stdin `s3cret-pw` and a line end
- **THEN** stdout is `characters/alpha/bryn.toml` and a line end
- **AND** stderr contains `the files hold the world, but the server could not read the configuration directory again`, and the exit status is 1
- **AND** `<dir>/conf/characters/alpha/bryn.toml` exists
