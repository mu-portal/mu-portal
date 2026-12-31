## MODIFIED Requirements

### Requirement: The verbs of the host refuse a joined server
`mu server start`, `stop`, `restart` and `status`, `mu doctor`, `mu migrate` and `mu pair` SHALL act only on a server of this machine. IF `--server` or `MU_SERVER` names a joined server, THEN each of them SHALL change nothing, exit with status 1 and say that it works only on the host of the server.

#### Scenario: A stop of a joined server
- **GIVEN** the device joined the server `desk` with the scope `owner`
- **WHEN** the user runs `mu server stop --server mu://desk`
- **THEN** the exit status is 1, stderr says that the command works only on the host, and `desk` still runs

#### Scenario: A variable that names a joined server
- **GIVEN** `MU_SERVER` is `mu://desk`
- **WHEN** the user runs `mu pair`
- **THEN** the exit status is 1, and stderr contains `mu://desk`
