---
title: Secrets and passwords
description: Where the server reads and stores the password of a world, and where it keeps its own secrets.
sidebar:
  order: 3
---

This guide tells where the server reads the password of a world, and how the server stores a password that you give it. A secret reference is a short text that names the place of a secret. A file of mu never holds a password. It holds only a reference.

The server reads and writes each secret itself, so a server on another machine works the same way. It never asks a person and never opens a dialog. A read or a write that does not end within one minute fails.

## The three forms

| Form | Where the secret is |
|---|---|
| `env:<NAME>` | The environment variable `<NAME>` of the server |
| `keychain:<service>/<account>` | The item of the macOS Keychain with that service and that account |
| `op://<vault>/<item>/<field>` | A field of a 1Password item. A field in a section is `op://<vault>/<item>/<section>/<field>` |

The server reads an `op://` reference with `op`, the 1Password CLI, as a service account. A service account is a 1Password account for a program. It has a token instead of a password. The section [Set up a service account](#set-up-a-service-account) tells how to make one.

## Add a world with a password

If you give `--login-name` and no `--secret`, `mu world add` asks for the password:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

Before it asks, the command asks the server whether it can store a password. If the server cannot, the command asks nothing and exits with status 1.

On a terminal, the command asks two times and does not show what you type. If the two answers differ, the command writes nothing and exits with status 1. If stdin is not a terminal, the command reads one line of stdin as the password. An empty line is a usage error with status 2.

The server checks the world first. Then it stores the password and writes the reference to `login.secret`. If a file write fails after that, the server deletes the item that it stored. The server refuses these passwords:

- An empty password.
- A password with a line break.
- A password of one to four stars. The journal shows a password as `****`, so the mask cannot hide it.

To use a password that you keep in another place, give `--secret` with a reference. This works only on the machine of the server, and not on a [paired device](/guides/devices/). The command then asks nothing, and the server does not read the secret at the add:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria --secret op://MUSH/aria/password
```

The command [`mu world import beipmu`](/guides/configuration/#import-the-worlds-of-beipmu) reads the passwords of a BeipMU configuration, and the server stores each one in the same way.

## The store of the server

The table `[secrets]` of the file `server.toml` sets where the server stores a password. The guide [The server file and telemetry](/guides/telemetry/#the-server-file) tells where that file is.

```toml
[secrets]
store = "onepassword"

[secrets.onepassword]
vault = "MUSH"
```

| Field | Meaning |
|---|---|
| `store` | `keychain` or `onepassword`. On macOS, the default is `keychain`. On Linux, the server has no default store |
| `onepassword.vault` | The vault of each new item, a name with no `/`. `store = "onepassword"` needs it |
| `onepassword.service_account_token` | A reference to the token of the service account, with `env:` or `keychain:`. The default is `keychain:mu-server/op-service-account` |
| `onepassword.program` | The absolute path of `op`. By default, the server finds `op` on `PATH` |

The token cannot be an `op://` reference, because 1Password needs the token to read it. If the server cannot read the token, each read and each write of 1Password fails, and the server does not run `op`. The error names `[secrets.onepassword]` and the reference of the token.

In the Keychain, the item of a world has the service `mu` and the account `<game>/<character>`. Keychain Access shows it as `mu: <game>/<character>`, and its comment holds the address of the game. The reference is `keychain:mu/<game>/<character>`.

In 1Password, the item of a world is a Login item in the vault of `[secrets.onepassword]`. Its title is `mu <game>/<character>`, and it has the tag `mu` and the address of the game. The section `mu` holds the fields `world` and `type`. The reference is `op://<vault>/<item id>/password`.

## A read that fails at a reconnect

After a drop, the server reads the password again at each attempt to connect. If the read fails, the cause decides what happens. The same rules hold when the server connects a world by itself, for example at its start. A connect that you ask for is different: if its read fails, it gives the error and starts no new attempts. A world that already waits for its next attempt keeps waiting.

Some causes can end by themselves:

- A run of `op` fails, whatever its error says.
- A read does not end within one minute.
- The Keychain gives an error that needs no person.

The world then stays in the state `reconnecting` and tries again later. Its disconnect event names the reference, the cause and the time to the next attempt. `op` gives no safe way to tell a network failure from an item that is gone. So an item that you deleted in 1Password gets more attempts too. The guide [The configuration files](/guides/configuration/#connect-keepalive-anti-idle-and-reconnect) tells the waits and the limit.

Other causes need you, so the world stops and its state is `disconnected`:

- The environment variable or the Keychain item does not exist.
- The password is empty, is not Unicode, holds a line break, or is one to four stars.
- The server has no Keychain, or the Keychain asks for a person to allow the access.
- One of these is true for the token of 1Password.

After you repair the cause, connect the world again with the command `/world-connect` of the client. The same command tries at once while a world waits for its next attempt. To end the attempts, use `/world-disconnect`. Both commands work during a read too.

## Set up a service account

1. In 1Password, make a service account that can read and write the vault of mu. Copy its token.
2. Store the token as a secret of the server:

   ```bash
   mu secret set op-service-account
   ```

   Paste the token at each of the two prompts. The command prints `keychain:mu-server/op-service-account`.
3. Make sure that the server can read an item of the vault:

   ```bash
   mu secret check op://MUSH/aria/password
   ```

   The command prints `op://MUSH/aria/password: readable`. It never prints the value.

The server gives `op` only `HOME`, `PATH` and the token, and turns off the unlock with Touch ID. `op` runs in its own session with no terminal, so it cannot ask a person.

## The secrets of the server

`mu secret` keeps the secrets of the server itself, such as the token of 1Password. Each one is a Keychain item with the service `mu-server`. The `login.secret` of a world cannot name an item of that service. The server refuses such a world, so that no game gets a secret of the server.

| Command | What it does |
|---|---|
| `mu secret set <name>` | Asks for a value, as `mu world add` asks for a password, and stores it in place of an older value. It prints the reference |
| `mu secret list` | Prints the name of each secret, one a line. It never prints a value |
| `mu secret remove <name>` | Deletes the secret and prints `<name>: removed` |
| `mu secret check <reference>` | Reads any reference as a connect reads it, and prints `<reference>: readable` |

A name has 1 to 64 letters, digits, `-` and `_`. Another name is a usage error with status 2. Each command reaches the server as `mu world add` does. If nothing listens, it starts a server. It refuses a socket directory that another user owns, or that the group or others can open.

## Change or remove a password

To give a world a new password, run:

```bash
mu world password-set alpha/aria
```

The command asks for the password as an add asks. The server writes it over the old one, and the command prints `alpha/aria: password changed`.

The command works only for a world whose secret is an item that the server made. In the Keychain, that is the item `keychain:mu/<game>/<character>` of the same world. In 1Password, that is an item with the tag `mu` whose field `world` holds the name of the world. For another world, the command names the reference on stderr, asks nothing and exits with status 1. To change a password that you keep, change it in its own place.

`mu world rename` moves the item that the server made for the world. The server stores a new item for the new name with the same password, and then deletes the old item. A reference to an item that you made stays as it is.

`mu world remove` also deletes the item that the server made for the world. It keeps each item that you made. If the delete fails, the command prints the line of the remove, writes the error to stderr and exits with status 1.

## A new build of mu and the Keychain

If a program made a Keychain item, macOS lets that program read the item with no question. macOS knows a program by its code signature.

`mise run build` signs `mu` if your Keychain has a signing identity (a certificate with its private key). macOS then sees each signed build of the same identity as the same program, so a new build reads the items of an older one. The page [Build and test](/contributing/build/#sign-your-builds-on-macos) tells how to set up the identity.

A `mu` from the [release page](/guides/check-a-download/) has a signature too, except in the first test version. It reads the items of an older release that has a signature. It reads the items of your signed local build only if both signatures have the same team (the Apple account of the certificate) and a certificate of the kind Developer ID Application. That is so for the owner of the project, if the local build has a certificate of that kind. Each other contributor signs with another team, so make the items again when you change from a local build to a release.

A `mu` with no such signature has no lasting identity. `cargo build` gives such a build, and so does `mise run build` with no signing identity. macOS sees each of these builds as a new program.

The server turns off each dialog of the Keychain. So if a build has no access to an item, the read fails with an error. It never opens a dialog. A signed build also has no access to the item of an unsigned build. To give it access, make the item again:

1. In Keychain Access, delete the item. The item of a world has the name `mu: <game>/<character>`. A secret of the server has the service `mu-server`.
2. Set the value again with `mu world password-set` or `mu secret set`. The server makes a new item that this build owns.

Delete the item first. The server cannot replace an item that it cannot read, so without the delete the command fails. The next signed build can read the new item of a signed build, so you do these steps only once.
