# Tasks

## 1. The version of a build

- [x] 1.1 Write the unit tests `version_with_a_value` and `version_without_a_value` in `crates/mu-cli/src/build_info.rs`. `version_without_a_value` passes `None` and `Some("")`, and `version_with_a_value` passes `Some("0.3.0-dev")`. Make `version_verb` take its expected version from the public function, and make `version_verbose_labels` assert that the first line is `mu ` and that version. Make sure that the tests fail before the function exists. Verify with `cargo nextest run -p mu-cli --locked -E 'test(/^build_info::|version_/)'`. Covers: The version of a build; Version output
- [x] 1.2 Add the two functions of D3, and use the public one in the version line and the verbose text. Make sure that the tests of 1.1 pass with `MU_VERSION` unset and set. Verify with `cargo nextest run -p mu-cli --locked`. Covers: The version of a build; Version output; Verbose version output

## 2. The build task and CI

- [ ] 2.1 Add the `env` of D2 to the task `build`. Make sure that the three scenarios hold: run the task with no note, with a note of the kind `Added` and with a bad note, and remove the notes after it. Review alone covers them. Make sure that a build with an empty `MU_VERSION` shows the plain version. Verify with `mise run build`. Covers: The build task gives the development version
- [ ] 2.2 Remove the sparse checkout of the job `rust` and the comments about it from `.github/workflows/ci.yml`, and delete `test_one_path_list_decides_the_skip` from `scripts/test_config.py`. Make sure that the job `rust` of the pull request passes. Verify with `mise run test:scripts`. Covers: CI skips the Rust job for a change of only skipped paths

## 3. The version in Cargo.toml

- [ ] 3.1 Delete the version check of `lint:changes` and its test in `scripts/test_change_notes.py`. Make sure that the other tests of the task pass. Review alone covers the scenario of the released version. Verify with `mise run test:scripts`. Covers: Cargo.toml holds the released version
- [ ] 3.2 Make sure that `Cargo.toml`, `Cargo.lock` and `spikes/Cargo.lock` hold the version that `changie latest` prints, without the `v`. Make sure that a change of `Cargo.toml` still counts for macOS. Verify with `mise exec -- pytest scripts/test_rust_systems.py`. Covers: Cargo.toml holds the released version; A release commit gets the Rust check on both systems

## 4. Pages and note

- [ ] 4.1 Update `docs/src/content/docs/contributing/changelog.md` and the task table of it. Verify by a read of `docs/src/content/docs/contributing/changelog.md`: a release has no step for a development version, and `Cargo.toml` holds the last release. Covers: none
- [ ] 4.2 Update `docs/src/content/docs/contributing/build.md`. Verify by a read of `docs/src/content/docs/contributing/build.md`: only `mise run build` shows the `-dev` number, and a release commit built there shows the next patch number, and the page names `ci.yml` for the skipped paths and lists none of them. Covers: none
- [ ] 4.3 Add a change note with `changie new`, kind `Fixed`. Verify with `mise run lint:changes`. Covers: none
- [ ] 4.4 Make sure that the whole workspace passes. Verify with `mise run check`. Covers: none
