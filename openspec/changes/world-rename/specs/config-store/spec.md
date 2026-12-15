## MODIFIED Requirements

### Requirement: Only a reload or a world write applies the worlds
A write through the API other than `AddWorld`, `RemoveWorld` and `RenameWorld`, such as a saved layout, SHALL NOT add, change or remove a world. `AddWorld` and `RemoveWorld` SHALL apply only the world that they name. `RenameWorld` SHALL apply only the world that it renames.

#### Scenario: A saved layout leaves the worlds
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and the user then added the good files of `beta/bryn`
- **WHEN** the user runs `mu layout use` with a built-in layout
- **THEN** an API call lists `alpha/aria` and not `beta/bryn`

#### Scenario: A world write leaves the other worlds
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and the user then removed the character file of `alpha/aria` by hand
- **WHEN** the user runs `mu world add beta/bryn` with `--host b.example.org --port 4000 --type tinymux`
- **THEN** an API call lists `alpha/aria` and `beta/bryn`

#### Scenario: A rename leaves the other worlds
- **GIVEN** a server serves `<dir>` with the disconnected world `alpha/aria`, and the user then added the good files of `gamma/gil`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** an API call lists `alpha/bryn`, and not `alpha/aria` and not `gamma/gil`
