## ADDED Requirements

### Requirement: The API says name for a name that a person chose
The message `World` of the API SHALL hold the name of the world in the field `name`. The messages `OutputChange`, `SizeChange` and `DescribedBlock` SHALL each hold the name of their block in the field `name`. The message `DescribedBlock` SHALL hold the kind of the block in the field `kind`.

#### Scenario: The name of a world in the list of the worlds
- **GIVEN** a server with the one world `alpha/aria`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds one world, and its field `name` holds `alpha/aria`

#### Scenario: The name and the kind of a block of a layout
- **GIVEN** a server with the built-in layout `default`
- **WHEN** a client calls `DescribeLayout` with the name `default`, the width 80 and the height 24
- **THEN** one entry of the reply holds `main` in its field `name` and `output` in its field `kind`
