---
verdict: approve
phase: implementation
reviewed_at: 2026-12-24T15:24:53+00:00
head: 3773d660b58a3955db0cf6e0fc3f89ade6456fc6
round: 5
next_id: 17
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 2afc135d8029e10aa7f259c2d25f69565fff8fb1 | 06b0afc635fad84dd7c6c1bbd12e6339144deffdf615a4c7145759c487025339 | 4e8e7bc57b5d | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 2164f70a7b45327f960e0e7f434f6225a314e16b105bfcded04c5399aab866c8 | 7d86036f39f0 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | c7651439cf4ece1e2f6b87b353f4f66f04008255 | 7f751ea109332892f81512474664baa2c148172909be2e1ef59bf14ea98f86b2 | 7d86036f39f0 | changes-requested | 3 | 0 | 0 | 12 |  |
| 4 | implementation | retry | 646443ce5381dcad4990a8e2c702ea79bf17ad14 | 7f751ea109332892f81512474664baa2c148172909be2e1ef59bf14ea98f86b2 | 7d86036f39f0 | approve | 0 | 0 | 0 | 3 |  |
| 5 | implementation | pass | 3773d660b58a3955db0cf6e0fc3f89ade6456fc6 | 760af5e7271901d8133a1a941e436d5145dda4084592b3ddcf88b30c24529c37 | 7d86036f39f0 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One file holds the default keys | MET | crates/mu-tui/src/keymap.rs:422 — "for (sequence, entry) in default_keys().of(context) {"; crates/mu-config/src/default_keys.rs:78 — "let bindings = check_keys(context, names.iter().map(\|(key, entry)\| (key, entry)))"; crates/mu-config/src/default_keys.rs:102 — "parse_default_keys(include_str!("default-keys.toml"))"; crates/mu-tui/tests/keymap.rs:436 — "assert_eq!(keymap.chords().collect::<Vec<_>>(), chords, "{context:?}");"; crates/mu-tui/tests/keymap.rs:464 — "assert_eq!(names, ["enter", "ctrl+m"]);"; crates/mu-config/tests/keys.rs:702 — "let bindings = check_keys(context, tables.of(context)).expect("good");"; crates/mu-config/tests/keys.rs:732 — "assert!(error.starts_with(reason), "{text}: {error}");"; crates/mu-config/tests/keys.rs:757 — "assert_eq!(read, rows, "{context:?}");" |  | 5 |
| The documentation check compares the tables of the default keys | MET | docs/keys/tables.mjs:97 — "guides/client.md: the table of ${context} is not current, run pnpm keys:build"; docs/keys/tables.mjs:89 — "await writeFile(guideFile, out + guide.slice(from));"; docs/keys/tables.mjs:33 — "is no key context and no binding"; mise.toml:245 — ""pnpm keys:check", "pnpm keys:test""; docs/keys/test/tables.test.mjs:50 — "assert.equal(await read(), first);"; docs/keys/test/tables.test.mjs:55 — "the table of keys.modal is not current, run pnpm keys:build"; docs/keys/test/tables.test.mjs:63 — "assert.match(problems[0], /the table of keys\\.arrange is not current/);"; docs/keys/test/tables.test.mjs:71 — "assert.equal(stale.status, 1);"; docs/keys/test/tables.test.mjs:80 — "assert.equal(around, GUIDE);"; docs/keys/test/tables.test.mjs:93 — "assert.equal(await read(), guide);"; docs/keys/test/tables.test.mjs:99 — "failsWith('keys.other is no key context')"; docs/keys/test/tables.test.mjs:107 — "\| `alert-dismiss` \|" |  | 5 |
| Each commit on main keeps its own check | MET | .github/workflows/ci.yml:16 — "group: ci-${{ github.event_name == 'push' && github.sha \|\| github.ref }}"; .github/workflows/ci.yml:17 — "cancel-in-progress: true"; crates/mu-cli/tests/repo_config.rs:1335 — "serde_json::json!({"group": CI_GROUP, "cancel-in-progress": true})" |  | 5 |
| CI skips the Rust job for a change of only skipped paths | MET | .github/workflows/ci.yml:26 — "rust: ${{ steps.filter.outputs.rust != 'false' }}"; .github/workflows/ci.yml:37 — "token: ''"; .github/workflows/ci.yml:55 — "if: needs.affected.outputs.rust != 'false'"; crates/mu-cli/tests/repo_config.rs:563 — "\|\| !step["if"].is_null()"; crates/mu-cli/tests/repo_config.rs:577 — "if rust["needs"] != DECISION_JOB \|\| rust["if"] != RUST_CONDITION {"; crates/mu-cli/tests/repo_config.rs:1326 — "let gaps = decision_gaps(&repo_file(".github/workflows/ci.yml"));" |  | 5 |
| A push of the default keys checks the documentation | MET | hk.pkl:93 — "glob = List("docs/**", "architecture/**", "crates/mu-config/src/default-keys.toml")"; crates/mu-cli/tests/repo_config.rs:635 — "&& push.contains("\\"crates/mu-config/src/default-keys.toml\\""))"; crates/mu-cli/tests/repo_config.rs:1211 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);" |  | 5 |
| One list of paths has no exceptions | MET | hk.pkl:7 — "local skippedPaths = List("openspec/changes/**", "openspec/specs/**", "architecture/**", "docs/**", ".changes/**", "**/*"; .github/workflows/ci.yml:49 — "- '!**/*.md'"; .github/workflows/ci.yml:81 — "!**/*.md"; crates/mu-cli/tests/repo_config.rs:529 — "if filters != serde_json::json!({"rust": rust}) {"; crates/mu-cli/tests/repo_config.rs:1321 — "assert_eq!(gaps, Vec::<&str>::new());" |  | 5 |
| The push hook skips the Rust check for a push of only skipped paths | MET | hk.pkl:15 — "git diff --quiet --no-renames"; hk.pkl:86 — ""hook_stdin matches '\\\\n.' or not exec_ok('\\(pushDiff) . \\(pathspecs("exclude,glob", skippedPaths))')""; crates/mu-cli/tests/repo_config.rs:654 — "} else if check != step"; crates/mu-cli/tests/repo_config.rs:1211 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);" |  | 5 |
| Change notes are checked | MET | mise.toml:153 — "*) echo "$note: the name of a change note ends in .yaml" >&2; exit 1 ;;"; mise.toml:162 — "if ! yq -e '(.body // "") \| test("[^[:space:]]")' "$note" > /dev/null; then"; mise.toml:168 — "changie merge --dry-run \| diff - CHANGELOG.md"; mise.toml:16 — "changie = "1.27.0""; crates/mu-cli/tests/changelog.rs:66 — "assert!(output.status.success(), "{}", stderr(&output));"; crates/mu-cli/tests/changelog.rs:95 — "assert!(message.contains(reason), "{file}: {text:?}: {message}");"; crates/mu-cli/tests/changelog.rs:106 — "stdout(&output).contains("Added by hand.")," |  | 5 |
| The Rust job has no skipped file | MET | .github/workflows/ci.yml:73 — "sparse-checkout-cone-mode: false"; .github/workflows/ci.yml:74 — "sparse-checkout: \|"; crates/mu-cli/tests/repo_config.rs:540 — "if sparse != patterns {"; crates/mu-cli/tests/repo_config.rs:543 — "if checkout.is_none_or(\|step\| step["with"]["sparse-checkout-cone-mode"] != false) {"; crates/mu-cli/tests/repo_config.rs:1320 — "let gaps = path_list_gaps(&repo_file(".github/workflows/ci.yml"), &repo_file("hk.pkl"));" |  | 5 |
| A final version needs a passed Rust check | MET | mise.toml:310 — "uv run --script scripts/rust_check.py"; scripts/rust_check.py:73 — "if rust == {"success"}:"; scripts/rust_check.py:75 — "if rust == {"skipped"} and affected == {"success"}:"; scripts/rust_check.py:35 — "if answer.returncode != 0:"; scripts/test_rust_check.py:93 — "assert checked_commit(REPO, "c0") == checked"; scripts/test_rust_check.py:101 — "refuses("commit c1 did not pass")"; scripts/test_rust_check.py:115 — "refuses("commit c1 did not pass")"; scripts/test_rust_check.py:157 — "pytest.param(1, "[]", "GitHub did not answer", id="a failure"),"; scripts/test_rust_check.py:145 — "assert script.returncode == status, script.stderr"; crates/mu-cli/tests/release_tasks.rs:117 — "assert_eq!(output.status.code(), Some(1), "{output:?}");" |  | 5 |

## Post-merge proofs

| task | requirements | reviewed | ran | exit | commit |
|---|---|---|---|---|---|
| 6.1 | CI skips the Rust job for a change of only skipped paths | git fetch --quiet origin main && run="$(gh run list --workflow ci.yml --branch main --event push --status success --limit 50 --json databaseId,headSha --jq '.[] \| "\\(.databaseId) \\(.headSha)"' \| while read -r id sha; do git diff --quiet "$sha^" "$sha" -- . ':(exclude,glob)openspec/changes/**' ':(exclude,glob)openspec/specs/**' ':(exclude,glob)architecture/**' ':(exclude,glob)docs/**' ':(exclude,glob).changes/**' ':(exclude,glob)**/*.md' \|\| echo "$id"; done \| head -1)" && test -n "$run" && gh api "repos/mu-portal/mu-portal/actions/runs/$run/jobs" --jq '[.jobs[] \| select(.name \| startswith("rust")) \| .conclusion] \| unique == ["success"]' \| rg -x true | git fetch --quiet origin main && run="$(gh run list --workflow ci.yml --branch main --event push --status success --limit 50 --json databaseId,headSha --jq '.[] \| "\\(.databaseId) \\(.headSha)"' \| while read -r id sha; do git diff --quiet "$sha^" "$sha" -- . ':(exclude,glob)openspec/changes/**' ':(exclude,glob)openspec/specs/**' ':(exclude,glob)architecture/**' ':(exclude,glob)docs/**' ':(exclude,glob).changes/**' ':(exclude,glob)**/*.md' \|\| echo "$id"; done \| head -1)" && test -n "$run" && gh api "repos/mu-portal/mu-portal/actions/runs/$run/jobs" --jq '[.jobs[] \| select(.name \| startswith("rust")) \| .conclusion] \| unique == ["success"]' \| rg -x true | 0 | 39016d6d389cd3cb20adfc8cb5d458a2958325cc |
| 6.2 | CI skips the Rust job for a change of only skipped paths | git fetch --quiet origin main && run="$(gh run list --workflow ci.yml --branch main --event push --status success --limit 50 --json databaseId,headSha --jq '.[] \| "\\(.databaseId) \\(.headSha)"' \| while read -r id sha; do git diff --quiet "$sha^" "$sha" -- . ':(exclude,glob)openspec/changes/**' ':(exclude,glob)openspec/specs/**' ':(exclude,glob)architecture/**' ':(exclude,glob)docs/**' ':(exclude,glob).changes/**' ':(exclude,glob)**/*.md' && echo "$id"; done \| head -1)" && test -n "$run" && gh api "repos/mu-portal/mu-portal/actions/runs/$run/jobs" --jq '[.jobs[] \| select(.name \| startswith("rust")) \| .conclusion] \| unique == ["skipped"]' \| rg -x true | git fetch --quiet origin main && run="$(gh run list --workflow ci.yml --branch main --event push --status success --limit 50 --json databaseId,headSha --jq '.[] \| "\\(.databaseId) \\(.headSha)"' \| while read -r id sha; do git diff --quiet "$sha^" "$sha" -- . ':(exclude,glob)openspec/changes/**' ':(exclude,glob)openspec/specs/**' ':(exclude,glob)architecture/**' ':(exclude,glob)docs/**' ':(exclude,glob).changes/**' ':(exclude,glob)**/*.md' && echo "$id"; done \| head -1)" && test -n "$run" && gh api "repos/mu-portal/mu-portal/actions/runs/$run/jobs" --jq '[.jobs[] \| select(.name \| startswith("rust")) \| .conclusion] \| unique == ["skipped"]' \| rg -x true | 0 | 39016d6d389cd3cb20adfc8cb5d458a2958325cc |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The client binds what the file holds | crates/mu-tui/tests/keymap.rs: the_default_keymaps_hold_the_keys_of_the_file | covered | pass | 5 |
| The first key of an entry | crates/mu-tui/tests/keymap.rs: keys_of_lists_each_chord_of_an_entry | covered | pass | 5 |
| The file follows the rules of a layer | crates/mu-config/tests/keys.rs: the_default_keys_follow_the_rules_of_a_layer | covered | pass | 5 |
| A file that breaks a rule | crates/mu-config/tests/keys.rs: the_reader_refuses_a_bad_file | covered | pass | 5 |
| A guide that is current | docs/keys/test/tables.test.mjs: a current guide passes, and a second build changes nothing | covered | pass | 5 |
| A key that the guide does not have | docs/keys/test/tables.test.mjs: a key that the guide does not have names the table and the command | covered | pass | 5 |
| A row that somebody wrote by hand | docs/keys/test/tables.test.mjs: a row that somebody wrote by hand names the table | covered | pass | 5 |
| Text around a table | docs/keys/test/tables.test.mjs: the text around a table stays | covered | pass | 5 |
| A guide with no place for a table | docs/keys/test/tables.test.mjs: a guide with no place for a table fails and stays as it is | covered | pass | 5 |
| A table that is no key context | docs/keys/test/tables.test.mjs: a table that is no key context fails | covered | pass | 5 |
| A key with a mark of Markdown | docs/keys/test/tables.test.mjs: a key with a vertical bar stays in its cell | covered | pass | 5 |
| The run of a push has a group of its own | crates/mu-cli/tests/repo_config.rs: each_commit_on_main_keeps_its_run | covered | pass | 5 |
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 5 |
| A push to main gets the same decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 5 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 5 |
| The docs step of the push hook names the file | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 5 |
| The copies of the list are equal | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 5 |
| The condition asks git for the pushed changes | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 5 |
| A push of two refs | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 5 |
| A forced push that drops a commit | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 5 |
| A good tree passes | crates/mu-cli/tests/changelog.rs: the_notes_check_takes_a_good_tree | covered | pass | 5 |
| A note with no body | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 5 |
| A file with two notes | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 5 |
| A note with a kind that the configuration does not have | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 5 |
| A note that Changie does not read | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 5 |
| A changelog edited by hand | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 5 |
| The checkout leaves the skipped paths out | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 5 |
| Only text changed after a checked commit | scripts/test_rust_check.py: test_only_text_after_a_checked_commit | covered | pass | 5 |
| The last commit with a Rust check did not pass | scripts/test_rust_check.py: test_the_last_rust_check_did_not_pass | covered | pass | 5 |
| A commit with no decision | scripts/test_rust_check.py: test_a_commit_with_no_decision | covered | pass | 5 |
| No answer about the Rust check | scripts/test_rust_check.py: test_no_answer | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --test keys --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'` (round 5)
- exit 0: `cargo clippy -p mu-cli --tests --locked && ! rg -n 'spike_records|spike_crates_have|spike_pages_have|spike_sources_name|h2_headings' crates docs/src openspec/config.yaml .agents` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test changelog --locked` (round 5)
- exit 0: `mise run test:scripts && mise run docs:check && cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=scripts_task_runs_the_tests)'` (round 5)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 5)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 5)
- exit 0: `git worktree add --no-checkout --detach "$TMPDIR/no-text" HEAD && (cd "$TMPDIR/no-text" && yq '.jobs.rust.steps[0].with.sparse-checkout' "$OLDPWD/.github/workflows/ci.yml" | git sparse-checkout set --no-cone --stdin && git checkout --quiet && test -z "$(find . -name '*.md' -not -path './target/*')" && mise trust --quiet && mise run check); status=$?; git worktree remove --force "$TMPDIR/no-text"; test $status -eq 0` (round 5)
- exit 0: `mise run test:scripts && RELEASE_COMMIT="$(git rev-parse origin/main)" GITHUB_REPOSITORY=mu-portal/mu-portal uv run --script scripts/rust_check.py` (round 5)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:specs && cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=design_rules_cover_spikes)'` (round 5)
- exit 0: `mise run docs:check && mise run lint:specs` (round 5)
- exit 0: `mise run check && mise run hooks:check && mise run docs:check` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_notes_check_refuses_a_bad_tree)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_notes_check_takes_a_good_tree)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=the_gate_needs_the_rust_check)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=each_commit_on_main_keeps_its_run)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=one_path_list_decides_the_skip)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=scripts_task_runs_the_tests)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-config --test keys --locked -E 'test(=the_default_keys_follow_the_rules_of_a_layer)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-config --test keys --locked -E 'test(=the_reader_refuses_a_bad_file)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-tui --test keymap --locked -E 'test(=keys_of_lists_each_chord_of_an_entry)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_default_keymaps_hold_the_keys_of_the_file)'` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a current guide passes, and a second build changes nothing$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a guide with no place for a table fails and stays as it is$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a key that the guide does not have names the table and the command$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a key with a vertical bar stays in its cell$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a row that somebody wrote by hand names the table$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a table that is no key context fails$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^the command fails for a table that is not current$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^the text around a table stays$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_a_commit_with_no_decision` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_an_incomplete_list_of_checks` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_no_answer` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_no_checked_commit` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_only_text_after_a_checked_commit` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_the_exit_status_of_the_script` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_the_last_rust_check_did_not_pass` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_notes_check_refuses_a_bad_tree)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_notes_check_takes_a_good_tree)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=each_commit_on_main_keeps_its_run)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=one_path_list_decides_the_skip)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-config --test keys --locked -E 'test(=the_default_keys_follow_the_rules_of_a_layer)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-config --test keys --locked -E 'test(=the_reader_refuses_a_bad_file)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-tui --test keymap --locked -E 'test(=keys_of_lists_each_chord_of_an_entry)'` (round 5)
- exit 0: `mise exec -- cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_default_keymaps_hold_the_keys_of_the_file)'` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a current guide passes, and a second build changes nothing$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a guide with no place for a table fails and stays as it is$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a key that the guide does not have names the table and the command$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a key with a vertical bar stays in its cell$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a row that somebody wrote by hand names the table$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a table that is no key context fails$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^the text around a table stays$' docs/keys/test/tables.test.mjs` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_a_commit_with_no_decision` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_no_answer` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_only_text_after_a_checked_commit` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_the_last_rust_check_did_not_pass` (round 5)

## Dropped

None.

## Lens notes

- verify: Each read check of tasks.md holds: spikes.md, build.md, changelog.md, openspec/config.yaml, crate-tests.md, review.md and scripts.md make their statements.
- verify: The two open tasks of apply.json, 6.1 and 6.2, are proof tasks under the Post-merge heading.
- verify: design_rules_cover_spikes asserts only that openspec/config.yaml holds a rule text. The change only removes a part of this older test, and D5 of design.md keeps the rest, so this is no finding.
- verify: This batch read docs/pictures/test_make.py with make.py, relay.py and game.py and found no defect. Batch 2 grades the requirement that its task covers.
- verify: This batch did not read the changes for the lists of paths, the hooks, the concurrency group, the change notes and the release gate. Batches 2 and 3 grade their requirements.
- verify: The tests of ci.yml and hk.pkl compare workflow expressions and the hook condition with expected values. These expressions are logic that the project owns, and an edit of them makes the tests fail, so they are not graded as not-our-code.
- verify: If the filter step itself fails, the job affected fails, and GitHub then skips the job rust because a needed job failed. ci-ok is red in that case. D2 of design.md and the page contributing/build state this behavior, and I2 asks only that ci-ok is not green, so it lowers no grade.
- verify: The tasks 6.1 and 6.2 are open. They are proof tasks under Post-merge, so they are no finding. They show the filter on a real push to main, and each scenario has a test before the merge too.
- verify: docs/pictures/test_make.py was read for task 2.3. The waits of the stand-ins hold: game.py prints the connection before it sends the banner, and the stand-in server makes its socket file only after it read a line of each game.
- verify: This batch read the code and the tests of D9 and I6, and the parts of repo_config.rs that touch them. The other batches read the other decisions.
- verify: The only open tasks are 6.1 and 6.2, which are proof tasks under Post-merge.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: One group for all pushes fails"],"- **WHEN** the test of the repository configuration reads it"] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The new scenario on one group for all pushes states what a test reports, so only a test of the test helper can decide it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: A docs step without the file fails"],"- **GIVEN** a `hk.pkl` whose step for `docs:check` does not hold that path"] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The new scenario on a docs step without the keys file states what a test reports, so only a test of hook_gaps can decide it. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: A copy with another path fails"],"- **THEN** the test reports the place that differs"] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  | severity? should-fix 0.60 | The scenario on a copy with another path states what a test reports, so only a test of path_list_gaps can decide it. The delta carries it over from the main spec. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: A weaker condition fails"],"- **GIVEN** a `hk.pkl` whose condition leaves out the detection of a second ref"] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The scenario on a weaker push condition states what a test reports, so only a test of hook_gaps can decide it. The delta edits its GIVEN step. |
| R-5 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: A file filter in place of the condition fails"],"- **GIVEN** a `hk.pkl` whose step `check` has a `glob` or an `exclude`, or has no condition"] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The scenario on a file filter in place of the condition states what a test reports, so only a test of hook_gaps can decide it. The delta carries it over from the main spec. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A push to main uses the list and keeps its own run"],"That commit changes `Cargo.toml`, so its run has the job `rust`."] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  | severity? blocker 0.72 | A release commit normally does not change Cargo.toml, because Cargo.toml already holds the version of the next release. It then changes only CHANGELOG.md and .changes/, so its run skips the job rust and the release gate accepts a green ci-ok with no Rust check behind it, even if the last code commit is red. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The default keys are a TOML file in mu-config"],"The function refuses the value `none`, a table that is no key context, and each other key at the top level."] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | ped-6: No task names a test in which the reader of the default keys refuses `none`, an unknown table or an unknown top-level key. The one planned test reads the good file only, so it passes with each refusal broken.; pfi-1: The reader of the keys file must split [keys] into key contexts and refuse other tables, which key_tables already does. D3 and Reuse name only check_keys, and key_tables takes a sorted map that loses the file order. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: The client binds exactly the keys of the file, in its order. Enforced: `crates/mu-config/src/default_keys.rs`."] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The test of I4 takes its expected keys from the reader that it must check. mu-tui has no TOML reader, so the_default_keymaps_hold_the_keys_of_the_file still passes if default_keys.rs drops a row or changes the order. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","Post-merge"],"make sure that its run on `main` skipped the job `rust` and passed"] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The proof after the merge passes if the filter answers false for every push to main. It looks for one green run with a skipped job rust, does not look at the files of that commit, and no task shows that a code push runs the job. |
| R-10 | 1 | 3 | should-fix | deviates-design | drift | ["artifact",["design.md","D7: Two instructions for CodeRabbit"],"A change of only text content must start no Rust build. So no Rust test depends on a text that people write."] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  | scope? in-change 0.87 | The two CodeRabbit texts restate the rule that D6 gives to the build page, in settings that no check compares. CodeRabbit already reads that page as a guideline for crates/**. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Migration Plan"],"To take the change back, revert the pull request. No stored data and no setting of GitHub changes."] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  | severity? should-fix 0.65 | The rollback is only a revert of the pull request, but the two CodeRabbit instructions live in the web settings. After a revert they stay active and flag the restored read paths and page tests. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: A Node script writes the tables of the guide"],"The script replaces what stands between the two comments, and nothing else."] | resolved | resolved in round 3 from fixed 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | No scenario and no entry of Not covered says what the script does with a place whose end comment is missing. A search for the next end comment then takes in the text and the start comment of the next table. |
| R-13 | 3 | 4 | blocker | in-change | false-test | ["path","scripts/test_rust_check.py",79] | resolved | resolved in round 4 from fixed 9b7aed66ffa5eb2847359e357f03e0b67bfcea1a | 3 |  | severity? should-fix 0.69 | ver-2.1: test_no_answer still passes if the check of the exit status of gh is removed. With status 1, the text "" is refused by the JSON error and the text "[]" by the refusal for no checked commit, and the test accepts any reason.; ver-3.1: test_no_answer still passes when the check of the exit status of gh is removed. With status 1, the empty text is refused by the JSON error branch, and the text [] is refused by the final 'None of the last' branch. The expected reason is an empty pattern, which matches each refusal. |
| R-14 | 3 | 4 | should-fix | in-change | false-test | ["path","scripts/test_rust_check.py",53] | resolved | resolved in round 4 from fixed 9b7aed66ffa5eb2847359e357f03e0b67bfcea1a | 3 |  | severity? blocker 0.83 | The tests of a refusal assert only that checked_commit raises Refused. No test runs main() on a refusal, so the script can end with status 0 or print no commit, and every test still passes. The gate then lets the release through. The Rust test of the gate uses a stand-in for uv, so it does not see this either. |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A final version needs a passed Rust check"] | resolved | resolved in round 4 from fixed 9b7aed66ffa5eb2847359e357f03e0b67bfcea1a | 3 |  |  | the requirement 'A final version needs a passed Rust check' is PARTIAL: The code holds for the whole requirement, and only the tests fall short. The one test of the scenario 'No answer about the Rust check' passes with the check of the exit status of gh removed (ver-1). No test fails if main() returns 0 after a refusal, which would let the release through in the three scenarios where the gate must fail (ver-2). |

## Reviewed files

| path | content | patch |
|---|---|---|
| .claude/rules/crate-tests.md | b27a8017fff9e60f47f0ec80bb02f7aae0ac8557 | sha256:4e331dda1e49df25e76c6ecce3fb5bab63ed1a3fc0553d625e05e28ec29bc2c0 |
| .claude/rules/script-tests.md | f7e9ea6f34b7e2ed7e3a26bcb47bc4b19ed6b45d | sha256:e33a165c9f578d090a66752991064a030c42aec5ee05968537dd3dc10ef2500e |
| .github/workflows/ci.yml | d82868c7e9e4569f04306e04e2b6acb369259b32 | sha256:37833fb70eb160b614db9f37fe2b10b00e7f2b951bb2d8462acb7d535a0eddc7 |
| .github/workflows/release-start.yml | 79396ca0f57305610aeeb40030f21109cbc50ccf | sha256:3e707d819383141467030821245fe164595efa2291051000c7ca52de5b5f7a39 |
| .github/workflows/release-verify.yml | 7f5b4a976da159a9fac54b7170cd607aec02952b | sha256:a4fc95fa08ebd8647cfaa3b7ed1c7125a126d3ab8cf5e93de1c7c46b7f2d5b4c |
| Cargo.lock | 3ac5bf4ce6453d2f775f206a22f2ae9d48236bd7 | sha256:fce088e5d9a28e205ffe81a05724a2a70becc48a26c08fe8ae5b25bf40b6c7f7 |
| Cargo.toml | 9104ed9d38e762956cb30a7b2093078f02a467b4 | sha256:078005405e138c295ae8fe78b062566aab7ee556aae7356cad4ed0e368705556 |
| architecture/model.c4 | 15a7ebb6416bd39ab88511ee9c08a37c380fc235 | sha256:c35ee44aaa105329d1bec5fc79d4cd9ee74c6e06c6a7bf16ed355ade6e05ef08 |
| crates/mu-cli/Cargo.toml | c8182d1decb7e2f0f984a6d27ffe9e2f1f11f717 | sha256:9157350fdf02ecd7ec413cb7924777c4413326c256bd57de6b9edc4b46cab9a5 |
| crates/mu-cli/tests/changelog.rs | 105da16ad5aa5f1b8953053d7ddf2969e38f3d87 | sha256:50e3bc20bf4e374e07fa62a6b05ccf6b7538a72b2f7c5f1368c41b3c850fe044 |
| crates/mu-cli/tests/pictures_task.rs | absent | sha256:f46da1378dbe5f3797fa330f90b484e084f26ee43eaf47a193a14dcc2450094f |
| crates/mu-cli/tests/release_tasks.rs | 8a423ab233c1e09296ef4f016a59f0f76ea6719a | sha256:da2ff950fbe30f53239c607670d1249f2130e6be62d9f3954c8431b455e1124b |
| crates/mu-cli/tests/repo_config.rs | 196d1db3c130d444bac2672afd9a1e427111b777 | sha256:354fa02b4f5cb4158da4461fccdc5f7282c7e2f53f083292a6aaec264e5204f8 |
| crates/mu-cli/tests/spike_records.rs | absent | sha256:d9225c15bfbc234e2768a0a06d16ef82bbb8614659cd9e59c4ba63472424f26f |
| crates/mu-cli/tests/support/mod.rs | 4e2c9428c00fa9a83b6b6312f0f4ec93e05dee60 | sha256:14a21b545e0ff0310718d3dfca39e934660c4595364c2cfad4ec1799ee2964ed |
| crates/mu-cli/tests/workspace_boundary.rs | 242e3ee4c78e0893c08caf629337032f5f26eab3 | sha256:5d75384f9849a16bc3fd7ac859209a9cfb00ba20d7d003a7662d9cc7b87c36c7 |
| crates/mu-config/src/default-keys.toml | 91c3db488833888e0338e2f30ce1d1379d1145dd | sha256:0e2c1d3e70138c87fbe38e2112f47d233cd0d82bfb0ec4f4ae8ad125e6ae96d9 |
| crates/mu-config/src/default_keys.rs | 03de9f073dbee94ae8a03d05931ce90f8ee22d5a | sha256:800cc3446c473591b7182d04d62487816d68a1f81ecc73d70f659ba28ec616ea |
| crates/mu-config/src/layer.rs | dbe089e13078dfb94f045fd3f802492f59f67dc2 | sha256:04885fb68d1ea1c2210c637e6b61dfd91c1ca19b1de5c0a143b6788b35018dca |
| crates/mu-config/src/lib.rs | 1c9df601a38ac9d42941986b91339b1f1b7a35d7 | sha256:556d6f83b7c64286045732eadd4ef5e714b1badfb4f05d199d71ecee55e14b04 |
| crates/mu-config/tests/keys.rs | 4444fd2877b803c0a1f41432445eedd8747d366a | sha256:b8fb611890675a946cfb0d503101c6af1600ba7e74ae930928f3b9676bf58827 |
| crates/mu-tui/src/keymap.rs | c776f45b7e7088d74a776524bea6e712dbe78457 | sha256:7e59618ac42a782b7cd62194eda62a68adc3a95f31bfdd1293ba3de7ac9dc51d |
| crates/mu-tui/tests/keymap.rs | 57227353ed6d77313d4b73b7d005a5a34e59e8c4 | sha256:052562e6abab241960d00b2f31fa2a5bf6f1ee31e26b20459ccc450efd4b7188 |
| docs/keys/tables.mjs | 06410ef5941984fe7e4632f22120ca8d3109b2ba | sha256:66b8a735b002d2687d01dfe3601f8cf516f7c5651af72cc84c4b096ea701bad6 |
| docs/keys/test/tables.test.mjs | 3d2cad0b9d53d58622bf76f90ad5f3d8d5c73c9b | sha256:ee399cb08d68273b6b80d70f8aaa4d1b238336eed991048eb6f826f6fc4b25a9 |
| docs/package.json | d353de43e7511f128bb791e7a589615c7103883a | sha256:f87259882fa2b83bcd9e9166c0ff1d1b216da1cc5dd840861fcc380419a2158d |
| docs/pictures/test_make.py | 864e822f82c7439fdfe29294c124a24cd231d87e | sha256:214363fac4465ee4a116094091f6a452a125b18e046c40f2132acb57a90ced6e |
| docs/pnpm-lock.yaml | 434138ce941ce40f9f8fd090468ba1cc57c8cbba | sha256:361a6d0e99fffa49bce4019853d4692fd28e3b01b402ff2bec5d78ac17cca948 |
| docs/src/content/docs/architecture/crate-layout.mdx | f12c9048bdb886e493dad20f356e106f4330639d | sha256:aa3c2452f6556cb358fe9f611e338ed0be3790beb94e596e7353d60e808e610e |
| docs/src/content/docs/contributing/build.md | a33be6d865339161a2e2730536bf8ce89320fed2 | sha256:e269e53f03712e22b6c165a3397e469944a035bc8ba013ab6c1d0aca3d0e72cb |
| docs/src/content/docs/contributing/changelog.md | 61d2d71f4954a347d2c79d3ed467557d9cd4fd0b | sha256:22bc2357bd309f6e28a6a1e4ae3d30e4d0cef959528991e8b6a61c1a579fee17 |
| docs/src/content/docs/contributing/review.md | a179ff17c464aa0b38cd2cd33af8c8bbc51a9fd8 | sha256:a3b8784dfe707d6fe77c82af4b58896d4c1d1610bfb26f8fe95b505020c42b19 |
| docs/src/content/docs/contributing/scripts.md | 133d08d56a0e60698bdc0043ea950f2f751ffe08 | sha256:e4b5eb16a454530a8aa4feee924342dfd704377c33889609c019301072c4dfbe |
| docs/src/content/docs/contributing/site.md | cf676bcc7b03b252e88e0cbbdf7101e35b05b14c | sha256:3e9e861fdb6443366f45c5f2db2c392c6abd6ad750d7070dcaf00d105f2ad76a |
| docs/src/content/docs/contributing/spikes.md | 5f2ad8cc231f37b3da11725c511f7b1f3e5727ca | sha256:1d8c8a86a162ebf9b7900995a8297a28df77410bb8108bcfe4ad46e3e7222ca0 |
| docs/src/content/docs/contributing/workspace.md | a3d36470ebdd59b9b1c12df9e5fdc1c79b39e4b4 | sha256:992e6a01fa1f06447b7e547a1f555a2bdf5b0746537bd48b5e1da61bf1865a37 |
| docs/src/content/docs/guides/client.md | c0bc7848224e95b8590b4fcacbb3c309a3ce6f36 | sha256:7a2f88e58fd584b9732bf4229eee19d53a74eb020702d28a2d69c4884f453ef1 |
| hk.pkl | 72c303a73d77049f04ba726cf67ca0932d22371f | sha256:cbb14532482637c2192d543dbc63b417a3a8ec457871a24e7cb4c7db2ae5fffc |
| mise.toml | 81f176d14262f79122d58ac1cdb65a1d64ccc4d2 | sha256:0a71cf26d85f01f38561d89de2e53076e4eacd32b625ac6c26ecf9fadf46f114 |
| openspec/changes/no-rust-for-text/.openspec.yaml | 386004272121bbd8242f671c15c71fde82bd6ac8 |  |
| openspec/changes/no-rust-for-text/clarify.md | e83d652b7e8a3b5b36cfcbed54dbcfcaa9ecf1d2 |  |
| openspec/changes/no-rust-for-text/design.md | 4151faf0d35d7b4ba9c1111680592ccbc29d312c |  |
| openspec/changes/no-rust-for-text/explore.md | e8f571356821899bca0912a46158eefa5b64d6d5 |  |
| openspec/changes/no-rust-for-text/proposal.md | 29e8d53e7ff73e66ac800334782a68eee199b853 |  |
| openspec/changes/no-rust-for-text/specs/client-config/spec.md | b095aa5385e5cf9b72a7373683b46ce454525458 |  |
| openspec/changes/no-rust-for-text/specs/developer-workflow/spec.md | 3ae09fb763a4ef749aabf08ac20611fbbf982df8 |  |
| openspec/changes/no-rust-for-text/specs/release/spec.md | f911c09fda165e151e21f1d9150c74e47dadaf5a |  |
| openspec/changes/no-rust-for-text/tasks.md | sha256:53ef2a245db76caea9a92384b08666931264a55d2b1f83a7864ad1a0e5cff1f1 |  |
| openspec/config.yaml | 032662fb01b18ca63edb19396e83b448e1fade84 | sha256:f7c91f0fd875ee937ee4c7d1e18dca2e1e3eacf7a608ec0148842f1787a5535f |
| openspec/review.json | absent |  |
| pytest.toml | 825a6b877d190b5cfc510b6f8080a4393f23c171 | sha256:1b1ebd7080e782754c505ce869089033b3eac121915b13f2623d4f163e03db0a |
| scripts/rust_check.py | c8a86e8adb539f6e122852fac6beec70ccf32dd9 | sha256:a356dde03fe405a221d2d387a3f45102bf8aa7e96d95d5dc20c814264c7933f4 |
| scripts/test_rust_check.py | e1c5eca5a6727d537d369655400f331b1c91710d | sha256:7e345ab422686c52ac330d8b6446e70acccec482c55a1b7dfce46070b0b2cf0d |

## Plan review (2026-12-24)

Verdict approve at head 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
