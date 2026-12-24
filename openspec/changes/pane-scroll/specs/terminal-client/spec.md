# Spec Delta

## ADDED Requirements

### Requirement: The wheel scrolls the pane under the pointer
WHEN a step of the mouse wheel runs a scroll entry over a cell of an output pane, its title row included, the client SHALL scroll that pane. In a stack, that is the block in front, and in a block with tabs, the tab in front. Over each other cell, the client SHALL scroll the default pane of the scroll keys. The scroll entries are `scroll-up`, `scroll-down`, `scroll-page-up`, `scroll-page-down`, `scroll-top` and `scroll-bottom`. The step SHALL NOT change which pane has the scroll keys.

#### Scenario: The wheel over another pane
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm below chat`, with `[outputs.chat]` `show = ["main"]` and `[outputs.dm]` `show = ["main"]`
- **AND** the client shows `alpha/aria`, and the world has more lines than each pane shows
- **WHEN** the user turns the wheel up one step over the pane of `dm`
- **THEN** the pane of `dm` shows the rows 3 rows older
- **AND** the panes of `main` and `chat` show the newest line on their last row

#### Scenario: The wheel over a title row
- **GIVEN** the layout of the scenario "The wheel over another pane"
- **WHEN** the user turns the wheel up one step over the title row of `dm`
- **THEN** the pane of `dm` shows the rows 3 rows older

#### Scenario: The wheel over a stack
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm with chat`, each output shows the stream `main`, the world has more lines than each pane shows, and `dm` is in front of the stack
- **WHEN** the user turns the wheel up one step over the stack, and then brings `chat` to the front
- **THEN** the pane of `dm` showed the rows 3 rows older, and the pane of `chat` shows the newest line on its last row

#### Scenario: The wheel over a pane with tabs
- **GIVEN** the output `dm` has a group and shows the tab `all`, and that tab has more lines than the pane shows
- **WHEN** the user turns the wheel up one step over the pane of `dm`
- **THEN** the pane of `dm` shows the rows of the tab `all` 3 rows older

#### Scenario: The wheel over the editor
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `dm` has the scroll keys
- **WHEN** the user turns the wheel up one step over the editor
- **THEN** the pane of `main` shows the rows 3 rows older, and the pane of `dm` shows the newest line on its last row

#### Scenario: The wheel over an output with no line
- **GIVEN** the layout of the scenario "The wheel over another pane", with `[outputs.dm]` `show = ["pages"]`, and the world sent no page
- **WHEN** the user turns the wheel up one step over the pane of `dm`
- **THEN** the panes of `main` and `chat` show the newest line on their last row

#### Scenario: Another scroll entry on the wheel
- **GIVEN** `clients/global.toml` holds `[keys]` with `"wheel-up" = "scroll-top"`, and the layout of the scenario "The wheel over another pane"
- **WHEN** the user turns the wheel up one step over the pane of `dm`
- **THEN** the pane of `dm` shows its oldest line on its first row, and the pane of `main` shows the newest line on its last row

#### Scenario: Another entry on the wheel
- **GIVEN** `clients/global.toml` holds `[keys]` with `"wheel-down" = "world-next"`, the layout of the scenario "The wheel over another pane" and the line `tabs above main`, and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user turns the wheel down one step over the pane of `dm`
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: The wheel keeps the pane of the scroll keys
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of the world has the scroll keys
- **WHEN** the user turns the wheel up one step over the pane of `dm`, and presses PageUp
- **THEN** the pane of `main` shows older lines, and the pane of `dm` does not move again

### Requirement: One output pane has the scroll keys
Each scroll entry that a key, a key sequence, a typed command or the list of commands runs SHALL scroll the pane that has the scroll keys. IF that pane has no line yet, THEN the entry SHALL scroll no pane.

#### Scenario: The scroll keys move the chosen pane
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `chat` has the scroll keys
- **WHEN** the user presses PageUp
- **THEN** the pane of `chat` shows older lines, and the panes of `main` and `dm` show the newest line on their last row

#### Scenario: A typed scroll command moves the chosen pane
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `chat` has the scroll keys
- **WHEN** the user types `/scroll-top` and presses Enter
- **THEN** the pane of `chat` shows its oldest line on its first row

#### Scenario: The chosen pane has no line
- **GIVEN** the layout of the scenario "The wheel over an output with no line", and the pane of `dm` has the scroll keys
- **WHEN** the user presses PageUp
- **THEN** the panes of `main` and `chat` show the newest line on their last row

### Requirement: The default pane of the scroll keys
The default pane of the scroll keys SHALL be the pane on the screen that holds the output of the pane of the current world, which the requirement "The pane of a world" of the capability client-layout gives. That SHALL also hold when another output is in front of its stack, and the output in front then scrolls. IF the screen has no room for that pane, THEN the default pane SHALL be the first output pane on the screen.

#### Scenario: Another output in front of main
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as chat with main`, each output shows the stream `main`, the world has more lines than the pane shows, and `chat` is in front of the stack
- **WHEN** the user presses PageUp, and then brings `main` to the front
- **THEN** the pane of `chat` showed older lines, and the pane of `main` shows the newest line on its last row

#### Scenario: The screen has no room for main
- **GIVEN** the layout in use has the output `chat` and, after it, the output `main`, each output shows the stream `main`, the world has more lines than the pane of `chat` shows, and the screen has room for the pane of `chat` only
- **WHEN** the user presses PageUp
- **THEN** the pane of `chat` shows older lines

### Requirement: The entry scroll-next gives the scroll keys to the next output pane
WHEN the user runs `scroll-next`, with the default key Alt+S, the client SHALL give the scroll keys to the output pane after the one that has them, in the order of the screen, and after the last one to the first. The order of the screen takes the parts of each split from left to right or from top to bottom. A stack SHALL count as one pane. IF the screen has one output pane, THEN the entry SHALL change nothing, and the choice of a block that the screen does not show SHALL stay.

#### Scenario: The next output pane
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of the world has the scroll keys
- **WHEN** the user presses Alt+S
- **THEN** the pane of `chat` has the scroll keys

#### Scenario: Around the end
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of the world has the scroll keys
- **WHEN** the user presses Alt+S three times, and presses PageUp
- **THEN** the pane of `main` shows older lines

#### Scenario: A stack is one pane
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm with chat`
- **WHEN** the user presses Alt+S two times
- **THEN** the pane of the world has the scroll keys

#### Scenario: The order of the screen
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm right of main`, so the screen shows `main`, `dm` and `chat` from left to right
- **WHEN** the user presses Alt+S
- **THEN** the pane of `dm` has the scroll keys

#### Scenario: One stack on the screen
- **GIVEN** the layout of the scenario "Another output in front of main"
- **WHEN** the user presses Alt+S
- **THEN** no cell of the title row is in reverse

#### Scenario: One output pane
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+S, and presses PageUp
- **THEN** the pane of `main` shows older lines

#### Scenario: One output pane keeps the choice
- **GIVEN** the pane of `dm` has the scroll keys in the layout of `alpha/aria`, and the layout of `beta/bryn` has one output
- **WHEN** the user switches to `beta/bryn`, presses Alt+S, and switches to `alpha/aria`
- **THEN** the pane of `dm` has the scroll keys

### Requirement: The scroll keys stay with their block
The scroll keys SHALL stay with the block that `scroll-next` chose, also after a switch of the world, a new layout or a rename of the block. In a stack, they SHALL move the block in front. WHILE no pane on the screen holds that block, the default pane SHALL have the scroll keys.

#### Scenario: A hidden block gives the scroll keys back
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `dm` has the scroll keys
- **WHEN** the user runs `/block-hide dm`, and presses PageUp
- **THEN** the pane of `main` shows older lines

#### Scenario: A renamed block keeps the scroll keys
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `dm` has the scroll keys
- **WHEN** the user runs `/block-rename dm pages`, and presses PageUp
- **THEN** the pane of `pages` shows older lines, and the pane of `main` shows the newest line on its last row

#### Scenario: A rename that goes back with its world
- **GIVEN** the pane of `dm` has the scroll keys in the layout of `alpha/aria`, and `beta/bryn` has a layout of its own with a block `dm`
- **WHEN** the user renames `dm` to `pages` in arrange mode, and `alpha/aria` leaves the list before a save, so `beta/bryn` is the current world
- **THEN** the pane of `dm` has the scroll keys

#### Scenario: A rename that goes back in a shared layout
- **GIVEN** the pane of `dm` has the scroll keys, and `alpha/aria` and `beta/bryn` use the same layout
- **WHEN** the user renames `dm` to `pages` in arrange mode, and `alpha/aria` leaves the list before a save, so `beta/bryn` is the current world
- **THEN** the pane of `dm` has the scroll keys

#### Scenario: Another block in front of the stack
- **GIVEN** the layout of the scenario "The wheel over a stack", `chat` is in front, and the stack has the scroll keys
- **WHEN** the user brings `dm` to the front, and presses PageUp
- **THEN** the pane of `dm` shows older lines

#### Scenario: A world whose layout has no such block
- **GIVEN** the pane of `dm` has the scroll keys in the layout of `alpha/aria`, and the layout of `beta/bryn` has no block `dm`
- **WHEN** the user switches to `beta/bryn` and presses PageUp, and then switches to `alpha/aria`
- **THEN** the pane of `main` of `beta/bryn` showed older lines
- **AND** the pane of `dm` of `alpha/aria` has the scroll keys

### Requirement: The choice of a pane for the scroll keys ends
WHEN `scroll-next` comes to the default pane, the client SHALL end the choice, so the scroll keys then follow the default pane when it changes. WHEN a rename gives the id of the chosen block to another block, the client SHALL end the choice too.

#### Scenario: Another block takes the name
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `chat` has the scroll keys
- **WHEN** the user runs `/block-hide chat`, and then `/block-rename dm chat`
- **THEN** no cell of a title row is in reverse

#### Scenario: The choice of the default pane
- **GIVEN** the screen shows the output panes `chat` and `dm` and has no room for `main`, and `chat` has the scroll keys by default
- **WHEN** the user presses Alt+S two times, the screen grows so that it shows `main`, and the user scrolls to the top
- **THEN** the pane of `main` shows older lines, and the pane of `chat` shows the newest line on its last row

### Requirement: The title row shows the pane with the scroll keys
WHILE a pane other than the default pane has the scroll keys, the name of its block in front SHALL show in the title row in the style of the part `title-scroll`. IF the name is past the edge of the pane, THEN it SHALL show at the end of the title row, over the names before it. In arrange mode, the name SHALL keep its place in the title row, and the edge of the pane cuts it. WHILE the default pane has the scroll keys, no title row SHALL show that style.

#### Scenario: The chosen pane
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of the world has the scroll keys
- **WHEN** the user presses Alt+S
- **THEN** the cells of `[chat]` are in reverse, and the cells of `[main]` and `[dm]` are not

#### Scenario: A narrow stack
- **GIVEN** a narrow stack holds `a-long-name` and `dm`, `dm` is in front, and the title row has no room for `[dm]` after `a-long-name`
- **WHEN** the user presses Alt+S
- **THEN** the title row ends with `[dm]`, and its cells are in reverse

#### Scenario: A narrow stack in arrange mode
- **GIVEN** a narrow stack holds `abc` and `dm`, `dm` is in front and has the scroll keys, and the title row has no room for the whole `[dm]` with the badges of arrange mode
- **WHEN** the user starts arrange mode
- **THEN** the title row shows the same text as with the scroll keys at the default pane

#### Scenario: Back at the pane of the world
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `dm` has the scroll keys
- **WHEN** the user presses Alt+S
- **THEN** no cell of a title row is in reverse

### Requirement: A typed scroll command keeps the scroll position
WHEN the user presses Enter on a text that runs a scroll entry, only that entry SHALL move a pane. `scroll-next` counts as a scroll entry here. A command that the client refuses runs no entry.

#### Scenario: A typed page up
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user types `/scroll-page-up` and presses Enter
- **THEN** the pane shows older lines, and the newest line is not on the screen

#### Scenario: Two typed pages
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than three pages
- **WHEN** the user types `/scroll-page-up` and presses Enter, two times
- **THEN** the pane shows the same rows as after two presses of PageUp

#### Scenario: A typed scroll-next
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `main` is scrolled back
- **WHEN** the user types `/scroll-next` and presses Enter
- **THEN** the pane of `chat` has the scroll keys, and the pane of `main` shows the same rows as before

#### Scenario: A page up that the send-lines key runs
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user types `/scroll-page-up` and presses Alt+Enter
- **THEN** the pane shows older lines, and the newest line is not on the screen

#### Scenario: A refused scroll command
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** the user types `/scroll-top 3` and presses Enter
- **THEN** the alert bar shows `/scroll-top takes no argument`, and the pane shows the newest line on its last row

#### Scenario: Another command returns the pane
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** the user types `/plan-show` and presses Enter
- **THEN** the pane shows the last line of the reply on its last row

## MODIFIED Requirements

### Requirement: Keys and the mouse scroll the pane
PageUp SHALL scroll the pane that has the scroll keys back by its height less one row, and PageDown SHALL scroll it forward by the same amount. The requirement "One output pane has the scroll keys" gives that pane. The step SHALL be at least one row. Each step of the mouse wheel SHALL scroll a pane by 3 rows. If the user presses Enter, the pane of the current world SHALL return to the bottom, unless the text runs a scroll entry.

#### Scenario: Back and forward
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user presses PageUp
- **THEN** the pane shows older lines, and the newest line is not on the screen
- **WHEN** the user presses PageDown
- **THEN** the pane shows the newest line on its last row

#### Scenario: A new line while scrolled back
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** a test sends `ping` to `alpha/aria` through the API
- **THEN** the rows of the pane do not change

#### Scenario: Enter returns to the bottom
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane shows `You say, "hi"` on its last row

#### Scenario: The mouse wheel
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user turns the mouse wheel up by one step
- **THEN** the pane shows the rows 3 rows older

#### Scenario: A pane of one row
- **GIVEN** a terminal of 80 columns and 3 rows, and the world `alpha/aria` has 30 lines
- **WHEN** the user presses PageUp, and then the terminal becomes 80 columns and 24 rows
- **THEN** the pane of `alpha/aria` shows the newest line on its last row

#### Scenario: A pane of no rows
- **GIVEN** a terminal of 80 columns and 2 rows
- **WHEN** the user presses PageUp and then PageDown
- **THEN** row 1 shows `need 40x8, have 80x2`, and the client is still running

#### Scenario: PageUp in a layout with no main
- **GIVEN** the layout in use holds the lines `output as side`, `editor below side` and `output as chat right of side`, with `[outputs.side]` `show = ["main", "notices"]` and `[outputs.chat]` `show = ["main"]`
- **AND** the client shows `alpha/aria`, and the world has more lines than each pane shows
- **WHEN** the user presses PageUp
- **THEN** the pane of `side` shows older lines, and the pane of `chat` shows the newest line on its last row

#### Scenario: Enter returns the pane of the world to the bottom in a layout with no main
- **GIVEN** the layout of the scenario "PageUp in a layout with no main", and the pane of `side` is scrolled back
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `side` shows `You say, "hi"` on its last row

#### Scenario: Enter keeps the place of another pane
- **GIVEN** the layout of the scenario "The wheel over another pane", with the pane of `dm` scrolled back and the pane of `main` scrolled back
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `main` shows the newest line on its last row
- **AND** the rows of the pane of `dm` do not change

### Requirement: Keys scroll the pane to its ends
Alt+Home SHALL scroll the pane that has the scroll keys to its oldest line, and Alt+End SHALL return it to the bottom.

#### Scenario: Top and bottom
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user presses Alt+Home
- **THEN** the pane shows the oldest line of the world on its first row
- **WHEN** the user presses Alt+End
- **THEN** the pane shows the newest line on its last row

#### Scenario: Top in a layout with no main
- **GIVEN** the layout of the scenario "PageUp in a layout with no main", and the world has more lines than each pane shows
- **WHEN** the user presses Alt+Home
- **THEN** the pane of `side` shows the oldest line of the world on its first row
