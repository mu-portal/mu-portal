# Design

## Context

See proposal.md for the reason. The hook before a commit and the CI job `hooks` both run the task `lint:actions` through the step `actions` of `hk.pkl`.

Facts, and how each one was checked:

- With no settings, `zizmor` reports 13 findings in the workflows. With the settings of this design it reports none, and it exits with 0. Runs on a copy of the workflows showed both.
- `zizmor` exits with 11 to 14 for a finding, by its highest severity. Source: its page on usage, read through Context7.
- `zizmor` reads `.github/zizmor.yml` with no flag. Without the file, a run on the copy reported the findings of `release.yml` again.
- `--offline` forbids each online operation. Source: the help text of the tool.
- After the three checkouts that change, one git command contacts the server: `git ls-remote` for a tag, in the task `release:gate`. The repository is public, and an anonymous `git ls-remote` gave its tags.
- Renovate updates `zizmor` in `mise.toml`. Source: the list of mise tools in the source of Renovate.

## Goals / Non-Goals

**Goals:**

- A security fault in a workflow stops the commit and fails CI.

**Non-Goals:**

- The audits of `zizmor` that need the network.
- A correction of what `dist` writes into `release.yml`.

## Decisions

### D1: The scan is a second command of `lint:actions`

The hook and CI already run this task for the workflows, so no new step and no new job is necessary. The step `actions` of `hk.pkl` also gets `.github/zizmor.yml` in its paths, because an edit of that file can bring a finding back. The alternative was the step for `zizmor` that `hk` provides. It puts a check command outside `mise.toml`, which holds all of them.

### D2: Three checkouts store no credential

`games.yml`, `release-start.yml` and `release-verify.yml` get `persist-credentials: false`, as other checkouts of the project have. The `gh` commands in these jobs read `GH_TOKEN`, not the credential of git.

### D3: A finding that the project needs has its comment in the workflow

- `games-report.yml` uses the trigger `workflow_run`. The workflow checks out no code, its token can only write issues, and it acts only on the scheduled run.
- `release-tap.yml` stores the token for `mu-portal/homebrew-tap`, because the task pushes to that repository. The comment is on the line `token:` and not on the line `uses:`, where the version comment that Renovate updates is.

### D4: `.github/zizmor.yml` ignores three audits for all of `release.yml`

The audits are `excessive-permissions`, `secrets-inherit` and `template-injection`. `dist` writes the file, so an edit by hand is lost, and line numbers move. The alternative was to leave the file out of the scan. With that, no other audit reads it, and `unpinned-uses` still matters there.

## Risks / Trade-offs

- [A new release of `zizmor` has a new audit that reports a workflow] → The release comes in a pull request of Renovate, where the job `hooks` fails first.
- [A new fault of the three kinds in `release.yml` stays hidden] → Only `dist` can correct it. A review of a `dist` update reads the difference.
- [A checkout with no credential breaks a release] → This pull request starts a release dry run, which runs both checkouts of the release. The dry run ends before `git ls-remote`, so the anonymous read of the tags in the facts above covers that command. If the repository becomes private, the command fails and the release stops before it publishes.

## Migration Plan

Merge. To undo, revert the commit.

## Requirement map

| Requirement | Decision |
|---|---|
| The workflows are scanned for security faults | D1, D2, D3, D4 |

## Reuse

- `.github/zizmor.yml` (new) follows `.github/actionlint.yaml`: a settings file of a tool with a reason for each entry.

## Invariants

- I1: No workflow has a finding of `zizmor` that the project does not ignore. Enforced: `mise.toml`. Test: none: the CI job `hooks` runs the scan itself.
- I2: Each ignored finding has its reason beside it. Enforced: `.github/zizmor.yml`. Test: none: review alone covers the text of a reason.

## Not covered

- The audits that need the network, because a hook must work with no connection.
- `git ls-remote` of the task `release:gate` in a run of GitHub Actions. A dry run ends before it, so the next release is its first run with no credential.
