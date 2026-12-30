# secret-stores Specification

## Purpose

Defines where the server keeps the passwords of the worlds and its own secrets. It also defines how the server reads and writes each store, and the rule that no secret asks a person.

## Requirements

### Requirement: The forms of a secret reference
A secret reference SHALL have one of three forms. `env:<NAME>` names an environment variable of the server. `keychain:<service>/<account>` names an item of the macOS Keychain: the text up to the first `/` is the service, and the rest is the account. `op://<vault>/<item>/<field>`, or `op://<vault>/<item>/<section>/<field>`, names a field of a 1Password item. Each part SHALL be non-empty and SHALL hold no control character.

#### Scenario: Each form is a reference
- **GIVEN** three characters set `login.secret` to `env:ARIA_PW`, `keychain:mu/alpha/aria` and `op://MUSH/aria/password`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

#### Scenario: A section in a 1Password reference
- **GIVEN** the character sets `login.secret = "op://MUSH/aria/login/password"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `op://MUSH/aria/login/password`, and the exit status is 0

#### Scenario: A Keychain reference with no account
- **GIVEN** the character sets `login.secret = "keychain:mu"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `login.secret`, and the exit status is 1

#### Scenario: A 1Password reference with no field
- **GIVEN** the character sets `login.secret = "op://MUSH/aria"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `login.secret`, and the exit status is 1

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

### Requirement: A read has a time limit
IF a read of a secret does not finish in 60 seconds, THEN the read SHALL fail. Its error SHALL name the reference and say that the time ran out. The server SHALL stop the process of that read.

#### Scenario: A 1Password read that does not end
- **GIVEN** a store on a paused clock, with a service account and a fake `op` that never exits
- **WHEN** the store reads `op://MUSH/aria/password`
- **THEN** the read fails after 60 seconds of the clock, and the error names `op://MUSH/aria/password`
- **AND** the fake `op` process is gone

### Requirement: The server reads 1Password with a service account
The server SHALL read an `op://` reference with `op read <reference>`. It SHALL run `op` with the token of the service account in `OP_SERVICE_ACCOUNT_TOKEN`. The value SHALL be stdout with one line end at its end taken off.

#### Scenario: A read through op
- **GIVEN** a service account whose token is `env:OP_TOKEN`, and a fake `op` that prints `s3cret-pw` and a line end
- **AND** the world `alpha/aria` has `login.secret = "op://MUSH/aria/password"` and a fake game
- **WHEN** the world connects and logs in
- **THEN** the game gets the login line with `s3cret-pw`
- **AND** the fake `op` got the arguments `read op://MUSH/aria/password`, and the token in `OP_SERVICE_ACCOUNT_TOKEN`

#### Scenario: An error of op
- **GIVEN** a service account, and a fake `op` that writes `item not found` to stderr and exits with status 1
- **WHEN** the user runs `mu secret check op://MUSH/aria/password`
- **THEN** stderr contains `op://MUSH/aria/password` and `item not found`, and the exit status is 1

### Requirement: op never asks a person
The server SHALL run `op` in a new session with no controlling terminal. A read SHALL run `op` with stdin closed, and a write SHALL give `op` only the template on stdin. The environment of `op` SHALL hold only `HOME`, `PATH`, `OP_SERVICE_ACCOUNT_TOKEN`, and `OP_BIOMETRIC_UNLOCK_ENABLED` set to `false`. So `op` cannot use the desktop app, a Connect server or a session of the user.

#### Scenario: The environment of op
- **GIVEN** a server whose environment holds `OP_SESSION_x = leak` and `OTHER = leak`, and a fake `op` that records its environment and its stdin
- **WHEN** the user runs `mu secret check op://MUSH/aria/password`
- **THEN** the recorded environment holds only `HOME`, `PATH`, `OP_SERVICE_ACCOUNT_TOKEN` and `OP_BIOMETRIC_UNLOCK_ENABLED = false`
- **AND** the recorded stdin is empty

#### Scenario: op has no terminal
- **GIVEN** a server that a test started on a terminal, and a fake `op` that tries to open `/dev/tty` and records the result
- **WHEN** the user runs `mu secret check op://MUSH/aria/password`
- **THEN** the record says that `/dev/tty` did not open

### Requirement: 1Password needs a service account
IF the server cannot read the token of the service account, THEN each access to 1Password SHALL fail, and the server SHALL NOT run `op`. The error SHALL name `[secrets.onepassword]` and the reference of the token.

#### Scenario: No token
- **GIVEN** a server with the Keychain in memory, with no item `mu-server` / `op-service-account`
- **AND** a fake `op` that writes a file at each run
- **WHEN** the user runs `mu secret check op://MUSH/aria/password`
- **THEN** stderr names `[secrets.onepassword]` and `keychain:mu-server/op-service-account`, and the exit status is 1
- **AND** the fake `op` wrote no file

### Requirement: The Keychain never asks a person
The server SHALL read and write the Keychain so that macOS shows no dialog. IF an access needs a person, THEN the access SHALL fail with an error that names the reference. Examples are an item that does not trust this build of `mu`, and a locked keychain.

#### Scenario: A read of an item that mu wrote
- **GIVEN** a macOS host, and an item that the store wrote
- **WHEN** the store reads the item
- **THEN** the read gives the value that the store wrote, and no dialog opens

### Requirement: The Keychain in memory
WHERE the environment of the server sets `MU_KEYCHAIN=memory`, the server SHALL keep its Keychain items in memory, on each system. It SHALL lose them at its exit. `mu server --help` SHALL NOT name the variable.

#### Scenario: A test Keychain
- **GIVEN** a server on Linux with `MU_KEYCHAIN=memory`
- **WHEN** the user runs `mu secret set tok` with `t0ken` on stdin, then `mu secret check keychain:mu-server/tok`
- **THEN** stdout of the check is `keychain:mu-server/tok: readable` and a line end

### Requirement: The table [secrets] of server.toml
`server.toml` SHALL accept the table `[secrets]` with the field `store`, whose value is `keychain` or `onepassword`. It names the store of each password that the server gets through the API. WHERE no layer sets `store`, it SHALL be `keychain` on macOS and on a server with the Keychain in memory, and none elsewhere. A bad value SHALL stop the start with an error that names `server.toml` and `secrets.store`.

#### Scenario: A bad store
- **GIVEN** `server.toml` holds `[secrets]` and `store = "vault"`
- **WHEN** the user runs `mu server --config <dir>`
- **THEN** stderr names `server.toml` and `secrets.store`, and the exit status is 1

### Requirement: The table [secrets.onepassword] of server.toml
The table `[secrets.onepassword]` SHALL accept `vault`, `service_account_token` and `program`. `vault` names the vault of each item that the server writes. `service_account_token` is a reference of the form `env:` or `keychain:`, and its default SHALL be `keychain:mu-server/op-service-account`. `program` names the `op` program, and its default SHALL be `op` on the `PATH` of the server.

#### Scenario: A raw token is not printed
- **GIVEN** `server.toml` sets `service_account_token = "ops_hunter2"` under `[secrets.onepassword]`
- **WHEN** the user runs `mu server --config <dir>`
- **THEN** stderr names `server.toml` and `secrets.onepassword.service_account_token`, and does not contain `ops_hunter2`
- **AND** the exit status is 1

#### Scenario: A token in 1Password
- **GIVEN** `server.toml` sets `service_account_token = "op://MUSH/sa/token"` under `[secrets.onepassword]`
- **WHEN** the user runs `mu server --config <dir>`
- **THEN** stderr names `server.toml` and `secrets.onepassword.service_account_token`, and the exit status is 1

#### Scenario: The 1Password store needs a vault
- **GIVEN** `server.toml` sets `store = "onepassword"` under `[secrets]`, and no `vault`
- **WHEN** the user runs `mu server --config <dir>`
- **THEN** stderr names `server.toml` and `secrets.onepassword.vault`, and the exit status is 1

#### Scenario: Another op program
- **GIVEN** `server.toml` sets `program = "<dir>/bin/op"` under `[secrets.onepassword]`, and that file is a fake `op`
- **WHEN** the user runs `mu secret check op://MUSH/aria/password`
- **THEN** the fake `op` at `<dir>/bin/op` ran

### Requirement: The server checks a password before it stores it
IF a password is empty, holds a CR or an LF, or is one to four stars, THEN the server SHALL store nothing. The call SHALL fail with an error that names the cause and not the value. Each of the three causes SHALL have its own error.

#### Scenario: A password with a line break
- **GIVEN** a server with the Keychain in memory
- **WHEN** the user runs `mu secret set tok` with stdin `a` and a CR and `b`, and a line end
- **THEN** stderr says that the password holds a line break, and the exit status is 1
- **AND** `mu secret list` prints no line

#### Scenario: Four stars and five stars
- **GIVEN** a server with the Keychain in memory
- **WHEN** the user runs `mu secret set tok` with the stdin `****`, then with the stdin `*****`
- **THEN** the first exits with status 1, and stderr says that the mask cannot hide the password
- **AND** the second exits with status 0

#### Scenario: An empty password through the API
- **GIVEN** a server with the Keychain in memory
- **WHEN** a client calls `SetServerSecret` with the name `tok` and an empty value
- **THEN** the call fails, its message says that the password is empty, and no item `mu-server` / `tok` exists

### Requirement: The server writes a password to the Keychain
WHEN the server stores the password of a world in the Keychain, the item SHALL have the service `mu` and the account `<game>/<character>`. The label SHALL be `mu: <game>/<character>`, and the comment SHALL hold the host and the port. An item with that service and account SHALL be replaced. The reference SHALL be `keychain:mu/<game>/<character>`.

#### Scenario: Replace an item
- **GIVEN** a server with the Keychain in memory that holds the item `mu` / `alpha/aria`
- **WHEN** the user adds `alpha/aria` with the password `new-pw`
- **THEN** a read of `keychain:mu/alpha/aria` gives `new-pw`

#### Scenario: A world of the game server
- **GIVEN** a server with the Keychain in memory, and the server secret `op-service-account` with the value `t0ken`
- **WHEN** the user adds `server/op-service-account` with the password `s3cret-pw`
- **THEN** a read of `keychain:mu-server/op-service-account` gives `t0ken`

### Requirement: The server writes a password to 1Password
WHEN the server stores the password of a world in 1Password, it SHALL create a Login item in the vault of `[secrets.onepassword]` with `op item create`. The item SHALL be as the scenario lists. The password SHALL reach `op` in a JSON template on stdin, and no argument SHALL hold it. The reference SHALL be `op://<vault>/<item id>/password`.

#### Scenario: The item of a world
- **GIVEN** `[secrets]` sets `store = "onepassword"`, and `[secrets.onepassword]` sets `vault = "MUSH"`
- **AND** a fake `op` records its arguments and stdin, and prints an item with the id `abc123`
- **WHEN** the user adds `alpha/aria` on `mux.example.org` port 4201 with TLS, the type `tinymux`, the login name `Aria` and the password `s3cret-pw`
- **THEN** the arguments name the vault `MUSH`, and no argument contains `s3cret-pw`
- **AND** the template has the category Login, the title `mu alpha/aria`, the username `Aria` and the password `s3cret-pw`
- **AND** the template has the URL `telnets://mux.example.org:4201`, the tag `mu`, and the fields `mu.world = alpha/aria` and `mu.type = tinymux`
- **AND** `characters/alpha/aria.toml` holds `secret = "op://MUSH/abc123/password"`

### Requirement: mu secret set stores a secret of the server
`mu secret set <name>` SHALL ask for a value as `mu world add` asks for a password. The server SHALL store the value in the Keychain item with the service `mu-server` and the account `<name>`. It SHALL replace an item with that name. No item of a world SHALL use the service `mu-server`. The command SHALL print the reference `keychain:mu-server/<name>` and exit with status 0. A name SHALL hold 1 to 64 letters, digits, `-` and `_`. Another name SHALL exit with status 2.

#### Scenario: Set the token of 1Password
- **GIVEN** a server with the Keychain in memory
- **WHEN** the user runs `mu secret set op-service-account` with `t0ken` on stdin
- **THEN** stdout is `keychain:mu-server/op-service-account` and a line end, and the exit status is 0

#### Scenario: A bad name
- **WHEN** the user runs `mu secret set ../tok`
- **THEN** stderr names the name, and the exit status is 2

#### Scenario: A name at the limit
- **GIVEN** a server with the Keychain in memory
- **WHEN** the user runs `mu secret set` with a name of 64 letters, then of 65 letters, then an empty name
- **THEN** the first exits with status 0, and the others exit with status 2

#### Scenario: The server checks the name
- **GIVEN** a server with the Keychain in memory
- **WHEN** a client calls `SetServerSecret` with the name `a/b`
- **THEN** the call fails with `invalid_argument`, and the server stores nothing

#### Scenario: No Keychain
- **GIVEN** a server on Linux with no `MU_KEYCHAIN`
- **WHEN** the user runs `mu secret set tok` with `t0ken` on stdin
- **THEN** stderr says that the server has no Keychain, and the exit status is 1

### Requirement: mu secret list and remove
`mu secret list` SHALL print the name of each secret of the server, one a line, in name order, and never a value. `mu secret remove <name>` SHALL delete the item of that name and print `<name>: removed`. IF no item has the name, THEN the remove SHALL name it on stderr and exit with status 1.

#### Scenario: List and remove
- **GIVEN** a server with the Keychain in memory, and the secrets `b-tok` and `a-tok`
- **WHEN** the user runs `mu secret list`, then `mu secret remove a-tok`, then `mu secret list`
- **THEN** the first stdout is `a-tok` and `b-tok`, each with a line end
- **AND** the remove prints `a-tok: removed`
- **AND** the last stdout is `b-tok` and a line end

#### Scenario: A world item is no server secret
- **GIVEN** a server with the Keychain in memory, the server secret `b-tok`, and the world `alpha/aria` that an add gave a password
- **WHEN** the user runs `mu secret list`
- **THEN** stdout is `b-tok` and a line end

#### Scenario: Remove an unknown name
- **GIVEN** a server with the Keychain in memory and no secret
- **WHEN** the user runs `mu secret remove nobody`
- **THEN** stderr names `nobody`, and the exit status is 1

### Requirement: mu secret check reads a reference
`mu secret check <reference>` SHALL ask the server to read the reference as a connect reads it, with the same limit. IF the read succeeds, THEN the command SHALL print `<reference>: readable` and exit with status 0. Otherwise it SHALL write the error to stderr and exit with status 1. A text that is no reference SHALL exit with status 2.

#### Scenario: A variable of the server
- **GIVEN** a server whose environment sets `ARIA_PW` to `s3cret-pw`
- **WHEN** the user runs `mu secret check env:ARIA_PW`
- **THEN** stdout is `env:ARIA_PW: readable` and a line end
- **AND** neither stdout nor stderr contains `s3cret-pw`

#### Scenario: Not a reference
- **WHEN** the user runs `mu secret check hunter2`
- **THEN** stderr does not contain `hunter2`, and the exit status is 2

### Requirement: mu secret reaches only a private socket
Each `mu secret` command SHALL refuse a socket directory as `mu world add` does: one that another user owns, or whose mode gives access to the group or to others. WHEN nothing listens on the socket, the command SHALL start `mu server` in the background, as `mu world add` does.

#### Scenario: A shared socket directory
- **GIVEN** a socket directory with mode 0770
- **WHEN** the user runs `mu secret list --server unix://<dir>/s.sock`
- **THEN** stderr names the directory, and the exit status is 1
