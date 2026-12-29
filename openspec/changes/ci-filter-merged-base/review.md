---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-29T20:22:09+00:00
head: 437f68bdc3ad222645bf08cf60c4231fe1af48c9
round: 3
next_id: 1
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
| 1 | plan | check | 9c57cbab459608b384035c9042d229002089bd93 | 30c82e87e36be13613a0dfa725b4a817a3ddd0b787fde13de9d18bb5e0842f64 | 9cecdeaefa20 | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 351eaf02710501c7baf9b6f8f487477a7b0a7189 | a7a6fde4233d22823d286cd05bbf977bbf642b510031fec8aadf933b62d99423 | 9cecdeaefa20 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 437f68bdc3ad222645bf08cf60c4231fe1af48c9 | 9eb7a8f0390e7b1e5ac78a404323506c10ad8e92dae84221c4bb19def6b07d48 | ca4d35ca7890 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI skips the Rust job for a change of only skipped paths | MET | .github/workflows/ci.yml:33 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:51 — "if: github.event_name == 'pull_request' && !github.event.changes.base"; .github/workflows/ci.yml:66 — "base: ${{ steps.merge.outputs.base }}"; .github/workflows/ci.yml:93 — "if: needs.affected.outputs.rust != 'false'"; scripts/merged_base.py:40 — "base = parent(1) if head and parent(2) == head else """; scripts/test_merged_base.py:61 — "assert output_of(head, tmp_path, monkeypatch) == f"base={base}\\n""; scripts/test_merged_base.py:104 — "assert output_of(head, tmp_path, monkeypatch) == "base=\\n""; crates/mu-cli/tests/repo_config.rs:574 — "\|\| step["with"]["base"] != MERGE_BASE"; crates/mu-cli/tests/repo_config.rs:597 — "&& step["if"] == MERGE_CONDITION"; crates/mu-cli/tests/repo_config.rs:1070 — "assert_eq!(gaps, Vec::<&str>::new());" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| A push to main gets the same decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| A pull request is compared with the commit that it merges into | scripts/test_merged_base.py: test_the_test_merge_names_its_first_parent | covered | pass | 3 |
| A commit of another shape keeps the recorded base | scripts/test_merged_base.py: test_another_shape_of_the_commit_names_no_base | covered | pass | 3 |
| A change of the base branch keeps the recorded base | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `mise run test:scripts` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'` (round 3)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 3)
- exit 0: `mise exec -- pytest scripts/test_merged_base.py::test_the_test_merge_names_its_first_parent` (round 3)
- exit 0: `mise exec -- pytest scripts/test_merged_base.py::test_another_shape_of_the_commit_names_no_base` (round 3)
- exit 0: `mise exec -- pytest scripts/test_merged_base.py::test_the_script_runs_as_a_program` (round 3)
- exit 0: `mise exec -- pytest scripts/test_merged_base.py::test_the_first_parent_is_no_head` (round 3)

## Dropped

None.

## Lens notes

- verify: The source of dorny/paths-filter at the pinned commit is not in the repository, so this review did not read that the action honors the input base. It rests on A2 of explore.md and on Not covered of design.md. The trial pull requests under Workflow follow-up of tasks.md are the live proof, and no record of them was an input.
- verify: ci_skips_rust_by_the_decision_only parses the workflow and checks its structure. It existed before the change, and a change of ci.yml, which the project owns, makes it fail, so it got no not-our-code finding.
- verify: unlisted-edge: a title edit soon after a change of the base branch has no changes.base, so the script runs. If GitHub still gave that run the merge into the old base branch, the script would name the old base. No evidence shows that GitHub does this for such a later event.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content | patch |
|---|---|---|
| .coderabbit/instructions/no-rust-for-text.md | fdfcf8fd369598e657ca4ec37c6eb0014d4392a2 | sha256:ff387474bdcb7b9e4ba7e6e024d335e97ce93ff151b0d5e598e52a8030a7e539 |
| .github/workflows/ci.yml | 002b358b6bcaf2bf3765c0e677070a2edb714843 | sha256:84153e7a3f210947d257be28097db9fa9c734ae0b4f0f12d565f57d92b82e431 |
| crates/mu-cli/tests/repo_config.rs | db4a4115dafcb1dc6d39c59edcf82e51b8a6bd50 | sha256:100659c5ed0feef1f1d1b30a665aa8870aedba248cb8cf791e79cf278256db84 |
| docs/src/content/docs/contributing/build.md | ae8e1d6a49db4cac581480663226f4b54078c307 | sha256:65983b0867ad714864ddeb81a5cb08cb303a59d0ee0c1f3befd7d4345c5d12f2 |
| mise.toml | 7b224e4abc1c4f4f1b59285c2549947b673d79b6 | sha256:084240690e36bd1c0457d2258c0d25a23cfd2d40c1f9f582ecc1a6c34383e613 |
| openspec/changes/ci-filter-merged-base/.openspec.yaml | 05dfbb7699cf8bcdd7a867cf2984853c4084288d |  |
| openspec/changes/ci-filter-merged-base/clarify.md | 9ab80cd888192af6dbe38e22d4e3ee4ccdd62f5e |  |
| openspec/changes/ci-filter-merged-base/design.md | 12b685c048894e2dc41656e673599fdc7174bf8c |  |
| openspec/changes/ci-filter-merged-base/explore.md | 3999bac2302d7d3f932cb05631fc7fc4efbea19e |  |
| openspec/changes/ci-filter-merged-base/proposal.md | 3907f6dc00c128143616c9f7a8c9a9ee666aaec3 |  |
| openspec/changes/ci-filter-merged-base/specs/developer-workflow/spec.md | e986fc791a2a6f5d3aebb1823a9a3fd27e48c117 |  |
| openspec/changes/ci-filter-merged-base/tasks.md | sha256:1ffbabc7c35c864dc75bc332ddc315d72782522a66a5b6ab0d64aa8cab8f0a1c |  |
| openspec/review.json | absent |  |
| scripts/merged_base.py | 349b3781d6644ee4d285d274e78dedec7b181414 | sha256:0d76894e08bb09d534f3da46728db71b4448dc53a985fcfcdf749f67f906fcdd |
| scripts/test_merged_base.py | b4e0e7e79f7861aeba8c54b94c9a474dafc2b0a7 | sha256:bdc331f183d8fb643a7d1b3f2ade3d0c5fdd3311bb747fffff530d12a5db4f2a |

## Plan review (2026-12-29)

Verdict approve at head 9c57cbab459608b384035c9042d229002089bd93.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
