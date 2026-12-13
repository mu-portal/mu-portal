## ADDED Requirements

### Requirement: A server stops with the process of MU_STOP_WITH_PID
WHERE the environment of `mu server` sets `MU_STOP_WITH_PID` to the id of a process, the server SHALL stop as on SIGTERM when that process ends, and a pending restart SHALL NOT run. An empty value SHALL count as unset. A value that is not a positive whole number SHALL be a usage error with exit status 2. If no process has that id at the start, the server SHALL exit with status 1, and stderr SHALL name the variable. `mu server --help` SHALL NOT name the variable.

#### Scenario: The server stops when its owner ends
- **GIVEN** a process runs, and a server serves `<dir>/s.sock` with `MU_STOP_WITH_PID` set to the id of that process
- **WHEN** the process ends
- **THEN** the server exits with status 0
- **AND** no file `<dir>/s.sock` exists

#### Scenario: A background server stops with the owner of the verb that started it
- **GIVEN** a process runs, and `mu server start --server unix://<dir>/run/s.sock` with `MU_STOP_WITH_PID` set to the id of that process started a server
- **WHEN** the process ends
- **THEN** the process of that server ends
- **AND** no file `<dir>/run/s.sock` exists

#### Scenario: A restarted server still stops with its owner
- **GIVEN** a process runs, and a server serves `<dir>/s.sock` with `MU_STOP_WITH_PID` set to the id of that process
- **WHEN** `mu server restart` restarts the server, and then the process ends
- **THEN** the server exits with status 0

#### Scenario: A value that is not a process id
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with `MU_STOP_WITH_PID=abc`
- **THEN** the exit status is 2
- **AND** stderr names `MU_STOP_WITH_PID`

#### Scenario: An owner that is gone at the start
- **GIVEN** a process ended
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with `MU_STOP_WITH_PID` set to the id of that process
- **THEN** the exit status is 1
- **AND** stderr names `MU_STOP_WITH_PID`
- **AND** no file `<dir>/s.sock` exists

#### Scenario: An empty value is unset
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with `MU_STOP_WITH_PID` set to an empty value
- **THEN** the server serves `<dir>/s.sock`

#### Scenario: The help does not name the variable
- **WHEN** the user runs `mu server --help`
- **THEN** stdout does not contain `MU_STOP_WITH_PID`
