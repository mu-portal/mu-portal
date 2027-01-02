# settings-fields Specification

## Purpose

A person or a program reads, sets and removes one field of the settings of a device or of a surface with one command, and each other field stays.

## Requirements

### Requirement: The settings verbs take a name and the path of a field
The settings verbs are `get`, `set` and `unset` of `mu device` and of `mu surface`. Each SHALL take a name and a path. A path SHALL be a field that `mu config show` prints, such as `echo`, or `theme.<part>.<field>`, `world-layouts.<key>`, `keys.<key>` or `keys.<context>.<key>`, with no quotes. IF no field has the path, or nothing has the name, THEN the verb SHALL name it on stderr, write nothing and exit with status 1.

#### Scenario: A field of each table
- **GIVEN** the device `laptop` has no settings
- **WHEN** the user runs `mu device set laptop theme.tab.bold true`, `mu device set laptop world-layouts.alpha/aria default`, `mu device set laptop keys.ctrl+t world-next` and `mu device set laptop keys.modal.ctrl+t none`
- **THEN** each exit status is 0, and the settings of `laptop` hold `bold = true` in `[theme.tab]`, `"alpha/aria" = "default"` in `[world-layouts]`, `"ctrl+t" = "world-next"` in `[keys]` and `"ctrl+t" = "none"` in `[keys.modal]`

#### Scenario: A surface of another device
- **GIVEN** the device `laptop` is paired and has the surface `chat` with no settings
- **WHEN** the user runs `mu surface set laptop#chat echo hide` on the host
- **THEN** stdout is `laptop#chat: saved` and a line end, and the settings of the surface `chat` hold `echo = "hide"`

#### Scenario: An unknown field
- **GIVEN** the device `laptop` has no settings
- **WHEN** the user runs `mu device get laptop color`, `mu device set laptop color red` and `mu device unset laptop color`
- **THEN** each exit status is 1, each stdout is empty, each stderr contains `color`, and `laptop` still has no settings

#### Scenario: A table is no field
- **WHEN** the user runs `mu device get laptop seen` for the device `laptop`
- **THEN** the exit status is 1, and stderr contains `seen`

#### Scenario: An unknown name
- **GIVEN** no device has the name `attic`
- **WHEN** the user runs `mu device set attic echo hide`
- **THEN** the exit status is 1, and stderr contains `attic`

### Requirement: get prints the value in effect
`get` SHALL print the value that a client of the device or of the surface has, and a line end. It SHALL be the value of the last layer that sets the field, or else the default. IF the server does not use that value, such as the name of a layout that does not exist, THEN `get` SHALL print the value that the client gets in its place. `get` SHALL print it in the form that `set` takes. It SHALL write each notice about a layer that the server does not use to stderr.

#### Scenario: A value of another layer
- **GIVEN** `clients/global.toml` holds `echo = "show"`, and the device `laptop` has no settings
- **WHEN** the user runs `mu device get laptop echo`
- **THEN** stdout is `show` and a line end

#### Scenario: The value of the device and the value of the surface
- **GIVEN** the settings of the device `laptop` hold `echo = "hide"`, its surface `chat` has the settings `echo = "show"`, and its surface `side` has no settings
- **WHEN** the user runs `mu device get laptop echo`, `mu surface get laptop#chat echo` and `mu surface get laptop#side echo`
- **THEN** the three outputs are `hide`, `show` and `hide`, each with a line end

#### Scenario: A default and a list
- **GIVEN** no layer sets `seen.idle-minutes`, and the settings of the device `laptop` hold `statusline.left = ["world", "state"]`
- **WHEN** the user runs `mu device get laptop seen.idle-minutes` and `mu device get laptop statusline.left`
- **THEN** the two outputs are `10` and `world,state`, each with a line end

#### Scenario: A default key
- **GIVEN** no layer binds the key `alt+right`, whose default is `world-next`
- **WHEN** the user runs `mu device get laptop keys.alt+right` and `mu device get laptop keys.alt+right --json` for the device `laptop`
- **THEN** the first output is `world-next` and a line end, and the object of the second one holds `source` `default`

#### Scenario: A layout that does not exist
- **GIVEN** no layout has the name `gone`, and the settings file of the device `laptop` holds `layout = "gone"`
- **WHEN** the user runs `mu device get laptop layout`
- **THEN** stdout is `default` and a line end, the exit status is 0, and stderr contains `gone`

#### Scenario: Bad settings
- **GIVEN** `clients/global.toml` holds `echo = "show"`, and the settings file of the device `laptop` holds `echo = "loud"`
- **WHEN** the user runs `mu device get laptop echo`
- **THEN** stdout is `show` and a line end, the exit status is 0, and stderr contains the path of the settings file of `laptop`

### Requirement: get says that a field has no value
IF no layer and no default gives the field a value that the server uses, THEN `get` SHALL print nothing to stdout, name the field on stderr and exit with status 1.

#### Scenario: A key with no binding
- **GIVEN** no layer and no default binds the key `ctrl+alt+y`
- **WHEN** the user runs `mu device get laptop keys.ctrl+alt+y` for the device `laptop`
- **THEN** stdout is empty, stderr contains `keys.ctrl+alt+y`, and the exit status is 1

#### Scenario: A world entry with a layout that does not exist
- **GIVEN** no layout has the name `gone`, and the settings file of the device `laptop` holds `"alpha/aria" = "gone"` in `[world-layouts]`
- **WHEN** the user runs `mu device get laptop world-layouts.alpha/aria`
- **THEN** stdout is empty, stderr contains `gone`, and the exit status is 1

### Requirement: get prints the source with --json
With `--json`, `get` SHALL print one object with the keys `field`, `value` and `source`. `value` SHALL be a JSON string, number, boolean or array. `source` SHALL be the path of the file of the layer from `clients/` on, or `default`.

#### Scenario: The source of a value
- **GIVEN** `clients/global.toml` holds `game-blink = true`, no layer sets `seen.idle-minutes`, and the device `laptop` has no settings
- **WHEN** the user runs `mu device get laptop game-blink --json` and `mu device get laptop seen.idle-minutes --json`
- **THEN** the first object holds `field` `game-blink`, `value` `true` and `source` `clients/global.toml`
- **AND** the second object holds `field` `seen.idle-minutes`, `value` `10` and `source` `default`

### Requirement: get takes the OS and the kind of the client
`get` SHALL take `--os` and `--kind`, with the values and the defaults of `mu config show`: the OS of the machine where the verb runs, and `tui`.

#### Scenario: Another OS
- **GIVEN** `clients/os/linux.toml` holds `echo = "hide"`, `clients/os/macos.toml` holds `echo = "show"`, and the device `laptop` has no settings
- **WHEN** the user runs `mu device get laptop echo --os linux` and `mu device get laptop echo --os macos`
- **THEN** the two outputs are `hide` and `show`, each with a line end

### Requirement: set writes one field and keeps the rest
`set` SHALL write the value of the field to the settings of the device or of the surface, and print `<name>: saved`. Each other field and each comment outside the value SHALL stay, also a comment on the line of the field. With no settings, the server SHALL make them. It SHALL then apply the settings as a reload does.

#### Scenario: Comments
- **GIVEN** the settings of the device `laptop` hold the lines `# my laptop`, `echo = "show" # loud enough` and `game-blink = true`
- **WHEN** the user runs `mu device set laptop echo hide`
- **THEN** stdout is `laptop: saved` and a line end, and the settings hold the lines `# my laptop`, `echo = "hide" # loud enough` and `game-blink = true`

#### Scenario: A client that runs
- **GIVEN** the host is the device `desk` with no settings, and `mu client` runs there and shows an echo line
- **WHEN** the user runs `mu device set desk echo hide`
- **THEN** the client hides the echo line with no restart

### Requirement: A value is a text with no quotes
`set` SHALL take a value as one argument with no TOML quotes. A boolean SHALL be `true` or `false`, and a number SHALL be a whole number. A list SHALL have a comma between its entries, and an empty argument SHALL be the empty list.

#### Scenario: Each kind of value
- **GIVEN** the device `laptop` has no settings
- **WHEN** the user sets `game-blink` to `true`, `seen.idle-minutes` to `15`, `statusline.left` to `world,state` and `statusline.right` to an empty argument, each with `mu device set laptop`
- **THEN** stdout of `mu config show --device laptop` holds `game-blink = true`, `seen.idle-minutes = 15`, `statusline.left = ["world", "state"]` and `statusline.right = []`

### Requirement: The settings verbs find a key by its meaning
One key can have two spellings, such as `alt+.` and `alt+period`. IF the settings bind the key with another spelling than the path, THEN `set` SHALL change that binding, and `unset` SHALL remove it. `get` SHALL find a binding by each spelling of its key.

#### Scenario: The other spelling
- **GIVEN** the settings of the device `laptop` hold `[keys]` with the one line `"alt+period" = "world-next"`
- **WHEN** the user runs `mu device set laptop keys.alt+. world-prev` and then `mu device get laptop keys.alt+.`
- **THEN** `[keys]` holds the one line `"alt+period" = "world-prev"`, and the output of `get` is `world-prev` and a line end

### Requirement: The settings verbs write only good settings
IF the value is bad for the field, the settings are a bad client layer before or after the change, or the value names a layout that does not exist, THEN the server SHALL write nothing. The verb SHALL name the reason on stderr and exit with status 1.

#### Scenario: A bad value
- **GIVEN** the settings of the device `laptop` hold `echo = "hide"`
- **WHEN** the user runs `mu device set laptop echo loud` and `mu device set laptop seen.idle-minutes soon`
- **THEN** each exit status is 1, the first stderr contains `echo` and the second `seen.idle-minutes`, and the settings still hold only `echo = "hide"`

#### Scenario: An unknown layout
- **GIVEN** no layout has the name `gone`, and the device `laptop` has no settings
- **WHEN** the user runs `mu device set laptop layout gone` and `mu device set laptop world-layouts.alpha/aria gone`
- **THEN** each exit status is 1, each stderr contains `gone`, and `laptop` still has no settings

#### Scenario: Settings that are already bad
- **GIVEN** the settings file of the device `laptop` holds `echo = "loud"`
- **WHEN** the user runs `mu device set laptop game-blink true` and `mu device unset laptop game-blink`
- **THEN** each exit status is 1, each stderr contains the path of that file, and the file still holds only `echo = "loud"`

### Requirement: set names each surface that keeps its own value
WHEN `mu device set` writes a field, it SHALL print the line `<surface> keeps its own <field>` for each surface of the device whose settings hold that field.

#### Scenario: A surface with its own value
- **GIVEN** the device `laptop` has the surfaces `chat` and `side`, and only the settings of `chat` hold `echo`
- **WHEN** the user runs `mu device set laptop echo hide` for the device `laptop` with no settings
- **THEN** stdout is the two lines `laptop: saved` and `chat keeps its own echo`

### Requirement: unset removes one field and keeps the rest
`unset` SHALL remove the field from the settings of the device or of the surface, and print `<name>: saved`. Each comment line outside the removed value, each table header and each other field SHALL stay. The value of an earlier layer, or else the default, SHALL then apply.

#### Scenario: The shared value applies again
- **GIVEN** `clients/global.toml` holds `echo = "show"`, and the settings of the device `laptop` hold the lines `# quiet`, `echo = "hide"` and `game-blink = true`
- **WHEN** the user runs `mu device unset laptop echo` and then `mu device get laptop echo`
- **THEN** the two outputs are `laptop: saved` and `show`, each with a line end, and the settings hold only `# quiet` and `game-blink = true`

#### Scenario: The last field of a table
- **GIVEN** the settings of the device `laptop` hold the lines `# my keys`, `[keys]`, `# next world` and `"ctrl+t" = "world-next"`
- **WHEN** the user runs `mu device unset laptop keys.ctrl+t`
- **THEN** the settings hold the lines `# my keys`, `[keys]` and `# next world`, and no binding

### Requirement: A change of nothing is no error
IF the settings already hold the value of `set`, or do not hold the field of `unset`, THEN the verb SHALL write nothing, print `<name>: not changed` and exit with status 0.

#### Scenario: The same change two times
- **GIVEN** the settings of the device `laptop` hold `echo = 'hide'` with single quotes
- **WHEN** the user runs `mu device set laptop echo hide`, and then `mu device unset laptop echo` two times
- **THEN** the three outputs are `laptop: not changed`, `laptop: saved` and `laptop: not changed`, each with a line end, and each exit status is 0

#### Scenario: No settings
- **GIVEN** the device `laptop` has no settings
- **WHEN** the user runs `mu device unset laptop echo`
- **THEN** stdout is `laptop: not changed` and a line end, the exit status is 0, and `laptop` still has no settings

### Requirement: Two changes at the same time both stay
The server SHALL apply each `set` and each `unset` to the settings as they are at the time of the write, so that no change removes another one.

#### Scenario: Two fields from two programs
- **GIVEN** the device `laptop` has no settings
- **WHEN** two programs set `echo` to `hide` and `game-blink` to `true` for `laptop` at the same time
- **THEN** both calls succeed, and the settings hold `echo = "hide"` and `game-blink = true`

### Requirement: The settings verbs need the scope owner
A caller on the Unix socket and a paired device with the scope `owner` SHALL be able to run the settings verbs. For a paired device with the scope `read` or `play`, the server SHALL refuse each of them with the code `permission_denied`.

#### Scenario: A device with the scope play
- **GIVEN** the device `laptop` is paired with the scope `play` and has no settings
- **WHEN** the user runs `mu device get laptop echo` and `mu device set laptop echo hide` on `laptop`
- **THEN** each exit status is 1, and `laptop` still has no settings

#### Scenario: A device with the scope owner
- **GIVEN** the device `tablet` is paired with the scope `owner`, and the host is the device `desk`
- **WHEN** the user runs `mu device set desk echo hide` on `tablet`
- **THEN** stdout is `desk: saved` and a line end, and `mu device get desk echo` on the host prints `hide`
