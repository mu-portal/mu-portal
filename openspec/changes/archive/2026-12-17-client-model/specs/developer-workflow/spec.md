# Spec Delta

## MODIFIED Requirements

### Requirement: The sub-models of the terminal client keep their fields private
No struct in a Rust file of the folders `crates/mu-tui/src/model` and `crates/mu-model/src/state` SHALL have a field with the word `pub` in any form. Each folder holds one file for each sub-model. The sub-models of `mu-tui` are the panes, the editors, the keys, the late answers of the probe and the edits. The sub-models of `mu-model` are the session, the layouts, the notices and the lines. The test of the source rules SHALL read each file as tokens.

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

### Requirement: The terminal client changes its model without the view
The Rust source of `mu-tui` SHALL name the module `view` only in `src/run.rs` and `src/lib.rs`. The test of the source rules SHALL read each other Rust file under `crates/mu-tui/src` as tokens, so a comment or a string does not count.

#### Scenario: The source of mu-tui keeps the rule
- **GIVEN** the Rust files under `crates/mu-tui/src` of the repository
- **WHEN** the test of the source rules runs
- **THEN** it reports no hit of this rule

#### Scenario: A path to the view is reported
- **GIVEN** the text `fn f() { crate::view::solved_now(model); }` as the file `src/update.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file, the line and `crate::view`

#### Scenario: The view in a group of imports is reported
- **GIVEN** the text `use crate::{model::Model, view::front};` as the file `src/update.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names `crate::view`

#### Scenario: A path from a parent module is reported
- **GIVEN** the text `fn f() { super::super::view::front(m); }` as the file `src/model/keys.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit of this rule that names `view`

#### Scenario: Another name for the view is reported
- **GIVEN** the text `use crate::{view as v};` as the file `src/update.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names `crate::view`

#### Scenario: The event loop names the view
- **GIVEN** the text `use crate::view::view;` as the file `src/run.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule

#### Scenario: A variable with the name of the view passes
- **GIVEN** the text `fn f() { let view = open.view(); }` as the file `src/update.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule

## ADDED Requirements

### Requirement: The crate of the screen rules links no terminal
The crate `mu-model` SHALL link none of `ratatui`, `ratatui-textarea`, `termina` and `uniffi`. This SHALL hold for a crate that `mu-model` names and for a crate that comes through another crate.

#### Scenario: A terminal crate in the screen rules
- **GIVEN** a copy of the workspace in which `mu-model` depends on `ratatui`
- **WHEN** the boundary check reads the copy
- **THEN** it reports a violation that names `mu-model` and `ratatui`

#### Scenario: The crates that the screen rules link
- **WHEN** the boundary check reads the resolved graph of the workspace
- **THEN** `mu-model` links none of `ratatui`, `ratatui-textarea`, `termina` and `uniffi`

### Requirement: The terminal client reaches the server through the screen rules
The released code of `mu-tui` SHALL depend on no crate of the workspace but `mu-config` and `mu-model`. Only the tests of `mu-tui` SHALL name `mu-client` and `mu-proto`.

#### Scenario: An edge to the client library
- **GIVEN** a copy of the workspace in which `mu-tui` has `mu-client` in its `[dependencies]`
- **WHEN** the boundary check reads the copy
- **THEN** it reports a violation that names `mu-tui` and `mu-client`

#### Scenario: A test that names the client library
- **GIVEN** a copy of the workspace in which `mu-tui` has `mu-client` and `mu-proto` in its `[dev-dependencies]` only
- **WHEN** the boundary check reads the copy
- **THEN** it reports no violation

#### Scenario: An edge from the screen rules to the terminal client
- **GIVEN** a copy of the workspace in which `mu-model` depends on `mu-tui`
- **WHEN** the boundary check reads the copy
- **THEN** it reports a violation that names `mu-model` and `mu-tui`

## REMOVED Requirements

### Requirement: The screen rules of the terminal client name no terminal
**Reason**: The session, the layouts and the notices move from `mu-tui` to the crate `mu-model`. The graph of the crates then holds the rule, so a list of allowed parts for each file is not needed.
**Migration**: The requirement "The crate of the screen rules links no terminal" replaces it.
