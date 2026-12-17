# Spec Delta

## MODIFIED Requirements

### Requirement: The sub-models of the terminal client keep their fields private
No struct in a Rust file of the folders `crates/mu-tui/src/model` and `crates/mu-model/src/state` SHALL have a field with the word `pub` in any form. Each folder holds one file for each sub-model. The sub-models of `mu-tui` are the panes, the editors, the keys, the late answers of the probe, the edits and the album of the pictures. The sub-models of `mu-model` are the session, the layouts, the notices, the lines and the pictures. The test of the source rules SHALL read each file as tokens.

#### Scenario: The sub-models keep the rule
- **GIVEN** the Rust files of the two folders in the repository, where each folder holds the file of each of its sub-models
- **WHEN** the test of the source rules runs
- **THEN** it reports no hit of this rule

#### Scenario: An open field is reported
- **GIVEN** the text `pub(crate) struct Session { pub(crate) focus: Option<usize> }` as the file `src/state/session.rs` of `mu-model`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file, the line and `focus`

#### Scenario: An open field of a tuple struct is reported
- **GIVEN** the text `pub struct PaneId(pub(crate) usize);` as the file `src/model/panes.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file and `PaneId`

#### Scenario: An open method passes
- **GIVEN** the text `struct Keys { waiting: Vec<Step> } impl Keys { pub(crate) fn disarm(&mut self) {} }` as the file `src/model/keys.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule
