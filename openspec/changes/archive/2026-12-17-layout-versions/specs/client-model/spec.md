# Spec Delta

## ADDED Requirements

### Requirement: No configuration applies while a save runs
WHILE a save or a choice of a layout runs or waits, the core SHALL apply no configuration. It SHALL also apply no configuration that it asked for before the last of them began. WHEN the last one ends, the core SHALL ask for the configuration again. The core SHALL apply the first configuration after a save that the server took, also if it has the revision of the last one.

#### Scenario: The configuration of the first of two changes
- **GIVEN** the user made two changes of the layout `mine`, the server took the first save, and the second one runs
- **WHEN** the server announces the new configuration
- **THEN** the core asks for no configuration, and the layout on the screen holds both changes
- **AND** after the answer to the second save, the core asks for the configuration

#### Scenario: A configuration from before a save
- **GIVEN** the core asked for the configuration, and then the user changed the layout, and the server took the save
- **WHEN** the reply comes with the layout from before the change
- **THEN** the layout on the screen holds the change, and the core asks for the configuration again

#### Scenario: A configuration that fails while a save runs
- **GIVEN** the core asked for the configuration, and then a save began
- **WHEN** the call for the configuration fails
- **THEN** no notice comes, and the core asks for the configuration after the answer to the save

#### Scenario: Another device took the change back
- **GIVEN** the server took a save of the client, and then another device saved the content from before it
- **WHEN** the core gets the configuration, which has the revision of the last applied one
- **THEN** the layout on the screen is the one of the configuration

#### Scenario: The wait for a new try ends while a save runs
- **GIVEN** a call for the configuration failed, the core waits for a new try, and then a save began
- **WHEN** the wait ends
- **THEN** the core asks for no configuration before the answer to the save

#### Scenario: No save runs
- **GIVEN** no save and no choice of a layout runs or waits
- **WHEN** the server announces a new configuration
- **THEN** the core asks for it at once, and applies it
