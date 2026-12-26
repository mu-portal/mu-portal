## MODIFIED Requirements

### Requirement: The argument step asks for the argument
The argument step SHALL show in the same view. Its title SHALL be the name of the entry. Its filter row SHALL take the text of the argument. Its list SHALL hold the values of the argument now. These are the worlds in the order of the top row, the block names of the layout, or the layout names. A text argument SHALL have no list. The text SHALL filter the values as the filter does. `modal-close` SHALL leave the step and show the list again, with its filter and its selection.

#### Scenario: The title of the step
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, and the view is open in the palette layout
- **WHEN** the user selects the row of `world-connect` and presses Enter
- **THEN** the title of the modal is `world-connect`
- **AND** the list holds `alpha/aria` and `beta/bryn`

#### Scenario: Esc returns to the list
- **GIVEN** the view is open in the palette layout, the filter holds `conn`, and the user opened the argument step of `world-connect`
- **WHEN** the user presses Esc
- **THEN** the title of the modal is `Commands`
- **AND** the filter row holds `> conn`
- **AND** the row of `world-connect` is selected
