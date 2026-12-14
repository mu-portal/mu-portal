# Tasks

Read the `rust-best-practices` skill before a task that changes Rust code.

## 1. Changie and the versions

- [x] 1.1 Pin `changie` in `mise.toml`. Add `.changie.yaml` with the replacement of D2. Make the 0.1.0 entry with `changie new`, `changie batch v0.1.0` and `changie merge`. Set the workspace version to 0.2.0 and run `cargo update --workspace`. Give `Changed` and `Removed` `auto: minor`. Add `a_merge_writes_the_workspace_version`, `no_kind_raises_the_major_number` and `the_changelog_holds_the_first_version` to `crates/mu-cli/tests/changelog.rs`, with `TreeCopy` trees. Make sure that it passes and that the lock file is current. Verify with `cargo nextest run -p mu-cli --test changelog --locked`. Covers: A merge writes the workspace version; The notes follow the version policy

## 2. The check of the notes

- [x] 2.1 Add the task `lint:changes` and the step of `hk.pkl`. Move the run of a task script of `build_task.rs` into `tests/support/mod.rs`. The good tree runs with a note and with only `.gitkeep`. The bad trees hold each body edge: no key, empty, `null`, spaces and an empty block. Add `the_notes_check_takes_a_good_tree` and `the_notes_check_refuses_a_bad_tree` to `changelog.rs`, and the hook rule to `repo_config.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test changelog --test repo_config --locked && mise run hooks:check`. Covers: Change notes are checked; Hooks call the tasks

## 3. The requirement of a note

- [x] 3.1 Add the task `lint:change-note`, its step in the `commits` job of `ci.yml` with `fetch-depth: 0`, and the lines of the pull request template. The cases cover each scenario, CRLF bodies and the line of the template. Make `a_title_and_a_body_are_never_code` a property test. Add `a_change_that_a_user_sees_needs_a_note` and `a_title_and_a_body_are_never_code` to `changelog.rs`, and `ci_requires_a_change_note` to `repo_config.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test changelog --test repo_config --locked && mise run lint:actions`. Covers: A change that a user can see has a note

## 4. Documentation

- [x] 4.1 Add the page `contributing/changelog.md` with the policy, the notes, the checks and the release steps. Update `build.md`, `CONTRIBUTING.md`, `AGENTS.md`, `README.md` and `docs/src/content/docs/index.md`. Review alone covers the prose and the line of the pull request template. Make sure that the site builds. Verify with `mise run docs:check`. Covers: The documentation states the rules of the notes

## 5. Checks

- [x] 5.1 Run every check. Make sure that it passes. Verify with `mise run check`. Covers: none
