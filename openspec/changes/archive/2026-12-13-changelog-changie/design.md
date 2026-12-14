# Design

## Context

See proposal.md. CI runs one `mise` task in each step, and a test holds that rule. A squash merge makes the title of a pull request the commit message on `main`, and `lint:pr-title` checks its format. So the type and the scope of a title are reliable. Changie 1.27.0 was tried: `batch --dry-run` refuses an unknown kind and bad YAML, but it accepts a note with an empty or missing body, and it reads no `*.yml` file.

## Goals / Non-Goals

**Goals:** the recommended layout of Changie, checks that a contributor meets before the push, and no new obstacle for dependency updates and OpenSpec work.

**Non-Goals:** see "Not in this change" in proposal.md.

## Decisions

### D1: The layout of `changie init`, with the versions of the tags

`.changie.yaml`, `.changes/` and `CHANGELOG.md` are those of `changie init`. A version is `v<semver>`, as the tags are. The name of a note gets milliseconds, because two notes of one kind in one second otherwise become one file. The `auto` levels stay below 1.0.0: no kind raises the major number. So `Changed` and `Removed` get `auto: minor`, where `changie init` writes `major`. The 0.1.0 entry is made with `changie new`, `changie batch` and `changie merge`, so no file of the tool is written by hand.

### D2: `changie merge` writes the version of `Cargo.toml`

A `replacements` entry, the way that the documentation of Changie gives for a version file. Its pattern starts at `[workspace.package]`, so it cannot reach a dependency. Reason: the commit that gets a tag then states the version of its changelog entry. This holds also for a release with another number than planned. Changie does not write `Cargo.lock`: Cargo owns that file, and `cargo update --workspace` writes it.

Alternative: no replacement, and the version of `Cargo.toml` as the source of the batch. Refused, because nothing then ties the tagged binary to the entry.

### D3: `lint:changes` is Changie plus two rules

The task runs `changie batch patch --dry-run` for the format, `yq` for a body that holds more than spaces, a shell loop for the file names, and `changie merge --dry-run` compared with `CHANGELOG.md`. A dry run runs no replacement. `body.minLength` in `.changie.yaml` is not enough, because only `changie new` reads it.

### D4: The requirement of a note is a task that reads the title

A shell script in `mise.toml`, about 15 lines. The type and scope of the title decide. The script diffs the branch from its merge base with `CHANGE_NOTE_BASE` (three dots) and counts added or edited `*.yaml` notes. A `!` counts only before the colon. A scope outside the program wins over the type and the `!`, so no dependency update is blocked. The body line `Changelog: none` follows the line `Closes: none` of this repository, and takes the prefix and case rules of `CLOSES_NONE` in `.agents/skills/tracking-audit/audit.py`: list and quote marks, any case. It also asks for a reason on the same line. The title and the body reach the script as environment variables, and the script never expands them as code.

Alternatives: the CI example of Changie uses `brettcannon/check-for-changed-files` with a skip label. It asks every pull request, cannot read the title, and no test can run it here. `miniscruff/changie-action` gets Changie a second time, and `mise.toml` already pins it.

### D5: Where each check runs

- Before a commit: if a file of Changie changes, `lint:changes` runs. It takes less than a second.
- Before a push: nothing new. The requirement of a note needs the title of the pull request.
- CI: the `hooks` job runs `lint:changes` on every file through `hooks:check`. The `commits` job, which runs for pull requests only and already has the title, runs `lint:change-note`. Its checkout takes the head of the branch with `fetch-depth: 0`, and the step gets the base commit of the pull request in `CHANGE_NOTE_BASE`. `ci-ok` already needs both jobs, so the ruleset does not change.

### D6: The version policy

The workspace version is the version of the next release. A release at the end of a phase raises the minor number, and one between two phases raises the patch number. Before 1.0.0, a minor release can change any behavior. A release states its number, `changie batch v<version>`. The page `contributing/changelog.md` holds the policy and the release steps. Review alone enforces the pages.

## Risks / Trade-offs

- A `changie merge` between releases sets the version back → the page says so, and the diff shows it.
- CI asks no note for a title such as `chore:`, also when a user can see the change → review enforces the rule of `AGENTS.md`.
- A `fix` that no user can see and that has no such scope needs the body line → the message of the task says how.

## Requirement map

| Requirement | Decision |
|---|---|
| Change notes are checked | D1, D3 |
| A change that a user can see has a note | D4, D5 |
| The notes follow the version policy | D1, D6 |
| The documentation states the rules of the notes | D6 |
| A merge writes the workspace version | D2 |
| Hooks call the tasks | D5 |

## Reuse

- Changie is the changelog tool, pinned in `mise.toml`, where the `mise` manager of Renovate reads it through its registry.
- The task `lint:change-note` follows `lint:pr-title` in `mise.toml`, and its step follows the `commits` job of `.github/workflows/ci.yml`.
- The hook step follows the `actions` step of `hk.pkl`.
- The tests in `crates/mu-cli/tests/changelog.rs` (new) run a script of a task through one helper in `crates/mu-cli/tests/support/mod.rs`, which `crates/mu-cli/tests/build_task.rs` then uses too. Their trees are `TreeCopy` of the same file.
- The property test of the titles uses `proptest`, as `crates/mu-cli/tests/cli.rs` does.
- The text rules of the hook file and the workflow go into `crates/mu-cli/tests/repo_config.rs`.
- The page `docs/src/content/docs/contributing/changelog.md` (new) follows the other Contributing pages, such as `docs/src/content/docs/contributing/build.md`.

## Invariants

- I1: `changie merge` writes the newest version to `[workspace.package]` and changes no other line of `Cargo.toml`. Enforced: `.changie.yaml` (new). Test: `a_merge_writes_the_workspace_version`.
- I2: `CHANGELOG.md` is the merge of the version files. Enforced: `mise.toml`. Test: `the_notes_check_refuses_a_bad_tree`.
- I4: No kind raises the major number before 1.0.0. Enforced: `.changie.yaml` (new). Test: `no_kind_raises_the_major_number`.
- I3: No title and no body of a pull request runs as shell code. Enforced: `mise.toml`. Test: `a_title_and_a_body_are_never_code`.

## Not covered

- A change that a user can see under another type: review only.
- The truth of the reason after `Changelog: none`: review only.
- A pull request that only edits an old note passes: the script cannot know which change a note describes.
- An unknown field in a note: Changie ignores it. A misspelled `body` fails as a missing body.
- A line `Changelog: none` inside a comment or a code block of the body counts: review only.
- A `changie merge` between releases, which sets the version back: review only.
- The publishing of a release and the tag: #19.
