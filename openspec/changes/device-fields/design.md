# Design

## Context

See proposal.md for the reason. The facts of the code that shape the approach:

- `FIELD_PATHS` in `crates/mu-config/src/layer.rs` lists the paths of the plain fields, and `ClientLayer::defaults()` sets each of them. The bindings, the entries of `[world-layouts]` and the fields of `[theme]` have paths too, and `mu config show` takes their sources by these paths.
- `GetClientConfig` already gives each value in effect with its source, for a device by its name and for a surface by its id. Its keys have one canonical spelling.
- `edit_field` in `crates/mu-server/src/write.rs` changes one text value with a path of one or two parts. It drops the comment at the end of a changed line, the comment lines above a removed entry, and a table that gets empty. `UseLayout` is its only user.
- `save_settings` in `crates/mu-server/src/store/device.rs` checks the whole text and writes it. All writes of the store run in one queue.

## Goals / Non-Goals

**Goals:**

- One place knows which paths exist and which kind of value each one takes.
- The server makes each change inside its queue of writes, so a caller holds no version and repeats nothing.

**Non-Goals:**

- A call that reads one field. `GetClientConfig` gives the value, and a client already keeps its answer.
- A call that changes several fields in one write.

## Decisions

### D1: One type names a field

`Field` in `crates/mu-config/src/field.rs` reads a path and knows its parts. It has one form for each of these:

| Path | Read by |
|---|---|
| A path of `FIELD_PATHS` | The list itself |
| `theme.<part>.<field>` | `Part::ALL` and `FIELDS` of the theme |
| `world-layouts.<key>` | `WorldKey` |
| `keys.<key>`, `keys.modal.<key>`, `keys.completion.<key>`, `keys.arrange.<key>`, `keys.confirm.<key>` | `KeyContext` and `KeySequence` |

The text after the name of the table is the key as it is, so `keys.alt+.` needs no quotes. No key has the name of a context with a dot behind it, so each path has one meaning. A key sequence has spaces, and the person quotes the whole argument for the shell.

`Field` compares a key by what it parses to. So `alt+.` and `alt+period` are the same field, and so are two spellings of one world key.

The client and the server both use `Field`. The alternative was TOML syntax for a path, such as `keys."alt+."`. A shell removes these quotes, so the person then needs a second pair.

### D2: The kind of a value comes from the defaults

`Field::value` turns the text of the command line into a TOML value. For a plain field, the kind is the kind of its value in `ClientLayer::defaults()`. So a new field needs no second list. For a theme field, `true` and `false` are booleans and a whole number is a number, except for `leader`, which is always a text. Each other field of a table takes a text.

A text that does not fit the kind, such as `soon` for a number, is an error that names the path. All other checks stay with the check of the whole layer.

`Field::text` does the reverse for `get`: a text with no quotes, a list with commas. No entry of a list holds a comma, because each list takes only fixed names.

### D3: The server edits one field in one write

`DeviceService` gets `SetDeviceField`, and `SurfaceService` gets `SetSurfaceField`. A request holds the id, or both ids for a surface, the path, and the value as an optional text. No value removes the field. The answer says whether the settings changed, and for a device it names each surface that keeps its own value.

`set_field` in `crates/mu-server/src/store/device.rs` does these steps in the queue of writes:

1. It makes sure that the device or the surface still exists.
2. It reads the file. If the text is a bad layer, it refuses.
3. For a value of `layout` or of `[world-layouts]`, it makes sure that the layout exists, with the error of `UseLayout`.
4. It changes the text (D4). If the value is the same, it answers with no write.
5. It checks the new text as a layer, writes it and applies it as `save_settings` does.

The value travels as the text of the person, and the server reads it with D2. A client of another language then needs no TOML. The alternative was `GetDeviceSettings`, an edit in the client and `SaveDeviceSettings`. Two writers then refuse each other, and each client needs an editor of TOML.

The errors use the codes of `SaveDeviceSettings`: `invalid_argument` for a bad path, a bad value or an unknown layout, `failed_precondition` for a file that the server cannot read, and `not_found` for an unknown id. A layer that is bad before the change is `invalid_argument` too, as in `UseLayout`.

### D4: One editor of the text keeps the comments

`edit_field` in `crates/mu-server/src/write.rs` takes a `Field` and a TOML value. It finds the entry by the meaning of its key (D1), and keeps the spelling in the file.

- A changed value keeps the spaces and the comment around it, as `set_text` does.
- A removed entry leaves the comment lines above it, as `remove_line` does, and the header of its table.
- It works for a table with a header, for an inline table and for dotted keys. In an inline table, no comment can stand above an entry.
- A new entry goes to the end of its table. A new plain field goes before the first table header.

`UseLayout` uses the same function. The requirement "UseLayout sets the layout of a device or a surface" already asks that each comment stays, so that call only gets closer to its spec. An empty `[world-layouts]` then stays after `mu layout forget`, and the server reads it as no entry.

### D5: The verbs

The six verbs share one file, `crates/mu-cli/src/field_verb.rs`. `mu device` and `mu surface` each find the thing by its name, as their other verbs do, and give its id and its name to that file.

- `get` calls `GetClientConfig` and takes the value and the source for the path. `field_value` and `render` in `crates/mu-cli/src/config_verb.rs` already read the plain fields, and the new code adds the three kinds of tables.
- `get` first lists the devices or the surfaces. This gives the error for an unknown name, and the server refuses it for a scope other than `owner`.
- `set` and `unset` read the path with D1 before the call, so an unknown path needs no answer of the server. The server reads it again, because another client can send anything.
- A value can start with `-`, so the argument allows a hyphen at its start.
- `<name>: saved`, `<name>: not changed` and the lines `<surface> keeps its own <field>` go to stdout.

### D6: Access and telemetry

`crates/mu-server/src/access/policy.cedar` permits each call of `DeviceService` for the scope `owner`. The calls of `SurfaceService` have a line each, so `SetSurfaceField` gets one there and in the schema.

Both calls run in the span that each call of the server has. They need no new metric, because the metrics of the calls count them by their name. No span holds the path or the value, because a binding can hold what the player keeps private.

## Risks / Trade-offs

- A client of this build and a server of an older one: `get` works, and `set` and `unset` end with the error for a call that the server does not know.
- The editor changes the output of `mu layout forget` in the file, because the header stays. The tests of that verb show each place that depends on it.
- `get` lists the devices and then asks by name. A rename between the two calls gives the value of another device or the settings with no device. The window is one call long, and `get` writes nothing.

## Requirement map

| Requirement | Decision |
|---|---|
| The settings verbs take a name and the path of a field | D1, D5 |
| get prints the value in effect | D2, D5 |
| get says that a field has no value | D5 |
| get prints the source with --json | D5 |
| get takes the OS and the kind of the client | D5 |
| set writes one field and keeps the rest | D3, D4 |
| A value is a text with no quotes | D2 |
| The settings verbs find a key by its meaning | D1, D4 |
| The settings verbs write only good settings | D2, D3 |
| set names each surface that keeps its own value | D3, D5 |
| unset removes one field and keeps the rest | D3, D4 |
| A change of nothing is no error | D3, D5 |
| Two changes at the same time both stay | D3 |
| The settings verbs need the scope owner | D5, D6 |

## Reuse

- `crates/mu-config/src/field.rs` (new) follows `crates/mu-config/src/world_name.rs`: a type that a text parses to, with one error text.
- The paths and the kinds come from `crates/mu-config/src/layer.rs`, `crates/mu-config/src/entries.rs`, `crates/mu-config/src/key.rs` and `crates/mu-config/src/theme.rs`.
- The edit of a text uses `toml_edit` and the helpers in `crates/mu-server/src/write.rs`.
- `set_field` follows `save_settings` in `crates/mu-server/src/store/device.rs`, and takes `surfaces_that` from the same file.
- The two calls follow `SaveDeviceSettings` in `crates/mu-server/src/devices/api.rs` and `SaveSurfaceSettings` in `crates/mu-server/src/devices/surface_api.rs`.
- `crates/mu-cli/src/field_verb.rs` (new) follows `crates/mu-cli/src/editor.rs`, which `mu device edit` and `mu surface edit` share.
- `crates/mu-cli/tests/settings_fields.rs` (new) follows `crates/mu-cli/tests/surface.rs`.

## Invariants

- I1: A `set` or an `unset` that the server refuses changes no byte of a file with settings. Enforced: `crates/mu-server/src/store/device.rs`. Test: `a_refused_field_writes_nothing`.
- I2: Each path of `FIELD_PATHS` reads as a field, and its default value as text reads back to the same value. Enforced: `crates/mu-config/src/field.rs`. Test: `each_plain_field_reads_its_own_text`.
- I3: An edit keeps each comment of the file. Enforced: `crates/mu-server/src/write.rs`. Test: `an_edit_keeps_each_comment`.
- I4: No write leaves settings of a device or of a surface that is gone. Enforced: `crates/mu-server/src/store/device.rs`. Test: `a_field_of_a_revoked_device_writes_nothing`.

## Not covered

- A program that writes the settings file itself between the read and the write of the server. That write is lost, as with each other save of the server.
- A rename of the device between the two calls of `get`, as the risks say.
- The place of a new entry among the comments of its table. It goes to the end.
- A comment inside a list that `set` replaces. It belongs to the old value and goes with it.
