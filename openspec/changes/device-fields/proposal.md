# Proposal: device-fields

This change is tracked by issue #1162.

## Why

To change one setting of a device, a person must open its whole settings file with `mu device edit` and know the TOML form. A script cannot do it, and a later client has no call for one setting.

## What Changes

- `mu device get <name> <field>` prints the value that is in effect for a device.
- `mu device set <name> <field> <value>` writes one field to the settings of a device.
- `mu device unset <name> <field>` removes the value of a device, so the shared value applies again.
- `mu surface get`, `set` and `unset` do the same for a surface.
- The server gets one call that sets or removes one field of a device, and one for a surface. It keeps each comment and each other field, and it checks the result before it writes.
- The server sends the default keys with the source `default`, as it does for each other default. So `get` and `mu config show` print them.

## Capabilities

### New Capabilities

- `settings-fields`: how a person or a program reads, sets and removes one field of the settings of a device or of a surface.

### Modified Capabilities

- `client-config`: the server sends the default keys too, and it refuses a table of arrange keys or of confirm keys that leaves no way out. Today the client does both.
- `api-access`: the two new calls need the scope `owner`.

## Not in this change

- The name of a device or of a surface. Only `mu device rename` and `mu surface rename` change it.
- A command inside the client that changes one setting.
- A verb for the shared layers, such as `clients/global.toml`.
- An answer of the server with no default keys for a client that has its own. Each client gets the same answer.

## Choices that the owner notices

- A field has the path that `mu config show` prints, such as `seen.idle-minutes`. A binding is `keys.<key>`, or `keys.modal.<key>` for the keys of a modal.
- A value has no TOML quotes, and a list has commas, such as `world,state`.
- `get` prints only the value. `--json` adds the source. `get` takes `--os` and `--kind`, because the server does not know the OS of a device.
- `mu config show` lists the default keys, so its output gets longer.
- If a table of arrange keys or of confirm keys leaves no way out, `mu config show` prints the default keys of that table and a notice. Today it prints the bindings that the client refuses.
- `get` for a key with no binding prints nothing to stdout and exits with status 1.
- `set` and `unset` that change nothing print `<name>: not changed` and exit with status 0.
- `set` for a device prints a line for each surface that has its own value, as `mu layout use` does.
- `set` refuses a layout that does not exist. `mu device edit` accepts one, and the client then shows a notice.
- `set` and `unset` refuse settings that are already bad. `mu device edit` repairs them.
- `unset` leaves the comment lines and the header of an empty table in the file.
- Each verb, also `get`, needs the scope `owner`, as each other verb of `mu device` and `mu surface` does.

## Where the change differs from the convention of the field

- `git config set` takes any name, and a typing mistake in it stays in the file with no error. Here the server refuses an unknown field.
- `git config get` prints the value that wins over all its files. `get` does the same.
- `git config unset` fails for a name that the file does not hold. Here it is no error, so a script can run it again.

## Documentation pages

- Decision page Command names: the verbs `get`, `set` and `unset` of `mu device` and `mu surface`.
- Guides: Devices on other machines, The client, Layouts.
- Glossary: the entry of a client layer.
- The dictionary of the client commands in code gets no new word, because these verbs are no commands of the client.

## Impact

- `crates/mu-proto`: two new calls. No message that exists changes its form.
- `crates/mu-config`, `crates/mu-server`, `crates/mu-client`, `crates/mu-tui` and `crates/mu-cli`.
- No stored format changes, so there is no migration.
