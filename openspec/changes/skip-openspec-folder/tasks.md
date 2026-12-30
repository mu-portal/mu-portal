# Tasks

## 1. The list

- [ ] 1.1 In `crates/mu-cli/tests/repo_config.rs`, make `one_path_list_decides_the_skip` state the five patterns `openspec/**`, `architecture/**`, `docs/**`, `.changes/**` and `**/*.md`, and see it fail. Then put `openspec/**` in place of the two entries in `hk.pkl` and in the filter and the sparse checkout of `.github/workflows/ci.yml`. That test is the test of the scenario "The copies of the list are equal". Review alone covers the scenarios "A change of only the OpenSpec configuration" and "A push of only the OpenSpec configuration", as D4 says. Make sure that the tests of the file pass. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. Covers: One list of paths has no exceptions; CI skips the Rust job for a change of only skipped paths; The push hook skips the Rust check for a push of only skipped paths
- [ ] 1.2 In `scripts/test_rust_systems.py`, move the case `openspec/config.yaml` from `test_a_file_that_cannot_differ_needs_no_macos` to `test_a_build_file_needs_macos`, and see it fail. Then remove `openspec/` from `KNOWN_FOLDERS` in `scripts/rust_systems.py`. The test `test_a_build_file_needs_macos` is the test of the scenario "A file outside the known folders". Make sure that the tests of the scripts pass. Verify with `mise run test:scripts`. Covers: A pull request runs the Rust check on macOS only where the platform can matter
- [ ] 1.3 Update the part "Changes that skip the Rust check" and the list of exceptions under "Pull requests that run on macOS" in the build page. Make sure that the documentation site builds. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/contributing/build.md`: a reader learns that a change of only files under `openspec/` skips the Rust check. Covers: none

## 2. Checks

- [ ] 2.1 Run every check of the workspace and of the hooks. Make sure that both tasks pass. Verify with `mise run check && mise run hooks:check`. Covers: none
