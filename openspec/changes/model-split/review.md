---
verdict: approve
phase: implementation
reviewed_at: 2026-12-16T17:26:50+00:00
head: 100da88e7e9e720b85db3ec3a0cefb06dc586ce6
round: 4
next_id: 19
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-18 | verify | should-fix | in-change | D11 says that with a forbidden list only a listed part is a hit. The scanner also reports a glob of `crate`, and a test asserts that. design.md records no such deviation, so the design and the rule give different answers for `use crate::*;`. | design.md > D11: Three source rules hold the boundaries — "With a forbidden list, only a listed part is a hit, whatever follows it." | Change the sentence in D11 to say that with a forbidden list a listed part and a glob of `crate` are hits, because the glob brings `view` into scope. Keep the code and its test. |  | scope? deviates-design 0.61 | drift |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-4 | blocker | accepted | The existing specs of the terminal client and their tests hold the behavior, and task 10.2 proves that no test line goes away. A delta requirement for it is a test of the tests, which openspec/config.yaml forbids. The owner accepted this on 2026-12-16. |  |
| R-18 | should-fix | deferred | The code is correct and stricter than D11 says: the rule of the view also reports a glob of crate, because the glob brings view into scope. Only one sentence of design.md is out of date, and the change is merged. | https://github.com/seanb4t/mu-portal/issues/607 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | e67a70b6f0b9d0a2b1d0a76fd1c74e51df4ca5e8 | 8c94af8572396c307d2d8feba2f0320dcad2078a0f508406e3d816e97d543bfc | 25030f27f6fc | approve | 0 | 0 | 0 | 0 |  |
| 2 | plan | pass | e10e9b42f845b8be0e5336cf964c3c53cc2df504 | 8c94af8572396c307d2d8feba2f0320dcad2078a0f508406e3d816e97d543bfc | 25030f27f6fc | changes-requested | 17 | 0 | 0 | 0 |  |
| 3 | plan | check | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | ed5ba1eeba9b45f8993968658104b16f3113fbd69179b0d9a2159127d10dd7d2 | 871a973509f8 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 100da88e7e9e720b85db3ec3a0cefb06dc586ce6 | eded4ed42ab75ba331592d0caa1c4de60bc442e0f3a6dca9ece278e132116dd8 | 871a973509f8 | approve-with-notes | 1 | 0 | 0 | 16 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The sub-models of the terminal client keep their fields private | MET | crates/mu-cli/tests/source_rules.rs:418 — "fn open_fields(after: &[TokenTree]) -> Vec<(usize, String)> {"; crates/mu-tui/src/model/session.rs:298 — "worlds: Vec<World>,"; crates/mu-tui/src/model/editors.rs:19 — "states: HashMap<PaneKey, EditorState>,"; crates/mu-cli/tests/source_rules.rs:1099 — "fn sub_models_of_mu_tui_keep_their_fields_private() {"; crates/mu-cli/tests/source_rules.rs:1119 — "[field_hit(file, "focus")]" |  | 4 |
| The terminal client changes its model without the view | MET | crates/mu-tui/src/update.rs:1060 — "let solved = crate::geometry::solved_now(model);"; crates/mu-cli/tests/source_rules.rs:69 — "const VIEW_USERS: [&str; 2] = ["src/run.rs", "src/lib.rs"];"; crates/mu-cli/tests/source_rules.rs:1015 — "fn source_of_mu_tui_names_no_view() {"; crates/mu-cli/tests/source_rules.rs:1029 — "[view_hit("src/update.rs", "crate::view")]" |  | 4 |
| The screen rules of the terminal client name no terminal | MET | crates/mu-cli/tests/source_rules.rs:76 — "const SCREEN_RULES: [(&str, Rules); 3] = ["; crates/mu-tui/src/model/session.rs:10 — "use ratatui::style::Style;"; crates/mu-tui/src/model/notices.rs:7 — "use super::{Level, Owner, PaneKey};"; crates/mu-cli/tests/source_rules.rs:1163 — "fn screen_rules_of_mu_tui_name_no_terminal() {"; crates/mu-cli/tests/source_rules.rs:1235 — "assert_eq!(found, [vec![], vec![screen_hit(notices, "ratatui::style")]]);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The sub-models keep the rule | crates/mu-cli/tests/source_rules.rs: sub_models_of_mu_tui_keep_their_fields_private | covered | pass | 4 |
| An open field is reported | crates/mu-cli/tests/source_rules.rs: an_open_field_is_reported | covered | pass | 4 |
| An open field of a tuple struct is reported | crates/mu-cli/tests/source_rules.rs: an_open_field_of_a_tuple_struct_is_reported | covered | pass | 4 |
| An open method passes | crates/mu-cli/tests/source_rules.rs: an_open_method_passes | covered | pass | 4 |
| The source of mu-tui keeps the rule | crates/mu-cli/tests/source_rules.rs: source_of_mu_tui_names_no_view | covered | pass | 4 |
| A path to the view is reported | crates/mu-cli/tests/source_rules.rs: a_path_to_the_view_is_reported | covered | pass | 4 |
| The view in a group of imports is reported | crates/mu-cli/tests/source_rules.rs: the_view_in_a_group_is_reported | covered | pass | 4 |
| A path from a parent module is reported | crates/mu-cli/tests/source_rules.rs: a_super_path_to_the_view_is_reported | covered | pass | 4 |
| Another name for the view is reported | crates/mu-cli/tests/source_rules.rs: another_name_for_the_view_is_reported | covered | pass | 4 |
| The event loop names the view | crates/mu-cli/tests/source_rules.rs: the_event_loop_names_the_view | covered | pass | 4 |
| A variable with the name of the view passes | crates/mu-cli/tests/source_rules.rs: a_variable_named_view_passes | covered | pass | 4 |
| The three files keep the rule | crates/mu-cli/tests/source_rules.rs: screen_rules_of_mu_tui_name_no_terminal | covered | pass | 4 |
| A terminal crate is reported | crates/mu-cli/tests/source_rules.rs: a_terminal_crate_is_reported | covered | pass | 4 |
| The text area crate is reported | crates/mu-cli/tests/source_rules.rs: a_terminal_crate_is_reported | covered | pass | 4 |
| The style of ratatui passes in the session only | crates/mu-cli/tests/source_rules.rs: the_style_of_ratatui_passes_in_the_session_only | covered | pass | 4 |
| Another part of ratatui is reported | crates/mu-cli/tests/source_rules.rs: another_part_of_ratatui_is_reported | covered | pass | 4 |
| A part of the crate that needs a terminal is reported | crates/mu-cli/tests/source_rules.rs: a_part_that_needs_a_terminal_is_reported | covered | pass | 4 |
| The whole model is reported | crates/mu-cli/tests/source_rules.rs: the_whole_model_is_reported | covered | pass | 4 |
| A listed part passes | crates/mu-cli/tests/source_rules.rs: a_listed_part_passes | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(model::tests)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(the_completion)'`
- exit 0: `test -z "$(git diff --numstat origin/main...HEAD -- crates/mu-tui/tests crates/mu-cli/tests/client.rs | awk '$2 != 0')"`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_listed_part_passes)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_part_that_needs_a_terminal_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_path_to_the_view_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_super_path_to_the_view_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_terminal_crate_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=a_variable_named_view_passes)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_field_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_field_of_a_tuple_struct_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=an_open_method_passes)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=another_name_for_the_view_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=another_part_of_ratatui_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=screen_rules_of_mu_tui_name_no_terminal)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=source_of_mu_tui_names_no_view)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=sub_models_of_mu_tui_keep_their_fields_private)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_event_loop_names_the_view)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_style_of_ratatui_passes_in_the_session_only)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_view_in_a_group_is_reported)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_whole_model_is_reported)'`

## Dropped

None.

## Lens notes

- verify: unlisted-edge: `use super::*;` in a file directly under `src`, such as `src/update.rs`, brings `view` into scope as `use crate::*;` does, and the rule of the view reports only the glob of `crate`. No file of `src` outside a test module holds it today.
- verify: The tests that scan a literal text check the scanner, which lives in the test file. The requirements are about that scanner, so it counts as the code of these requirements and the tests are no `not-our-code`.
- verify: The changed functions of model.rs, update.rs, config.rs, layouts.rs, arrange.rs, completion.rs and most of view.rs were compared with the checkout of the repository that still holds the old `Model`. No change of behavior was found.
- verify: verification-runs.txt names one run of `mise run check` and no platform, so it does not show the Linux half of task 10.3.
- verify: The read check of task 10.1 holds: the page has a table of the rules of each sub-model, a column for the terminal, and a section on what `view` changes.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Sub-models with private fields and methods"] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | No requirement says that the sub-models keep their fields private, and that is the core of the goal. The two requirements only bound what update.rs and three files under model name. So a later pub(crate) field on Session or Editors breaks no scenario. |
| R-2 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"editor, the history and the completion"] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | No requirement carries the input sub-model of the goal (the editor and the completion). D6 builds Editors, but no requirement or scenario names editors.rs or the rule that it owns. |
| R-3 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"probe (the terminal probe and its results)"] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | No requirement carries the probe sub-model of the goal. D8 builds LateReplies, but no requirement or scenario names late_replies.rs or the rule that it owns. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"No change of behavior."] | accepted | ticket: none; reason: The existing specs of the terminal client and their tests hold the behavior, and task 10.2 proves that no test line goes away. A delta requirement for it is a test of the tests, which openspec/config.yaml forbids. The owner accepted this on 2026-12-16. |  | operator override | severity? should-fix 0.64 | No requirement of the delta carries the goal part 'No change of behavior'. The proof is only that no existing test changes, which task 9.2 checks with a diff. No requirement states it, for example that the public names of mu-tui stay the same, which the proposal claims under Impact. |
| R-5 | 2 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"That function gets the root and the listed parts as arguments."] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  | severity? blocker 0.62 | D11 says one form of tui_hits, given a root and the listed parts, serves both rules. But tui_hits reports each name outside its list. The No view rule needs the reverse: only view is a hit. Given the list [view] and nothing more, the function reports every other crate:: path, so 'The source of mu-tui keeps the rule' fails. |
| R-6 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The session"],"The second runs random orders of `ask`, `ask_again` and `listed`, and it counts the calls with no reply."] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | The test of I2 drives the methods of Session alone, so a place in update.rs that sends a list of the worlds with no call of ask passes it. |
| R-7 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["tasks.md","5. The panes and the editors"],"Make the press on an editor and `editor-next` call `focus_on`."] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | Task 5.1 routes editor-next through focus_on, and no test shows that editor-next forgets the matches of the completion. The only test named for I7 moves the focus by a click. |
| R-8 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: `Editors` owns the input focus and the completion"],"The method `focus_on(now, next)` does both. `now` is the editor that has the input focus in the layout on the screen."] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | focus_on(now, next) forgets the completion only when next differs from now, and no test covers the equal side: a click into the editor that has the focus keeps the matches. |
| R-9 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/update.rs",520] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | Task 6.1 moves the limit of 256 keys of a graphics answer into LateReplies::take. No invariant names that limit, and no existing test passes 255, 256 or 257 keys, so an off-by-one in the move passes every test. |
| R-10 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"`view` is the one forbidden part, after `crate` and `super`"] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | The rule No view forbids `view` after `crate` and after `super`, and the five planned tests pass only `crate::` forms. No test passes `super::view` or `super::super::view`, the form a file under src/model would write, or a rename such as `crate::view as v`. |
| R-11 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The screen rules of the terminal client name no terminal"],"SHALL name neither `termina` nor `ratatui_textarea`"] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | The requirement names ratatui_textarea as a hit, and the planned tests scan only termina. A rule that checks the name termina alone passes all five tests. |
| R-12 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The screen rules of the terminal client name no terminal"],"The one listed part of `ratatui` SHALL be `style`, for `session.rs`."] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | The rule takes ratatui::style for session.rs only. No planned test scans another part of ratatui, such as ratatui::layout in session.rs, or ratatui::style in notices.rs. So a rule that passes every path under ratatui passes the tests. |
| R-13 | 2 | 4 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"as a field that the event loop sets"] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  | severity? should-fix 0.67 | The goal says the event loop sets the geometry field. D10 keeps view as the writer of the size and says this is what the issue asks. The proposal's list of differences from the issue leaves out who sets the field. |
| R-14 | 2 | 4 | suggestion | in-change |  | ["artifact",["clarify.md","Q1: Does the split land as one pull request, or as one for each sub-model as the issue says?"],"One branch holds one commit group for each sub-model, and the implementation review reads the whole split."] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  | severity? should-fix 0.68 | Clarify Q1 and D12 promise one commit group for each sub-model. Task group 5 puts two sub-models, Panes and Editors, in one group and gives no reason. |
| R-15 | 2 | 4 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: After a save that the server refused, the layouts are the ones that the last configuration gave."] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | I3 says a restore gives the layouts of the last configuration. But a configuration with no layout line keeps the layout in use, and serve stores that, so after a show the restore gives the shown layout. The planned property serves once, before any show, so it never passes this input. |
| R-16 | 2 | 4 | suggestion | in-change |  | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"\| No terminal \| `layout_set.rs` \| No part of `crate` and no part of `super` \|"] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  | severity? should-fix 0.71 | The rule No terminal is keyed by three file names. If session.rs, layout_set.rs or notices.rs is renamed or moved, it scans nothing and passes. Neither a scenario nor Not covered names that input. |
| R-17 | 2 | 4 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I7: A change of the input focus forgets the matches of the completion."] | resolved | resolved in round 4 from fixed d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | I7 claims each change of the input focus, but a configuration or layout command whose layout lacks the stored editor moves the input focus to the first editor, and nothing forgets the completion there. |
| R-18 | 4 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D11: Three source rules hold the boundaries"],"With a forbidden list, only a listed part is a hit, whatever follows it."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/607; reason: The code is correct and stricter than D11 says: the rule of the view also reports a glob of crate, because the glob brings view into scope. Only one sentence of design.md is out of date, and the change is merged. |  |  | scope? deviates-design 0.61 | D11 says that with a forbidden list only a listed part is a hit. The scanner also reports a glob of `crate`, and a test asserts that. design.md records no such deviation, so the design and the rule give different answers for `use crate::*;`. |

## Reviewed files

| path | content | patch |
|---|---|---|
| architecture/model.c4 | cd6457900c3a5d18141996c0c2ed875c9b637e29 | sha256:a3d7f6c4b3df39874a06748d45968aefb01321b935d544c6da2afbf41b744eca |
| architecture/views.c4 | 796faa19954dcc8595864545b1192cd35b25dc19 | sha256:6ecd2f74ecdf131e976ca7719f45346d61c0b126defd515fe527512bb5f6bded |
| crates/mu-cli/tests/source_rules.rs | 8e6d34b35db87eccdb607e322fb503c4129332a7 | sha256:bdc4f5169b4da44cc8712163b4509d414e688c26d6b433c7a40876aa866a5a99 |
| crates/mu-tui/src/arrange.rs | dd605296a1c5dd6b35d49baabe2756655a8888c9 | sha256:836284ba05ecf2c2fd376c5020f2db8afbdd6f0c166118ea7d448d9b2f99340c |
| crates/mu-tui/src/catch_up.rs | 7ecd13a353c8900a571452e12bb725f1c0397574 | sha256:667efb50af67fb483ffc7dd0da58b22a361e4b5f5f9ddb3a2d68495de2e40d04 |
| crates/mu-tui/src/completion.rs | 310aecbc20f5997e5a4ffd440a07e26a7e80cba2 | sha256:9199bf159d17ab07bccbdeb64a87b02d1ba34ef26e7d4698146af5d55017f52c |
| crates/mu-tui/src/config.rs | fea9ecc91d66096349b5f0d3093f134d109c1348 | sha256:7de461d0d4452f8a8102d660a97ecf8d164c8b39e55384029b2ac1f02a317406 |
| crates/mu-tui/src/geometry.rs | e370de2642a52f746bbc0ce6c6923b1998e826ec | sha256:fa6d34f0de1316b3e932ad71a62ba2b987fb376d5bcbca25937f613860bbcf0f |
| crates/mu-tui/src/layouts.rs | 5dc58292d52a6e300d8f68adf188eabd2f32abd1 | sha256:a48c52f8ccca456899848e9550225c4c27774930dc8337b34decc8958d138a08 |
| crates/mu-tui/src/lib.rs | aba9b9a2a72d33e3399dea075ca1458fffdf953f | sha256:a7c7c52f60f0eb770e55420467b8d13274b15dde52a37915c59531940d2f060d |
| crates/mu-tui/src/model.rs | 5df12bc73696614f08ede72d11b793e8e6bb804b | sha256:8e8193eab267fdfeae43bf139b133a746be3c6c4fb78d2e797f4fcfdb4a21136 |
| crates/mu-tui/src/model/editors.rs | 35a0d7e168400134a4276b897d9268f3a694fc80 | sha256:c9230007e56108bb962a1fb5f4d3664e22af637a963cc5da738dcc881ad79772 |
| crates/mu-tui/src/model/edits.rs | 666e7cd65788f1fa4c5afcb6913577e23199c11d | sha256:49733fe051fbbb720bf7f047341f7c65d507801e042b98c792faecd02c2a4194 |
| crates/mu-tui/src/model/keys.rs | 4030beab03c36d4a147ad793ba825502e56dd344 | sha256:8b7c0713853e8c69f3445ffcbecd93663ac3ec9d42e9edc3ea6ef925710af2da |
| crates/mu-tui/src/model/late_replies.rs | fce708ce0715c8c7802f49f66d63a035966bf884 | sha256:9744b3d07675447d833e7e05ecaf1d625ea8102f04616c972e8aa67d6adbd707 |
| crates/mu-tui/src/model/layout_set.rs | c0d27f814d927c70a41875555120edd21b64d37b | sha256:a1cb8ccec7841d51e930088a628bfa2ba8e6112cf4c9e516f05f9aed58fd3ff5 |
| crates/mu-tui/src/model/notices.rs | 7969daab58e190391a1c6a96173d579c7676ac21 | sha256:abfb2e16d6230f77fda88e522500ecc53a295f241f4701bcc65c6f8d9e126a46 |
| crates/mu-tui/src/model/panes.rs | d8533842e7b7ddeabd8db706cb6536d6b199819f | sha256:671ecad6e968d220f23b331a4d0f53392e199f80ae20b99fe30611c626ef89fc |
| crates/mu-tui/src/model/session.rs | 527fc9bcf633e7e8aa359e591e3c68e27a887b18 | sha256:4bbde829a8b06959e339f4eeb02725e75c4674f07ede46652cda0aa674d00a16 |
| crates/mu-tui/src/model/tests.rs | 4f712ced3aaea941fb1a87950a8a89b6d54e4db4 | sha256:2bf3d227a613812f9fc1d4c18a4c4dd12d5d09fd3614015dfa27b0f720261fdc |
| crates/mu-tui/src/statusline.rs | 0b094fc679556c94efd28ce1a0be8a7129381208 | sha256:ed45ad5bb7bed8a43705919d73a9eb6474a3ef14a3cc18d3c1babeca643319d1 |
| crates/mu-tui/src/update.rs | 2cc4d57b0f818835ad09da3350dae92b52a27f7d | sha256:9a7a82f2042610cae4b473116290c16e953481cd836aed2a82ce5c5949bb6184 |
| crates/mu-tui/src/view.rs | 62deebc5a76290b0deeba745b44b12e14a1a1c59 | sha256:fa66064c8ad99f1a794c1ef97214cd8aabf81879b049e61701e69a1cbc2dc845 |
| crates/mu-tui/tests/update.rs | 85650212b61eb76d510461d837b6daae75d483d7 | sha256:caf047a22fb21f3fa5ae128531080c2eb77f2b4cb24fe8131c5ff87180302a15 |
| docs/src/content/docs/architecture/terminal-client.mdx | b949d6f82c00b109e06218d4ae2ef0e7a9ef1528 | sha256:f67d27555f625e1178f24bb70f357dc588946b085fad12fc219cedb2b39afe5c |
| docs/src/content/docs/decisions/terminal-client-architecture.md | f408e61bba677055ae9129310771129dde044d8a | sha256:cbba52444fceddaf9b28f40c7a0b757722379e231d3caddaa79e231a7a20e572 |
| openspec/changes/model-split/.openspec.yaml | 90591c467863493e6b04db92c57d8675448fd95d |  |
| openspec/changes/model-split/clarify.md | c07a6ac0c0cc7fb599822767d585ac2d5bb2721b |  |
| openspec/changes/model-split/design.md | 14c12e3a77d9990329874ab9be6aea333a3f4145 |  |
| openspec/changes/model-split/proposal.md | b03f0fd99652a512fd47c45b3788da660fc8ff6a |  |
| openspec/changes/model-split/specs/developer-workflow/spec.md | fa0cce406f297f74319c87dc54b4e5986d13e734 |  |
| openspec/changes/model-split/tasks.md | sha256:73715509f10aec95cd8d3286add9f02d78b34bf608efbbf79ce20f03a9595fc8 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-16)

Verdict approve at head d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
