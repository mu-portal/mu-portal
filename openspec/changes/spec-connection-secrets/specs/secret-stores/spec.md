# Spec Delta

## MODIFIED Requirements

### Requirement: An error of a secret names the reference
IF the server cannot read a secret, THEN its error SHALL name the reference and the cause. IF the text of `op` repeats the reference, THEN the error SHALL hold `…` in that place. No error, log line or event SHALL hold the value of a secret.

#### Scenario: A missing Keychain item
- **GIVEN** a server with the Keychain in memory, and a world with `login.secret = "keychain:mu/alpha/aria"` and no such item
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the call fails with `failed_precondition`, and the message contains `keychain:mu/alpha/aria`

#### Scenario: The text of op repeats the reference
- **GIVEN** a server with a service account, and a fake `op` that writes `could not read secret 'op://MUSH/aria/password': network is unreachable` to stderr and exits with status 1
- **WHEN** the user runs `mu secret check op://MUSH/aria/password`
- **THEN** stderr contains `op://MUSH/aria/password` exactly one time
- **AND** stderr contains `could not read secret '…': network is unreachable`, and the exit status is 1
