---
title: Changelog and versions
description: The change notes, their checks, the version numbers and the steps of a release.
sidebar:
  order: 8
---

The file `CHANGELOG.md` in the root lists what changed in each version. [Changie](https://changie.dev) builds it from the files in `.changes/`. Do not edit `CHANGELOG.md` by hand. `mise install` gets Changie.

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

## Work that needs no note

A note is for a user of `mu`. This work needs none:

- dependency updates
- OpenSpec changes and archives
- documentation, tests, CI, spikes and skills
- a change of the code that a user cannot see

## Checks

| When | Task | What it refuses |
|---|---|---|
| Before a commit that changes a file of Changie, and in CI | `lint:changes` | A bad note, and a `CHANGELOG.md` that differs from the version files |
| In CI, for a pull request | `lint:change-note` | A pull request that needs a note and has none |

A note is bad if it has no body or an unknown kind. A file holds one note. A file in `.changes/unreleased/` that does not end in `.yaml` is bad too, because Changie does not read it.

The hook before a push has no check for a note, because the title of a pull request is not known at a push.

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

A version follows [Semantic Versioning](https://semver.org), and its tag is `v<version>`. The version in `Cargo.toml` is the version of the next release.

- A release at the end of a phase raises the minor number.
- A release between two phases raises the patch number.
- Before the first major release, a minor release can change any behavior.

The project publishes no binaries yet. You build `mu` from the source.

## Make a release

1. Collect the notes into one version file: `changie batch v<version>`
2. Write `CHANGELOG.md` and the version in `Cargo.toml`: `changie merge`
3. Write the version in `Cargo.lock`: `cargo update --workspace`
4. Open a pull request with the title `chore(release): v<version>`, and merge it.
5. Tag the merge commit `v<version>`.
6. In a new pull request, set the version of the next release in `Cargo.toml`, and run `cargo update --workspace`.

`changie merge` always writes the newest released version to `Cargo.toml`. If you run it between two releases, for example after a fix in a version file, set the version in `Cargo.toml` back before you commit.
