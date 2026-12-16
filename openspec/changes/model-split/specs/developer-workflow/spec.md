# Spec Delta

## ADDED Requirements

### Requirement: The sub-models of the terminal client keep their fields private
No struct in a Rust file of the folder `crates/mu-tui/src/model` SHALL have a field with the word `pub` in any form. The folder holds one file for each sub-model: the session, the layouts, the notices, the panes, the editors, the keys, the late answers of the probe and the edits. The test of the source rules SHALL read each file as tokens.

#### Scenario: The sub-models keep the rule
- **GIVEN** the Rust files of the folder in the repository
- **WHEN** the test of the source rules runs
- **THEN** it reports no hit of this rule

#### Scenario: An open field is reported
- **GIVEN** the text `pub(crate) struct Session { pub(crate) focus: Option<usize> }` as the file `src/model/session.rs` of `mu-tui`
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
- **GIVEN** the text `fn f() { super::super::view::front(m); }` as the file `src/model/session.rs` of `mu-tui`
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

### Requirement: The screen rules of the terminal client name no terminal
The files `session.rs`, `layout_set.rs` and `notices.rs` under `crates/mu-tui/src/model` SHALL name neither `termina` nor `ratatui_textarea`. They SHALL name only the parts of `ratatui` and of `mu-tui` that the test of the source rules lists for each file. The one listed part of `ratatui` SHALL be `style`, for `session.rs`.

#### Scenario: The three files keep the rule
- **GIVEN** the three files of the repository
- **WHEN** the test of the source rules runs
- **THEN** it reports no hit of this rule

#### Scenario: A terminal crate is reported
- **GIVEN** the text `use termina::event::KeyEvent;` as the file `src/model/session.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file, the line and `termina`

#### Scenario: The text area crate is reported
- **GIVEN** the text `fn f(e: ratatui_textarea::TextArea) {}` as the file `src/model/notices.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names `ratatui_textarea`

#### Scenario: The style of ratatui passes in the session only
- **GIVEN** the text `use ratatui::style::Style;` as the files `src/model/session.rs` and `src/model/notices.rs` of `mu-tui`
- **WHEN** the test of the source rules scans each one
- **THEN** it reports no hit for `session.rs`
- **AND** it reports a hit that names `ratatui::style` for `notices.rs`

#### Scenario: Another part of ratatui is reported
- **GIVEN** the text `use ratatui::layout::Rect;` as the file `src/model/session.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names `ratatui::layout`

#### Scenario: A part of the crate that needs a terminal is reported
- **GIVEN** the text `use crate::editor::EditorState;` as the file `src/model/layout_set.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names `crate::editor`

#### Scenario: The whole model is reported
- **GIVEN** the text `use super::Model;` as the file `src/model/notices.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names `super::Model`

#### Scenario: A listed part passes
- **GIVEN** the text `use super::{Level, Owner, PaneKey};` as the file `src/model/notices.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule
