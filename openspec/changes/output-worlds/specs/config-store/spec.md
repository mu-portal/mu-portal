# Spec Delta

## MODIFIED Requirements

### Requirement: EditLayout changes one line of a layout
The call `EditLayout` SHALL take the name of a layout, one change, and an optional device name. A change SHALL be one of these: place, hide or size a block, insert, replace or delete a line, set a table, or set `quiet`. The server SHALL apply the change with the rules of the client commands of the same names, and save the result as `SaveLayout` does. The reply SHALL hold the new layout, and SHALL say whether mu wrote the whole plan again.

#### Scenario: An edit places a block
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout block-place mine "output as notices right of main, 30%"`
- **THEN** `mu layout plan-show mine` holds three lines, and the last is `3. output as notices right of main, 30%`

#### Scenario: An edit gives the same file as the command
- **GIVEN** two servers, each with the layout file `mine` of the lines `output`, `tabs above main` and `editor below main`
- **WHEN** a client of the first server runs the command `/block-hide tabs`, and the user runs `mu layout block-hide mine tabs` on the second server
- **THEN** the two files `clients/layouts/mine.toml` hold the same lines

#### Scenario: An insert from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout plan-insert mine 2 "output as notices right of main"`
- **THEN** `mu layout plan-show mine` holds `2. output as notices right of main` and `3. editor below main`

#### Scenario: A delete by id
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as side right of main`
- **WHEN** the user runs `mu layout plan-delete mine side`
- **THEN** `mu layout plan-show mine` holds two lines

#### Scenario: A table from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as comms right of main`, and a server serves that directory
- **WHEN** the user runs `mu layout output-set mine comms --show 'chan-*,pages' --omit chan-ooc --worlds all`
- **THEN** `mu layout plan-show mine` holds `show = ["chan-*", "pages"]`, `omit = ["chan-ooc"]` and `worlds = ["*"]`

#### Scenario: A field that the verb does not name stays
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --omit chan-ooc`
- **THEN** `mu layout plan-show mine` holds `show = ["chan-*"]` and `omit = ["chan-ooc"]`

#### Scenario: An empty value resets a field
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `omit = ["chan-ooc"]`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --show ''`
- **THEN** `mu layout plan-show mine` holds `omit = ["chan-ooc"]` and no `show`

#### Scenario: An output verb with no field
- **GIVEN** a server serves `<dir>` with the layout file `mine`
- **WHEN** the user runs `mu layout output-set mine main`
- **THEN** the exit status is not 0, and stderr contains `--show`

#### Scenario: The quiet streams from the command line
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a server serves that directory
- **WHEN** the user runs `mu layout quiet-set mine sent 'chan-*'`
- **THEN** `mu layout plan-show mine` holds `quiet = ["sent", "chan-*"]`

### Requirement: The verbs of mu layout and mu world take the names of the client commands
The verbs of `mu layout` and `mu world` that do the act of a client command SHALL take the name of that command, without the noun that the verb group names, as the table of the change lists. IF the user runs an old verb, such as `mu layout hide` or `mu world password`, THEN `mu` SHALL fail with a usage error.

#### Scenario: A new verb
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu layout plan-show --server unix://<dir>/s.sock bare`
- **THEN** stdout holds `1. output` and `2. editor below main`
- **AND** the exit status is 0

#### Scenario: An old verb of mu layout
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user runs `mu layout hide --server unix://<dir>/s.sock bare notes`
- **THEN** the exit status is 2, and stderr contains `hide`

#### Scenario: An old verb of mu world
- **WHEN** the user runs `mu world password alpha/aria`
- **THEN** the exit status is 2, and stderr contains `password`

#### Scenario: The current world in an output
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu layout output-set --server unix://<dir>/s.sock --worlds current bare main`
- **THEN** the exit status is 0
- **AND** `mu layout output-set --server unix://<dir>/s.sock --worlds focus bare main` exits with status 1, and stderr contains `focus`

## ADDED Requirements

### Requirement: The table of an output in the API carries its worlds
The table of an output that the API gives SHALL carry the list `worlds`, which is empty for an output that follows the current world. A change of a table SHALL carry `worlds` as an optional list: an absent list SHALL keep the field, an empty list SHALL remove it, and any other list SHALL replace it. The API SHALL hold no field `all_worlds`.

#### Scenario: The list in a list of layouts
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as comms right of main`, and `[outputs.comms]` with `worlds = ["alpha/*"]`, and a server serves that directory
- **WHEN** a client calls `ListLayouts`
- **THEN** the table `comms` of the layout `mine` has the worlds `alpha/*`

#### Scenario: An absent list in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `worlds = ["*"]`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds the list `show` of `pages` and no list of worlds
- **THEN** the file holds `show = ["pages"]` and `worlds = ["*"]`

#### Scenario: An empty list in a change
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `worlds = ["*"]`, and a server serves it
- **WHEN** a client calls `EditLayout` with a change of the table `comms` that holds an empty list of worlds
- **THEN** the file holds `show = ["chan-*"]` and no `worlds`

### Requirement: The flag worlds of mu layout output-set takes the value of the command
The flag `--worlds` of `mu layout output-set` SHALL take the values of the argument `worlds` of `/output-set`: a list of patterns, split by commas or spaces, `all` or `current`. IF a pattern is bad, THEN the verb SHALL exit with status 1, name the pattern and write nothing. IF the value is empty, THEN the verb SHALL exit with status 1, name `--worlds` and write nothing.

#### Scenario: A list of worlds from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as comms right of main`, and a server serves that directory
- **WHEN** the user runs `mu layout output-set mine comms --worlds 'alpha/*,beta/bryn'`
- **THEN** `mu layout plan-show mine` holds `worlds = ["alpha/*", "beta/bryn"]`

#### Scenario: The current world from the command line
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `worlds = ["*"]`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --worlds current`
- **THEN** `mu layout plan-show mine` holds `show = ["chan-*"]` and no `worlds`

#### Scenario: A bad world pattern from the command line
- **GIVEN** a layout file `mine` whose plan places `comms`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --worlds alpha`
- **THEN** the exit status is 1, and stderr contains `alpha`
- **AND** the file holds the same bytes as before

#### Scenario: An empty worlds flag
- **GIVEN** a layout file `mine` whose output `comms` has `worlds = ["*"]`, and a server serves it
- **WHEN** the user runs `mu layout output-set mine comms --worlds ''`
- **THEN** the exit status is 1, and stderr contains `--worlds`
- **AND** the file holds the same bytes as before
