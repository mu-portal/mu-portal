# Design

## Context

See proposal.md for the reason. The job `affected` of `.github/workflows/ci.yml` decides which systems the job `rust` needs. Its step `ci:rust-systems` runs `scripts/rust_systems.py`, and today it runs for a pull request only. A push gets no answer, and no answer counts as both systems.

The release gate, `scripts/rust_check.py`, starts at the commit of the release and goes back on `main` to the newest commit that ran the job `rust`. If no job ran on macOS there, it refuses the release.

`Cargo.toml` holds the version of the next release today, so `changie merge` writes the version that is there already. A release commit then changes only files in the skipped paths, and it runs no Rust check.

## Goals / Non-Goals

**Goals:**

- The decision for a push and for a pull request is one script with one set of rules.
- A release commit runs both systems because of what it changes, with no rule for a release in CI.

**Non-Goals:**

- A change of the gate logic.
- A task or a script that prepares a release. Issue #1159 holds it.

## Decisions

### D1: The step of the systems runs for a push too

The steps that install `uv` and run `ci:rust-systems` lose their condition. The base of a push is `github.event.before`, the commit that `main` had before the push. The filter compares with the same commit, so a push of several commits counts as a whole.

For a push only, `BASE_COMMIT` gets `github.event.before`. In a pull request, that field is the previous head of the branch, and a doubt about the base must stay a doubt. So the expression asks for the event first, and does not use `github.event.before` as the value for an empty base.

If git does not have the commit, for example after a forced push, `git grep` fails. The script then answers that macOS is needed. The body of a pull request is empty for a push, so a push has no request.

Alternative: a second step for a push. It needs two outputs and a rule that joins them.

### D2: The version between two releases ends in `-dev`

`Cargo.toml` holds a version such as `0.2.0-dev`. `changie merge` replaces it at a release, so a release commit always changes `Cargo.toml` and `Cargo.lock`. The script counts both as build files, because they are outside the known folders. So CI runs both systems for the pull request and for the push of a release.

Alternatives:

- A filter for `CHANGELOG.md` in CI. It needs an exception to the skipped paths, and it guesses a release from an output of Changie.
- No version in `Cargo.toml`. `dist` reads the version there, and a build from the source of a tag then shows the wrong version.
- A version that each build asks from Changie. Only a build through the task `build` shows it, and the job `rust` has no change notes.

### D3: The task `lint:changes` refuses another version

The task reads the version with `yq`, which it uses already. It allows the answer of `changie latest`, and the answers of `changie next patch`, `minor` and `major` with `--prerelease dev`. These three work with no notes, and `auto` does not. The hook before a commit also runs the task for a change of `Cargo.toml`.

The task allows each of the three steps. If a later note raises another number, the development version stays valid. `changie batch auto` still decides the number of the release.

### D4: The change notes decide the number of a release

The page `contributing/changelog.md` states the rule and the steps, and review alone enforces the page. The owner can give a number to `changie batch` in place of `auto`.

## Risks / Trade-offs

- A platform difference with no condition in the text reaches `main` → it shows at the latest in the pull request of the release, before the tag.
- The owner tags a later commit whose check ran on Linux only → the gate refuses it and names the commit. The page says to tag the merge commit of the release.
- The first release after this change needs a development version before it → this change sets `0.2.0-dev`, so the first release commit is a normal one.

## Requirement map

| Requirement | Decision |
|---|---|
| The Rust check runs on macOS only where the platform can matter | D1 |
| A pull request can ask for the macOS check | D1 |
| One task builds mu for use | D1 |
| The version between two releases is a development version | D2, D3, D4 |
| A release commit gets the Rust check on both systems | D1, D2 |

## Reuse

- The decision for a push: `scripts/rust_systems.py`
- The check of the version: the task `lint:changes` in `mise.toml`
- The test of the workflow: `scripts/test_config.py`
- The test of the version: `scripts/test_change_notes.py`
- The test of a release commit: `scripts/test_rust_systems.py`

## Invariants

- I1: A push with no known earlier commit runs both systems. Enforced: `scripts/rust_systems.py`. Test: `test_a_doubt_needs_macos` in `scripts/test_rust_systems.py`.
- I2: The step of the systems has no condition, and a pull request never uses `github.event.before` as its base. Enforced: `.github/workflows/ci.yml`. Test: `test_a_push_gets_the_decision_of_a_pull_request` in `scripts/test_config.py`.
- I3: The version of `main` is the newest release or the next patch, minor or major version after it with `-dev`. Enforced: `mise.toml`. Test: `test_the_version_is_a_release_or_a_development_version` in `scripts/test_change_notes.py`.

## Not covered

- A forgotten development version after a release. The task `lint:changes` accepts the released version, so review alone enforces the step. Until the step, `mu version` of a build from `main` shows the released number. The next release still changes `Cargo.toml`, so it still gets its macOS check. The task cannot refuse the released version beside a new note: a note can merge while the pull request of the release is open, and then the release commit itself fails.
- A tag on a later commit than the merge commit of the release. If the newest Rust check ran on Linux only, the gate refuses it. Nothing starts a macOS check for it. If the merge commit itself is wrong, the owner makes a new release with the next number.
- A platform difference that comes from a file with no condition, such as a shell or Lua file in a crate. The author can ask for macOS in the pull request.
- A test version, such as `0.2.0-rc.1`. It comes from a branch that never merges, and the gate asks for no Rust check there.
- The scenario "CI runs the build task" of the requirement "One task builds mu for use". Review alone covers it. The owner approved in `table.md` of the change `config-tests-to-pytest`, row 10, that its test goes away. This change only corrects a name in the scenario.
