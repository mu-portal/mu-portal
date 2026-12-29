# Spec Delta

## MODIFIED Requirements

### Requirement: A rename refuses a server that cannot do it
WHILE the server waits for a restore, a `RenameWorld` call SHALL fail with `failed_precondition`. IF the server must move an item, and it has no store for passwords or cannot read the password, THEN the rename SHALL fail. Its error SHALL name the store or the reference. Each failure SHALL change nothing and exit with status 1.

#### Scenario: A server that waits for a restore
- **GIVEN** a server with `--journal-file <dir>/new.db --wait-for-restore` and the world `alpha/aria`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr says that the server waits for a restore, the exit status is 1, and `characters/alpha/aria.toml` exists

#### Scenario: A server with no store for passwords
- **GIVEN** a server whose `[secrets].store` names no store
- **AND** the secret of the disconnected world `alpha/aria` is a Keychain item that the server made
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr says that the server has no store for passwords, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and `characters/alpha/bryn.toml` does not exist

#### Scenario: A password that the server cannot read
- **GIVEN** a service account, and the disconnected world `alpha/aria` whose secret is a 1Password item that the server made
- **AND** a fake `op` that then fails each `read`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names the reference, the exit status is 1, and the fake `op` got one `read` and no `item create`
- **AND** `characters/alpha/aria.toml` holds what it held
