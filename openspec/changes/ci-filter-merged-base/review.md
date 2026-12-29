---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-29T20:09:00+00:00
head: 351eaf02710501c7baf9b6f8f487477a7b0a7189
round: 2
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

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI skips the Rust job for a change of only skipped paths | MET | scripts/merged_base.py:37 — "base = parent(1) if head and parent(2) == head else """; .github/workflows/ci.yml:33 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:39 — "fetch-depth: 2"; .github/workflows/ci.yml:63 — "base: ${{ steps.merge.outputs.base }}"; .github/workflows/ci.yml:90 — "if: needs.affected.outputs.rust != 'false'"; scripts/test_merged_base.py:60 — "assert output_of(head, tmp_path, monkeypatch) == f"base={base}\\n""; scripts/test_merged_base.py:80 — "assert output_of(head, tmp_path, monkeypatch) == "base=\\n""; crates/mu-cli/tests/repo_config.rs:574 — "\|\| step["with"]["base"] != MERGE_BASE"; crates/mu-cli/tests/repo_config.rs:1070 — "assert_eq!(gaps, Vec::<&str>::new());" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| A push to main gets the same decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| A pull request is compared with the commit that it merges into | scripts/test_merged_base.py: test_the_test_merge_names_its_first_parent | covered | pass | 2 |
| A commit of another shape keeps the recorded base | scripts/test_merged_base.py: test_another_shape_of_the_commit_names_no_base | covered | pass | 2 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `mise run test:scripts` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'` (round 2)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 2)
- exit 0: `mise exec -- pytest scripts/test_merged_base.py::test_the_test_merge_names_its_first_parent` (round 2)
- exit 0: `mise exec -- pytest scripts/test_merged_base.py::test_another_shape_of_the_commit_names_no_base` (round 2)

## Dropped

None.

## Lens notes

- verify: ci_skips_rust_by_the_decision_only reads the workflow as parsed YAML. It is no not-our-code finding, because the workflow is the implementation of this requirement and a change to it makes the test fail.
- verify: That the filter action honors the input base for a pull request was not read here: the source of the action is not in the repository. explore.md A2 records the read of the pinned commit, and the Workflow follow-up of tasks.md holds the trial pull requests.
- verify: Both read checks of tasks.md (3.1 and 3.2) hold at head.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content | patch |
|---|---|---|
| .coderabbit/instructions/no-rust-for-text.md | fdfcf8fd369598e657ca4ec37c6eb0014d4392a2 | sha256:ff387474bdcb7b9e4ba7e6e024d335e97ce93ff151b0d5e598e52a8030a7e539 |
| .github/workflows/ci.yml | b88fddbe1eca6e3c8bab1dbb0b35adc114390c30 | sha256:ab0d06adccc5be3974702fd432bebacdc4c3eac2b960d4e2b0ca796a4b38cdc8 |
| crates/mu-cli/tests/repo_config.rs | 51bde6e4c019c29ff98765c97bc841ceb2ef8d49 | sha256:6252e2a995fbf30205ef04516929c8c809f7d2f289db306b04cf7dc422b3bdd4 |
| docs/src/content/docs/contributing/build.md | de7dc065544502e630efbf6c159fd82380a883d1 | sha256:054289682e64efd13c9beaae6a4efbc37d7b40538952f0d3180212bc6f6d3f5b |
| mise.toml | 7b224e4abc1c4f4f1b59285c2549947b673d79b6 | sha256:084240690e36bd1c0457d2258c0d25a23cfd2d40c1f9f582ecc1a6c34383e613 |
| openspec/changes/ci-filter-merged-base/.openspec.yaml | 05dfbb7699cf8bcdd7a867cf2984853c4084288d |  |
| openspec/changes/ci-filter-merged-base/clarify.md | 9ab80cd888192af6dbe38e22d4e3ee4ccdd62f5e |  |
| openspec/changes/ci-filter-merged-base/design.md | be88c4fd0d018ae64ab9b2b113d567ba8757b118 |  |
| openspec/changes/ci-filter-merged-base/explore.md | 3999bac2302d7d3f932cb05631fc7fc4efbea19e |  |
| openspec/changes/ci-filter-merged-base/proposal.md | 3907f6dc00c128143616c9f7a8c9a9ee666aaec3 |  |
| openspec/changes/ci-filter-merged-base/specs/developer-workflow/spec.md | 6e5f578865c1f8a8da454990663644ac8e62625c |  |
| openspec/changes/ci-filter-merged-base/tasks.md | sha256:72ad76b64d3c557200f266ca233cb1b1cc6730f7a0c9a798136bb68ecad9481e |  |
| openspec/review.json | absent |  |
| scripts/merged_base.py | 1b82e52cfe172fbc377094fe94fc18d03bcc5675 | sha256:e8cbf757a4b3354fed54a0081e7df4e40b40ddae16304cb93e4c569734c0ff76 |
| scripts/test_merged_base.py | 671cf56683bf7827bd7c03173d7bdd33cfdedc29 | sha256:2df0dd7a32fb6a657ca9c9f280dd29f4ef8055c86cbb0eef0194260b97ce29ab |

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
