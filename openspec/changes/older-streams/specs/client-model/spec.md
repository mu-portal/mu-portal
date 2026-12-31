## ADDED Requirements

### Requirement: A change of the streams fills the panes again
WHEN the event stream starts again with the same journal and another version of the streams, the core SHALL empty each pane of a world and fill it from the journal. Each pane SHALL then show its newest line. The core SHALL keep the current world, the text of each editor, the history, the lines of an open search and the lines of the client itself, such as its notices. It SHALL add no notice about the change.

#### Scenario: A line moves to another pane
- **GIVEN** the pane `main` shows the stream `main`, the pane `pages` shows the stream `pages`, the line `Bob beeps you.` of the current world `alpha/aria` is in `main` alone, and the editor holds `say hi`
- **WHEN** a new rule gives the line the one stream `pages`, and the event stream starts again
- **THEN** after the load, `pages` holds the line `Bob beeps you.`, and `main` does not hold it
- **AND** the current world is `alpha/aria`, the editor holds `say hi`, and no new notice shows

#### Scenario: A pane that is scrolled back
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10`, scrolled back so that it shows `4`, `5` and `6`
- **WHEN** the event stream starts again with the same journal and another version of the streams
- **THEN** after the load, the pane shows `8`, `9` and `10`
