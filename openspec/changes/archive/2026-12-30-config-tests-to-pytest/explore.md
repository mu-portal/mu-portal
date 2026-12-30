---
name: config-tests-to-pytest
mode: short
status: adopted
recall: done
---
# Exploration: config-tests-to-pytest

## Problem

Question: where do the tests of the repository configuration belong, which of them are worth keeping, and which paths can the Rust check then skip?

Why: five Rust test files check workflows, tasks and settings, and not the program mu. Each change of such a file waits for a Rust build that proves nothing about it. Many of the tests only restate the file that they read.

If nothing is done: a change of one line in a workflow or a script keeps running the Rust check on up to two systems.

- K1: the operator approved a table with one row for each of the 187 tests. It says which test goes, which moves and which stays.
- K2: the operator approved the words of each changed scenario and of the list of skipped paths.
- K3: a script or a test of the project that is not Rust is Python, and pytest runs it.
- K4: no test has another test, a document or a foreign tool as its subject.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | no command of the job rust reads a file under a new skipped path after the move | the job fails in CI | tested | a search of the crates for each new path finds readers only in the four test files that go away; the job runs check, build, free-disk and test:slow-connect, and none of them starts a script of scripts/ | none: no choice is hard to undo |
| A2 | the sparse checkout and the push hook read the wider list in the same way | the hook skips a check that CI needs, or the reverse | tested | a scratch clone with the 17 patterns and git ls-files with the same pathspecs gave the same list of files | none: no choice is hard to undo |
| A3 | the filter of the job affected reads the patterns with a star in a file name as git does | a change of games.yml runs the Rust check, or a change of ci.yml skips it | tested | picomatch 2.3.1 with the option dot, as the action at its pinned commit calls it, and git ls-files with the same patterns gave the same list for each file of the repository; of .github/workflows only ci.yml is left | none: no choice is hard to undo |
| A4 | mise installs PyYAML beside pytest from the option with | the tests cannot read a workflow | tested | a scratch mise.toml with with = ["pyyaml==6.0.3"] ran a test that imports yaml, with Python 3.15 | none: no choice is hard to undo |
| A5 | Renovate does not read the option with | a second rule for the pin is a duplicate | tested | the readme of its mise manager says that it updates only the primary version of a tool, and the function that reads a pypi tool gets no options | none: no choice is hard to undo |
| A6 | the release tests that move need no macOS | a test fails in CI | tested | each one runs a shell task with stand-ins, and the job rust runs them on Linux too today | none: no choice is hard to undo |
| A7 | cargo-deny finds a fork that nothing uses | a drop of the two tests for textarea and termina loses a check | tested | unused-allowed-source = "deny" passes on the graph of today and fails with one more source in allow-git | none: no choice is hard to undo |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | what happens to each of the 187 tests | 87 go, 75 move to pytest, 5 go to a tool that already checks the fact, 20 stay in Rust, as the approved table says | operator | no | yes | yes |
| C2 | which paths does the Rust check skip | the 17 patterns with the approved words | operator | no | yes | yes |
| C3 | what reads YAML in the tests | PyYAML | operator | no | no | yes |
| C4 | do the moved tests run on macOS in CI | no, on Linux only | operator | no | yes | yes |
| C5 | what does the hook before a commit run for a configuration file | only the tests that read the configuration, through the new task test:config; the whole test:scripts for scripts/, mise.toml, packaging/ and .changie.yaml | agent | no | yes | yes |
| C6 | who updates the pin of PyYAML | Renovate, through a rule of its own in renovate.json | agent | no | yes | yes |
| C7 | does the change skip the settings of zizmor too | yes, .github/zizmor.yml is one of the 17 patterns | operator | no | yes | yes |
| C8 | does scripts/rust_systems.py keep its exception for renovate.json | no, because the file is a skipped path now and never reaches the script | agent | no | yes | yes |
| C9 | how are the moved tests split into files | one file for each task of a release, one for the CI configuration, one for the release workflows, one for the change notes and one for the client task | agent | no | no | no |
| C10 | does the change touch the 16 tests that check the boundary checker itself | no, issue 1133 decides that | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the change stores no name, key or format |
| adds | yes | PyYAML is a new package of the tests |
| hard | no | one revert brings the tests and the list back |
| visible | yes | a commit and a pull request run other checks than today |
| breaks | yes | 87 tests go away, and more changes skip the Rust check |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | read a YAML file in a Python test | adopt | PyYAML on PyPI: license, newest release, wheels | https://pypi.org/pypi/PyYAML/json | MIT license, a release of December 2026 with wheels for Python 3.15, and the operator chose it |
| P2 | install a package beside pytest with mise | adopt | mise pypi backend: option with | https://github.com/jdx/mise/blob/main/docs/dev-tools/backends/pypi.md | the option is documented, and the probe of A4 shows it |
| P3 | update a pin that Renovate does not see | borrow | Renovate mise manager: backends, primary versions | https://github.com/renovatebot/renovate/blob/main/lib/modules/manager/mise/readme.md | renovate.json already holds regex rules for such pins, and the new rule has their form |

## Walkthrough

A contributor changes one line of `.github/workflows/games.yml` and commits. The hook runs `lint:actions` and `test:config`, which take a few seconds. The contributor pushes, and the hook before the push names the step `check` as skipped. In CI, `affected` answers false for `rust`, the job `rust` is skipped, and `ci-ok` passes after `hooks`, `docs` and `commits`.

The contributor adds the path `scripts/**` to the filter of `ci.yml` and forgets `hk.pkl`. The hook before the commit stops with the failed test that compares the three lists, and the test prints both lists.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | a dropped test guarded something that nobody sees | accepted | the operator approved each row with its reason |
| R2 | the three copies of the longer list drift apart | designed-out | a pytest test compares them, and the job hooks runs it for each pull request |
| R3 | a Rust test that somebody adds later opens a skipped file | designed-out | the job rust checks out the repository without these files, so the test fails there |
| R4 | a moved test passes for a wrong reason | designed-out | the tasks of the change break the checked file or script one time for each moved test, and the test must fail |
| R5 | a release from a commit whose Rust check was skipped | tested | scripts/rust_check.py goes back to the newest commit that ran the job, and its tests cover that; the files between the two commits cannot change the program |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A7, C1 to C10 | O1 |
| old-data | the change stores no data | none |
| evidence | the probes of A2 and A4, the approvals of the operator for C1, C2, C3, C4 and C10 | none |
| cells | C5 to C9, which one commit undoes | none |
| undecided | the walkthrough and the risks | none |
| unasked | C5 and C6, which the move needs | none |
| prior-art | P1 to P3 and their sources | none |
| contradiction | K1 against C5; K2 against C7 and C8 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | A3 | nobody ran the matcher of the filter action on the new patterns with a star | fixed | the probe of A3 ran the matcher on each file of the repository | yes |

## Not yet specified

None.
