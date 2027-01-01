---
title: Developer workflow
description: One tool list and one command list, for a contributor and for CI.
sidebar:
  order: 15
---

## Decision

`mise` installs the tools of the project and runs its tasks. The file `mise.toml` is the only list of both. `hk` runs the git hooks. A hook step that has a `mise` task calls that task. The hooks run only checks that take a few seconds: before a commit, and on a commit message. No hook runs before a push.

CI runs the checks for each pull request and for each push to `main`, but it does not scan for secrets. Only the hook before a commit runs that scan. Each command step of the CI workflow is one `mise` task. A contributor runs the tests of what changed.

Each commit message and each pull request title follows the Conventional Commits format. A hook checks the message, and CI checks the title.

The `main` branch accepts a change only through a pull request, and only after the check `ci-ok` passes. That check needs every other job of the workflow.

Rust code follows the `rust-best-practices` skill. The workspace lints enforce the parts that a lint can check.

The rules are on the Contributing page for the [build](/contributing/build/).

## Reason

A check command that exists in two places drifts. With one list, a contributor runs exactly what CI runs, and a failure in CI can be repeated on a laptop with one command.

A hook that takes minutes delays each commit and each push, and CI runs the same checks again. So a hook holds only a check that costs almost no time. CI is the gate, because a hook is a choice of each clone.

## Source

The OpenSpec changes `dev-workflow` and `hooks-light`.
