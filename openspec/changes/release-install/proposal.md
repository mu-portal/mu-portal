# Proposal

## Why

Issue #801 tracks this work. A user has to find, download, check and unpack `mu` by hand, and does the same again for each new version. With Homebrew or mise, one command installs `mu`, and one command updates it.

This change is the last of three stages. The first one builds and publishes the archives (#19). The second one signs them (#257).

## What Changes

- The project gets a tap, which is a repository with packages for Homebrew: `mu-portal/homebrew-tap`. It holds one cask, `mu-portal`, for macOS on Apple silicon and for Linux.
- Each release updates the cask with the version and the checksums of its archives.
- A job installs the updated cask on macOS and on Linux before another job pushes it.
- A final version goes to the main branch of the tap. A test version goes to the branch `test`, which no user gets.
- A GitHub App gives the workflow the access to the tap. Its key reaches one step of one job.
- The install page tells how to install, update and remove `mu` with Homebrew and with mise.
- A new Contributing page tells the owner how to make the tap and the app.

Not in this change:

- A formula for Homebrew, and an entry in the main collections of Homebrew.
- A short name in the registry of mise. It asks for about 5,000 stars.
- A verb that removes `mu` and its data (#827).
- A restart that works after each update with mise. The page gives the two commands that work.
- Shell completions, because `mu` cannot write them.
- The first final version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release`: each release updates and tests the cask of Homebrew. The rule for the environments of GitHub allows the one of the tap. The rule for the machines allows a macOS machine of GitHub for the install of the cask.

## Impact

- New files: the workflow `release-tap.yml` and the page `contributing/release-tap.md`.
- Edited files: `dist-workspace.toml`, `release.yml` (generated), `mise.toml`, `crates/mu-cli/tests/repo_config.rs`, `crates/mu-cli/tests/release_tasks.rs`, `crates/mu-cli/tests/support/mod.rs`, `crates/mu-cli/tests/build_stamp.rs`, `crates/mu-cli/tests/changelog.rs`, and the pages `start/install.md`, `guides/check-a-download.md`, `guides/server.md`, `decisions/releases.md` and `contributing/changelog.md`.
- No Rust code of `mu` changes. No crate and no tool of `mise.toml` is added. One new action of GitHub makes the token of the app.
- The owner makes the public repository `mu-portal/homebrew-tap`, the GitHub App, and the environment `tap` with one secret and one variable. The pull request needs none of them, but the next test version does.

## Choices the owner will notice

- `brew install mu-portal/tap/mu-portal` installs `mu`. The first part of the name is the tap. The short form `brew install mu-portal` works only after the user trusts the tap.
- If the mail tool `mu` of Homebrew is there first, the install ends with success, but the command `mu` still starts the mail tool. The cask then shows a hint with two commands. If the mail tool comes later, Homebrew gives it the command and says so.
- After an update, the running server keeps the old version. With Homebrew, `mu server restart` starts the new one. With mise, the restart can fail, because mise removes the old directory. There the user runs `mu server stop` and `mu server start`.
- The cask reaches the tap some minutes after the release is on GitHub. If a job for the tap fails, the release stays, and the users of Homebrew keep the old version until the owner starts the job again.
- An older version than the one in the tap is refused. So a second run of an old release cannot move the users back.
- Until the first final version, the main branch of the tap has no cask, and the command for Homebrew fails. The command for mise with no version finds nothing either, but mise can install a named test version. The install page says so, and the steps of the first final version remove that text.
- The app can write to the tap only. Its key has no last day.
- Untested until the next test version: the app, its environment, the push, and the install by Homebrew on macOS.

## Where this differs from the convention of the field

- Homebrew suggests a formula for open-source command line programs. A cask installs the signed program as it is, needs no developer tools, and is usual for programs that a project builds itself.
- `dist` can write a formula and push it. The project does not use this, because `dist` writes no cask.
- Many projects push to the tap with a personal token in the whole repository. Here an app has the access, and its key is in an environment for version tags only.
- Many projects push the package with no test. Here two systems install it first.
