# Spec Delta

## ADDED Requirements

### Requirement: A pane with a group shows its tabs in the title row
WHEN the block in front of a pane of `output` has a `group`, the pane SHALL show a title row, also with one output on the screen. The title row SHALL show the ids of the blocks of the pane, then ` | `, then the name of each tab of that block. The name of the tab in front SHALL be in square brackets.

#### Scenario: One text pane with a group
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.main]` `group = "stream"`, and a server has the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** the first row of the pane shows `[main] | [all]`

### Requirement: An output can group its lines in tabs
WHERE the table of an output sets `group`, the pane of that output SHALL have tabs. The first tab SHALL be `all`, and it SHALL show each line that the output shows, as an output with no `group` does. Each other tab SHALL show the lines of one key, in the order of their arrival. The tab `all` SHALL be in front until a command or a click shows another tab. An output with no `group` SHALL have no tabs.

#### Scenario: All lines in the tab all
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*"]` and `group = "stream"`
- **WHEN** the user sends `@line [Public] Bob: hi` and `@line [Weather] Rain`
- **THEN** the pane of `comms` shows both lines
- **AND** its title row shows `[comms] | [all] chan-public chan-weather`

#### Scenario: An output with no group
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*"]`
- **WHEN** the user sends `@line [Public] Bob: hi`
- **THEN** the title row of the pane of `comms` shows `[comms]` and no other name

### Requirement: A group by stream gives a tab for each stream
WHERE an output has `group = "stream"`, each stream of a line that the output shows SHALL key a tab, which comes with the first such line. A line SHALL show in the tab of each of its streams that the output shows, and one time in each. A stream that the output does not show SHALL key no tab. The name of the tab SHALL be the name of the stream.

#### Scenario: A line of two shown streams
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output` and `editor below main`, with `[outputs.main]` `show = ["main", "chan-*"]` and `group = "stream"`
- **WHEN** the user sends `@line [Public] Bob: hi`, and the core gives the lines of each tab
- **THEN** the tab `main` and the tab `chan-public` each hold the line one time, and the tab `all` holds it one time

#### Scenario: A stream that the output omits
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output` and `editor below main`, with `[outputs.main]` `show = ["main", "chan-*"]`, `omit = ["chan-ooc"]` and `group = "stream"`
- **WHEN** the user sends `@line [OOC] Bob: hi`
- **THEN** the title row of `main` shows no name `chan-ooc`

### Requirement: A group by player gives a tab for each set of other persons
WHERE an output has `group = "player"`, the set of the names of `page_names` of a line SHALL key a tab, which comes with the first such line. Two names that differ only in case SHALL be one name, and the tab SHALL keep the spelling of its first line. The order of the names SHALL NOT change the key. A line with no `page_names` SHALL show only in the tab `all`. The name of the tab SHALL be the names of its key, in the order of the first line, joined by `+`.

#### Scenario: The two sides of a talk
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.pages]` `show = ["pages"]` and `group = "player"`
- **WHEN** the game sends `Bob pages: hi`, and then `You paged Bob with 'hello'`
- **THEN** the title row of `pages` shows `[pages] | [all] Bob`
- **AND** the tab `Bob` holds both lines

#### Scenario: A page to several characters
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`
- **WHEN** the game sends `To (Aria, Carol), Bob pages: hi`, and then `You paged (carol, bob) with 'yes'`
- **THEN** the title row of `pages` shows `[pages] | [all] Carol+Bob`
- **AND** the tab `Carol+Bob` holds both lines

#### Scenario: A line with no other person
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages", "main"]` and `group = "player"`
- **WHEN** the game sends `A bell rings.` and `Bob whispers “hi”`
- **THEN** the title row of `pages` shows `[pages] | [all]` and no other name

### Requirement: A tab of an output with worlds belongs to one world
WHERE an output has both `worlds` and `group`, the world of a line SHALL be part of the key of its tab. The name of such a tab SHALL start with the character part of the world id and `:`, such as `aria:Bob` or `aria:chan-public`. A notice of the client SHALL key no tab.

#### Scenario: A notice of the client
- **GIVEN** the layout in use holds the output `main` with `show = ["*"]`, `worlds = ["*"]` and `group = "stream"`
- **WHEN** the client core adds a notice
- **THEN** the tab `all` of `main` holds the notice, and the pane has no tab beside `all`

#### Scenario: One person in two worlds
- **GIVEN** the configured worlds `alpha/aria` and `beta/bryn` of the type `tinymux`, and the layout of each holds the output `pages` with `show = ["pages"]`, `worlds = ["*"]` and `group = "player"`
- **WHEN** the game of each world sends `Bob pages: hi`
- **THEN** the title row of `pages` shows `[pages] | [all] aria:Bob bryn:Bob`

### Requirement: A pane keeps at most 32 tabs
A pane SHALL keep at most 32 tabs beside the tab `all`, in the order in which they came. IF a line has a key with no tab and the pane holds 32 tabs, THEN the line SHALL show only in the tab `all` and in the tabs of its other keys that exist. The core SHALL make no notice for it.

#### Scenario: The 33rd channel
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`
- **WHEN** the user sends one line `@line [C<n>] hi` for each `<n>` from 1 to 33
- **THEN** the pane of `comms` has 32 tabs beside `all`, and none of them is `chan-c33`
- **AND** the tab `all` holds the line `[C33] hi`

### Requirement: A tab lasts until the layout on the screen changes
The tabs of a pane SHALL stay until the client stops or the layout on the screen gets a new id. WHEN the layout on the screen gets a new id, the core SHALL drop each tab beside `all` with its lines, and the tab `all` SHALL be in front. Later lines SHALL make new tabs. WHEN a client starts, the lines that the core loads from the journal SHALL make the tabs, as new lines do.

#### Scenario: A new layout drops the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi`
- **WHEN** a configuration gives the current world another layout with the same output `comms`, and the core gives a snapshot
- **THEN** the pane of `comms` has no tab beside `all`

#### Scenario: A new client makes the tabs from the journal
- **GIVEN** a server with the fake world `alpha/aria`, whose game sent `[Public] Bob: hi`, and a layout with the output `comms` with `show = ["chan-*"]` and `group = "stream"`
- **WHEN** a second client starts
- **THEN** its title row of `comms` shows `[comms] | [all] chan-public`

### Requirement: A bad group makes its layout bad
IF the table of an output sets `group` to a value other than `stream` and `player`, THEN the layout SHALL be bad, and the error SHALL name the table and the field, such as `outputs.comms.group`.

#### Scenario: An unknown group
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, with `[outputs.main]` `group = "world"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `outputs.main.group` and `world`

#### Scenario: The two values
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.main]` `group = "stream"` and `[outputs.pages]` `group = "player"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stdout holds `group = "stream"` and `group = "player"`
