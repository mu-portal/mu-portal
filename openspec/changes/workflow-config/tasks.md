# Tasks

## 1. Tasks, pins and hooks

- [x] 1.1 Pin the OpenSpec CLI, `gitleaks` and Python in `mise.toml`, add the tasks `lint:specs` and `test:audit`, and wire the hooks of D2, D3 and D4 in `hk.pkl`. Run `hk run pre-commit --all --plan`, and make sure that the plan holds `fmt`, `specs` and `audit` beside `secrets`: this decides the scenario "The explicit hook keeps the top-level steps". Run `hk check --all`: its run of `lint:specs` decides the scenario "The specs of the repository pass", and CI runs it again. Make sure that both pass. Verify with `mise run hooks:check`. Covers: none
- [x] 1.2 Extend `hook_gaps` and `hooks_call_the_tasks` with the new steps and the negative cases of D3 (the scan as a top-level step, the scan with no `scan = "staged"`, the docs check outside `pre-push`), and add `specs_task_validates_the_specs`, `audit_task_runs_the_tests` and `gitleaks_is_pinned` to `crates/mu-cli/tests/repo_config.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. Covers: Hooks call the tasks; The specs are validated; The tests of the tracking audit run; Secrets are scanned before a commit

## 2. Build and client

- [x] 2.1 Add the stamp of D5 to the `build` task, with the tests `build_task_leaves_an_unchanged_build`, `build_task_places_a_changed_build` (a loop over another cargo output, `MU_SIGN_IDENTITY=AB12`, `security` that finds an identity on the second run only, `target/local/mu` overwritten, and `target/local/mu` removed), `build_task_stops_on_a_failed_checksum` and `build_task_warns_on_a_failed_stamp` in `build_task.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test build_task --locked`. Covers: One task builds mu for use
- [x] 2.2 Move the stand-in parts of `Workspace` into `crates/mu-cli/tests/support/mod.rs`, add a helper that returns each command of a run list, and add the `client` task of D6, with the tests `client_task_depends_on_build`, `client_task_warns_about_an_older_server`, `client_task_is_quiet_otherwise` (`same`, `unknown`, status 3) and `client_task_passes_the_arguments` in `crates/mu-cli/tests/client_task.rs`. Make sure that the tests of both files pass. Verify with `cargo nextest run -p mu-cli --test client_task --test build_task --locked`. Covers: One task starts the client

## 3. Rules and pages

- [ ] 3.1 Write `contributing/stored-data.md`, the rule of the target architecture in `contributing/diagrams.md`, the trait rule in `contributing/workspace.md`, the rule for new code in `decisions/telemetry.md`, the tasks, the hooks and the up-to-date build in `contributing/build.md`, and the link in `CONTRIBUTING.md`. Make sure that no page names an issue. Verify with `mise run docs:check`. Covers: The pages state the agreed rules
- [ ] 3.2 Add the context, the design rules and the apply guidance of D1 to `openspec/config.yaml`, with the tests `openspec_rules_point_to_pages` (it also asserts that each named page is a file) and `openspec_context_points_to_pages` in `repo_config.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(openspec_)'`. Covers: The OpenSpec rules point to the pages that own them; The OpenSpec context and apply guidance point to the pages

## 4. Review and checks

- [ ] 4.1 Run the implementation review and the suite review, and fix or triage each finding. Make sure that the verdict is not changes-requested. Verify with `review.md`. Covers: none
- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none
