# mux-commands Specification

## Purpose

The player types page, whisper, pose and emit in their TinyMUX form on every game. The module `@mu/mux` reads those forms, and the scripts of each built-in type rewrite them into the form that the game of that type reads.

## Requirements

### Requirement: The module mux reads a page
A page is `p` or `page` in any case, one or more spaces, a list of names, `=` and a text. WHEN `mux.page(line)` gets a page, it SHALL return a table with the fields `command`, `names`, `mark` and `text`. `command` SHALL be the command word as typed. IF the text starts with `:` or `;` after its leading spaces, THEN `mark` SHALL be that character and `text` the rest. Otherwise `mark` SHALL be `nil`. For each other line, `mux.page` SHALL return `nil`.

#### Scenario: A page with a pose
- **GIVEN** a script that returns, for `mux.page(line)`, the fields `command`, the names joined by `|`, `mark` and `text`, joined by `/`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `P Bob=:waves`
- **THEN** stdout is the line `P/Bob/:/waves`

#### Scenario: A mark after spaces
- **GIVEN** the same script
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `p Bob = ;'s hat`
- **THEN** stdout is the line `p/Bob/;/'s hat`

#### Scenario: A text with a second equals sign
- **GIVEN** the same script
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `page Bob=a=b`
- **THEN** stdout is the line `page/Bob/nil/a=b`

#### Scenario: Lines that are not a page
- **GIVEN** a script that returns `tostring(mux.page(line))`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p hi`, `p =hi`, `page/noeval Bob=hi`, `pose Bob=hi` and `p`
- **THEN** stdout is five lines `nil`

### Requirement: The module mux splits a list of names
IF the list of names of a page or a whisper holds a comma, THEN the module SHALL split it at each comma. Otherwise it SHALL split it at each run of spaces. The module SHALL trim the spaces around each name, and SHALL leave out an empty name. IF no name is left, THEN the line SHALL NOT be a page or a whisper.

#### Scenario: Names with spaces
- **GIVEN** a script that returns the names of `mux.page(line)` joined by `|`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob  Ann=hi`, `p Jo Ann, Bob=hi` and `p ,Bob,=hi`
- **THEN** stdout is the lines `Bob|Ann`, `Jo Ann|Bob` and `Bob`

#### Scenario: A name with a long run of spaces
- **GIVEN** a script that returns the names of `mux.page(line)` joined by `|`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `p a`, 5,000 spaces, `b,c=hi`
- **THEN** stdout is the line `a`, 5,000 spaces, `b|c`
- **AND** stderr is empty

#### Scenario: A list of commas
- **GIVEN** a script that returns `tostring(mux.page(line))`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `p , ,=hi`
- **THEN** stdout is the line `nil`

### Requirement: The module mux joins a list of names
`mux.join(names, separator, quote)` SHALL return the names joined by the separator. WHERE `quote` is true, each name that holds a space SHALL be in double quotes.

#### Scenario: Names joined for PennMUSH
- **GIVEN** a script that returns `mux.join({"Jo Ann", "Bob"}, " ", true)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `"Jo Ann" Bob`

#### Scenario: Names joined with commas
- **GIVEN** a script that returns `mux.join({"Jo Ann", "Bob"}, ",", false)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `Jo Ann,Bob`

### Requirement: The module mux reads a whisper
`mux.whisper(line)` SHALL read `w` and `whisper` in any case as `mux.page` reads `p` and `page`, and SHALL return a table with the same fields. For each other line, it SHALL return `nil`.

#### Scenario: A whisper with a pose
- **GIVEN** a script that returns, for `mux.whisper(line)`, the fields `command`, the names joined by `|`, `mark` and `text`, joined by `/`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `whisper Bob,Ann=;'s here`
- **THEN** stdout is the line `whisper/Bob|Ann/;/'s here`

#### Scenario: A bare w
- **GIVEN** a script that returns `tostring(mux.whisper(line))`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `w` and `w hi`
- **THEN** stdout is two lines `nil`

### Requirement: The module mux reads a pose
WHEN `mux.pose(line)` gets a line that starts with `:` or `;`, it SHALL return a table. The field `mark` SHALL be that character, and `text` the rest of the line. For each other line, it SHALL return `nil`.

#### Scenario: A pose with no space
- **GIVEN** a script that returns, for `mux.pose(line)`, the fields `mark` and `text` joined by `/`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `;'s here`
- **THEN** stdout is the line `;/'s here`

### Requirement: The module mux reads an emit
An emit starts with one or two `\`, or with `emit` or `@emit` in any case and a space. WHEN `mux.emit(line)` gets an emit, it SHALL return a table with the fields `form` and `text`. `form` SHALL be `\`, `emit` or `@emit`. After a backslash, `text` SHALL be the rest with one leading space removed. After a word, `text` SHALL be the rest after the spaces. For each other line, it SHALL return `nil`.

#### Scenario: The backslash forms
- **GIVEN** a script that returns, for `mux.emit(line)`, the fields `form` and `text` joined by `/`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `\hi`, `\ hi`, `\\hi` and `\\ hi`
- **THEN** stdout is four lines `\/hi`

#### Scenario: The word forms
- **GIVEN** the same script
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `EMIT hi` and `@emit hi`
- **THEN** stdout is the lines `emit/hi` and `@emit/hi`

#### Scenario: Lines that are not an emit
- **GIVEN** a script that returns `tostring(mux.emit(line))`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `emit`, `emitter hi` and `@emit/room hi`
- **THEN** stdout is three lines `nil`

### Requirement: Each built-in type holds its command scripts
Each built-in type SHALL hold these scripts, with these names: `tinymux` holds `mux-emit`, `mux-page` and `mux-whisper`. `pennmush` holds none, and uses those of `tinymux`. `rhostmush` holds `mux-emit` and `mux-page`. `aresmush` holds `mux-page`. `evennia` holds `mux-pose`, `mux-page` and `mux-whisper`.

#### Scenario: The scripts of a PennMUSH world
- **GIVEN** `games/alpha.toml` sets `extends = "pennmush"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `mux-emit`, `mux-page` and `mux-whisper`, in that order, and each one once

#### Scenario: The scripts of a RhostMUSH world
- **GIVEN** `games/alpha.toml` sets `extends = "rhostmush"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `mux-emit`, `mux-page` and `mux-whisper`, in that order, and each one once

### Requirement: TinyMUX and its children turn emit into @emit
This requirement holds for the types `tinymux`, `pennmush` and `rhostmush`. WHEN an emit in the form `emit` reaches their scripts, the game SHALL get `@emit`, a space and the text. A line in the form `@emit` SHALL pass as typed.

#### Scenario: Emit on TinyMUX
- **GIVEN** `games/alpha.toml` sets `extends = "tinymux"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `emit hi`, `@emit hi` and `\hi`
- **THEN** stdout is the lines `@emit hi`, `@emit hi` and `\hi`

#### Scenario: Emit on PennMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "pennmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `Emit hi`
- **THEN** stdout is the line `@emit hi`

### Requirement: PennMUSH pages a list with spaces
WHEN a page with a comma and no double quote in its list reaches the scripts of `pennmush`, the game SHALL get the command word as typed, a space, the names with spaces between them, `=`, the mark and the text. A name that holds a space SHALL be in double quotes. Each other page SHALL pass as typed.

#### Scenario: A list with commas on PennMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "pennmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Jo Ann,Bob=:waves`, `page Bob Ann=hi`, `p "Jo Ann" Bob=hi` and `p Bob= :waves`
- **THEN** stdout is the lines `p "Jo Ann" Bob=:waves`, `page Bob Ann=hi`, `p "Jo Ann" Bob=hi` and `p Bob= :waves`

### Requirement: RhostMUSH doubles the backslash and pages a list with commas
WHEN an emit with a backslash reaches the scripts of `rhostmush`, the game SHALL get `\\` and the text. An emit in the form `emit` SHALL become `@emit`, as on `tinymux`. WHEN a page with a comma and no double quote in its list reaches the scripts, the game SHALL get the command word as typed, the names with commas and no space between them, `=`, the mark and the text. A name with a space SHALL be in double quotes. Each other page SHALL pass as typed.

#### Scenario: Emit on RhostMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "rhostmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `\hi`, `\\hi` and `emit hi`
- **THEN** stdout is the lines `\\hi`, `\\hi` and `@emit hi`

#### Scenario: A page on RhostMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "rhostmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob, Ann=hi` and `p Bob Ann=hi`
- **THEN** stdout is the lines `p Bob,Ann=hi` and `p Bob Ann=hi`

#### Scenario: A name with a space on RhostMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "rhostmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Jo Ann,=hi`, `p Jo Ann, Bob=:waves` and `p "Jo Ann",Bob=hi`
- **THEN** stdout is the lines `p "Jo Ann"=hi`, `p "Jo Ann",Bob=:waves` and `p "Jo Ann",Bob=hi`

### Requirement: AresMUSH pages a list with spaces
WHEN a page reaches the scripts of `aresmush`, the scripts SHALL join its names with spaces. The game SHALL get the command word as typed, a space, the names, `=`, the mark and the text. IF a name holds a space, THEN the scripts SHALL refuse the line with the text `AresMUSH has no name with a space.`

#### Scenario: A list with commas on AresMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "aresmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob,Ann=;'s here`, `emit hi`, `@emit hi` and `w Bob=hi`
- **THEN** stdout is the lines `p Bob Ann=;'s here`, `emit hi`, `@emit hi` and `w Bob=hi`

#### Scenario: A name with a space on AresMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "aresmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Jo Ann,Bob=hi` and `look`
- **THEN** stdout is the line `look`
- **AND** stderr holds one line that holds `AresMUSH has no name with a space.` and the line `p Jo Ann,Bob=hi`

### Requirement: Evennia gets a pose with no space only where it has one
A pose with the mark `;` can reach the scripts of `evennia`. WHEN its text starts with `'`, `,` or `:`, the game SHALL get `:` and the text. Each other pose SHALL pass as typed.

#### Scenario: Poses on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `;'s here`, `;,` and `;s here` and `:waves`
- **THEN** stdout is the lines `:'s here`, `:,`, `;s here` and `:waves`

### Requirement: Evennia gets the page command it reads
WHEN a page reaches the scripts of `evennia`, the scripts SHALL join its names with commas. The game SHALL get `page`, a space, the names, ` = `, the mark and the text. IF the mark is `;`, THEN the game SHALL get `:` in its place, whatever text follows it. The row of `mux-page` of `evennia` in the guide `guides/configuration.md` SHALL say that the script changes the mark `;` to `:`.

#### Scenario: Pages on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob Ann=hi`, `PAGE Bob=:waves`, `p Bob=hi; bye`, `p Bob=:a;b`, `p hi` and `p`
- **THEN** stdout is the lines `page Bob,Ann = hi`, `page Bob = :waves`, `page Bob = hi; bye`, `page Bob = :a;b`, `p hi` and `p`

#### Scenario: A pose with no space in a page on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob=;'s hat`, `p Bob= ;'s hat`, `p Bob=;s hat` and `p Bob=;`
- **THEN** stdout is the lines `page Bob = :'s hat`, `page Bob = :'s hat`, `page Bob = :s hat` and `page Bob = :`
- **AND** stderr is empty

#### Scenario: The guide names the page of Evennia
- **WHEN** a reader reads `docs/src/content/docs/guides/configuration.md`
- **THEN** the row of `mux-page` of `evennia` in the table of the built-in scripts says that the script changes the mark `;` to `:`

### Requirement: Evennia gets the whisper command it reads
WHEN a whisper reaches the scripts of `evennia`, the scripts SHALL join its names with commas. The game SHALL get `whisper`, a space, the names, ` = ` and the text. IF the text has a mark, THEN the scripts SHALL refuse the line with the text `Evennia has no pose in a whisper.`

#### Scenario: Whispers on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `w Bob Ann=hi`, `w` and `whisper hi`
- **THEN** stdout is the lines `whisper Bob,Ann = hi`, `w` and `whisper hi`

#### Scenario: A pose in a whisper on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `w Bob=:waves`, `w Bob=;'s hat` and `w Bob = :waves`
- **THEN** stdout is empty
- **AND** stderr holds three lines, and each one holds `Evennia has no pose in a whisper.`

### Requirement: Evennia leaves the emit forms as typed
The scripts of `evennia` SHALL pass an emit in each form as typed.

#### Scenario: Emits on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `\hi`, `emit hi` and `@emit hi`
- **THEN** stdout is the lines `\hi`, `emit hi` and `@emit hi`

### Requirement: A line that is not a clear form passes each type
WHEN a line that is not a clear form reaches the scripts of a built-in type, the game SHALL get the line as typed, except a line that the requirement "Evennia gets a pose to the last accounts paged" rewrites. No script error SHALL come from the scripts of the type. This SHALL hold for a line of any length that `mu world input` takes.

#### Scenario: Other lines on each type
- **GIVEN** five configurations, where `games/alpha.toml` sets `extends` to `tinymux`, `pennmush`, `rhostmush`, `aresmush` or `evennia`
- **AND** the stdin lines are: `p`, `p hi`, `p =hi`, `p , ,=hi`, `page/noeval Bob=hi`, `w hi`, `r Bob=hi`, `emit`, `emitter hi`, `@emit/room hi`, `;s here` and `pose Bob=hi`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with those lines on each configuration
- **THEN** stdout is each line as typed, in the same order
- **AND** stderr is empty

#### Scenario: A long line on each type
- **GIVEN** the same five configurations
- **AND** the stdin lines are 65,536 letters `a`, and `p Bob=` and letters `a` to a length of 65,536 characters
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with those lines on each configuration
- **THEN** stdout holds the first line as typed, and the second line as typed or as the type rewrites a page
- **AND** stderr is empty

### Requirement: A layer turns a command script off or replaces it
WHERE a layer puts the name of a command script in `disable.scripts`, the scripts SHALL pass the lines of that command as typed. WHERE a layer holds a script with the name of a command script, that script SHALL run in its place. The command script SHALL NOT run.

#### Scenario: A game turns the page script off
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"` and `disable.scripts = ["mux-page"]`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob=hi` and `w Bob=hi`
- **THEN** stdout is the lines `p Bob=hi` and `whisper Bob = hi`

#### Scenario: A game replaces the emit script
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **AND** `scripts/games/alpha/mux-emit.lua` turns each emit in the form `\` into `\\`, a space and the text, with `@mu/mux`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `\hi`, `\\ hi` and `emit hi`
- **THEN** stdout is the lines `\\ hi`, `\\ hi` and `emit hi`

#### Scenario: A PennMUSH game replaces the emit script of TinyMUX
- **GIVEN** `games/alpha.toml` sets `extends = "pennmush"`, and `scripts/games/alpha/mux-emit.lua` returns nothing
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `emit hi`
- **THEN** stdout is the line `emit hi`

### Requirement: TinyMUX pages and whispers a list with commas
This requirement holds for a page on `tinymux` and `pennmush`, and for a whisper on `tinymux`, `pennmush` and `rhostmush`. WHEN such a line with a comma and no double quote in its list reaches the scripts, they SHALL join its names with spaces, and put a name that holds a space in double quotes. The game SHALL get the command word as typed, a space, the names, `=`, the mark and the text. Each other page and whisper SHALL pass as typed.

#### Scenario: A page on TinyMUX
- **GIVEN** `games/alpha.toml` sets `extends = "tinymux"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Jo Ann,=hi`, `page Jo Ann, Bob=:waves`, `p Bob Ann=hi`, `p "Jo Ann", Bob=hi` and `p hello, you`
- **THEN** stdout is the lines `p "Jo Ann"=hi`, `page "Jo Ann" Bob=:waves`, `p Bob Ann=hi`, `p "Jo Ann", Bob=hi` and `p hello, you`

#### Scenario: A whisper on TinyMUX and its children
- **GIVEN** `games/alpha.toml` sets `extends` to `tinymux`, `pennmush` or `rhostmush`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `w Jo Ann, Bob=hi` and `w Bob=hi`
- **THEN** stdout is the lines `w "Jo Ann" Bob=hi` and `w Bob=hi`

### Requirement: Evennia gets a pose to the last accounts paged
WHEN a line is `p` or `page` in any case, spaces and a text that starts with `;` and holds no `=`, the scripts of `evennia` SHALL send `page :` and the text after the `;`. Each other line that `mux.page` does not read SHALL pass as typed.

#### Scenario: A pose with no space and no name on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p ;'s hat`, `PAGE  ;s hat`, `p ;`, `p :waves`, `p ;'s a=b`, `w ;'s hat` and ` p ;x`
- **THEN** stdout is the lines `page :'s hat`, `page :s hat`, `page :`, `p :waves`, `page ;'s,a = b`, `w ;'s hat` and ` p ;x`
- **AND** stderr is empty
