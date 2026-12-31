## MODIFIED Requirements

### Requirement: The theme table sets each field of a style
The table `[theme]` of a client layer SHALL hold one table for each part that it sets. The table of a part SHALL hold any of the fields `fg`, `bg`, `bold`, `dim`, `italic`, `underline`, `underline-color` and `reverse`. The table of `notice-info`, `notice-warning`, `notice-error` or `system` SHALL also hold the field `leader`. Each field SHALL merge as any other field of a client layer, so a later layer SHALL change only the fields that it names.

#### Scenario: A device changes one field
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"`, and `clients/devices/<id of laptop>.toml` holds `[theme.tab-focus]` with `bold = false`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "green"` with the source `clients/global.toml`
- **AND** stdout holds `theme.tab-focus.bold = false` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: The client draws the merged style
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"` and `underline = true`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` on the device `laptop`
- **THEN** the cells of `[alpha/aria]` are bold and underlined, with the foreground color green
