# Spec Delta

## ADDED Requirements

### Requirement: A draft of a conversation goes only to that conversation
The list SHALL show the target of a draft of a bound editor on its row, as the label shows it. IF the user pulls such a draft into an editor whose target is not the same, THEN the client SHALL change no editor and give a warning that names the target.

#### Scenario: Pull a page into an ordinary editor
- **GIVEN** a free draft `secret` of the conversation with `Bob`, and the main editor, with no binding, has the input focus
- **WHEN** the user runs `draft-list`, selects `secret` and presses Enter
- **THEN** the main editor is empty, the list is still open, and a warning line holds `Bob`

#### Scenario: Pull a page into its conversation
- **GIVEN** a free draft `secret` of the conversation with `Bob`, and an editor bound to an output of pages with the tab `Bob` in front has the input focus
- **WHEN** the user runs `draft-list`, selects `secret` and presses Enter
- **THEN** that editor holds `secret`
