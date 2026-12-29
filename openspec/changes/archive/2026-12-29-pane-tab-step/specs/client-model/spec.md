# Spec Delta

## MODIFIED Requirements

### Requirement: A step of a tab needs the shown tab
IF the layout on the screen has another id than the client showed, or if another tab is in front of a pane than the client showed, THEN the entries `pane-tab-next` and `pane-tab-prev` and the command that shows a named tab SHALL change nothing, with no notice. In each other case they SHALL run, also if another world is the current world in the core than the client showed.

#### Scenario: The layout changed before a step
- **GIVEN** the client showed a layout with a pane of `group = "stream"` and two tabs beside `all`, and then a configuration gave another layout
- **WHEN** the client runs `pane-tab-next`, `pane-tab-prev`, or the command that shows a named tab of the first pane
- **THEN** no tab changes, and the listener gets no change from the command

#### Scenario: Two steps from one snapshot
- **GIVEN** the client showed a pane of `group = "stream"` with the tab `all` in front and two tabs beside it, and the client ran `pane-tab-next` and took no new snapshot
- **WHEN** the client runs `pane-tab-next` again with the same shown value
- **THEN** the first tab beside `all` stays in front

#### Scenario: The first list between a command and its Enter
- **GIVEN** no world is the current world yet, a pane with `worlds = ["*"]` and `group = "player"` shows the tabs `all` and `bryn:Bob` with `all` in front, and the user typed `/pane-tab-next`
- **WHEN** the first list of the worlds makes `alpha/aria` the current world, and the user presses Enter before the client takes that change
- **THEN** the tab `bryn:Bob` is in front, and the editor is empty

#### Scenario: A click on a tab after a change of the current world
- **GIVEN** the client showed a pane with `worlds = ["*"]` and the tab `bryn:Bob` while `alpha/aria` was the current world, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client runs the command that shows the tab `bryn:Bob`, with what it showed
- **THEN** the tab `bryn:Bob` is in front

#### Scenario: The pane of another world
- **GIVEN** the client showed the pane of `alpha/aria` of an output with `group = "stream"` and no `worlds`, the pane of `beta/bryn` of that output has a tab beside `all` too, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client runs `pane-tab-next`, `pane-tab-prev`, or the command that shows a named tab of the pane of `alpha/aria`, with what it showed
- **THEN** the tab `all` stays in front in the panes of both worlds, and the listener gets no change from the command

#### Scenario: Two steps of a named pane from one snapshot
- **GIVEN** the client showed two panes with a `group`, `chat` and `dm`, each with the tab `all` in front and two tabs beside it, and the client ran `pane-tab-next` for `dm` and took no new snapshot
- **WHEN** the client runs `pane-tab-next` for `dm` again with the same shown value
- **THEN** the first tab beside `all` stays in front in `dm`

## ADDED Requirements

### Requirement: A command says which pane has the scroll keys
With each command and each typed text, a client SHALL give the block in front of its pane that has the scroll keys, or none, beside the values of the requirement "A command says what the client showed". WHEN a tab step has no name, the core SHALL take that block, if it is in front of its pane and has a `group`. In each other case the core SHALL take the first pane whose block in front has a `group`, in the order of the lines of the plan.

#### Scenario: The shown pane has tabs
- **GIVEN** a core with the world `alpha/aria`, whose layout has the outputs `chat` and then `dm`, each with a `group` and one tab beside `all`
- **WHEN** the client runs `pane-tab-next` with no name, and gives `dm` as the block of the scroll keys
- **THEN** the tab beside `all` is in front in `dm`, and the tab `all` is in front in `chat`

#### Scenario: The shown pane has no tabs
- **GIVEN** the core of the scenario "The shown pane has tabs"
- **WHEN** the client runs `pane-tab-next` with no name, and gives `main`, which has no `group`, as the block of the scroll keys
- **THEN** the tab beside `all` is in front in `chat`, and the tab `all` is in front in `dm`

#### Scenario: The client gives no block
- **GIVEN** the core of the scenario "The shown pane has tabs"
- **WHEN** the client runs `pane-tab-prev` with no name, and gives no block of the scroll keys
- **THEN** the tab beside `all` is in front in `chat`, and the tab `all` is in front in `dm`
