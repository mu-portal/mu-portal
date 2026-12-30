---
verdict: approve-with-notes
phase: implementation
plan: skipped
reviewed_at: 2026-12-30T14:01:09+00:00
head: 21ccee0eff6ff8cb4b13891ed30dfe42f6b511ae
round: 3
next_id: 4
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
| R-3 | verify | should-fix | in-change | D2 says that a new entry that takes a world needs a change of the requirement, and that a test fails if the list and the registry differ. At head the registry holds `draft-list`, which takes the name of a world or `*`. `WORLD_ENTRIES` does not hold it, and the test passes, because its filter leaves out `ArgKind::WorldOrAll`. So a rename of alpha/aria keeps the binding `draft-list alpha/aria`, and no artifact of the change says so. | design.md > D2: The requirement names the four entries — "A new entry that takes a world then needs a change of this requirement." | Correct D2: say that `draft-list` also takes a world, that a rename keeps its binding, and that the test does not count the kind `WorldOrAll`. List the binding `draft-list <old>` under `## Not covered`. Ask the owner if the requirement must name `draft-list` beside `output-set`. A rename that also changes this binding is a change of the code, which the non-goals exclude, so it needs its own issue. |  |  | drift |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | 3ddb74b62fdb559eb73c57be0cdde10ccf03f329 | d74cbbf8da76b730ee272ff48a3818964a2bf8f332afde52025f6be258d730b8 | 23aa79cbba6d | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | c55d60c9e116ac27899a54dc797f69e4a861ecf8 | 4fcf560b337ea685a9c4744a86421e67b205e63f60f8371ff7787050046aa07c | 23aa79cbba6d | changes-requested | 2 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 21ccee0eff6ff8cb4b13891ed30dfe42f6b511ae | c59b3ef0d9ee2309f329850e51f372a2ab0f8de4c429aece5f4b4356c9aec84d | 42d903b6418b | approve-with-notes | 1 | 0 | 0 | 2 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A rename gives the layout entries the new key | MET | crates/mu-server/src/store/rename.rs:956 — "let moved = write::move_key(text, WORLD_LAYOUTS, old, new)?;"; crates/mu-server/src/write.rs:278 — "let had_new = remove_line(entries, new, old);"; crates/mu-cli/tests/world_rename.rs:1206 — "has("world-layouts.\\"beta/bryn\\" = \\"bare\\"")"; crates/mu-cli/tests/world_rename.rs:1233 — ""[world-layouts]\\n\\"alpha/bryn\\" = \\"bare\\"\\n".to_owned(),"; crates/mu-cli/tests/world_rename.rs:1300 — "assert_eq!(global, "[world-layouts]\\n\\"alpha/bryn\\" = \\"bare\\"\\n");"; crates/mu-cli/tests/world_rename.rs:1312 — "exits_naming(&output, 1, &["clients/global.toml"]);" |  | 3 |
| A rename writes the new name into the key bindings | MET | crates/mu-server/src/write.rs:418 — ".filter(\|binding\| world_of_binding(binding) == Some(old))"; crates/mu-config/src/layer.rs:670 — "arg.filter(\|_\| WORLD_ENTRIES.contains(&name))"; crates/mu-server/src/store/rename.rs:957 — "let bound = write::rename_in_keys(moved.as_deref().unwrap_or(text), old, new)?;"; crates/mu-cli/tests/world_rename.rs:1258 — ".replace("world-switch alpha/aria", "world-switch alpha/bryn"),"; crates/mu-cli/tests/world_rename.rs:1281 — "assert_eq!(read(dir.path(), "clients/global.toml"), after, "{new}");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A world entry gets the new key | crates/mu-cli/tests/world_rename.rs: a_world_entry_gets_the_new_key | covered | pass | 3 |
| An entry of each layer | crates/mu-cli/tests/world_rename.rs: an_entry_of_each_layer_moves | covered | pass | 3 |
| An old entry of the new id | crates/mu-cli/tests/world_rename.rs: an_old_entry_of_the_new_name_is_replaced | covered | pass | 3 |
| A layer file that is not TOML | crates/mu-cli/tests/world_rename.rs: a_layer_file_that_is_not_toml_is_refused | covered | pass | 3 |
| A binding in each client layer file | crates/mu-cli/tests/world_rename.rs: the_bindings_and_the_entry_of_a_layer_get_the_new_name | covered | pass | 3 |
| Each entry that takes a world | crates/mu-cli/tests/world_rename.rs: only_a_binding_of_the_world_gets_the_new_name | covered | pass | 3 |
| A binding that stays | crates/mu-cli/tests/world_rename.rs: only_a_binding_of_the_world_gets_the_new_name | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=only_a_binding_of_the_world_gets_the_new_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_bindings_and_the_entry_of_a_layer_get_the_new_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_world_entry_gets_the_new_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_entry_of_each_layer_moves)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_old_entry_of_the_new_name_is_replaced)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_layer_file_that_is_not_toml_is_refused)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_world_entry_gets_the_new_key) or test(=an_entry_of_each_layer_moves) or test(=an_old_entry_of_the_new_name_is_replaced) or test(=a_layer_file_that_is_not_toml_is_refused)'` (round 3)
- exit 0: `mise run check` (round 3)

## Dropped

None.

## Lens notes

- verify: unlisted-edge: a binding of `draft-list` with the argument `<old>` keeps the old name after a rename. The sentence "Each other binding SHALL stay" holds for it, so no grade is lower. The key then names a world that the client does not know, and `openspec/specs/draft-list/spec.md` counts such a name as an unknown world.
- verify: The heading of the scenario "Each entry that takes a world" is wider than its text: it shows four entries, and `draft-list` also takes a world. The GIVEN and the THEN hold as written.
- verify: The rows R-1 and R-2 are fixed: the sentence is now "Each comment in `[keys]` SHALL stay.", and `rename_in_keys` keeps the comments around a value that it changes.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename writes the new name into the key bindings"],"Each comment SHALL stay."] | resolved | resolved in round 3 from fixed 870d381241e7b6383959ff6a8fa64a20370a3eb7 | 2 |  |  | The new requirement says that each comment stays, with no limit to `[keys]`, but a rename deletes the comment behind a `[world-layouts]` entry of the new name, because it removes that entry with its line. |
| R-2 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rename writes the new name into the key bindings"] | resolved | resolved in round 3 from fixed 870d381241e7b6383959ff6a8fa64a20370a3eb7 | 2 |  |  | the requirement 'A rename writes the new name into the key bindings' is PARTIAL: The rules for the bindings and all three scenarios hold and have tests. The sentence "Each comment SHALL stay." does not hold as written. Input: `clients/global.toml` holds in `[world-layouts]` `"alpha/aria" = "bare"` and `"alpha/bryn" = "side" # wide`, and the user renames alpha/aria to alpha/bryn. The rename removes the old entry of alpha/bryn, and the comment `# wide` goes with it. The spec text is too wide, not the code: limit the sentence to the comments in `[keys]`. |
| R-3 | 3 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: The requirement names the four entries"],"A new entry that takes a world then needs a change of this requirement."] | fixed | 9e791ffc360d6c2d8981125640aea7ea656bdcd4 | 3 |  |  | D2 says that a new entry that takes a world needs a change of the requirement, and that a test fails if the list and the registry differ. At head the registry holds `draft-list`, which takes the name of a world or `*`. `WORLD_ENTRIES` does not hold it, and the test passes, because its filter leaves out `ArgKind::WorldOrAll`. So a rename of alpha/aria keeps the binding `draft-list alpha/aria`, and no artifact of the change says so. |

## Reviewed files

| path | content | patch |
|---|---|---|
| crates/mu-cli/tests/world_rename.rs | 790d8284690752635a0babb77d48da19ea2e66f1 | sha256:b062a3cea31049352bc669cb05fe1372819d5ce3dd9e039f65e9e8f8d105afa4 |
| openspec/changes/change-spec-rename-bindings/.openspec.yaml | a8177f4862ee4d84d70ca24695b9e2ad638da98b |  |
| openspec/changes/change-spec-rename-bindings/clarify.md | 1976df9d067d6bcf187bf91f63f8a2ac6d8c2d1d |  |
| openspec/changes/change-spec-rename-bindings/design.md | 8cf13dee047605cbbe1df94a172dfbc076124dec |  |
| openspec/changes/change-spec-rename-bindings/explore.md | 676737bad0dc0cbf1a589e3adbf8e6220b6f150b |  |
| openspec/changes/change-spec-rename-bindings/proposal.md | a58439b8871e30acb9c2fd2e0078734677c04fd3 |  |
| openspec/changes/change-spec-rename-bindings/specs/world-rename/spec.md | 749b04037f554a799d63d9bf849c019bfee2f554 |  |
| openspec/changes/change-spec-rename-bindings/tasks.md | sha256:ab1a11912b5ef4ce99a244a4d6ecc2843ca38a4631854641847e9d9d482cdacc |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-30)

Verdict approve at head 3ddb74b62fdb559eb73c57be0cdde10ccf03f329.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
