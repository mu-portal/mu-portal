# Spec Delta

## MODIFIED Requirements

### Requirement: The detail area shows the selected entry
The entry view SHALL have a detail area at its bottom, inside the frame. The area SHALL hold a rule in the style of `modal-frame`, then two rows. The rows SHALL hold the keys of the selected entry in the style of `modal-key`, or `no key` for an entry with no key. Then they SHALL hold ` · ` and the full description of the entry, wrapped.

#### Scenario: The detail of the selected entry
- **GIVEN** the client runs with the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+Shift+P and types `client-quit`
- **THEN** the detail area starts with `ctrl+c, ctrl+d · leave the client`
- **AND** it ends with `a text is lost`

#### Scenario: An entry with no key
- **GIVEN** the client runs with the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+Shift+P and types `layout-use`
- **THEN** the detail area starts with `no key · set the layout of this surface`
