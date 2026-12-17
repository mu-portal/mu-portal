# Spec Delta

## ADDED Requirements

### Requirement: Each layout has a version
The server SHALL give each layout file a version, which is a text. Two files with the same bytes SHALL have the same version, also after a restart of the server. Two files with other bytes SHALL have two versions. Each layout in a reply of `GetClientConfig`, `ListLayouts` and `EditLayout` SHALL have its version. The version of a built-in layout SHALL be empty, because it has no file.

#### Scenario: The version stays across a restart
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a client called `ListLayouts`
- **WHEN** the server starts again, and a client calls `ListLayouts`
- **THEN** the version of `mine` is the same in both replies, and it is not empty

#### Scenario: A changed file has another version
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a client called `ListLayouts`
- **WHEN** the user adds the comment `# mine` to the file and runs `mu config reload`, and a client calls `ListLayouts`
- **THEN** the version of `mine` differs between the two replies

#### Scenario: Each reply gives the same version
- **GIVEN** `clients/global.toml` holds `layout = "mine"` and `[world-layouts]` with `"alpha/aria" = "mine"`, and `mine` is a good layout file
- **WHEN** a client calls `GetClientConfig` and `ListLayouts`
- **THEN** the layout of the screen, the layout of the entry and the row `mine` of the list have the same version

#### Scenario: A built-in layout
- **WHEN** a client calls `GetClientConfig` and `ListLayouts` on a server with no layout file
- **THEN** each version of `default` is empty

#### Scenario: An edit gives the new version
- **GIVEN** `clients/layouts/mine.toml` is a good layout file
- **WHEN** a client calls `EditLayout` on `mine`, and then `ListLayouts`
- **THEN** the version in the reply of the edit is the version of `mine` in the list

### Requirement: A save names the version that it started from
`SaveLayout` SHALL take the version that the save started from, or no version for a new layout. The server SHALL compare it with the file, also if the server did not reload that file. IF the file has another version, or a file exists for a save with no version, or no file exists for a save with a version, THEN the call SHALL fail and write nothing. The error SHALL name the layout, and SHALL hold the version of a file that exists. The reply of a save SHALL hold the new version.

#### Scenario: Two saves in a row
- **GIVEN** a client called `SaveLayout` with the new name `mine`
- **WHEN** the client calls `SaveLayout` for `mine` with other lines and the version of the first reply
- **THEN** the call succeeds, and the file holds the lines of the second call

#### Scenario: A save from an older version
- **GIVEN** two clients have the same version of `mine`, and the first one saved `mine` with the line `tabs at top`
- **WHEN** the second client calls `SaveLayout` for `mine` with its version
- **THEN** the call fails, its error contains `mine`, and it holds the version that the first client got
- **AND** the file holds `tabs at top`

#### Scenario: A save over a hand edit
- **GIVEN** a client has the version of `mine`, and then the user adds a line to `clients/layouts/mine.toml` and runs no reload
- **WHEN** the client calls `SaveLayout` for `mine` with its version
- **THEN** the call fails, and the file holds the line of the user
- **AND** the next reply of `ListLayouts` holds that line too

#### Scenario: A new layout with a taken name
- **GIVEN** `clients/layouts/mine.toml` is a good layout file
- **WHEN** a client calls `SaveLayout` for `mine` with no version
- **THEN** the call fails, its error holds the version of the file, and the file is as before

#### Scenario: A taken name of a bad layout file
- **GIVEN** `clients/layouts/mine.toml` holds `place = `
- **WHEN** a client calls `SaveLayout` for `mine` with no version
- **THEN** the call fails, its error holds the version of the file, and the file still holds `place = `
- **AND** the same call with that version succeeds

#### Scenario: A save of a layout that is gone
- **GIVEN** a client has the version of `mine`, and then the user deletes `clients/layouts/mine.toml` and runs no reload
- **WHEN** the client calls `SaveLayout` for `mine` with its version
- **THEN** the call fails, its error contains `mine` and holds no version, and the file does not exist

#### Scenario: A refused save leaves the device file
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and no file `clients/devices/laptop.toml` exists
- **WHEN** a client calls `SaveLayout` for `mine` with no version and the device `laptop`
- **THEN** the call fails, and no file `clients/devices/laptop.toml` exists

#### Scenario: Two saves at the same time
- **GIVEN** two clients have the same version of `mine`
- **WHEN** both call `SaveLayout` for `mine` with that version and with two contents at the same time
- **THEN** one call succeeds, the other one fails, and the file holds the content of the call that succeeded

#### Scenario: A path that is no file
- **GIVEN** `clients/layouts/mine.toml` is a FIFO
- **WHEN** a client calls `SaveLayout` for `mine`
- **THEN** the call fails, and its error contains `clients/layouts/mine.toml` and `no regular file`

### Requirement: An edit starts from the file
`EditLayout` SHALL apply its change to the present content of the layout file, also if the server did not reload that file. IF the file is bad, THEN the call SHALL fail with the notice of the file, and SHALL write nothing. IF the file is gone, THEN the call SHALL fail with an error that names the layout.

#### Scenario: An edit keeps a hand edit
- **GIVEN** a server serves `mine` with the lines `output` and `editor below main`, and then the user adds the line `tabs at top` to the file and runs no reload
- **WHEN** the user runs `mu layout place mine "output as side right of main"`
- **THEN** the file holds `tabs at top` and `output as side right of main`

#### Scenario: An edit of a file that became bad
- **GIVEN** a server serves the good layout file `mine`, and then the user writes `place = ` to the file and runs no reload
- **WHEN** the user runs `mu layout place mine "tabs at top"`
- **THEN** the exit status is 1, and stderr contains `clients/layouts/mine.toml`
- **AND** the file still holds `place = `

#### Scenario: An edit of a file that is gone
- **GIVEN** a server serves the good layout file `mine`, and then the user deletes the file and runs no reload
- **WHEN** the user runs `mu layout place mine "tabs at top"`
- **THEN** the exit status is 1, stderr contains `mine`, and the file does not exist

#### Scenario: An edit of a new file
- **GIVEN** a server runs, and then the user writes the good layout file `mine` and runs no reload
- **WHEN** the user runs `mu layout place mine "tabs at top"`
- **THEN** the file holds its lines and `tabs at top`

### Requirement: An edit replaces another layout only on request
IF an edit of a built-in layout makes a layout whose name a layout file has, THEN `EditLayout` SHALL fail with an error that names that layout, and SHALL write nothing. WHERE the request says to replace it, the server SHALL write the new layout over that file. Each command of `mu layout` that changes a layout SHALL take the flag `--replace` for that. Without the flag, the error on stderr SHALL name the flag.

#### Scenario: The name is taken
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`
- **WHEN** the user runs `mu layout hide default tabs --device laptop`
- **THEN** the exit status is 1, and stderr contains `laptop` and `--replace`
- **AND** the file still holds its two lines, and no file `clients/devices/laptop.toml` exists

#### Scenario: A replace on request
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`
- **WHEN** the user runs `mu layout hide default tabs --device laptop --replace`
- **THEN** the file holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: The flag with a free name
- **GIVEN** a server serves `<dir>`, which holds no layout file
- **WHEN** the user runs `mu layout hide default tabs --device laptop --replace`
- **THEN** the exit status is 0, and `clients/layouts/laptop.toml` exists

#### Scenario: The flag with a player layout
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `tabs at top`
- **WHEN** the user runs `mu layout hide mine tabs --replace`
- **THEN** the file holds the lines `output` and `editor below main`, as without the flag

## MODIFIED Requirements

### Requirement: SaveLayout writes a layout file
The call `SaveLayout` SHALL take a name, the lines, quiet streams and tables of a layout, a version, and an optional device name. The server SHALL check the name and the layout with the rules of a layout file, and then the version. If each check passes, it SHALL write `clients/layouts/<name>.toml` as a whole, so that a reader never sees a part of it. It SHALL then read the directory again, as a reload does. A failed check SHALL be an error that names the reason, and SHALL write nothing.

#### Scenario: A save writes the file
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** a client calls `SaveLayout` with the name `mine` and the lines `output` and `editor below main`
- **THEN** `<dir>/clients/layouts/mine.toml` holds those two lines in `place`
- **AND** `mu layout list` names `mine`

#### Scenario: A save of a bad layout
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine` and the one line `output`
- **THEN** the call fails, and its error contains `editor`
- **AND** no file `<dir>/clients/layouts/mine.toml` exists

#### Scenario: A save with a built-in name
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `default` and the line `editor`
- **THEN** the call fails, and its error contains `default`

#### Scenario: A save with a bad name
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `../x` and the line `editor`
- **THEN** the call fails, and no file is written outside `<dir>/clients/layouts`

#### Scenario: A save with the name of two dots
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `..` and the lines `output` and `editor below main`
- **THEN** the call fails, and its error contains `..`
- **AND** `<dir>/clients` holds no file

#### Scenario: A save writes the tables
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine`, the lines `output` and `editor below main`, the quiet stream `sent` and a table of `main` with `omit` `pages`
- **THEN** `<dir>/clients/layouts/mine.toml` holds `quiet = ["sent"]` and `[outputs.main]` with `omit = ["pages"]`

### Requirement: EditLayout refuses what it cannot save
For a built-in layout, `EditLayout` SHALL need the device name, and SHALL save under that name if the name is free or if the request says to replace the layout that has it. A change that the layout rules refuse SHALL be an error with the reason, and SHALL write nothing.

#### Scenario: An edit of a built-in layout
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout hide default tabs --device laptop`
- **THEN** `<dir>/clients/layouts/laptop.toml` holds the lines `output`, `editor below main`, `statusline below editor` and `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: A bad edit
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout hide mine editor`
- **THEN** the exit status is 1, and stderr contains `editor`
- **AND** the file still holds two lines
