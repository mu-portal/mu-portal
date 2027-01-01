# Spec Delta

## ADDED Requirements

### Requirement: The editor-set command sets the target of an editor
`/editor-set <editor> to <output>` SHALL bind the editor to the output, and `to none` SHALL remove the binding, show the result at once and save it as `/block-place` does. IF the editor is not on the screen, or the output is not on the screen with `group = "player"`, THEN the command SHALL change nothing and give a warning that names it.

#### Scenario: Bind an editor
- **GIVEN** the layout in use holds the lines `output`, `output as pages right of main` and `editor as reply below pages`, and `[outputs.pages]` sets `group = "player"`
- **WHEN** the user runs `/editor-set reply to pages`
- **THEN** the saved layout holds `[editors.reply]` with `to = "pages"`

#### Scenario: An output with no group of pages
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, and `main` has no `group`
- **WHEN** the user runs `/editor-set editor to main`
- **THEN** the layout does not change, and a warning line names `main`

### Requirement: A rename keeps a binding
WHEN an output is renamed, the client SHALL change each `to` of the layout that names it. WHEN an editor is renamed, the client SHALL move its table to the new name.

#### Scenario: Rename the output of a binding
- **GIVEN** the layout in use binds the editor `reply` to the output `pages`
- **WHEN** the user runs `/block-rename pages talk`
- **THEN** the saved layout holds `[editors.reply]` with `to = "talk"`

#### Scenario: Rename a bound editor
- **GIVEN** the layout in use binds the editor `reply` to the output `pages`
- **WHEN** the user runs `/block-rename reply answer`
- **THEN** the saved layout holds `[editors.answer]` with `to = "pages"` and no `[editors.reply]`
