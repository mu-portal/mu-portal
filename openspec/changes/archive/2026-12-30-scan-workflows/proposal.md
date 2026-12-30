# Proposal

## Why

The project checks its workflows with `actionlint`, which finds errors of syntax and of types. It does not find a security fault, such as an action with no pinned commit or a stored credential. Issue #1131 tracks the work, and this change is its first part.

## What Changes

- The task `lint:actions` runs `zizmor`, a security scanner for GitHub workflows, after `actionlint`. `mise.toml` pins it.
- The checkouts of `games.yml`, `release-start.yml` and `release-verify.yml` store no credential.
- Two findings of `zizmor` report something that the project needs. A comment in `games-report.yml` and one in `release-tap.yml` ignore them and give the reason.
- The new file `.github/zizmor.yml` ignores three kinds of finding in `release.yml`, because `dist` writes that file.

What the owner notices:

- If `zizmor` has a finding of any severity, a commit that edits a workflow or `.github/zizmor.yml` stops. The CI job `hooks` fails for the same reason.
- The scan uses no network, so it does not run the checks of `zizmor` that ask GitHub.

The change differs from no convention of the field.

Not in this change:

- The removal of the two Rust tests that look for a pinned commit and for the limits of a token. The next change of issue #1131 removes them.
- A change to `release.yml` or to the settings of `dist`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: a new requirement says that the workflows are scanned for security faults.

## Impact

`mise.toml`, `hk.pkl`, `.github/zizmor.yml` and five workflows. The change does not touch `mu` itself, so there is no change note.
