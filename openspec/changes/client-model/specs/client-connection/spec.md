# Spec Delta

## MODIFIED Requirements

### Requirement: The verbs take the client rules from the client library
The source of `mu-cli` SHALL name only one part of `mu-tui`: the run of the terminal client. `mu-cli` SHALL take the time limit of a call, the errors of a call and the configuration fetch from `mu-client`. It SHALL take the clock and the writer of a layout file from `mu-model`.

#### Scenario: A client rule from the terminal client
- **GIVEN** a source text of `mu-cli` that names `mu_tui::timed`
- **WHEN** the source rule check reads the text
- **THEN** it reports the name

#### Scenario: A client rule in a group of imports
- **GIVEN** a source text of `mu-cli` with the line `use mu_tui::{run, timed};`
- **WHEN** the source rule check reads the text
- **THEN** it reports `timed`, and it does not report `run`

#### Scenario: An import of each name
- **GIVEN** a source text of `mu-cli` with the line `use mu_tui::*;`
- **WHEN** the source rule check reads the text
- **THEN** it reports the line

#### Scenario: Another name for the terminal client
- **GIVEN** a source text of `mu-cli` with the line `use mu_tui as tui;`
- **WHEN** the source rule check reads the text
- **THEN** it reports the line

#### Scenario: Another name inside a group
- **GIVEN** a source text of `mu-cli` with the line `use mu_tui::{self as tui};`, and a second text with the line `extern crate mu_tui as tui;`
- **WHEN** the source rule check reads each text
- **THEN** it reports each line

#### Scenario: A part that the verbs can name
- **GIVEN** a source text of `mu-cli` that names `mu_tui::run`
- **WHEN** the source rule check reads the text
- **THEN** it reports nothing

#### Scenario: The writer of a layout file from the terminal client
- **GIVEN** a source text of `mu-cli` that names `mu_tui::layout_file`
- **WHEN** the source rule check reads the text
- **THEN** it reports the name

#### Scenario: The clock from the terminal client
- **GIVEN** a source text of `mu-cli` that names `mu_tui::system_ms`
- **WHEN** the source rule check reads the text
- **THEN** it reports the name

#### Scenario: The source as it is
- **WHEN** the source rule check reads the source of `mu-cli`
- **THEN** it reports nothing
