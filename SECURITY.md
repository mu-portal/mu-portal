# Security policy

## How to report a vulnerability

Report a vulnerability in private. Do not open a public issue for it.

1. Open the [Security tab](https://github.com/mu-portal/mu-portal/security) of the repository.
2. Select "Report a vulnerability".
3. Describe the problem, the affected version and the steps that show it.

GitHub sends the report to the maintainer only.

## What to expect

The maintainer reads each report and answers in the same private thread. After a fix is released, the maintainer publishes an advisory and credits the reporter, unless the reporter asks for no credit.

## Check a download

Each release has a proof of origin for its files, and the macOS files have a signature. The guide [Check a download](docs/src/content/docs/guides/check-a-download.md) gives the steps. The first test version is older than these checks, so it has no proofs and no signature. If a file from a newer release fails such a check, report it as a vulnerability.

## Supported versions

The project publishes test versions only. Until a final version is out, only the `main` branch receives fixes.
