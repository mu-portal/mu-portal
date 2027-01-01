# data-migration Specification

## Purpose

Defines `mu migrate`, the verb that runs the pending migrations of the stored data, and the migration of a configuration file: how an old form is found, the copy of the old file, the undo of a failed run and the restore.

## Requirements

### Requirement: mu migrate lists and writes nothing
WHERE the user gives no `--apply`, `mu migrate` SHALL print one line for each pending migration, with the file and the migration, and then a line that holds `nothing written` and `mu migrate --apply`. It SHALL write no file. Its exit status SHALL be 0, also with a pending migration.

#### Scenario: A pending journal migration
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stdout holds a line with `<dir>/j.db`, `format 1` and `format 5`, and a line with `nothing written` and `mu migrate --apply`
- **AND** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-1` exists

#### Scenario: Nothing pending
- **GIVEN** `<dir>/j.db` is a journal file of the format 5, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stdout holds `nothing to migrate`, and the exit status is 0

### Requirement: mu migrate --apply runs each pending migration
WHERE the user gives `--apply`, `mu migrate` SHALL run each pending migration of the journal and of the configuration files, and print one line for each migration that ran. The exit status SHALL be 0 for a run where each pending migration ran, and 1 for a run where one failed or was refused.

#### Scenario: A journal of the format 1
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with events 1 to 5, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --apply --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` has the format 5, `<dir>/j.db.format-1` has the format 1, and a server on `<dir>/j.db` gives events 1 to 5

#### Scenario: A journal that does not check
- **GIVEN** a journal file `<dir>/j.db` of the format 1 with events 1 to 5, and a test changed the text of event 3
- **WHEN** the user runs `mu migrate --apply --journal-file <dir>/j.db` with no server
- **THEN** the exit status is 1, and stderr holds `<dir>/j.db` and `event 3`
- **AND** `<dir>/j.db` holds the same bytes as before the run

### Requirement: mu migrate starts no server and uses the files of a running server
`mu migrate` SHALL NOT start a server. WHEN a server answers, it SHALL use the directory and the journal of that server, and SHALL ignore the variables of the paths. WHERE no server answers, it SHALL choose the paths as `mu server` does. IF a flag on the command line names another path than the server uses, after each link is resolved, THEN it SHALL exit with status 2 and name both.

#### Scenario: No server is started
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --apply --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** no file `<dir>/s.sock` exists after the run

#### Scenario: A flag that names another journal
- **GIVEN** a server serves `<dir>/s.sock` with the journal file `<dir>/j.db`
- **WHEN** the user runs `mu migrate --server unix://<dir>/s.sock --journal-file <dir>/other.db`
- **THEN** the exit status is 2, and stderr holds `<dir>/j.db` and `<dir>/other.db`

### Requirement: The journal of a running server needs no migration by the verb
WHILE a process holds the lock of the journal file, `mu migrate --apply` SHALL NOT change that file. IF that file has an older format, THEN the verb SHALL exit with status 1 and name the file and its lock.

#### Scenario: A held journal of an older format
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and a test holds the lock `<dir>/j.db.lock`
- **WHEN** the user runs `mu migrate --apply --journal-file <dir>/j.db` with no server
- **THEN** the exit status is 1, and stderr holds `<dir>/j.db`
- **AND** `<dir>/j.db` holds the same bytes as before the run

### Requirement: A step of the configuration finds an old form by the content of a file
Each migration of a configuration file SHALL be a named step in one ordered list. A step SHALL name the kind of file that it reads, and SHALL find an old form by the content of the file, with no version key. A file that a step does not match SHALL stay as it is. The steps SHALL run in the order of the list.

#### Scenario: A file in an old form
- **GIVEN** the list of steps holds the step `echo-mode`, which writes `echo` in place of `echo_mode` in a client layer
- **AND** `<dir>/clients/global.toml` holds `echo_mode = "hide"`, and `<dir>/clients/devices/<id of laptop>.toml` holds `echo = "show"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `clients/global.toml` holds `echo = "hide"` and no `echo_mode`
- **AND** `clients/devices/<id of laptop>.toml` holds the same bytes as before

#### Scenario: Two steps on one file
- **GIVEN** the list holds the step `echo-mode` and then the step `echo-show`, which writes `"show"` in place of the value `"visible"` of `echo`
- **AND** `<dir>/clients/global.toml` holds `echo_mode = "visible"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `clients/global.toml` holds `echo = "show"`
- **AND** `clients/global.toml.before-echo-mode` and `clients/global.toml.before-echo-show` exist

#### Scenario: A file of another kind
- **GIVEN** the list of steps holds the step `echo-mode`, which reads client layers, and `<dir>/server.toml` holds `echo_mode = "hide"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `server.toml` holds the same bytes as before, and no file `server.toml.before-echo-mode` exists

### Requirement: A step keeps the comments and the layout of a file
A step SHALL change only the text of the form that it moves. Each comment, each blank line and the order of the other keys SHALL stay.

#### Scenario: A comment stays
- **GIVEN** the list of steps holds the step `echo-mode`
- **AND** `<dir>/clients/global.toml` holds the line `# my echo`, the line `echo_mode = "hide"  # quiet` and then `[keys]` with `"alt+n" = "focus-next"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the file holds `# my echo`, `echo = "hide"  # quiet` and `[keys]` with `"alt+n" = "focus-next"`, in this order

### Requirement: A migration of a file keeps a copy of the old file
Before a step writes a file, the migration SHALL write the old bytes to `<file>.before-<step>` beside it, with the mode of the file. The server SHALL count no such copy as a file of the configuration.

#### Scenario: The copy of a migrated file
- **GIVEN** the list of steps holds the step `echo-mode`, and `<dir>/clients/global.toml` holds `echo_mode = "hide"` with the mode 0640
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `<dir>/clients/global.toml.before-echo-mode` holds `echo_mode = "hide"` and has the mode 0640

#### Scenario: A reload after a migration
- **GIVEN** a migration left `<dir>/clients/global.toml.before-echo-mode` and `<dir>/characters/alpha/aria.toml.before-port-name`
- **WHEN** a server serves `<dir>` and the user runs `mu config reload`
- **THEN** stderr holds neither copy, and the exit status is 0

### Requirement: A migration never replaces a copy
IF `<file>.before-<step>` exists and its bytes differ from the file, THEN the migration SHALL change no file, name the copy, and fail. IF its bytes are equal, THEN the migration SHALL go on with that copy.

#### Scenario: A copy of other bytes
- **GIVEN** the list of steps holds the step `echo-mode`, `<dir>/clients/global.toml` holds `echo_mode = "hide"`, and `<dir>/clients/global.toml.before-echo-mode` holds `keep`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the run fails, and its error holds `clients/global.toml.before-echo-mode`
- **AND** both files hold what they held before the run

### Requirement: A migration checks each new file before it writes it
The migration SHALL check the new text of each file with the check of a load. IF the new text does not load, THEN the run SHALL fail at that file.

#### Scenario: A step that gives a bad file
- **GIVEN** the list of steps holds a step `bad-echo` that writes `echo = "loud"` in place of `echo_mode = "hide"`
- **AND** `<dir>/clients/global.toml` holds `echo_mode = "hide"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the run fails, its error holds `clients/global.toml` and `echo`
- **AND** the file holds `echo_mode = "hide"`, and no copy `clients/global.toml.before-bad-echo` exists

### Requirement: A failed run puts back each file that it changed
A migration of the configuration SHALL take the files in the order of their paths. IF it fails at a file, THEN it SHALL put back each file that the run changed, in the reverse order, and remove each copy that the run made. A copy that existed before the run SHALL stay. The directory SHALL then hold the bytes that it held before the run. The error SHALL name the file where the run failed.

#### Scenario: A failure at the second file
- **GIVEN** the list of steps holds the step `echo-mode`, `<dir>/clients/devices/<id of laptop>.toml` holds `echo_mode = "show"`, and `<dir>/clients/global.toml` holds `echo_mode = "hide"`
- **AND** the directory `<dir>/clients` has the mode 0500, so no new file can go into it, and the test runs as a user that is not root
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the run fails, and its error holds `clients/global.toml`
- **AND** `clients/devices/<id of laptop>.toml` holds `echo_mode = "show"`, and no file `clients/devices/<id of laptop>.toml.before-echo-mode` exists

#### Scenario: A failed run keeps an earlier copy
- **GIVEN** the files and the mode of the scenario before, and `<dir>/clients/devices/<id of laptop>.toml.before-echo-mode` already holds `echo_mode = "show"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the run fails
- **AND** `clients/devices/<id of laptop>.toml.before-echo-mode` exists and holds `echo_mode = "show"`

### Requirement: A migration writes a file only if nobody changed it
The migration SHALL compare the bytes of each file directly before it writes it with the bytes that the step read. IF they differ, THEN the run SHALL fail at that file.

#### Scenario: A hand edit during a run
- **GIVEN** the list of steps holds a step `edit-during` that, while it runs, writes `echo_mode = "show"` to the file that it reads, and gives `echo = "hide"`
- **AND** `<dir>/clients/global.toml` holds `echo_mode = "hide"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the run fails, and the file holds `echo_mode = "show"`

### Requirement: mu migrate --restore puts back a migrated file
WHERE the user gives `--restore`, `mu migrate` SHALL list each file that has a copy `<file>.before-<step>` and that it can put back, and write nothing. WHERE the user also gives `--apply`, it SHALL put back each such file from its copies, from the last step of the list to the first. IF a file no longer holds what the step wrote from its copy, THEN the verb SHALL leave it, name it, and exit with status 1. With no copy, it SHALL print `nothing to restore`.

#### Scenario: A restore after a migration
- **GIVEN** the list of steps holds the step `echo-mode`, and a migration changed `<dir>/clients/global.toml` from `echo_mode = "hide"` to `echo = "hide"`
- **WHEN** the restore runs on `<dir>` with the apply
- **THEN** the file holds `echo_mode = "hide"`, and the restore lists `clients/global.toml`

#### Scenario: A restore with no apply
- **GIVEN** the same migrated file
- **WHEN** the restore runs on `<dir>` with no apply
- **THEN** the restore lists `clients/global.toml`, and the file holds `echo = "hide"`

#### Scenario: A file edited after the migration
- **GIVEN** the same migrated file, and the user then changed it to `echo = "show"`
- **WHEN** the restore runs on `<dir>` with the apply
- **THEN** the restore refuses `clients/global.toml`, and the file holds `echo = "show"`

#### Scenario: The verb with nothing to restore
- **GIVEN** `<dir>` holds `clients/global.toml` and no copy, and nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --restore --apply --server unix://<dir>/s.sock --config <dir>`
- **THEN** stdout holds `nothing to restore`, and the exit status is 0

### Requirement: A running server runs the migration of its configuration
WHEN a server answers, `mu migrate --apply` SHALL ask that server through the API, and the server SHALL run the migration of its configuration directory and then reload it. WHERE no server answers, the verb SHALL run the same migration in its own process.

#### Scenario: A migration through the server
- **GIVEN** a server serves `<dir>` with the list of steps that holds `echo-mode`, and `<dir>/clients/global.toml` holds `echo_mode = "hide"`
- **WHEN** a client calls the migration with the apply
- **THEN** the reply lists `clients/global.toml` and `echo-mode`
- **AND** a later `GetClientConfig` gives `echo = "hide"` with the source `clients/global.toml`

#### Scenario: A server with nothing to migrate
- **GIVEN** a server serves `<dir>`, and no file matches a step
- **WHEN** a client calls the migration with the apply
- **THEN** the reply lists no file, and no file of `<dir>` changed

#### Scenario: A restore through the server
- **GIVEN** a server serves `<dir>` with the list of steps that holds `echo-mode`, and a call of the migration changed `<dir>/clients/global.toml` from `echo_mode = "hide"` to `echo = "hide"`
- **WHEN** a client calls the migration with the restore
- **THEN** the reply lists `clients/global.toml`, and the file holds `echo_mode = "hide"`
- **AND** a later `GetClientConfig` gives a notice of `clients/global.toml` that holds `echo-mode`

### Requirement: The release list of steps
The build SHALL ship the list of configuration steps that the project released. A step that a release shipped SHALL keep its name, and two steps SHALL NOT share a name.

#### Scenario: The names of the steps
- **WHEN** a test reads the list of steps of the build
- **THEN** no two steps have the same name, and each name is lower case with letters, digits and `-`

#### Scenario: A bad list of names
- **WHEN** the check of the names reads the names `echo`, `echo`, `Echo` and an empty name
- **THEN** it refuses the second `echo`, `Echo` and the empty name

### Requirement: The step output-worlds moves all_worlds to worlds
The list of configuration steps SHALL hold the step `output-worlds`, after the step `command-names`. It SHALL read layout files, and find a file with a table of `outputs` whose `all_worlds` is a boolean. In each such table, it SHALL write `worlds = ["*"]` in place of `all_worlds = true`, and drop `all_worlds = false`. It SHALL drop `all_worlds` from the table `main`, and keep a `worlds` that a table already has.

#### Scenario: Every world becomes a list
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `show = ["chat"]` and `all_worlds = true`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `chat` holds `show = ["chat"]` and `worlds = ["*"]`, and no `all_worlds`
- **AND** the layout `mine` loads

#### Scenario: The current world loses the line
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `show = ["chat"]` and `all_worlds = false`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `chat` holds `show = ["chat"]`, and neither `all_worlds` nor `worlds`

#### Scenario: A comment stays beside the new key
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the line `# chat of all games` above `[outputs.chat]`, and the line `all_worlds = true  # everywhere`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the file holds `# chat of all games` and `worlds = ["*"]  # everywhere`

#### Scenario: The table main
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, `[outputs.main]` with `all_worlds = false`, and `[outputs.chat]` with `all_worlds = true`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `main` holds no `all_worlds` and no `worlds`, and the table `chat` holds `worlds = ["*"]`

#### Scenario: The table main with every world
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and `[outputs.main]` with `all_worlds = true`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `main` holds no `all_worlds` and no `worlds`
- **AND** mu takes the layout `mine`

#### Scenario: An inline table of outputs
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, and an `[outputs]` table with `chat = { show = ["chat"], all_worlds = true }`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the inline table `chat` holds `show = ["chat"]` and `worlds = ["*"]`, and no `all_worlds`
- **AND** mu takes the layout `mine`

#### Scenario: A table with both keys
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds `[outputs.chat]` with `all_worlds = true` and `worlds = ["alpha/*"]`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `chat` holds `worlds = ["alpha/*"]` and no `all_worlds`

#### Scenario: A value that is no boolean
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds `[outputs.chat]` with `all_worlds = "yes"`
- **WHEN** the migration of the configuration runs on `<dir>` with no apply
- **THEN** the plan does not name `clients/layouts/mine.toml`

#### Scenario: A client layer with the key
- **GIVEN** `<dir>/clients/global.toml` holds a table `[outputs.chat]` with `all_worlds = true`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `clients/global.toml` holds the same bytes as before, and no file `clients/global.toml.before-output-worlds` exists

### Requirement: The built binary migrates an old layout file
WHEN the user runs `mu migrate` on a configuration directory with a layout file that holds `all_worlds`, the binary SHALL list the file and the step `output-worlds`, and write nothing. With `--apply`, it SHALL write the new file and the copy `<file>.before-output-worlds`. With `--restore --apply`, it SHALL put the old bytes back. `mu doctor` SHALL report the old form before the run and no problem of the file after it.

#### Scenario: The plan of the step
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `all_worlds = true`, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --server unix://<dir>/s.sock` with the configuration directory `<dir>`
- **THEN** stdout holds a line with `clients/layouts/mine.toml` and `output-worlds`, and a line with `nothing written` and `mu migrate --apply`
- **AND** the file holds the same bytes as before

#### Scenario: The apply of the step
- **GIVEN** the directory of the scenario "The plan of the step"
- **WHEN** the user runs `mu migrate --apply --server unix://<dir>/s.sock` with the configuration directory `<dir>`
- **THEN** the exit status is 0, and `clients/layouts/mine.toml` holds `worlds = ["*"]` and no `all_worlds`
- **AND** `clients/layouts/mine.toml.before-output-worlds` holds the old bytes

#### Scenario: The restore of the step
- **GIVEN** the directory after the scenario "The apply of the step"
- **WHEN** the user runs `mu migrate --restore --apply --server unix://<dir>/s.sock` with the configuration directory `<dir>`
- **THEN** the exit status is 0, and `clients/layouts/mine.toml` holds the old bytes

#### Scenario: mu doctor before and after the step
- **GIVEN** the directory of the scenario "The plan of the step"
- **WHEN** the user runs `mu doctor` with the configuration directory `<dir>`
- **THEN** a line holds `configuration`, `problem`, `clients/layouts/mine.toml`, `output-worlds` and `mu migrate --apply`
- **WHEN** the user runs `mu migrate --apply` and then `mu doctor` with the same directory
- **THEN** no line holds `clients/layouts/mine.toml`
