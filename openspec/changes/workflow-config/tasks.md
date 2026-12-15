# Tasks

## 1. Tasks, pins and hooks

- [ ] 1.1 Pin the OpenSpec CLI, `gitleaks` and Python in `mise.toml`, add the tasks `lint:specs` and `test:audit`, and wire the hooks of D2, D3 and D4 in `hk.pkl`. Run `hk run pre-commit --all` and `hk check --all` once. This run of `lint:specs` decides the scenario "The specs of the repository pass", and CI runs it again. Make sure that both pass. Verify with `mise run hooks:check`. Covers: none
- [ ] 1.2 Extend `hook_gaps` and `hooks_call_the_tasks`, and add `specs_task_validates_the_specs`, `audit_task_runs_the_tests` and `gitleaks_is_pinned` to `crates/mu-cli/tests/repo_config.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. Covers: Hooks call the tasks; The specs are validated; The tests of the tracking audit run; Secrets are scanned before a commit

## 2. Build and client

- [ ] 2.1 Add the stamp of D5 to the `build` task, with the tests `build_task_leaves_an_unchanged_build` and `build_task_places_a_changed_build` in `build_task.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test build_task --locked`. Covers: One task builds mu for use
- [ ] 2.2 Add the `client` task of D6, with the tests of `crates/mu-cli/tests/client_task.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test client_task --locked`. Covers: One task starts the client

## 3. Rules and pages

- [ ] 3.1 Write `contributing/stored-data.md`, the rule of the target architecture in `contributing/diagrams.md`, the trait rule in `contributing/workspace.md`, the tasks and hooks in `contributing/build.md`, and the link in `CONTRIBUTING.md`. Make sure that no page names an issue. Verify with `mise run docs:check`. Covers: none
- [ ] 3.2 Add the context, the design rules and the apply guidance of D1 to `openspec/config.yaml`, with the test `openspec_rules_point_to_pages` in `repo_config.rs`. Make sure that the test passes. Verify with `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=openspec_rules_point_to_pages)'`. Covers: The OpenSpec rules point to the pages that own them

## 4. Review and checks

- [ ] 4.1 Run the implementation review and the suite review, and fix or triage each finding. Make sure that the verdict is not changes-requested. Verify with `review.md`. Covers: none
- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none
