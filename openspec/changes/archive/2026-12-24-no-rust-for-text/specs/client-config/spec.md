# Spec Delta

## ADDED Requirements

### Requirement: One file holds the default keys
The client SHALL take each default key, key sequence and wheel step of each key context from one TOML file of the source, in the order of that file. The file SHALL have the form of the table `[keys]` of a client layer, and SHALL follow the same rules.

#### Scenario: The client binds what the file holds
- **WHEN** the client makes the default keymap of a key context
- **THEN** the keymap binds each key of the table of that context to its entry, in the order of the file, and no other key

#### Scenario: The first key of an entry
- **GIVEN** the file binds `enter` and then `ctrl+m` to `editor-send`
- **WHEN** the client lists the default keys of `editor-send`
- **THEN** the list is `enter` and then `ctrl+m`

#### Scenario: The file follows the rules of a layer
- **WHEN** the check of a client layer reads each table of the file
- **THEN** it accepts each key and each entry
- **AND** the file binds no key to `none`, and it holds no other table

#### Scenario: A file that breaks a rule
- **GIVEN** a text that binds a key to `none`, holds a table `[keys.other]`, holds a key beside `[keys]` or has no table `[keys]`
- **WHEN** the reader of the default keys reads it
- **THEN** it refuses the text and names what is wrong

### Requirement: The documentation check compares the tables of the default keys
The repository SHALL provide a command that writes one table of default keys for each key context into the client guide, from the file of the default keys. IF a table of the guide differs from the file, THEN `docs:check` SHALL fail, and SHALL name the table and the command. The check SHALL need no Rust.

#### Scenario: A guide that is current
- **GIVEN** a guide whose tables the command wrote
- **WHEN** the check compares it with the same file of the default keys
- **THEN** the check passes, and a second run of the command changes nothing

#### Scenario: A key that the guide does not have
- **GIVEN** a file of the default keys with one key more than the guide
- **WHEN** the check compares the two
- **THEN** it fails, and names the table of the key context and the command

#### Scenario: A row that somebody wrote by hand
- **GIVEN** a guide with one row more than the file of the default keys
- **WHEN** the check compares the two
- **THEN** it fails, and names the table of the key context

#### Scenario: Text around a table
- **WHEN** the command writes the tables
- **THEN** each other line of the guide is unchanged

#### Scenario: A guide with no place for a table
- **GIVEN** a guide that has no place, or two places, for the table of a key context, or a place that does not end before the next one starts
- **WHEN** the command or the check runs
- **THEN** it fails, names the key context and changes no file

#### Scenario: A table that is no key context
- **GIVEN** a file of the default keys with a table `[keys.other]`
- **WHEN** the command or the check runs
- **THEN** it fails and names the table

#### Scenario: A key with a mark of Markdown
- **GIVEN** a file of the default keys that binds the key `|`
- **WHEN** the command writes the tables
- **THEN** the row still has two cells, and the first one shows `|`

## REMOVED Requirements

### Requirement: The guide lists the default keys of each context
**Reason**: The requirement is about the content of a page, and its test read the page in the Rust check.
**Migration**: The requirement "The documentation check compares the tables of the default keys" keeps the tables complete, with no Rust.
