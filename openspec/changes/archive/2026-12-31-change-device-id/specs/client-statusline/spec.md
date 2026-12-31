## MODIFIED Requirements

### Requirement: A list of segments replaces the earlier list
A layer that sets `left` or `right` SHALL replace the whole list of an earlier layer. A layer that sets one list SHALL keep the other list of the earlier layer.

#### Scenario: A device sets the left list
- **GIVEN** `clients/global.toml` holds `[statusline]` with `left = ["world", "state"]` and `right = ["typed"]`
- **AND** `clients/devices/<id of laptop>.toml` holds `[statusline]` with `left = ["idle"]`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `left = ["idle"]` with the source `clients/devices/<id of laptop>.toml`
- **AND** stdout holds `right = ["typed"]` with the source `clients/global.toml`
