# Tasks

## 1. The hooks and the test

- [ ] 1.1 Change `scripts/test_config.py` so that `test_one_path_list_decides_the_skip` takes the list from the filter `rust` in `.github/workflows/ci.yml`, as design.md D3 says, and drop an import that no test uses. It is the test of the scenario "The copies of the list are equal". If one of the two copies loses a path, the test must fail. Make sure of that, and then put the path back. Verify with `mise exec -- pytest scripts/test_config.py`. Covers: One list of paths has no exceptions
- [ ] 1.2 Remove the steps `actions`, `release`, `changes`, `specs`, `audit`, `scripts` and `config`, the `pre-push` hook and the values that only it used from `hk.pkl`. Review alone covers the scenario "The hook file wires the tasks". Make sure that the plan of `hk run pre-commit --all --plan` holds exactly `fmt`, `toml`, `yaml`, `merge-conflict` and `secrets`, which is the scenario "The explicit hook keeps the top-level steps". Verify with `hk run pre-commit --all --plan`. Covers: Git hooks run only fast checks of a commit
- [ ] 1.3 Correct the two comments of `.github/workflows/ci.yml` that design.md D2 names, and change no job, step or trigger. Review alone covers the scenarios "The jobs hold the checks" and "CI runs the task". For the scenario "CI runs the tests of the configuration", read the two tasks in `mise.toml`. Make sure that each check of the table in design.md D2 has its step in the workflow. Verify with `mise run lint:actions`. Covers: CI runs each check; The release workflow matches its settings; One list of paths has no exceptions

## 2. The pages and the instructions

- [ ] 2.1 Change `docs/src/content/docs/contributing/build.md`: the setup of the hooks, the table of the hooks, the text about the tasks and CI, the part about the skipped paths and the steps of a bug fix. Add the table of design.md D5. Make sure that no sentence names a hook before a push. Verify by a read of `docs/src/content/docs/contributing/build.md`: a reader learns which checks a commit runs, that a push runs none, which task to run for which change, and that `mise run check` is the whole check. Covers: none
- [ ] 2.2 Change `docs/src/content/docs/contributing/changelog.md`, `docs/src/content/docs/contributing/review.md` and `docs/src/content/docs/contributing/scripts.md`. Make sure that no sentence says that a hook runs a removed check. Verify by a read of `docs/src/content/docs/contributing/changelog.md`: a reader learns that CI checks the change notes and the release workflow, and that the owner runs `mise run check` on the branch of a test version before the tag. Verify by a read of `docs/src/content/docs/contributing/review.md`: a reader learns that the first step is the tests of what changed. Verify by a read of `docs/src/content/docs/contributing/scripts.md`: a reader learns how to run the two files of the configuration tests. Covers: none
- [ ] 2.3 Change `docs/src/content/docs/decisions/developer-workflow.md`. Make sure that it names no GitHub issue. Verify by a read of `docs/src/content/docs/decisions/developer-workflow.md`: a reader learns that the hooks run only fast checks of a commit, that CI runs every check, and why. Covers: none
- [ ] 2.4 Change `.github/pull_request_template.md`, `openspec/config.yaml`, `.coderabbit/instructions/no-rust-for-text.md` and `.coderabbit/instructions/no-test-of-text.md`. Make sure that none of them names `skippedPaths` of `hk.pkl` or asks for the whole check before a pull request. Verify by a read of `.github/pull_request_template.md`: a contributor learns to run the tests of what changed. Verify by a read of `openspec/config.yaml`: an author learns that `ci.yml` names the skipped paths. Verify by a read of `.coderabbit/instructions/no-rust-for-text.md`: a reviewer learns that the list of the skipped paths has two copies, both in `ci.yml`. Verify by a read of `.coderabbit/instructions/no-test-of-text.md`: a reviewer learns where the skipped paths are. Covers: none

## 3. The whole

- [ ] 3.1 Make sure that the site builds with its links. Verify with `mise run docs:check`. Covers: none
- [ ] 3.2 Make sure that every test of the scripts passes. Verify with `mise run test:scripts`. Covers: none

## Workflow follow-up

- Run the implementation review and the suite review, then open the pull request.
- Archive the change after the owner merges, and run the skill `tracking-audit`.
