# Design

## Context

See `proposal.md` for the reason, and `explore.md` for the choices of the owner and the facts, which this file names as F1 to F35. These facts shape the design:

- `dist` calls a workflow of the project after the release is on GitHub, and skips it in a dry run (F4, F32).
- Homebrew has a tool that writes the version and the three checksums into a cask (F21). If the cask has that version already, the tool fails (F33). From the version `0.0.0`, it always works (F35).
- A release runs on its version tag (F31). A GitHub App can trust a workflow without a key only on one named branch (F30), so the app needs a key.
- The tap has no cask on its main branch before the first final version.

## Goals / Non-Goals

**Goals:**

- A cask reaches the users only after two systems installed it.
- The job with the key runs no code of a release and no code of Homebrew.
- A test version proves each step of the way before the first final version.

**Non-Goals:**

- A defense against an administrator who can push a version tag. Such a person can already sign and publish.
- A second source of the cask in this repository. The tap holds the only one.

## Decisions

### D1: dist calls a workflow for the tap

`dist-workspace.toml` gets these settings:

```toml
publish-jobs = ["./release-tap"]
publish-prereleases = true

[dist.github-custom-job-permissions]
"release-tap" = { contents = "read" }
```

`mise run release:generate` then writes the job `custom-release-tap` into `release.yml`. The second setting lets the job run for a test version too. A trial with the pinned `dist` added this job and made the last job of `dist` wait for it. Nothing else changed.

The workflow `release-tap.yml` has three jobs, `cask`, `install` and `push`, and each one needs the one before. No job has a condition. Each job starts a task of `mise.toml`.

The page `contributing/scripts` says that a script of the project is Python, and that a few lines that start other programs are a shell task. So the two jobs with Homebrew run the script `scripts/homebrew_cask.py`, which has the commands `update` and `install`. One function of it finds `brew`, adds the tap `mu-portal/tap` and trusts it. These jobs install only `uv` with mise. The push is a short shell task, because its job has the key and must install nothing.

Alternatives: the formula of `dist` with its own push job was refused, because the owner wants a cask, and because that job reads a token of the whole repository. A workflow in the tap that looks for new releases needs no key in this repository, but the update then comes late, and a test version proves less of the way.

### D2: The job `cask` updates the cask of the tap

The job runs on `ubuntu-24.04`, where Homebrew is installed but not on the `PATH` (F34). It names no environment. It downloads the uploads `artifacts-build-local-*` of the same run, which hold a checksum file for each archive, and runs `release:cask`:

1. It takes the version from the plan of `dist`, without the `v`.
2. It adds the tap and trusts it. Then it takes the cask of the branch `main`. If `main` has none, it takes the one of the branch `test`. With no cask on both, it fails.
3. It sets the version of this copy to `0.0.0` and runs `brew bump-cask-pr --write-only --no-audit --no-style --version <version>`. So a second run and a tag that is used again take the same way as a new version. The audit refuses each test version, so the script leaves it out.
4. It compares each of the three checksums in the cask with the checksum file of that archive from the run. Homebrew loads the archives from the release page, so this shows that the page holds the files that the run checked. A checksum for another system is refused, because nothing compares it.
5. It writes the cask to `target/tap/mu-portal.rb`, and the commits of the branches `main` and `test` that it read to `target/tap/commits`. The job uploads both with the name `tap-cask`. A second run of the job replaces the upload.

### D3: The job `install` tries the cask on two systems

The job has two runs, on `macos-15` and on `ubuntu-24.04`. Both machines are from GitHub and have Homebrew (F34). The macOS machine of the project is not used, because nobody checked that it has Homebrew. The task `release:cask-install` adds the tap and trusts it, puts the updated cask into the tap on that machine and runs `brew install --cask mu-portal/tap/mu-portal`. Then it runs `mu version` through the link that Homebrew made, and compares the version. On macOS it also runs `codesign --verify --strict` on the installed program, and asks for the identifier of `mu` and a certificate of Apple. So a new ad-hoc signature by Homebrew fails. The task `release:verify` already checked the kind of the certificate, before the release went out.

### D4: The job `push` writes to one branch

The job runs on `ubuntu-24.04` and names the environment `tap`, which allows only tags that start with `v`. The action `actions/create-github-app-token` makes the token. It gets the client id of the app from the variable `TAP_APP_CLIENT_ID` and the key from the secret `TAP_APP_PRIVATE_KEY` of that environment. Its inputs limit the token to the repository `homebrew-tap` and to the permission to write contents. The action revokes the token at the end of the job.

`actions/checkout` gets the tap with this token. Then `release:tap` runs with `git` only:

1. A version with a hyphen is a test version and goes to `test`. Each other version goes to `main`.
2. For `main`, the script reads the version of the cask there. If that version is newer, the script fails and names both. If `main` has no cask, it takes each final version.
3. It puts the cask into `Casks/mu-portal.rb`. With no difference to the branch, it ends with status 0. If the tap has no branch `test`, a test version makes it. If the commits of `main` and `test` are not the ones that the job `cask` read, the script fails. Without this step, a second run of the failed jobs takes back a change that the owner made to the cask.
4. It makes one commit with the version in its title, in the name of the app.
5. It pushes. For `test`, it starts from `main` and replaces the branch, so `test` is always `main` with one more commit. GitHub refuses this push if `test` is not at the commit of the checkout. For `main`, it pushes without force.

A failed push stops the last job of `dist` only, which does nothing after the release is out. The owner starts the job `cask` again, and the other two follow.

### D5: The cask

The setup page holds the text of the first cask, and the owner puts it on the branch `test` of the new tap. Its version is `0.0.0` and its checksums are placeholders, which the first run replaces. A trial with Homebrew did this and installed the result. The cask has these parts:

- `arch` and `os` give the name of the archive for each system. `depends_on arch: :arm64` inside `on_macos` refuses a Mac with an Intel processor. Without it, the update tool stops (F22).
- `binary` links the program as `mu`.
- If `opt/mu` exists in the directory of Homebrew, `caveats` shows the hint for the mail tool. Otherwise it shows nothing.

A change of the cask is a commit in the tap. The next release keeps it.

### D6: The install with mise

Nothing in the release changes for mise. `mise use -g github:mu-portal/mu-portal@<version>` finds the right archive with no option (F12). The command with no version takes the newest final version, so it works from the first one on. Before that, the user names a test version, because mise hides them (F13). The page tells to run `mu server stop` and `mu server start` after an update (F26).

### D7: The pages

- `start/install.md`: Homebrew, then mise, then the package and the archives, then the build from the source. Each of the first two parts tells how to install, update and remove `mu`. A note says that the commands for Homebrew, and the one for mise with no version, work from the first final version on. It gives the command for a test version with mise.
- `contributing/release-tap.md`: the steps of the owner for the tap, the app and the environment, a new key, and the answer to a leak.
- `contributing/changelog.md`: the job for the tap, how to start it again, and the step of the first final version that removes the note.
- `guides/server.md`: the restart after an update with mise.
- `guides/check-a-download.md`: a link to the install page.
- `decisions/releases.md`: the reasons for the cask, the app and the three jobs, and why one job uses a macOS machine of GitHub.

## Requirement map

| Requirement | Decision |
|---|---|
| Each release updates the cask of Homebrew | D1, D2, D5 |
| The cask is installed before the push | D1, D3 |
| A test version stays away from the users of Homebrew | D1, D4 |
| Only the push to the tap gets the key of the app | D4 |
| Only the signing job gets the certificate | D4 |
| Each job of a release has a fixed machine | D3 |

## Reuse

- The workflow `.github/workflows/release-tap.yml` (new) follows `.github/workflows/release-build.yml`: a called workflow with one task for each step, and one job with the secret.
- The script `scripts/homebrew_cask.py` (new) follows `scripts/rust_check.py`: inline metadata, the standard library only, and a task that starts it with `uv`. The push is a shell task in `mise.toml`, as `release:sign` is.
- The update of the cask is the tool of Homebrew, and the token is the action of GitHub.
- The tests of the script go into `scripts/test_homebrew_cask.py` (new), and the ones of the push into `scripts/test_release_tap.py` (new). They follow `scripts/test_rust_check.py` and `docs/pictures/test_make.py`, with stand-ins for the programs. `pytest.toml` and the task `test:scripts` find them with no change.
- The tests of the push use the real `git` in a temporary directory. One fixture gives it an environment with no settings of the developer. No Rust test needs a new helper.
- The tests of the settings and the workflow go into `crates/mu-cli/tests/repo_config.rs`, with its readers `env_of`, `step_with`, `conditions` and `release_settings`. One constant there lists the workflows of a release. Each rule for all of them reads this list: the runners, the commits of the actions, the secrets and the cache. A rule with an exception names the exception.
- The page `docs/src/content/docs/contributing/release-tap.md` (new) follows `docs/src/content/docs/contributing/release-signing.md`.

## Invariants

- I1: A test version never changes the main branch of the tap. Enforced: `mise.toml`. Test: `test_a_test_version_goes_to_the_test_branch`.
- I2: The main branch of the tap never goes back to an older version. Enforced: `mise.toml`. Test: `test_an_older_version_is_refused`.
- I3: No job but `push` gets the key of the app. Enforced: `.github/workflows/release-tap.yml`. Test: `one_step_names_the_key_of_the_app`.
- I4: A cask whose checksums differ from the files of the run never leaves the job `cask`. Enforced: `scripts/homebrew_cask.py`. Test: `test_another_checksum_in_the_cask`.
- I5: A cask with a failed install never reaches the tap. Enforced: `.github/workflows/release-tap.yml`. Test: `the_push_waits_for_the_install`.
- I6: The push never takes back a change of the tap. Enforced: `mise.toml`. Test: `test_the_tap_changed_after_the_update`.

These things have no test in this repository, and review alone covers them: the text of the first cask, the pages, the behavior of Homebrew and mise, and the settings of the app and the environment. The proof after the merge shows that they work together.

## Not covered

- An install by Homebrew on Linux with arm64 in the workflow. A trial by hand passed, and the workflow compares the checksum of that archive.
- Two final versions at the same time. The second push fails, because the tap changed or because it uses no force. The owner starts the job `cask` again.
- A change of one branch of the tap in the few seconds between the checkout of the tap and a push to the other branch. The push goes through and takes nothing back, but its cask lacks that change. If the change is on `main`, the next test version has it. If it is on `test`, the owner makes it on `main` too.
- A person who changes the tap by hand. The next release keeps the change, and tests the cask with it.
- A user with both the cask and another `mu`, such as the package or an own build. The order of the `PATH` decides, and the page tells it.
- The restart of the server after an update with mise. The page gives the way that works.
- A new version of mise or Homebrew with another behavior. For Homebrew, a failed job shows it. For mise, nothing does.

## Risks / Trade-offs

- [The key of the app leaks] → It can write to the tap only, so a wrong cask is the worst result. The page tells how to replace the key and how to restore the tap.
- [The macOS machines of GitHub are busy] → The release is out already. The job waits, or it fails and the owner starts it again.
- [The release is out, and the tap fails] → The users of Homebrew keep the old version, and the owner starts the jobs again.
- [Homebrew changes its update tool] → The job fails before the push.

## Migration Plan

1. Merge the change. Nothing runs, because only a version tag starts the job.
2. The owner makes the tap, the app and the environment by the new page.
3. The owner makes the next test version. It proves the way up to the branch `test`.
4. The first final version puts the cask on `main`, and the note leaves the install page.

To go back, remove the two settings of D1 and generate the workflow again. An installed `mu` stays.
