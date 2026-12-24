---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-24T03:15:46+00:00
head: c7651439cf4ece1e2f6b87b353f4f66f04008255
round: 3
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
| R-13 | verify | blocker | in-change | ver-2.1: test_no_answer still passes if the check of the exit status of gh is removed. With status 1, the text "" is refused by the JSON error and the text "[]" by the refusal for no checked commit, and the test accepts any reason.; ver-3.1: test_no_answer still passes when the check of the exit status of gh is removed. With status 1, the empty text is refused by the JSON error branch, and the text [] is refused by the final 'None of the last' branch. The expected reason is an empty pattern, which matches each refusal. | scripts/test_rust_check.py:79 — "for status, text in [(1, ""), (1, "[]"), (0, ""), (0, "[]")]:" | ver-2.1: Give each case its own reason in test_no_answer: "GitHub did not answer" for status 1, "GitHub gave no JSON" for an empty text with status 0, and "None of the last" for "[]" with status 0. Then the test fails without the check of the exit status.; ver-3.1: Give each case of test_no_answer its own expected reason: 'did not answer' for status 1, 'no JSON' for status 0 with an empty text, and 'None of the last' for status 0 with []. |  | severity? should-fix 0.69 | false-test |
| R-16 | verify | blocker | in-change | the requirement 'A final version needs a passed Rust check' is PARTIAL: The code holds for the whole requirement, and only the tests fall short. The one test of the scenario 'No answer about the Rust check' passes with the check of the exit status of gh removed (ver-1). No test fails if main() returns 0 after a refusal, which would let the release through in the three scenarios where the gate must fail (ver-2). | review > requirement — "A final version needs a passed Rust check" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-14 | verify | should-fix | in-change | The tests of a refusal assert only that checked_commit raises Refused. No test runs main() on a refusal, so the script can end with status 0 or print no commit, and every test still passes. The gate then lets the release through. The Rust test of the gate uses a stand-in for uv, so it does not see this either. | scripts/test_rust_check.py:53 — "with self.assertRaisesRegex(Refused, reason):" | Let the helper refuses call rust_check.main() with GITHUB_REPOSITORY and RELEASE_COMMIT set, and assert that it returns 1 and that stderr holds the reason. |  | severity? blocker 0.83 | false-test |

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

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One file holds the default keys | MET | crates/mu-tui/src/keymap.rs:422 — "for (sequence, entry) in default_keys().of(context) {"; crates/mu-config/src/default_keys.rs:101 — "parse_default_keys(include_str!("default-keys.toml"))"; crates/mu-config/src/default_keys.rs:77 — "let bindings = check_keys(context, names.iter().map(\|(key, entry)\| (key, entry)))"; crates/mu-tui/tests/keymap.rs:436 — "assert_eq!(keymap.chords().collect::<Vec<_>>(), chords, "{context:?}");"; crates/mu-tui/tests/keymap.rs:464 — "assert_eq!(names, ["enter", "ctrl+m"]);"; crates/mu-config/tests/keys.rs:757 — "assert_eq!(read, rows, "{context:?}");"; crates/mu-config/tests/keys.rs:706 — "assert_eq!(silent, None, "{context:?}");"; crates/mu-config/tests/keys.rs:732 — "assert!(error.starts_with(reason), "{text}: {error}");" |  | 3 |
| The documentation check compares the tables of the default keys | MET | docs/keys/tables.mjs:97 — "the table of ${context} is not current, run pnpm keys:build"; docs/keys/tables.mjs:108 — "if (problems.length > 0) throw new KeysError(problems.join('\\n'));"; docs/keys/tables.mjs:89 — "await writeFile(guideFile, out + guide.slice(from));"; mise.toml:238 — ""pnpm keys:check", "pnpm keys:test""; docs/keys/test/tables.test.mjs:48 — "assert.equal(await read(), first);"; docs/keys/test/tables.test.mjs:53 — "['guides/client.md: the table of keys.modal is not current, run pnpm keys:build']"; docs/keys/test/tables.test.mjs:61 — "assert.match(problems[0], /the table of keys\\.arrange is not current/);"; docs/keys/test/tables.test.mjs:67 — "assert.equal(around, GUIDE);"; docs/keys/test/tables.test.mjs:80 — "assert.equal(await read(), guide);"; docs/keys/test/tables.test.mjs:87 — "await assert.rejects(check(guideFile, keysFile), failsWith('keys.other is no key context'));"; docs/keys/test/tables.test.mjs:94 — "assert.ok((await read()).includes('\\n\| `\\\\\|` \| `alert-dismiss` \|\\n'));" |  | 3 |
| Each commit on main keeps its own check | MET | .github/workflows/ci.yml:16 — "group: ci-${{ github.event_name == 'push' && github.sha \|\| github.ref }}"; .github/workflows/ci.yml:17 — "cancel-in-progress: true"; crates/mu-cli/tests/repo_config.rs:1328 — "serde_json::json!({"group": CI_GROUP, "cancel-in-progress": true})" |  | 3 |
| CI skips the Rust job for a change of only skipped paths | MET | .github/workflows/ci.yml:25 — "rust: ${{ steps.filter.outputs.rust != 'false' }}"; .github/workflows/ci.yml:36 — "token: ''"; .github/workflows/ci.yml:53 — "if: needs.affected.outputs.rust != 'false'"; crates/mu-cli/tests/repo_config.rs:554 — "if job["outputs"]["rust"] != RUST_DECISION {"; crates/mu-cli/tests/repo_config.rs:564 — "\|\| !step["with"]["base"].is_null()"; crates/mu-cli/tests/repo_config.rs:1319 — "let gaps = decision_gaps(&repo_file(".github/workflows/ci.yml"));" |  | 3 |
| A push of the default keys checks the documentation | MET | hk.pkl:94 — "glob = List("docs/**", "architecture/**", "crates/mu-config/src/default-keys.toml")"; crates/mu-cli/tests/repo_config.rs:629 — "&& push.contains("\\"crates/mu-config/src/default-keys.toml\\""))"; crates/mu-cli/tests/repo_config.rs:1205 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);" |  | 3 |
| One list of paths has no exceptions | MET | hk.pkl:7 — "local skippedPaths = List("openspec/changes/**", "openspec/specs/**", "architecture/**", "docs/**", ".changes/**", "**/*"; .github/workflows/ci.yml:42 — "- '**'"; .github/workflows/ci.yml:73 — "/*"; crates/mu-cli/tests/repo_config.rs:529 — "if filters != serde_json::json!({"rust": rust}) {"; crates/mu-cli/tests/repo_config.rs:1313 — "let gaps = path_list_gaps(&repo_file(".github/workflows/ci.yml"), &repo_file("hk.pkl"));" |  | 3 |
| The push hook skips the Rust check for a push of only skipped paths | MET | hk.pkl:15 — "? from_ref + '..' : 'refs/remotes/origin/main...') + to_ref + ' --""; hk.pkl:87 — "not exec_ok('\\(pushDiff) . \\(pathspecs("exclude,glob", skippedPaths))')""; crates/mu-cli/tests/repo_config.rs:648 — "} else if check != step"; crates/mu-cli/tests/repo_config.rs:1205 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);" |  | 3 |
| Change notes are checked | MET | mise.toml:16 — "changie = "1.27.0""; mise.toml:146 — "*) echo "$note: the name of a change note ends in .yaml" >&2; exit 1 ;;"; mise.toml:161 — "changie merge --dry-run \| diff - CHANGELOG.md"; crates/mu-cli/tests/changelog.rs:65 — "assert!(output.status.success(), "{}", stderr(&output));"; crates/mu-cli/tests/changelog.rs:94 — "assert!(message.contains(reason), "{file}: {text:?}: {message}");"; crates/mu-cli/tests/changelog.rs:105 — "stdout(&output).contains("Added by hand.")," |  | 3 |
| The Rust job has no skipped file | MET | .github/workflows/ci.yml:71 — "sparse-checkout-cone-mode: false"; .github/workflows/ci.yml:79 — "!**/*.md"; crates/mu-cli/tests/repo_config.rs:540 — "if sparse != patterns {"; crates/mu-cli/tests/repo_config.rs:543 — "if checkout.is_none_or(\|step\| step["with"]["sparse-checkout-cone-mode"] != false) {" |  | 3 |
| A final version needs a passed Rust check | PARTIAL | mise.toml:295 — "uv run --script scripts/rust_check.py"; scripts/rust_check.py:65 — "if rust == {"success"}:"; scripts/rust_check.py:67 — "if rust == {"skipped"} and affected == {"success"}:"; scripts/test_rust_check.py:62 — "self.assertEqual(checked_commit(REPO, "c0"), checked)"; crates/mu-cli/tests/release_tasks.rs:112 — "assert_eq!(tools.calls("uv").len(), 1);" | The code holds for the whole requirement, and only the tests fall short. The one test of the scenario 'No answer about the Rust check' passes with the check of the exit status of gh removed (ver-1). No test fails if main() returns 0 after a refusal, which would let the release through in the three scenarios where the gate must fail (ver-2). | 3 |

## Post-merge proofs

| task | requirements | reviewed | ran | exit | commit |
|---|---|---|---|---|---|
| 6.1 | CI skips the Rust job for a change of only skipped paths | git fetch --quiet origin main && run="$(gh run list --workflow ci.yml --branch main --event push --status success --limit 50 --json databaseId,headSha --jq '.[] \| "\\(.databaseId) \\(.headSha)"' \| while read -r id sha; do git diff --quiet "$sha^" "$sha" -- . ':(exclude,glob)openspec/changes/**' ':(exclude,glob)openspec/specs/**' ':(exclude,glob)architecture/**' ':(exclude,glob)docs/**' ':(exclude,glob).changes/**' ':(exclude,glob)**/*.md' \|\| echo "$id"; done \| head -1)" && test -n "$run" && gh api "repos/mu-portal/mu-portal/actions/runs/$run/jobs" --jq '[.jobs[] \| select(.name \| startswith("rust")) \| .conclusion] \| unique == ["success"]' \| rg -x true |  |  |  |
| 6.2 | CI skips the Rust job for a change of only skipped paths | git fetch --quiet origin main && run="$(gh run list --workflow ci.yml --branch main --event push --status success --limit 50 --json databaseId,headSha --jq '.[] \| "\\(.databaseId) \\(.headSha)"' \| while read -r id sha; do git diff --quiet "$sha^" "$sha" -- . ':(exclude,glob)openspec/changes/**' ':(exclude,glob)openspec/specs/**' ':(exclude,glob)architecture/**' ':(exclude,glob)docs/**' ':(exclude,glob).changes/**' ':(exclude,glob)**/*.md' && echo "$id"; done \| head -1)" && test -n "$run" && gh api "repos/mu-portal/mu-portal/actions/runs/$run/jobs" --jq '[.jobs[] \| select(.name \| startswith("rust")) \| .conclusion] \| unique == ["skipped"]' \| rg -x true |  |  |  |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The client binds what the file holds | crates/mu-tui/tests/keymap.rs: the_default_keymaps_hold_the_keys_of_the_file | covered | pass | 3 |
| The first key of an entry | crates/mu-tui/tests/keymap.rs: keys_of_lists_each_chord_of_an_entry | covered | pass | 3 |
| The file follows the rules of a layer | crates/mu-config/tests/keys.rs: the_default_keys_follow_the_rules_of_a_layer | covered | pass | 3 |
| A file that breaks a rule | crates/mu-config/tests/keys.rs: the_reader_refuses_a_bad_file | covered | pass | 3 |
| A guide that is current | docs/keys/test/tables.test.mjs: a current guide passes, and a second build changes nothing | covered | pass | 3 |
| A key that the guide does not have | docs/keys/test/tables.test.mjs: a key that the guide does not have names the table and the command | covered | pass | 3 |
| A row that somebody wrote by hand | docs/keys/test/tables.test.mjs: a row that somebody wrote by hand names the table | covered | pass | 3 |
| Text around a table | docs/keys/test/tables.test.mjs: the text around a table stays | covered | pass | 3 |
| A guide with no place for a table | docs/keys/test/tables.test.mjs: a guide with no place for a table fails and stays as it is | covered | pass | 3 |
| A table that is no key context | docs/keys/test/tables.test.mjs: a table that is no key context fails | covered | pass | 3 |
| A key with a mark of Markdown | docs/keys/test/tables.test.mjs: a key with a vertical bar stays in its cell | covered | pass | 3 |
| The run of a push has a group of its own | crates/mu-cli/tests/repo_config.rs: each_commit_on_main_keeps_its_run | covered | pass | 3 |
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| A push to main gets the same decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| The docs step of the push hook names the file | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 3 |
| The copies of the list are equal | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 3 |
| The condition asks git for the pushed changes | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 3 |
| A push of two refs | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 3 |
| A forced push that drops a commit | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 3 |
| A good tree passes | crates/mu-cli/tests/changelog.rs: the_notes_check_takes_a_good_tree | covered | pass | 3 |
| A note with no body | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 3 |
| A file with two notes | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 3 |
| A note with a kind that the configuration does not have | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 3 |
| A note that Changie does not read | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 3 |
| A changelog edited by hand | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 3 |
| The checkout leaves the skipped paths out | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 3 |
| Only text changed after a checked commit | scripts/test_rust_check.py: test_only_text_after_a_checked_commit | covered | pass | 3 |
| The last commit with a Rust check did not pass | scripts/test_rust_check.py: test_the_last_rust_check_did_not_pass | partial | pass | 3 |
| A commit with no decision | scripts/test_rust_check.py: test_a_commit_with_no_decision | partial | pass | 3 |
| No answer about the Rust check | scripts/test_rust_check.py: test_no_answer | partial | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --test keys --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'` (round 3)
- exit 0: `cargo clippy -p mu-cli --tests --locked && ! rg -n 'spike_records|spike_crates_have|spike_pages_have|spike_sources_name|h2_headings' crates docs/src openspec/config.yaml .agents` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test changelog --locked` (round 3)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 3)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 3)
- exit 0: `git worktree add --no-checkout --detach "$TMPDIR/no-text" HEAD && (cd "$TMPDIR/no-text" && yq '.jobs.rust.steps[0].with.sparse-checkout' "$OLDPWD/.github/workflows/ci.yml" | git sparse-checkout set --no-cone --stdin && git checkout --quiet && test -z "$(find . -name '*.md' -not -path './target/*')" && mise trust --quiet && mise run check); status=$?; git worktree remove --force "$TMPDIR/no-text"; test $status -eq 0` (round 3)
- exit 0: `mise run test:scripts && RELEASE_COMMIT="$(git rev-parse origin/main)" GITHUB_REPOSITORY=mu-portal/mu-portal uv run --script scripts/rust_check.py` (round 3)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run lint:specs && cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=design_rules_cover_spikes)'` (round 3)
- exit 0: `mise run check && mise run hooks:check && mise run docs:check` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_notes_check_refuses_a_bad_tree)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_notes_check_takes_a_good_tree)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=each_commit_on_main_keeps_its_run)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=one_path_list_decides_the_skip)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-config --test keys --locked -E 'test(=the_default_keys_follow_the_rules_of_a_layer)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-config --test keys --locked -E 'test(=the_reader_refuses_a_bad_file)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-tui --test keymap --locked -E 'test(=keys_of_lists_each_chord_of_an_entry)'` (round 3)
- exit 0: `mise exec -- cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_default_keymaps_hold_the_keys_of_the_file)'` (round 3)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a current guide passes, and a second build changes nothing$' docs/keys/test/tables.test.mjs` (round 3)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a guide with no place for a table fails and stays as it is$' docs/keys/test/tables.test.mjs` (round 3)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a key that the guide does not have names the table and the command$' docs/keys/test/tables.test.mjs` (round 3)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a key with a vertical bar stays in its cell$' docs/keys/test/tables.test.mjs` (round 3)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a row that somebody wrote by hand names the table$' docs/keys/test/tables.test.mjs` (round 3)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^a table that is no key context fails$' docs/keys/test/tables.test.mjs` (round 3)
- exit 0: `node --test --test-reporter=tap --test-name-pattern='^the text around a table stays$' docs/keys/test/tables.test.mjs` (round 3)
- exit 0: `python -m unittest discover -s scripts -k test_only_text_after_a_checked_commit` (round 3)
- exit 0: `python -m unittest discover -s scripts -k test_the_last_rust_check_did_not_pass` (round 3)
- exit 0: `python -m unittest discover -s scripts -k test_a_commit_with_no_decision` (round 3)
- exit 0: `python -m unittest discover -s scripts -k test_no_answer` (round 3)

## Dropped

None.

## Lens notes

- verify: The six read checks of tasks.md hold: spikes.md, build.md, changelog.md, openspec/config.yaml, .claude/rules/crate-tests.md and review.md each make their statement.
- verify: The only open tasks are 6.1 and 6.2. Both are proof tasks under Post-merge.
- verify: The rows of default-keys.toml agree in key, entry and order with the four keymaps that the keymap.rs of the main checkout still builds in code. That was a comparison by reading, not by a run.
- verify: The tests of docs/keys/tables.mjs call build() and check() directly. No test runs main(), which turns the list of problems into exit status 1. By reading, main() throws a KeysError for each problem and the process exits with 1.
- verify: For batch 3, which grades the release gate: test_no_answer in scripts/test_rust_check.py line 78 accepts any Refused, because refuses("") matches each reason. By reading, its two cases with status 1 still raise Refused if the check of the return code in gh() goes away, from the JSON error or from the empty list of commits.
- verify: ver-1 is about a test of the requirement "A final version needs a passed Rust check", which another batch grades. If that batch has the same finding, the two are one defect.
- verify: The proof tasks 6.1 and 6.2 stay open until after the merge. Tests at head cover each scenario of their requirement, so no row has the status post-merge.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not judge them.
- verify: No test covers the refusal of a list of check runs that is shorter than total_count (scripts/rust_check.py:58). No scenario names it.
- verify: hook_gaps in crates/mu-cli/tests/repo_config.rs asks for the step of test:audit but not for the new step of test:scripts, so nothing fails if hk.pkl loses that step. No requirement of this batch asks for it.
- verify: The code of D9 and of I6 agrees with the design: the table of check runs, the limit of 100 commits, the first parents, the pin of uv, and install_args with no cache in both jobs of the gate.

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
| R-13 | 3 | 3 | blocker | in-change | false-test | ["path","scripts/test_rust_check.py",79] | fixed | 9b7aed66ffa5eb2847359e357f03e0b67bfcea1a | 3 |  | severity? should-fix 0.69 | ver-2.1: test_no_answer still passes if the check of the exit status of gh is removed. With status 1, the text "" is refused by the JSON error and the text "[]" by the refusal for no checked commit, and the test accepts any reason.; ver-3.1: test_no_answer still passes when the check of the exit status of gh is removed. With status 1, the empty text is refused by the JSON error branch, and the text [] is refused by the final 'None of the last' branch. The expected reason is an empty pattern, which matches each refusal. |
| R-14 | 3 | 3 | should-fix | in-change | false-test | ["path","scripts/test_rust_check.py",53] | fixed | 9b7aed66ffa5eb2847359e357f03e0b67bfcea1a | 3 |  | severity? blocker 0.83 | The tests of a refusal assert only that checked_commit raises Refused. No test runs main() on a refusal, so the script can end with status 0 or print no commit, and every test still passes. The gate then lets the release through. The Rust test of the gate uses a stand-in for uv, so it does not see this either. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A final version needs a passed Rust check"] | fixed | 9b7aed66ffa5eb2847359e357f03e0b67bfcea1a | 3 |  |  | the requirement 'A final version needs a passed Rust check' is PARTIAL: The code holds for the whole requirement, and only the tests fall short. The one test of the scenario 'No answer about the Rust check' passes with the check of the exit status of gh removed (ver-1). No test fails if main() returns 0 after a refusal, which would let the release through in the three scenarios where the gate must fail (ver-2). |

## Reviewed files

| path | content | patch |
|---|---|---|
| .claude/rules/crate-tests.md | b27a8017fff9e60f47f0ec80bb02f7aae0ac8557 | sha256:4e331dda1e49df25e76c6ecce3fb5bab63ed1a3fc0553d625e05e28ec29bc2c0 |
| .github/workflows/ci.yml | ac0c5c53c37f05dcb7afd5a7acc78605570f8674 | sha256:916113ec7747148d6cc30e9232eb31f342a1c59618b8daafef43f4c3aba4289d |
| .github/workflows/release-start.yml | 3be456af84295f2fc45351a67ca22da2213d7f60 | sha256:b8e416cbeb1d471a4a4d82212c5d64606f2c86a471677532544dd5e723644294 |
| .github/workflows/release-verify.yml | 22e4f87890e650c2ed84222275f27643d47ba31a | sha256:4c5d6435894de3f85cd684a6d2680c38308a9ac4db2a342af93d833e5fd5873b |
| Cargo.lock | 3ac5bf4ce6453d2f775f206a22f2ae9d48236bd7 | sha256:fce088e5d9a28e205ffe81a05724a2a70becc48a26c08fe8ae5b25bf40b6c7f7 |
| Cargo.toml | 9104ed9d38e762956cb30a7b2093078f02a467b4 | sha256:078005405e138c295ae8fe78b062566aab7ee556aae7356cad4ed0e368705556 |
| crates/mu-cli/Cargo.toml | c8182d1decb7e2f0f984a6d27ffe9e2f1f11f717 | sha256:9157350fdf02ecd7ec413cb7924777c4413326c256bd57de6b9edc4b46cab9a5 |
| crates/mu-cli/tests/changelog.rs | ed79c1f21bf1b67b3b842ad0b8a2944e3fd26619 | sha256:479d5d26725a49bfe9613e24a80afd738c78325b9b9522161b0bbb3bef34c3ed |
| crates/mu-cli/tests/release_tasks.rs | c3cdcb8fc0dd1f7963d7ec8221ae2f2fca57d671 | sha256:54b29af41240e7c828895b5ac5ed642dd5855f3064e0cbaa2f72d3bdd4e85085 |
| crates/mu-cli/tests/repo_config.rs | e564088a1e1d2d0c3a125e8a31d0afebb248bbe2 | sha256:ca4cbd5c015314db175fd0d85f9273d8a832b86a4e1f59a3cb576007a4a65e2a |
| crates/mu-cli/tests/spike_records.rs | absent | sha256:d9225c15bfbc234e2768a0a06d16ef82bbb8614659cd9e59c4ba63472424f26f |
| crates/mu-cli/tests/support/mod.rs | 288293e3650f4caabbd27bb3b083ce9b70dcc981 | sha256:14a21b545e0ff0310718d3dfca39e934660c4595364c2cfad4ec1799ee2964ed |
| crates/mu-cli/tests/workspace_boundary.rs | 242e3ee4c78e0893c08caf629337032f5f26eab3 | sha256:5d75384f9849a16bc3fd7ac859209a9cfb00ba20d7d003a7662d9cc7b87c36c7 |
| crates/mu-config/src/default-keys.toml | d6b112b37966e1a88a81fbd931504a95cad17ecf | sha256:bc93aac68633455ccd89c7944e20e6715b0f61c21f4e78ce8ab93c4acca66bc8 |
| crates/mu-config/src/default_keys.rs | d2efd598ed9333e1ccb0a6368308157464536bd3 | sha256:4b663d2144a4a26654a4c7c3338adbd175e6ba08b0acf1021763ff20fa70fb11 |
| crates/mu-config/src/layer.rs | c502b2ef189be04a73b2261f4b3272df0bcd8d8b | sha256:04885fb68d1ea1c2210c637e6b61dfd91c1ca19b1de5c0a143b6788b35018dca |
| crates/mu-config/src/lib.rs | bea1f183b7695e024b148771723c8aeeae967986 | sha256:556d6f83b7c64286045732eadd4ef5e714b1badfb4f05d199d71ecee55e14b04 |
| crates/mu-config/tests/keys.rs | 4444fd2877b803c0a1f41432445eedd8747d366a | sha256:b8fb611890675a946cfb0d503101c6af1600ba7e74ae930928f3b9676bf58827 |
| crates/mu-tui/src/keymap.rs | c776f45b7e7088d74a776524bea6e712dbe78457 | sha256:7e59618ac42a782b7cd62194eda62a68adc3a95f31bfdd1293ba3de7ac9dc51d |
| crates/mu-tui/tests/keymap.rs | 57227353ed6d77313d4b73b7d005a5a34e59e8c4 | sha256:052562e6abab241960d00b2f31fa2a5bf6f1ee31e26b20459ccc450efd4b7188 |
| docs/keys/tables.mjs | 1884a5d33b552253548f47b3497cf6bfae1b4ab1 | sha256:a0b2fb733bca6b98b044ab8eecdfa86ebc59d3cfd9c542e4b7dc5a8ddf7e99dc |
| docs/keys/test/tables.test.mjs | 0d9bad8a658983924136518c7c28687454b0d315 | sha256:7d4db9e48ed387e9ae290e18ff78171bbe7c1b1aac1e559f59cc15047563dca6 |
| docs/package.json | d353de43e7511f128bb791e7a589615c7103883a | sha256:f87259882fa2b83bcd9e9166c0ff1d1b216da1cc5dd840861fcc380419a2158d |
| docs/pnpm-lock.yaml | 434138ce941ce40f9f8fd090468ba1cc57c8cbba | sha256:361a6d0e99fffa49bce4019853d4692fd28e3b01b402ff2bec5d78ac17cca948 |
| docs/src/content/docs/contributing/build.md | e04b526a5eb9b8321b748f28ef67d8ad2b9cb497 | sha256:34020052ace7699efa52f71d5815103758db4e878c88e9cc7a69a3ba6bc2fbd6 |
| docs/src/content/docs/contributing/changelog.md | 1d081d5b0a549a4b2c363d5bc23adacc49fb5e14 | sha256:1e283e1462e057961c836643fed1f5aa0297397a21fc92a9f7a05d8ab7402703 |
| docs/src/content/docs/contributing/review.md | a179ff17c464aa0b38cd2cd33af8c8bbc51a9fd8 | sha256:a3b8784dfe707d6fe77c82af4b58896d4c1d1610bfb26f8fe95b505020c42b19 |
| docs/src/content/docs/contributing/spikes.md | 5f2ad8cc231f37b3da11725c511f7b1f3e5727ca | sha256:1d8c8a86a162ebf9b7900995a8297a28df77410bb8108bcfe4ad46e3e7222ca0 |
| docs/src/content/docs/guides/client.md | 8b8ab5e668a7b1e07561ec4e364d03053af0d69e | sha256:7a2f88e58fd584b9732bf4229eee19d53a74eb020702d28a2d69c4884f453ef1 |
| hk.pkl | 774ac44401ba5fed97f96a91437f53dc2d39ff61 | sha256:5848668a36b43aac1f6bcf83ed495b9361c08a4c52a7f1876cdc85d01ef2d5df |
| mise.toml | 890968dce8878634f033ee26e1f6314309ce5221 | sha256:1ca1c7e036f34e64ce6c50ba2ce0dcb6374331a6f01e53e048c43e8dbb718d81 |
| openspec/changes/no-rust-for-text/.openspec.yaml | 386004272121bbd8242f671c15c71fde82bd6ac8 |  |
| openspec/changes/no-rust-for-text/clarify.md | e83d652b7e8a3b5b36cfcbed54dbcfcaa9ecf1d2 |  |
| openspec/changes/no-rust-for-text/design.md | 3ce67a8aaf3b5f11f2816e814479407dce957887 |  |
| openspec/changes/no-rust-for-text/explore.md | e8f571356821899bca0912a46158eefa5b64d6d5 |  |
| openspec/changes/no-rust-for-text/proposal.md | 3fa3d0483ed77e1a450950a460c32e555d83a541 |  |
| openspec/changes/no-rust-for-text/specs/client-config/spec.md | b095aa5385e5cf9b72a7373683b46ce454525458 |  |
| openspec/changes/no-rust-for-text/specs/developer-workflow/spec.md | 3ae09fb763a4ef749aabf08ac20611fbbf982df8 |  |
| openspec/changes/no-rust-for-text/specs/release/spec.md | f911c09fda165e151e21f1d9150c74e47dadaf5a |  |
| openspec/changes/no-rust-for-text/tasks.md | sha256:5aed989b5b8eafb83e8ac09ee7185dd528538fdec9eaa75dd82e7a2133b0f291 |  |
| openspec/config.yaml | 5807e0cb9f2f02d74e9aa62e232bcbce36c7f7bc | sha256:5ad1d682cf9e0367f1c1fc351f5f2eb28d349f5508422e8193c4295b5947ddd4 |
| openspec/review.json | absent |  |
| scripts/rust_check.py | cc83a42d177120f5ec1f41713cbef4d1bcd63eab | sha256:5cc3160e4c4114bfaf5a33a8fbabc9a6af5995e3e4ffbdf5edb92f9964a9d6fb |
| scripts/test_rust_check.py | f2e5c830e3ba92320ef1e101aead879889b03dfd | sha256:9d3c4cc99da975bf3e7700c0eb1a315057b0f72deaa97cdf957cbc89281a9473 |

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
