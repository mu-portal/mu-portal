# Spec Delta

## ADDED Requirements

### Requirement: The editor counts have a style
The theme SHALL have the part `editor-count`. The readout of an editor, with its two blank cells, SHALL have the style of the divider line under it, and each field of `editor-count` SHALL add to it. The built-in theme SHALL set no field of the part. The part SHALL have no leader.

#### Scenario: The color of the line
- **GIVEN** no layer holds `[theme]`, `COLORTERM` is `truecolor`, the layout `default` is in use, and the editor is empty
- **WHEN** the user types `one`
- **THEN** the cells of `3 chars` have the foreground color red 92, green 99 and blue 112, as each other cell of that line

#### Scenario: A layer styles the readout
- **GIVEN** `clients/global.toml` holds `[theme.editor-count]` with `fg = "green"`, and the layout `default` is in use
- **WHEN** the user types `one`
- **THEN** the cells of `3 chars` are green, and the first cell of that line is not green

### Requirement: The counts above the limit have a style
The theme SHALL have the part `editor-count-over`. A readout of a text with more than 1,048,576 bytes SHALL have, in place of the style of `editor-count`, the style of `notice-warning`, and each field of `editor-count-over` SHALL add to it. The built-in theme SHALL set no field of the part. The part SHALL have no leader.

#### Scenario: The warning color
- **GIVEN** no layer holds `[theme]`, `COLORTERM` is `truecolor`, the layout `default` is in use, and the editor is empty
- **WHEN** the user pastes 1,048,577 letters `a`
- **THEN** the cells of `over 1 MiB, not saved` have the foreground color red 229, green 192 and blue 123

#### Scenario: A layer styles the warning
- **GIVEN** `clients/global.toml` holds `[theme.editor-count-over]` with `fg = "magenta"` and `bold = true`, and the layout `default` is in use
- **WHEN** the user pastes 1,048,577 letters `a`
- **THEN** the cells of `over 1 MiB, not saved` are bold and magenta
