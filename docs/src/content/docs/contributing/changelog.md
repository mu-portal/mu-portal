---
title: Changelog and versions
description: The change notes, their checks, the version numbers and the steps of a release.
sidebar:
  order: 8
---

The file `CHANGELOG.md` in the root lists what changed in each version. [Changie](https://changie.dev) builds it from the files in `.changes/`. Do not edit `CHANGELOG.md` by hand. `mise install` gets Changie.

The site shows the file on the page [Changelog](/changelog/), and the landing page shows its newest version. The build of the site reads the file, so a new version needs no change to a page.

## Add a change note

A change note is a small file that tells a user of `mu` about one change. If your pull request has a change that a user can see, add a note:

```sh
changie new
```

The command asks for a kind and a body, and writes a file in `.changes/unreleased/`. Commit that file with your change. Without a terminal, give both values:

```sh
changie new --interactive=false --kind Fixed --body "The client keeps the input line after a reconnect."
```

The kinds are `Added`, `Changed`, `Deprecated`, `Removed`, `Fixed` and `Security`. In the body, say what the user sees, not how the code does it.

The body is Markdown, and the site shows it on the page [Changelog](/changelog/). So put each flag, each placeholder and each pattern in backticks, such as `--apply`, `<file>` and `alpha/*`. Without the backticks, Markdown changes `--` to a dash, reads `<file>` as an HTML tag that no browser shows, and reads `*` as a mark of emphasis. Write no HTML in a body.

No task checks the body for these forms, and the link check of the site does not read a note. So the reviewer reads the body as Markdown and opens each link in it.

## A note is a record

A change note records what one change did, in the words of that time. After its pull request merges, leave the note as it is. This holds for a note in `.changes/unreleased/` and for a version file.

- Do not change a note because a later change gives a thing a new name. The note of the later change says what changed.
- Do not change a note so that it agrees with the glossary or with the pages of today. A search that finds an old word in a note is not a finding to fix.
- Correct a note only if it was wrong when it was written, such as a wrong fact or Markdown that does not show. Give the reason in the message of the commit.

The file `.changes/AGENTS.md` gives these rules to an agent that works in that directory. Changie does not read that file.

## Work that needs no note

A note is for a user of `mu`. This work needs none:

- dependency updates
- OpenSpec changes and archives
- documentation, tests, CI, spikes and skills
- a change of the code that a user cannot see

## Checks

| When | Task | What it refuses |
|---|---|---|
| In CI | `lint:changes` | A bad note, a `CHANGELOG.md` that differs from the version files, and a wrong version in `Cargo.toml` |
| In CI, for a pull request | `lint:change-note` | A pull request that needs a note and has none |

A note is bad if it has no body or an unknown kind. A file holds one note. A file in `.changes/unreleased/` that does not end in `.yaml` is bad too, because Changie does not read it.

No check reads the settings of Changie in `.changie.yaml`. If a pull request changes them, its review makes sure that `changie merge` still writes the version in `Cargo.toml`, and that no kind raises the major number before the first major release.

No hook checks for a note, because the title of a pull request is not known at a commit.

The task `lint:change-note` reads the title of the pull request:

- If the type is `feat`, `fix` or `perf`, or a `!` is before the colon, the pull request needs a note.
- If the scope is `deps`, `ci`, `docs`, `openspec`, `skills`, `spikes`, `test` or `tests`, it needs none.
- Each other type needs none.

A title can ask for a note that no user needs, such as a fix of a build script. In that case, add a line to the body of the pull request, with your reason:

```text
Changelog: none, the fix changes only a build script.
```

Put a comma, a colon, a dash or a parenthesis after `none`, and then the reason.

A user can also see a change with another type, such as `refactor`. Add a note for it, although CI does not ask.

To see the answer before you push, give the title to the task. It compares your branch with `origin/main`:

```sh
PR_TITLE="feat: a new key" mise run lint:change-note
```

## Versions

A version follows [Semantic Versioning](https://semver.org), and its tag is `v<version>`.

The kinds of the unreleased change notes decide the number of the next release. If all notes are `Fixed` or `Security`, the release raises the patch number. A note of another kind raises the minor number. To see the number, run `changie next auto`. The owner can choose another number.

- Before the first major release, a minor release can change any behavior.
- Between two releases, `Cargo.toml` holds a development version. This is the next version with `-dev` at its end, `<version>-dev`. So `mu version` shows that a build is not a release. It is only a forecast, because a later note can raise another number.
- A release commit replaces the development version, so it always changes `Cargo.toml`. For that reason, CI runs the job `rust` of a release commit [on Linux and on macOS](/contributing/build/#when-the-rust-job-runs-on-macos).
- A test version has a part after a hyphen, such as `v<version>-rc.1`. It tests the release itself, and GitHub marks it as a pre-release.

The project publishes test versions only. No final version goes out before a test version with a signature passed on a Mac.

## Try a release without publishing

A dry run builds the files of each platform, runs each binary on its own platform and publishes nothing. It signs the macOS files with no certificate, so macOS refuses a file of a dry run from a browser. It also signs each archive, package and SBOM with Sigstore, which keeps a public record of the branch name. Start it on a branch: on a tag, a dry run stops, because its signatures would look like those of a release. If a pull request changes a file that shapes a release, a dry run starts by itself. The file `.github/workflows/release-start.yml` lists these files. A pull request from a fork starts none.

To start a dry run by hand, name a branch:

```sh
gh workflow run release.yml --ref <branch>
```

The button can also make a release: give it a version tag, and start it on that same tag and not on a branch. On a branch, the job that signs gets no certificate, and the release fails.

## Make a test version

A test version comes from a branch that never merges. So `main` keeps its version, its unreleased notes and its changelog. Only the owner of the repository makes a test version.

1. Until the first final version is out, make sure that immutable releases are off in the settings of the repository. While they are off, the owner can delete a release and use its tag again.
2. Make a branch from `main`. Give it another name than the tag, because the start of a workflow takes a branch or a tag by its name: `git switch -c test-<version>-rc.1 origin/main`
3. Collect the notes and keep them as unreleased notes: `changie batch v<version>-rc.1 --keep`
4. Write `CHANGELOG.md` and the version in `Cargo.toml`: `changie merge`
5. Write the version in `Cargo.lock`: `cargo update --workspace`
6. Run `mise run check`, `mise run lint:changes` and `mise run test:config`. CI does not run on this branch, and the gate of a release asks no check of a test version.
7. Commit the files, and push the branch.
8. Tag the commit and push the tag: `git tag -a v<version>-rc.1 -m "v<version>-rc.1"`, then `git push origin v<version>-rc.1`

The pushed tag starts the release. After it is out, the version also goes to the branch `test` of the Homebrew tap, which no user gets. CI does not run on your branch of the test version, unless you open a pull request for it. Do not merge that pull request.

If a test version is wrong, correct the cause on `main` first. Then make the next test version, such as `-rc.2`, on a new branch. To use the same tag again, first make sure that no run of the workflow `release.yml` for this tag still runs. Cancel one that does, because it can publish its archives under the new tag. Then delete the release and its tag:

```sh
gh release delete v<version>-rc.1 --cleanup-tag
git tag -d v<version>-rc.1
```

## Make a final version

Before the first final version, make a test version with a signature, and install its package on a Mac. The page [The signature of a release](/contributing/release-signing/) tells how to set up the certificates, and the page [The Homebrew tap](/contributing/release-tap/) how to set up the tap.

1. Collect the notes into one version file: `changie batch auto`. To choose another number than the one of the notes, write `changie batch v<version>`.
2. Write `CHANGELOG.md` and the version in `Cargo.toml`: `changie merge`
3. Write the version in `Cargo.lock` and in `spikes/Cargo.lock`: `cargo update --workspace`, then `cargo update --workspace --manifest-path spikes/Cargo.toml`
4. Open a pull request with the title `chore(release): v<version>`, and merge it.
5. Wait until the check `ci-ok` of the merge commit passes. Its job `rust` runs on Linux and on macOS.
6. Tag the merge commit `v<version>`, and push the tag. Do not tag a later commit, because its check can leave macOS out. The pushed tag starts the release.
7. In a new pull request, set the next development version in `Cargo.toml`, and run the two commands of step 3. `changie next patch --prerelease dev` prints the version. Write it without the `v`. No check finds a forgotten development version, so do this step at once.
8. After the first final version only: install `mu` with Homebrew and with mise by the page [Install](/start/install/). If both work, remove the note about the test versions from that page.
9. After the first final version only: the owner turns on immutable releases. From then on, nobody can change the files of a new release after it is out, or use its tag again. The setting does not protect the releases that are already out.

`changie merge` always writes the newest released version to `Cargo.toml`. If you run it between two releases, for example after a fix in a version file, set the development version in `Cargo.toml` back before you commit.

## What stops a release

The task `release:gate` checks the tag of each release after the binaries ran, just before the release goes out. For a pushed tag, it also checks before the builds start. A release from the button gets only the check after the builds. The task refuses each of these:

- a tag that does not have the form `v<version>`
- a tag that exists on another commit than the one of the release
- a final version from a commit that is not on `main`
- a final version from a commit whose check `ci-ok` did not pass
- a final version while the newest Rust check on `main` did not pass, or did not run on macOS

For each commit, the task reads only the checks of the run of CI for the push to `main`, because the same commit can also be the head of a pull request. It refuses the release while such a run has not ended.

CI skips the job `rust` for a commit that changes only files in the [skipped paths](/contributing/build/#changes-that-skip-the-rust-check), and `ci-ok` passes there. The merge commit of a release is not such a commit, but a later one can be. So the task goes back on `main` to the newest commit that ran the job. If the job did not pass there, or if it still runs, the task names that commit and refuses the release. It also refuses if a commit on the way has no run, or if GitHub does not answer.

What to do then depends on the cause:

- If the job still runs, wait until it passes. Then run the release again.
- If the job was cancelled, or failed for a reason outside the code, run it again. Then run the release again.
- If the job did not run on macOS, the tag is on a later commit than the merge commit of the release. If the check of the merge commit passed, delete the tag and tag the merge commit.
- If the code is wrong, delete the tag, and correct the code on `main`. Then make a new release with the next number. Do not tag the commit of the correction, because its check can leave macOS out.

`dist`, the tool that builds the release, also refuses a tag that differs from the version in `Cargo.toml`. After the builds, the task `release:verify` checks each archive on its own platform. It compares the checksum, the files and what `mu version --verbose` reports. Then it starts a server, asks for its status and stops it.

These things also stop a release:

- One of the five secrets for the signature is missing, or a certificate is not valid.
- Apple refuses the package, or does not answer within 30 minutes.
- The macOS program or the package has no signature with a certificate of the right kind, or not the answer of Apple.
- The package holds another program than the archive.
- A file gets no proof of origin.
- A crate has no license text, or it is missing in the SBOM.
- An upload of a build holds a file that the plan of `dist` does not name, or one is missing.

If one of these checks fails, nothing goes out. If Apple, Sigstore or GitHub did not answer, start the failed jobs of the run again.

## The update of the Homebrew tap

After a release is on GitHub, three more jobs run, one after the other:

| Job | What it does |
|---|---|
| `cask` | Writes the version and the checksums into the cask of the tap, and compares them with the files of the run |
| `install` | Installs the cask with Homebrew on macOS and on Linux, and compares the version of the installed `mu` |
| `push` | Pushes the cask to the tap: a final version to `main`, a test version to `test` |

If one of them fails, the release stays as it is, and the users of Homebrew keep the version before. The workflow that waits for the release also fails, and you can leave it so. Correct the cause, then start the job `cask` of the run again. The other two jobs follow it:

```sh
gh run view <run id> --json jobs --jq '.jobs[] | select(.name == "custom-release-tap / cask") | .databaseId'
gh run rerun --job <id of the job>
```

The jobs can run again as often as you need. If the tap has the cask already, `push` changes nothing. It refuses these casks:

- a final version that is older than the one on `main`
- a cask that `cask` made before the last change of the tap, because it lacks that change

So do not start only the failed jobs after a change of the tap.

If the cause is in a file of this repository, a new run of the same tag still uses the old file. Then correct the file on `main`, and the next release updates the tap. If the users cannot wait, commit the version and the checksums to `main` of the tap by hand.

## Change the release workflow

`dist` writes the file `.github/workflows/release.yml`. Do not edit it by hand. Its settings are in `dist-workspace.toml` and `crates/mu-cli/dist.toml`. After you change one of them, write the workflow again, and commit all the files together:

```sh
mise run release:generate
```

That workflow calls `.github/workflows/release-build.yml`, which builds, signs and proves the files. It also calls `.github/workflows/release-tap.yml`, which updates the tap. The project wrote these two, so you edit them by hand. Each command in them is a task of `mise.toml`, and the other steps are actions of GitHub. The directory `packaging/` holds the settings of the license texts, of the SBOM and of the package.

The task `lint:release` compares the generated workflow with the settings. CI runs it for each pull request and for each push to `main`.

Renovate updates `dist` and the actions of the workflow in the settings, but it cannot write the workflow. So its pull request with the name "release tooling" fails in CI. Run the command above on its branch, then commit and push the result. After that push the pull request no longer merges by itself: turn its auto-merge off, and the owner merges it.
