---
title: Releases
description: dist builds each release of mu for three platforms, and a pushed tag or a button starts it.
sidebar:
  order: 38
---

## Decision

The tool [dist](https://axodotdev.github.io/cargo-dist/) builds and publishes each release of `mu` on GitHub. It also writes the workflow that does this, from the settings in the repository.

A release holds one archive for each of three platforms, and a file with the SHA-256 checksum of each archive:

| Platform | Archive |
|---|---|
| macOS on Apple silicon | `mu-portal-aarch64-apple-darwin.tar.gz` |
| Linux on x86-64 | `mu-portal-x86_64-unknown-linux-musl.tar.gz` |
| Linux on arm64 | `mu-portal-aarch64-unknown-linux-musl.tar.gz` |

`dist` adds two files of its own. The file `sha256.sum` holds all the checksums, and `dist-manifest.json` describes the release for other tools.

- An archive holds `mu`, the readme, the changelog and the license. There is no install script.
- The Linux binary is static, so it uses no library of the system.
- A Mac with an Intel processor, Windows and each other platform get no binary. A user of such a system can try to build `mu` from the source.

The macOS archive is built on the macOS machine of the project, and the Linux archives on machines of GitHub.

Two things start a release: a pushed tag `v<version>`, and a button in GitHub that asks for a tag. The button makes a dry run by default, which publishes nothing.

Each binary runs on its own platform before the release goes out. A check refuses a final version from a commit that is not on `main` or that did not pass its checks. The page [Changelog and versions](/contributing/changelog/) gives the steps.

## Reason

`dist` is made for Rust programs. It reads the packages and the version from Cargo, and it builds the archives, the checksums and the release. A workflow of our own would repeat that work.

A Linux binary that uses the C library of the system runs only where that library is new enough. A static binary has no such limit, so one file runs on each distribution, also on one with another C library.

The archives have the name of the project, because the name `mu` is short and other programs use it. The platform in the name lets an install tool find the right file.

A pushed tag alone cannot test the release before it exists. With the button, a contributor can try the whole build on a branch. `dist` starts from a tag or from the button, and not from both. So a small workflow of the project presses the button for a pushed tag.

A build can pass and still give a binary that does not start. So the check runs the binary itself, and not only the build.

GitHub offers macOS machines too, but often none is free, and a job that waits too long fails. The machine of the project gives each job a new virtual machine.

Apple sells no more Macs with an Intel processor, and Homebrew does not support them. So a binary for them would serve few users for a short time.

## Limits

- The checks of a release stop mistakes. They do not stop a person who can write to the repository, because that person can change them on a branch.
- If the macOS machine of the project is off, a release waits for it.
- The static binary finds a host name with the DNS and the file `/etc/hosts` only. A name that needs a plug-in of the system, such as a `.local` name, can fail on Linux.
- The binaries have no signature yet. macOS can refuse to open one that a browser downloaded. So the project publishes test versions only.

## Consequences

- The names of the archives are fixed. Links and install tools depend on them.
- The generated workflow does not follow the rule that each step runs a task of `mise.toml`. A check compares it with its settings instead.
- `dist` and the actions of the workflow have fixed versions. An update needs a new workflow from the same pull request.
