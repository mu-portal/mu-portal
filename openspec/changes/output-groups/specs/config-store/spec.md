# Spec Delta

## ADDED Requirements

### Requirement: The table of an output in the API carries its group
The table of an output that the API gives SHALL carry `group`, with the values none, stream and player. A change of a table SHALL carry `group` as an optional value: an absent value SHALL keep the field, none SHALL remove it, and stream or player SHALL set it. A group number that the server does not know SHALL read as no group in a table, and SHALL make the server refuse a change.

#### Scenario: The group in a list of layouts
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as pages right of main`, and `[outputs.pages]` with `group = "player"`, and a server serves that directory
- **WHEN** a client calls `ListLayouts`
- **THEN** the table `pages` of the layout `mine` has the group player

#### Scenario: An absent group in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `group = "stream"`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds the list `show` of `pages` and no group
- **THEN** the file holds `show = ["pages"]` and `group = "stream"`

#### Scenario: A group of none in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `group = "stream"`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds the group none
- **THEN** the file holds `show = ["chan-*"]` and no `group`

#### Scenario: An unknown group number in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `group = "stream"`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds the group number 9
- **THEN** the call fails with `InvalidArgument`, and the file holds the same bytes as before

### Requirement: The flag group of mu layout output-set takes the value of the command
The flag `--group` of `mu layout output-set` SHALL take the values of the argument `group` of `/output-set`: `stream`, `player` or `none`. IF the value is another text, THEN the verb SHALL exit with status 1, name `--group` and the value, and write nothing.

#### Scenario: A group from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as pages right of main`, and a server serves that directory
- **WHEN** the user runs `mu layout output-set mine pages --group player`
- **THEN** `mu layout plan-show mine` holds `group = "player"`

#### Scenario: A bad group from the command line
- **GIVEN** a layout file `mine` whose plan places `pages`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine pages --group world`
- **THEN** the exit status is 1, and stderr contains `--group` and `world`
- **AND** the file holds the same bytes as before

### Requirement: ListWorlds gives the page form of a world
`ListWorlds` SHALL give, for each world, its `names.reply` as `reply_form`. A world with an empty `names.reply` SHALL give an empty `reply_form`. A reply from a server that does not know the field SHALL read as an empty `reply_form`.

#### Scenario: The page form of a configured world
- **GIVEN** a server with the configured world `alpha/aria` of the type `tinymux`
- **WHEN** a client calls `ListWorlds`
- **THEN** the world `alpha/aria` has the reply form `page {names}={text}`

#### Scenario: A game with no page form
- **GIVEN** a server with the configured world `alpha/aria` whose game `alpha` extends `tinymux` and sets `names.reply = ""`
- **WHEN** a client calls `ListWorlds`
- **THEN** the world `alpha/aria` has an empty reply form
