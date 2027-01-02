---
title: Build and test
description: The commands that build and test the project.
sidebar:
  order: 1
---

The project uses [`mise`](https://mise.jdx.dev) for its tools and its tasks. The file `mise.toml` in the root is the only list of both. `mise` is the supported way to get Node, `pnpm` and the other tools.

Rust is one exception. The file `rust-toolchain.toml` states the Rust release, and `mise` reads it.

`jq` is the other one. The tests run the scripts of a release, and these scripts call the `jq` of the system in `/usr/bin`. A recent macOS has it, and `ls /usr/bin/jq` shows if yours does. On Linux, install it with the package manager of your system. The tests do not find a `jq` in another directory, such as the one of Homebrew.

## Set up

Run this command in the root of the repository:

```sh
mise install
```

To run the fast checks before each commit, install the git hooks once:

```sh
hk install --mise
```

| Hook | Checks |
|---|---|
| Before a commit | The Rust formatting, if a Rust file changed. The syntax of the TOML and YAML files, if such a file changed. Merge marks. A scan of the staged content for secrets, with `gitleaks` |
| The commit message | The Conventional Commits format |

No hook runs before a push. A hook holds only a check that takes a few seconds. CI runs each check for each pull request and for each push to `main`, except the secret scan.

If the secret scan finds a secret in the staged content, the commit stops. Remove the secret from the file and stage the file again. The file `.gitleaks.toml` lists the paths that the scan does not report: the test fixtures, whose keys are made for the tests, and the lockfiles. A key for a test goes under `tests/fixtures/` of its crate.

## Commit messages

A commit message follows the [Conventional Commits](https://www.conventionalcommits.org) format, for example `fix: handle the empty verb`. The `commit-msg` hook refuses another message. CI checks the title of each pull request in the same way, because the title becomes the commit message on `main`.

## Run the tests of what changed

Before you mark a pull request ready, run the tasks for the files that you changed. If you open a pull request that is no draft, run them before you open it. CI runs the other tasks, so you do not have to.

| You changed | Run |
|---|---|
| Rust code of a crate under `crates/` | `cargo nextest run -p <crate> --locked` |
| A file under `scripts/` or `packaging/`, `mise.toml`, `dist-workspace.toml`, `.changie.yaml`, `pytest.toml`, `.github/rulesets/main.json` or `.github/workflows/ci.yml` | `mise run test:scripts` |
| Another workflow, `hk.pkl` or `Cargo.lock` | `mise run test:config` |
| A workflow or `.github/zizmor.yml` | `mise run lint:actions` |
| The release workflow, `dist-workspace.toml` or `crates/mu-cli/dist.toml` | `mise run lint:release` |
| A file under `.changes/`, `.changie.yaml` or `CHANGELOG.md` | `mise run lint:changes` |
| A file under `openspec/` | `mise run lint:specs` |
| A file under `.agents/skills/tracking-audit/` | `mise run test:audit` |
| A file under `docs/` or `architecture/`, or `crates/mu-config/src/default-keys.toml` | `mise run docs:check` |

The task `lint:specs` validates the specs in `openspec/specs/` in strict mode. It does not read the changes, because a draft change is not valid until its work starts. The task `test:audit` runs the tests of the tracking audit skill, and `test:scripts` runs the tests in `scripts/`. The task `test:config` runs only the tests there that compare the files of the configuration. The task `lint:files` checks the TOML and YAML files and looks for merge marks. The page [Scripts and their tests](/contributing/scripts/) says how to write a script and its test.

CI runs its checks as tasks of `mise`, and not through the git hooks. So a new check needs a step in `ci.yml`, also if a hook runs it.

## Check the Rust workspace

```sh
mise run check
```

This task runs the formatting check, the lints, the tests, the documentation build and the dependency policy. To see each task and its command, run `mise tasks`.

The build writes the binary to `target/debug/mu`. The checks do not sign it.

### The shared build output

On your machine, `mise` runs `cargo` through [mbx](https://mr-boxington.jdx.dev), a cache for the output of the compiler. If another worktree already compiled a crate from the same files, mbx takes the output from its store and does not compile the crate again. `mise install` installs mbx. The wrapper works in each task of `mise`, in `mise exec`, and in a shell where `mise` is active. Each worktree keeps its own `target/`.

CI and the release build run `cargo` itself, because `mise.toml` turns the wrapper off when the variable `CI` is set.

All worktrees trust the one store. So for each build of a branch that you did not read, set `MBX_DISABLE=1`. Then `cargo` does not read the store and puts nothing into it. This does not protect you from harmful code, because a build runs code of the branch with the rights of your account. Build such code only in CI or in a virtual machine.

The same variable shows whether mbx causes a fault:

```sh
MBX_DISABLE=1 mise run check
```

### The first check in a new worktree

A new Git worktree has no `target/` directory, so its first check compiles every dependency. If you make the worktree with [worktrunk](https://worktrunk.dev), this is not necessary. The file `.config/wt.toml` tells worktrunk to copy `target/debug/` from the main checkout into the new worktree. If the build there is current, the first check then compiles only the crates of this project again.

An old build in the main checkout helps little, because `cargo` compiles each dependency that changed, and each crate that uses it. So run `mise run check` in the main checkout after a change of `Cargo.lock`, of the build profiles in `Cargo.toml` or of the Rust release.

The copy shares its blocks on the disk with the original, so it is fast and needs almost no space. If the file system cannot share blocks, worktrunk copies nothing.

Worktrunk runs the hook of a repository only after you approve it. Approve it once in the main checkout:

```sh
wt config approvals add
```

If you make the worktree in another way, or if the main checkout has no build, the first check is a full build.

## Build a mu to use

```sh
mise run build
```

This task builds `mu` and puts a copy at `target/local/mu`. Run your server and your client from that path. A later `cargo build` or `cargo test` writes only `target/debug/mu`, so it does not change the copy. `cargo clean` deletes the copy. After a clean, run the task again.

If a step fails, the older file stays at `target/local/mu`. A server that runs from the older file continues to run it. To run the new file, use `mu server restart`.

### The version of a build

`Cargo.toml` holds the version of the newest release. `mise run build` asks Changie for the number of the next release and gives it to `mu`, which shows it with `-dev` at its end. The task fails if Changie cannot read a note.

Another build, such as `cargo build` or `cargo install`, shows the version of `Cargo.toml` with no `-dev` mark. So use `mise run build` if you must tell your build from a release. If you build a release commit with the task, it shows the next patch number with `-dev`, because no note is left. The binaries of a release show the plain version.

### A build that did not change

The task always runs `cargo build`. Then it compares the new binary, the signing identity and the file at `target/local/mu` with the last copy that it put there. If all three are the same, it says that `target/local/mu` is up to date, and it does not copy or sign again. So the file keeps its time, and a running server still reports the same build.

To make the task copy and sign again, delete `target/local/mu`, or set `MU_SIGN_IDENTITY` to another identity. The task keeps its record in `target/local-mu.stamp`. If it cannot write that file, it says so, and the next run copies and signs again.

## Sign your builds on macOS

On macOS, `mise run build` also signs the copy. A signed build can read the Keychain items that an earlier signed build made. The guide [Secrets and passwords](/guides/secrets/#a-new-build-of-mu-and-the-keychain) tells why. On Linux, the task signs nothing and says so.

The signature needs a Developer ID Application certificate, with its private key, in your Keychain. You get one with a paid membership of the Apple Developer Program. To see if you have one, run this command:

```sh
security find-identity -v -p codesigning
```

The task finds the certificate by its kind. To use another identity, set `MU_SIGN_IDENTITY` to its name or to its hash, which the command above prints. If your Keychain has two Developer ID Application certificates, set the variable to the hash of one. Set it in the configuration of your shell. Do not commit the name or the hash of your certificate.

The first signature can open a dialog, because `codesign` asks for your private key. Select "Allow" to permit one signature. If you select "Always Allow", macOS does not ask again, but each program of your account can then sign with your key through `codesign`. Such a program can sign itself as `mu` and read its Keychain items.

A debugger cannot attach to a signed build. To debug `mu`, build it with full debug information and use `target/debug/mu`:

```sh
CARGO_PROFILE_DEV_DEBUG=full cargo build -p mu-cli
```

Other builds keep only the file names and line numbers of the crates of the project. So they are smaller, and a backtrace still names each place in that code. A debugger shows no variables in them.

With no identity, the task says on stderr that `mu` is not signed, and puts the copy in place. That build works, but it cannot read the Keychain items of another build. If `MU_SIGN_IDENTITY` names an identity that does not exist, the task fails.

Each build that you sign can read all Keychain items of mu, also a build of a branch from another person. Read the code of such a branch before you run `mise run build` on it. To build a branch that you did not read, run `MBX_DISABLE=1 MU_SIGN_IDENTITY=- mise run build`. The build is then unsigned, and [the shared store](#the-shared-build-output) gets none of its output.

The [decision about the code signature](/decisions/code-signature/) gives the identifier and the kind of the certificate.

## Start the client

```sh
mise run client
```

This task runs `mise run build` first, so it builds `mu` only if the source or [the version of the build](#the-version-of-a-build) changed. Then it starts the client from `target/local/mu`. The arguments after the task name go to the client, for example `mise run client --server unix:///tmp/mu/s.sock`.

If your machine joined one server with `mu join`, a client with no `--server` goes to that server, and the new build of the server does not run. To use the server of this machine, give the task the URL of its socket.

If no server runs, the client starts one from `target/local/mu`, so the server runs the new build too. If a server runs, the client attaches to it, whatever its build is. A server of an older build keeps running its older code. A call that the older server does not know fails with an error of the API. If a server is older than the surfaces, the client cannot start on it, because its first call opens a surface. So, before it starts the client, the task asks `mu server status` for the build of the server. The status compares the size and the time of the two files, so it cannot tell which build is newer. If the build is different, the task says so and prints the command that runs this build:

```sh
target/local/mu server restart
```

If `mu server status` fails for a reason other than no server, the task prints the error and starts the client anyway. The task does not restart the server itself. A restart refuses to run while a world is live, and you can be in a game. The guide [The server process](/guides/server/#what-a-restart-does) tells what a restart keeps.

## Check the documentation site

```sh
mise run docs:check
```

This task installs the packages of the site and reports errors in the architecture model. It builds the site into `docs/dist/`. The build fails for a link inside the site that leads to no page or to no heading, and for a relative link. It also reports brand exports that differ from their sources, and it runs the brand tests. It reports an Archify diagram that has no candidate file or no picture, and a table of the default keys that is not current. It also runs the tests of the program that makes the [pictures of the client](/contributing/site/#make-the-pictures-again). To read the site while you edit, run `pnpm dev` in `docs/`.

### The tables of the default keys

The file `crates/mu-config/src/default-keys.toml` holds each default key of the client. The [client guide](/guides/client/#default-keys) shows the same keys in one table for each key context. After you change the file, write the tables again in `docs/`, and commit the file and the guide together:

```sh
pnpm keys:build
```

The command writes only what stands between the two comments around each table. Do not edit a table by hand.

The page [The client commands](/guides/commands/) also names the default keys of each entry, and no command writes them. Correct its column "Default keys" by hand.

## Test against real games

The live tests connect the telnet engine to real TinyMUX, AresMUSH and Evennia games in containers. They need a running Docker engine, so `mise run check` does not run them. To run them, start Docker and run this command:

```sh
mise run test:games
```

Each test builds the image of its game from `crates/mu-server/tests/games/`. The first build of an image takes several minutes, and Docker keeps the layers for the next run. A test fails if Docker is not running.

The workflow `.github/workflows/games.yml` runs the same task on Linux. It runs for a pull request that changes a game image, the telnet engine, the Lua host, the world types or the code that finds the names of players. It also runs every Monday, and when you start it by hand. The rules for `main` do not require it.

If the run of a Monday fails or is cancelled, the workflow `.github/workflows/games-report.yml` opens an issue with the label `games-failed`. While that issue is open, each more such run adds a comment. Close the issue after you repair the cause. Give the label to no other issue, because the workflow finds its issue by the label.

Renovate reads the `tests/` directories, so it updates the pins in the game images. If a test fixture holds a package manifest, add its path to `ignorePaths` in `renovate.json`.

The pages of the part "Games" and the tables of the built-in types in [The configuration files](/guides/configuration/) repeat values of the types, results of their scripts and the list of what the live tests check. No command writes these texts. After a change to a built-in type, to one of its scripts or to the live tests, correct them by hand.

## Test with a slow connect

A game sees a connection before the server has the world as connected. A test that sends a line in that gap passes on a fast machine and fails now and then on a loaded one. To find such a test, run the tests of `mu-cli` with a server that holds back each connection for 100 milliseconds:

```sh
mise run test:slow-connect
```

The feature `slow-connect` of the crate `mu-server` holds the delay. No build of `mu` to use or to release turns it on. CI runs the task on Linux, in a job of its own beside the job of each system. The check of that job has the name `rust (ubuntu-latest, slow-connect)`.

The task leaves a slow `target/debug/mu` behind. Build again before you use that file.

If a test fails only in this run, make it wait for the state of the world in the server before it acts. Do not add a sleep to the test.

## A bug fix starts with a failing test

Before you change the code for a bug, write a test that fails for the cause that you named. Then do these steps, each one time:

1. Run the test and make sure that it fails for that cause.
2. Make the fix.
3. Run the test again and make sure that it passes.
4. [Run the tests of what changed](#run-the-tests-of-what-changed).

A test that fails only now and then has a fault of timing: two things occur in an order that the test did not expect. Do not run such a test many times to find the fault or to prove the fix. Many runs only show how frequently the fault occurs, and each run uses the processor and the memory of the machine.

Write a test that forces the order that fails. Such a test fails each time before the fix and passes each time after it, so one run before and one run after are the proof. If you cannot force that order, say so in the pull request and name what prevents it.

## What the tests cover

The project tests what it owns: its code, its configuration and its requirements. A test does not prove that a tool works. For example, a test makes sure that the job `rust` runs only on the decision of the job `affected`. No test proves that GitHub reads that condition correctly.

A test of a workflow, a task or a setting is Python, and it stands in `scripts/`. The page [Scripts and their tests](/contributing/scripts/) shows how to write one. Only the tests of the task `build` are Rust.

A Rust test opens no file in a skipped path. The part [Changes that skip the Rust check](#changes-that-skip-the-rust-check) says where to find these paths. These rules hold for a text that people write, such as a page, a note or a spec:

- No test proves that the text holds a word, a heading, a link or a table. A review checks it.
- No Rust test compares the text with the code. If a text must follow the code, a script writes that part of the text, and `mise run docs:check` compares it.

## Continuous integration

The workflow `.github/workflows/ci.yml` runs the same tasks on each pull request. One part of them does not run for some changes, as [Changes that skip the Rust check](#changes-that-skip-the-rust-check) says. Each command step of the workflow is one `mise` task, and the workflow states no command and no tool release itself. The first step of the job `rust` is a short script of an action, because it runs before the job installs `mise`.

For a pull request, CI also checks the title, and asks for a change note where the change needs one. The page [Changelog and versions](/contributing/changelog/) states the rules.

### Changes that skip the Rust check

The Rust check takes minutes, and a change of a page, a script or a workflow of a release cannot break it. So CI skips the job `rust` for a change of only files in the skipped paths. The filter `rust` of the job `affected` in `.github/workflows/ci.yml` names them.

A change of any other file runs the job, also a change of `ci.yml`. The job also runs if the decision is not certain, for example if Git cannot compare the commits of a push.

A push to `main` uses the same filter. Each commit on `main` keeps its own run, so a later push does not cancel the check of an earlier commit. In a pull request, a new commit cancels the older run, and so does a new base branch.

An edit of the title or the description of a pull request runs CI again, for the checks of these texts. It does not cancel a run in progress, but waits for it. Then it skips the job `rust` if three things are true. The newest result of each system and of the job with a slow connect passed, with macOS among them if the pull request needs it. The newest attempt of no run failed the Rust check. No newer run was cancelled. In each case of doubt, the changed files decide if the job runs, and it then runs on Linux and on macOS. The same holds if a person runs the run of an edit again. That is also the case after two edits while a run is in progress, because the first one is cancelled while it waits. `scripts/earlier_rust.py` holds this rule. Until the second run ends its check of the title, the pull request can show the green `ci-ok` of the first run.

In CI, the job `affected` makes the decision. For a pull request, CI checks out the test merge, which is the merge of the branch into its base branch. The job compares it with the commit of the base branch in that merge. So a commit that the base branch got later does not start the Rust job. `scripts/merged_base.py` names that commit. In case of doubt, or after a change of the base branch, the job has no such commit. It then compares with the base that the event of the pull request records, which can be older. For a push to `main`, the job compares the pushed commit with the commit that `main` had before the push, so each commit of the push counts. The check `ci-ok` accepts a skipped `rust` job only if `affected` decided it. If `affected` fails, `ci-ok` fails.

A Rust test that opens a file in a skipped path is a mistake, because a later change of only that file does not run the test. No job finds this, so a review must. If the test is about a text, remove it, because a review covers the text. If it is about a script, a workflow, a task or a setting, write it in Python, as the page [Scripts and their tests](/contributing/scripts/) says.

### The runners of the Rust job

Two variables of the repository name the runners of the job `rust`. `LINUX_RUNNER` names the runner of the Linux job and of the job with a slow connect, which runs on Linux too. `MACOS_RUNNER` names the runner of the macOS job. A push to `main` uses them. A pull request from a branch of this repository uses them too. If a variable is empty, or if the pull request comes from a fork, its job runs on the free runner of GitHub, `ubuntu-latest` or `macos-latest`. The name of each job does not change with its runner.

A fork can edit the workflow, and then the rule for forks does not hold. The approval of the workflow runs of a fork is what protects the runners.

A runner that is not free can cost money for each minute. To move the Linux job to another runner, give the label of that runner to the variable:

```sh
gh variable set LINUX_RUNNER --body "<label>"
```

If no runner takes a job with that label, the job waits in the queue, and the check `ci-ok` waits with it.

To go back to the free runner, delete the variable:

```sh
gh variable delete LINUX_RUNNER
```

A job that already started keeps its runner.

### The caches of the Rust job

A runner of [Namespace](https://namespace.so) can keep a cache volume, a disk that stays between runs. Such a runner sets the variable `NSC_CACHE_PATH`. The first step of the job `rust` reads it and names the cache kind of the run.

| | With a cache volume | With no cache volume |
|---|---|---|
| Rust files | The volume holds the registry and the Git sources of `cargo`, and `target/` | `Swatinem/rust-cache` uses the cache of GitHub |
| Tools of `mise` | The volume holds the data directory of `mise` | `jdx/mise-action` uses the cache of GitHub |

With a cache volume, the job mounts it with `namespacelabs/nscloud-cache-action`, and it reads and writes no cache of GitHub. It also turns off the incremental builds of `cargo`, as `Swatinem/rust-cache` does, so that `target/` stays small. No step removes old build output from the volume.

Cargo builds a crate again if the time of one of its files is newer than the last build. A checkout gives every file a new time, so without more steps each run builds every crate of the workspace again. The task `ci:file-times` prevents this. It compares the content of each file with a list in `target/file-times/`, and it gives a file that did not change its earlier time. The list stays in the volume with the build output. The program that does this work is [timelord](https://github.com/fasterthanlime/timelord).

Each run that writes to the volume must run this task before its build. If a run without the task writes to it, the list no longer fits the build output, and a later run can test old code and pass. This can occur if you start an old run of `main` again that does not have the task, or if you remove the task and add it again later. In such a case, clear the volume in the settings of Namespace.

The job also sets `MU_NO_COMMIT_STAMP`, on each runner. The build script of `mu-cli` then records no commit and no time, so a new commit alone does not build `mu` again. `mu version` of such a build shows `unknown` for the commit. The release workflows do not set this variable.

Many tests wait for a server and use little of the processor. So with a cache volume, the job runs two tests at the same time for each processor. It sets `NEXTEST_TEST_THREADS` for this.

With no cache volume, the key of the Rust cache holds the name and the release of the system. So a runner does not get the files that a runner with another system saved. The task `ci:system-version` gives this value. A runner of Namespace with no cache volume is such a runner too. The Linux job and the job with a slow connect have the same key. So only the job of a system saves the Rust cache, and the job with a slow connect reads it.

The volume is one disk for all branches that run on that runner. So a pull request of this repository can change the tools, the sources of the dependencies and the build output that a later run of `main` uses. To stop this, let only `main` update the volume, with the setting [Protect caches from updates](https://namespace.so/docs/solutions/github-actions/caching) of Namespace. A run of another branch then reads the volume, and Namespace does not keep its changes. On a push to `main`, the Linux job and the job with a slow connect each get a copy of the volume. Namespace keeps the changes of the job that ends last. The release workflows do not use these runners.

### When the Rust job runs on macOS

The macOS runner does one job at a time, and most changes have the same result on Linux and on macOS. So the job `rust` always runs on Linux, and it runs on macOS only for one of these reasons. They hold for a pull request and for a push to `main`:

- A changed Rust file under `crates/` holds a platform condition, such as `target_os`, `cfg(unix)` or `consts::OS`, or it held one before the change.
- The change touches a build file. Under `crates/`, that is each `Cargo.toml`, each `build.rs` and each file in the folder `build/` of a crate. Each file in another place counts too. The exceptions are the skipped paths, `spikes/` and `.agents/`.
- The description of the pull request asks for it. A push to `main` does not read the description.
- The decision is not certain, for example if CI has no commit to compare with.

To ask for macOS, write this line in the description of the pull request:

```text
Check on macOS: yes
```

A reason can follow on the same line. The words inside a sentence or inside a comment of one line do not count. Write the line before you open the pull request. For a draft that Entire opened, write it in the edit that corrects the title and the description. If you add it later, the edit starts CI again, and the job then runs on both systems. But the green `ci-ok` of an earlier run stays valid until the new run starts its checks, so do not merge before that. If you run an older run again, it reads the older description. The line does not start the job for a change of only skipped paths.

Ask for macOS if your change can differ there with no platform condition in the file. Examples are the pseudo-terminal, signals, sockets, file names, the order of a directory listing, and a shell or Lua file that a test runs. If nobody asks, such a difference can reach `main` with no failed check. It then shows in the next run on macOS, at the latest in the pull request of the next release. That pull request changes the version in `Cargo.toml`, which is a build file, so it always runs on both systems. A release needs a check that passed on both.

`scripts/rust_systems.py` makes the decision, and the log of the job `affected` gives its reason.

## Rules for the main branch

The file `.github/rulesets/main.json` holds the rules for the `main` branch. A change needs a pull request, and the check `ci-ok` must pass.

To change the rules, change the file first. Then apply it to the repository. The command needs the id of the ruleset, which the first command prints:

```sh
gh api repos/mu-portal/mu-portal/rulesets
gh api --method PUT repos/mu-portal/mu-portal/rulesets/<id> --input .github/rulesets/main.json
```

The file `.github/rulesets/merge-gate.json` holds a second set of rules for the `main` branch: the status `merge-gate` must pass too. An app of the owner posts it on each pull request from a branch of this repository. It passes a pull request of the owner, and a dependency update that Renovate merges by itself. After a person pushed to the branch of such an update, the owner merges it. Any other pull request waits until the owner approves its last commit. The text of the status says what it waits for. A pull request from a fork gets no such status, so the owner merges it by hand.

The file `.github/merge-gate.json` holds the settings of that app for this repository, and an empty object takes the default settings.

The file `.github/rulesets/version-tags.json` holds the rule for the version tags: only an administrator makes, moves or deletes one. The page [The signature of a release](/contributing/release-signing/) tells when to apply it.
