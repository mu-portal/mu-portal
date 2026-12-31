# Spec Delta

## ADDED Requirements

### Requirement: The label of a bound editor has a style
The theme SHALL have the parts `editor-target` and `editor-target-open`. The label of a conversation SHALL have the style of the line with each field of `editor-target` added. The label of the tab `all` and of no target SHALL have the style of `notice-info` with each field of `editor-target-open` added. The built-in theme SHALL set no field of either part.

#### Scenario: The label of no target stands out
- **GIVEN** no layer holds `[theme]`, and an editor is bound to an output of pages whose tab `Bob` is in front
- **WHEN** the user clicks the tab `all`
- **THEN** the cells of the label have the colors of an info notice, and before the click they had the colors of the line

#### Scenario: A color for a conversation
- **GIVEN** `clients/global.toml` holds `[theme.editor-target]` with `fg = "green"`
- **WHEN** an editor bound to an output of pages shows `to Bob`
- **THEN** the cells of `to Bob` are green

### Requirement: The draft mark has a style
The theme SHALL have the part `tab-draft`. The draft mark SHALL have the style of the tab name with each field of `tab-draft` added. The built-in theme SHALL set no field of the part.

#### Scenario: A color for the mark
- **GIVEN** `clients/global.toml` holds `[theme.tab-draft]` with `fg = "magenta"`
- **WHEN** the title row holds `Bob~`
- **THEN** the cell of `~` is magenta, and the cells of `Bob` are not
