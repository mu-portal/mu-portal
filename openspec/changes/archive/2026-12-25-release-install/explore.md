---
name: release-install
mode: full
status: adopted
recall: done
---
# Exploration: release-install

## Problem

Question: How does a user install `mu` with Homebrew or with mise, and get a later version with the same tool?

Why: A user has to find, download, check and unpack a file by hand, and does the same again for each new version (#801).

If nothing is done: The releases stay usable by hand only, and a user keeps an old version.

- K1: A final version goes out only after the signatures of stage 2, which are on main.
- K2: The macOS program keeps its Developer ID signature after the install, because macOS ties the Keychain items to it (29h4pwetab, vhw5hg0483).
- K3: The project reuses a tool that exists before it writes an own one (5rk42v8qs1).
- K4: A step of an own workflow is one mise task (spec developer-workflow).

## Parts

- The formula: its content, and the conflict with the mail tool `mu`.
- The push to the tap: the access, the job, and what a test version does.
- The install with mise.
- The documentation: install, update and remove.

## Facts

| id | fact | source |
|---|---|---|
| F1 | dist 0.34.0 writes the formula `mu-portal.rb` from the settings `installers`, `tap` and `formula`. The file becomes one more file of the release. The install command is `brew install mu-portal/tap/mu-portal`. | `dist plan --tag v0.2.0` in a copy of the code, on 2026-12-24 |
| F2 | The formula of dist has no line for a conflict, and no setting adds one. | https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/installer/homebrew.rb.j2 |
| F3 | The push job of dist reads the secret `HOMEBREW_TAP_TOKEN` with no environment, and commits as `axo bot`. | https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/partials/publish_homebrew.yml.j2 |
| F4 | An own job in `publish-jobs` runs after the release is on GitHub. dist skips it for a test version, unless `publish-prereleases` is true. | https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2 |
| F5 | Homebrew has a formula `mu`, a mail search tool, which installs a program with the same name. | `brew info --json=v2 mu` |
| F6 | With no line for the conflict, Homebrew installs `mu-portal` beside `mu`, but the command `mu` stays the mail tool. With the line, it refuses and names `brew unlink mu`. After that, the install works. | Trial formula in the container `ghcr.io/homebrew/brew`, Homebrew 7.0.22 |
| F7 | A cask of the project works on Linux too. If the mail tool comes later, it takes over the command `mu` with a warning only. | Trial cask in the same container |
| F8 | A cask cannot declare a conflict with a formula. | https://github.com/Homebrew/brew/blob/main/docs/Cask-Cookbook.md |
| F9 | Homebrew does not install a formula that has no bottle if the Mac has no developer tools. The installer of Homebrew brings them. | https://github.com/Homebrew/brew/blob/main/Library/Homebrew/formula_installer.rb |
| F10 | Homebrew signs a program again only if it changed a library path in it. `mu` for macOS uses libraries of the system only, so nothing changes. | https://github.com/Homebrew/brew/blob/main/Library/Homebrew/extend/os/mac/keg_relocate.rb, and `otool -L` of the released program |
| F11 | Homebrew refuses code of a tap that the user does not trust. An install by the full name trusts that formula only, with no question. | https://github.com/Homebrew/brew/blob/main/docs/Tap-Trust.md |
| F12 | `mise use github:mu-portal/mu-portal@0.2.0-rc.2` installs the right archive on macOS and on Linux with glibc, with no option. The macOS signature stays valid. | Trials on macOS and in `debian:trixie-slim`, mise 2026.12.15 |
| F13 | mise hides test versions, unless the user names one or sets `prerelease`. | https://github.com/jdx/mise/blob/main/docs/dev-tools/backends/github.md |
| F14 | A short name in mise needs about 5,000 stars, and mise takes no pull request for one. | https://github.com/jdx/mise/blob/main/docs/contributing/registry.md |
| F15 | A deploy key gives access to one repository, can write, and has no expiry date. | https://docs.github.com/en/authentication/connecting-to-github-with-ssh/managing-deploy-keys |
| F16 | `mu server restart` runs the command name of the server again, so an update at the same link takes effect. | `crates/mu-cli/src/server.rs`, `docs/src/content/docs/guides/server.md` |
| F17 | The spec `release` says that the job of the signature is the only one that names an environment. | `openspec/specs/release/spec.md`, scenario One job names the secrets |
| F18 | The repository `mu-portal/homebrew-tap` does not exist yet. | `gh repo view`, 2026-12-24 |
| F19 | If the mail tool `mu` is there first, Homebrew installs the cask with exit status 0, warns `skipping link`, and the command `mu` stays the mail tool. The commands `brew unlink mu && brew link --cask mu-portal` give the command to this project. | Trial cask in the container `ghcr.io/homebrew/brew`, Homebrew 7.0.22 |
| F20 | A `caveats` block of the cask can show a hint only if the mail tool is installed. | The same trial, with and without the mail tool |
| F21 | `brew bump-cask-pr --write-only` changes the version and the three checksums of the cask in place, in 3 seconds. The checksums agree with the release. For a test version it needs `--no-audit`, because its audit refuses a pre-release. | The same trial, from v0.2.0-rc.1 to v0.2.0-rc.2 |
| F22 | The cask needs `depends_on arch: :arm64` for macOS. Without it, the update tool stops. | The same trial |
| F23 | The macOS program starts with the download mark (quarantine) that Homebrew sets on a cask. | `xattr -w com.apple.quarantine` and `mu version` on macOS, 2026-12-24 |
| F24 | `mu` has no command that writes shell completions. | `mu --help` of v0.2.0-rc.2 |
| F25 | After `brew upgrade --cask mu-portal`, `mu server restart` runs the new version. The old directory is gone, but the link is the same. | Trial in the container `ghcr.io/homebrew/brew`, v0.2.0-rc.1 to v0.2.0-rc.2, server running |
| F26 | After an update with mise that removes the old version, `mu server restart` fails with exit status 1, and the old server keeps running. This is so with `mise activate` and with the shims. With `mise activate`, `mu server stop` and then `mu server start` ran the new version. | Trial in `debian:trixie-slim`, the same two versions |
| F27 | The organization `mu-portal` has deploy keys turned off. | `gh api orgs/mu-portal`, field `deploy_keys_enabled_for_repositories`, 2026-12-24 |
| F28 | A cask can get another name later: `cask_renames.json` in the tap maps the old name to the new one. | https://github.com/Homebrew/brew/blob/main/docs/Rename-A-Formula.md |
| F29 | The action `actions/create-github-app-token` gives a token of a GitHub App that ends after one hour. The step can limit it to one repository and to one permission. | https://github.com/actions/create-github-app-token/blob/v3.5.0/README.md |
| F30 | A GitHub App can trust a workflow with no private key. Each policy names one branch, and this function is a public preview since 2026-12-18. | https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/creating-a-workload-federation-policy-for-a-github-app |
| F31 | A release runs on its version tag, and not on a branch. | `.github/workflows/release-start.yml`, `RELEASE_REF` |
| F32 | An own publish job starts after the job `host`. In a dry run, `host` does not run, so the publish job does not run either. | https://github.com/axodotdev/cargo-dist/blob/v0.34.0/cargo-dist/templates/ci/github/release.yml.j2 |
| F33 | `brew bump-cask-pr` ends with status 1 if the cask already has the version, or if a file of the release is missing. | Trial in the container `ghcr.io/homebrew/brew`, Homebrew 7.0.22 |
| F34 | The machines `ubuntu-24.04` and `macos-15` of GitHub have Homebrew. On Ubuntu it is not on the `PATH`. | https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md, https://github.com/actions/runner-images/blob/main/images/macos/macos-15-arm64-Readme.md |
| F35 | If the version of the cask is set to `0.0.0` first, the update tool also works for the version that the cask had already, with right and with wrong checksums. The result is the same each time. | Trial in the container `ghcr.io/homebrew/brew`, Homebrew 7.0.22 |

## Assumptions

None.

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which kind of Homebrew package is `mu`? | A cask, for macOS and Linux. The operator calls it the right, current and idiomatic way. | operator | yes | yes | yes |
| C2 | How does the workflow write to the tap? | With a GitHub App that is installed on `mu-portal/homebrew-tap` only. Its private key is in an environment of its own that only version tags can use. The operator chose a deploy key first, and changed to the app because the organization has deploy keys turned off (F27). | operator | no | yes | yes |
| C3 | What does a test version do with the tap? | Its cask goes to a test branch of the tap, which no user gets. | operator | no | yes | yes |
| C4 | What does the cask do if the mail tool `mu` is installed? | It installs, and shows a hint with the two commands that give the command `mu` to this project. | operator | no | yes | yes |
| C5 | Where does the cask live, and what changes it? | In `mu-portal/homebrew-tap`. For each release, the job updates it with the tool of Homebrew, installs it once as a test, and then pushes it. | operator | no | yes | yes |
| C6 | Which order has the install page? | Homebrew, mise, the macOS package and the archives, then the build from source. | operator | no | yes | yes |
| C7 | Does the project ask mise for a short name? | No. | operator | no | yes | yes |
| C8 | Does the app use a private key, or the trust with no key? | A private key. The trust names a branch, and a release runs on a tag (F30, F31). | agent | no | no | yes |
| C9 | Where does the first cask come from? | The owner puts it on the test branch of the tap with the setup. The job takes the cask of the main branch, or the one of the test branch if the main branch has none. | agent | no | no | no |
| C10 | Which job holds the key? | One job that only pushes. Another job, with no secret, changes the cask and installs it. | agent | no | no | no |
| C11 | What does a second run of the job do? | With the same version, it changes nothing and passes. An older version than the one of the main branch is refused. | agent | no | no | no |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C1 | A cask in a tap of the project | none | F7, F21 |
| C1 | A formula that dist writes | none | F1, F2, F9 |
| C1 | No package of Homebrew, only the installer package and mise | none | F12 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The cask name `mu-portal` | `cask_renames.json` in the tap maps the old name to the new one (F28) | `tap_migrations.json` in the tap names the new tap | not supported: a second cask would install the same command | not supported: there is one cask | not supported: a deleted name is not used again |
| N2 | The tap `mu-portal/homebrew-tap` | GitHub redirects the old address | GitHub redirects the old address | not supported: a copy gets no push | not supported: there is one tap | The owner installs the app on it again and puts the cask back |
| N3 | The mise name `github:mu-portal/mu-portal` | GitHub redirects the old address | GitHub redirects the old address | not supported: it is the address of the repository | not supported: it is the address of the repository | not supported: the releases would be gone |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Change the version and the checksums of a cask | adopt | update cask in own tap after a release | https://docs.brew.sh/Manpage, https://github.com/Homebrew/brew/blob/main/Library/Homebrew/dev-cmd/bump-cask-pr.rb | `brew bump-cask-pr --write-only`, BSD-2-Clause, release 7.0.22 of 2026-12-21. The trial shows the right checksums (F21). |
| P2 | Write to another repository from a workflow | adopt | GitHub App token in a workflow | https://github.com/actions/create-github-app-token | MIT, release v3.5.0 of 2026-12-18, made by GitHub (F29). |
| P3 | Actions that change a cask for a project | borrow | update cask in own tap after a release | https://github.com/LanikSJ/homebrew-bump-cask | They need a personal token and open a pull request. The project calls the same command of Homebrew itself. |

## Walkthrough

1. A user runs `brew install mu-portal/tap/mu-portal`. Homebrew trusts this cask, loads the archive of the machine and links `mu`. `mu version` prints the version.
2. A user who has the mail tool `mu` sees this hint at the end of the install:

   ```
   The formula mu, a mail tool, has a command with the same name. To use this mu, run:
     brew unlink mu && brew link --cask mu-portal
   ```

3. A new version is out. The user runs `brew upgrade --cask mu-portal`, and then `mu server restart`. `mu server status` shows the new version.
4. Another user runs `mise use -g github:mu-portal/mu-portal`. For an update, the user runs `mise upgrade`, then `mu server stop` and `mu server start`.
5. The owner pushes the tag of a test version. After the release is on GitHub, a job changes the cask, installs it on macOS and on Linux, and compares the version. The next job pushes the cask to the test branch of the tap. The main branch of the tap stays as it was.
6. The owner pushes the tag of a final version. The same jobs push the cask to the main branch.
7. If a job for the tap fails, the release stays on GitHub, and the users of Homebrew keep the old version. The owner starts the failed job again.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | The mail tool `mu` keeps the command, and the user starts the wrong program. | tested | The hint shows only in this case, and its commands work (F19, F20). |
| R2 | Homebrew breaks the signature or the start of the macOS program. | designed-out | The job installs the cask on macOS, checks the signature and starts the program before the push (C5). The program starts with the download mark (F23), and Homebrew signs again only after it changed a library path (F10). |
| R3 | A second run of an old release moves the tap back. | designed-out | The job refuses an older version (C11). |
| R4 | Somebody uses the key of the app for another repository. | designed-out | The app is on the tap only, and only version tags reach the environment (C2). |
| R5 | A test version reaches a user of Homebrew. | designed-out | A test version changes the test branch only (C3). |
| R6 | After an update with mise, the restart fails. | tested | `mu server stop` and `mu server start` work, and the install page tells it (F26). |
| R7 | The release is out, and the push to the tap fails. | accepted | The operator saw it with C3. The test version tries the push before the first final version, and the owner can start the job again (C11). |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1, C5, C9, N1, F21, F33 | O1 |
| old-data | N1, N2, F25, F26. A user has no install by Homebrew before this change | none |
| evidence | R1, R2, R6 against F10, F19, F20, F23, F26, and C1 to C7 against the conversation. R2 has no install by Homebrew on macOS yet, so its outcome is designed-out and not tested | none |
| cells | C2, C8, C9, C10, C11 | none |
| undecided | Walkthrough steps 5 to 7, C3, C9, C11 | none |
| unasked | Parts, C7, K1 | none |
| prior-art | P1, P2, P3 against F21, F29, F33 | none |
| contradiction | C2 against F17, C3 against F4 | O2 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C5 | The main branch of the tap has no cask before the first final version, so the update tool has no file to change. | fixed | C9 | no |
| O2 | C2 | The spec allows only the job of the signature to name an environment, and the push to the tap names one too. | fixed | The change modifies that requirement, so that each secret reaches one step of one job (C10) | no |

## Not yet specified

- The name of the GitHub App. The owner chooses it in the setup.
