# Spec Delta

## ADDED Requirements

### Requirement: mu config show prints the defaults of a table that the server does not send
IF the server is of an older build and its reply holds no table `seen` or no table `time-dividers`, THEN `mu config show` SHALL print each field of that table with its default value and the source `default`.

#### Scenario: An older server that sends neither table
- **GIVEN** a server of an older build on `<dir>/s.sock`, whose reply to `GetClientConfig` holds no table `seen` and no table `time-dividers`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the lines `seen.idle-minutes = 10 # default` and `seen.terminal-focus = true # default`
- **AND** stdout holds the lines `time-dividers.date = true # default` and `time-dividers.reconnect = true # default`
