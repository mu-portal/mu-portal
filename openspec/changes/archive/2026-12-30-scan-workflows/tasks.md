# Tasks

## 1. The scan

- [x] 1.1 In `games.yml`, `release-start.yml` and `release-verify.yml`, add `persist-credentials: false` to the checkout, as D2 says. In `games-report.yml` and `release-tap.yml`, add the ignore comment and its reason, as D3 says. Add `.github/zizmor.yml` with a reason, as D4 says. In `mise.toml`, pin `zizmor`, and make `lint:actions` run it with `--offline` on `.github/workflows/` after `actionlint`. Review alone covers the scenario "The task scans the workflows". Make sure that the task reports no finding. Verify with `mise run lint:actions`. Covers: The workflows are scanned for security faults
- [x] 1.2 In `hk.pkl`, add `.github/zizmor.yml` to the paths of the step `actions`, as D1 says. Make sure that each hook check passes. Verify with `mise run hooks:check`. Covers: The workflows are scanned for security faults

## 2. Checks

- [x] 2.1 Run every check of the workspace. Make sure that the task passes. Verify with `mise run check`. Covers: none
